//! A chart: one symbol at a timeframe of the row above it, as candles, bars or a line.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind};
use quantika_core::num::compact;
use quantika_core::time::{self, fmt_date, fmt_ts, now};
use quantika_core::{Bar, Interval, Price, Qty, Ts, resample};
use quantika_data::yahoo::format_price;
use quantika_engine::indicators::{
    self, Adx, Bollinger, Donchian, LowPass, Macd, Stochastic, Supertrend, Vwap,
};
use quantika_run::account::signed;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use serde_json::{Value, json};

use super::account::{color, qty_signed};
use super::bars::{Bars, DAILY, Key, TIMEFRAMES};
use super::feed::{self, Feed, Trade};
use super::pictures::Pictures;
use super::{Action, Cmd, Shared, View, hint};
use crate::chart::{self, Axis, Mark, Panel, Plot, Segment, Shape};
use crate::media;
use crate::theme::{self, FALL, MUTED, RISE, Type};
use crate::ui::{self, TabHits, tab_line};

/// The fewest bars a chart zooms in to.
const FEWEST: usize = 10;
/// The least height that has room for a large price over it.
const LARGE: u16 = 14;
/// The least width that has room for the timeframes beside that.
const BESIDE: u16 = 78;

/// An indicator's lines, a value a bar, each with its color.
type Lines = Vec<(Vec<f64>, Color)>;

/// The colors of the other markets on a chart, in turn.
const OTHERS: [Color; 5] = [
    Color::LightBlue,
    Color::LightMagenta,
    Color::LightCyan,
    Color::White,
    Color::LightYellow,
];

/// How the other markets on a chart are set beside its own.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Versus {
    /// Each by how much it moved from the first bar shown.
    #[default]
    Percent,
    /// Each on a scale of its own, from its lowest to its highest shown.
    Scales,
    /// Its own divided by the first other's.
    Ratio,
    /// Its own less the first other's.
    Spread,
}

impl Versus {
    const ALL: [Versus; 4] = [
        Versus::Percent,
        Versus::Scales,
        Versus::Ratio,
        Versus::Spread,
    ];

    fn name(self) -> &'static str {
        match self {
            Versus::Percent => "percent",
            Versus::Scales => "scales",
            Versus::Ratio => "ratio",
            Versus::Spread => "spread",
        }
    }

    fn named(name: &str) -> Option<Versus> {
        Versus::ALL.into_iter().find(|versus| versus.name() == name)
    }

    fn next(self) -> Versus {
        let at = Versus::ALL
            .iter()
            .position(|&versus| versus == self)
            .unwrap_or(0);
        Versus::ALL[(at + 1) % Versus::ALL.len()]
    }
}

/// `other`'s closes at each of `bars` of `symbol`: its last at or before each, by the day
/// [`time::day`] says for daily bars, so Tokyo's sits on the American day it went with; NaN
/// before its first.
fn aligned(symbol: &str, bars: &[Bar], other: &str, theirs: &[Bar], daily: bool) -> Vec<f64> {
    let key = |symbol: &str, ts: Ts| if daily { time::day(symbol, ts) } else { ts };
    let (mut next, mut close) = (0, f64::NAN);
    (bars.iter())
        .map(|bar| {
            let until = key(symbol, bar.ts);
            while let Some(theirs) = theirs.get(next).filter(|it| key(other, it.ts) <= until) {
                (close, next) = (theirs.close.to_f64(), next + 1);
            }
            close
        })
        .collect()
}

/// `bars` as `versus` sets them beside the `others`' closes at each, with the `over` lines over
/// them made the same, and the others' lines to draw: rebased to how much each moved from the
/// first, the others on `range` from their lowest to their highest, or divided by or less the
/// first other's. None till the first other has a close.
fn beside(
    versus: Versus,
    bars: &[Bar],
    over: &mut Lines,
    others: &Lines,
    range: (f64, f64),
) -> Option<(Vec<Bar>, Lines)> {
    let first = |values: &[f64]| values.iter().copied().find(|value| value.is_finite());
    let theirs = &others.first()?.0;
    let from = first(theirs)?;
    let base = bars.first()?.close.to_f64();
    // ponytail: rebased on the first bar shown, so scrolling moves every line; pin it to a date
    // if that confuses.
    let moved = |value: f64, base: f64| (value / base - 1.0) * 100.0;
    let made = |at: usize, value: f64| {
        let theirs = if theirs[at].is_finite() {
            theirs[at]
        } else {
            from
        };
        match versus {
            Versus::Percent => moved(value, base),
            Versus::Scales => value,
            Versus::Ratio => value / theirs,
            Versus::Spread => value - theirs,
        }
    };
    let price = |at: usize, price: Price| Price::from_f64(made(at, price.to_f64()));
    let bars = (bars.iter().enumerate())
        .map(|(at, bar)| Bar {
            open: price(at, bar.open),
            high: price(at, bar.high),
            low: price(at, bar.low),
            close: price(at, bar.close),
            ..*bar
        })
        .collect();
    for (line, _) in over.iter_mut() {
        line.iter_mut()
            .enumerate()
            .for_each(|(at, value)| *value = made(at, *value));
    }
    let lines = (others.iter())
        .filter_map(|(values, color)| {
            let from = first(values)?;
            let (least, most) = (values.iter().copied().filter(|value| value.is_finite())).fold(
                (f64::INFINITY, f64::NEG_INFINITY),
                |(least, most), value| (least.min(value), most.max(value)),
            );
            let (low, high) = range;
            let line = values.iter().map(|&value| match versus {
                Versus::Percent => moved(value, from),
                Versus::Scales if most > least => {
                    low + (value - least) / (most - least) * (high - low)
                }
                _ => f64::NAN,
            });
            Some((line.collect(), *color))
        })
        .collect();
    Some((bars, lines))
}

/// What a chart can draw over its prices, or under them for an oscillator, of which it has one
/// at a time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Study {
    Bollinger,
    Vwap,
    Donchian,
    Supertrend,
    Profile,
    Macd,
    Stochastic,
    Adx,
}

impl Study {
    pub const ALL: [Study; 8] = [
        Study::Bollinger,
        Study::Vwap,
        Study::Donchian,
        Study::Supertrend,
        Study::Profile,
        Study::Macd,
        Study::Stochastic,
        Study::Adx,
    ];

