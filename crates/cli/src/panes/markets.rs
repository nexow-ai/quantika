//! Markets: the library's markets, a category and a region at a time, with their prices now. As a
//! list with a sparkline each, as a heat map of how far each moved over a day, a week, a month,
//! three months, the year so far and a year, or as a map of tiles sized by what each is worth or
//! trades. Prices are asked for only of the markets on the screen, and again a minute later.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::thread;
use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind};
use quantika_core::num::compact;
use quantika_core::time::{DAY, HOUR, civil_from_days, days_from_civil};
use quantika_core::{Bar, Interval, Ts};
use quantika_data::Watch;
use quantika_data::library::{self, Category, Market};
use quantika_data::live::Tick;
use quantika_data::yahoo::{self, format_price};
use quantika_run::listings;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Cell, Paragraph};
use serde_json::{Value, json};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use super::bars::Key;
use super::job::Wait;
use super::{Action, Cmd, Flashes, List, Shared, View, keep, kept, kept_line, muted, right};
use crate::app::Event;
use crate::heat::{Grid, Placed, Scale, legend};
use crate::theme::{self, MUTED};
use crate::ui::{self, TabHits, tab_line};

/// How long a market's price is shown before it's asked for again, and a yield's or a country's
/// figure, which change daily at most.
const AGAIN: Duration = Duration::from_secs(60);
const SLOWLY: Duration = Duration::from_secs(3600);
/// The most tiles a map has: its region's first markets, the most important.
const TILES: usize = 60;
/// The most daily bars on their way at once, for the heat map.
const DOWNLOADS: usize = 4;
/// The most markets a search shows.
const FOUND: usize = 200;
/// The heat map's columns, and how many days back each looks: none for the year so far.
const SPANS: [(&str, Option<i64>); 6] = [
    ("1d", Some(1)),
    ("1w", Some(7)),
    ("1m", Some(30)),
    ("3m", Some(91)),
    ("YTD", None),
    ("1y", Some(365)),
];
/// What its keys do.
pub(super) const ACTIONS: [Action; 12] = [
    ("↵ Chart", KeyCode::Enter),
    ("b Buy or sell", KeyCode::Char('b')),
    ("v View", KeyCode::Char('v')),
    ("] Category", KeyCode::Char(']')),
    ("→ Region", KeyCode::Right),
    ("/ Find", KeyCode::Char('/')),
    ("a Watch", KeyCode::Char('a')),
    ("f Fetch", KeyCode::Char('f')),
    ("F Fetch all", KeyCode::Char('F')),
    ("c Correlation", KeyCode::Char('c')),
    ("s Signals", KeyCode::Char('s')),
    ("g Charts", KeyCode::Char('g')),
];
/// A sparkline's levels.
const LEVELS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

/// What it shows the markets as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Show {
    List,
    Deltas,
    Map,
}

impl Show {
    const ALL: [Show; 3] = [Show::List, Show::Deltas, Show::Map];

    fn name(self) -> &'static str {
        match self {
            Show::List => "list",
            Show::Deltas => "deltas",
            Show::Map => "map",
        }
    }
}

/// What's known of a market now.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Seen {
    pub price: f64,
    pub decimals: usize,
    /// Since the day before, in percent: for a country's figures, since a year before.
    pub change: f64,
    /// What all its shares are worth, and what it trades in a day, in its currency.
    pub cap: Option<f64>,
    pub traded: Option<f64>,
    /// Its prices of late, the oldest first.
    pub spark: Vec<f64>,
    /// Whether it trades now, and its session, as [`yahoo::hours`] has it.
    pub open: bool,
    pub hours: Option<(Ts, Ts, Ts)>,
}

impl Seen {
    /// Takes what `new` knows, and keeps what only this one does.
    pub fn update(&mut self, new: Seen) {
        let old = std::mem::replace(self, new);
        if self.spark.is_empty() {
            self.spark = old.spark;
        }
        self.cap = self.cap.or(old.cap);
        self.traded = self.traded.or(old.traded);
        self.hours = self.hours.or(old.hours);
    }

    /// Moves to `price`, which came live: its change is from the same price as before, in
    /// `points` or in percent, and its sparkline ends at it.
    pub fn heard(&mut self, price: f64, points: bool) {
        self.change = match points {
            true => self.change + price - self.price,
            false if self.price != 0.0 => {
                ((1.0 + self.change / 100.0) * price / self.price - 1.0) * 100.0
            }
            false => self.change,
        };
        self.price = price;
        if let Some(last) = self.spark.last_mut() {
            *last = price;
        }
    }
}

