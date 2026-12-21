//! A backtest: its numbers, prices, equity, drawdown and fills, once it has run.

use crossterm::event::{KeyCode, KeyEvent};
use quantika_core::time::fmt_date;
use quantika_core::{Bar, Interval, Ts};
use quantika_data::yahoo::format_price;
use quantika_data::{Catalog, FillRow, RunInfo};
use quantika_engine::stats;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Cell, Paragraph, Row, Table};
use serde_json::{Value, json};

use super::pictures::{Lines, Pictures, short};
use super::{Action, Cmd, Shared, View, hint, right};
use crate::chart::{Fill, Mark, Series};
use crate::commands;
use crate::theme::{FALL, MUTED, RISE};
use crate::ui;

/// The four numbers that tell most of a run: each one's label and metric.
pub const KEY: [(&str, &str); 4] = [
    ("Return", "total_return"),
    ("Sharpe", "sharpe"),
    ("Max drawdown", "max_drawdown"),
    ("Trades", "trades"),
];

/// Metric `name` after its label, in the color of what it says.
pub fn key_number(label: &str, name: &str, value: f64) -> Line<'static> {
    let color = match name {
        "total_return" | "sharpe" => ui::direction_color(value),
        "max_drawdown" if value > 0.0 => FALL,
        _ => Color::Reset,
    };
    let bold = Style::new().fg(color).add_modifier(Modifier::BOLD);
    Line::from(vec![
        Span::styled(format!("{label} "), Style::new().fg(MUTED)),
        Span::styled(stats::format(name, value), bold),
    ])
}

/// The fewest rows its three charts take before its other numbers and its fills show.
const CHART_ROWS: u16 = 12;

/// A run's data, read from the catalog when it shows.
struct Record {
    id: i64,
    equity: Vec<(Ts, f64)>,
    fills: Vec<FillRow>,
    /// Its first symbol, as the command line names it, and its bars over the run, each at the
    /// time it closed as the equity and the fills are, if the catalog has them.
    symbol: String,
    bars: Vec<Bar>,
}

impl Record {
    fn read(catalog: &Catalog, run: &RunInfo) -> Record {
        let words: Vec<String> = run.spec.split_whitespace().map(str::to_owned).collect();
        let spec = commands::parse_spec(&words).ok();
        let symbol = (spec.as_ref())
            .and_then(|spec| spec.symbols.first().cloned())
            .unwrap_or_default();
        let bars = spec.and_then(|spec| {
            let (venue, name) = commands::split_symbol(&symbol).ok()?;
            let (id, _) = catalog.instrument(name, venue).ok()??;
            let series = catalog.open_series(id, spec.interval).ok()?;
            Some(closed(series.bars(), spec.interval, (run.from, run.to)))
        });
        Record {
            id: run.id,
            equity: catalog.run_equity(run.id).unwrap_or_default(),
            fills: catalog.run_fills(run.id).unwrap_or_default(),
            symbol,
            bars: bars.unwrap_or_default(),
        }
    }
}

#[derive(Default)]
pub struct RunPane {
    /// The run it shows, once there's one.
    pub id: Option<i64>,
    record: Option<Record>,
    pictures: Pictures,
}

impl RunPane {
    pub fn open(saved: &Value) -> RunPane {
        RunPane {
            id: saved["run"].as_i64(),
            ..RunPane::default()
        }
    }
}

