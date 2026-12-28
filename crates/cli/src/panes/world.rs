//! World board: every kind of market at once. Over it the main stock exchanges, open or shut and
//! until when; then a block for each part of the world's indices, the currencies, the rates, the
//! coins, the commodities and the volatility, with as many of its markets as fit, the most
//! important first. A block's title opens the library's whole list in the board's place, as the
//! Markets pane shows it.

use std::collections::HashMap;
use std::sync::LazyLock;
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind};
use quantika_core::time::{HOUR, MINUTE, now};
use quantika_core::{Interval, Ts};
use quantika_data::library::{self, Category, Market};
use quantika_data::yahoo::{self, format_price};
use quantika_run::prices;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use serde_json::{Value, json};
use unicode_width::UnicodeWidthStr;

use super::markets::{
    self, Markets, Seen, change_text, flag, from_json, in_points, sparkline, tint, to_json,
};
use super::{Action, Cmd, Flashes, Shared, View, keep, kept, kept_line};
use crate::app::Event;
use crate::theme::{self, MUTED};
use crate::ui::{self, Clicks};

/// A block of the board.
struct Block {
    icon: &'static str,
    title: &'static str,
    /// What its title opens: a category of the library, in a region.
    list: (Category, &'static str),
    /// What it shows, the most important first.
    symbols: &'static [&'static str],
}

/// The blocks, in the order they're read. Where they don't all fit, the last ones don't show.
const BLOCKS: [Block; 12] = [
    Block {
        icon: "∑",
        title: "Americas",
        list: (Category::Indices, "US"),
        symbols: &[
            "^GSPC",
            "^IXIC",
            "^DJI",
            "^NDX",
            "^RUT",
            "^GSPTSE",
            "^BVSP",
            "^MXX",
            "^SOX",
            "^BKX",
            "ICOLCAP.CL",
            "^SP400",
            "^DJT",
            "^NYA",
            "^W5000",
        ],
    },
    Block {
        icon: "∑",
        title: "Europe",
        list: (Category::Indices, "EU"),
        symbols: &[
            "^STOXX50E",
            "^GDAXI",
            "^FTSE",
            "^FCHI",
            "^IBEX",
            "FTSEMIB.MI",
            "^SSMI",
            "^AEX",
            "^STOXX",
            "^OMX",
            "^BFX",
            "OSEBX.OL",
            "^OMXC25",
            "WIG20.WA",
            "XU100.IS",
            "GD.AT",
        ],
    },
    Block {
        icon: "∑",
        title: "Asia-Pacific",
        list: (Category::Indices, "JP"),
        symbols: &[
            "^N225",
            "^HSI",
            "000001.SS",
            "^KS11",
            "^NSEI",
            "^AXJO",
            "^TWII",
            "^STI",
            "000300.SS",
            "HSTECH.HK",
            "^BSESN",
            "^JKSE",
            "^KLSE",
            "^SET.BK",
            "^NZ50",
            "PSEI.PS",
        ],
    },
    Block {
        icon: "◎",
        title: "Futures",
        list: (Category::Futures, "index"),
        symbols: &[
            "ES=F", "NQ=F", "YM=F", "RTY=F", "NKD=F", "ZN=F", "ZB=F", "BTC=F", "GD=F",
        ],
    },
    Block {
        icon: "↔",
        title: "Currencies",
        list: (Category::Forex, "EU"),
        symbols: &[
            "DX-Y.NYB", "EURUSD=X", "JPY=X", "GBPUSD=X", "CHF=X", "AUDUSD=X", "CAD=X", "NZDUSD=X",
            "CNY=X", "INR=X", "MXN=X", "BRL=X", "KRW=X", "EURGBP=X", "EURJPY=X", "TRY=X",
        ],
    },
    Block {
        icon: "%",
        title: "Bonds & rates",
        list: (Category::Bonds, "US"),
        symbols: &[
            "^IRX",
            "2YY=F",
            "^FVX",
            "^TNX",
            "^TYX",
            "curve:DE10Y",
            "curve:GB10Y",
            "curve:JP10Y",
            "curve:CN10Y",
            "curve:CA10Y",
            "curve:AU10Y",
            "curve:EU10Y",
            "curve:NO10Y",
        ],
    },
    Block {
        icon: "₿",
        title: "Crypto",
        list: (Category::Crypto, "binance"),
        symbols: &[
            "BTC-USD", "ETH-USD", "XRP-USD", "BNB-USD", "SOL-USD", "DOGE-USD", "TRX-USD",
            "ADA-USD", "LINK-USD", "AVAX-USD", "LTC-USD",
        ],
    },
    Block {
        icon: "ϟ",
        title: "Energy",
        list: (Category::Commodities, "energy"),
        symbols: &["CL=F", "BZ=F", "NG=F", "TTF=F", "RB=F", "HO=F"],
    },
    Block {
        icon: "◆",
        title: "Metals",
        list: (Category::Commodities, "metals"),
        symbols: &["GC=F", "SI=F", "HG=F", "PL=F", "PA=F", "ALI=F", "HRC=F"],
    },
    Block {
        icon: "≋",
        title: "Volatility",
        list: (Category::Volatility, "US"),
        symbols: &[
            "^VIX",
            "^VVIX",
            "^VXN",
            "^OVX",
            "^GVZ",
            "^SKEW",
            "^NKVI.OS",
            "^INDIAVIX",
            "^AXVI",
            "^VIX9D",
            "^VIX3M",
            "^COR1M",
        ],
    },
    Block {
        icon: "∑",
        title: "Middle East & Africa",
        list: (Category::Indices, "SA"),
        symbols: &[
            "^TASI.SR",
            "TA35.TA",
            "^J200.JO",
            "^CASE30",
            "FADGI.FGI",
            "DFMGI.AE",
            "^GNRI.QA",
            "^BKP.KW",
        ],
    },
    Block {
        icon: "♣",
        title: "Agriculture",
        list: (Category::Commodities, "grains"),
        symbols: &[
            "ZC=F", "ZW=F", "ZS=F", "KC=F", "SB=F", "CC=F", "CT=F", "LE=F", "OJ=F", "HE=F", "ZR=F",
            "LBR=F",
        ],
    },
];