    /// As a layout saves it, and the line above the chart.
    pub fn name(self) -> &'static str {
        match self {
            Study::Bollinger => "bollinger",
            Study::Vwap => "vwap",
            Study::Donchian => "donchian",
            Study::Supertrend => "supertrend",
            Study::Profile => "profile",
            Study::Macd => "macd",
            Study::Stochastic => "stochastic",
            Study::Adx => "adx",
        }
    }

    /// As the list of them says it.
    pub fn title(self) -> &'static str {
        match self {
            Study::Bollinger => "Bollinger bands: 20 bars, 2 deviations",
            Study::Vwap => "VWAP: from each day's start",
            Study::Donchian => "Donchian channel: the high and low of 20 bars",
            Study::Supertrend => "Supertrend: 3 ATRs of 10 bars",
            Study::Profile => "Volume profile: 24 rows and its value area",
            Study::Macd => "MACD: 12, 26 and 9 bars, under the prices",
            Study::Stochastic => "Stochastic: 14 bars and 3, under the prices",
            Study::Adx => "ADX: 14 bars, with +DI and -DI, under the prices",
        }
    }

    fn named(name: &str) -> Option<Study> {
        Study::ALL.into_iter().find(|study| study.name() == name)
    }

    fn oscillator(self) -> bool {
        matches!(self, Study::Macd | Study::Stochastic | Study::Adx)
    }

    /// Its lines over `bars` of `interval`, a value a bar, NaN until it has one, each with its
    /// color; MACD's histogram last. None for the volume profile, which is of the bars shown.
    fn lines(self, bars: &[Bar], interval: Interval) -> Lines {
        let hlc = |bar: &Bar| [bar.high, bar.low, bar.close].map(Price::to_f64);
        let nan = f64::NAN;
        let rows: Vec<Vec<f64>> = match self {
            Study::Bollinger => {
                let mut bands = Bollinger::new(20, 2.0);
                let mut each = |bar: &Bar| {
                    bands.update(bar.close.to_f64());
                    bands.value().map_or(vec![nan; 3], Vec::from)
                };
                bars.iter().map(&mut each).collect()
            }
            Study::Vwap => {
                let span = if interval < Interval::D1 {
                    quantika_core::time::DAY
                } else {
                    i64::MAX
                };
                let mut vwap = Vwap::new(span);
                let mut each = |bar: &Bar| {
                    let [high, low, close] = hlc(bar);
                    vwap.update(bar.ts, high, low, close, bar.volume.to_f64());
                    vec![vwap.value().unwrap_or(nan)]
                };
                bars.iter().map(&mut each).collect()
            }
            Study::Donchian => {
                let mut channel = Donchian::new(20);
                let mut each = |bar: &Bar| {
                    channel.update(bar.high.to_f64(), bar.low.to_f64());
                    channel.value().map_or(vec![nan; 3], Vec::from)
                };
                bars.iter().map(&mut each).collect()
            }
            Study::Supertrend => {
                let mut trend = Supertrend::new(10, 3.0);
                let mut each = |bar: &Bar| {
                    let [high, low, close] = hlc(bar);
                    trend.update(high, low, close);
                    match trend.value() {
                        Some((line, true)) => vec![line, nan],
                        Some((line, false)) => vec![nan, line],
                        None => vec![nan; 2],
                    }
                };
                bars.iter().map(&mut each).collect()
            }
            Study::Profile => return Vec::new(),
            Study::Macd => {
                let mut macd = Macd::new(12, 26, 9);
                let mut each = |bar: &Bar| {
                    macd.update(bar.close.to_f64());
                    macd.value().map_or(vec![nan; 3], Vec::from)
                };
                bars.iter().map(&mut each).collect()
            }
            Study::Stochastic => {
                let mut stochastic = Stochastic::new(14, 3);
                let mut each = |bar: &Bar| {
                    let [high, low, close] = hlc(bar);
                    stochastic.update(high, low, close);
                    stochastic.value().map_or(vec![nan; 2], Vec::from)
                };
                bars.iter().map(&mut each).collect()
            }
            Study::Adx => {
                let mut adx = Adx::new(14);
                let mut each = |bar: &Bar| {
                    let [high, low, close] = hlc(bar);
                    adx.update(high, low, close);
                    adx.value().map_or(vec![nan; 3], Vec::from)
                };
                bars.iter().map(&mut each).collect()
            }
        };
        let colors: &[Color] = match self {
            Study::Bollinger | Study::Donchian => &[Color::Cyan, Color::Magenta, Color::Cyan],
            Study::Vwap => &[Color::Magenta],
            Study::Supertrend => &[RISE, FALL],
            Study::Macd => &[Color::Cyan, Color::Magenta, MUTED],
            Study::Stochastic => &[Color::Cyan, Color::Magenta],
            Study::Adx => &[Color::White, RISE, FALL],
            Study::Profile => &[],
        };
        let line = |at: usize| (rows.iter()).map(|row| row[at]).collect::<Vec<f64>>();
        (colors.iter().enumerate())
            .map(|(at, &color)| (line(at), color))
            .collect()
    }
}

/// The color of what's drawn on a chart: orange, as no candle or indicator is.
const DRAWN: Color = Color::Rgb(255, 150, 50);

/// What's drawn on a market's chart, by time and price, so it stays where it was put at every
/// timeframe: a level, a price all across, or a line from one point to another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Drawing {
    Level(f64),
    Line([(Ts, f64); 2]),
}

impl Drawing {
    /// Its price at `ts`: a line's, on it or on as it goes on past its ends.
    fn at(self, ts: Ts) -> f64 {
        match self {
            Drawing::Level(price) => price,
            Drawing::Line([(t0, p0), (t1, p1)]) if t1 != t0 => {
                p0 + (p1 - p0) * (ts - t0) as f64 / (t1 - t0) as f64
            }
            Drawing::Line([(_, price), _]) => price,
        }
    }

    /// As a layout saves it: `{"level": 700}`, or `{"line": [[ts, price], [ts, price]]}`.
    fn saved(self) -> Value {
        match self {
            Drawing::Level(price) => json!({ "level": price }),
            Drawing::Line(ends) => json!({ "line": ends }),
        }
    }

    /// The one a layout saved, if it's one.
    fn read(saved: &Value) -> Option<Drawing> {
        if let Some(price) = saved["level"].as_f64() {
            return Some(Drawing::Level(price));
        }
        let end = |at: usize| {
            let end = &saved["line"][at];
            Some((end[0].as_i64()?, end[1].as_f64()?))
        };
        Some(Drawing::Line([end(0)?, end(1)?]))
    }
}

/// What part of a chart shows: how many bars, a column each until zoomed, how many of the newest
/// are scrolled off to the right, and the bar the cursor is on, counted from the oldest.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Window {
    pub bars: Option<usize>,
    pub end: usize,
    pub cursor: Option<usize>,
}

impl Window {
    /// Of `len` bars, with `columns` of room: the first shown and how many.
    pub fn window(&self, len: usize, columns: usize) -> (usize, usize) {
        let count = self.bars.unwrap_or(columns).min(len).max(FEWEST.min(len));
        let end = self.end.min(len - count);
        (len - end - count, count)
    }

    /// Zooms, scrolls or moves the cursor over `len` bars with `columns` of room, by `code`.
    /// Returns whether it was one of those keys.
    fn on_key(&mut self, code: KeyCode, len: usize, columns: usize) -> bool {
        if len == 0 {
            return false;
        }
        let (start, count) = self.window(len, columns);
        match code {
            KeyCode::Char('+' | '=') => self.bars = Some((count * 4 / 5).max(FEWEST)),
            KeyCode::Char('-') => self.bars = Some((count * 5 / 4 + 1).min(len)),
            KeyCode::PageUp => self.end += count / 2,
            KeyCode::PageDown => self.end = self.end.min(len - count).saturating_sub(count / 2),
            KeyCode::Home => self.end = len,
            KeyCode::End => self.end = 0,
            KeyCode::Esc => self.cursor = None,
            KeyCode::Left | KeyCode::Right if len > 0 => {
                let at = self.cursor.unwrap_or(start + count - 1);
                let at = match code {
                    KeyCode::Left => at.saturating_sub(1),
                    _ => (at + 1).min(len - 1),
                };
                // The view follows the cursor out of it.
                let end = len - 1 - at;
                self.end = self
                    .end
                    .min(len - count)
                    .clamp(end.saturating_sub(count - 1), end);
                self.cursor = Some(at);
            }
            _ => return false,
        }
        let (_, count) = self.window(len, columns);
        self.end = self.end.min(len - count);
        true
    }

    /// Zooms in, or out, keeping where it was the bar `part` of the way across.
    fn zoom_at(&mut self, closer: bool, part: f64, len: usize, columns: usize) {
        let (start, count) = self.window(len, columns);
        let pinned = start as f64 + part * count as f64;
        self.on_key(KeyCode::Char(if closer { '+' } else { '-' }), len, columns);
        let (_, count) = self.window(len, columns);
        let start = ((pinned - part * count as f64).round().max(0.0) as usize).min(len - count);
        self.end = len - count - start;
    }

    /// Scrolls to the bars `bars` to the left of the newest `end` scrolled off, or right if less
    /// than none.
    fn drag(&mut self, end: usize, bars: isize, len: usize, columns: usize) {
        let (_, count) = self.window(len, columns);
        self.end = end.saturating_add_signed(bars).min(len - count);
    }
}