/// Moves what's `seen` of `markets` to the prices that came `live` in their sessions. Whether
/// any moved.
pub(super) fn hear(
    seen: &mut HashMap<&'static str, Seen>,
    markets: &[&'static Market],
    live: &HashMap<String, Tick>,
) -> bool {
    let mut moved = false;
    for market in markets {
        let tick = live.get(market.symbol).filter(|tick| tick.regular);
        if let (Some(tick), Some(seen)) = (tick, seen.get_mut(market.symbol))
            && tick.price != seen.price
        {
            seen.heard(tick.price, in_points(market));
            moved = true;
        }
    }
    moved
}

/// What was seen of a market, as it's kept.
pub(super) fn to_json(seen: &Seen) -> Value {
    json!([
        seen.price,
        seen.decimals,
        seen.change,
        seen.cap,
        seen.traded,
        seen.spark,
        seen.open,
        seen.hours
    ])
}

/// What [`to_json`] kept, if it reads.
pub(super) fn from_json(kept: &Value) -> Option<Seen> {
    let spark = kept[5].as_array()?.iter().map(Value::as_f64);
    Some(Seen {
        price: kept[0].as_f64()?,
        decimals: kept[1].as_u64()? as usize,
        change: kept[2].as_f64()?,
        cap: kept[3].as_f64(),
        traded: kept[4].as_f64(),
        spark: spark.collect::<Option<_>>()?,
        open: kept[6].as_bool().unwrap_or(true),
        hours: serde_json::from_value(kept[7].clone()).unwrap_or_default(),
    })
}

pub struct Markets {
    category: Category,
    /// Its region's code: one of `library::regions(category)`.
    region: &'static str,
    show: Show,
    /// The words searched for, if any, and whether they're being typed.
    find: String,
    typing: bool,
    list: List,
    /// The map's tile selected, by rank.
    tile: usize,
    seen: HashMap<&'static str, Seen>,
    flashes: Flashes,
    /// The tab it last looked for what was kept of, and when what's shown was kept, until more
    /// comes.
    looked: Option<(Category, &'static str)>,
    kept: Option<i64>,
    /// When each was asked for, with its size or without.
    asked: HashMap<(&'static str, bool), Instant>,
    answer: Option<Receiver<Vec<(&'static str, Seen)>>>,
    /// What Yahoo found of words the library has nothing of, and the words, or the search going.
    yahoo: (String, Vec<&'static Market>),
    searching: Option<Receiver<(String, Vec<&'static Market>)>>,
    /// `fetch --library` of the category and region, while it runs, and what it came to.
    fetching: Wait<usize>,
    /// The markets' rows on the screen, as last drawn.
    shown: Range<usize>,
    /// Where the tabs and the tiles were drawn, for clicks.
    categories: TabHits,
    regions: TabHits,
    tiles: Vec<(usize, Rect)>,
    placed: Placed,
}

impl Markets {
    pub fn open(saved: &Value) -> Markets {
        let category = (saved["category"].as_str())
            .and_then(Category::from_key)
            .unwrap_or(Category::Indices);
        let show = (Show::ALL.into_iter()).find(|show| saved["view"] == show.name());
        let mut markets = Markets {
            category,
            region: "",
            show: show.unwrap_or(Show::List),
            find: saved["find"].as_str().unwrap_or_default().to_owned(),
            typing: false,
            list: List::default(),
            tile: 0,
            seen: HashMap::new(),
            flashes: Flashes::default(),
            looked: None,
            kept: None,
            asked: HashMap::new(),
            answer: None,
            yahoo: Default::default(),
            searching: None,
            fetching: Wait::default(),
            shown: 0..0,
            categories: TabHits::default(),
            regions: TabHits::default(),
            tiles: Vec::new(),
            placed: Placed::default(),
        };
        markets.set_region(saved["region"].as_str().unwrap_or_default());
        markets
    }

    /// Goes to `code`, if the category has markets there, or else to its first region.
    fn set_region(&mut self, code: &str) {
        let regions = library::regions(self.category);
        self.region = (regions.iter().find(|region| **region == code))
            .or(regions.first())
            .copied()
            .unwrap_or_default();
        self.list = List::default();
        self.tile = 0;
    }

    fn step_category(&mut self, by: isize) {
        let all = Category::ALL.len() as isize;
        let at = Category::ALL
            .iter()
            .position(|c| *c == self.category)
            .unwrap_or(0);
        self.category = Category::ALL[(at as isize + by).rem_euclid(all) as usize];
        // The same country, where the category has it.
        self.set_region(self.region);
    }

    fn step_region(&mut self, by: isize) {
        let regions = library::regions(self.category);
        let at = regions.iter().position(|r| *r == self.region).unwrap_or(0) as isize;
        let next = (at + by).rem_euclid(regions.len().max(1) as isize);
        if let Some(region) = regions.get(next as usize) {
            self.set_region(region);
        }
    }

    /// What it lists: the category's in the region, or what the search finds in the library, or
    /// else on Yahoo.
    fn markets(&self) -> Vec<&'static Market> {
        let words = self.find.trim();
        if words.is_empty() {
            return library::search(Some(self.category), Some(self.region), "").collect();
        }
        let found: Vec<_> = library::search(None, None, words).take(FOUND).collect();
        match found.is_empty() && self.yahoo.0 == words {
            true => self.yahoo.1.clone(),
            false => found,
        }
    }

    /// Asks Yahoo for words the library has nothing of, once they're typed.
    fn search_yahoo(&mut self, shared: &Shared) -> bool {
        if let Some(answer) = &self.searching
            && let Ok(found) = answer.try_recv()
        {
            (self.yahoo, self.searching) = (found, None);
            return true;
        }
        let words = self.find.trim().to_owned();
        let asked = self.yahoo.0 == words || self.searching.is_some();
        if self.typing || words.is_empty() || asked || shared.offline || !self.markets().is_empty()
        {
            return false;
        }
        let (sender, answer) = channel();
        let tx = shared.tx.clone();
        thread::spawn(move || {
            let found = yahoo::search(&words).unwrap_or_default();
            // ponytail: each search's few finds are leaked, some bytes each, for the library's
            // &'static Market; an arena if anyone searches thousands of times.
            let leak = |text: String| -> &'static str { Box::leak(text.into_boxed_str()) };
            let markets = (found.into_iter())
                .map(|found| -> &'static Market {
                    Box::leak(Box::new(Market {
                        // Not shown: what's found is listed by the words.
                        category: Category::Stocks,
                        region: "",
                        label: leak(found.symbol.clone()),
                        symbol: leak(found.symbol),
                        name: leak(format!("{}, {}", found.name, found.exchange)),
                        sector: "",
                        place: 0,
                    }))
                })
                .collect();
            if sender.send((words, markets)).is_ok() {
                let _ = tx.send(Event::Wake);
            }
        });
        self.searching = Some(answer);
        false
    }

    /// The map's markets, the biggest first. Those of no known size are as big as the middle one
    /// of those whose size is known.
    fn tiled(&self, markets: &[&'static Market]) -> Vec<(&'static Market, f64)> {
        let markets = &markets[..markets.len().min(TILES)];
        let size =
            |m: &&Market| (self.seen.get(m.symbol)).and_then(|seen| seen.cap.or(seen.traded));
        let mut known: Vec<f64> = markets
            .iter()
            .filter_map(size)
            .filter(|s| *s > 0.0)
            .collect();
        known.sort_by(f64::total_cmp);
        let middle = known.get(known.len() / 2).copied().unwrap_or(1.0);
        let mut tiled: Vec<_> = (markets.iter())
            .map(|m| (*m, size(m).filter(|s| *s > 0.0).unwrap_or(middle)))
            .collect();
        tiled.sort_by(|a, b| b.1.total_cmp(&a.1));
        tiled
    }

    /// Whether it's searched, which Esc leaves first.
    pub fn searches(&self) -> bool {
        self.typing || !self.find.is_empty()
    }

    /// The market selected.
    fn selected(&self) -> Option<&'static Market> {
        let markets = self.markets();
        match self.show {
            Show::Map => self.tiled(&markets).get(self.tile).map(|(m, _)| *m),
            _ => self.list.selected(markets.len()).map(|at| markets[at]),
        }
    }

    /// Those whose prices are on the screen.
    fn wanted(&self, markets: &[&'static Market]) -> Vec<&'static Market> {
        match self.show {
            Show::Map => self.tiled(markets).into_iter().map(|(m, _)| m).collect(),
            _ => {
                let end = self.shown.end.min(markets.len());
                markets[self.shown.start.min(end)..end].to_vec()
            }
        }
    }

    fn act(&mut self, code: KeyCode, go: bool, shared: &Shared) -> Cmd {
        let market = self.selected();
        let whole = self.find.trim().is_empty();
        match (code, market) {
            (KeyCode::Enter, Some(m)) => Cmd::Chart(m.symbol.to_owned(), None, go),
            (KeyCode::Enter, None) if !self.find.trim().is_empty() => {
                // Any symbol of Yahoo's works too.
                Cmd::Chart(self.find.trim().to_uppercase(), None, go)
            }
            (KeyCode::Char('b'), Some(_)) => Cmd::Order,
            (KeyCode::Char('a'), Some(m)) => add(m),
            (KeyCode::Char('f'), Some(m)) => Cmd::Fetch(m.symbol.to_owned(), Interval::D1),
            (KeyCode::Char('F'), _) if whole && self.fetching.is_running() => {
                self.fetching.stop();
                Cmd::None
            }
            (KeyCode::Char('F'), _) if whole => {
                let words = [
                    "fetch",
                    "--library",
                    self.category.key(),
                    "--region",
                    self.region,
                ];
                self.fetching.start(shared, &words, fetched);
                Cmd::None
            }
            (KeyCode::Char('c'), _) if whole => Cmd::Show(json!({
                "pane": "correlation", "category": self.category.key(), "region": self.region
            })),
            (KeyCode::Char('s'), _) if whole => Cmd::Show(json!({
                "pane": "signals", "category": self.category.key(), "region": self.region
            })),
            // A grid already showing a basket takes these over its own: the basket goes.
            (KeyCode::Char('g'), _) if whole => Cmd::Show(json!({
                "pane": "charts", "category": self.category.key(), "region": self.region,
                "basket": null
            })),
            (KeyCode::Char('c' | 'F' | 's' | 'g'), _) => {
                Cmd::Say("That takes a kind of a country's markets: Esc leaves the search".into())
            }
            _ => Cmd::None,
        }
    }

    /// Takes the prices asked for that have come, a source's at a time. Returns whether any had.
    fn take(&mut self) -> bool {
        let Some(answer) = &self.answer else {
            return false;
        };
        let mut changed = false;
        loop {
            match answer.try_recv() {
                Ok(found) => {
                    for (symbol, seen) in found {
                        self.seen.entry(symbol).or_default().update(seen);
                    }
                    (changed, self.kept) = (true, None);
                }
                Err(TryRecvError::Empty) => return changed,
                Err(TryRecvError::Disconnected) => {
                    self.answer = None;
                    return changed;
                }
            }
        }
    }
}

impl View for Markets {
    fn key(&self) -> &'static str {
        "markets"
    }

    fn market(&self, _: &Shared) -> Option<String> {
        Some(self.selected()?.symbol.to_owned())
    }

    fn title(&self, _: &Shared) -> String {
        if !self.find.trim().is_empty() {
            return format!("Markets: {}", self.find.trim());
        }
        let (flag, name) = library::region(self.region);
        let (icon, of) = self.category.title();
        let fetching = match self.fetching.is_running() {
            true => ", fetching their daily bars…",
            false => "",
        };
        format!("Markets, {icon} {of}, {flag} {name}{fetching}")
    }

    fn actions(&self) -> &'static [Action] {
        &ACTIONS
    }

    fn hints(&self, _: &Shared) -> Option<&'static str> {
        self.typing
            .then_some("type a name or a symbol · ↵ done · Esc clears")
    }

    /// `[` and `]` go through the categories, ← and → the regions, `v` through the views and `/`
    /// searches the whole library. ↵ charts the market selected, or a symbol searched for that
    /// the library hasn't.
    fn on_key(&mut self, key: KeyEvent, shared: &mut Shared) -> Cmd {
        if self.typing {
            match key.code {
                KeyCode::Enter => self.typing = false,
                KeyCode::Esc => (self.typing, self.find) = (false, String::new()),
                KeyCode::Backspace => drop(self.find.pop()),
                KeyCode::Char(c) => self.find.push(c),
                _ => {}
            }
            self.list = List::default();
            return Cmd::None;
        }
        let len = self.markets().len();
        match key.code {
            KeyCode::Char('/') => self.typing = true,
            KeyCode::Esc if !self.find.is_empty() => self.find.clear(),
            KeyCode::Char('v') => {
                let at = Show::ALL.iter().position(|s| *s == self.show).unwrap_or(0);
                self.show = Show::ALL[(at + 1) % Show::ALL.len()];
            }
            // Out of a search, to the kind or the country next to the one it was in.
            KeyCode::Char(']') => (self.find.clear(), self.step_category(1)).1,
            KeyCode::Char('[') => (self.find.clear(), self.step_category(-1)).1,
            KeyCode::Right => (self.find.clear(), self.step_region(1)).1,
            KeyCode::Left => (self.find.clear(), self.step_region(-1)).1,
            KeyCode::Char('r') => self.asked.clear(),
            code if self.show == Show::Map => {
                let last = len.min(TILES).saturating_sub(1);
                match code {
                    KeyCode::Up | KeyCode::Char('k') => self.tile = self.tile.saturating_sub(1),
                    KeyCode::Down | KeyCode::Char('j') => self.tile = (self.tile + 1).min(last),
                    KeyCode::Home => self.tile = 0,
                    KeyCode::End => self.tile = last,
                    code => return self.act(code, true, shared),
                }
            }
            code if !self.list.on_key(code, len) => return self.act(code, true, shared),
            _ => {}
        }
        Cmd::None
    }

    /// A click on a tab goes there, and on a row or a tile selects it, or charts it if it was.
    fn on_mouse(&mut self, mouse: MouseEvent, shared: &mut Shared) -> Cmd {
        let len = self.markets().len();
        if mouse.kind == MouseEventKind::Down(MouseButton::Left) {
            if let Some(at) = self.categories.at(mouse.column, mouse.row) {
                self.category = Category::ALL[at];
                self.set_region("");
                self.find.clear();
                return Cmd::None;
            }
            if let Some(at) = self.regions.at(mouse.column, mouse.row) {
                let regions = library::regions(self.category);
                self.set_region(regions.get(at).copied().unwrap_or_default());
                return Cmd::None;
            }
        }
        match self.show {
            Show::Map => {
                let point = (mouse.column, mouse.row).into();
                let hit = self.tiles.iter().find(|(_, rect)| rect.contains(point));
                match (mouse.kind, hit) {
                    (MouseEventKind::Down(MouseButton::Left), Some(&(rank, _))) => {
                        if rank == self.tile {
                            return self.act(KeyCode::Enter, false, shared);
                        }
                        self.tile = rank;
                    }
                    (MouseEventKind::ScrollUp, _) => self.tile = self.tile.saturating_sub(1),
                    (MouseEventKind::ScrollDown, _) => {
                        self.tile = (self.tile + 1).min(len.min(TILES).saturating_sub(1));
                    }
                    _ => {}
                }
                Cmd::None
            }
            Show::Deltas => {
                let clicked = mouse.kind == MouseEventKind::Down(MouseButton::Left);
                match (clicked, self.placed.at(mouse)) {
                    (true, Some((_, row))) if self.list.selected(len) == Some(row) => {
                        self.act(KeyCode::Enter, false, shared)
                    }
                    (true, Some((_, row))) => {
                        self.list.state.select(Some(row));
                        Cmd::None
                    }
                    _ => {
                        self.list.on_mouse(mouse, len);
                        Cmd::None
                    }
                }
            }
            Show::List => match self.list.on_mouse(mouse, len) {
                Some(true) => self.act(KeyCode::Enter, false, shared),
                _ => Cmd::None,
            },
        }
    }

    fn follows(&self, _: &Shared) -> Vec<String> {
        match self.show {
            Show::Deltas => Vec::new(),
            _ => (self.wanted(&self.markets()).iter())
                .map(|market| market.symbol.to_owned())
                .collect(),
        }
    }

    fn tend(&mut self, shared: &mut Shared) -> bool {
        let came = self.take();
        let wanted = self.wanted(&self.markets());
        let heard = hear(&mut self.seen, &wanted, &shared.live_prices);
        let mut changed = came | heard | self.flashes.end();
        // What a tab of the library had is kept, to open on.
        let tab = (self.find.trim().is_empty()).then_some((self.category, self.region));
        let name =
            |(category, region): (Category, &str)| format!("markets+{}+{region}", category.key());
        if let Some(tab) = tab
            && self.looked != Some(tab)
        {
            self.looked = Some(tab);
            if let Some((at, kept)) = kept(shared, &name(tab)) {
                let mut more = false;
                for market in self.markets() {
                    if !self.seen.contains_key(market.symbol)
                        && let Some(seen) = from_json(&kept[market.symbol])
                    {
                        self.seen.insert(market.symbol, seen);
                        more = true;
                    }
                }
                if more {
                    (changed, self.kept) = (true, Some(at));
                }
            }
        }
        if came && let Some(tab) = tab {
            let kept: serde_json::Map<String, Value> = (self.markets().iter())
                .filter_map(|m| Some((m.symbol.to_owned(), to_json(self.seen.get(m.symbol)?))))
                .collect();
            if !kept.is_empty() {
                keep(shared, &name(tab), Value::Object(kept));
            }
        }
        let fetching = self.fetching.is_running();
        self.fetching.poll();
        changed |= fetching && !self.fetching.is_running();
        changed |= self.search_yahoo(shared);
        let markets = self.markets();
        let wanted = self.wanted(&markets);
        if self.show == Show::Deltas {
            let keys = wanted.iter().map(|m| key(m)).collect();
            changed |= (shared.bars).tend_some(keys, DOWNLOADS, &shared.catalog, &shared.tx);
            return changed;
        }
        if self.answer.is_some() || shared.offline {
            return changed;
        }
        let sizes = self.show == Show::Map;
        let due: Vec<&'static Market> = (wanted.into_iter())
            .filter(|m| {
                let again = match m.symbol.starts_with("curve:") || m.symbol.starts_with("econ:") {
                    true => SLOWLY,
                    false => AGAIN,
                };
                (self.asked.get(&(m.symbol, sizes))).is_none_or(|at| at.elapsed() >= again)
            })
            .collect();
        if due.is_empty() {
            return changed;
        }
        for market in &due {
            self.asked.insert((market.symbol, sizes), Instant::now());
        }
        let (sender, answer) = channel();
        let tx = shared.tx.clone();
        thread::spawn(move || {
            // Nobody waits for them once the pane is closed.
            ask(&due, sizes, &|found| {
                let sent = sender.send(found).is_ok();
                sent && tx.send(Event::Wake).is_ok()
            });
        });
        self.answer = Some(answer);
        changed
    }

    fn saved(&self, _: &Shared) -> Value {
        json!({"category": self.category.key(), "region": self.region, "view": self.show.name(),
            "find": self.find})
    }

    fn shows(&self, saved: &Value) -> bool {
        saved["category"] == self.category.key() && saved["region"] == self.region
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, focused: bool, shared: &mut Shared) {
        (self.categories, self.regions) = (TabHits::default(), TabHits::default());
        self.tiles.clear();
        self.placed = Placed::default();
        if area.height < 4 {
            return;
        }
        let row = |y: u16| Rect::new(area.x, area.y + y, area.width, 1);
        let body = Rect::new(area.x, area.y + 2, area.width, area.height - 2);
        let markets = self.markets();
        let searching = !self.find.trim().is_empty() || self.typing;

        // The categories, then the regions, or what's searched for.
        let titles: Vec<String> = (Category::ALL.iter())
            .map(|c| format!("{} {}", c.title().0, c.title().1))
            .collect();
        let active = Category::ALL.iter().position(|c| *c == self.category);
        let (line, hits) = tab_line(&titles, &[], active.unwrap_or(0), row(0));
        frame.render_widget(Paragraph::new(line), row(0));
        if !searching {
            self.categories = hits;
            let regions = library::regions(self.category);
            let titles: Vec<String> = (regions.iter())
                .map(|code| format!("{} {code}", library::region(code).0))
                .collect();
            let active = regions.iter().position(|r| *r == self.region).unwrap_or(0);
            let (line, hits) = tab_line(&titles, &[], active, row(1));
            frame.render_widget(Paragraph::new(line), row(1));
            self.regions = hits;
        } else {
            let cursor = if self.typing { "▏" } else { "" };
            let yahoo = self.yahoo.0 == self.find.trim();
            let found = match markets.len() {
                0 if self.searching.is_some() => "nothing in the library, asking Yahoo…".to_owned(),
                0 if yahoo => "nothing found: ↵ charts it as a symbol".to_owned(),
                0 => "nothing in the library: ↵ charts it as a symbol".to_owned(),
                n if yahoo => format!("{n} found on Yahoo"),
                n if n >= FOUND => format!("the first {n} found"),
                n => format!("{n} found"),
            };
            let line = Line::from(vec![
                Span::styled("/ ", Style::new().fg(theme::accent())),
                Span::raw(format!("{}{cursor}  ", self.find)),
                Span::styled(found, Style::new().fg(MUTED)),
            ]);
            frame.render_widget(Paragraph::new(line), row(1));
        }
        if markets.is_empty() {
            return;
        }
        // How old they are, under them, while they're those kept.
        let body = match self.kept {
            Some(at) if self.show != Show::Deltas => {
                let [body, below] =
                    Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(body);
                let line = Line::styled(kept_line(at, shared.offline), Style::new().fg(MUTED));
                frame.render_widget(Paragraph::new(line), below);
                body
            }
            _ => body,
        };
        match self.show {
            Show::List => self.draw_list(frame, body, focused, &markets),
            Show::Deltas => self.draw_deltas(frame, body, focused, &markets, shared),
            Show::Map => self.draw_map(frame, body, &markets),
        }
    }
}

impl Markets {
    fn draw_list(&mut self, frame: &mut Frame, area: Rect, focused: bool, markets: &[&Market]) {
        let flags = area.width >= 40;
        let rows = (markets.iter())
            .map(|m| {
                let seen = self.seen.get(m.symbol);
                let label = match flags {
                    true => format!("{} {}", flag(m), m.label),
                    false => m.label.to_owned(),
                };
                let price = seen.map_or(Span::raw("·"), |s| {
                    // What was kept from before isn't a move of now.
                    let style = match self.kept {
                        Some(_) => Style::new(),
                        None => self.flashes.style(m.symbol, s.price),
                    };
                    Span::styled(format_price(s.price, s.decimals), style)
                });
                let change = seen.map_or(Line::raw(""), |s| {
                    Line::styled(change_text(s.change, in_points(m)), tint(s.change))
                });
                let spark = seen.map_or(Line::raw(""), |s| {
                    Line::styled(sparkline(&s.spark, 10), tint(s.change))
                });
                vec![
                    Cell::from(label),
                    muted(m.name),
                    right(price),
                    right(change),
                    right(seen.and_then(|s| s.traded).map_or(String::new(), compact)),
                    Cell::from(spark),
                ]
            })
            .collect();
        let since = match self.category {
            Category::Economy => "1y",
            _ => "1d",
        };
        // Yahoo's spark says nothing of what traded: the venues do.
        let traded =
            (markets.iter()).any(|m| self.seen.get(m.symbol).is_some_and(|s| s.traded.is_some()));
        let mut columns = vec![
            (Cell::from(""), Constraint::Min(8), 0),
            (Cell::from(""), Constraint::Min(14), 3),
            (right("price"), Constraint::Length(12), 1),
            (right(since), Constraint::Length(9), 0),
            (right("traded"), Constraint::Length(7), 2),
            (Cell::from(""), Constraint::Length(10), 4),
        ];
        let mut rows: Vec<Vec<Cell>> = rows;
        if !traded {
            columns.remove(4);
            rows.iter_mut().for_each(|row| drop(row.remove(4)));
        }
        self.list.draw(frame, area, focused, columns, rows);
        let first = self.list.state.offset();
        self.shown = first..first + usize::from(self.list.rows.height);
    }

    fn draw_deltas(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        focused: bool,
        markets: &[&Market],
        shared: &Shared,
    ) {
        let moves: Vec<[Option<f64>; 6]> = (markets.iter())
            .map(|m| {
                shared
                    .bars
                    .get(&key(m))
                    .map_or([None; 6], |bars| moves(&bars.bars, in_points(m)))
            })
            .collect();
        // Each column's colors span its own moves, a year's dwarf a day's, and those in points
        // theirs.
        let scale = |points: bool, at: usize| {
            let moved = (moves.iter().zip(markets))
                .filter(|(_, m)| in_points(m) == points)
                .filter_map(|(moves, _)| moves[at]);
            Scale::of(moved, false)
        };
        let scales: Vec<[Scale; 2]> = (0..SPANS.len())
            .map(|at| [scale(false, at), scale(true, at)])
            .collect();
        let across: Vec<String> = SPANS.iter().map(|(name, _)| (*name).to_owned()).collect();
        // Of one width, as the grid puts names at the right: the flags in a column.
        let widest = markets.iter().map(|m| m.label.width()).max().unwrap_or(0);
        let down: Vec<String> = (markets.iter())
            .map(|m| format!("{} {:<widest$}", flag(m), m.label))
            .collect();
        let widest = widest + 3;
        let row = self.list.selected(markets.len()).unwrap_or(0);
        let cell = |(column, row): (usize, usize)| match moves[row][column] {
            Some(change) if in_points(markets[row]) => {
                (format!("{change:+.2}"), scales[column][1].style(change))
            }
            Some(change) => (format!("{change:+.1}%"), scales[column][0].style(change)),
            None if shared.bars.get(&key(markets[row])).is_none() => {
                ("…".to_owned(), Style::new().fg(MUTED))
            }
            None => ("·".to_owned(), Style::new().fg(MUTED)),
        };
        let grid = Grid {
            across: &across,
            down: &down,
            at: (usize::MAX, row),
            focused,
            names: widest as u16 + 1,
            least: 8,
            cell: &cell,
        };
        let notes = Rect { height: 1, ..area };
        let body = Rect {
            y: area.y + 1,
            height: area.height - 1,
            ..area
        };
        let mut scale = vec![Span::styled("down ", Style::new().fg(MUTED))];
        scale.extend(legend(Scale::Around(1.0)));
        scale.push(Span::styled(
            " up, each span on its own scale",
            Style::new().fg(MUTED),
        ));
        frame.render_widget(Paragraph::new(Line::from(scale)), notes);
        if let Some(placed) = grid.place(body) {
            grid.draw(frame, placed);
            self.shown = placed.rows();
            self.placed = placed;
        }
    }

    fn draw_map(&mut self, frame: &mut Frame, area: Rect, markets: &[&'static Market]) {
        let tiled = self.tiled(markets);
        self.tile = self.tile.min(tiled.len().saturating_sub(1));
        let notes = Rect { height: 1, ..area };
        let body = Rect {
            y: area.y + 1,
            height: area.height - 1,
            ..area
        };
        let changes = tiled
            .iter()
            .filter_map(|(m, _)| Some(self.seen.get(m.symbol)?.change));
        let scale = Scale::Around(reach(changes));
        let weights: Vec<f64> = tiled.iter().map(|(_, size)| *size).collect();
        let known = |size: fn(&Seen) -> Option<f64>| {
            (tiled.iter()).any(|(m, _)| self.seen.get(m.symbol).and_then(size).is_some())
        };
        let sized = (known(|s| s.cap), known(|s| s.traded));
        let (worst, best) = scale.ends();
        let mut line = vec![Span::styled(
            format!("{worst:+.1}% "),
            Style::new().fg(MUTED),
        )];
        line.extend(legend(scale));
        let by = match sized {
            (true, _) => "  sized by market value",
            (false, true) => "  sized by what trades in a day",
            (false, false) => "",
        };
        let more = match markets.len() > TILES {
            true => format!(", {TILES} of {}", markets.len()),
            false => String::new(),
        };
        line.push(Span::styled(
            format!(" {best:+.1}%{by}{more}"),
            Style::new().fg(MUTED),
        ));
        frame.render_widget(Paragraph::new(Line::from(line)), notes);
        let buffer = frame.buffer_mut();
        for (rank, rect) in tiles(&weights, body).into_iter().enumerate() {
            if rect.is_empty() {
                continue;
            }
            let (market, _) = tiled[rank];
            let seen = self.seen.get(market.symbol);
            let mut style = match seen {
                Some(seen) => scale.style(seen.change),
                None => scale.style(0.0),
            };
            if rank == self.tile {
                style = style.add_modifier(Modifier::REVERSED);
            }
            buffer.set_style(rect, style);
            let lines = [
                Some(market.label.to_owned()),
                seen.map(|s| change_text(s.change, in_points(market))),
                seen.map(|s| format_price(s.price, s.decimals)),
            ];
            let room = usize::from(rect.width.saturating_sub(1));
            // A name as much as fits, but a number whole or not at all: cut, it reads as another.
            let fits = |(at, text): &(usize, String)| *at == 0 || text.width() <= room;
            let lines = lines.into_iter().flatten().enumerate().filter(fits);
            for (y, (_, text)) in (rect.y..rect.bottom()).zip(lines) {
                let mut wide = 0;
                let text: String = (text.chars())
                    .take_while(|c| {
                        wide += c.width().unwrap_or(0);
                        wide <= room
                    })
                    .collect();
                let bold = match y == rect.y {
                    true => style.add_modifier(Modifier::BOLD),
                    false => style,
                };
                buffer.set_string(rect.x + 1.min(rect.width - 1), y, text, bold);
            }
            self.tiles.push((rank, rect));
        }
    }
}

/// How far either way a map's colors go: as far as all but the farthest tenth of `changes`, which
/// take its ends' colors, so that one coin up 180% leaves the others theirs. A percent at least,
/// so that a quiet day doesn't look like a crash.
fn reach(changes: impl Iterator<Item = f64>) -> f64 {
    let mut far: Vec<f64> = changes.filter(|c| c.is_finite()).map(f64::abs).collect();
    far.sort_by(f64::total_cmp);
    let at = (far.len() * 9 / 10).min(far.len().saturating_sub(1));
    far.get(at).copied().unwrap_or(0.0).max(1.0)
}

/// What the heat map asks the bar cache for.
fn key(market: &Market) -> Key {
    (market.symbol.to_owned(), Interval::D1)
}

/// The flag of a market's country, or as much room for one where it has none.
pub(super) fn flag(market: &Market) -> String {
    let icon = library::region(market.region).0;
    match icon.width() {
        2 => icon,
        _ => "  ".to_owned(),
    }
}

/// The color of a change: none for one that shows as 0.00%.
pub(super) fn tint(change: f64) -> Style {
    let change = if change.abs() < 0.005 { 0.0 } else { change };
    Style::new().fg(ui::direction_color(change))
}

/// The change with an arrow, as a minus is easy to miss in thin fonts: `▲0.15%`, or in points.
pub(super) fn change_text(change: f64, points: bool) -> String {
    let unit = if points { "" } else { "%" };
    match change {
        c if c >= 0.005 => format!("▲{c:.2}{unit}"),
        c if c <= -0.005 => format!("▼{:.2}{unit}", -c),
        _ => format!("0.00{unit}"),
    }
}

/// Whether `symbol` is a yield's or a country's figure, mostly percents themselves, which move
/// by points: inflation from 3.0 to 3.7 is up 0.7, not 23%.
pub(super) fn in_points(market: &Market) -> bool {
    market.sector == "yield" || market.symbol.starts_with("econ:")
}

/// `prices` in `width` blocks from the least to the most, the newest at the right.
pub(super) fn sparkline(prices: &[f64], width: usize) -> String {
    let prices: Vec<f64> = prices.iter().copied().filter(|p| p.is_finite()).collect();
    if prices.len() < 2 {
        return String::new();
    }
    let (least, most) = prices
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, m), &p| {
            (l.min(p), m.max(p))
        });
    let width = width.min(prices.len());
    (0..width)
        .map(|at| {
            // Each block is the last price of its stretch.
            let price = prices[(at + 1) * prices.len() / width - 1];
            let share = match most > least {
                true => (price - least) / (most - least),
                false => 0.5,
            };
            LEVELS[((share * 7.0).round() as usize).min(7)]
        })
        .collect()
}

/// How far the last close is from the one of each of [`SPANS`] back, in percent or in `points`:
/// from the close nearest then, on either side. None where there's none near enough: a month's
/// figures say nothing of a day.
fn moves(bars: &[Bar], points: bool) -> [Option<f64>; 6] {
    // The day a bar is of: many open the evening before in UTC.
    let closes: Vec<(i64, f64)> = (bars.iter())
        .filter(|bar| points || bar.close.0 > 0)
        .map(|bar| ((bar.ts + 3 * HOUR).div_euclid(DAY), bar.close.to_f64()))
        .collect();
    let Some(&(last_day, last)) = closes.last() else {
        return [None; 6];
    };
    SPANS.map(|(_, back)| {
        let (then, near) = match back {
            Some(days) => (last_day - days, 4.max(days / 8)),
            None => (days_from_civil(civil_from_days(last_day).0, 1, 1) - 1, 7),
        };
        let after = closes.partition_point(|(day, _)| *day <= then);
        let (day, close) = ([after.checked_sub(1), Some(after)].into_iter().flatten())
            .filter(|&at| at + 1 < closes.len())
            .map(|at| closes[at])
            .min_by_key(|(day, _)| (day - then).abs())?;
        let change = match points {
            true => last - close,
            false => (last / close - 1.0) * 100.0,
        };
        ((day - then).abs() <= near).then_some(change)
    })
}

/// Where each of `weights`' tiles goes in `area`, in their order, the largest first: squarified,
/// as Bruls, Huizing and van Wijk lay them out, so each is as near a square as can be. A cell is
/// taken to be twice as tall as it is wide. A tile too small for a cell is empty.
fn tiles(weights: &[f64], area: Rect) -> Vec<Rect> {
    let total: f64 = weights.iter().filter(|w| **w > 0.0).sum();
    if total <= 0.0 || area.is_empty() {
        return vec![Rect::default(); weights.len()];
    }
    let (width, height) = (f64::from(area.width), f64::from(area.height) * 2.0);
    let areas: Vec<f64> = (weights.iter())
        .map(|w| w.max(0.0) * width * height / total)
        .collect();
    let mut placed = vec![(0.0, 0.0, 0.0, 0.0); weights.len()];
    let (mut x, mut y, mut w, mut h) = (0.0, 0.0, width, height);
    let mut start = 0;
    // How far from square a strip of `row` along `side` makes its worst tile.
    let worst = |row: &[f64], side: f64| {
        let sum: f64 = row.iter().sum();
        let (most, least) =
            (row.iter()).fold((0.0_f64, f64::INFINITY), |(m, l), &a| (m.max(a), l.min(a)));
        (side * side * most / (sum * sum)).max(sum * sum / (side * side * least))
    };
    while start < areas.len() {
        let side = w.min(h);
        let mut end = start + 1;
        while end < areas.len()
            && areas[end] > 0.0
            && worst(&areas[start..=end], side) <= worst(&areas[start..end], side)
        {
            end += 1;
        }
        let sum: f64 = areas[start..end].iter().sum();
        if w >= h {
            // A column at the left.
            let across = if h > 0.0 { sum / h } else { 0.0 };
            let mut at = y;
            for i in start..end {
                let tall = if across > 0.0 { areas[i] / across } else { 0.0 };
                placed[i] = (x, at, across, tall);
                at += tall;
            }
            (x, w) = (x + across, w - across);
        } else {
            // A row at the top.
            let tall = if w > 0.0 { sum / w } else { 0.0 };
            let mut at = x;
            for i in start..end {
                let across = if tall > 0.0 { areas[i] / tall } else { 0.0 };
                placed[i] = (at, y, across, tall);
                at += across;
            }
            (y, h) = (y + tall, h - tall);
        }
        start = end;
    }
    // Rounded edge by edge, so that tiles side by side meet.
    let snap = |at: f64, most: u16| (at.round().max(0.0) as u16).min(most);
    (placed.into_iter())
        .map(|(x, y, w, h)| {
            let (left, right) = (snap(x, area.width), snap(x + w, area.width));
            let (top, bottom) = (snap(y / 2.0, area.height), snap((y + h) / 2.0, area.height));
            Rect::new(area.x + left, area.y + top, right - left, bottom - top)
        })
        .collect()
}

/// Sends the prices of `markets` now, a source's at a time as each answers, the slowest last, until
/// `send` fails: Yahoo's 20 a request, and each venue's in one. With `sizes`, Yahoo's quotes
/// instead, all in one, for what each is worth, without their sparklines and their hours.
pub(super) fn ask(
    markets: &[&'static Market],
    sizes: bool,
    send: &dyn Fn(Vec<(&'static str, Seen)>) -> bool,
) {
    let ours = |symbol: &str| {
        markets
            .iter()
            .find(|m| m.symbol == symbol)
            .map(|m| m.symbol)
    };
    let (venues, yahoos): (Vec<&Market>, Vec<&Market>) =
        markets.iter().partition(|m| m.symbol.contains(':'));
    // A yield's and a figure's by points: what it was from what it's up, in percent.
    let send = |mut found: Vec<(&'static str, Seen)>| {
        for (symbol, seen) in &mut found {
            if markets.iter().any(|m| m.symbol == *symbol && in_points(m)) {
                let was = seen.price / (1.0 + seen.change / 100.0);
                seen.change = Some(seen.price - was)
                    .filter(|p| p.is_finite())
                    .unwrap_or(0.0);
                seen.decimals = seen.decimals.min(3);
            }
        }
        send(found)
    };
    let mut found = Vec::new();
    if sizes {
        let symbols: Vec<&str> = yahoos.iter().map(|m| m.symbol).collect();
        for quote in yahoo::quote(&symbols).unwrap_or_default() {
            let Some(symbol) = ours(&quote.symbol) else {
                continue;
            };
            let traded = quote.volume.map(|volume| volume * quote.price);
            let seen = Seen {
                price: quote.price,
                decimals: quote.decimals,
                change: quote.change,
                cap: quote.market_cap,
                traded,
                spark: Vec::new(),
                open: quote.open,
                hours: None,
            };
            found.push((symbol, seen));
        }
    } else if !yahoos.is_empty() {
        let watch: Vec<Watch> = yahoos.iter().map(|m| watch(m)).collect();
        let quotes = yahoo::quotes(&watch, yahoo::D1).map(|q| q.0);
        for quote in quotes.unwrap_or_default() {
            let Some(symbol) = ours(&quote.symbol) else {
                continue;
            };
            let seen = Seen {
                price: quote.price,
                decimals: quote.decimals,
                change: quote.change,
                cap: None,
                traded: None,
                spark: quote.chart.iter().map(|point| point.1).collect(),
                open: quote.open,
                hours: quote.hours,
            };
            found.push((symbol, seen));
        }
    }
    if !send(std::mem::take(&mut found)) {
        return;
    }
    let mut sources: Vec<&str> = (venues.iter())
        .filter_map(|m| m.symbol.split_once(':').map(|(venue, _)| venue))
        .collect();
    sources.sort_unstable();
    sources.dedup();
    for source in sources {
        for ticker in listings::tickers(source).unwrap_or_default() {
            let Some(symbol) = ours(&ticker.symbol) else {
                continue;
            };
            let seen = Seen {
                price: ticker.price,
                decimals: ticker.decimals(),
                change: ticker.change,
                cap: None,
                traded: Some(ticker.turnover).filter(|t| *t > 0.0),
                open: true,
                ..Seen::default()
            };
            found.push((symbol, seen));
        }
        if !send(std::mem::take(&mut found)) {
            return;
        }
    }
}

/// `a`: puts `market` on the watchlist.
pub(super) fn add(market: &Market) -> Cmd {
    match market.symbol.split_once(':') {
        Some((venue, _)) => Cmd::Say(format!(
            "The watchlist takes Yahoo's symbols: {} is {venue}'s",
            market.label
        )),
        None => Cmd::Watch(watch(market)),
    }
}

fn watch(market: &Market) -> Watch {
    Watch {
        symbol: market.symbol.into(),
        label: market.label.into(),
        name: market.name.into(),
    }
}

/// How many `fetch --library` fetched or found up to date.
fn fetched(said: &str) -> Result<usize, String> {
    Ok(said.lines().filter(|line| line.starts_with('[')).count())
}

#[cfg(test)]
mod tests {
    use quantika_core::{Price, Qty};

    use super::*;

    #[test]
    fn a_live_price_moves_the_change_from_the_same_price_in_percent_or_points() {
        let mut seen = Seen {
            price: 110.0,
            change: 10.0,
            spark: vec![100.0, 110.0],
            ..Seen::default()
        };
        seen.heard(99.0, false);
        assert!((seen.change - -1.0).abs() < 1e-9, "{}", seen.change);
        assert_eq!(seen.spark, [100.0, 99.0]);
        // A yield's, in points: 4.25 up 0.05 is 4.30 up 0.10.
        let mut rate = Seen {
            price: 4.25,
            change: 0.05,
            ..Seen::default()
        };
        rate.heard(4.30, true);
        assert!((rate.change - 0.10).abs() < 1e-9, "{}", rate.change);
    }

    #[test]
    fn tiles_fill_the_map_once_each_cell() {
        let area = Rect::new(3, 2, 47, 13);
        for weights in [
            vec![5.0, 3.0, 2.0, 1.0, 1.0, 0.5],
            vec![1.0; 9],
            vec![100.0, 1.0],
        ] {
            let placed = tiles(&weights, area);
            assert_eq!(placed.len(), weights.len());
            let mut covered = vec![0; usize::from(area.width * area.height)];
            for rect in &placed {
                assert!(
                    area.contains(rect.as_position()) || rect.is_empty(),
                    "{rect:?}"
                );
                for y in rect.top()..rect.bottom() {
                    for x in rect.left()..rect.right() {
                        covered[usize::from((y - area.y) * area.width + x - area.x)] += 1;
                    }
                }
            }
            assert!(covered.iter().all(|&n| n == 1), "{weights:?}: {placed:?}");
        }
        // The biggest gets the most, and nine of a size about as much each, none long and thin:
        // a cell is twice as tall as it's wide.
        let placed = tiles(&[5.0, 3.0, 2.0], area);
        let cells = |r: &Rect| f64::from(r.width) * f64::from(r.height);
        assert!(cells(&placed[0]) > cells(&placed[1]) && cells(&placed[1]) > cells(&placed[2]));
        let even = tiles(&[1.0; 9], Rect::new(0, 0, 60, 15));
        for rect in &even {
            let (wide, tall) = (f64::from(rect.width), 2.0 * f64::from(rect.height));
            assert!((cells(rect) - 100.0).abs() <= 15.0, "{even:?}");
            assert!(wide.max(tall) / wide.min(tall) <= 2.0, "{even:?}");
        }
        assert!(
            tiles(&[1.0, 2.0], Rect::default())
                .iter()
                .all(|r| r.is_empty())
        );
        assert!(tiles(&[0.0, 0.0], area).iter().all(|r| r.is_empty()));
    }

    fn daily(days: &[(i64, f64)]) -> Vec<Bar> {
        (days.iter())
            .map(|&(day, close)| Bar {
                ts: day * DAY + 14 * HOUR,
                open: Price::from_f64(close),
                high: Price::from_f64(close),
                low: Price::from_f64(close),
                close: Price::from_f64(close),
                volume: Qty::from_f64(1.0),
            })
            .collect()
    }

    #[test]
    fn moves_are_from_the_close_nearest_then() {
        let day = |y, m, d| days_from_civil(y, m, d);
        // Every weekday from December 2025 to Wednesday 2026-12-23, up by 1 a day.
        let mut closes = Vec::new();
        for d in day(2025, 12, 1)..=day(2026, 12, 23) {
            // 1970-01-01 was a Thursday: 2 and 3 are Saturdays and Sundays.
            if !matches!(d.rem_euclid(7), 2 | 3) {
                closes.push((d, 100.0 + closes.len() as f64));
            }
        }
        let last = closes.last().unwrap().1;
        let on = |d: i64| closes.iter().find(|c| c.0 == d).unwrap().1;
        let from = |then: f64| Some((last / then - 1.0) * 100.0);
        let today = day(2026, 12, 23);
        let got = moves(&daily(&closes), false);
        assert_eq!(got[0], from(on(today - 1)));
        assert_eq!(got[1], from(on(today - 7)));
        assert_eq!(got[2], from(on(day(2026, 11, 23))));
        assert_eq!(
            got[4],
            from(on(day(2025, 12, 31))),
            "YTD, from the last close of 2025"
        );
        assert_eq!(got[5], from(on(day(2025, 12, 23))));
        // A month's figures say nothing of a day or a week, but do of a month and more.
        let months: Vec<(i64, f64)> = (1..=12)
            .map(|m| (day(2026, m, 1), 100.0 + f64::from(m)))
            .collect();
        let got = moves(&daily(&months), false);
        let from = |then: f64| Some((112.0 / then - 1.0) * 100.0);
        assert_eq!(
            got[..5],
            [None, None, from(111.0), from(109.0), from(101.0)]
        );
        assert_eq!(moves(&[], false), [None; 6]);
        // A rate's, by points, and below zero too.
        let rates = [(day(2026, 11, 1), -0.5), (day(2026, 12, 1), 0.25)];
        assert_eq!(moves(&daily(&rates), true)[2], Some(0.75));
    }

    #[test]
    fn a_sparkline_goes_from_the_least_to_the_most() {
        let all: Vec<f64> = (1..=8).map(f64::from).collect();
        assert_eq!(sparkline(&all, 8), "▁▂▃▄▅▆▇█");
        // Each block is its stretch's last.
        assert_eq!(sparkline(&[1.0, 3.0, 2.0, 4.0], 2), "▆█");
        assert_eq!(sparkline(&[5.0, 5.0, 5.0], 3), "▅▅▅");
        assert_eq!(sparkline(&[1.0], 10), "");
        assert_eq!(sparkline(&[1.0, f64::NAN, 2.0], 10), "▁█");
    }

    #[test]
    fn a_map_s_colors_reach_past_all_but_the_farthest_tenth() {
        let changes = (1..=19).map(f64::from).chain([-180.0]);
        assert_eq!(reach(changes), 19.0);
        assert_eq!(reach([0.2, -0.3].into_iter()), 1.0, "a percent at least");
        assert_eq!(reach(std::iter::empty()), 1.0);
    }

    #[test]
    fn what_a_quote_lacks_is_kept_from_before() {
        let mut seen = Seen {
            spark: vec![1.0, 2.0],
            cap: Some(5.0),
            ..Seen::default()
        };
        seen.update(Seen {
            price: 3.0,
            ..Seen::default()
        });
        assert_eq!(
            (seen.price, seen.spark.len(), seen.cap),
            (3.0, 2, Some(5.0))
        );
        assert_eq!(
            [
                change_text(0.152, false),
                change_text(-2.0, false),
                change_text(0.001, false),
                change_text(0.7, true)
            ],
            ["▲0.15%", "▼2.00%", "0.00%", "▲0.70"]
        );
    }
}
