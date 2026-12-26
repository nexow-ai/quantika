//! Signals: what the watchlist's markets, or a library group's, did lately that traders watch
//! for, read from their daily bars: the 50-day average crossing the 200-day, the RSI at an
//! extreme, a new 52-week high or low, a stretch of two standard deviations, a spike in volume
//! and the low-pass filter turning. The newest first, and Enter charts one.

use crossterm::event::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind};
use quantika_core::time::{DAY, HOUR, now};
use quantika_core::{Bar, Interval, Ts};
use quantika_data::Watch;
use quantika_data::library::{self, Category};
use quantika_data::yahoo::format_price;
use quantika_engine::indicators::{Atr, LowPass, Rsi, Sma, ZScore};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use serde_json::{Value, json};
use unicode_width::UnicodeWidthStr;

use super::bars::{DAILY, Key};
use super::{Action, Cmd, Shared, View, hint};
use crate::theme::{self, FALL, MUTED, RISE};
use crate::ui::{TabHits, tab_line};

/// The most of a group it reads: its most important.
const GROUP: usize = 60;
/// The most downloads at once.
const DOWNLOADS: usize = 4;
/// How many bars back an event is still news.
const RECENT: usize = 10;

/// What it looks for, as its tabs name them, after one for all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Cross,
    Rsi,
    Year,
    Stretch,
    Volume,
    Turn,
}

const KINDS: [(Kind, &str); 6] = [
    (Kind::Cross, "Crosses"),
    (Kind::Rsi, "RSI"),
    (Kind::Year, "52-week"),
    (Kind::Stretch, "Stretch"),
    (Kind::Volume, "Volume"),
    (Kind::Turn, "Turns"),
];

const SHOWN: &[Action] = &[
    ("↵ Chart", KeyCode::Enter),
    ("] Kind", KeyCode::Char(']')),
    ("r Refresh", KeyCode::Char('r')),
];

const WAITING: &[Action] = &[("] Kind", KeyCode::Char(']'))];

/// Something a market did, and which way it went.
#[derive(Clone, Debug, PartialEq)]
pub struct Signal {
    pub kind: Kind,
    pub up: bool,
    /// As it reads: "golden cross", "RSI 78", "4.1× volume".
    pub said: String,
    /// From 0 to 1, to rank those of a kind.
    pub strength: f64,
    /// The bar it happened on, or, for a state, came into it.
    pub at: Ts,
}

/// The last `RECENT` bars' indices where `event` happened, the newest first.
fn lately(count: usize, event: impl Fn(usize) -> bool) -> Option<usize> {
    (count.saturating_sub(RECENT).max(1)..count)
        .rev()
        .find(|&at| event(at))
}

/// How many bars back from the last `state` has held: 0 if only on the last.
fn held(count: usize, state: impl Fn(usize) -> bool) -> usize {
    (0..count)
        .rev()
        .take_while(|&at| state(at))
        .count()
        .saturating_sub(1)
}

