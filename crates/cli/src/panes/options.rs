//! An options chain: an expiry's calls on the left of their strikes and puts on the right, with
//! their prices, volatility, open interest and greeks, those in the money shaded, and the
//! volatility smile under them. Its greeks are the venue's, or else Black-Scholes', at the
//! 13-week bill's rate for Yahoo's and off each expiry's future for Deribit's.

use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind};
use quantika_core::Ts;
use quantika_core::num::compact;
use quantika_core::time::{DAY, HOUR, civil_from_days, fmt_date, now};
use quantika_data::options::{Chain, Contract, Greeks, Strike};
use quantika_data::yahoo::{self, format_price};
use quantika_run::commands::split_symbol;
use quantika_run::listings;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use serde_json::{Value, json};

use super::pictures::{Lines, Pictures, short};
use super::{Action, Cmd, Shared, View, hint};
use crate::app::Event;
use crate::chart::{Fill, Series};
use crate::theme::{self, MUTED};
use crate::ui::{TabHits, tab_line};

/// What it shows first.
const FIRST: &str = "SPY";

/// How often it asks for the chain again while it's open.
const EVERY: Duration = Duration::from_secs(60);

/// The width of a column, and of the strikes'.
const WIDE: usize = 9;
const STRIKE: usize = 11;

/// The colors of the smile's calls and puts: green and red say up and down here.
const CALLS: Color = Color::Cyan;
const PUTS: Color = Color::Yellow;

/// The behind of a contract in the money.
const IN_THE_MONEY: Color = Color::Rgb(0x26, 0x2B, 0x36);

/// A column of a side: its name, and what it shows of a contract.
type Column = (&'static str, fn(&Contract) -> String);

/// A side's columns, from the strike out, as many as fit.
const COLUMNS: [Column; 10] = [
    ("IV", |c| {
        c.iv.map_or(DASH.into(), |iv| format!("{:.1}%", iv * 100.0))
    }),
    ("Δ", |c| greek(c, |g| g.delta)),
    // The middle of its bid and ask, or its last with no market.
    ("price", |c| match (c.bid, c.ask) {
        (Some(bid), Some(ask)) => price(Some((bid + ask) / 2.0)),
        _ => price(c.last),
    }),
    ("bid", |c| price(c.bid)),
    ("ask", |c| price(c.ask)),
    ("open", |c| c.open_interest.map_or(DASH.into(), compact)),
    ("Θ", |c| greek(c, |g| g.theta)),
    ("Γ", |c| greek(c, |g| g.gamma)),
    ("vega", |c| greek(c, |g| g.vega)),
    ("volume", |c| c.volume.map_or(DASH.into(), compact)),
];

const DASH: &str = "-";

/// What it can do before it has a chain.
const WAITING: &[Action] = &[
    ("s Surface", KeyCode::Char('s')),
    ("/ Symbol", KeyCode::Char('/')),
];

const SHOWN: &[Action] = &[
    ("b Buy or sell", KeyCode::Char('b')),
    ("↵ Chart", KeyCode::Enter),
    ("← → Side", KeyCode::Right),
    ("] Expiry", KeyCode::Char(']')),
    ("s Surface", KeyCode::Char('s')),
    ("/ Symbol", KeyCode::Char('/')),
    ("r Refresh", KeyCode::Char('r')),
];

/// A price in a column: whole from a thousand up.
fn price(x: Option<f64>) -> String {
    x.map_or(DASH.into(), |x| {
        format_price(x, if x >= 1000.0 { 0 } else { 2 })
    })
}

/// A cell of a side, a space off the next: the calls' from the right, the puts' from the left.
fn cell(text: &str, call: bool) -> String {
    match call {
        true => format!(" {text:>0$}", WIDE - 1),
        false => format!("{text:<0$} ", WIDE - 1),
    }
}

/// A greek to three figures that count, in a column's width.
fn greek(contract: &Contract, of: fn(&Greeks) -> f64) -> String {
    let Some(x) = contract.greeks.as_ref().map(of) else {
        return DASH.into();
    };
    let digits = match x == 0.0 {
        true => 0,
        false => (2.0 - x.abs().log10().floor()).clamp(2.0, 5.0) as usize,
    };
    let text = format!("{x:.digits$}");
    match text.trim_start_matches(['-', '0', '.']).is_empty() {
        true => "0".into(),
        false => text,
    }
}

/// The expiry it opens on, of `expiries`: the first a week or more away, or the last. Sooner
/// ones' volatility is noise.
pub fn opening(expiries: &[Ts], now: Ts) -> Option<Ts> {
    let soonest = now + 7 * DAY;
    (expiries.iter().find(|&&at| at >= soonest))
        .or(expiries.last())
        .copied()
}

/// An expiry's tab: its day, and its year when it isn't this one.
fn day(at: Ts, now: Ts) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let (year, month, day) = civil_from_days(at.div_euclid(DAY));
    let month = MONTHS[month as usize - 1];
    match year == civil_from_days(now.div_euclid(DAY)).0 {
        true => format!("{month} {day}"),
        false => format!("{month} {day} '{:02}", year % 100),
    }
}

