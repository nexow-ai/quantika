//! A widget: the last frame a program of the project's printed, drawn. [`crate::widget`] says
//! what a frame holds.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::SyncSender;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Instant, SystemTime};

use crossterm::event::{KeyCode, KeyEvent, MouseEvent};
use quantika_core::num::compact;
use quantika_core::time::{DAY, SECOND, fmt_ts, now};
use quantika_data::yahoo::format_price;
use quantika_run::project::Running;
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect, Size};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Cell as TableCell, Paragraph, Wrap};
use serde_json::{Value, json};

use super::pictures::{Lines, Pictures, ago, short};
use super::surface::{self, Shape};
use super::{Action, Cmd, List, Shared, View, hint};
use crate::app::Event;
use crate::chart::{self, Axis, Fill, Plot};
use crate::globe::{self, Camera, Globe, Tiles};
use crate::heat::{Grid, Scale, legend};
use crate::media::{self, Shown};
use crate::surface::{Angle, Turning};
use crate::theme::{self, FALL, MUTED, RISE};
use crate::tools::{self, Tool};
use crate::ui;
use crate::widget::{self, Cell, Chart, Format, Kind, Open, Spec};

/// The lines it said as errors that are kept, the last, to say why it failed.
const SAID: usize = 4;

/// The colors of a chart's lines, in this order, never two the same: green and red say up and
/// down here, so neither is one.
const COLORS: [Color; widget::MOST_SERIES] = [
    Color::Cyan,
    Color::Yellow,
    Color::LightMagenta,
    Color::LightBlue,
    Color::White,
    Color::Rgb(0xFF, 0x99, 0x33),
];

/// What a running program said, for the pane to take.
#[derive(Default)]
struct Heard {
    /// Its last frame, read, or why it isn't one.
    frame: Option<Result<widget::Frame, String>>,
    errors: VecDeque<String>,
    /// That it ended, and why if it failed.
    ended: Option<Result<(), String>>,
}

/// A widget's program that runs. Dropping it ends it.
struct Feed {
    heard: Arc<Mutex<Heard>>,
    /// Whether it said something since the pane last looked.
    news: Arc<AtomicBool>,
    running: Running,
}

impl Drop for Feed {
    fn drop(&mut self) {
        self.running.cancel();
    }
}

/// Changes what was heard, and wakes the app once until it has looked: a flood never fills
/// its queue.
fn tell(
    heard: &Mutex<Heard>,
    news: &AtomicBool,
    tx: &SyncSender<Event>,
    change: impl FnOnce(&mut Heard),
) {
    change(&mut heard.lock().unwrap_or_else(PoisonError::into_inner));
    if !news.swap(true, Ordering::AcqRel) {
        let _ = tx.send(Event::Wake);
    }
}

impl Feed {
    fn start(spec: &Spec, shared: &Shared) -> Result<Feed, String> {
        let asked = widget::start(&shared.root, spec)?;
        let feed = Feed {
            heard: Arc::default(),
            news: Arc::default(),
            running: asked.running(),
        };
        let (heard, news) = (Arc::clone(&feed.heard), Arc::clone(&feed.news));
        let tx = shared.tx.clone();
        thread::spawn(move || {
            let ended = asked.follow(|line, trouble| match trouble {
                true => tell(&heard, &news, &tx, |heard| {
                    heard.errors.push_back(line.to_owned());
                    if heard.errors.len() > SAID {
                        heard.errors.pop_front();
                    }
                }),
                // Read here, and not where the app draws: a frame may be megabytes.
                false => {
                    let frame = widget::frame(line);
                    tell(&heard, &news, &tx, |heard| heard.frame = Some(frame));
                }
            });
            tell(&heard, &news, &tx, |heard| heard.ended = Some(ended));
        });
        Ok(feed)
    }
}

pub struct Widget {
    name: String,
    /// One of Quantika's tools, and its values, checked: its command is Quantika's own.
    tool: Option<(&'static Tool, Vec<String>)>,
    /// Whether it's one of the project's widgets, whose program is the project's.
    own: bool,
    /// How its tables are sorted.
    sort: Sort,
    spec: Result<Spec, String>,
    feed: Option<Feed>,
    frame: Option<widget::Frame>,
    /// The frames shown so far: a picture is drawn again only for a new one.
    count: u64,
    /// Why the last frame, or the program, failed, and what it last said as errors.
    failed: Option<String>,
    errors: Vec<String>,
    /// When the program ended, to run it again `every` after.
    ended: Option<Instant>,
    /// Its files, and when they last changed: it runs again when they do.
    files: Vec<(PathBuf, Option<SystemTime>)>,
    /// Whether it asks before running: the project's widgets haven't been let run.
    asks: bool,
    /// For each chart, its pictures, and the SVG or PNG it shows, drawn for which frame and size.
    pictures: Vec<Pictures>,
    shown: Vec<Option<(String, Result<Shown, String>)>>,
    /// The heat map's cell selected: its column and its row.
    at: (usize, usize),
    /// The row selected of the first table whose rows open something.
    list: List,
    /// How its surfaces are turned, where it has no heat map for the arrows to move in.
    turning: Turning,
    /// How its globes are seen, the same for all, and their map tiles, once it has one.
    camera: Camera,
    tiles: Option<Tiles>,
}

impl Widget {
    pub fn open(shared: &Shared, saved: &Value) -> Widget {
        let (name, tool, spec, files) = match saved["tool"].as_str() {
            Some(name) => {
                let given: Vec<String> = (saved["values"].as_array().into_iter().flatten())
                    .map(|value| value.as_str().unwrap_or("?").to_owned())
                    .collect();
                let tool = (tools::find(name).ok_or_else(|| format!("No tool named {name}")))
                    .and_then(|tool| Ok((tool, tools::values(tool, &given)?)));
                let spec = (tool.as_ref())
                    .map(|(tool, values)| tool_spec(&shared.quantika, tool, values, false))
                    .map_err(Clone::clone);
                (name.to_owned(), tool.ok(), spec, Vec::new())
            }
            None => {
                let name = saved["widget"].as_str().unwrap_or_default().to_owned();
                let spec = match name.as_str() {
                    "" => Err("No widget named".to_owned()),
                    name => widget::spec(&shared.root, name),
                };
                let files = watched(&shared.root, &name, &spec);
                (name, None, spec, files)
            }
        };
        let own = saved["tool"].is_null();
        Widget {
            name,
            tool,
            own,
            sort: None,
            spec,
            feed: None,
            frame: None,
            count: 0,
            failed: None,
            errors: Vec::new(),
            ended: None,
            files,
            asks: !shared.trusted && own,
            pictures: Vec::new(),
            shown: Vec::new(),
            at: (0, 0),
            list: List::default(),
            turning: Turning::default(),
            camera: Camera::default(),
            tiles: None,
        }
    }