/// What `bars`, a market's daily ones in order, did lately.
// ponytail: each kind's strength is a rough score, to rank those of a kind, not across kinds.
pub fn scan(bars: &[Bar]) -> Vec<Signal> {
    let count = bars.len();
    if count < 30 {
        return Vec::new();
    }
    let close: Vec<f64> = bars.iter().map(|bar| bar.close.to_f64()).collect();
    let volume: Vec<f64> = bars.iter().map(|bar| bar.volume.to_f64()).collect();
    let series = |mut next: Box<dyn FnMut(usize) -> Option<f64>>| -> Vec<Option<f64>> {
        (0..count).map(&mut next).collect()
    };
    let (mut fast, mut slow) = (Sma::new(50), Sma::new(200));
    let gap = series(Box::new(|at| {
        fast.update(close[at]);
        slow.update(close[at]);
        Some(fast.value()? - slow.value()?)
    }));
    let mut rsi = Rsi::new(14);
    let rsi = series(Box::new(|at| {
        rsi.update(close[at]);
        rsi.value()
    }));
    let mut z = ZScore::new(20);
    let z = series(Box::new(|at| {
        z.update(close[at]);
        z.value()
    }));
    let mut atr = Atr::new(14);
    let atr = series(Box::new(|at| {
        let bar = &bars[at];
        atr.update(bar.high.to_f64(), bar.low.to_f64(), close[at]);
        atr.value()
    }));
    // The volume of the 20 bars before each.
    let mut usual = Sma::new(20);
    let usual = series(Box::new(|at| {
        let before = usual.value();
        usual.update(volume[at]);
        before
    }));
    let mut low = LowPass::new(20);
    let low = series(Box::new(|at| {
        low.update(close[at]);
        low.value()
    }));
    let last = count - 1;
    let range = atr[last].filter(|range| *range > 0.0);
    let in_ranges = |distance: f64, most: f64| range.map_or(0.0, |r| distance.abs() / r / most);
    let mut found = Vec::new();
    let mut say = |kind, up, said: String, strength: f64, at: usize| {
        let strength = strength.clamp(0.0, 1.0);
        let at = bars[at].ts;
        found.push(Signal {
            kind,
            up,
            said,
            strength,
            at,
        });
    };

    let above = |at: usize| gap[at].map(|gap| gap > 0.0);
    if let Some(at) = lately(count, |at| {
        above(at)
            .zip(above(at - 1))
            .is_some_and(|(now, then)| now != then)
    }) {
        let up = above(at) == Some(true);
        let said = if up { "golden cross" } else { "death cross" };
        let strength = in_ranges(gap[last].unwrap_or(0.0), 2.0);
        say(Kind::Cross, up, said.into(), strength, at);
    }

    if let Some(now) = rsi[last].filter(|rsi| !(30.0..=70.0).contains(rsi)) {
        let up = now > 70.0;
        let beyond = |rsi: f64| if up { rsi > 70.0 } else { rsi < 30.0 };
        let since = held(count, |at| rsi[at].is_some_and(beyond));
        let past = if up { now - 70.0 } else { 30.0 - now };
        say(
            Kind::Rsi,
            up,
            format!("RSI {now:.0}"),
            past / 20.0,
            last - since,
        );
    }

    // A close above or below every close of the year before it, with a year to look back on.
    let year = |at: usize| {
        let from = bars[at].ts - 365 * DAY;
        let first = bars.iter().position(|bar| bar.ts >= from)?;
        (first > 0 || bars[0].ts <= from + 5 * DAY).then_some(first)
    };
    let extreme = |at: usize, up: bool| {
        let first = year(at)?;
        let before = close[first..at].iter().copied();
        let edge = if up {
            before.fold(f64::MIN, f64::max)
        } else {
            before.fold(f64::MAX, f64::min)
        };
        let past = if up {
            close[at] > edge
        } else {
            close[at] < edge
        };
        past.then_some(edge)
    };
    let newest = |up| lately(count, |at| extreme(at, up).is_some());
    let newest = match (newest(true), newest(false)) {
        (Some(high), Some(low)) => Some((high.max(low), high > low)),
        (high, low) => high.map(|at| (at, true)).or(low.map(|at| (at, false))),
    };
    if let Some((at, up)) = newest {
        let edge = extreme(at, up).unwrap_or(close[at]);
        let beyond = if up {
            close[last] - edge
        } else {
            edge - close[last]
        };
        let said = if up { "52-week high" } else { "52-week low" };
        say(
            Kind::Year,
            up,
            said.into(),
            in_ranges(beyond.max(0.0), 2.0),
            at,
        );
    }

    if let Some(now) = z[last].filter(|z| z.abs() >= 2.0) {
        let since = held(count, |at| {
            z[at].is_some_and(|z| z.abs() >= 2.0 && (z > 0.0) == (now > 0.0))
        });
        let strength = (now.abs() - 2.0) / 2.0;
        say(
            Kind::Stretch,
            now > 0.0,
            format!("z {now:+.1}"),
            strength,
            last - since,
        );
    }

    let spike = |at: usize| {
        usual[at]
            .filter(|usual| *usual > 0.0)
            .map(|usual| volume[at] / usual)
    };
    if let Some(at) = lately(count, |at| spike(at).is_some_and(|times| times >= 3.0)) {
        let times = spike(at).unwrap_or(0.0);
        let up = close[at] >= close[at - 1];
        say(
            Kind::Volume,
            up,
            format!("{times:.1}× volume"),
            (times - 1.0) / 7.0,
            at,
        );
    }

    // Once the filter has settled.
    let slope = |at: usize| Some(low[at]? - low[at - 1]?).filter(|slope| *slope != 0.0);
    if let Some(at) = lately(count, |at| {
        at > 40
            && slope(at)
                .zip(slope(at - 1))
                .is_some_and(|(now, then)| (now > 0.0) != (then > 0.0))
    }) {
        let up = slope(at).is_some_and(|slope| slope > 0.0);
        let said = if up { "turned up" } else { "turned down" };
        let moved = low[last].zip(low[at]).map_or(0.0, |(now, then)| now - then);
        // Once it has gone a quarter of a day's range its new way: before, it's a wobble.
        let strength = in_ranges(moved, 1.0);
        if strength >= 0.25 {
            say(Kind::Turn, up, said.into(), strength, at);
        }
    }
    found
}

