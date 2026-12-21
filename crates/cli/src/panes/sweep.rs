//! A sweep: a strategy backtested with every mix of its parameters' values, as a map of two of
//! them, each cell the color of a metric.

use std::collections::HashMap;
use std::path::Path;

use crossterm::event::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind};
use quantika_engine::stats;
use quantika_run::project;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Wrap};
use serde_json::{Value, json};

use super::job::Job;
use super::run::{KEY, key_number};
use super::{Action, Cmd, Shared, View, hint};
use crate::commands;
use crate::heat::Scale;
use crate::theme::{FALL, MUTED};
use crate::ui;

struct Axis {
    name: String,
    /// In order, each once.
    values: Vec<f64>,
}

struct Metric {
    name: String,
    lower_is_better: bool,
}

struct Run {
    /// A value for each axis, and for each metric.
    params: Vec<f64>,
    metrics: Vec<f64>,
}

/// What `quantika-cli sweep --json` says.
struct Swept {
    /// The backtest without the parameters swept.
    backtest: String,
    axes: Vec<Axis>,
    metrics: Vec<Metric>,
    by: String,
    runs: Vec<Run>,
    /// How many it ran, how long that took and what there is to say about it.
    about: String,
    /// Why the strategy refused a combination, if it did.
    refused: Option<String>,
}

impl Swept {
    fn read(said: &str) -> Result<Swept, String> {
        let said: Value = serde_json::from_str(said).map_err(|err| err.to_string())?;
        Swept::parse(&said).ok_or_else(|| "unreadable sweep".into())
    }

    fn parse(said: &Value) -> Option<Swept> {
        // A metric with no value is null.
        let numbers = |list: &Value| -> Option<Vec<f64>> {
            // Without a sign on zero, which would make it two values.
            let number = |value: &Value| value.as_f64().unwrap_or(f64::NAN) + 0.0;
            Some(list.as_array()?.iter().map(number).collect())
        };
        let text = |value: &Value| value.as_str().map(str::to_owned);
        let axes = (said["axes"].as_array()?.iter())
            .map(|axis| {
                let mut values = numbers(&axis["values"])?;
                values.sort_by(f64::total_cmp);
                values.dedup();
                let name = text(&axis["name"])?;
                Some(Axis { name, values })
            })
            .collect::<Option<Vec<_>>>()?;
        let metrics = (said["metrics"].as_array()?.iter())
            .map(|metric| {
                Some(Metric {
                    name: text(&metric["name"])?,
                    lower_is_better: metric["lower_is_better"].as_bool()?,
                })
            })
            .collect::<Option<Vec<_>>>()?;
        let runs = (said["runs"].as_array()?.iter())
            .map(|run| {
                let (params, values) = (numbers(&run["params"])?, numbers(&run["metrics"])?);
                let whole = params.len() == axes.len() && values.len() == metrics.len();
                whole.then_some(Run {
                    params,
                    metrics: values,
                })
            })
            .collect::<Option<Vec<_>>>()?;
        if runs.is_empty() || metrics.is_empty() {
            return None;
        }
        let seconds = said["seconds"].as_f64()?;
        let mut about = format!("{} backtests in {seconds:.2} s", runs.len());
        let refused = text(&said["refused"]["why"]);
        if let (Some(why), Some(count)) = (&refused, said["refused"]["count"].as_u64()) {
            about += &format!(" · {count} refused, as: {why}");
        }
        for note in said["notes"].as_array().into_iter().flatten() {
            about += &format!(" · {}", note.as_str().unwrap_or_default());
        }
        Some(Swept {
            backtest: text(&said["backtest"])?,
            axes,
            metrics,
            by: text(&said["by"])?,
            runs,
            about,
            refused,
        })
    }

    fn axis(&self, name: &Option<String>) -> Option<usize> {
        let name = name.as_ref()?;
        self.axes.iter().position(|axis| axis.name == *name)
    }

    /// How good metric `by` of a run is: more is better, and no value is the worst.
    fn score(&self, run: usize, by: usize) -> f64 {
        let value = self.runs[run].metrics[by];
        match (value.is_nan(), self.metrics[by].lower_is_better) {
            (true, _) => f64::NEG_INFINITY,
            (false, true) => -value,
            (false, false) => value,
        }
    }