/// The main stock exchanges by their clocks, each known by an index of the board's, and how many
/// matter more, for where they don't all fit.
const EXCHANGES: [(&str, &str, usize); 12] = [
    ("Sydney", "^AXJO", 7),
    ("Tokyo", "^N225", 2),
    ("Seoul", "^KS11", 9),
    ("Shanghai", "000001.SS", 5),
    ("Hong Kong", "^HSI", 4),
    ("Singapore", "^STI", 11),
    ("Mumbai", "^NSEI", 6),
    ("Riyadh", "^TASI.SR", 10),
    ("Frankfurt", "^GDAXI", 3),
    ("London", "^FTSE", 1),
    ("São Paulo", "^BVSP", 8),
    ("New York", "^GSPC", 0),
];
/// How wide one is, as `closes 5h 05m` is under it, and what's between two.
const EXCHANGE: u16 = 13;
const GAP: u16 = 2;

/// How many blocks can go side by side, with no row of them short of some.
const ACROSS: [u16; 6] = [1, 2, 3, 4, 6, 12];
/// How wide a block is at least for its markets' charts of the day, and for just their prices.
const CHARTED: u16 = 38;
const NARROW: u16 = 27;
/// How many markets a block shows before it's worth making them wider.
const ENOUGH: u16 = 6;
/// The narrowest chart, and the widest.
const SPARK: (usize, usize) = (5, 20);

/// How often prices are asked for, all in one request to Yahoo; then the charts of the day and the
/// sessions, which take one for each 20 markets; and the yields that central banks publish.
const PRICES: Duration = Duration::from_secs(5);
const CHARTS: Duration = Duration::from_secs(300);
const YIELDS: Duration = Duration::from_secs(3600);
/// How long to wait instead after an answer with nothing in it.
const FAILED: Duration = Duration::from_secs(30);
/// How often what's shown is kept, to open on.
const KEEPS: Duration = Duration::from_secs(60);
const KEPT: &str = "world";

/// The blocks' markets: the library's, and Yahoo's coins, which only the watchlist's defaults have.
static MARKETS: LazyLock<Vec<Vec<&'static Market>>> = LazyLock::new(|| {
    let coin = |symbol: &'static str| -> &'static Market {
        let known = yahoo::defaults().find(|market| market.1 == symbol);
        let (label, _, name) = known.copied().unwrap_or((symbol, symbol, symbol));
        Box::leak(Box::new(Market {
            category: Category::Crypto,
            region: "",
            symbol,
            label,
            name,
            sector: "",
            place: 0,
        }))
    };
    let of = |symbol: &&'static str| library::find(symbol).unwrap_or_else(|| coin(symbol));
    (BLOCKS.iter())
        .map(|block| block.symbols.iter().map(of).collect())
        .collect()
});

