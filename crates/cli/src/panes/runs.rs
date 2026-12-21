//! Every backtest run as a row, to sort and to compare the equity of some.

use std::collections::HashMap;

use crossterm::event::{KeyCode, KeyEvent, MouseEvent};
use quantika_core::time::fmt_date;
use quantika_data::RunInfo;
use quantika_engine::stats;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Cell, Paragraph};

use super::pictures::{Lines, Pictures};
use super::{Action, Cmd, List, Shared, View, hint, right};
use crate::chart::{Fill, Series};
use crate::commands;
use crate::theme::MUTED;
use crate::ui::{self, Column};

/// The columns it sorts by, each with its metric: the newest first, else the best.
const SORTS: [(&str, &str); 5] = [
    ("#", ""),
    ("return", "total_return"),
    ("sharpe", "sharpe"),
    ("max dd", "max_drawdown"),
    ("trades", "trades"),
];

/// The colors of the runs compared, in the order they were marked.
const COMPARED: [Color; 6] = [
    Color::Cyan,
    Color::Yellow,
    Color::Magenta,
    Color::LightBlue,
    Color::LightGreen,
    Color::LightRed,
];

#[derive(Default)]
pub struct Runs {
    /// The column its rows are sorted by, and the runs in the order they were drawn.
    sort: usize,
    order: Vec<i64>,
    list: List,
    /// The runs marked to compare, in the order they were.
    marked: Vec<i64>,
    pictures: Pictures,
}

impl Runs {
    fn selected(&self) -> Option<i64> {
        self.list
            .selected(self.order.len())
            .map(|at| self.order[at])
    }
}