    /// The backtest of one of its runs, as `quantika-cli backtest` takes it.
    fn spec(&self, run: usize) -> String {
        let given = (self.axes.iter().zip(&self.runs[run].params))
            .map(|(axis, value)| format!(" {}={value}", axis.name));
        self.backtest.clone() + &given.collect::<String>()
    }
}

/// The two parameters a map is across and down, the metric it colors, and the run in each cell.
struct Map {
    across: Option<usize>,
    down: Option<usize>,
    by: usize,
    columns: usize,
    rows: usize,
    /// Row by row. The best, where other parameters make more than one run of a cell; none where
    /// the strategy refused them all.
    cells: Vec<Option<usize>>,
    scale: Scale,
}

impl Map {
    fn new(swept: &Swept, across: Option<usize>, down: Option<usize>, by: usize) -> Map {
        let index = |axis: Option<usize>| -> HashMap<u64, usize> {
            let values = axis.map_or(&[][..], |axis| &swept.axes[axis].values);
            (values.iter().enumerate())
                .map(|(at, value)| (value.to_bits(), at))
                .collect()
        };
        let place = |of: &HashMap<u64, usize>, axis: Option<usize>, run: &Run| {
            axis.and_then(|axis| of.get(&run.params[axis].to_bits()).copied())
                .unwrap_or(0)
        };
        let (xs, ys) = (index(across), index(down));
        let (columns, rows) = (xs.len().max(1), ys.len().max(1));
        let mut cells: Vec<Option<usize>> = vec![None; columns * rows];
        for (at, run) in swept.runs.iter().enumerate() {
            let cell = &mut cells[place(&ys, down, run) * columns + place(&xs, across, run)];
            if cell.is_none_or(|best| swept.score(at, by) > swept.score(best, by)) {
                *cell = Some(at);
            }
        }
        let values = (cells.iter().flatten()).map(|&run| swept.runs[run].metrics[by]);
        Map {
            across,
            down,
            by,
            columns,
            rows,
            scale: Scale::of(values, swept.metrics[by].lower_is_better),
            cells,
        }
    }

    fn run(&self, (column, row): (usize, usize)) -> Option<usize> {
        self.cells[row * self.columns + column]
    }

    /// The cell of the best run.
    fn best(&self, swept: &Swept) -> (usize, usize) {
        let score =
            |at: &usize| self.cells[*at].map_or(f64::NEG_INFINITY, |run| swept.score(run, self.by));
        // The first of those as good.
        let best = (0..self.cells.len()).rev();
        let best = best
            .max_by(|a, b| score(a).total_cmp(&score(b)))
            .unwrap_or(0);
        (best % self.columns, best / self.columns)
    }

    /// The cell whose values are those of `run`.
    fn cell_of(&self, swept: &Swept, run: usize) -> (usize, usize) {
        let at = |axis: Option<usize>| {
            let axis = axis?;
            let value = swept.runs[run].params[axis];
            swept.axes[axis].values.iter().position(|v| *v == value)
        };
        (at(self.across).unwrap_or(0), at(self.down).unwrap_or(0))
    }
}

/// Where the cells were drawn, for clicks: the first one's column and row, and each one's size.
#[derive(Default)]
struct Drawn {
    area: Rect,
    first: (usize, usize),
    size: (u16, u16),
}

#[derive(Default)]
pub struct Sweep {
    /// What it sweeps, as `quantika-cli sweep` takes it. Empty before it's asked.
    spec: String,
    /// The parameters across and down and the metric, by name, once chosen.
    across: Option<String>,
    down: Option<String>,
    by: Option<String>,
    job: Option<Job<Swept>>,
    /// Why there's no map: the sweep failed, or was stopped.
    said: Option<(String, bool)>,
    swept: Option<(Swept, Map)>,
    /// The cell selected, as a column and a row.
    at: (usize, usize),
    drawn: Drawn,
}