/// The Markets pane's keys, after the one that goes back from a block's list to the board.
const LISTED: [Action; markets::ACTIONS.len() + 1] = {
    let mut all = [("Esc Board", KeyCode::Esc); markets::ACTIONS.len() + 1];
    let mut at = 0;
    while at < markets::ACTIONS.len() {
        all[at + 1] = markets::ACTIONS[at];
        at += 1;
    }
    all
};

/// A line of the board: a block's title, or one of its markets.
type Spot = (usize, Option<usize>);

/// What's asked for again and again, on its own.
struct Ask {
    every: Duration,
    /// Yahoo's quotes, or their charts and sessions; or with neither, the yields.
    quotes: bool,
    yields: bool,
    /// When it's asked next: at once, the first time.
    next: Option<Instant>,
    answer: Option<Receiver<Vec<(&'static str, Seen)>>>,
}

pub struct Board {
    at: Spot,
    /// The whole list of a block, in the board's place.
    list: Option<Markets>,
    seen: HashMap<&'static str, Seen>,
    flashes: Flashes,
    asks: [Ask; 3],
    /// Whether it looked for what was kept, and when that was, until more comes.
    looked: bool,
    kept: Option<i64>,
    /// When it last kept what it shows.
    keeps: Option<Instant>,
    /// The minute it is, which the exchanges' countdowns are by.
    minute: Ts,
    /// How many blocks are side by side, how many markets each shows, and where each line is, as
    /// last drawn.
    across: usize,
    shown: Vec<usize>,
    placed: Vec<(Rect, Spot)>,
    clicks: Clicks<Spot>,
}

impl Default for Board {
    fn default() -> Board {
        let ask = |every, quotes, yields| Ask {
            every,
            quotes,
            yields,
            next: None,
            answer: None,
        };
        Board {
            at: (0, Some(0)),
            list: None,
            seen: HashMap::new(),
            flashes: Flashes::default(),
            asks: [
                ask(PRICES, true, false),
                ask(CHARTS, false, false),
                ask(YIELDS, false, true),
            ],
            looked: false,
            kept: None,
            keeps: None,
            minute: 0,
            across: 1,
            shown: Vec::new(),
            placed: Vec::new(),
            clicks: Clicks::default(),
        }
    }
}

impl Board {
    fn selected(&self) -> Option<&'static Market> {
        MARKETS[self.at.0].get(self.at.1?).copied()
    }

    /// Goes `down` a line, or up, to the block under or over it from the last or the title.
    fn step(&mut self, down: bool) {
        let (block, row) = self.at;
        let shown = |block: usize| self.shown.get(block).copied();
        let last = |block: usize| Some((block, shown(block)?.checked_sub(1)));
        let next = match (down, row) {
            (true, None) if shown(block) > Some(0) => Some((block, Some(0))),
            (true, Some(row)) if shown(block) > Some(row + 1) => Some((block, Some(row + 1))),
            (true, _) => shown(block + self.across).map(|_| (block + self.across, None)),
            (false, Some(0)) => Some((block, None)),
            (false, Some(row)) => Some((block, Some(row - 1))),
            (false, None) => block.checked_sub(self.across).and_then(last),
        };
        self.at = next.unwrap_or(self.at);
    }

    /// Goes to the block beside, on the same line of it or its last.
    fn aside(&mut self, by: isize) {
        let (block, row) = self.at;
        let next = block.wrapping_add_signed(by);
        if next / self.across == block / self.across
            && let Some(&shown) = self.shown.get(next)
        {
            let row = row.and_then(|row| Some(row.min(shown.checked_sub(1)?)));
            self.at = (next, row);
        }
    }

    /// `l`, or Enter on a title: the library's whole list of the block selected.
    fn open_list(&mut self) {
        let (category, region) = BLOCKS[self.at.0].list;
        let list = json!({"category": category.key(), "region": region, "view": "list"});
        self.list = Some(Markets::open(&list));
    }