impl View for RunPane {
    fn key(&self) -> &'static str {
        "backtest"
    }

    fn title(&self, _: &Shared) -> String {
        (self.id).map_or_else(|| "Backtest".into(), |id| format!("run #{id}"))
    }

    fn actions(&self) -> &'static [Action] {
        use KeyCode::{Char, Enter};
        match self.id {
            Some(_) => &[
                ("e Edit", Char('e')),
                ("m Monte Carlo", Char('m')),
                ("p Replay", Char('p')),
                ("x Delete", Char('x')),
                ("↵ New", Enter),
            ],
            None => &[("↵ New", Enter)],
        }
    }

    fn opened(&self) -> Cmd {
        match self.id {
            Some(_) => Cmd::None,
            None => Cmd::AskBacktest(None),
        }
    }

    fn on_key(&mut self, key: KeyEvent, _: &mut Shared) -> Cmd {
        match (key.code, self.id) {
            (KeyCode::Enter, _) => Cmd::AskBacktest(None),
            (KeyCode::Char('e'), Some(id)) => Cmd::EditRun(id),
            (KeyCode::Char('m'), Some(id)) => Cmd::MonteCarlo(id),
            (KeyCode::Char('p'), Some(id)) => Cmd::ReplayRun(id),
            (KeyCode::Char('x') | KeyCode::Delete, Some(id)) => Cmd::DeleteRun(id),
            _ => Cmd::None,
        }
    }

    fn saved(&self, _: &Shared) -> Value {
        json!({"run": self.id})
    }

    fn shows(&self, saved: &Value) -> bool {
        saved["run"].as_i64() == self.id
    }

    /// A run: its numbers, then its first symbol's prices with the fills marked, its equity
    /// beside holding that symbol and its drawdown, with the fills on the right when there's
    /// room, else under them.
    fn draw(&mut self, frame: &mut Frame, area: Rect, _: bool, shared: &mut Shared) {
        let muted = Style::new().fg(MUTED);
        let Some(id) = self.id else {
            let text = "No run yet. Enter asks for a strategy, its symbols and the dates to try.";
            return hint(frame, area, text);
        };
        let Some(run) = shared.runs.iter().find(|run| run.id == id) else {
            return hint(
                frame,
                area,
                &format!("Run #{id} isn't in the catalog any more. Enter runs another."),
            );
        };
        let view = match &self.record {
            Some(record) if record.id == id => record,
            _ => self.record.insert(Record::read(&shared.catalog, run)),
        };
        let metric = |name: &str| {
            (run.metrics.iter())
                .find(|(n, _)| n == name)
                .map_or(f64::NAN, |m| m.1)
        };

        // The numbers that tell most, then the rest in as many columns as fit.
        let key_lines = ui::pack(
            KEY.map(|(label, name)| key_number(label, name, metric(name))),
            area.width,
        );
        let rest: Vec<_> = (run.metrics.iter())
            .filter(|(name, _)| KEY.iter().all(|(_, key)| key != name))
            .collect();
        let columns = usize::from(area.width / 30).clamp(1, 4);
        let grid = rest.len().div_ceil(columns) as u16;
        let wide = area.width >= 70 + 54;
        // The rest of the numbers and the fills only if the charts keep enough rows to read.
        let key_rows = key_lines.len() as u16;
        let mut left = area.height.saturating_sub(2 + key_rows + CHART_ROWS);
        let mut take = |rows: u16| match rows <= left {
            true => {
                left -= rows;
                rows
            }
            false => 0,
        };
        let (grid, fill_rows) = (take(grid), take(if wide { 0 } else { 8 }));
        let [heading, key, numbers, _, body, fills] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(key_rows),
            Constraint::Length(grid),
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(fill_rows),
        ])
        .areas(area);
        let (charts, fills) = match wide {
            true => {
                let [charts, _, fills] = Layout::horizontal([
                    Constraint::Min(0),
                    Constraint::Length(2),
                    Constraint::Length(52),
                ])
                .areas(body);
                (charts, fills)
            }
            false => (body, fills),
        };

        let title = Line::from(vec![
            Span::raw(format!("#{} ", run.id)),
            Span::styled(
                format!(
                    "· {} to {} · {}",
                    fmt_date(run.from),
                    fmt_date(run.to),
                    run.spec
                ),
                muted,
            ),
        ]);
        frame.render_widget(Paragraph::new(title), heading);
        frame.render_widget(Paragraph::new(key_lines), key);
        let rows = (0..usize::from(grid)).map(|row| {
            Row::new((0..columns).flat_map(
                |column| match rest.get(column * usize::from(grid) + row) {
                    Some((name, value)) => [
                        Cell::from(Span::styled(name.replace('_', " "), muted)),
                        Cell::from(Line::from(stats::format(name, *value)).right_aligned()),
                    ],
                    None => [Cell::from(""), Cell::from("")],
                },
            ))
        });
        let widths = [Constraint::Length(17), Constraint::Length(10)].repeat(columns);
        frame.render_widget(Table::new(rows, widths).column_spacing(2), numbers);

        // The fills, newest first.
        let [fills_title, fills] =
            Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(fills);
        let title = Paragraph::new(format!("Fills · {}", view.fills.len()));
        frame.render_widget(title, fills_title);
        let rows = view.fills.iter().rev().map(|f| {
            let color = if f.side == "buy" { RISE } else { FALL };
            vec![
                Cell::from(Span::styled(fmt_date(f.ts), muted)),
                Cell::from(f.symbol.clone()),
                Cell::from(Span::styled(f.side.clone(), Style::new().fg(color))),
                Cell::from(Line::from(short(f.qty.to_f64())).right_aligned()),
                Cell::from(Line::from(short(f.price.to_f64())).right_aligned()),
            ]
        });
        let columns = vec![
            (Cell::from("date"), Constraint::Length(10), 0),
            (Cell::from("symbol"), Constraint::Length(12), 3),
            (Cell::from("side"), Constraint::Length(4), 1),
            (right("quantity"), Constraint::Length(10), 4),
            (right("price"), Constraint::Length(11), 2),
        ];
        let table = ui::table(fills.width, columns, rows.collect());
        frame.render_widget(table, fills);

        // The prices, if the catalog has them, then the equity and the drawdown.
        let shares: &[u16] = match view.bars.is_empty() {
            true => &[0, 3, 2],
            false => &[4, 3, 2],
        };
        let [prices, equity, drawdown] =
            Layout::vertical(shares.iter().map(|&share| Constraint::Fill(share))).areas(charts);
        if !view.bars.is_empty() {
            let closes = (view.bars.iter())
                .map(|bar| (bar.ts as f64, bar.close.to_f64()))
                .collect();
            let marks = (view.fills.iter())
                .filter(|fill| fill.symbol.eq_ignore_ascii_case(&view.symbol))
                .map(|fill| Mark {
                    x: fill.ts as f64,
                    y: fill.price.to_f64(),
                    buy: fill.side == "buy",
                })
                .collect();
            let title = Line::from(vec![
                Span::raw(format!("{} ", view.symbol)),
                Span::styled("▲", Style::new().fg(RISE)),
                Span::styled(" buys ", muted),
                Span::styled("▼", Style::new().fg(FALL)),
                Span::styled(" sells", muted),
            ]);
            let lines = Lines {
                along: None,
                title: Some(title),
                series: vec![Series {
                    points: closes,
                    color: Color::Gray,
                    fill: Fill::None,
                }],
                marks,
                label: &short,
                slot: 0,
                key: format!("run {id} prices"),
            };
            self.pictures.lines(frame, prices, lines);
        }

        let color = ui::direction_color(metric("total_return"));
        let points: Vec<(f64, f64)> = (view.equity.iter())
            .map(|&(ts, value)| (ts as f64, value))
            .collect();
        let mut series = vec![Series {
            points: points.clone(),
            color,
            fill: Fill::Under,
        }];
        let mut title = vec![
            Span::raw("Equity "),
            Span::styled("━ this run", Style::new().fg(color)),
        ];
        let held = benchmark(&view.equity, &view.bars);
        if !held.is_empty() {
            series.push(Series {
                points: held,
                color: MUTED,
                fill: Fill::None,
            });
            title.push(Span::styled(format!("  ━ {} held", view.symbol), muted));
        }
        let lines = Lines {
            along: None,
            title: Some(Line::from(title)),
            series,
            marks: Vec::new(),
            label: &|value| format_price(value, 0),
            slot: 1,
            key: format!("run {id} equity"),
        };
        self.pictures.lines(frame, equity, lines);

        let mut peak = f64::MIN;
        let under: Vec<(f64, f64)> = (points.iter())
            .map(|&(x, value)| {
                peak = peak.max(value);
                let down = if peak > 0.0 {
                    (value / peak - 1.0) * 100.0
                } else {
                    0.0
                };
                (x, down)
            })
            .collect();
        let lines = Lines {
            along: None,
            title: Some(Line::from("Drawdown")),
            series: vec![Series {
                points: under,
                color: FALL,
                fill: Fill::Under,
            }],
            marks: Vec::new(),
            label: &|value| format!("{value:.1}%"),
            slot: 2,
            key: format!("run {id} drawdown"),
        };
        self.pictures.lines(frame, drawdown, lines);
    }
}