    /// Its tool's values from `text`, words: checked, and shown from their kept frame.
    pub fn set_values(&mut self, text: &str, shared: &Shared) -> Result<(), String> {
        let Some((tool, values)) = &mut self.tool else {
            return Ok(());
        };
        let given: Vec<String> = text.split_whitespace().map(str::to_owned).collect();
        *values = tools::values(tool, &given)?;
        self.frame = None;
        self.restart(shared, false);
        Ok(())
    }

    /// Reads its JSON again and runs it afresh, showing the last frame until a new one comes. A
    /// tool fetches its frame anew if `now`.
    fn restart(&mut self, shared: &Shared, now: bool) {
        let root = &shared.root;
        self.spec = match (&self.tool, self.own) {
            (Some((tool, values)), _) => Ok(tool_spec(&shared.quantika, tool, values, now)),
            (None, true) => widget::spec(root, &self.name),
            // A tool there isn't: never the project's program of its name, which it'd run unasked.
            (None, false) => return,
        };
        self.files = watched(root, &self.name, &self.spec);
        (self.feed, self.ended, self.failed) = (None, None, None);
        self.errors.clear();
    }

    /// Whether a file of its changed since it was last run.
    fn changed(&self) -> bool {
        (self.files.iter()).any(|(path, when)| modified(path) != *when)
    }