    fn act(&mut self, code: KeyCode) -> Cmd {
        match (code, self.selected()) {
            (KeyCode::Char('l'), _) | (KeyCode::Enter, None) => {
                self.open_list();
                Cmd::None
            }
            (KeyCode::Enter | KeyCode::Char('b'), Some(_)) => Cmd::Order,
            (KeyCode::Char('c'), Some(m)) => Cmd::Chart(m.symbol.to_owned(), None, true),
            (KeyCode::Char('a'), Some(m)) => markets::add(m),
            (KeyCode::Char('f'), Some(m)) => Cmd::Fetch(m.symbol.to_owned(), Interval::D1),
            _ => Cmd::None,
        }
    }

    /// Takes the answers that have come. Returns whether any had something.
    fn take(&mut self) -> bool {
        let mut came = false;
        for ask in &mut self.asks {
            let Some(Ok(found)) = ask.answer.as_ref().map(Receiver::try_recv) else {
                continue;
            };
            ask.answer = None;
            if found.is_empty() {
                ask.next = Some(Instant::now() + FAILED);
            }
            for (symbol, seen) in found {
                self.seen.entry(symbol).or_default().update(seen);
                came = true;
            }
        }
        came
    }

    /// Asks for what's due.
    fn ask(&mut self, shared: &Shared) {
        for ask in &mut self.asks {
            let due = ask.next.is_none_or(|next| Instant::now() >= next);
            if ask.answer.is_some() || !due {
                continue;
            }
            ask.next = Some(Instant::now() + ask.every);
            let (sender, answer) = channel();
            ask.answer = Some(answer);
            let (quotes, yields, tx) = (ask.quotes, ask.yields, shared.tx.clone());
            thread::spawn(move || {
                let of = |market: &&'static Market| market.symbol.contains(':') == yields;
                let asked: Vec<_> = MARKETS.iter().flatten().copied().filter(of).collect();
                let found = std::cell::RefCell::new(Vec::new());
                markets::ask(&asked, quotes, &|some| {
                    found.borrow_mut().extend(some);
                    true
                });
                // Nobody waits for them once the pane is closed.
                if sender.send(found.into_inner()).is_ok() {
                    let _ = tx.send(Event::Wake);
                }
            });
        }
    }

    /// An exchange's line under its name: until when it's open, or shut. None before its index's
    /// session is known.
    fn turns(seen: &Seen, symbol: &str, now: Ts) -> Option<String> {
        let (start, end, zone) = seen.hours?;
        Some(match (seen.open, (start..end).contains(&now)) {
            (true, true) => format!("closes {}", span(end - now)),
            // Its next session's hours come with the next charts.
            (true, false) => "open".to_owned(),
            (false, _) => match prices::opens(symbol, now, || Some((start, zone))) {
                Some(at) if at > now => format!("opens {}", span(at - now)),
                _ => "shut".to_owned(),
            },
        })
    }

    /// The exchanges that fit, the ones that matter most, by their clocks.
    fn draw_exchanges(&self, frame: &mut Frame, area: Rect) {
        let fit = usize::from((area.width + GAP) / (EXCHANGE + GAP));
        let shown = EXCHANGES.iter().filter(|(_, _, over)| *over < fit);
        for (at, (name, symbol, _)) in (0..).zip(shown) {
            let seen = self.seen.get(symbol);
            let (dot, color) = match seen {
                Some(seen) if seen.open => ("● ", theme::accent()),
                _ => ("○ ", MUTED),
            };
            let turns = seen.and_then(|seen| Self::turns(seen, symbol, now()));
            let x = area.x + at * (EXCHANGE + GAP);
            let place = |y| Rect::new(x, area.y + y, EXCHANGE, 1).intersection(area);
            let name = [Span::styled(dot, color), Span::raw(*name)];
            frame.render_widget(Line::from_iter(name), place(0));
            let turns = Line::styled(turns.unwrap_or_default(), MUTED);
            frame.render_widget(turns, place(1));
        }
    }