/// How long until `at`: in hours under a day.
fn left(at: Ts, now: Ts) -> String {
    match (at - now).max(0) / HOUR {
        hours if hours < 24 => format!("{hours}h"),
        hours => format!("{}d", hours / 24),
    }
}

/// A chain, and where its greeks are from.
pub struct Made {
    pub chain: Chain,
    pub greeks: String,
}

pub struct Options {
    symbol: String,
    typing: Option<String>,
    /// The expiry it shows, once it knows them.
    expiry: Option<Ts>,
    made: Option<Result<Made, String>>,
    asked: Option<Receiver<Result<Made, String>>>,
    /// When it last asked, and for which expiry, to ask for another once it's shown.
    when: Option<Instant>,
    tried: Option<Ts>,
    /// The strike selected, an index into the expiry's, and whether its put.
    row: usize,
    put: bool,
    /// The first strike on the screen, or none to put the one selected in the middle, and
    /// whether to select the one at the money once its expiry's are known.
    top: Option<usize>,
    center: bool,
    /// Where its strikes were drawn, and where their column starts and ends, for clicks.
    table: Rect,
    middle: (u16, u16),
    tabs: TabHits,
    pictures: Pictures,
    count: u64,
}

impl Options {
    pub fn open(saved: &Value) -> Options {
        Options {
            symbol: saved["symbol"].as_str().unwrap_or(FIRST).to_owned(),
            typing: None,
            expiry: None,
            made: None,
            asked: None,
            when: None,
            tried: None,
            row: 0,
            put: false,
            top: None,
            center: true,
            table: Rect::default(),
            middle: (0, 0),
            tabs: TabHits::default(),
            pictures: Pictures::default(),
            count: 0,
        }
    }

    /// Shows a chain, as it came: of the expiry it shows if it has it, or its first.
    pub fn take(&mut self, made: Result<Made, String>) {
        if let Ok(made) = &made {
            let chain = &made.chain;
            let has = |at: &&Ts| !chain.expiring(**at).is_empty();
            if !self.expiry.is_some_and(|at| chain.expiries.contains(&at)) {
                let ready: Vec<Ts> = chain.expiries.iter().filter(has).copied().collect();
                self.expiry = opening(&ready, now());
                self.center = true;
            }
        }
        self.made = Some(made);
        self.asked = None;
        self.count += 1;
    }

    fn chain(&self) -> Option<&Chain> {
        match &self.made {
            Some(Ok(made)) => Some(&made.chain),
            _ => None,
        }
    }

    fn strikes(&self) -> Vec<Strike<'_>> {
        match (self.chain(), self.expiry) {
            (Some(chain), Some(at)) => chain.strikes_at(at),
            _ => Vec::new(),
        }
    }

    /// The contract selected.
    fn selected(&self) -> Option<&Contract> {
        let strikes = self.strikes();
        let (_, call, put) = *strikes.get(self.row)?;
        if self.put { put } else { call }
    }

    fn show(&mut self, symbol: String) {
        if symbol != self.symbol {
            self.symbol = symbol;
            (self.made, self.asked, self.expiry, self.tried) = (None, None, None, None);
            self.center = true;
        }
    }

    fn step(&mut self, by: isize) {
        let Some(chain) = self.chain() else { return };
        let expiries = &chain.expiries;
        let at = (expiries.iter()).position(|at| Some(*at) == self.expiry);
        let next = (at.unwrap_or(0) as isize + by).clamp(0, expiries.len() as isize - 1);
        self.expiry = expiries.get(next as usize).copied();
        self.center = true;
    }

    /// Selects the strike at the money of an expiry newly shown, once it has its strikes.
    fn settle(&mut self) {
        let (Some(chain), Some(at)) = (self.chain(), self.expiry) else {
            return;
        };
        let strikes = chain.strikes_at(at);
        let atm = (!strikes.is_empty()).then(|| nearest(&strikes, underlying(chain, at)));
        if self.center
            && let Some(atm) = atm
        {
            (self.row, self.top, self.center) = (atm, None, false);
        }
    }

    fn go(&mut self, by: isize) {
        let last = self.strikes().len().saturating_sub(1);
        self.row = (self.row as isize + by).clamp(0, last as isize) as usize;
    }

    /// Whether it should ask: for its first chain, an expiry it hasn't, or a minute on.
    fn wants(&self) -> bool {
        let stale = self.when.is_none_or(|when| when.elapsed() >= EVERY);
        match &self.made {
            None => true,
            Some(Err(_)) => false,
            Some(Ok(made)) => {
                let missing = self
                    .expiry
                    .is_some_and(|at| made.chain.expiring(at).is_empty());
                stale || (missing && self.tried != self.expiry)
            }
        }
    }
}