    /// Takes what its program said since it last looked.
    fn hear(&mut self) -> bool {
        let Some(feed) = &self.feed else {
            return false;
        };
        if !feed.news.swap(false, Ordering::AcqRel) {
            return false;
        }
        let mut heard = feed.heard.lock().unwrap_or_else(PoisonError::into_inner);
        match heard.frame.take() {
            Some(Ok(frame)) => {
                if let Some(globe) = first_globe(&frame) {
                    self.camera.follow(globe);
                }
                (self.frame, self.failed) = (Some(frame), None);
                self.count += 1;
            }
            Some(Err(why)) => self.failed = Some(format!("Not a frame: {why}")),
            None => {}
        }
        self.errors = heard.errors.iter().cloned().collect();
        if let Some(ended) = heard.ended.take() {
            drop(heard);
            self.feed = None;
            self.ended = Some(Instant::now());
            if let Err(why) = ended {
                self.failed = Some(format!("It failed: {why}"));
            }
        }
        true
    }
}

/// A frame's first globe.
fn first_globe(frame: &widget::Frame) -> Option<&Globe> {
    (frame.charts.iter()).find_map(|chart| match &chart.kind {
        Kind::Globe(globe) => Some(globe),
        _ => None,
    })
}

/// The globe the keys move: a frame's first, where it has no heat map for them to move in.
fn moved_globe(frame: Option<&widget::Frame>) -> Option<&Globe> {
    let frame = frame?;
    let heat = (frame.charts.iter()).any(|chart| matches!(chart.kind, Kind::Heatmap { .. }));
    first_globe(frame).filter(|_| !heat)
}

/// When the file at `path` last changed, if it's there.
fn modified(path: &Path) -> Option<SystemTime> {
    path.metadata().and_then(|meta| meta.modified()).ok()
}

/// The files of widget `name` to watch: its JSON, and those it runs.
fn watched(
    root: &Path,
    name: &str,
    spec: &Result<Spec, String>,
) -> Vec<(PathBuf, Option<SystemTime>)> {
    let files = match spec {
        Ok(spec) => widget::files(root, spec),
        Err(_) if name.is_empty() => Vec::new(),
        Err(_) => vec![widget::path(root, name)],
    };
    files
        .into_iter()
        .map(|path| (modified(&path), path))
        .map(|(when, path)| (path, when))
        .collect()
}

/// `x` as `format` says.
fn show(format: Format, x: f64) -> String {
    if !x.is_finite() {
        return "-".into();
    }
    match format {
        Format::Number => short(x),
        Format::Percent => format!("{:+.2}%", x * 100.0),
        Format::Price => format_price(x, quantika_data::decimals(x)),
        Format::Compact => compact(x),
    }
}

/// A table sorted by a column, falling if true, or as it came.
type Sort = Option<(usize, bool)>;

/// A table's rows, and what each opens.
type Opens<'a> = (&'a [Vec<Cell>], &'a [Option<Open>]);

const OPEN: Action = ("↵ Open", KeyCode::Enter);
const SORT: Action = ("s Sort", KeyCode::Char('s'));
const CHANGE: Action = ("/ Change", KeyCode::Char('/'));
const FETCH: Action = ("r Fetch now", KeyCode::Char('r'));
/// A tool's keys, by whether its rows open something (4), it has values (2) and a table (1).
const TOOL_KEYS: [&[Action]; 8] = [
    &[FETCH],
    &[SORT, FETCH],
    &[CHANGE, FETCH],
    &[CHANGE, SORT, FETCH],
    &[OPEN, FETCH],
    &[OPEN, SORT, FETCH],
    &[OPEN, CHANGE, FETCH],
    &[OPEN, CHANGE, SORT, FETCH],
];

/// The order `rows` show in by `sort`: numbers before words, which go by their letters, and
/// rows alike as they came.
fn order(rows: &[Vec<Cell>], sort: Sort) -> Vec<usize> {
    let mut order: Vec<usize> = (0..rows.len()).collect();
    if let Some((column, falling)) = sort {
        let key = |at: usize| match rows[at].get(column) {
            Some(Cell::Number(number)) => (0, *number, String::new()),
            Some(Cell::Text(text)) => (1, 0.0, text.to_lowercase()),
            None => (2, 0.0, String::new()),
        };
        order.sort_by(|&a, &b| {
            let ((a_kind, a_number, a_text), (b_kind, b_number, b_text)) = (key(a), key(b));
            let by = (a_number.total_cmp(&b_number)).then_with(|| a_text.cmp(&b_text));
            a_kind
                .cmp(&b_kind)
                .then(if falling { by.reverse() } else { by })
        });
    }
    order
}

/// What `s` sorts by after `sort`: the next of `columns`, numbers falling and words rising,
/// and after the last, as it came.
fn next_sort(sort: Sort, columns: usize, rows: &[Vec<Cell>]) -> Sort {
    let column = sort.map_or(0, |(column, _)| column + 1);
    let words = |row: &Vec<Cell>| matches!(row.get(column), Some(Cell::Text(_)));
    (column < columns).then(|| (column, !rows.first().is_some_and(words)))
}

/// How `tool` runs for `values`: quantika-cli printing each frame, the first fetched anew if
/// `now`.
fn tool_spec(quantika: &Path, tool: &Tool, values: &[String], now: bool) -> Spec {
    let mut run = vec![quantika.to_string_lossy().into_owned(), "tool".into()];
    run.push(tool.name.into());
    run.extend(values.iter().cloned());
    run.push("--follow".into());
    if now {
        run.push("--now".into());
    }
    Spec {
        name: tool.name.into(),
        title: tool.title.into(),
        about: tool.about.into(),
        run,
        every: None,
    }
}

/// When a frame's data is from, and how long ago, `now`: `from 12:01 UTC, 2 h ago`, with the
/// day if it isn't today's.
pub fn since(at: i64, now: i64) -> String {
    let when = fmt_ts(at * SECOND);
    let today = (at * SECOND).div_euclid(DAY) == (now * SECOND).div_euclid(DAY);
    let when = if today { &when[11..] } else { &when[..] };
    match now - at {
        ..60 => format!("from {when} UTC, now"),
        secs => format!("from {when} UTC, {} ago", ago(secs as f64)),
    }
}

/// What showing `open` takes.
fn open_cmd(open: &Open) -> Cmd {
    match open {
        Open::Symbol(symbol) => Cmd::Chart(symbol.clone(), None, true),
        Open::Pane(saved) => Cmd::Show(saved.clone()),
    }
}

/// Up, down or neither, for a number that's a change.
fn direction(x: f64) -> Color {
    match x.partial_cmp(&0.0) {
        Some(std::cmp::Ordering::Greater) => RISE,
        Some(std::cmp::Ordering::Less) => FALL,
        _ => MUTED,
    }
}

impl View for Widget {
    fn key(&self) -> &'static str {
        "widget"
    }

    fn title(&self, _: &Shared) -> String {
        let title = self.frame.as_ref().and_then(|frame| frame.title.clone());
        let spec = self.spec.as_ref().ok().map(|spec| spec.title.clone());
        let title = (title.or(spec)).unwrap_or_else(|| match self.name.as_str() {
            "" => "Widget".into(),
            name => name.to_owned(),
        });
        match self.frame.as_ref().and_then(|frame| frame.at) {
            Some(at) => format!("{title} · {}", since(at, now() / SECOND)),
            None => title,
        }
    }

