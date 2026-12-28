//! The live run: its account, orders, equity and log.

use std::fs::{self, File};
use std::io::Write;
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::Stdio;
use std::thread;
use std::time::Duration;

use crossterm::event::{KeyCode, KeyEvent};
use quantika_core::time::now;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Cell, Paragraph, Wrap};

use super::pictures::{Lines, Pictures, ago, money, short};
use serde_json::{Value, json};

use super::{Action, Chart, Cmd, Shared, View, right};
use crate::chart::{Fill, Series};
use crate::live::{self, Run, Update};
use crate::theme::{self, FALL, MUTED, RISE};
use crate::ui;

/// The live run offered first.
const LIVE_SPEC: &str = "sma_cross --symbols binance:BTCUSDT --paper fast=20 slow=100";

/// The live run, which every pane that shows it shares.
pub struct LiveRun {
    /// The run attached to, and the stream to send it `stop` on while it runs.
    pub run: Option<Run>,
    conn: Option<UnixStream>,
    /// The next live run, as `quantika-cli live` takes it.
    pub spec: String,
}

impl LiveRun {
    pub fn new() -> LiveRun {
        LiveRun {
            run: None,
            conn: None,
            spec: LIVE_SPEC.into(),
        }
    }

    /// Follows the live run behind `conn`.
    pub fn attach(&mut self, run: Run, conn: UnixStream) {
        (self.run, self.conn) = (Some(run), Some(conn));
    }

    /// Takes what the live run says. Returns what to tell when it has ended.
    pub fn on_update(&mut self, update: Update) -> Option<String> {
        let ended = match &update {
            Update::Done(Ok(_)) => Some("The live run stopped".to_owned()),
            Update::Done(Err(err)) => Some(format!("Live: {err}")),
            _ => None,
        };
        if ended.is_some() {
            self.conn = None;
        }
        if let Some(run) = &mut self.run {
            run.apply(update);
        }
        ended
    }

    pub fn is_running(&self) -> bool {
        self.run.as_ref().is_some_and(|run| run.running)
    }

    /// Asks the live run to stop, which keeps it in the catalog. Returns what to tell.
    pub fn stop(&mut self) -> String {
        let running = self.is_running();
        match &mut self.conn {
            Some(conn) => match writeln!(conn, "stop") {
                Ok(()) => "Stopping the live run".into(),
                Err(err) => format!("Couldn't reach the live run: {err}"),
            },
            None if running => "The live run is still starting".into(),
            None => "No live run to stop".into(),
        }
    }
}

/// Starts the live run `words` describe as a process of its own, which goes on when Quantika
/// quits. Hands `served` the stream to follow it on, or why it ended before there was one.
/// Returns its process.
pub fn launch(
    home: &Path,
    words: &[String],
    served: impl FnOnce(Result<UnixStream, String>) + Send + 'static,
) -> std::io::Result<u32> {
    let (path, log) = (live::socket(home), live::log(home));
    let out = File::create(&log)?;
    let mut child = std::process::Command::new(std::env::current_exe()?)
        .arg("live")
        .args(words)
        .env("QUANTIKA_HOME", home)
        .stdin(Stdio::null())
        .stdout(out.try_clone()?)
        .stderr(out)
        // Out of the terminal's process group, so closing the terminal leaves it be.
        .process_group(0)
        .spawn()?;
    let id = child.id();
    thread::spawn(move || {
        let came = loop {
            if let Ok(stream) = UnixStream::connect(&path) {
                break Ok(stream);
            }
            if let Ok(Some(_)) = child.try_wait() {
                let said = fs::read_to_string(&log).unwrap_or_default();
                let why = said.lines().last().unwrap_or("it ended at once");
                break Err(why.strip_prefix("quantika-cli: ").unwrap_or(why).to_owned());
            }
            thread::sleep(Duration::from_millis(50));
        };
        served(came);
        let _ = child.wait(); // Not to leave a zombie while the app runs.
    });
    Ok(id)
}

#[derive(Default)]
pub struct Live {
    pictures: Pictures,
    /// With no run, the chart of the next one's first symbol, and the spec it's of.
    chart: Option<(String, Chart)>,
}

/// The chart of `spec`'s first symbol at its interval, as a chart pane saves it.
fn charted(spec: &str) -> Option<Value> {
    let words: Vec<&str> = spec.split_whitespace().collect();
    let after = |flag: &str| {
        let at = words.iter().position(|word| *word == flag)?;
        words.get(at + 1).copied()
    };
    let symbol = after("--symbols")?.split(',').next()?;
    Some(
        json!({"pane": "chart", "symbol": symbol, "timeframe": after("--interval").unwrap_or("1m")}),
    )
}