/// `symbol`'s chain: Yahoo's an expiry at a time, the soonest if not given, the others whole.
/// Greeks the venue gave none of are Black-Scholes', at the 13-week bill's rate for Yahoo's,
/// whose prices are the spot's, and at none for the others, valued off their expiry's future.
pub fn make(symbol: &str, expiry: Option<Ts>, now: Ts) -> Result<Made, String> {
    let on_yahoo = matches!(split_symbol(symbol), Ok((yahoo::VENUE, _)));
    let mut chain = match (on_yahoo, expiry) {
        (true, None) => {
            let expiries = listings::expiries(symbol)?;
            let first = opening(&expiries, now).ok_or(format!("{symbol} has no options"))?;
            listings::chain(symbol, Some(first))?
        }
        (true, Some(at)) => listings::chain(symbol, Some(at))?,
        (false, _) => listings::chain(symbol, None)?,
    };
    let rate = match on_yahoo {
        true => yahoo::rate().ok(),
        false => Some(0.0),
    };
    let given = chain.fill_greeks(rate.unwrap_or(0.0), now);
    let greeks = match (given, on_yahoo, rate) {
        (true, ..) => "greeks from the venue".to_owned(),
        (false, true, Some(rate)) => {
            format!("greeks by Black-Scholes, at a {:.2}% rate", rate * 100.0)
        }
        (false, true, None) => "greeks by Black-Scholes, at a 0% rate: none was found".to_owned(),
        (false, false, _) => "greeks by Black's model, off each expiry's future".to_owned(),
    };
    Ok(Made { chain, greeks })
}

/// The price an expiry's options are valued off: on Deribit, its future's.
fn underlying(chain: &Chain, at: Ts) -> f64 {
    chain
        .expiring(at)
        .first()
        .map_or(chain.price, |c| c.underlying)
}

/// Which of `strikes` is nearest `price`.
fn nearest(strikes: &[Strike], price: f64) -> usize {
    let away = |strike: &Strike| (strike.0 - price).abs();
    (strikes.iter().enumerate())
        .min_by(|a, b| away(a.1).total_cmp(&away(b.1)))
        .map_or(0, |(index, _)| index)
}

/// A row of the chain: its call's columns from the outside in, its strike, its put's.
fn row((strike, call, put): Strike, columns: usize, styles: [Style; 3]) -> Line<'static> {
    let mut spans = Vec::with_capacity(2 * columns + 1);
    for (_, of) in COLUMNS[..columns].iter().rev() {
        let text = call.map_or(String::new(), of);
        spans.push(Span::styled(cell(&text, true), styles[0]));
    }
    spans.push(Span::styled(
        format!("{:^STRIKE$}", short(strike)),
        styles[1],
    ));
    for (_, of) in &COLUMNS[..columns] {
        let text = put.map_or(String::new(), of);
        spans.push(Span::styled(cell(&text, false), styles[2]));
    }
    Line::from(spans)
}