    fn actions(&self) -> &'static [Action] {
        if let Some((tool, _)) = &self.tool {
            let values = !tool.params.is_empty();
            let table = self.first_table().is_some();
            return TOOL_KEYS[usize::from(self.opens().is_some()) * 4
                + usize::from(values) * 2
                + usize::from(table)];
        }
        match (self.name.is_empty(), self.asks) {
            (true, _) => &[],
            (false, true) => &[("↵ Run widgets", KeyCode::Enter)],
            (false, false) if self.opens().is_some() => {
                &[OPEN, SORT, ("r Run again", KeyCode::Char('r'))]
            }
            (false, false) if self.first_table().is_some() => {
                &[SORT, ("r Run again", KeyCode::Char('r'))]
            }
            (false, false) if self.globe().is_some() => &[
                ("+ Zoom", KeyCode::Char('+')),
                ("t Tilt", KeyCode::Char('t')),
                ("m Map", KeyCode::Char('m')),
                ("] Next", KeyCode::Char(']')),
                ("↵ Open", KeyCode::Enter),
                ("space Spin", KeyCode::Char(' ')),
                ("r Run again", KeyCode::Char('r')),
            ],
            (false, false) => &[("r Run again", KeyCode::Char('r'))],
        }
    }

    fn opened(&self) -> Cmd {
        match self.asks && !self.name.is_empty() {
            true => Cmd::Trust,
            false => Cmd::None,
        }
    }

    fn on_key(&mut self, key: KeyEvent, shared: &mut Shared) -> Cmd {
        if let Some(globe) = moved_globe(self.frame.as_ref())
            && self.camera.on_key(key.code, globe, &shared.tx)
        {
            return Cmd::None;
        }
        if self.turns() && self.turning.on_key(key.code, &shared.tx) {
            return Cmd::None;
        }
        if let Some(len) = self.opens().map(|(_, opens)| opens.len())
            && self.list.on_key(key.code, len)
        {
            return Cmd::None;
        }
        let sorted = match (key.code, self.first_table(), self.sort) {
            (KeyCode::Char('s'), Some((columns, rows)), sort) => {
                Some(next_sort(sort, columns.len(), rows))
            }
            (KeyCode::Char('S'), _, Some((column, falling))) => Some(Some((column, !falling))),
            _ => None,
        };
        if let Some(sort) = sorted {
            self.sort = sort;
            return Cmd::None;
        }
        if key.code == KeyCode::Enter
            && !self.asks
            && let Some(open) = self.opening()
        {
            return open_cmd(open);
        }
        let (columns, rows) = self.heatmap().unwrap_or_default();
        let (column, row) = &mut self.at;
        match key.code {
            KeyCode::Enter if self.asks => return Cmd::Trust,
            KeyCode::Char('r') if !self.name.is_empty() => {
                self.restart(shared, true);
                self.tend(shared);
            }
            KeyCode::Char('/') => {
                if let Some((tool, values)) = &self.tool
                    && !tool.params.is_empty()
                {
                    let said: Vec<String> = (tool.params.iter())
                        .map(|param| match param.choices {
                            [] => format!("{}, as {}", param.name, param.default),
                            choices => format!("{}: {}", param.name, choices.join(", ")),
                        })
                        .collect();
                    let title = format!("{}, of which {}", tool.title, said.join("; "));
                    return Cmd::AskLine(title, values.join(" "));
                }
            }
            KeyCode::Left => *column = column.saturating_sub(1),
            KeyCode::Right => *column = (*column + 1).min(columns.saturating_sub(1)),
            KeyCode::Up => *row = row.saturating_sub(1),
            KeyCode::Down => *row = (*row + 1).min(rows.saturating_sub(1)),
            _ => {}
        }
        Cmd::None
    }

    fn on_mouse(&mut self, mouse: MouseEvent, _: &mut Shared) -> Cmd {
        // A click on the row selected opens it.
        if let Some(len) = self.opens().map(|(_, opens)| opens.len())
            && self.list.on_mouse(mouse, len) == Some(true)
            && let Some(open) = self.opening()
        {
            return open_cmd(open);
        }
        if self.globe().is_some() {
            self.camera.on_mouse(mouse);
        } else if self.turns() {
            self.turning.on_mouse(mouse);
        }
        Cmd::None
    }

    fn tend(&mut self, shared: &mut Shared) -> bool {
        let came = self.tiles.as_mut().is_some_and(Tiles::take);
        let spun = self.turning.tend() | self.camera.tend() | came;
        self.asks = !shared.trusted && self.own;
        if self.asks || self.name.is_empty() {
            return spun;
        }
        if self.changed() {
            self.restart(shared, false);
        }
        if self.feed.is_some() {
            return self.hear() | spun;
        }
        let Ok(spec) = &self.spec else {
            return spun;
        };
        let due = match (self.ended, spec.every) {
            (None, _) => true,
            (Some(ended), Some(every)) => ended.elapsed() >= every,
            (Some(_), None) => false,
        };
        if !due {
            return spun;
        }
        match Feed::start(spec, shared) {
            Ok(feed) => self.feed = Some(feed),
            Err(why) => (self.failed, self.ended) = (Some(why), Some(Instant::now())),
        }
        true
    }

    fn saved(&self, _: &Shared) -> Value {
        match (&self.tool, self.own) {
            (Some((tool, values)), _) => json!({"tool": tool.name, "values": values}),
            (None, true) => json!({"widget": self.name}),
            (None, false) => json!({"tool": self.name}),
        }
    }

    fn shows(&self, saved: &Value) -> bool {
        match &self.tool {
            Some((tool, values)) => {
                let given = saved["values"].as_array().map_or(&[][..], Vec::as_slice);
                // Values left out are the defaults.
                let given: Vec<String> = given
                    .iter()
                    .map(|v| v.as_str().unwrap_or("?").into())
                    .collect();
                saved["tool"] == tool.name && tools::values(tool, &given).as_ref() == Ok(values)
            }
            None => saved["widget"] == self.name.as_str() && saved["tool"].is_null(),
        }
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, focused: bool, shared: &mut Shared) {
        if self.name.is_empty() {
            let text = "A widget shows what a program of the project's draws, and Alt+T lists \
                        the project's. To make one, ask an agent in a terminal pane, such as \
                        \"a heat map of the top cryptos' returns over a day, a week and a \
                        month\": agents read quantika-cli widget --help.";
            return hint(frame, area, text);
        }
        if self.asks {
            let text = "This project's widgets run its programs, in widgets/. Enter asks whether \
                        to run them.";
            return hint(frame, area, text);
        }
        // The cell selected, on the first heat map.
        if let Some((columns, rows)) = self.heatmap() {
            let (column, row) = self.at;
            self.at = (
                column.min(columns.saturating_sub(1)),
                row.min(rows.saturating_sub(1)),
            );
        }
        let red = Style::new().fg(FALL);
        let mut said: Vec<Line> = Vec::new();
        if let Err(why) = &self.spec {
            said.push(Line::styled(why.clone(), red));
        }
        if let Some(why) = &self.failed {
            said.push(Line::styled(why.clone(), red));
        }
        let waiting = self.frame.is_none() && self.feed.is_some();
        if waiting {
            said.push(Line::styled(
                "Waiting for its first frame…",
                Style::new().fg(MUTED),
            ));
        }
        if self.failed.is_some() || waiting {
            let muted = Style::new().fg(MUTED);
            said.extend(
                self.errors
                    .iter()
                    .map(|line| Line::styled(line.clone(), muted)),
            );
        }
        let Some(shown) = &self.frame else {
            let text = Paragraph::new(said).wrap(Wrap { trim: false });
            return frame.render_widget(text, area);
        };
        // What went wrong over the last frame that was right.
        let [top, area] = Layout::vertical([
            Constraint::Length((said.len() as u16).min(area.height / 2)),
            Constraint::Fill(1),
        ])
        .areas(area);
        frame.render_widget(Paragraph::new(said), top);

        let charts = &shown.charts;
        if charts.is_empty() {
            return hint(frame, area, "Its frame has no charts.");
        }
        self.pictures.resize_with(charts.len(), Pictures::default);
        self.shown.resize_with(charts.len(), || None);
        // Cells are about twice as tall as they're wide.
        let direction = match area.width >= area.height * 3 {
            true => Direction::Horizontal,
            false => Direction::Vertical,
        };
        let places = Layout::new(direction, vec![Constraint::Fill(1); charts.len()])
            .spacing(1)
            .split(area);
        // The first heat map has the cell selected, and the others follow its row and column.
        let mut heat = true;
        let mut listed = false;
        let tiles = (self.tiles).get_or_insert_with(|| Tiles::new(shared.tx.clone()));
        for (at, (chart, place)) in charts.iter().zip(places.iter()).enumerate() {
            let list = match &chart.kind {
                Kind::Table { open, .. } if !listed && open.iter().any(Option::is_some) => {
                    listed = true;
                    Some(&mut self.list)
                }
                _ => None,
            };
            let mut drawing = Drawing {
                frame,
                pictures: &mut self.pictures[at],
                shown: &mut self.shown[at],
                key: format!("{} {at}", self.count),
                root: &shared.root,
                at: self.at,
                selects: heat && matches!(chart.kind, Kind::Heatmap { .. }),
                focused,
                angle: self.turning.angle,
                camera: &mut self.camera,
                tiles: &mut *tiles,
                list,
                sort: self.sort,
            };
            drawing.chart(chart, *place);
            heat &= !matches!(chart.kind, Kind::Heatmap { .. });
        }
    }
}

