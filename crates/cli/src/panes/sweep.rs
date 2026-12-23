//! A sweep: a strategy backtested with every mix of its parameters' values, as a map of two of
//! them, each cell the color of a metric, or as a surface in 3D, the metric its height.

use std::collections::HashMap;

use crossterm::event::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind};
use quantika_engine::stats;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use serde_json::{Value, json};

use super::job::Wait;
use super::pictures::Pictures;
use super::run::{KEY, key_number};
use super::surface::{self, Shape};
use super::{Action, Cmd, Shared, View, hint};
use crate::commands;
use crate::heat::{Grid, Placed, Scale, legend as legend_of};
use crate::surface::{Mesh, Turning};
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

#[derive(Default)]
pub struct Sweep {
    /// What it sweeps, as `quantika-cli sweep` takes it. Empty before it's asked.
    spec: String,
    /// The parameters across and down and the metric, by name, once chosen.
    across: Option<String>,
    down: Option<String>,
    by: Option<String>,
    wait: Wait<Swept>,
    swept: Option<(Swept, Map)>,
    /// The cell selected, as a column and a row.
    at: (usize, usize),
    /// Where its cells were drawn, for clicks.
    placed: Placed,
    /// Whether it shows a surface, not a map, how it's turned, and its picture.
    three: bool,
    turning: Turning,
    pictures: Pictures,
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
            three: saved["3d"] == true,
            ..Sweep::default()
        }
    }

    /// Runs it, again if it has already.
    pub fn start(&mut self, shared: &Shared) {
        let words: Vec<&str> = (["sweep"].into_iter())
            .chain(self.spec.split_whitespace())
            .chain(["--json"])
            .collect();
        self.swept = None;
        self.wait.start(shared, &words, Swept::read);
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

    /// Whether it shows a surface: asked to, and with two parameters to show it over.
    fn in_3d(&self) -> bool {
        let two = |(_, map): &(Swept, Map)| map.across.is_some() && map.down.is_some();
        self.three && self.swept.as_ref().is_some_and(two)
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
        use KeyCode::{Char, Enter, Left};
        match (self.wait.is_running(), &self.swept) {
            (true, _) => &[("s Stop", Char('s'))],
            (false, Some(_)) if self.in_3d() => &[
                ("↵ Backtest", Enter),
                ("3 Flat", Char('3')),
                ("← → Turn", Left),
                ("space Spin", Char(' ')),
                ("m Metric", Char('m')),
                ("x Across", Char('x')),
                ("y Down", Char('y')),
                ("b Best", Char('b')),
                ("e Edit", Char('e')),
                ("r Run again", Char('r')),
            ],
            (false, Some((_, map))) if map.across.is_some() && map.down.is_some() => &[
                ("↵ Backtest", Enter),
                ("3 In 3D", Char('3')),
                ("m Metric", Char('m')),
                ("x Across", Char('x')),
                ("y Down", Char('y')),
                ("b Best", Char('b')),
                ("e Edit", Char('e')),
                ("r Run again", Char('r')),
            ],
            (false, Some(_)) => &[
                ("↵ Backtest", Enter),
                ("m Metric", Char('m')),
                ("x Across", Char('x')),
                ("y Down", Char('y')),
                ("b Best", Char('b')),
                ("e Edit", Char('e')),
                ("r Run again", Char('r')),
            ],
            (false, None) if self.spec.is_empty() => &[("↵ Sweep", Enter)],
            (false, None) => &[("↵ Run", Enter), ("e Edit", Char('e'))],
        }
    }

    fn opened(&self) -> Cmd {
        match self.spec.is_empty() {
            true => Cmd::AskSweep(None),
            false => Cmd::None,
        }
    }

    fn on_key(&mut self, key: KeyEvent, shared: &mut Shared) -> Cmd {
        if self.wait.is_running() {
            if key.code == KeyCode::Char('s') {
                self.wait.stop();
            }
            return Cmd::None;
        }
        if self.spec.is_empty() {
            return match key.code {
                KeyCode::Enter | KeyCode::Char('e') => Cmd::AskSweep(None),
                _ => Cmd::None,
            };
        }
        if self.in_3d() && self.turning.on_key(key.code, &shared.tx) {
            return Cmd::None;
        }
        match key.code {
            KeyCode::Char('3') => self.three = !self.three,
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

    /// A click selects a cell, and a click on the one selected backtests it. A drag turns a
    /// surface.
    fn on_mouse(&mut self, mouse: MouseEvent, _: &mut Shared) -> Cmd {
        if self.in_3d() {
            self.turning.on_mouse(mouse);
            return Cmd::None;
        }
        match mouse.kind {
            MouseEventKind::ScrollUp => self.step(0, -1),
            MouseEventKind::ScrollDown => self.step(0, 1),
            MouseEventKind::Down(MouseButton::Left) => {
                if let Some(at) = self.placed.at(mouse) {
                    if at == self.at {
                        return self.pick();
                    }
                    self.at = at;
                }
            }
            _ => {}
        }
        Cmd::None
    }

    fn tend(&mut self, _: &mut Shared) -> bool {
        let running = self.wait.is_running();
        if let Some(swept) = self.wait.poll() {
            self.take(swept);
        }
        running | self.turning.tend() // It shows for how long, else what came of it.
    }

    fn saved(&self, _: &Shared) -> Value {
        json!({"spec": self.spec, "across": self.across, "down": self.down, "by": self.by,
            "3d": self.three})
    }

    fn shows(&self, saved: &Value) -> bool {
        saved["spec"] == self.spec.as_str()
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, focused: bool, shared: &mut Shared) {
        self.placed = Placed::default();
        if self.spec.is_empty() {
            let text = "Enter asks for a strategy and the values of its parameters to try, and \
                        backtests every mix of them.";
            return hint(frame, area, text);
        }
        let Some((swept, map)) = &self.swept else {
            let words: Vec<String> = self.spec.split_whitespace().map(str::to_owned).collect();
            let count = commands::sweep_spec(&words).map_or(0, |(_, count)| count);
            let what = format!("its {count} backtests");
            return self
                .wait
                .draw(frame, area, (&self.spec, &what), &shared.root);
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

        let [about, key, legend, heads, body] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(picked.len() as u16),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(0),
        ])
        .areas(area);
        frame.render_widget(Paragraph::new(swept.about.as_str()).style(muted), about);
        frame.render_widget(Paragraph::new(picked), key);
        if let (true, Some(across), Some(down)) = (self.three, map.across, map.down) {
            let [xs, ys] = [across, down].map(|axis| swept.axes[axis].values.clone());
            let zs = (0..map.rows)
                .flat_map(|row| (0..map.columns).map(move |column| (column, row)))
                .map(|at| {
                    map.run(at)
                        .map_or(f64::NAN, |run| swept.runs[run].metrics[map.by])
                })
                .collect();
            let mesh = Mesh { xs, ys, zs };
            let ends = |axis: usize| {
                let values = &swept.axes[axis].values;
                [values[0], values[values.len() - 1]].map(|value| value.to_string())
            };
            let ([x0, x1], [y0, y1]) = (ends(across), ends(down));
            let read = |value: f64| stats::format(&metric.name, value);
            let z = metric.name.replace('_', " ");
            let shape = Shape {
                mesh: &mesh,
                x: [&swept.axes[across].name, &x0, &x1],
                y: [&swept.axes[down].name, &y0, &y1],
                z: &z,
                read: &read,
                scale: map.scale,
            };
            let rest = Rect {
                y: legend.y,
                height: area.bottom().saturating_sub(legend.y),
                ..area
            };
            let drawn = format!("{} {across} {down} {}", swept.about, map.by);
            let angle = self.turning.angle;
            return surface::draw(frame, rest, &mut self.pictures, (0, &drawn), &shape, angle);
        }

        let cell = |at: (usize, usize)| {
            let run = map.run(at);
            let value = run.map_or(f64::NAN, |run| swept.runs[run].metrics[map.by]);
            (run.map_or("·".to_owned(), number), map.scale.style(value))
        };
        let grid = Grid {
            across: &across,
            down: &down,
            at: self.at,
            focused,
            names: labels,
            least,
            cell: &cell,
        };
        let Some(placed) = grid.place(body) else {
            return;
        };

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
        scale.extend(legend_of(map.scale));
        let mut end = format!(" {}", stats::format(&metric.name, best));
        if swept.axes.len() > 2 {
            end += "  the best of the rest in each cell";
        }
        if placed.shown != (map.columns, map.rows) {
            end += &format!(
                "  {} by {} of {} by {}",
                placed.shown.0, placed.shown.1, map.columns, map.rows
            );
        }
        scale.push(Span::styled(end, muted));
        frame.render_widget(Paragraph::new(Line::from(scale)), legend);

        // The parameters' names.
        if map.across.is_some() {
            let text = Paragraph::new(format!("{} →", name(map.across))).style(muted);
            let skip = (labels + 1).min(heads.width);
            let at = Rect {
                x: heads.x + skip,
                width: heads.width - skip,
                ..heads
            };
            frame.render_widget(text, at);
        }
        if map.down.is_some() {
            let text = Paragraph::new(format!("{} ↓", name(map.down))).style(muted);
            let at = Rect {
                width: labels,
                height: 1,
                ..body
            };
            frame.render_widget(text, at);
        }
        grid.draw(frame, placed);
        self.placed = placed;
    }
}