/// The `bars` of `interval` that closed from a run's first moment to its last, at that time
/// rather than when they opened.
fn closed(bars: &[Bar], interval: Interval, (first, last): (Ts, Ts)) -> Vec<Bar> {
    (bars.iter())
        .map(|bar| Bar {
            ts: bar.ts + interval.nanos(),
            ..*bar
        })
        .skip_while(|bar| bar.ts < first)
        .take_while(|bar| bar.ts <= last)
        .collect()
}

/// What the equity's first value would be worth at each of its times held in the asset whose
/// `bars` these are: the buy-and-hold a run has to beat.
fn benchmark(equity: &[(Ts, f64)], bars: &[Bar]) -> Vec<(f64, f64)> {
    let close = |ts: Ts| {
        let at = bars.partition_point(|bar| bar.ts <= ts).checked_sub(1)?;
        Some(bars[at].close.to_f64())
    };
    let Some(&(first, cash)) = equity.first() else {
        return Vec::new();
    };
    let start = close(first).or_else(|| Some(bars.first()?.close.to_f64()));
    let Some(start) = start.filter(|start| *start > 0.0) else {
        return Vec::new();
    };
    (equity.iter())
        .filter_map(|&(ts, _)| Some((ts as f64, cash * close(ts)? / start)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use quantika_core::time::HOUR;
    use quantika_core::{Price, Qty};

    fn bar(hour: i64, open: f64, high: f64, low: f64, close: f64) -> Bar {
        Bar {
            ts: hour * HOUR,
            open: Price::from_f64(open),
            high: Price::from_f64(high),
            low: Price::from_f64(low),
            close: Price::from_f64(close),
            volume: Qty::from_f64(1.0),
        }
    }

    #[test]
    fn a_run_is_set_beside_holding_its_symbol() {
        // 1000 of cash when the close was 10: 2000 at 20, 500 at 5. The equity at hour 0 is
        // before the bars, so it starts from the first close.
        let bars = [
            bar(1, 10.0, 10.0, 10.0, 10.0),
            bar(2, 20.0, 20.0, 20.0, 20.0),
        ];
        let bars = [bars[0], bars[1], bar(3, 5.0, 5.0, 5.0, 5.0)];
        let equity = [
            (0, 1000.0),
            (HOUR, 1000.0),
            (2 * HOUR, 1100.0),
            (3 * HOUR, 900.0),
        ];
        let held = benchmark(&equity, &bars);
        let x = |hour: i64| (hour * HOUR) as f64;
        assert_eq!(held, [(x(1), 1000.0), (x(2), 2000.0), (x(3), 500.0)]);
        assert!(benchmark(&equity, &[]).is_empty());
    }

    #[test]
    fn a_run_s_bars_are_those_that_closed_in_it_when_they_did() {
        // Opened at hours 0 to 4; the run started as the second closed and ended with the fourth.
        let opened: Vec<Bar> = [9.0, 10.0, 20.0, 5.0, 7.0]
            .into_iter()
            .zip(0..)
            .map(|(price, hour)| bar(hour, price, price, price, price))
            .collect();
        let bars = closed(&opened, Interval::H1, (2 * HOUR, 4 * HOUR));
        let hours: Vec<Ts> = bars.iter().map(|bar| bar.ts / HOUR).collect();
        assert_eq!(hours, [2, 3, 4]);
        // Held from the run's first close, and each hour at that hour's, not at the next one's.
        let equity = [(2 * HOUR, 1000.0), (3 * HOUR, 1100.0), (4 * HOUR, 900.0)];
        let held: Vec<f64> = benchmark(&equity, &bars)
            .iter()
            .map(|point| point.1)
            .collect();
        assert_eq!(held, [1000.0, 2000.0, 500.0]);
    }
}