impl Widget {
    fn globe(&self) -> Option<&Globe> {
        moved_globe(self.frame.as_ref())
    }

    /// Whether the arrows turn its surfaces: it has one, and no heat map for them to move in.
    fn turns(&self) -> bool {
        let charts = self
            .frame
            .as_ref()
            .map_or(&[][..], |frame| &frame.charts[..]);
        let surface = |chart: &Chart| matches!(chart.kind, Kind::Surface { .. });
        self.heatmap().is_none() && charts.iter().any(surface)
    }

    /// The rows' opens of the first table that opens something, if it has one.
    fn opens(&self) -> Option<Opens<'_>> {
        (self.frame.as_ref()?.charts.iter()).find_map(|chart| match &chart.kind {
            Kind::Table { rows, open, .. } if open.iter().any(Option::is_some) => {
                Some((&rows[..], &open[..]))
            }
            _ => None,
        })
    }

    /// The first table's columns and rows, which `s` sorts by.
    fn first_table(&self) -> Option<(&[String], &[Vec<Cell>])> {
        (self.frame.as_ref()?.charts.iter()).find_map(|chart| match &chart.kind {
            Kind::Table { columns, rows, .. } => Some((&columns[..], &rows[..])),
            _ => None,
        })
    }

    /// What Enter opens: the selected row's, as sorted, or else the globe's selected place's.
    fn opening(&self) -> Option<&Open> {
        if let Some((rows, opens)) = self.opens() {
            let shown = order(rows, self.sort);
            return opens
                .get(*shown.get(self.list.selected(opens.len())?)?)?
                .as_ref();
        }
        let globe = self.globe()?;
        globe.features.get(self.camera.selected?)?.open.as_ref()
    }

    /// The first heat map's columns and rows, if it has one.
    fn heatmap(&self) -> Option<(usize, usize)> {
        (self.frame.as_ref()?.charts.iter()).find_map(|chart| match &chart.kind {
            Kind::Heatmap { rows, columns, .. } => Some((columns.len(), rows.len())),
            _ => None,
        })
    }
}

/// What a chart is drawn with.
struct Drawing<'a, 'f> {
    frame: &'a mut Frame<'f>,
    pictures: &'a mut Pictures,
    shown: &'a mut Option<(String, Result<Shown, String>)>,
    /// Which frame and chart it is, for its pictures to be drawn again only when they change.
    key: String,
    root: &'a Path,
    /// The cell selected, a column and a row, and whether it's on this chart.
    at: (usize, usize),
    selects: bool,
    focused: bool,
    /// How its surfaces are turned.
    angle: Angle,
    /// How its globes are seen, and their tiles.
    camera: &'a mut Camera,
    tiles: &'a mut Tiles,
    /// The row selected, on the table whose rows open what Enter shows.
    list: Option<&'a mut List>,
    sort: Sort,
}