    fn draw_block(&mut self, frame: &mut Frame, area: Rect, block: usize, focused: bool) {
        let line = |y: usize| Rect::new(area.x, area.y + y as u16, area.width, 1);
        let Block { icon, title, .. } = &BLOCKS[block];
        let title = Line::from(vec![
            Span::styled(format!("{icon} "), theme::accent()),
            Span::styled(*title, Modifier::BOLD),
            Span::styled(" ›", MUTED),
        ]);
        frame.render_widget(title, line(0));
        self.placed.push((line(0), (block, None)));

        let room = usize::from(area.height.saturating_sub(1));
        let markets = &MARKETS[block][..MARKETS[block].len().min(room)];
        self.shown.push(markets.len());
        let texts: Vec<[String; 2]> = (markets.iter())
            .map(|m| match self.seen.get(m.symbol) {
                Some(seen) => [
                    format_price(seen.price, seen.decimals),
                    change_text(seen.change, in_points(m)),
                ],
                None => ["·".to_owned(), String::new()],
            })
            .collect();
        let widest = |at: usize| texts.iter().map(|text| text[at].width()).max().unwrap_or(0);
        let (price, change) = (widest(0), widest(1));
        let label = markets.iter().map(|m| m.label.width()).max().unwrap_or(0);
        let flags = markets.iter().any(|m| !flag(m).trim().is_empty());
        let rest = usize::from(flags) * 3 + label + price + change + 2;
        // Of one width in the whole block, or none.
        let spark = usize::from(area.width).saturating_sub(rest + 1);
        let spark = spark.min(SPARK.1) * usize::from(spark >= SPARK.0);
        for (row, (market, [price_text, change_text])) in markets.iter().zip(&texts).enumerate() {
            let seen = self.seen.get(market.symbol);
            let mut style = match seen {
                Some(seen) if seen.open => Style::new(),
                _ => Style::new().fg(MUTED),
            };
            // What was kept from before isn't a move of now.
            if let Some(seen) = seen.filter(|_| self.kept.is_none()) {
                style = style.patch(self.flashes.style(market.symbol, seen.price));
            }
            let tint = seen.map_or(Style::new(), |seen| tint(seen.change));
            let chart = seen.map_or(String::new(), |seen| sparkline(&seen.spark, spark));
            let left = usize::from(area.width).saturating_sub(rest);
            let mut spans = Vec::with_capacity(8);
            if flags {
                spans.push(Span::raw(format!("{} ", flag(market))));
            }
            spans.extend([
                Span::raw(format!("{:<label$}", market.label)),
                Span::styled(format!("{chart:>left$} "), tint),
                Span::raw(" ".repeat(price - price_text.width())),
                Span::styled(price_text.as_str(), style),
                Span::styled(format!(" {change_text:>change$}"), tint),
            ]);
            frame.render_widget(Line::from(spans), line(row + 1));
            self.placed.push((line(row + 1), (block, Some(row))));
        }
        if self.at.0 == block {
            let down = self.at.1.map_or(0, |row| row + 1);
            ui::select(frame.buffer_mut(), area, down, focused);
        }
    }
}

/// How many blocks go side by side in `width` by `height` cells, and how many rows of them: as
/// many as have room for charts, or if each would show too few markets, as many as fit.
fn grid(width: u16, height: u16) -> (u16, u16) {
    let fit = |least: u16| {
        let fits = ACROSS.iter().rev().find(|across| width / **across >= least);
        fits.copied().unwrap_or(1)
    };
    let rows = |across: u16| BLOCKS.len() as u16 / across;
    let across = match height / rows(fit(CHARTED)) > ENOUGH {
        true => fit(CHARTED),
        false => fit(NARROW),
    };
    // A block is a title and two markets at least.
    (across, rows(across).min(height / 3).max(1))
}

/// How long `ts` is, in as few cells as its countdown has: `2d 16h`, `5h 05m` or `12m`.
fn span(ts: Ts) -> String {
    match (ts / HOUR, ts % HOUR / MINUTE) {
        (0, minutes) => format!("{minutes}m"),
        (hours @ ..48, minutes) => format!("{hours}h {minutes:02}m"),
        (hours, _) => format!("{}d {}h", hours / 24, hours % 24),
    }
}