#[derive(Default)]
pub struct Chart {
    /// As the command line names it: `SPY`, `binance:BTCUSDT`. Empty before one is picked.
    symbol: String,
    pub timeframe: usize,
    shape: Shape,
    log: bool,
    /// The period of the low-pass filter over its closes, if it has one.
    lowpass: Option<usize>,
    /// The indicators it draws, in the order they were turned on.
    pub studies: Vec<Study>,
    /// Other markets on it, and how they're set beside its own.
    pub compare: Vec<String>,
    versus: Versus,
    window: Window,
    pictures: Pictures,
    /// Where its bars were drawn, the first shown and how many, for clicks; and how many it has
    /// and the columns they had, for its keys.
    plot: Option<(Rect, usize, usize)>,
    size: (usize, usize),
    /// Where its timeframes were drawn.
    frames: TabHits,
    /// While its bars are dragged, the column the mouse went down on and how many bars were
    /// scrolled off then.
    dragging: Option<(u16, usize)>,
    /// Its symbol's live feed, where a venue has one, or why it couldn't start: none until tried.
    feed: Option<Result<Arc<Feed>, String>>,
    /// How many times the feed had said something when it was last looked at.
    said: u64,
    /// The feed's trades as of when they were last taken: once a second, so the forming bar draws
    /// the picture again no more often than that.
    trades: Option<(Instant, Vec<Trade>)>,
    /// The prices that came live of a symbol with no feed, as Yahoo's, the newest first.
    ticked: Vec<Trade>,
    /// What's drawn on each market it has charted.
    drawings: BTreeMap<String, Vec<Drawing>>,
    /// The time and price a drawing goes at: under the pointer, else the close of the bar the line
    /// above it reads. None while what it shows aren't its prices.
    aim: Option<(Ts, f64)>,
    /// Where a line being drawn starts.
    from: Option<(Ts, f64)>,
}

impl Chart {
    /// The chart `saved` gave, or one with no symbol yet.
    pub fn open(saved: &Value) -> Chart {
        let timeframe = (TIMEFRAMES.iter())
            .position(|(name, ..)| saved["timeframe"] == *name)
            .unwrap_or(DAILY);
        Chart {
            symbol: saved["symbol"].as_str().unwrap_or_default().to_owned(),
            timeframe,
            // Before shapes, a chart was candles or a line with its area.
            shape: (saved["style"].as_str().and_then(Shape::named)).unwrap_or(
                match saved["candles"].as_bool() {
                    Some(false) => Shape::Area,
                    _ => Shape::Candles,
                },
            ),
            log: saved["log"].as_bool().unwrap_or(false),
            lowpass: (saved["lowpass"].as_u64()).and_then(|n| usize::try_from(n).ok()),
            studies: (saved["indicators"].as_array().into_iter().flatten())
                .filter_map(|name| Study::named(name.as_str()?))
                .collect(),
            compare: (saved["compare"].as_array().into_iter().flatten())
                .filter_map(|symbol| Some(symbol.as_str()?.to_owned()))
                .collect(),
            versus: saved["versus"]
                .as_str()
                .and_then(Versus::named)
                .unwrap_or_default(),
            drawings: (saved["drawings"].as_object().into_iter().flatten())
                .map(|(symbol, drawn)| {
                    let drawn = drawn.as_array().into_iter().flatten();
                    (symbol.clone(), drawn.filter_map(Drawing::read).collect())
                })
                .filter(|(_, drawn): &(String, Vec<Drawing>)| !drawn.is_empty())
                .collect(),
            ..Chart::default()
        }
    }

    /// Charts another symbol, at the same timeframe.
    pub fn set_symbol(&mut self, symbol: String) {
        self.compare.retain(|other| *other != symbol);
        self.symbol = symbol;
        self.window = Window::default();
        (self.feed, self.said, self.trades) = (None, 0, None);
        (self.aim, self.from) = (None, None);
        self.ticked.clear();
    }

    /// What's drawn on the market it shows.
    fn drawn(&mut self) -> &mut Vec<Drawing> {
        self.drawings.entry(self.symbol.clone()).or_default()
    }

    /// Takes off what's drawn nearest the price aimed at, at its time, or says there's none.
    fn rub_out(&mut self) -> Cmd {
        let (Some((ts, price)), Some(drawn)) = (self.aim, self.drawings.get_mut(&self.symbol))
        else {
            let text = format!(
                "Nothing's drawn on {}: h draws a level, t a line",
                self.symbol
            );
            return Cmd::Say(text);
        };
        let far = |drawing: &Drawing| (drawing.at(ts) - price).abs();
        let nearest = (0..drawn.len()).min_by(|&a, &b| far(&drawn[a]).total_cmp(&far(&drawn[b])));
        if let Some(at) = nearest {
            drawn.remove(at);
        }
        if drawn.is_empty() {
            self.drawings.remove(&self.symbol);
        }
        Cmd::None
    }

    /// What an alert is asked for with: its market, and the level nearest the price aimed at, by
    /// which side of the last close it's on, if it has one.
    fn alert(&self, shared: &Shared) -> String {
        let levels =
            (self.drawings.get(&self.symbol).into_iter().flatten()).filter_map(|drawing| {
                match drawing {
                    Drawing::Level(price) => Some(*price),
                    Drawing::Line(_) => None,
                }
            });
        let far = |price: f64| self.aim.map_or(0.0, |(_, aim)| (price - aim).abs());
        let nearest = levels.min_by(|&a, &b| far(a).total_cmp(&far(b)));
        let fetched = shared.bars.get(&self.bars());
        let (Some(level), Some(Bars { bars, decimals, .. })) = (nearest, fetched) else {
            return self.symbol.clone();
        };
        let last = bars.last().map_or(level, |bar| bar.close.to_f64());
        let side = if level > last { '>' } else { '<' };
        format!("{} {side} {}", self.symbol, format_price(level, *decimals))
    }

    /// The live feed's quote, and its trades, the newest first, as of a second ago at most.
    fn heard(&mut self) -> (Option<[f64; 4]>, Vec<Trade>) {
        let Some(Ok(feed)) = &self.feed else {
            return (None, self.ticked.clone());
        };
        let stale = |(at, _): &(Instant, _)| at.elapsed() >= Duration::from_secs(1);
        if self.trades.as_ref().is_none_or(stale) {
            self.trades = Some((Instant::now(), feed.trades()));
        }
        let trades = self.trades.as_ref().map(|(_, trades)| trades.clone());
        (feed.quote(), trades.unwrap_or_default())
    }

    /// Draws a low-pass filter of `period` bars over it, or none.
    pub fn set_lowpass(&mut self, period: Option<usize>) {
        self.lowpass = period;
    }

    /// Sets the market `other` beside its own, or takes it off if it was.
    pub fn compare(&mut self, other: String) {
        match self.compare.contains(&other) {
            true => self.compare.retain(|had| *had != other),
            false if other != self.symbol => self.compare.push(other),
            false => {}
        }
    }

    /// Turns `study` on, or off: an oscillator on turns the one it had off.
    pub fn toggle(&mut self, study: Study) {
        if self.studies.contains(&study) {
            self.studies.retain(|&had| had != study);
        } else {
            self.studies
                .retain(|had| !(study.oscillator() && had.oscillator()));
            self.studies.push(study);
        }
    }

    /// Goes to another timeframe, whose bars are others: its view starts afresh.
    pub fn set_timeframe(&mut self, timeframe: usize) {
        self.timeframe = timeframe.min(TIMEFRAMES.len() - 1);
        self.window = Window::default();
    }

    /// The bars it shows: its symbol and interval.
    fn bars(&self) -> Key {
        (self.symbol.clone(), TIMEFRAMES[self.timeframe].1)
    }
}