impl Drawing<'_, '_> {
    fn chart(&mut self, chart: &Chart, area: Rect) {
        let mut area = area;
        if let Some(title) = &chart.title {
            let bold = Style::new().add_modifier(Modifier::BOLD);
            self.frame
                .render_widget(Line::styled(title.as_str(), bold), area);
            area = Rect {
                y: area.y + 1,
                height: area.height.saturating_sub(1),
                ..area
            };
        }
        if area.height == 0 || area.width == 0 {
            return;
        }
        let format = chart.format;
        match &chart.kind {
            Kind::Lines {
                series,
                area: fill,
                time,
            } => self.lines(series, *fill, *time, format, area),
            Kind::Candles(bars) => self.candles(bars, format, area),
            Kind::Bars { labels, values } => self.bars(labels, values, format, area),
            Kind::Heatmap {
                rows,
                columns,
                values,
                sequential,
                by_column,
            } => self.heatmap(
                (rows, columns),
                values,
                (*sequential, *by_column),
                format,
                area,
            ),
            Kind::Table {
                columns,
                rows,
                formats,
                ..
            } => self.table(columns, rows, formats, area),
            Kind::Stat(items) => {
                let lines = items.iter().map(|item| {
                    let mut line = Line::from(vec![
                        Span::styled(item.label.clone(), Style::new().fg(MUTED)),
                        Span::raw(" "),
                        Span::styled(
                            text(&item.value, format),
                            Style::new().add_modifier(Modifier::BOLD),
                        ),
                    ]);
                    if let Some(change) = item.change {
                        let arrow = if change < 0.0 { "▼" } else { "▲" };
                        let change = format!(" {arrow}{:.2}%", change.abs() * 100.0);
                        line.push_span(Span::styled(
                            change,
                            Style::new().fg(direction(item.change.unwrap_or(0.0))),
                        ));
                    }
                    line
                });
                let lines = ui::pack(lines, area.width);
                self.frame.render_widget(Paragraph::new(lines), area);
            }
            Kind::Text(lines) => {
                let lines: Vec<Line> = lines.iter().map(|line| Line::raw(line.as_str())).collect();
                self.frame
                    .render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
            }
            Kind::Svg(svg) => {
                self.picture(area, || media::svg(svg, Size::new(area.width, area.height)))
            }
            Kind::Surface { mesh, names } => {
                let ends = |values: &[f64]| [values[0], values[values.len() - 1]].map(short);
                let ([x0, x1], [y0, y1]) = (ends(&mesh.xs), ends(&mesh.ys));
                let read = |value: f64| show(format, value);
                let shape = Shape {
                    mesh,
                    x: [&names[0], &x0, &x1],
                    y: [&names[1], &y0, &y1],
                    z: "",
                    read: &read,
                    scale: Scale::of(mesh.zs.iter().copied(), false),
                };
                let key = self.key.clone();
                surface::draw(
                    self.frame,
                    area,
                    self.pictures,
                    (0, &key),
                    &shape,
                    self.angle,
                );
            }
            Kind::Globe(globe) => self.globe(globe, format, area),
            Kind::Png(path) => {
                let file = self.root.join(path);
                self.picture(area, || {
                    let image =
                        image::open(&file).map_err(|err| format!("{}: {err}", path.display()))?;
                    Ok(Shown::new(image))
                });
            }
        }
    }

    /// `globe` as the camera sees it, with its values' colors, the feature selected and who
    /// made the map under it.
    fn globe(&mut self, globe: &Globe, format: Format, area: Rect) {
        let muted = Style::new().fg(MUTED);
        let [picture, about, credit] = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .areas(area);
        let view = self.camera.view;
        let key = format!(
            "{} {:.5} {:.5} {:.3} {} {:?} {:?} {}",
            self.key,
            view.lat,
            view.lon,
            self.camera.zoom(),
            view.tilt,
            self.camera.map,
            self.camera.selected,
            self.tiles.version,
        );
        let (camera, tiles) = (&mut *self.camera, &mut *self.tiles);
        self.pictures
            .picture(self.frame, picture, (0, key), |width, height| {
                globe::render(globe, camera, tiles, width, height)
            });
        let mut line = Vec::new();
        if let Some((least, most)) = globe.range() {
            let scale = globe.scale();
            line.push(Span::styled(format!("{} ", show(format, least)), muted));
            line.extend((0..12).map(|step| {
                let value = least + (most - least) * f64::from(step) / 11.0;
                Span::styled(" ", scale.style(value))
            }));
            line.push(Span::styled(format!(" {}   ", show(format, most)), muted));
        }
        match self.camera.selected.and_then(|at| globe.features.get(at)) {
            Some(feature) => {
                line.push(Span::raw(format!("▸ {} ", feature.name)));
                if let Some(value) = feature.value {
                    let bold = Style::new().add_modifier(Modifier::BOLD);
                    line.push(Span::styled(show(format, value), bold));
                }
            }
            None if !globe.features.is_empty() => line.push(Span::styled(
                format!("] [ its {} features", globe.features.len()),
                muted,
            )),
            None => {}
        }
        self.frame.render_widget(Line::from(line), about);
        let map = self.camera.map;
        let text = match map.credit() {
            "" => format!("{} · zoom {:.1}", map.name(), self.camera.zoom()),
            credit => format!("{} · zoom {:.1} · {credit}", map.name(), self.camera.zoom()),
        };
        self.frame
            .render_widget(Paragraph::new(text).style(muted), credit);
    }

    fn lines(
        &mut self,
        series: &[widget::Series],
        fill: bool,
        time: bool,
        format: Format,
        area: Rect,
    ) {
        let drawn: Vec<chart::Series> = (series.iter().zip(COLORS))
            .map(|(series, color)| chart::Series {
                // Times in nanoseconds, as the pictures read them.
                points: (series.points.iter())
                    .map(|&(x, y)| (if time { x * 1e9 } else { x }, y))
                    .collect(),
                color,
                fill: if fill { Fill::Under } else { Fill::None },
            })
            .collect();
        // Which line is which, when there's more than one: never only by its color.
        let names = (series.len() > 1).then(|| {
            let names = series.iter().zip(COLORS).flat_map(|(series, color)| {
                [
                    Span::styled("■ ", Style::new().fg(color)),
                    Span::raw(format!("{}  ", series.name)),
                ]
            });
            Line::from(names.collect::<Vec<_>>())
        });
        let label = |value: f64| show(format, value);
        let along = |x: f64| short(x);
        let lines = Lines {
            title: names,
            series: drawn,
            marks: Vec::new(),
            label: &label,
            along: (!time).then_some(&along as &dyn Fn(f64) -> String),
            slot: 0,
            key: self.key.clone(),
        };
        self.pictures.lines(self.frame, area, lines);
    }