impl View for Live {
    fn key(&self) -> &'static str {
        "live"
    }

    /// Its chart, while there's no run, comes as a chart pane's does.
    fn tend(&mut self, shared: &mut Shared) -> bool {
        match (&shared.live.run, &mut self.chart) {
            (None, Some((_, chart))) => chart.tend(shared),
            _ => false,
        }
    }

    fn actions(&self) -> &'static [Action] {
        use KeyCode::{Char, Enter};
        &[
            ("e Edit", Char('e')),
            ("↵ Start", Enter),
            ("s Stop", Char('s')),
            ("b Bots", Char('b')),
            ("w Save as bot", Char('w')),
        ]
    }

    fn on_key(&mut self, key: KeyEvent, _: &mut Shared) -> Cmd {
        match key.code {
            KeyCode::Char('e') => Cmd::EditLive,
            KeyCode::Enter | KeyCode::Char('r') => Cmd::StartLive,
            KeyCode::Char('s') => Cmd::StopLive,
            KeyCode::Char('b') => Cmd::Bots,
            KeyCode::Char('w') => Cmd::SaveBot,
            _ => Cmd::None,
        }
    }

    /// Its spec, then its account and open orders beside its equity and log when there's room,
    /// else all four one under the other.
    fn draw(&mut self, frame: &mut Frame, area: Rect, _: bool, shared: &mut Shared) {
        let live = &shared.live;
        let [spec, rest] =
            Layout::vertical([Constraint::Length(3), Constraint::Min(0)]).areas(area);
        let Some(run) = &live.run else {
            let block = ui::block(" Next live run ");
            frame.render_widget(Paragraph::new(live.spec.as_str()).block(block), spec);
            // Its market, under what it'd do.
            if self.chart.as_ref().is_none_or(|(of, _)| *of != live.spec) {
                let chart =
                    charted(&live.spec).map(|saved| (live.spec.clone(), Chart::open(&saved)));
                self.chart = chart;
            }
            let [rest, below] = match self.chart.is_some() {
                true => Layout::vertical([Constraint::Length(7), Constraint::Fill(1)]).areas(rest),
                false => [rest, Rect::default()],
            };
            let hint = Paragraph::new(
                "No live run yet. Enter starts the one above in a process of its own, which goes \
                 on after Quantika quits, and e changes it. --account Main trades any market in \
                 that account of virtual money, and --paper fills on the simulator. Without them \
                 the venue's testnet or paper account takes the orders (its keys must be set, as \
                 docs/live.md says), and --mainnet trades real money within --budget and \
                 --max-drawdown.",
            )
            .wrap(Wrap { trim: true })
            .style(Style::new().fg(MUTED));
            frame.render_widget(hint.block(ui::block(" Live ")), rest);
            if let Some((_, chart)) = &mut self.chart {
                chart.draw(frame, below, false, shared);
            }
            return;
        };

        let mut title = vec![Span::raw(" Live · ")];
        title.push(match run.running {
            true => Span::styled(
                format!("running {}", ago((now() - run.started) as f64 / 1e9)),
                Style::new().fg(theme::accent()),
            ),
            false => Span::styled("stopped", Style::new().fg(MUTED)),
        });
        if let Some(lag) = run.snap.as_ref().and_then(|snap| snap.lag) {
            title.push(Span::raw(format!(" · lag {} ms", lag / 1_000_000)));
        }
        title.push(Span::raw(" "));
        let text = match run.running {
            true => &run.spec,
            false => &live.spec,
        };
        let block = ui::block(Line::from(title));
        frame.render_widget(Paragraph::new(text.as_str()).block(block), spec);

        let holdings = run.snap.as_ref().map_or(&[][..], |snap| &snap.holdings);
        let open = run.snap.as_ref().map_or(&[][..], |snap| &snap.orders);
        let [account, orders, curve, log] = match rest.width >= 68 + 40 {
            true => {
                let [left, right] =
                    Layout::horizontal([Constraint::Length(68), Constraint::Min(30)]).areas(rest);
                let [account, orders] =
                    Layout::vertical([Constraint::Min(5), Constraint::Length(8)]).areas(left);
                let [curve, log] =
                    Layout::vertical([Constraint::Fill(1), Constraint::Fill(1)]).areas(right);
                [account, orders, curve, log]
            }
            false => Layout::vertical([
                Constraint::Length(holdings.len() as u16 + 3),
                Constraint::Length(open.len().clamp(1, 4) as u16 + 3),
                Constraint::Fill(1),
                Constraint::Fill(1),
            ])
            .areas(rest),
        };

        let (equity, pnl) = match (&run.snap, run.start) {
            (Some(snap), Some(start)) => (snap.equity, snap.equity - start),
            _ => (f64::NAN, f64::NAN),
        };
        let title = Line::from(vec![
            Span::raw(format!(" Account · equity {} · P&L ", money(equity))),
            Span::styled(
                format!("{} ", money(pnl)),
                Style::new().fg(ui::direction_color(pnl)),
            ),
        ]);
        let rows = holdings.iter().map(|h| {
            vec![
                Cell::from(h.symbol.clone()),
                right(short(h.qty)),
                right(if h.qty == 0.0 {
                    String::new()
                } else {
                    short(h.entry)
                }),
                right(short(h.mark)),
                Cell::from(
                    Line::styled(money(h.pnl), Style::new().fg(ui::direction_color(h.pnl)))
                        .right_aligned(),
                ),
            ]
        });
        let columns = vec![
            (right(""), Constraint::Length(14), 0),
            (right("position"), Constraint::Length(12), 2),
            (right("entry"), Constraint::Length(12), 4),
            (right("mark"), Constraint::Length(12), 3),
            (right("P&L"), Constraint::Length(11), 1),
        ];
        let table = ui::table(ui::block("").inner(account), columns, rows.collect());
        let table = table.block(ui::block(title));
        frame.render_widget(table, account);

        let rows = open.iter().map(|order| {
            let (side, color) = match order.buy {
                true => ("buy", RISE),
                false => ("sell", FALL),
            };
            vec![
                Cell::from(format!("#{}", order.id)),
                Cell::from(order.symbol.clone()),
                Cell::from(Span::styled(side, Style::new().fg(color))),
                right(short(order.qty)),
                Cell::from(order.kind.clone()),
            ]
        });
        let columns = vec![
            (Cell::from(""), Constraint::Length(6), 3),
            (Cell::from(""), Constraint::Length(14), 0),
            (Cell::from(""), Constraint::Length(4), 1),
            (right("quantity"), Constraint::Length(12), 2),
            (Cell::from("type"), Constraint::Length(20), 4),
        ];
        let table = ui::table(ui::block("").inner(orders), columns, rows.collect());
        let table = table.block(ui::block(format!(" Open orders · {} ", open.len())));
        frame.render_widget(table, orders);

        let shown = log.height.saturating_sub(2) as usize;
        let lines: Vec<Line> = (run.log[run.log.len().saturating_sub(shown)..].iter())
            .map(|(line, error)| match error {
                true => Line::styled(line.clone(), Style::new().fg(FALL)),
                false => Line::from(line.clone()),
            })
            .collect();
        frame.render_widget(Paragraph::new(lines).block(ui::block(" Log ")), log);

        let mut points: Vec<(f64, f64)> = (run.equity.iter())
            .map(|&(ts, equity)| (ts as f64, equity))
            .collect();
        if let Some(snap) = &run.snap {
            points.push((snap.at as f64, snap.equity));
        }
        let block = ui::block(" Equity ");
        let inner = block.inner(curve);
        frame.render_widget(block, curve);
        // ponytail: drawn and sent again on each new equity; draw it once a second if that's
        // too often.
        let lines = Lines {
            along: None,
            title: None,
            key: format!("live {} {:?}", points.len(), points.last()),
            series: vec![Series {
                points,
                color: ui::direction_color(pnl),
                fill: Fill::Under,
            }],
            marks: Vec::new(),
            label: &money,
            slot: 0,
        };
        self.pictures.lines(frame, inner, lines);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_run_is_charted_by_its_first_symbol_at_its_interval() {
        assert_eq!(
            charted(LIVE_SPEC),
            Some(json!({"pane": "chart", "symbol": "binance:BTCUSDT", "timeframe": "1m"}))
        );
        let spec = "zscore --symbols hyperliquid:ETH,hyperliquid:BTC --interval 1h --paper";
        assert_eq!(charted(spec).unwrap()["symbol"], "hyperliquid:ETH");
        assert_eq!(charted(spec).unwrap()["timeframe"], "1h");
        assert_eq!(charted("sma_cross --paper"), None, "no symbol, no chart");
    }
}