/// The smile of an expiry's calls and puts: their volatility by strike, each out of the money,
/// up to half the price away, with the price's line. Those in the money trade less, and their
/// last prices are stale.
fn smile(contracts: &[Contract], underlying: f64) -> Vec<Series> {
    let near = |c: &&Contract| match c.call {
        true => (1.0..=1.5).contains(&(c.strike / underlying)),
        false => (0.5..=1.0).contains(&(c.strike / underlying)),
    };
    let side = |call: bool, color: Color| Series {
        points: (contracts.iter().filter(near))
            .filter(|c| c.call == call)
            .filter_map(|c| {
                Some((
                    c.strike,
                    c.iv.filter(|iv| (0.01..5.0).contains(iv))? * 100.0,
                ))
            })
            .collect(),
        color,
        fill: Fill::None,
    };
    let mut series = vec![side(true, CALLS), side(false, PUTS)];
    let ivs = || series.iter().flat_map(|s| s.points.iter().map(|p| p.1));
    let (low, high) = (
        ivs().fold(f64::INFINITY, f64::min),
        ivs().fold(0.0, f64::max),
    );
    if low.is_finite() {
        let points = vec![(underlying, low), (underlying, high)];
        series.push(Series {
            points,
            color: MUTED,
            fill: Fill::None,
        });
    }
    series
}