    fn candles(&mut self, bars: &[quantika_core::Bar], format: Format, area: Rect) {
        let (Some(first), Some(last)) = (bars.first(), bars.last()) else {
            return hint(self.frame, area, "No bars.");
        };
        let (low, high) = (bars.iter())
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), bar| {
                (low.min(bar.low.to_f64()), high.max(bar.high.to_f64()))
            });
        let change = last.close.to_f64() / first.open.to_f64() - 1.0;
        let muted = Style::new().fg(MUTED);
        let line = Line::from(vec![
            Span::styled("last ", muted),
            Span::raw(show(format, last.close.to_f64())),
            Span::styled(
                format!(" {:+.2}%", change * 100.0),
                Style::new().fg(direction(change)),
            ),
            Span::styled("  high ", muted),
            Span::raw(show(format, high)),
            Span::styled("  low ", muted),
            Span::raw(show(format, low)),
        ]);
        let [top, below] =
            Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(area);
        self.frame.render_widget(line, top);
        let plot = Plot {
            bars,
            shape: chart::Shape::Candles,
            lines: &[],
            panel: None,
            profile: None,
            cursor: None,
            axis: Axis::new(chart::range(bars), false),
            marks: &[],
            levels: &[],
            segments: &[],
            room: bars.len(),
        };
        let key = (0, self.key.clone());
        self.pictures
            .picture(self.frame, below, key, |width, height| {
                chart::render(&plot, width, height)
            });
    }

    fn bars(&mut self, labels: &[String], values: &[f64], format: Format, area: Rect) {
        let texts: Vec<String> = values.iter().map(|&value| show(format, value)).collect();
        let widest = |texts: &mut dyn Iterator<Item = usize>| texts.max().unwrap_or(0);
        let name = widest(&mut labels.iter().map(|label| label.chars().count()))
            .min(usize::from(area.width / 3));
        let value = widest(&mut texts.iter().map(String::len));
        let room = usize::from(area.width).saturating_sub(name + value + 2);
        let most = values
            .iter()
            .fold(0.0_f64, |most, value| most.max(value.abs()));
        let signed = values.iter().any(|value| *value < 0.0);
        let rows = (labels.iter().zip(values).zip(&texts)).map(|((label, &value), text)| {
            let share = if most > 0.0 { value.abs() / most } else { 0.0 };
            let color = match signed {
                true => direction(value),
                false => theme::accent(),
            };
            let label: String = label.chars().take(name).collect();
            Line::from(vec![
                Span::raw(format!("{label:>name$} ")),
                Span::styled(
                    "█".repeat((share * room as f64).round() as usize),
                    Style::new().fg(color),
                ),
                Span::raw(format!(" {text}")),
            ])
        });
        self.frame
            .render_widget(Paragraph::new(rows.collect::<Vec<_>>()), area);
    }

    fn heatmap(
        &mut self,
        (rows, columns): (&[String], &[String]),
        values: &[Vec<f64>],
        (sequential, by_column): (Option<bool>, bool),
        format: Format,
        area: Rect,
    ) {
        let scales = scales(values, columns.len(), sequential, by_column);
        let scale = |column: usize| scales[if by_column { column } else { 0 }];
        // Another heat map's cell selected: its row marked here too, and no cell.
        let at = match self.selects {
            true => self.at,
            false => (usize::MAX, self.at.1),
        };
        let texts: Vec<Vec<String>> = values
            .iter()
            .map(|row| row.iter().map(|&value| show(format, value)).collect())
            .collect();
        let widest = texts.iter().flatten().map(String::len).max().unwrap_or(1);
        let names = rows
            .iter()
            .map(|row| row.chars().count())
            .max()
            .unwrap_or(0)
            + 1;
        let cell = |(column, row): (usize, usize)| {
            (
                texts[row][column].clone(),
                scale(column).style(values[row][column]),
            )
        };
        let grid = Grid {
            across: columns,
            down: rows,
            at,
            focused: self.focused,
            names: (names as u16).min(area.width / 3),
            least: (widest as u16 + 1).max(5),
            cell: &cell,
        };
        let [top, below] =
            Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(area);
        // The selected column's scale, when each has its own.
        let shown = match by_column {
            true => self.at.0.min(columns.len().saturating_sub(1)),
            false => 0,
        };
        let (worst, best) = scale(shown).ends();
        let mut line = Vec::new();
        if let Some(column) = columns.get(shown).filter(|_| by_column) {
            line.push(Span::styled(format!("{column}: "), Style::new().fg(MUTED)));
        }
        line.extend([
            Span::styled(show(format, worst), Style::new().fg(MUTED)),
            Span::raw(" "),
        ]);
        line.extend(legend(scale(shown)));
        line.extend([
            Span::raw(" "),
            Span::styled(show(format, best), Style::new().fg(MUTED)),
        ]);
        let (column, row) = self.at;
        if let (Some(name), Some(period)) = (rows.get(row), columns.get(column)) {
            let value = &texts[row][column];
            line.push(Span::raw(format!("   {name} · {period}  ")));
            line.push(Span::styled(
                value.clone(),
                Style::new().add_modifier(Modifier::BOLD),
            ));
        }
        self.frame.render_widget(Line::from(line), top);
        match grid.place(below) {
            Some(placed) => grid.draw(self.frame, placed),
            None => hint(self.frame, below, "Too small for its cells."),
        }
    }

    fn table(&mut self, columns: &[String], rows: &[Vec<Cell>], formats: &[Format], area: Rect) {
        let rows: Vec<&Vec<Cell>> = order(rows, self.sort)
            .into_iter()
            .map(|at| &rows[at])
            .collect();
        let columns: Vec<String> = (columns.iter().enumerate())
            .map(|(at, name)| match self.sort {
                Some((sorted, falling)) if sorted == at => {
                    format!("{name}{}", if falling { "▼" } else { "▲" })
                }
                _ => name.clone(),
            })
            .collect();
        let texts: Vec<Vec<String>> = (rows.iter())
            .map(|row| {
                let cells = row.iter().zip(formats);
                cells.map(|(cell, format)| text(cell, *format)).collect()
            })
            .collect();
        let width = |at: usize| {
            let cells = texts.iter().map(|row| row[at].chars().count());
            cells
                .chain([columns[at].chars().count()])
                .max()
                .unwrap_or(1)
                .min(30) as u16
        };
        let header: Vec<ui::Column> = (columns.iter().enumerate())
            .map(|(at, name)| {
                (
                    TableCell::from(name.clone()),
                    Constraint::Length(width(at)),
                    at.min(255) as u8,
                )
            })
            .collect();
        let rows: Vec<Vec<TableCell>> = (rows.iter().zip(texts))
            .map(|(row, texts)| {
                (row.iter().zip(texts).zip(formats))
                    .map(|((cell, text), format)| match cell {
                        Cell::Number(number) => {
                            let line = Line::raw(text).right_aligned();
                            let line = match format {
                                Format::Percent => line.style(Style::new().fg(direction(*number))),
                                _ => line,
                            };
                            TableCell::from(line)
                        }
                        Cell::Text(_) => TableCell::from(text),
                    })
                    .collect()
            })
            .collect();
        match self.list.as_deref_mut() {
            Some(list) => list.draw(self.frame, area, self.focused, header, rows),
            None => (self.frame).render_widget(ui::table(area.width, header, rows), area),
        }
    }

    /// The picture `draw` makes, drawn again only for a new frame or size.
    fn picture(&mut self, area: Rect, draw: impl FnOnce() -> Result<Shown, String>) {
        let key = format!("{} {}x{}", self.key, area.width, area.height);
        if self.shown.as_ref().is_none_or(|(was, _)| *was != key) {
            *self.shown = Some((key, draw()));
        }
        match self.shown {
            Some((_, Ok(shown))) => media::draw(self.frame, area, shown),
            Some((_, Err(why))) => {
                let text = Paragraph::new(why.as_str()).style(Style::new().fg(FALL));
                self.frame
                    .render_widget(text.wrap(Wrap { trim: true }), area);
            }
            None => {}
        }
    }
}