/// The day a daily bar that opened at `ts` is of: some open the evening before, in UTC.
fn day(ts: Ts) -> i64 {
    (ts + 3 * HOUR).div_euclid(DAY)
}

/// How long ago a bar of `at` was, in days: `now`'s UTC day less the bar's.
fn age(at: Ts, now: Ts) -> String {
    match now.div_euclid(DAY) - day(at) {
        ..=0 => "today".into(),
        1 => "1 day".into(),
        days => format!("{days} days"),
    }
}

fn key(watch: &Watch) -> Key {
    (watch.symbol.clone(), Interval::D1)
}

pub struct Signals {
    /// A category of the library and a region of it, else the watchlist.
    group: Option<(Category, &'static str)>,
    watch: Vec<Watch>,
    /// What each market did, by its index in `watch`, the newest first, and what it was read
    /// from: each market's bars, by how many there are and the last.
    found: Vec<(usize, Signal)>,
    from: Vec<(usize, Ts, i64)>,
    /// How many of them have bars, and how many couldn't be had.
    read: usize,
    failed: usize,
    /// 0 for all, else which of [`KINDS`] after it.
    tab: usize,
    row: usize,
    top: usize,
    list: Rect,
    tabs: TabHits,
}

impl Signals {
    pub fn open(saved: &Value) -> Signals {
        let category = saved["category"].as_str().and_then(Category::from_key);
        let group = category.and_then(|category| {
            let regions = library::regions(category);
            let region = regions.into_iter().find(|r| saved["region"] == *r);
            Some((category, region?))
        });
        let tab = KINDS.iter().position(|(_, name)| saved["kind"] == *name);
        Signals {
            group,
            watch: Vec::new(),
            found: Vec::new(),
            from: Vec::new(),
            read: 0,
            failed: 0,
            tab: tab.map_or(0, |tab| tab + 1),
            row: 0,
            top: 0,
            list: Rect::default(),
            tabs: TabHits::default(),
        }
    }

    /// Reads the watchlist or the group, and scans again what changed.
    fn load(&mut self, shared: &Shared) {
        self.watch = match self.group {
            Some((category, region)) => (library::search(Some(category), Some(region), ""))
                .take(GROUP)
                .map(|market| Watch {
                    symbol: market.symbol.into(),
                    label: market.label.into(),
                    name: market.name.into(),
                })
                .collect(),
            None => shared.catalog.watchlist().unwrap_or_default(),
        };
        let bars = |watch: &Watch| shared.bars.get(&key(watch)).map(|bars| &bars.bars[..]);
        let from: Vec<_> = (self.watch.iter())
            .map(|watch| {
                let bars = bars(watch).unwrap_or_default();
                let last = bars.last().map_or((0, 0), |bar| (bar.ts, bar.close.0));
                (bars.len(), last.0, last.1)
            })
            .collect();
        self.failed = (self.watch.iter())
            .filter(|watch| bars(watch).is_none() && shared.bars.error(&key(watch)).is_some())
            .count();
        if from == self.from {
            return;
        }
        self.read = from.iter().filter(|(count, ..)| *count > 0).count();
        self.found = (self.watch.iter().enumerate())
            .flat_map(|(index, watch)| {
                let signals = scan(bars(watch).unwrap_or_default());
                signals.into_iter().map(move |signal| (index, signal))
            })
            .collect();
        self.found
            .sort_by(|a, b| (b.1.at.cmp(&a.1.at)).then(b.1.strength.total_cmp(&a.1.strength)));
        self.from = from;
    }

    fn shown(&self) -> Vec<&(usize, Signal)> {
        let kind = self.tab.checked_sub(1).map(|tab| KINDS[tab].0);
        (self.found.iter())
            .filter(|(_, signal)| kind.is_none_or(|kind| signal.kind == kind))
            .collect()
    }

    fn go(&mut self, by: isize) {
        let last = self.shown().len().saturating_sub(1);
        self.row = self.row.saturating_add_signed(by).min(last);
    }

