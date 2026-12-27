//! A chart: one symbol at a timeframe of the row above it, as candles, bars or a line.

use std::sync::Arc;
use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind};
use quantika_core::num::compact;
use quantika_core::time::{fmt_date, fmt_ts, now};
use quantika_core::{Bar, Interval, Price, Qty, Ts, resample};
use quantika_data::yahoo::format_price;
use quantika_engine::indicators::LowPass;
use quantika_run::account::signed;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use serde_json::{Value, json};

use super::account::{color, qty_signed};
use super::bars::{Bars, DAILY, Key, TIMEFRAMES};
use super::feed::{Feed, Trade};
use super::pictures::Pictures;
use super::{Action, Cmd, Shared, View, hint};
use crate::chart::{self, Axis, Mark, Plot, Shape};
use crate::media;
use crate::theme::{self, FALL, MUTED, RISE};
use crate::ui::{self, TabHits, tab_line};

/// The fewest bars a chart zooms in to.
const FEWEST: usize = 10;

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
            ..Chart::default()
        }
    }

    /// Charts another symbol, at the same timeframe.
    pub fn set_symbol(&mut self, symbol: String) {
        self.symbol = symbol;
        self.window = Window::default();
        (self.feed, self.said, self.trades) = (None, 0, None);
    }

    /// The live feed's quote, and its trades, the newest first, as of a second ago at most.
    fn heard(&mut self) -> (Option<[f64; 4]>, Vec<Trade>) {
        let Some(Ok(feed)) = &self.feed else {
            return (None, Vec::new());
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
                ("l Low-pass", Char('l')),
                ("+ Zoom in", Char('+')),
                ("- Zoom out", Char('-')),
                ("r Refresh", Char('r')),
                ("! Alert", Char('!')),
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
            code if self.window.on_key(code, self.size.0, self.size.1) => {}
            KeyCode::Char('[') => self.set_timeframe(self.timeframe.saturating_sub(1)),
            KeyCode::Char(']') => self.set_timeframe(self.timeframe + 1),
            KeyCode::Char('c') => self.shape = self.shape.next(),
            KeyCode::Char('g') => self.log = !self.log,
            KeyCode::Char('l') => return Cmd::AskLowPass(self.lowpass),
            KeyCode::Char('!') => return Cmd::AskAlert(Some(self.symbol.clone())),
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
        if self.feed.is_none() && quantika_run::tape::check(&self.symbol).is_ok() {
            self.feed = Some(shared.feed(&self.symbol));
        }
        if let Some(Ok(feed)) = &self.feed {
            let said = feed.said();
            changed |= std::mem::replace(&mut self.said, said) != said;
        }
        changed
    }

    fn saved(&self, _: &Shared) -> Value {
        json!({
            "symbol": self.symbol,
            "timeframe": TIMEFRAMES[self.timeframe].0,
            "style": self.shape.name(),
            "log": self.log,
            "lowpass": self.lowpass,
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
        let [frames, heading, info, plot, times] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .areas(area);
        let labels = TIMEFRAMES.map(|(name, ..)| name.to_owned());
        let (line, hits) = tab_line(&labels, &[], timeframe, frames);
        self.frames = hits;
        frame.render_widget(Paragraph::new(line), frames);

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
        let wide = (price(high).len().max(price(low).len()) + 1) as u16;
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
        }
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
        let shown_as = [
            (shape != Shape::Candles).then(|| shape.title()),
            log.then_some("log"),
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
        frame.render_widget(Paragraph::new(Line::from(title)), heading);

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
        frame.render_widget(Paragraph::new(Line::from(values)), info);

        // The picture, drawn again only when what it shows changed.
        let smooth;
        let painted: &[Bar] = match shape {
            Shape::HeikinAshi => {
                smooth = chart::heikin_ashi(&bars);
                &smooth[start..start + count]
            }
            _ => shown,
        };
        let axis = Axis::new(chart::reach(chart::range(painted), &mine.levels), log);
        let after = bars.get(start + count).map_or(Ts::MAX, |bar| bar.ts);
        let marks: Vec<Mark> = (mine.fills.iter())
            .filter(|(ts, ..)| (first.ts..after).contains(ts))
            .map(|&(ts, y, buy)| Mark {
                x: (shown.partition_point(|bar| bar.ts <= ts) - 1) as f64,
                y,
                buy,
            })
            .collect();
        let drawn = format!(
            "chart {key:?} {shape:?} {log} {lowpass:?} {last:?} {start} {count} {cursor:?} {:?} {}",
            mine.levels,
            marks.len()
        );
        let candles = Plot {
            bars: painted,
            shape,
            overlay: filtered.get(start..start + count).unwrap_or_default(),
            cursor: cursor.map(|at| at - start),
            axis,
            marks: &marks,
            levels: &mine.levels,
            room: 0,
        };
        // ponytail: draws and sends the whole picture again on each change; keep a picture
        // of the bars and draw only the cursor over it if moving it gets slow.
        let render = |width, height| chart::render(&candles, width, height);
        (self.pictures).picture(frame, picture, (0, drawn), render);
        self.plot = Some((picture, start, count));
        let last = (last.close.to_f64(), ui::direction_color(change));
        draw_prices(frame, (picture, wide), (axis, pixels.1), last, &price);
        for &level in &mine.levels {
            draw_price(frame, (picture, wide), (axis, pixels.1), level, &price);
        }
        // The live bid and ask: lines the window draws over the picture, so a tick draws no
        // picture again, and their prices beside it, the last price over them where they meet.
        if let Some([bid, _, ask, _]) = quote {
            let prices = f64::from(chart::prices_height(pixels.1));
            for (value, color) in [(bid, RISE), (ask, FALL)] {
                let y = axis.down(value) * prices;
                if shared.covered.is_empty() && (0.0..prices).contains(&y) {
                    theme::line(color, [corner.0, corner.1 + y as u32, pixels.0, 1]);
                }
                draw_price(
                    frame,
                    (picture, wide),
                    (axis, pixels.1),
                    (value, color),
                    &price,
                );
            }
            draw_price(frame, (picture, wide), (axis, pixels.1), last, &price);
        }
        // The crosshair, and its price and time on the axes.
        let crossed = pointer.zip(hovered).map(|((_, y), at)| {
            let middle = ((at as f32 + 0.5) * step) as u32;
            theme::line(MUTED, [corner.0 + middle, corner.1, 1, pixels.1]);
            theme::line(MUTED, [corner.0, corner.1 + y, pixels.0, 1]);
            let prices = f64::from(chart::prices_height(pixels.1));
            if f64::from(y) < prices {
                let value = axis.price(f64::from(y) / prices);
                draw_price(
                    frame,
                    (picture, wide),
                    (axis, pixels.1),
                    (value, MUTED),
                    &price,
                );
            }
            let text = when(&bars[start + at]);
            let wide = (text.len() as u16).min(picture.width);
            let x = (picture.x + (middle / cell.0) as u16).saturating_sub(wide / 2);
            (x.min(picture.right().saturating_sub(wide)), wide, text)
        });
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
/// prices' part of its `pixels`, and the last one in its color.
pub(super) fn draw_prices(
    frame: &mut Frame,
    (picture, wide): (Rect, u16),
    (axis, pixels): (Axis, u32),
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

/// How many rows tall the prices are in a picture `pixels` tall.
fn rows(pixels: u32) -> f64 {
    let (_, cell) = media::cell_size();
    f64::from(chart::prices_height(pixels)) / f64::from(cell.max(1))
}

/// The price `value` on its row of what [`draw_prices`] draws, in black on its color.
pub(super) fn draw_price(
    frame: &mut Frame,
    (picture, wide): (Rect, u16),
    (axis, pixels): (Axis, u32),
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