impl Sweep {
    /// What `saved` says to sweep, which runs only when asked to.
    pub fn open(saved: &Value) -> Sweep {
        let text = |key: &str| saved[key].as_str().map(str::to_owned);
        Sweep {
            spec: text("spec").unwrap_or_default(),
            across: text("across"),
            down: text("down"),
            by: text("by"),
            ..Sweep::default()
        }
    }

    /// Runs it, again if it has already.
    pub fn start(&mut self, shared: &Shared) {
        let words: Vec<&str> = (["sweep"].into_iter())
            .chain(self.spec.split_whitespace())
            .chain(["--json"])
            .collect();
        (self.swept, self.said) = (None, None);
        match Job::start(shared, &words, Swept::read) {
            Ok(job) => self.job = Some(job),
            Err(err) => self.said = Some((err, true)),
        }
    }

    fn take(&mut self, swept: Swept) {
        let by = |name: &Option<String>| {
            let name = name.as_ref()?;
            swept.metrics.iter().position(|metric| metric.name == *name)
        };
        let by = by(&self.by).or(by(&Some(swept.by.clone()))).unwrap_or(0);
        // The two asked for if they're there and not the same one, else the first two.
        let axes = || 0..swept.axes.len();
        let across = swept.axis(&self.across).or(axes().next());
        let down = (swept.axis(&self.down))
            .filter(|down| Some(*down) != across)
            .or_else(|| axes().find(|axis| Some(*axis) != across));
        let map = Map::new(&swept, across, down, by);
        self.at = map.best(&swept);
        self.swept = Some((swept, map));
    }

    /// Maps other parameters or another metric, with the same run selected if it can be.
    fn remap(&mut self, across: Option<usize>, down: Option<usize>, by: usize) {
        let Some((swept, map)) = &mut self.swept else {
            return;
        };
        let run = map.run(self.at);
        *map = Map::new(swept, across, down, by);
        self.at = run.map_or((0, 0), |run| map.cell_of(swept, run));
        let name = |axis: Option<usize>| axis.map(|axis| swept.axes[axis].name.clone());
        (self.across, self.down) = (name(across), name(down));
        self.by = Some(swept.metrics[by].name.clone());
    }

    /// The parameter after `now`, in turn, and what the other direction shows then: they swap
    /// rather than be the same.
    fn turn(&self, now: Option<usize>, other: Option<usize>) -> (Option<usize>, Option<usize>) {
        let count = self.swept.as_ref().map_or(0, |(swept, _)| swept.axes.len());
        let next = now.map(|axis| (axis + 1) % count);
        (next, if next == other { now } else { other })
    }

    /// The backtest of the cell selected.
    fn pick(&self) -> Cmd {
        (self.swept.as_ref())
            .and_then(|(swept, map)| Some(swept.spec(map.run(self.at)?)))
            .map_or(Cmd::None, Cmd::Backtest)
    }

    fn step(&mut self, columns: isize, rows: isize) {
        if let Some((_, map)) = &self.swept {
            let (column, row) = self.at;
            self.at = (
                column.saturating_add_signed(columns).min(map.columns - 1),
                row.saturating_add_signed(rows).min(map.rows - 1),
            );
        }
    }
}