impl View for Board {
    fn key(&self) -> &'static str {
        "world"
    }

    fn market(&self, shared: &Shared) -> Option<String> {
        match &self.list {
            Some(list) => list.market(shared),
            None => Some(self.selected()?.symbol.to_owned()),
        }
    }

    fn title(&self, shared: &Shared) -> String {
        match (&self.list, self.kept) {
            (Some(list), _) => list.title(shared),
            (None, Some(at)) => format!("World board · {}", kept_line(at, shared.offline)),
            (None, None) => "World board".to_owned(),
        }
    }

    fn actions(&self) -> &'static [Action] {
        use KeyCode::{Char, Enter};
        match self.list {
            Some(_) => &LISTED,
            None => &[
                ("↵ Buy or sell", Enter),
                ("c Chart", Char('c')),
                ("l Whole list", Char('l')),
                ("a Watch", Char('a')),
                ("f Fetch", Char('f')),
            ],
        }
    }

    fn hints(&self, shared: &Shared) -> Option<&'static str> {
        self.list.as_ref()?.hints(shared)
    }

    /// The arrows go from market to market and block to block. ↵ trades the one selected, or on a
    /// title opens its list, which Esc leaves.
    fn on_key(&mut self, key: KeyEvent, shared: &mut Shared) -> Cmd {
        if let Some(list) = &mut self.list {
            if key.code == KeyCode::Esc && !list.searches() {
                self.list = None;
                return Cmd::None;
            }
            return list.on_key(key, shared);
        }
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => self.step(true),
            KeyCode::Up | KeyCode::Char('k') => self.step(false),
            KeyCode::Right => self.aside(1),
            KeyCode::Left => self.aside(-1),
            KeyCode::Home => self.at = (0, Some(0)),
            code => return self.act(code),
        }
        Cmd::None
    }

    /// A click selects a market, a double one trades it, and one on a title opens its list.
    fn on_mouse(&mut self, mouse: MouseEvent, shared: &mut Shared) -> Cmd {
        if let Some(list) = &mut self.list {
            return list.on_mouse(mouse, shared);
        }
        let point = (mouse.column, mouse.row).into();
        let hit = self.placed.iter().find(|(rect, _)| rect.contains(point));
        match (mouse.kind, hit) {
            (MouseEventKind::Down(MouseButton::Left), Some(&(_, spot))) => {
                self.at = spot;
                if spot.1.is_none() || self.clicks.double(spot) {
                    return self.act(KeyCode::Enter);
                }
            }
            (MouseEventKind::ScrollUp, _) => self.step(false),
            (MouseEventKind::ScrollDown, _) => self.step(true),
            _ => {}
        }
        Cmd::None
    }

    fn follows(&self, shared: &Shared) -> Vec<String> {
        match &self.list {
            Some(list) => list.follows(shared),
            None => (MARKETS.iter().flatten())
                .map(|market| market.symbol.to_owned())
                .collect(),
        }
    }

    fn tend(&mut self, shared: &mut Shared) -> bool {
        if let Some(list) = &mut self.list {
            return list.tend(shared);
        }
        let minute = now() / MINUTE;
        let turned = std::mem::replace(&mut self.minute, minute) != minute;
        let markets: Vec<&'static Market> = MARKETS.iter().flatten().copied().collect();
        let heard = markets::hear(&mut self.seen, &markets, &shared.live_prices);
        let mut changed = self.flashes.end() | turned | heard;
        if !std::mem::replace(&mut self.looked, true)
            && let Some((at, kept)) = kept(shared, KEPT)
        {
            for market in MARKETS.iter().flatten() {
                if let Some(seen) = from_json(&kept[market.symbol]) {
                    self.seen.insert(market.symbol, seen);
                    self.kept = Some(at);
                }
            }
            changed = true;
        }
        if self.take() {
            (changed, self.kept) = (true, None);
            if self.keeps.is_none_or(|at| at.elapsed() >= KEEPS) {
                self.keeps = Some(Instant::now());
                let all = self.seen.iter();
                let all = all.map(|(symbol, seen)| ((*symbol).to_owned(), to_json(seen)));
                keep(shared, KEPT, Value::Object(all.collect()));
            }
        }
        if !shared.offline {
            self.ask(shared);
        }
        changed
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, focused: bool, shared: &mut Shared) {
        if let Some(list) = &mut self.list {
            return list.draw(frame, area, focused, shared);
        }
        (self.placed, self.shown) = (Vec::new(), Vec::new());
        if area.height < 3 {
            return;
        }
        let mut body = area;
        if area.height >= 16 {
            self.draw_exchanges(frame, Rect { height: 2, ..area });
            (body.y, body.height) = (area.y + 3, area.height - 3);
        }
        let (across, rows) = grid(body.width, body.height);
        self.across = across.into();
        let blocks = usize::from(across * rows).min(BLOCKS.len());
        // The last market or block of a pane that shrank.
        self.at.0 = self.at.0.min(blocks - 1);
        let edge = |of: u16, at: u16, parts: u16| {
            (u32::from(of) * u32::from(at) / u32::from(parts)) as u16
        };
        for block in 0..blocks {
            let (column, row) = (block as u16 % across, block as u16 / across);
            let (left, right) = (
                edge(body.width, column, across),
                edge(body.width, column + 1, across),
            );
            let (top, bottom) = (
                edge(body.height, row, rows),
                edge(body.height, row + 1, rows),
            );
            let gap = if column + 1 < across { GAP } else { 0 };
            let room = (right - left).saturating_sub(gap);
            let height = bottom - top;
            if block == self.at.0 {
                let most = MARKETS[block].len().min(usize::from(height - 1));
                self.at.1 = self.at.1.map(|row| row.min(most - 1));
            }
            let area = Rect::new(body.x + left, body.y + top, room, height);
            self.draw_block(frame, area, block, focused);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn every_block_s_markets_are_known_and_its_whole_list_is_the_library_s() {
        let coins: HashSet<&str> = yahoo::defaults().map(|market| market.1).collect();
        for (block, markets) in BLOCKS.iter().zip(MARKETS.iter()) {
            let (category, region) = block.list;
            // Its country, or kind, of most importance: the others are tabs there.
            let mut list = library::search(Some(category), Some(region), "");
            assert!(list.next().is_some(), "{}'s list", block.title);
            for symbol in block.symbols {
                assert!(
                    library::find(symbol).is_some() || coins.contains(symbol),
                    "{}: {symbol}",
                    block.title
                );
            }
            assert_eq!(markets.len(), block.symbols.len());
        }
        let all: Vec<&str> = BLOCKS.iter().flat_map(|b| b.symbols).copied().collect();
        let once: HashSet<&&str> = all.iter().collect();
        assert_eq!(once.len(), all.len(), "each market is in one block");
        // The exchanges' indices are the board's, and each has a place of its own among them.
        let mut places: Vec<usize> = EXCHANGES.iter().map(|exchange| exchange.2).collect();
        places.sort_unstable();
        assert!(places.into_iter().eq(0..EXCHANGES.len()));
        assert!(EXCHANGES.iter().all(|(_, symbol, _)| all.contains(symbol)));
    }

    #[test]
    fn the_blocks_go_side_by_side_as_the_pane_has_room() {
        // Wide enough for charts, if each block still shows enough markets.
        assert_eq!(grid(160, 35), (4, 3));
        assert_eq!(grid(230, 40), (6, 2));
        // With less height, narrower ones show more.
        assert_eq!(grid(112, 22), (4, 3));
        assert_eq!(grid(82, 22), (3, 4));
        // In a small pane, the first ones.
        assert_eq!(grid(56, 12), (2, 4));
        assert_eq!(grid(20, 3), (1, 1));
    }

    #[test]
    fn an_exchange_says_until_when_it_is_open_or_shut() {
        const DAY: Ts = 24 * HOUR;
        // Tokyo's session of Monday 28 December 2026: midnight to 6:30 in UTC.
        let start = quantika_core::time::parse_date("2026-12-28").unwrap();
        let end = start + 6 * HOUR + 30 * MINUTE;
        let seen = |open| Seen {
            open,
            hours: Some((start, end, 9 * HOUR)),
            ..Seen::default()
        };
        let turns = |open, now| Board::turns(&seen(open), "^N225", now).unwrap();
        assert_eq!(turns(true, start + 85 * MINUTE), "closes 5h 05m");
        assert_eq!(turns(false, start - 12 * MINUTE), "opens 12m");
        assert_eq!(turns(false, end), "opens 17h 30m", "the day after");
        // From Friday evening to Monday, whose day there is Sunday's still in UTC.
        let friday = end + 4 * DAY;
        assert_eq!(turns(false, friday), "opens 2d 17h");
        // Open, before the day's hours have come.
        assert_eq!(turns(true, start + DAY), "open");
        assert_eq!(Board::turns(&Seen::default(), "^N225", start), None);
    }
}