/// The scales a heat map's cells are colored by: one over all its values, or one a column;
/// sequential, diverging, or as the values say.
fn scales(
    values: &[Vec<f64>],
    columns: usize,
    sequential: Option<bool>,
    by_column: bool,
) -> Vec<Scale> {
    let scale = |values: Vec<f64>| match sequential {
        None => Scale::of(values.into_iter(), false),
        Some(true) => {
            let least = values.iter().copied().fold(f64::INFINITY, f64::min);
            Scale::Between(
                least,
                values.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            )
        }
        Some(false) => Scale::Around(
            values
                .iter()
                .fold(0.0, |most: f64, value| most.max(value.abs())),
        ),
    };
    let finite = |value: &&f64| value.is_finite();
    match by_column {
        false => vec![scale(
            values.iter().flatten().filter(finite).copied().collect(),
        )],
        true => (0..columns.max(1))
            .map(|column| {
                let values = values.iter().filter_map(|row| row.get(column));
                scale(values.filter(finite).copied().collect())
            })
            .collect(),
    }
}

/// A cell's text: a number as `format` says.
fn text(cell: &Cell, format: Format) -> String {
    match cell {
        Cell::Number(number) => show(format, *number),
        Cell::Text(text) => text.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_s_time_reads_as_how_long_ago_and_prices_have_their_decimals() {
        let now = 1_798_120_800; // 2026-12-24 14:00 UTC.
        assert_eq!(since(now - 30, now), "from 13:59 UTC, now");
        assert_eq!(since(now - 7_200, now), "from 12:00 UTC, 2 h ago");
        assert_eq!(
            since(now - 86_400 * 3, now),
            "from 2026-12-21 14:00 UTC, 3 d ago"
        );
        assert_eq!(show(Format::Price, 0.001_846), "0.001846");
        assert_eq!(show(Format::Price, 61_234.5), "61,234.50");
        assert_eq!(show(Format::Price, 1.234_56), "1.2346");
    }

    #[test]
    fn a_heat_map_colors_by_one_scale_or_by_each_column_s() {
        // A year's returns, and an hour's: by one scale, the hour's would all look the same.
        let values = vec![vec![0.5, 0.01], vec![-0.25, f64::NAN], vec![0.1, -0.02]];
        assert_eq!(scales(&values, 2, None, false), [Scale::Around(0.5)]);
        let by_column = scales(&values, 2, None, true);
        assert_eq!(by_column, [Scale::Around(0.5), Scale::Around(0.02)]);
        assert_eq!(
            scales(&values, 2, Some(true), true)[1],
            Scale::Between(-0.02, 0.01)
        );
        assert_eq!(scales(&values, 2, Some(false), false), [Scale::Around(0.5)]);
        // A column with no values, or none at all, still has a scale.
        assert_eq!(scales(&[vec![f64::NAN]], 1, None, true).len(), 1);
        assert_eq!(scales(&[], 0, None, true).len(), 1);
    }
}