impl View for Runs {
    fn key(&self) -> &'static str {
        "runs"
    }

    fn actions(&self) -> &'static [Action] {
        use KeyCode::{Char, Enter};
        &[
            ("↵ Open", Enter),
            ("␣ Compare", Char(' ')),
            ("s Sort", Char('s')),
            ("m Monte Carlo", Char('m')),
            ("p Replay", Char('p')),
            ("n New", Char('n')),
            ("x Delete", Char('x')),
        ]
    }

    fn on_key(&mut self, key: KeyEvent, _: &mut Shared) -> Cmd {
        if self.list.on_key(key.code, self.order.len()) {
            return Cmd::None;
        }
        match (key.code, self.selected()) {
            (KeyCode::Char('n'), _) => return Cmd::AskBacktest(None),
            (KeyCode::Char('s'), _) => self.sort = (self.sort + 1) % SORTS.len(),
            (KeyCode::Char(' '), Some(id)) => {
                match self.marked.iter().position(|marked| *marked == id) {
                    Some(at) => drop(self.marked.remove(at)),
                    None => self.marked.push(id),
                }
            }
            (KeyCode::Enter, Some(id)) => return Cmd::OpenRun(id),
            (KeyCode::Char('m'), Some(id)) => return Cmd::MonteCarlo(id),
            (KeyCode::Char('p'), Some(id)) => return Cmd::ReplayRun(id),
            (KeyCode::Char('x') | KeyCode::Delete, Some(id)) => return Cmd::DeleteRun(id),
            _ => {}
        }
        Cmd::None
    }

    /// A click selects a run, and a click on the one selected opens it.
    fn on_mouse(&mut self, mouse: MouseEvent, _: &mut Shared) -> Cmd {
        match self.list.on_mouse(mouse, self.order.len()) {
            Some(true) => self.selected().map_or(Cmd::None, Cmd::OpenRun),
            _ => Cmd::None,
        }
    }

    /// The runs, and the equity of those marked to compare, in percent, under them.
    fn draw(&mut self, frame: &mut Frame, area: Rect, focused: bool, shared: &mut Shared) {
        let muted = Style::new().fg(MUTED);
        let runs = &shared.runs;
        self.order = sorted(runs, self.sort);
        if runs.is_empty() {
            return hint(frame, area, "No runs yet. n makes one.");
        }
        let order = &self.order;
        self.marked.retain(|id| order.contains(id));
        let compared = !self.marked.is_empty();
        let [table, _, below] = Layout::vertical(match compared {
            true => [
                Constraint::Length((runs.len() as u16 + 1).min(area.height / 2)),
                Constraint::Length(1),
                Constraint::Min(0),
            ],
            false => [
                Constraint::Min(0),
                Constraint::Length(0),
                Constraint::Length(1),
            ],
        })
        .areas(area);
        let text = |name: &'static str| Cell::from(name);
        let newest = if self.sort == 0 { "▼#" } else { "#" };
        let mut columns: Vec<Column> = vec![
            (text(""), Constraint::Length(1), 0),
            (text(newest), Constraint::Length(4), 0),
            (text("strategy"), Constraint::Length(10), 3),
            (text("symbols"), Constraint::Length(12), 5),
            (text(""), Constraint::Length(3), 8),
            (text("from       to"), Constraint::Length(21), 9),
        ];
        // The number they're sorted by before the rest, else the return.
        for (index, (name, _)) in SORTS.iter().enumerate().skip(1) {
            let sorts = self.sort == index;
            let arrow = if sorts { "▼" } else { "" };
            let (width, rank) = [(9, 2), (7, 4), (8, 6), (7, 7)][index - 1];
            let rank = if sorts { 1 } else { rank };
            let name = right(format!("{arrow}{name}"));
            columns.push((name, Constraint::Length(width), rank));
        }
        let by_id: HashMap<i64, &RunInfo> = runs.iter().map(|run| (run.id, run)).collect();
        let rows = (order.iter().map(|id| {
            let run = by_id[id];
            let words: Vec<String> = run.spec.split_whitespace().map(str::to_owned).collect();
            let (symbols, interval) = match commands::parse_spec(&words) {
                Ok(spec) => (spec.symbols.join(","), spec.interval.name()),
                Err(_) => (String::new(), ""),
            };
            let mark = match self.marked.iter().position(|marked| marked == id) {
                Some(at) => Span::styled("●", Style::new().fg(COMPARED[at % COMPARED.len()])),
                None => Span::raw(""),
            };
            let value = |name: &str| {
                let value = (run.metrics.iter()).find(|(n, _)| n == name);
                value.map_or(f64::NAN, |m| m.1)
            };
            let number = |name: &str, color: Option<f64>| {
                let text = Line::from(stats::format(name, value(name))).right_aligned();
                match color {
                    Some(sign) => {
                        Cell::from(text.style(Style::new().fg(ui::direction_color(sign))))
                    }
                    None => Cell::from(text),
                }
            };
            vec![
                Cell::from(mark),
                Cell::from(format!("#{id}")),
                Cell::from(run.strategy.clone()),
                Cell::from(symbols),
                Cell::from(interval),
                Cell::from(format!("{} {}", fmt_date(run.from), fmt_date(run.to))),
                number("total_return", Some(value("total_return"))),
                number("sharpe", None),
                number("max_drawdown", None),
                number("trades", None),
            ]
        }))
        .collect();
        (self.list).draw(frame, table, focused, columns, rows);

        if !compared {
            let text = "Space marks runs to compare their equity here; s sorts by the next column";
            return frame.render_widget(Paragraph::new(text).style(muted), below);
        }
        for id in &self.marked {
            let read = || shared.catalog.run_equity(*id).unwrap_or_default();
            shared.curves.entry(*id).or_insert_with(read);
        }
        let mut title = vec![Span::raw("Equity, % ")];
        let series = (self.marked.iter().enumerate())
            .map(|(at, id)| {
                let color = COMPARED[at % COMPARED.len()];
                title.push(Span::styled(format!(" ━ #{id}"), Style::new().fg(color)));
                let curve = &shared.curves[id];
                let first = curve.first().map_or(1.0, |point| point.1);
                let points = (curve.iter())
                    .map(|&(ts, value)| (ts as f64, (value / first - 1.0) * 100.0))
                    .collect();
                Series {
                    points,
                    color,
                    fill: Fill::None,
                }
            })
            .collect();
        let lines = Lines {
            along: None,
            title: Some(Line::from(title)),
            series,
            marks: Vec::new(),
            label: &|value| format!("{value:+.0}%"),
            slot: 0,
            key: format!("runs {:?}", self.marked),
        };
        self.pictures.lines(frame, below, lines);
    }
}

/// `runs`' ids sorted by `SORTS[sort]`: the newest first, else the best, a drawdown's best
/// being its least, and runs without the number last.
fn sorted(runs: &[RunInfo], sort: usize) -> Vec<i64> {
    let (_, name) = SORTS[sort % SORTS.len()];
    let sign = if name == "max_drawdown" { -1.0 } else { 1.0 };
    let key = |run: &RunInfo| match name {
        "" => run.id as f64,
        _ => (run.metrics.iter())
            .find(|(n, _)| n == name)
            .map(|m| m.1 * sign)
            .filter(|value| !value.is_nan())
            .unwrap_or(f64::NEG_INFINITY),
    };
    let mut ids: Vec<(f64, i64)> = runs.iter().map(|run| (key(run), run.id)).collect();
    ids.sort_by(|a, b| b.0.total_cmp(&a.0));
    ids.into_iter().map(|(_, id)| id).collect()
}