impl View for Sweep {
    fn key(&self) -> &'static str {
        "sweep"
    }

    fn title(&self, _: &Shared) -> String {
        match self.spec.split_whitespace().next() {
            Some(strategy) => format!("{strategy} sweep"),
            None => "Sweep map".into(),
        }
    }

    fn actions(&self) -> &'static [Action] {
        use KeyCode::{Char, Enter};
        match (&self.job, &self.swept) {
            (Some(_), _) => &[("s Stop", Char('s'))],
            (None, Some(_)) => &[
                ("↵ Backtest", Enter),
                ("m Metric", Char('m')),
                ("x Across", Char('x')),
                ("y Down", Char('y')),
                ("b Best", Char('b')),
                ("e Edit", Char('e')),
                ("r Run again", Char('r')),
            ],
            (None, None) if self.spec.is_empty() => &[("↵ Sweep", Enter)],
            (None, None) => &[("↵ Run", Enter), ("e Edit", Char('e'))],
        }
    }

    fn opened(&self) -> Cmd {
        match self.spec.is_empty() {
            true => Cmd::AskSweep(None),
            false => Cmd::None,
        }
    }

    fn on_key(&mut self, key: KeyEvent, shared: &mut Shared) -> Cmd {
        if self.job.is_some() {
            if key.code == KeyCode::Char('s') {
                self.job = None;
                self.said = Some(("Stopped.".into(), false));
            }
            return Cmd::None;
        }
        if self.spec.is_empty() {
            return match key.code {
                KeyCode::Enter | KeyCode::Char('e') => Cmd::AskSweep(None),
                _ => Cmd::None,
            };
        }
        match key.code {
            KeyCode::Char('e') => return Cmd::AskSweep(Some(self.spec.clone())),
            KeyCode::Char('r') => self.start(shared),
            KeyCode::Enter if self.swept.is_none() => self.start(shared),
            KeyCode::Enter => return self.pick(),
            KeyCode::Left => self.step(-1, 0),
            KeyCode::Right => self.step(1, 0),
            KeyCode::Up => self.step(0, -1),
            KeyCode::Down => self.step(0, 1),
            KeyCode::PageUp => self.step(0, -10),
            KeyCode::PageDown => self.step(0, 10),
            KeyCode::Home => self.step(isize::MIN, 0),
            KeyCode::End => self.step(isize::MAX, 0),
            code => {
                let Some((swept, map)) = &self.swept else {
                    return Cmd::None;
                };
                let (across, down, by) = (map.across, map.down, map.by);
                match code {
                    KeyCode::Char('b') => self.at = map.best(swept),
                    KeyCode::Char('m') => {
                        let next = (by + 1) % swept.metrics.len();
                        self.remap(across, down, next);
                    }
                    KeyCode::Char('x') => {
                        let (across, down) = self.turn(across, down);
                        self.remap(across, down, by);
                    }
                    KeyCode::Char('y') => {
                        let (down, across) = self.turn(down, across);
                        self.remap(across, down, by);
                    }
                    _ => {}
                }
            }
        }
        Cmd::None
    }

    /// A click selects a cell, and a click on the one selected backtests it.
    fn on_mouse(&mut self, mouse: MouseEvent, _: &mut Shared) -> Cmd {
        match mouse.kind {
            MouseEventKind::ScrollUp => self.step(0, -1),
            MouseEventKind::ScrollDown => self.step(0, 1),
            MouseEventKind::Down(MouseButton::Left)
                if self.drawn.area.contains((mouse.column, mouse.row).into()) =>
            {
                let Drawn { area, first, size } = self.drawn;
                let at = (
                    first.0 + usize::from((mouse.column - area.x) / size.0),
                    first.1 + usize::from((mouse.row - area.y) / size.1),
                );
                if at == self.at {
                    return self.pick();
                }
                self.at = at;
            }
            _ => {}
        }
        Cmd::None
    }

    fn tend(&mut self, _: &mut Shared) -> bool {
        let Some(job) = &self.job else {
            return false;
        };
        if let Some(answer) = job.poll() {
            self.job = None;
            match answer {
                Ok(swept) => self.take(swept),
                Err(err) => self.said = Some((err, true)),
            }
        }
        true // For how long it has run, else.
    }

    fn saved(&self, _: &Shared) -> Value {
        json!({"spec": self.spec, "across": self.across, "down": self.down, "by": self.by})
    }

    fn shows(&self, saved: &Value) -> bool {
        saved["spec"] == self.spec.as_str()
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, focused: bool, shared: &mut Shared) {
        self.drawn = Drawn::default();
        if self.spec.is_empty() {
            let text = "Enter asks for a strategy and the values of its parameters to try, and \
                        backtests every mix of them.";
            return hint(frame, area, text);
        }
        let Some((swept, map)) = &self.swept else {
            return self.draw_wait(frame, area, &shared.root);
        };
        let muted = Style::new().fg(MUTED);
        let run = map.run(self.at);

        // The cell selected: its parameters, and its numbers.
        let named = |axis: Option<usize>, at: usize| {
            axis.map(|axis| {
                let axis = &swept.axes[axis];
                format!("{}={}", axis.name, axis.values[at])
            })
        };
        let bold = Style::new().add_modifier(Modifier::BOLD);
        let picked: Vec<Line> = match run {
            Some(run) => {
                let given = (swept.axes.iter().zip(&swept.runs[run].params))
                    .map(|(axis, value)| format!("{}={value}", axis.name));
                let given = given.collect::<Vec<_>>().join(" ");
                let numbers = KEY.iter().filter_map(|(label, name)| {
                    let at = swept.metrics.iter().position(|m| m.name == *name)?;
                    Some(key_number(label, name, swept.runs[run].metrics[at]))
                });
                ([Line::styled(given, bold)].into_iter().chain(numbers)).collect()
            }
            None => {
                let given = [named(map.across, self.at.0), named(map.down, self.at.1)];
                let given = given.into_iter().flatten().collect::<Vec<_>>().join(" ");
                let why = swept.refused.as_deref().unwrap_or("it didn't run");
                vec![Line::from(vec![
                    Span::styled(given, bold),
                    Span::styled(format!("  {why}"), Style::new().fg(FALL)),
                ])]
            }
        };
        let mut picked = ui::pack(picked, area.width);
        picked.truncate(usize::from(area.height / 4).max(1));

        // What the cells need: the widest number or value across, and the values down.
        let metric = &swept.metrics[map.by];
        let number = |run: usize| stats::format(&metric.name, swept.runs[run].metrics[map.by]);
        let values = |axis: Option<usize>| -> Vec<String> {
            axis.map_or(vec![String::new()], |axis| {
                (swept.axes[axis].values.iter())
                    .map(f64::to_string)
                    .collect()
            })
        };
        let name = |axis: Option<usize>| axis.map_or("", |axis| swept.axes[axis].name.as_str());
        let wide = |texts: &[String]| texts.iter().map(|text| text.chars().count()).max();
        let (across, down) = (values(map.across), values(map.down));
        let numbers = (map.cells.iter().flatten()).map(|&run| number(run).chars().count());
        let least = numbers.max().max(wide(&across)).unwrap_or(1) as u16 + 2;
        let labels = wide(&down)
            .unwrap_or(0)
            .max(name(map.down).chars().count() + 2) as u16
            + 1;

        let [about, key, legend, heads, tops, body] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(picked.len() as u16),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(0),
        ])
        .areas(area);
        frame.render_widget(Paragraph::new(swept.about.as_str()).style(muted), about);
        frame.render_widget(Paragraph::new(picked), key);

        let grid = Rect {
            x: body.x + labels.min(body.width),
            width: body.width.saturating_sub(labels),
            ..body
        };
        if grid.width < least || grid.height == 0 {
            return;
        }
        // Bigger cells where there's room, for the map to read as one.
        let size = (
            (grid.width / map.columns as u16).clamp(least, least + 6),
            (grid.height / map.rows as u16).clamp(1, 3),
        );
        let shown = (
            usize::from(grid.width / size.0).min(map.columns),
            usize::from(grid.height / size.1).min(map.rows),
        );
        // The cell selected in the middle, unless that leaves room at an edge.
        let first =
            |at: usize, shown: usize, all: usize| at.saturating_sub(shown / 2).min(all - shown);
        let first = (
            first(self.at.0, shown.0, map.columns),
            first(self.at.1, shown.1, map.rows),
        );

        // The metric and its colors from the worst to the best.
        let (worst, best) = map.scale.ends();
        let mut scale = vec![Span::styled(
            format!(
                "{}  {} ",
                metric.name.replace('_', " "),
                stats::format(&metric.name, worst)
            ),
            muted,
        )];
        scale.extend((0..12).map(|step| {
            let value = worst + (best - worst) * f64::from(step) / 11.0;
            Span::styled(" ", map.scale.style(value))
        }));
        let mut end = format!(" {}", stats::format(&metric.name, best));
        if swept.axes.len() > 2 {
            end += "  the best of the rest in each cell";
        }
        if shown != (map.columns, map.rows) {
            end += &format!(
                "  {} by {} of {} by {}",
                shown.0, shown.1, map.columns, map.rows
            );
        }
        scale.push(Span::styled(end, muted));
        frame.render_widget(Paragraph::new(Line::from(scale)), legend);

        // The parameters' names and values.
        if map.across.is_some() {
            let text = format!("{} →", name(map.across));
            let at = Rect {
                x: grid.x + 1,
                width: grid.width - 1,
                ..heads
            };
            frame.render_widget(Paragraph::new(text).style(muted), at);
        }
        if map.down.is_some() {
            let at = Rect {
                width: labels,
                ..tops
            };
            frame.render_widget(
                Paragraph::new(format!("{} ↓", name(map.down))).style(muted),
                at,
            );
        }
        let selected = |on: bool| if on { bold } else { muted };
        for column in 0..shown.0 {
            let at = first.0 + column;
            let place = Rect::new(grid.x + column as u16 * size.0, tops.y, size.0, 1);
            let text = Paragraph::new(across[at].as_str()).centered();
            frame.render_widget(text.style(selected(at == self.at.0)), place);
        }
        for row in 0..shown.1 {
            let at = first.1 + row;
            let y = grid.y + row as u16 * size.1;
            let middle = y + (size.1 - 1) / 2;
            let place = Rect::new(body.x, middle, labels - 1, 1);
            let text = Paragraph::new(down[at].as_str()).right_aligned();
            frame.render_widget(text.style(selected(at == self.at.1)), place);
            for column in 0..shown.0 {
                let cell = (first.0 + column, at);
                let place = Rect::new(grid.x + column as u16 * size.0, y, size.0, size.1);
                let run = map.run(cell);
                let value = run.map_or(f64::NAN, |run| swept.runs[run].metrics[map.by]);
                let mut style = map.scale.style(value);
                let mut text = run.map_or("·".to_owned(), number);
                if cell == self.at {
                    // By its marks too, where the colors don't show it.
                    text = format!("›{text}‹");
                    style = match focused {
                        true => Style::new().bg(Color::White).fg(Color::Black),
                        false => style,
                    }
                    .add_modifier(Modifier::BOLD);
                }
                frame.buffer_mut().set_style(place, style);
                let line = Rect {
                    y: middle,
                    height: 1,
                    ..place
                };
                frame.render_widget(Paragraph::new(text).centered().style(style), line);
            }
        }
        self.drawn = Drawn {
            area: Rect {
                width: shown.0 as u16 * size.0,
                height: shown.1 as u16 * size.1,
                ..grid
            },
            first,
            size,
        };
    }
}