impl View for Options {
    fn key(&self) -> &'static str {
        "options"
    }

    fn title(&self, _: &Shared) -> String {
        format!("Options, {}", self.symbol)
    }

    fn actions(&self) -> &'static [Action] {
        match self.chain() {
            Some(_) => SHOWN,
            None => WAITING,
        }
    }

    fn hints(&self, _: &Shared) -> Option<&'static str> {
        (self.typing.is_some()).then_some("a symbol with options · ↵ show · Esc back")
    }

    fn market(&self, _: &Shared) -> Option<String> {
        self.selected().map(|contract| contract.symbol.clone())
    }

    /// The arrows go through its strikes and pick a side, `[` and `]` through its expiries, and
    /// Enter charts the contract selected, which `b` buys or sells. `/` types another symbol, `s` shows its surface.
    fn on_key(&mut self, key: KeyEvent, _: &mut Shared) -> Cmd {
        if let Some(text) = &mut self.typing {
            match key.code {
                KeyCode::Enter => {
                    let symbol = text.trim().to_owned();
                    self.typing = None;
                    if !symbol.is_empty() {
                        let symbol = match symbol.split_once(':') {
                            Some((venue, rest)) => {
                                format!("{}:{}", venue.to_lowercase(), rest.to_uppercase())
                            }
                            None => symbol.to_uppercase(),
                        };
                        self.show(symbol);
                    }
                }
                KeyCode::Esc => self.typing = None,
                KeyCode::Backspace => drop(text.pop()),
                KeyCode::Char(c) => text.push(c),
                _ => {}
            }
            return Cmd::None;
        }
        self.settle();
        match key.code {
            KeyCode::Up => self.go(-1),
            KeyCode::Down => self.go(1),
            KeyCode::PageUp => self.go(-10),
            KeyCode::PageDown => self.go(10),
            KeyCode::Home => self.row = 0,
            KeyCode::End => self.go(isize::MAX / 2),
            KeyCode::Left => self.put = false,
            KeyCode::Right => self.put = true,
            KeyCode::Char(']') => self.step(1),
            KeyCode::Char('[') => self.step(-1),
            KeyCode::Char('/') => self.typing = Some(String::new()),
            KeyCode::Char('r') => self.when = None,
            KeyCode::Char('b') if self.selected().is_some() => return Cmd::Order,
            KeyCode::Char('s') => {
                return Cmd::Show(json!({"pane": "surface", "symbol": self.symbol}));
            }
            KeyCode::Enter => {
                if let Some(contract) = self.selected() {
                    return Cmd::Chart(contract.symbol.clone(), None, true);
                }
            }
            _ => {}
        }
        Cmd::None
    }

    /// A click on a tab shows its expiry, and one on a strike selects it, on the side clicked.
    fn on_mouse(&mut self, mouse: MouseEvent, _: &mut Shared) -> Cmd {
        let (column, line) = (mouse.column, mouse.row);
        self.settle();
        match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                if let Some(at) = self.tabs.at(column, line) {
                    self.expiry = self
                        .chain()
                        .and_then(|chain| chain.expiries.get(at).copied());
                    self.center = true;
                } else if (self.table.y..self.table.bottom()).contains(&line) {
                    self.row = self.top.unwrap_or(0) + usize::from(line - self.table.y);
                    self.go(0);
                    if column < self.middle.0 {
                        self.put = false;
                    } else if column >= self.middle.1 {
                        self.put = true;
                    }
                }
            }
            MouseEventKind::ScrollUp => self.go(-3),
            MouseEventKind::ScrollDown => self.go(3),
            _ => {}
        }
        Cmd::None
    }

    fn tend(&mut self, shared: &mut Shared) -> bool {
        let mut changed = false;
        if let Some(asked) = &self.asked {
            match asked.try_recv() {
                Ok(made) => {
                    self.take(made);
                    changed = true;
                }
                Err(TryRecvError::Disconnected) => self.asked = None,
                Err(TryRecvError::Empty) => {}
            }
        }
        if self.asked.is_none() && !shared.offline && self.wants() {
            let (send, asked) = mpsc::channel();
            let (symbol, expiry, tx) = (self.symbol.clone(), self.expiry, shared.tx.clone());
            thread::spawn(move || {
                if send.send(make(&symbol, expiry, now())).is_ok() {
                    let _ = tx.send(Event::Wake);
                }
            });
            (self.asked, self.when, self.tried) = (Some(asked), Some(Instant::now()), expiry);
            changed = true;
        }
        changed
    }

    fn saved(&self, _: &Shared) -> Value {
        json!({"symbol": self.symbol})
    }

    fn shows(&self, saved: &Value) -> bool {
        saved["symbol"].as_str().unwrap_or(FIRST) == self.symbol
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, _: bool, shared: &mut Shared) {
        (self.tabs, self.table) = (TabHits::default(), Rect::default());
        if area.height < 4 {
            return;
        }
        self.settle();
        let muted = Style::new().fg(MUTED);
        let [top, about, body] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Fill(1),
        ])
        .areas(area);
        if let Some(text) = &self.typing {
            let line = Line::from(vec![
                Span::styled("/ ", Style::new().fg(theme::accent())),
                Span::raw(format!("{text}▏  ")),
                Span::styled("AAPL, deribit:ETH or binance:BTCUSDT", muted),
            ]);
            frame.render_widget(Paragraph::new(line), top);
        }
        let made = match &self.made {
            None if shared.offline => {
                let said = "Offline: it asks for its chain once Quantika is online.";
                return hint(frame, body, said);
            }
            None => {
                return hint(
                    frame,
                    body,
                    &format!("Asking for {}'s options…", self.symbol),
                );
            }
            Some(Err(err)) => return hint(frame, body, err),
            Some(Ok(made)) => made,
        };
        let (chain, at) = (&made.chain, self.expiry.unwrap_or_default());
        let today = now();
        if self.typing.is_none() {
            let titles: Vec<String> = (chain.expiries.iter()).map(|&at| day(at, today)).collect();
            let marks: Vec<Span> = (chain.expiries.iter())
                .map(|&at| Span::styled(left(at, today), muted))
                .collect();
            let active = chain.expiries.iter().position(|e| *e == at);
            let (line, hits) = tab_line(&titles, &marks, active.unwrap_or(0), top);
            frame.render_widget(Paragraph::new(line), top);
            self.tabs = hits;
        }
        let contracts = chain.expiring(at);
        let underlying = underlying(chain, at);
        let money = |iv: Option<f64>| iv.map_or(DASH.into(), |iv| format!("{:.1}%", iv * 100.0));
        let said = format!(
            "{} {} · {}, {} · IV at the money {} · {}",
            format_price(chain.price, 2),
            chain.currency,
            fmt_date(at),
            left(at, today),
            money(chain.at_the_money(at)),
            made.greeks
        );
        frame.render_widget(Paragraph::new(said).style(muted), about);

        let strikes = chain.strikes_at(at);
        if strikes.is_empty() {
            let said = match self.asked {
                Some(_) => format!("Asking for the options of {}…", fmt_date(at)),
                None => "None expire then.".to_owned(),
            };
            return hint(frame, body, &said);
        }
        let smiling = body.height >= 18;
        let [table, picture] = match smiling {
            true => Layout::vertical([Constraint::Fill(3), Constraint::Fill(2)]).areas(body),
            false => [body, Rect::default()],
        };
        let [heads, rows] =
            Layout::vertical([Constraint::Length(2), Constraint::Fill(1)]).areas(table);

        // As many columns a side as fit, centered.
        let room = usize::from(table.width).saturating_sub(STRIKE) / 2;
        let columns = (room / WIDE).min(COLUMNS.len());
        let wide = (2 * columns * WIDE + STRIKE) as u16;
        let left_edge = table.x + table.width.saturating_sub(wide) / 2;
        let centered = |area: Rect| Rect {
            x: left_edge,
            width: wide.min(area.width),
            ..area
        };
        let side = |name: &str| format!("{name:^width$}", width = columns * WIDE);
        let names = Line::from(vec![
            Span::styled(side("calls"), Style::new().fg(CALLS)),
            Span::raw(" ".repeat(STRIKE)),
            Span::styled(side("puts"), Style::new().fg(PUTS)),
        ]);
        let mut header: Vec<Span> = (COLUMNS[..columns].iter().rev())
            .map(|(name, _)| Span::styled(cell(name, true), muted))
            .collect();
        header.push(Span::styled(format!("{:^STRIKE$}", "strike"), muted));
        header.extend(
            (COLUMNS[..columns].iter()).map(|(name, _)| Span::styled(cell(name, false), muted)),
        );
        let heads = centered(heads);
        frame.render_widget(Paragraph::new(vec![names, Line::from(header)]), heads);

        // The strike selected in sight: in the middle when it's new.
        let atm = nearest(&strikes, underlying);
        let visible = usize::from(rows.height).max(1);
        self.row = self.row.min(strikes.len() - 1);
        let top = (self.top)
            .unwrap_or(self.row.saturating_sub(visible / 2))
            .min(self.row)
            .max((self.row + 1).saturating_sub(visible));
        self.top = Some(top);
        let shade = Style::new().bg(IN_THE_MONEY);
        let lines: Vec<Line> = (strikes.iter().enumerate().skip(top).take(visible))
            .map(|(index, &strike)| {
                let k = strike.0;
                let mut styles = [
                    if k < underlying { shade } else { Style::new() },
                    Style::new().add_modifier(Modifier::BOLD),
                    if k > underlying { shade } else { Style::new() },
                ];
                if index == atm {
                    styles[1] = styles[1].fg(theme::accent());
                }
                if index == self.row {
                    let picked = if self.put { 2 } else { 0 };
                    for at in [picked, 1] {
                        styles[at] = styles[at].patch(theme::selected());
                    }
                }
                row(strike, columns, styles)
            })
            .collect();
        let rows = centered(rows);
        frame.render_widget(Paragraph::new(lines), rows);
        self.table = rows;
        let middle = left_edge + (columns * WIDE) as u16;
        self.middle = (middle, middle + STRIKE as u16);

        if smiling {
            let title = Line::from(vec![
                Span::styled("■ ", Style::new().fg(CALLS)),
                Span::raw("calls  "),
                Span::styled("■ ", Style::new().fg(PUTS)),
                Span::raw("puts  "),
                Span::styled("│ ", muted),
                Span::raw(format!("{}   ", short(underlying))),
                Span::styled("implied volatility by strike", muted),
            ]);
            let label = |iv: f64| format!("{iv:.1}%");
            let decimals = if underlying >= 100.0 { 0 } else { 2 };
            let along = |strike: f64| format_price(strike, decimals);
            let lines = Lines {
                title: Some(title),
                series: smile(contracts, underlying),
                marks: Vec::new(),
                label: &label,
                along: Some(&along),
                slot: 0,
                key: format!("{} {at}", self.count),
            };
            self.pictures.lines(frame, picture, lines);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_greek_reads_to_three_figures_and_a_time_left_in_hours_under_a_day() {
        let with = |delta: f64| Contract {
            symbol: String::new(),
            expiry: 0,
            strike: 100.0,
            call: true,
            bid: None,
            ask: None,
            last: None,
            mark: None,
            iv: None,
            volume: None,
            open_interest: None,
            underlying: 100.0,
            greeks: Some(Greeks {
                delta,
                gamma: 0.0,
                vega: 0.0,
                theta: 0.0,
            }),
        };
        let delta = |x: f64| greek(&with(x), |g| g.delta);
        assert_eq!(
            [
                delta(0.5367),
                delta(-0.0421),
                delta(-0.0000213),
                delta(-1e-9),
                delta(0.0)
            ],
            ["0.537", "-0.0421", "-0.00002", "0", "0"]
        );
        assert_eq!(
            greek(
                &Contract {
                    greeks: None,
                    ..with(1.0)
                },
                |g| g.delta
            ),
            "-"
        );
        assert_eq!(
            (left(5 * HOUR, 0), left(3 * DAY + HOUR, 0)),
            ("5h".into(), "3d".into())
        );
        let new_year = 20_454 * DAY;
        assert_eq!(day(new_year + DAY, new_year), "Jan 2");
        assert_eq!(day(new_year, new_year - DAY), "Jan 1 '26");
        let days = [1, 6, 7, 30].map(|n| n * DAY);
        assert_eq!(opening(&days, 0), Some(7 * DAY));
        assert_eq!(opening(&days[..2], 0), Some(6 * DAY));
        assert_eq!(opening(&[], 0), None);
    }
}