impl View for Chart {
    fn key(&self) -> &'static str {
        "chart"
    }

    fn title(&self, _: &Shared) -> String {
        match self.symbol.as_str() {
            "" => "Chart".into(),
            symbol => format!("{symbol} {}", TIMEFRAMES[self.timeframe].0),
        }
    }

    fn actions(&self) -> &'static [Action] {
        use KeyCode::{Char, Enter};
        match self.symbol.is_empty() {
            true => &[("↵ Symbol", Enter)],
            false => &[
                ("b Buy or sell", Char('b')),
                ("[ Shorter", Char('[')),
                ("] Longer", Char(']')),
                ("c Style", Char('c')),
                ("g Log scale", Char('g')),
                ("i Indicators", Char('i')),
                ("a Compare", Char('a')),
                ("l Low-pass", Char('l')),
                ("+ Zoom in", Char('+')),
                ("- Zoom out", Char('-')),
                ("r Refresh", Char('r')),
                ("! Alert", Char('!')),
                ("h Level", Char('h')),
                ("t Trend line", Char('t')),
                ("d Remove drawing", Char('d')),
                ("↵ Symbol", Enter),
            ],
        }
    }

    fn opened(&self) -> Cmd {
        match self.symbol.is_empty() {
            true => Cmd::AskChart,
            false => Cmd::None,
        }
    }

    /// `[`/`]` change its timeframe, `c` its [`Shape`], `g` its scale, `l` asks for its low-pass
    /// filter's period,
    /// `r` fetches it again and Enter asks for another symbol; ←/→ move its cursor (Esc hides
    /// it), `+`/`-` zoom, PgUp/PgDn scroll and Home/End go to its oldest and newest bars.
    fn on_key(&mut self, key: KeyEvent, shared: &mut Shared) -> Cmd {
        match key.code {
            KeyCode::Enter => return Cmd::AskChart,
            _ if self.symbol.is_empty() => {}
            KeyCode::Esc if self.from.is_some() => self.from = None,
            code if self.window.on_key(code, self.size.0, self.size.1) => {}
            KeyCode::Char('[') => self.set_timeframe(self.timeframe.saturating_sub(1)),
            KeyCode::Char(']') => self.set_timeframe(self.timeframe + 1),
            KeyCode::Char('c') => self.shape = self.shape.next(),
            KeyCode::Char('g') => self.log = !self.log,
            KeyCode::Char('l') => return Cmd::AskLowPass(self.lowpass),
            KeyCode::Char('i') => return Cmd::AskIndicators,
            KeyCode::Char('a') => return Cmd::AskCompare,
            KeyCode::Char('v') => self.versus = self.versus.next(),
            KeyCode::Char('x') => self.compare.clear(),
            KeyCode::Char('!') => return Cmd::AskAlert(Some(self.alert(shared))),
            KeyCode::Char('h') => {
                if let Some((_, price)) = self.aim {
                    self.drawn().push(Drawing::Level(price));
                }
            }
            KeyCode::Char('t') => match (self.from.take(), self.aim) {
                (None, Some(aim)) => {
                    self.from = Some(aim);
                    let text = "A line from here: t again where it ends, Esc drops it";
                    return Cmd::Say(text.into());
                }
                (Some(from), Some(to)) if from.0 != to.0 => {
                    self.drawn().push(Drawing::Line([from, to]));
                }
                _ => {} // Again on the bar it began: none.
            },
            KeyCode::Char('d') | KeyCode::Delete | KeyCode::Backspace => return self.rub_out(),
            KeyCode::Char('b') => return Cmd::Order,
            KeyCode::Char('r') => shared.bars.refresh(&self.bars()),
            _ => {}
        }
        Cmd::None
    }

    /// A click on a timeframe goes to it, and on a bar puts the cursor on it. Dragging scrolls,
    /// and the wheel zooms where the pointer is.
    fn on_mouse(&mut self, mouse: MouseEvent, _: &mut Shared) -> Cmd {
        let at = (mouse.column, mouse.row).into();
        let (len, columns) = self.size;
        if let (Some((from, end)), Some((area, _, count))) = (self.dragging, self.plot) {
            match mouse.kind {
                MouseEventKind::Drag(MouseButton::Left) => {
                    let moved = isize::from(mouse.column as i16 - from as i16);
                    let bars = moved * count as isize / area.width.max(1) as isize;
                    self.window.cursor = None;
                    self.window.drag(end, bars, len, columns);
                    return Cmd::None;
                }
                MouseEventKind::Up(_) => self.dragging = None,
                _ => {}
            }
        }
        if let Some((area, start, count)) = self.plot.filter(|(area, ..)| area.contains(at)) {
            let column = usize::from(mouse.column - area.x);
            let wide = usize::from(area.width.max(1));
            match mouse.kind {
                MouseEventKind::ScrollUp | MouseEventKind::ScrollDown => {
                    let closer = mouse.kind == MouseEventKind::ScrollUp;
                    let part = (column as f64 + 0.5) / wide as f64;
                    self.window.zoom_at(closer, part, len, columns);
                }
                MouseEventKind::Down(MouseButton::Left) => {
                    let at = column * count / wide;
                    self.window.cursor = Some(start + at.min(count.saturating_sub(1)));
                    self.dragging = Some((mouse.column, len - start - count));
                }
                _ => {}
            }
        } else if mouse.kind == MouseEventKind::Down(MouseButton::Left)
            && let Some(timeframe) = self.frames.at(mouse.column, mouse.row)
        {
            self.set_timeframe(timeframe);
        }
        Cmd::None
    }

    /// Fetches its bars, and follows its symbol live where a venue has a feed of it.
    fn tend(&mut self, shared: &mut Shared) -> bool {
        if self.symbol.is_empty() {
            return false;
        }
        let mut changed = (shared.bars).tend(self.bars(), &shared.catalog, &shared.tx);
        let interval = TIMEFRAMES[self.timeframe].1;
        for other in &self.compare {
            let key = (other.clone(), interval);
            changed |= (shared.bars).tend(key, &shared.catalog, &shared.tx);
        }
        if self.feed.is_none() && quantika_run::tape::check(&self.symbol).is_ok() {
            self.feed = Some(shared.feed(&self.symbol));
        }
        if let Some(Ok(feed)) = &self.feed {
            let said = feed.said();
            changed |= std::mem::replace(&mut self.said, said) != said;
        }
        let tick = shared.live_prices.get(&self.symbol);
        if let Some(tick) = tick.filter(|tick| tick.regular && self.feed.is_none()) {
            let trade = Trade {
                ts: tick.at,
                price: tick.price,
                qty: 0.0,
                side: None,
            };
            self.ticked.insert(0, trade);
            self.ticked.truncate(feed::KEPT);
            changed = true;
        }
        changed
    }

    fn follows(&self, _: &Shared) -> Vec<String> {
        match quantika_run::tape::check(&self.symbol) {
            Err(_) if !self.symbol.is_empty() => vec![self.symbol.clone()],
            _ => Vec::new(),
        }
    }

    fn saved(&self, _: &Shared) -> Value {
        json!({
            "symbol": self.symbol,
            "timeframe": TIMEFRAMES[self.timeframe].0,
            "style": self.shape.name(),
            "log": self.log,
            "lowpass": self.lowpass,
            "indicators": self.studies.iter().map(|study| study.name()).collect::<Vec<_>>(),
            "compare": self.compare,
            "versus": self.versus.name(),
            "drawings": (self.drawings.iter())
                .map(|(symbol, drawn)| {
                    let drawn = drawn.iter().map(|drawing| drawing.saved());
                    (symbol.clone(), drawn.collect::<Value>())
                })
                .collect::<serde_json::Map<_, _>>(),
        })
    }

    fn shows(&self, saved: &Value) -> bool {
        saved["symbol"] == self.symbol.as_str()
    }

    /// A chart: its timeframes, its title and the bar under the cursor, then the picture, with
    /// prices on its right and times under it.
    fn draw(&mut self, frame: &mut Frame, area: Rect, _: bool, shared: &mut Shared) {
        (self.frames, self.plot) = (TabHits::default(), None);
        let (quote, trades) = self.heard();
        if self.symbol.is_empty() {
            return hint(
                frame,
                area,
                "Enter picks a symbol to chart. So does Enter on one in the Watchlist or Data.",
            );
        }
        let (symbol, timeframe) = (self.symbol.as_str(), self.timeframe);
        let (shape, log, lowpass, window) = (self.shape, self.log, self.lowpass, self.window);
        let studies = self.studies.clone();
        // In the window the market and its price are large, with the timeframes beside them where
        // there's room.
        let large = theme::glassy() && area.height >= LARGE;
        let roomy = large && area.width >= BESIDE;
        let [frames, heading, info, plot, times] = Layout::vertical([
            Constraint::Length(u16::from(!roomy)),
            Constraint::Length(if large { 2 } else { 1 }),
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .areas(area);
        if roomy {
            let labels = TIMEFRAMES.map(|(name, ..)| name);
            let wide: usize = labels.iter().map(|label| label.len() + 3).sum();
            let right = Rect {
                x: heading.right().saturating_sub(wide as u16).max(heading.x),
                width: heading.width.min(wide as u16),
                height: 1,
                ..heading
            };
            self.frames = ui::chips(frame, right, &labels, Some(timeframe));
        } else {
            let labels = TIMEFRAMES.map(|(name, ..)| name.to_owned());
            let (line, hits) = tab_line(&labels, &[], timeframe, frames);
            self.frames = hits;
            frame.render_widget(Paragraph::new(line), frames);
        }

        let (name, interval, factor) = TIMEFRAMES[timeframe];
        let key = (symbol.to_owned(), interval);
        let muted = Style::new().fg(MUTED);
        let Some(Bars { bars, decimals, at }) = shared.bars.get(&key) else {
            let text = match shared.bars.error(&key) {
                Some(err) => format!("Can't chart {symbol}: {err}"),
                None => format!("Fetching {symbol} {name}…"),
            };
            frame.render_widget(Paragraph::new(text).style(muted), heading);
            return;
        };
        let (decimals, fetched) = (*decimals, at.is_some());
        let mut bars = bars.clone();
        forming(&mut bars, interval.nanos(), &trades, quote, now());
        let bars = match factor {
            1 => bars,
            _ => resample(&bars, interval.nanos() * factor as i64),
        };
        if bars.is_empty() || plot.height == 0 {
            return;
        }
        let price = |value: f64| format_price(value, decimals);
        // Room on the right for the widest price.
        let (low, high) = chart::range(&bars);
        let mut wide = (price(high).len().max(price(low).len()) + 1) as u16;
        if !self.compare.is_empty() {
            wide = wide.max(9); // +123.45%
        }
        let picture = Rect {
            width: plot.width.saturating_sub(wide),
            ..plot
        };
        let columns = usize::from(picture.width);
        let (start, count) = window.window(bars.len(), columns);
        self.size = (bars.len(), columns);
        let shown = &bars[start..start + count];
        let (first, last) = (&shown[0], &shown[count - 1]);
        // Older bars, as the view nears the oldest.
        if start < count / 2 {
            shared.bars.older(&key, factor);
            for other in &self.compare {
                shared.bars.older(&(other.clone(), interval), factor);
            }
        }
        // Other markets' closes, at each of its bars.
        let daily = interval == Interval::D1 && factor == 1;
        let others: Vec<(&str, Vec<f64>, Color)> = (self.compare.iter().zip(OTHERS.iter().cycle()))
            .filter_map(|(other, &color)| {
                let theirs = &shared.bars.get(&(other.clone(), interval))?.bars;
                let theirs = match factor {
                    1 => theirs.clone(),
                    _ => resample(theirs, interval.nanos() * factor as i64),
                };
                let closes = aligned(symbol, &bars, other, &theirs, daily);
                Some((other.as_str(), closes, color))
            })
            .collect();
        // In the Quantika window, a crosshair follows the pointer over the picture, on the bar
        // under it: drawn by the window, so a move draws the picture no more.
        let cell = media::cell_size();
        let cell = (u32::from(cell.0), u32::from(cell.1));
        let corner = (u32::from(picture.x) * cell.0, u32::from(picture.y) * cell.1);
        let pixels = (
            u32::from(picture.width) * cell.0,
            u32::from(picture.height) * cell.1,
        );
        shared.crosshairs.push(picture);
        let pointer = (shared.pointer)
            .filter(|_| shared.covered.is_empty())
            .and_then(|(x, y)| Some((x.checked_sub(corner.0)?, y.checked_sub(corner.1)?)))
            .filter(|&(x, y)| x < pixels.0 && y < pixels.1);
        let step = pixels.0 as f32 / count as f32;
        let hovered = pointer.map(|(x, _)| ((x as f32 / step) as usize).min(count - 1));
        let change = match first.open.0 {
            0 => 0.0,
            _ => (last.close.to_f64() / first.open.to_f64() - 1.0) * 100.0,
        };

        let arrow = if change >= 0.0 { "▲" } else { "▼" };
        // Its shape, but for candles, and its scale, but for linear.
        let versus = (!others.is_empty()).then(|| {
            let names: Vec<&str> = others.iter().map(|(other, ..)| *other).collect();
            format!("vs {} · {}", names.join(", "), self.versus.name())
        });
        let shown_as = [
            (shape != Shape::Candles).then(|| shape.title()),
            log.then_some("log"),
            versus.as_deref(),
        ];
        let shown_as: String = shown_as
            .iter()
            .flatten()
            .map(|it| format!("{it} · "))
            .collect();
        let mut title = vec![
            Span::raw(format!(
                "{symbol} · {name} · {shown_as}{} ",
                price(last.close.to_f64())
            )),
            Span::styled(
                format!("{arrow}{:.2}%", change.abs()),
                Style::new().fg(ui::direction_color(change)),
            ),
        ];
        let source = match (fetched, shared.bars.is_pending(&key)) {
            (_, true) => " · updating",
            (false, false) => " · from the catalog",
            (true, false) => "",
        };
        title.push(Span::styled(source, muted));
        let mine = shared.accounts.on_chart(symbol);
        let own = (shared.accounts.current()).map_or("", |(held, _)| held.currency());
        for (what, line) in &mine.held {
            let made = line.result.to_f64();
            title.push(Span::raw(format!(" · {} {what} ", qty_signed(line.qty))));
            title.push(Span::styled(signed(line.result, own), color(made)));
        }
        if large {
            // What it did since the day before's close, as the other panes have it.
            let day = |bar: &Bar| bar.ts.div_euclid(time::DAY);
            let before = bars[..start + count - 1]
                .iter()
                .rev()
                .find(|bar| day(bar) < day(last));
            let mut line = vec![
                Span::styled(format!("{symbol}  "), Style::new().bold()),
                Span::raw(format!("{} ", price(last.close.to_f64()))),
            ];
            if let Some(before) = before.filter(|bar| bar.close.0 != 0) {
                let change = (last.close.to_f64() / before.close.to_f64() - 1.0) * 100.0;
                let style = Style::new().fg(ui::direction_color(change));
                line.push(Span::styled(format!("{change:+.2}%"), style));
            }
            let first = self.frames.0.first().filter(|_| roomy);
            let end = first.map_or(heading.right(), |(_, rect)| rect.x);
            let at = Rect {
                width: end.saturating_sub(heading.x + 1),
                ..heading
            };
            ui::big(frame, at, Line::from(line));
            // What else its title says, what's held first, is under the timeframes, or where there's
            // no room for them with the bar's values.
            let mut said = title.split_off(2);
            said.rotate_left(1);
            said.push(Span::styled(format!(" · {shown_as}on screen "), muted));
            said.push(title.remove(1));
            if let Some(first) = said.iter_mut().find(|part| !part.content.is_empty()) {
                first.content = first.content.trim_start_matches(" · ").to_owned().into();
            }
            title = said;
            if let Some((_, first)) = self.frames.0.first().filter(|_| roomy) {
                let aside = Rect {
                    x: first.x,
                    y: heading.y + 1,
                    width: heading.right() - first.x,
                    height: 1,
                };
                theme::typed(Type::Right, aside);
                let line = Line::from(std::mem::take(&mut title));
                frame.render_widget(line.right_aligned(), aside);
            }
        } else {
            frame.render_widget(
                Paragraph::new(Line::from(std::mem::take(&mut title))),
                heading,
            );
        }

        // The bar under the pointer, else under the cursor, else the newest.
        let cursor = window
            .cursor
            .filter(|at| (start..start + count).contains(at));
        let read = hovered.map(|at| start + at).or(cursor);
        let under = &bars[read.unwrap_or(start + count - 1)];
        let when = |bar: &Bar| match interval < Interval::D1 {
            true => fmt_ts(bar.ts),
            false => fmt_date(bar.ts),
        };
        let mut values = vec![Span::styled(when(under), muted)];
        let ohlc = [
            ("O", under.open),
            ("H", under.high),
            ("L", under.low),
            ("C", under.close),
        ];
        for (label, value) in ohlc {
            values.push(Span::styled(format!("  {label} "), muted));
            values.push(Span::raw(price(value.to_f64())));
        }
        values.push(Span::styled("  V ", muted));
        values.push(Span::raw(compact(under.volume.to_f64())));
        if let Some([bid, _, ask, _]) = quote {
            values.push(Span::styled("  Bid ", muted));
            values.push(Span::styled(price(bid), Style::new().fg(RISE)));
            values.push(Span::styled("  Ask ", muted));
            values.push(Span::styled(price(ask), Style::new().fg(FALL)));
        }
        // Over every bar, so the filter has settled by the first one shown.
        let filtered: Vec<f64> = lowpass.map_or_else(Vec::new, |period| {
            let mut filter = LowPass::new(period);
            (bars.iter())
                .map(|bar| {
                    filter.update(bar.close.to_f64());
                    filter.value().unwrap_or_default()
                })
                .collect()
        });
        if let (Some(period), Some(value)) = (lowpass, filtered.get(start + count - 1)) {
            let value = read.map_or(*value, |at| filtered[at]);
            values.push(Span::styled(format!("  LP{period} "), muted));
            values.push(Span::styled(price(value), Style::new().fg(chart::OVERLAY)));
        }
        // Each indicator over every bar, so it has settled by the first one shown, and its
        // values at the bar read.
        let traced: Vec<(Study, Lines)> = (studies.iter())
            .map(|&study| (study, study.lines(&bars, interval)))
            .collect();
        let at = read.unwrap_or(start + count - 1);
        // The profile's are along the prices.
        for (study, lines) in traced.iter().filter(|(_, lines)| !lines.is_empty()) {
            values.push(Span::styled(
                format!("  {} ", study.name().to_uppercase()),
                muted,
            ));
            for (line, color) in lines.iter().filter(|(line, _)| line[at].is_finite()) {
                let text = match study.oscillator() {
                    true => format!("{:.2} ", line[at]),
                    false => format!("{} ", price(line[at])),
                };
                values.push(Span::styled(text, Style::new().fg(*color)));
            }
        }
        for (other, closes, color) in &others {
            if let Some(close) = closes.get(at).filter(|close| close.is_finite()) {
                values.push(Span::styled(format!("  {other} "), muted));
                values.push(Span::styled(price(*close), Style::new().fg(*color)));
            }
        }
        if !title.is_empty() {
            values.push(Span::raw("  "));
            values.append(&mut title);
        }
        frame.render_widget(Paragraph::new(Line::from(values)), info);

        // The picture, drawn again only when what it shows changed.
        let (smooth, set_beside);
        let mut painted: &[Bar] = match shape {
            Shape::HeikinAshi => {
                smooth = chart::heikin_ashi(&bars);
                &smooth[start..start + count]
            }
            _ => shown,
        };
        // Those over the prices, and the oscillator's, of the bars shown.
        let shown_of = |line: &Vec<f64>| line[start..start + count].to_vec();
        let mut over: Vec<(Vec<f64>, Color)> = (filtered.get(start..start + count))
            .map(|line| vec![(line.to_vec(), chart::OVERLAY)])
            .unwrap_or_default();
        let mut under = None;
        for (study, lines) in &traced {
            let lines = lines.iter().map(|(line, color)| (shown_of(line), *color));
            match study.oscillator() {
                true => under = Some((*study, lines.collect::<Vec<_>>())),
                false => over.extend(lines),
            }
        }
        let histogram = match &mut under {
            Some((Study::Macd, lines)) => lines.pop().map(|(bars, _)| bars),
            _ => None,
        };
        let panel = under.as_ref().map(|(study, lines)| {
            let values = (lines.iter().flat_map(|(line, _)| line))
                .chain(histogram.iter().flatten())
                .copied()
                .filter(|value| value.is_finite());
            let range = match study {
                Study::Macd => {
                    let (low, high) = values.fold((0.0, 0.0), |(low, high): (f64, f64), value| {
                        (low.min(value), high.max(value))
                    });
                    let room = ((high - low) * 0.1).max(1e-9);
                    (low - room, high + room)
                }
                _ => (0.0, 100.0),
            };
            let guides: &[f64] = match study {
                Study::Macd => &[0.0],
                Study::Stochastic => &[20.0, 80.0],
                _ => &[25.0],
            };
            Panel {
                lines,
                bars: histogram.as_deref().unwrap_or_default(),
                guides,
                range,
            }
        });
        // The other markets beside it: its own, and what's over it, look as they make them look.
        let theirs: Lines = (others.iter())
            .map(|(_, closes, color)| (closes[start..start + count].to_vec(), *color))
            .collect();
        let versus = self.versus;
        let made = beside(versus, painted, &mut over, &theirs, chart::range(painted));
        let compared = made.is_some();
        if let Some((bars, lines)) = made {
            set_beside = bars;
            painted = &set_beside;
            over.extend(lines);
        }
        // Prices of its own only mean anything on a scale of its own.
        let own = !compared || versus == Versus::Scales;
        let drawn = (self.drawings.get(symbol)).map_or(&[][..], Vec::as_slice);
        let mut levels = Vec::new();
        if own {
            levels.extend_from_slice(&mine.levels);
            levels.extend(drawn.iter().filter_map(|drawing| match drawing {
                Drawing::Level(price) => Some((*price, DRAWN)),
                Drawing::Line(_) => None,
            }));
        }
        let levels = &levels[..];
        // The lines drawn on it, from the bars their ends are in.
        let index = |ts: Ts| bars.partition_point(|bar| bar.ts <= ts) as f64 - 1.0 - start as f64;
        let segments: Vec<Segment> = (drawn.iter().filter(|_| own))
            .filter_map(|drawing| match *drawing {
                Drawing::Line([(t0, p0), (t1, p1)]) => {
                    Some(([index(t0), p0], [index(t1), p1], DRAWN))
                }
                Drawing::Level(_) => None,
            })
            .collect();
        let quote = quote.filter(|_| own);
        let percent = |value: f64| format!("{value:+.2}%");
        let ratio = |value: f64| format!("{value:.4}");
        let label: &dyn Fn(f64) -> String = match (compared, versus) {
            (true, Versus::Percent) => &percent,
            (true, Versus::Ratio) => &ratio,
            _ => &price,
        };
        let profile = (studies.contains(&Study::Profile))
            .then(|| indicators::profile(if compared { painted } else { shown }, 24))
            .flatten();
        // Room for the indicators over the prices too.
        let mut reach = levels.to_vec();
        let over_values = over.iter().flat_map(|(line, _)| line).copied();
        let (least, most) = (over_values.filter(|value| value.is_finite())).fold(
            (f64::INFINITY, f64::NEG_INFINITY),
            |(least, most), value| (least.min(value), most.max(value)),
        );
        reach.extend(
            [(least, MUTED), (most, MUTED)]
                .into_iter()
                .filter(|(v, _)| v.is_finite()),
        );
        let axis = Axis::new(chart::reach(chart::range(painted), &reach), log);
        let (tall, _) = chart::heights(pixels.1, panel.is_some());
        // Where a drawing goes: under the pointer, else on the close of the bar the line above
        // reads; kept while a popup covers it, so a right-click's menu draws where it was opened.
        let close = |at: usize| (bars[at].ts, bars[at].close.to_f64());
        let prices = f64::from(tall);
        self.aim = match pointer.zip(hovered) {
            _ if !own => None,
            Some(((_, y), at)) if f64::from(y) < prices => {
                Some((bars[start + at].ts, axis.price(f64::from(y) / prices)))
            }
            Some((_, at)) => Some(close(start + at)),
            None if !shared.covered.is_empty() => self.aim,
            None => Some(close(read.unwrap_or(start + count - 1))),
        };
        let after = bars.get(start + count).map_or(Ts::MAX, |bar| bar.ts);
        let marks: Vec<Mark> = (mine.fills.iter())
            .filter(|(ts, ..)| own && (first.ts..after).contains(ts))
            .map(|&(ts, y, buy)| Mark {
                x: (shown.partition_point(|bar| bar.ts <= ts) - 1) as f64,
                y,
                buy,
            })
            .collect();
        let drawn = format!(
            "chart {key:?} {shape:?} {log} {lowpass:?} {studies:?} {last:?} {start} {count} {cursor:?} {levels:?} {segments:?} {} {versus:?} {:?}",
            marks.len(),
            theirs
                .iter()
                .map(|(closes, _)| closes.last())
                .collect::<Vec<_>>(),
        );
        let candles = Plot {
            bars: painted,
            shape,
            lines: &over,
            panel,
            profile: profile.as_ref(),
            cursor: cursor.map(|at| at - start),
            axis,
            marks: &marks,
            levels,
            segments: &segments,
            room: 0,
        };
        // ponytail: draws and sends the whole picture again on each change; keep a picture
        // of the bars and draw only the cursor over it if moving it gets slow.
        let render = |width, height| chart::render(&candles, width, height);
        (self.pictures).picture(frame, picture, (0, drawn), render);
        self.plot = Some((picture, start, count));
        // Its last price, or what the others make of it.
        let close = match own {
            true => last.close.to_f64(),
            false => painted.last().map_or(0.0, |bar| bar.close.to_f64()),
        };
        let last = (close, ui::direction_color(change));
        draw_prices(frame, (picture, wide), (axis, tall), last, label);
        for &level in levels {
            draw_price(frame, (picture, wide), (axis, tall), level, label);
        }
        // The live bid and ask: lines the window draws over the picture, so a tick draws no
        // picture again, and their prices beside it, the last price over them where they meet.
        if let Some([bid, _, ask, _]) = quote {
            let prices = f64::from(tall);
            for (value, color) in [(bid, RISE), (ask, FALL)] {
                let y = axis.down(value) * prices;
                if shared.covered.is_empty() && (0.0..prices).contains(&y) {
                    theme::line(color, [corner.0, corner.1 + y as u32, pixels.0, 1]);
                }
                draw_price(frame, (picture, wide), (axis, tall), (value, color), label);
            }
            draw_price(frame, (picture, wide), (axis, tall), last, label);
        }
        // The crosshair, and its price and time on the axes.
        let crossed = pointer.zip(hovered).map(|((_, y), at)| {
            let middle = ((at as f32 + 0.5) * step) as u32;
            theme::line(MUTED, [corner.0 + middle, corner.1, 1, pixels.1]);
            theme::line(MUTED, [corner.0, corner.1 + y, pixels.0, 1]);
            let prices = f64::from(tall);
            if f64::from(y) < prices {
                let value = axis.price(f64::from(y) / prices);
                draw_price(frame, (picture, wide), (axis, tall), (value, MUTED), label);
            }
            let text = when(&bars[start + at]);
            let wide = (text.len() as u16).min(picture.width);
            let x = (picture.x + (middle / cell.0) as u16).saturating_sub(wide / 2);
            (x.min(picture.right().saturating_sub(wide)), wide, text)
        });
        // Where a line being drawn starts, as a dot the window draws.
        if let Some((ts, price)) = self.from.filter(|_| own && shared.covered.is_empty()) {
            let x = (index(ts) + 0.5) * f64::from(step);
            let y = axis.down(price) * f64::from(tall);
            if (0.0..f64::from(pixels.0)).contains(&x) && (0.0..f64::from(tall)).contains(&y) {
                let (x, y) = (corner.0 + x as u32, corner.1 + y as u32);
                theme::line(DRAWN, [x.saturating_sub(2), y.saturating_sub(2), 5, 5]);
            }
        }
        // The times along the bottom, but where the crosshair's is.
        let clear = crossed
            .as_ref()
            .map_or(0..0, |&(x, wide, _)| x.saturating_sub(1)..x + wide + 1);
        let at = |column: usize| start + column * count / columns.max(1);
        draw_times(frame, (times.x, times.y, picture.width), clear, |column| {
            bars.get(at(column)).map(when)
        });
        if let Some((x, wide, text)) = crossed {
            let style = Style::new().fg(Color::Black).bg(MUTED);
            frame.render_widget(
                Paragraph::new(text).style(style),
                Rect::new(x, times.y, wide, 1),
            );
        }
    }
}

/// Has `bars`, each `span` long, take the trades heard live, the newest first: the newest bar
/// while they're in it, then new ones after it on its grid. With no trades, as from OANDA, the
/// quote's middle is the price now.
// ponytail: volume counts only in the bars the trades began, as a fetched one has the rest.
fn forming(bars: &mut Vec<Bar>, span: Ts, trades: &[Trade], quote: Option<[f64; 4]>, now: Ts) {
    let fetched = bars.len();
    let middle = (quote.filter(|_| trades.is_empty())).map(|[bid, _, ask, _]| Trade {
        ts: now,
        price: (bid + ask) / 2.0,
        qty: 0.0,
        side: None,
    });
    for trade in trades.iter().rev().chain(&middle) {
        let Some(last) = bars.last_mut() else {
            return;
        };
        if trade.ts < last.ts || !trade.price.is_finite() {
            continue;
        }
        let price = Price::from_f64(trade.price);
        if trade.ts < last.ts + span {
            last.high = last.high.max(price);
            last.low = last.low.min(price);
            last.close = price;
        } else {
            let ts = last.ts + (trade.ts - last.ts) / span * span;
            let volume = Qty::default();
            let (open, high, low, close) = (price, price, price, price);
            bars.push(Bar {
                ts,
                open,
                high,
                low,
                close,
                volume,
            });
        }
        if bars.len() > fetched
            && let Some(last) = bars.last_mut()
        {
            last.volume += Qty::from_f64(trade.qty);
        }
    }
}

/// Prices down the right of `picture`, `wide` columns wide, by `axis`, on every few rows of the
/// `tall` pixels of the picture its prices take, and the last one in its color.
pub(super) fn draw_prices(
    frame: &mut Frame,
    (picture, wide): (Rect, u16),
    (axis, pixels): (Axis, f32),
    last: (f64, Color),
    price: &dyn Fn(f64) -> String,
) {
    let tall = rows(pixels);
    for row in (0..tall as u16).step_by(usize::from((tall as u16 / 5).max(2))) {
        let value = axis.price((f64::from(row) + 0.5) / tall);
        let label = Paragraph::new(price(value)).style(Style::new().fg(MUTED));
        let at = Rect::new(picture.right(), picture.y + row, wide, 1);
        frame.render_widget(label.right_aligned(), at);
    }
    draw_price(frame, (picture, wide), (axis, pixels), last, price);
}

/// How many rows tall prices `pixels` tall are.
fn rows(pixels: f32) -> f64 {
    let (_, cell) = media::cell_size();
    f64::from(pixels) / f64::from(cell.max(1))
}

/// The price `value` on its row of what [`draw_prices`] draws, in black on its color.
pub(super) fn draw_price(
    frame: &mut Frame,
    (picture, wide): (Rect, u16),
    (axis, pixels): (Axis, f32),
    (value, color): (f64, Color),
    price: &dyn Fn(f64) -> String,
) {
    let row = (axis.down(value) * rows(pixels)) as u16;
    if row < picture.height && (axis.low..=axis.high).contains(&value) {
        let label = Paragraph::new(price(value)).style(Style::new().fg(Color::Black).bg(color));
        let at = Rect::new(picture.right(), picture.y + row, wide, 1);
        frame.render_widget(label.right_aligned(), at);
    }
}

/// What `when` says of the columns along a row, from its x, its y and its width, as far apart as
/// they are wide, but where one would reach into `clear`.
pub(super) fn draw_times(
    frame: &mut Frame,
    (x, y, width): (u16, u16, u16),
    clear: std::ops::Range<u16>,
    when: impl Fn(usize) -> Option<String>,
) {
    let mut column = 0;
    while let Some(text) = when(usize::from(column)) {
        let spacing = (text.len() + 3) as u16;
        if column + spacing > width {
            return;
        }
        let (from, to) = (x + column, x + column + text.len() as u16);
        if !(from < clear.end && clear.start < to) {
            let text = Paragraph::new(text).style(Style::new().fg(MUTED));
            frame.render_widget(text, Rect::new(from, y, spacing, 1));
        }
        column += spacing;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chart_s_zoom_scroll_and_cursor_stay_inside_its_bars() {
        use KeyCode::{Char, End, Esc, Home, Left, PageUp, Right};
        let mut view = Window::default();
        let key = |view: &mut Window, code| view.on_key(code, 100, 40);
        // 100 bars in 40 columns: the newest 40, one a column.
        assert_eq!(view.window(100, 40), (60, 40));
        assert_eq!(view.window(5, 40), (0, 5), "fewer bars than columns");
        key(&mut view, Char('+'));
        assert_eq!(view.window(100, 40), (68, 32));
        for _ in 0..20 {
            key(&mut view, Char('+'));
        }
        assert_eq!(view.window(100, 40), (90, FEWEST));
        for _ in 0..30 {
            key(&mut view, Char('-'));
        }
        assert_eq!(view.window(100, 40), (0, 100));

        let mut view = Window::default();
        key(&mut view, PageUp);
        assert_eq!(view.window(100, 40), (40, 40));
        key(&mut view, Home);
        assert_eq!(view.window(100, 40), (0, 40));
        key(&mut view, End);
        assert_eq!(view.window(100, 40), (60, 40));
        // The cursor starts by the newest bar, and the view follows it out of the window.
        key(&mut view, Left);
        assert_eq!(view.cursor, Some(98));
        for _ in 0..50 {
            key(&mut view, Left);
        }
        let (start, count) = view.window(100, 40);
        assert_eq!(view.cursor, Some(48));
        assert!((start..start + count).contains(&48), "{start} {count}");
        for _ in 0..200 {
            key(&mut view, Right);
        }
        assert_eq!((view.cursor, view.window(100, 40)), (Some(99), (60, 40)));
        key(&mut view, Esc);
        assert_eq!(view.cursor, None);
        assert!(!Window::default().on_key(Char('+'), 0, 40), "no bars yet");
    }

    #[test]
    fn other_markets_line_up_by_the_day_they_went_with_and_are_set_beside_it() {
        use quantika_core::time::{DAY, HOUR};
        let bar = |ts: Ts, close: f64| Bar {
            ts,
            open: Price::from_f64(close),
            high: Price::from_f64(close),
            low: Price::from_f64(close),
            close: Price::from_f64(close),
            volume: Qty::default(),
        };
        // New York's Monday to Wednesday, and Tokyo's Tuesday to Thursday: each Tokyo day goes
        // with New York's the day before.
        let spy: Vec<Bar> = (0..3)
            .map(|day| bar(day * DAY + 14 * HOUR, 100.0 + day as f64))
            .collect();
        let nikkei: Vec<Bar> = (1..4)
            .map(|day| bar(day * DAY, 10.0 * day as f64))
            .collect();
        assert_eq!(
            aligned("SPY", &spy, "^N225", &nikkei, true),
            [10.0, 20.0, 30.0]
        );
        // By the hour, the last at or before; none before the first.
        let hours = aligned("SPY", &spy, "^N225", &nikkei, false);
        assert!(hours[0].is_nan() && hours[1..] == [10.0, 20.0], "{hours:?}");

        let theirs: Lines = vec![(vec![f64::NAN, 50.0, 25.0], Color::Cyan)];
        let mut over: Lines = vec![(vec![100.0, 101.0, 102.0], Color::Yellow)];
        let (bars, lines) = beside(Versus::Percent, &spy, &mut over, &theirs, (0.0, 1.0)).unwrap();
        let closes = |bars: &[Bar]| {
            bars.iter()
                .map(|bar| bar.close.to_f64())
                .collect::<Vec<_>>()
        };
        assert_eq!(closes(&bars), [0.0, 1.0, 2.0], "percent from the first");
        let near = (over[0].0.iter().zip([0.0, 1.0, 2.0])).all(|(a, b)| (a - b).abs() < 1e-9);
        assert!(near, "and what's over it: {over:?}");
        assert!(
            lines[0].0[0].is_nan() && lines[0].0[1..] == [0.0, -50.0],
            "{lines:?}"
        );
        let mut none = Lines::new();
        let (bars, _) = beside(Versus::Ratio, &spy, &mut none, &theirs, (0.0, 1.0)).unwrap();
        assert_eq!(
            closes(&bars),
            [2.0, 2.02, 4.08],
            "its first close before theirs"
        );
        let (bars, _) = beside(Versus::Spread, &spy, &mut none, &theirs, (0.0, 1.0)).unwrap();
        assert_eq!(closes(&bars), [50.0, 51.0, 77.0]);
        let (bars, lines) =
            beside(Versus::Scales, &spy, &mut none, &theirs, (100.0, 102.0)).unwrap();
        assert_eq!(
            (closes(&bars), &lines[0].0[1..]),
            (vec![100.0, 101.0, 102.0], &[102.0, 100.0][..])
        );
        let nothing: Lines = vec![(vec![f64::NAN; 3], Color::Cyan)];
        assert!(beside(Versus::Percent, &spy, &mut none, &nothing, (0.0, 1.0)).is_none());
    }

    #[test]
    fn live_trades_make_the_newest_bar_and_the_ones_after_it() {
        let price = Price::from_f64;
        let bar = |ts, close: f64| Bar {
            ts,
            open: price(close),
            high: price(close),
            low: price(close),
            close: price(close),
            volume: Qty::from_f64(5.0),
        };
        let trade = |ts, price: f64| Trade {
            ts,
            price,
            qty: 1.0,
            side: None,
        };
        // Bars a minute long at 0 and 60; trades, the newest first, from before them to after.
        let mut bars = vec![bar(0, 10.0), bar(60, 11.0)];
        let trades = [
            trade(150, 9.0),
            trade(130, 13.0),
            trade(70, 12.0),
            trade(30, 99.0),
        ];
        forming(&mut bars, 60, &trades, None, 200);
        assert_eq!(bars[0], bar(0, 10.0), "one already over stays as fetched");
        let [_, newest, after] = &bars[..] else {
            panic!("{bars:?}");
        };
        assert_eq!(
            (newest.high, newest.close, newest.volume),
            (price(12.0), price(12.0), Qty::from_f64(5.0))
        );
        assert_eq!(after.ts, 120, "on the bars' grid");
        let ohlc = [after.open, after.high, after.low, after.close];
        assert_eq!(
            (ohlc, after.volume),
            ([13.0, 13.0, 9.0, 9.0].map(price), Qty::from_f64(2.0))
        );
        // No trades: the quote's middle, now.
        let mut bars = vec![bar(0, 10.0)];
        forming(&mut bars, 60, &[], Some([1.0, 0.0, 1.2, 0.0]), 90);
        assert_eq!((bars.len(), bars[1].ts, bars[1].close), (2, 60, price(1.1)));
    }

    #[test]
    fn the_wheel_zooms_where_the_pointer_is_and_dragging_scrolls() {
        // 100 bars in 40 columns, the pointer a quarter across, on bar 70 of 60..100.
        let mut view = Window::default();
        view.zoom_at(true, 0.25, 100, 40);
        let (start, count) = view.window(100, 40);
        assert_eq!(count, 32);
        assert_eq!(start + count / 4, 70, "still under the pointer");
        // Out to 41, which from bar 70 would reach past the newest: it stops there.
        view.zoom_at(false, 0.25, 100, 40);
        assert_eq!(view.window(100, 40), (59, 41), "back at the newest");
        // Dragged right by 10 bars from the newest, then left past it.
        view.drag(0, 10, 100, 40);
        assert_eq!(view.window(100, 40), (49, 41));
        view.drag(10, -30, 100, 40);
        assert_eq!(view.window(100, 40), (59, 41));
        view.drag(0, 500, 100, 40);
        assert_eq!(view.window(100, 40), (0, 41), "no further than the oldest");
    }
}