impl Sweep {
    /// What it sweeps, and why there's no map yet.
    fn draw_wait(&self, frame: &mut Frame, area: Rect, root: &Path) {
        let words: Vec<String> = self.spec.split_whitespace().map(str::to_owned).collect();
        let count = commands::sweep_spec(&words).map_or(0, |(_, count)| count);
        let (text, style) = match (&self.job, &self.said) {
            (Some(job), _) => (
                format!(
                    "Running {count} backtests… {} s",
                    job.started.elapsed().as_secs()
                ),
                Style::new(),
            ),
            (None, Some((said, failed))) => {
                let color = if *failed { FALL } else { MUTED };
                (said.clone(), Style::new().fg(color))
            }
            (None, None) => (
                format!("Enter runs its {count} backtests."),
                Style::new().fg(MUTED),
            ),
        };
        let mut lines = vec![
            Line::styled(self.spec.as_str(), Style::new().fg(MUTED)),
            Line::styled(text, style),
        ];
        // Long enough to wonder, and one of the project's own.
        let slow = (self.job.as_ref()).is_some_and(|job| job.started.elapsed().as_secs() >= 5);
        if slow
            && words
                .first()
                .is_some_and(|own| project::names(root).contains(own))
        {
            let text = "The project's strategies take a few minutes to build the first time, \
                        then seconds.";
            lines.push(Line::styled(text, Style::new().fg(MUTED)));
        }
        frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), area);
    }
}