    fn step(&mut self, by: isize) {
        let tabs = KINDS.len() as isize + 1;
        self.tab = (self.tab as isize + by).rem_euclid(tabs) as usize;
        (self.row, self.top) = (0, 0);
    }

    /// The chart of the market selected, daily as what it says is.
    fn chart(&self) -> Cmd {
        let shown = self.shown();
        let Some((index, _)) = shown.get(self.row) else {
            return Cmd::None;
        };
        let symbol = self.watch[*index].symbol.clone();
        Cmd::Chart(symbol, Some(DAILY), true)
    }
}

impl View for Signals {
    fn key(&self) -> &'static str {
        "signals"
    }

    fn market(&self, _: &Shared) -> Option<String> {
        let shown = self.shown();
        let (index, _) = shown.get(self.row)?;
        Some(self.watch[*index].symbol.clone())
    }

    fn title(&self, _: &Shared) -> String {
        let Some((category, region)) = self.group else {
            return "Signals, the watchlist".into();
        };
        let ((icon, of), (flag, name)) = (category.title(), library::region(region));
        format!("Signals, {icon} {of}, {flag} {name}")
    }

    fn actions(&self) -> &'static [Action] {
        match self.found.is_empty() {
            true => WAITING,
            false => SHOWN,
        }
    }

    /// The arrows go through what it found and Enter charts one; `[` and `]` go through its
    /// kinds, and `r` gets the bars again.
    fn on_key(&mut self, key_event: KeyEvent, shared: &mut Shared) -> Cmd {
        match key_event.code {
            KeyCode::Enter => return self.chart(),
            KeyCode::Char('b') if self.market(shared).is_some() => return Cmd::Order,
            KeyCode::Char(']') => self.step(1),
            KeyCode::Char('[') => self.step(-1),
            KeyCode::Char('r') => {
                for watch in &self.watch {
                    shared.bars.refresh(&key(watch));
                }
            }
            KeyCode::Up => self.go(-1),
            KeyCode::Down => self.go(1),
            KeyCode::PageUp => self.go(-10),
            KeyCode::PageDown => self.go(10),
            KeyCode::Home => self.row = 0,
            KeyCode::End => self.go(isize::MAX / 2),
            _ => {}
        }
        Cmd::None
    }

    /// A click on a tab shows its kind, and one on a row selects it, or charts it if it was.
    fn on_mouse(&mut self, mouse: MouseEvent, _: &mut Shared) -> Cmd {
        match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                if let Some(at) = self.tabs.at(mouse.column, mouse.row) {
                    (self.tab, self.row, self.top) = (at, 0, 0);
                } else if (self.list.y..self.list.bottom()).contains(&mouse.row) {
                    let row = self.top + usize::from(mouse.row - self.list.y);
                    if row == self.row {
                        return self.chart();
                    }
                    self.row = row;
                    self.go(0);
                }
            }
            MouseEventKind::ScrollUp => self.go(-3),
            MouseEventKind::ScrollDown => self.go(3),
            _ => {}
        }
        Cmd::None
    }

    fn tend(&mut self, shared: &mut Shared) -> bool {
        self.load(shared);
        let keys: Vec<Key> = self.watch.iter().map(key).collect();
        (shared.bars).tend_some(keys, DOWNLOADS, &shared.catalog, &shared.tx)
    }

    fn saved(&self, _: &Shared) -> Value {
        let mut saved = match self.group {
            Some((category, region)) => json!({"category": category.key(), "region": region}),
            None => json!({}),
        };
        if let Some(tab) = self.tab.checked_sub(1) {
            saved["kind"] = json!(KINDS[tab].1);
        }
        saved
    }

    fn shows(&self, saved: &Value) -> bool {
        let group = self
            .group
            .map(|(category, region)| (category.key(), region));
        (saved["category"].as_str()).zip(saved["region"].as_str()) == group
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, _: bool, shared: &mut Shared) {
        (self.tabs, self.list) = (TabHits::default(), Rect::default());
        self.load(shared);
        if area.height < 3 {
            return;
        }
        let muted = Style::new().fg(MUTED);
        let [top, about, body] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Fill(1),
        ])
        .areas(area);
        let count = |kind: Option<Kind>| {
            (self.found.iter())
                .filter(|(_, signal)| kind.is_none_or(|kind| signal.kind == kind))
                .count()
        };
        let titles: Vec<String> = std::iter::once(format!("All {}", count(None)))
            .chain(
                KINDS
                    .iter()
                    .map(|(kind, name)| format!("{name} {}", count(Some(*kind)))),
            )
            .collect();
        let (line, hits) = tab_line(&titles, &[], self.tab, top);
        frame.render_widget(Paragraph::new(line), top);
        self.tabs = hits;

        let ups = self.found.iter().filter(|(_, signal)| signal.up).count();
        let mut said = vec![Span::styled(
            format!("{} of {} markets read · ", self.read, self.watch.len()),
            muted,
        )];
        said.push(Span::styled(format!("▲ {ups}"), Style::new().fg(RISE)));
        let downs = self.found.len() - ups;
        said.push(Span::styled(format!("  ▼ {downs}"), Style::new().fg(FALL)));
        said.push(Span::styled(" · daily bars, the newest first", muted));
        if shared.offline
            && let Some(offline) = shared.bars.offline(self.watch.iter().map(key))
        {
            said.push(Span::styled(format!(" · {offline}"), muted));
        } else if self.failed > 0 {
            said.push(Span::styled(
                format!(" · {} couldn't be had", self.failed),
                muted,
            ));
        }
        frame.render_widget(Paragraph::new(Line::from(said)), about);

        let shown: Vec<(usize, Signal)> = self.shown().into_iter().cloned().collect();
        if shown.is_empty() {
            let said = match (self.read, shared.offline) {
                (0, true) => "Offline: it reads the markets' bars once Quantika is online.",
                (0, false) => "Asking for the markets' daily bars…",
                _ => "None lately.",
            };
            return hint(frame, body, said);
        }
        let visible = usize::from(body.height);
        self.row = self.row.min(shown.len() - 1);
        self.top = self
            .top
            .min(self.row)
            .max((self.row + 1).saturating_sub(visible));
        let wide = body.width >= 90;
        let today = now();
        let lines: Vec<Line> = (shown.iter().enumerate().skip(self.top).take(visible))
            .map(|(row, (index, signal))| {
                let watch = &self.watch[*index];
                let (arrow, color) = if signal.up {
                    ("▲", RISE)
                } else {
                    ("▼", FALL)
                };
                let filled = (signal.strength * 5.0).round() as usize;
                let meter = format!("{}{}", "▮".repeat(filled), "▯".repeat(5 - filled));
                let mut label = Style::new().add_modifier(Modifier::BOLD);
                if row == self.row {
                    label = label.add_modifier(Modifier::REVERSED);
                }
                let mut spans = vec![
                    Span::styled(format!("{arrow} "), Style::new().fg(color)),
                    Span::styled(
                        format!(
                            "{}{}",
                            watch.label,
                            " ".repeat(10usize.saturating_sub(watch.label.width()))
                        ),
                        label,
                    ),
                    Span::raw(format!(" {:<14}", signal.said)),
                    Span::styled(meter, Style::new().fg(theme::accent())),
                    Span::styled(format!(" {:>8}", age(signal.at, today)), muted),
                ];
                if wide {
                    // Its last close, and that day's change.
                    let cached = shared.bars.get(&key(watch));
                    let (bars, decimals) =
                        cached.map_or((&[][..], 2), |b| (&b.bars[..], b.decimals));
                    if let [.., before, last] = bars {
                        let (then, close) = (before.close.to_f64(), last.close.to_f64());
                        let change = if then > 0.0 {
                            100.0 * (close / then - 1.0)
                        } else {
                            0.0
                        };
                        let color = if change >= 0.0 { RISE } else { FALL };
                        let close = format_price(close, decimals);
                        spans.push(Span::raw(format!(" {close:>12}")));
                        let change = format!(" {change:>+6.1}%");
                        spans.push(Span::styled(change, Style::new().fg(color)));
                    }
                    let name: String = watch.name.chars().take(40).collect();
                    spans.push(Span::styled(format!("   {name}"), muted));
                }
                Line::from(spans)
            })
            .collect();
        frame.render_widget(Paragraph::new(lines), body);
        self.list = body;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quantika_core::{Price, Qty};

    /// Daily bars of `closes`, each a range of 2 around its close, with `volume`.
    fn bars(closes: &[f64], volume: impl Fn(usize) -> f64) -> Vec<Bar> {
        (closes.iter().enumerate())
            .map(|(at, &close)| Bar {
                ts: 20_000 * DAY + at as i64 * DAY,
                open: Price::from_f64(close),
                high: Price::from_f64(close + 1.0),
                low: Price::from_f64(close - 1.0),
                close: Price::from_f64(close),
                volume: Qty::from_f64(volume(at)),
            })
            .collect()
    }

    fn of(found: &[Signal], kind: Kind) -> Option<&Signal> {
        found.iter().find(|signal| signal.kind == kind)
    }

    const QUIET: fn(usize) -> f64 = |_| 1000.0;

    #[test]
    fn a_climb_after_a_long_fall_crosses_breaks_out_and_runs_hot() {
        // 400 days down from 200 to 100, then 60 up by 2 a day, to 220.
        let mut closes: Vec<f64> = (0..400).map(|day| 200.0 - day as f64 / 4.0).collect();
        closes.extend((1..=60).map(|day| 100.0 + day as f64 * 2.0));
        let found = scan(&bars(&closes, QUIET));
        assert_eq!(of(&found, Kind::Rsi).unwrap().said, "RSI 100");
        // Over every close of the 365 days before: from 176.5, 365 bars back.
        let year = of(&found, Kind::Year).unwrap();
        assert!(year.up && year.said == "52-week high", "{year:?}");
        let last = 20_000 * DAY + 459 * DAY;
        assert_eq!(year.at, last, "still making them");
        // A straight climb's last close is 1.65 deviations above its 20 days' mean.
        assert!(of(&found, Kind::Stretch).is_none(), "{found:?}");
        assert!(of(&found, Kind::Volume).is_none(), "{found:?}");
        assert!(found.iter().all(|f| (0.0..=1.0).contains(&f.strength)));

        // The day the 50-day average went over the 200-day, counted here on its own.
        let mean = |to: usize, n: usize| closes[to + 1 - n..=to].iter().sum::<f64>() / n as f64;
        let crossed = (400..closes.len())
            .find(|&at| mean(at, 50) > mean(at, 200))
            .unwrap();
        let found = scan(&bars(&closes[..=crossed + 3], QUIET));
        let cross = of(&found, Kind::Cross).unwrap();
        assert!(cross.up && cross.said == "golden cross", "{cross:?}");
        assert_eq!(cross.at, 20_000 * DAY + crossed as i64 * DAY);
        // Long ago, it's no news.
        let found = scan(&bars(&closes[..=crossed + RECENT], QUIET));
        assert!(of(&found, Kind::Cross).is_none(), "{found:?}");
    }

    #[test]
    fn a_jump_on_volume_stretches_and_a_top_turns_the_filter() {
        // 99 and 101 for 80 days, then a jump to 108 on five times the volume.
        let mut closes: Vec<f64> = (0..80).map(|day| [99.0, 101.0][day % 2]).collect();
        closes.push(108.0);
        let spike = |at| if at == 80 { 5000.0 } else { 1000.0 };
        let found = scan(&bars(&closes, spike));
        let stretch = of(&found, Kind::Stretch).unwrap();
        assert!(stretch.up && stretch.said.starts_with("z +"), "{stretch:?}");
        let volume = of(&found, Kind::Volume).unwrap();
        assert!(volume.up && volume.said == "5.0× volume", "{volume:?}");
        assert_eq!(volume.at, 20_000 * DAY + 80 * DAY);

        // 100 days up, then 12 down: the filter turns down a few days after the top.
        let mut closes: Vec<f64> = (0..100).map(|day| 100.0 + day as f64).collect();
        closes.extend((1..=12).map(|day| 199.0 - day as f64 * 2.0));
        let found = scan(&bars(&closes, QUIET));
        let turn = of(&found, Kind::Turn).unwrap();
        assert!(!turn.up && turn.said == "turned down", "{turn:?}");
        assert!(turn.at > 20_000 * DAY + 99 * DAY, "{turn:?}");
        assert!(
            scan(&bars(&closes[..20], QUIET)).is_empty(),
            "too few bars say nothing"
        );
    }

    #[test]
    fn an_age_is_in_days_of_the_bars() {
        let today = 20_100 * DAY + 15 * HOUR;
        assert_eq!(age(20_100 * DAY, today), "today");
        // A currency's bar opens at 22:00 the evening before.
        assert_eq!(age(20_100 * DAY - 2 * HOUR, today), "today");
        assert_eq!(age(20_099 * DAY, today), "1 day");
        assert_eq!(age(20_093 * DAY, today), "7 days");
        // Late in the day, today's bar is still today's.
        assert_eq!(age(20_100 * DAY, 20_100 * DAY + 22 * HOUR), "today");
    }
}
