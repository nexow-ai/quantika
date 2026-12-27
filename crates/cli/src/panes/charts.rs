//! Charts: a grid of small charts, one a symbol, of the watchlist, a basket (its index, then its
//! members) or a library group, such as Japan's stocks.

use crossterm::event::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind};
use quantika_data::library::{self, Category};
use quantika_data::yahoo::format_price;
use quantika_run::basket::{self, Basket};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use serde_json::{Value, json};

use super::bars::{DAILY, Key, TIMEFRAMES};
use super::pictures::Pictures;
use super::{Action, Cmd, Shared, View, hint};
use crate::chart::{self, Axis, Plot, Shape};
use crate::theme::{self, MUTED};
use crate::ui;

/// The most of a library group it shows: its most important.
const GROUP: usize = 24;
/// The most downloads at once.
const DOWNLOADS: usize = 4;
/// The bars a small chart shows, at most.
const BARS: usize = 120;
/// A cell's least width and height, in cells.
const CELL: (u16, u16) = (30, 6);

/// What it charts.
#[derive(Clone, Debug, PartialEq)]
pub enum Of {
    Watchlist,
    Basket(String),
    Group(Category, &'static str),
}

pub struct Charts {
    of: Of,
    /// Which of [`TIMEFRAMES`]: those of bars as they come, not made of shorter ones.
    timeframe: usize,
    /// Each symbol, and what it's called on its chart: the library's label, `MSCIWORLD`.
    symbols: Vec<(String, String)>,
    /// Why there are none, if it can't tell which.
    trouble: Option<String>,
    selected: usize,
    pictures: Pictures,
    /// Where each cell shown was drawn, and which symbol it's of, for clicks, and how many a row.
    cells: Vec<(Rect, usize)>,
    columns: usize,
}

impl Charts {
    /// What `saved` says to chart: a basket, else a group, else the watchlist.
    fn of(saved: &Value) -> Of {
        let category = saved["category"].as_str().and_then(Category::from_key);
        let group = category.and_then(|category| {
            let regions = library::regions(category);
            let region = regions.into_iter().find(|r| saved["region"] == *r);
            Some(Of::Group(category, region?))
        });
        match saved["basket"].as_str() {
            Some(name) => Of::Basket(name.to_owned()),
            None => group.unwrap_or(Of::Watchlist),
        }
    }

    pub fn open(saved: &Value) -> Charts {
        let of = Charts::of(saved);
        let timeframe = (TIMEFRAMES.iter())
            .position(|(name, _, factor)| saved["timeframe"] == *name && *factor == 1)
            .unwrap_or(DAILY);
        Charts {
            of,
            timeframe,
            symbols: Vec::new(),
            trouble: None,
            selected: 0,
            pictures: Pictures::default(),
            cells: Vec::new(),
            columns: 1,
        }
    }

    /// Shows `of`'s charts.
    pub fn set_of(&mut self, of: Of) {
        (self.of, self.selected) = (of, 0);
    }

    /// Reads which symbols it charts.
    fn load(&mut self, shared: &Shared) {
        (self.symbols, self.trouble) = match &self.of {
            Of::Watchlist => {
                let watchlist = shared.catalog.watchlist().unwrap_or_default();
                (
                    (watchlist.into_iter())
                        .map(|watch| (watch.symbol, watch.label))
                        .collect(),
                    None,
                )
            }
            Of::Basket(name) => match Basket::named(name) {
                Ok(basket) => {
                    let index = format!("{}:{}", basket::VENUE, basket.name);
                    let symbols = std::iter::once(index)
                        .chain(basket.members.into_iter().map(|(symbol, _)| symbol));
                    (
                        symbols.map(|symbol| (symbol.clone(), symbol)).collect(),
                        None,
                    )
                }
                Err(err) => (Vec::new(), Some(err)),
            },
            Of::Group(category, region) => {
                let markets = library::search(Some(*category), Some(region), "");
                let symbols = markets
                    .into_iter()
                    .take(GROUP)
                    .map(|it| (it.symbol.to_owned(), it.label.to_owned()));
                (symbols.collect(), None)
            }
        };
        self.selected = self.selected.min(self.symbols.len().saturating_sub(1));
    }

    fn key_of(&self, symbol: &str) -> Key {
        (symbol.to_owned(), TIMEFRAMES[self.timeframe].1)
    }

    /// The next of the timeframes it takes, `by` one way or the other.
    fn step_timeframe(&mut self, by: isize) {
        let mut at = self.timeframe;
        loop {
            at = (at as isize + by).rem_euclid(TIMEFRAMES.len() as isize) as usize;
            if TIMEFRAMES[at].2 == 1 {
                break;
            }
        }
        self.timeframe = at;
    }
}

impl View for Charts {
    fn key(&self) -> &'static str {
        "charts"
    }

    fn title(&self, _: &Shared) -> String {
        let timeframe = TIMEFRAMES[self.timeframe].0;
        match &self.of {
            Of::Watchlist => format!("Charts of the watchlist · {timeframe}"),
            Of::Basket(name) => format!("Charts of basket {name} · {timeframe}"),
            Of::Group(category, region) => {
                let ((icon, of), (flag, name)) = (category.title(), library::region(region));
                format!("Charts, {icon} {of}, {flag} {name} · {timeframe}")
            }
        }
    }

    fn actions(&self) -> &'static [Action] {
        &[
            ("↵ Chart", KeyCode::Enter),
            ("o Of", KeyCode::Char('o')),
            ("] Longer", KeyCode::Char(']')),
            ("[ Shorter", KeyCode::Char('[')),
        ]
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, focused: bool, shared: &mut Shared) {
        self.load(shared);
        self.cells.clear();
        if self.symbols.is_empty() {
            let text = match &self.trouble {
                Some(err) => format!("Nothing to chart: {err}"),
                None => "Nothing to chart: o picks the watchlist or a basket.".into(),
            };
            return hint(frame, area, &text);
        }
        // As many cells as fit, a page of them at a time, the one selected's.
        let columns = (area.width / CELL.0).max(1);
        self.columns = usize::from(columns);
        let rows = (area.height / CELL.1).max(1);
        let page = usize::from(columns * rows);
        let first = self.selected / page * page;
        let shown = self.symbols.len().min(first + page) - first;
        let rows = (shown as u16).div_ceil(columns);
        let (width, height) = (area.width / columns, area.height / rows.max(1));
        let muted = Style::new().fg(MUTED);
        let interval = TIMEFRAMES[self.timeframe].1;
        for at in 0..shown {
            let (column, row) = ((at as u16) % columns, (at as u16) / columns);
            let cell = Rect {
                x: area.x + column * width,
                y: area.y + row * height,
                width: width.saturating_sub(1),
                height,
            };
            let index = first + at;
            let (symbol, label) = &self.symbols[index];
            self.cells.push((cell, index));
            let [heading, plot] = [
                Rect { height: 1, ..cell },
                Rect {
                    y: cell.y + 1,
                    height: cell.height.saturating_sub(1),
                    ..cell
                },
            ];
            let name = match index == self.selected && focused {
                true => Span::styled(
                    label.as_str(),
                    Style::new()
                        .fg(theme::accent())
                        .add_modifier(Modifier::BOLD),
                ),
                false => Span::styled(label.as_str(), Style::new().add_modifier(Modifier::BOLD)),
            };
            let key = self.key_of(symbol);
            let Some(had) = shared.bars.get(&key) else {
                let said = match shared.bars.error(&key) {
                    Some(_) => " can't be charted".to_owned(),
                    None => format!(" {} …", TIMEFRAMES[self.timeframe].0),
                };
                let line = Line::from(vec![name, Span::styled(said, muted)]);
                frame.render_widget(Paragraph::new(line), heading);
                continue;
            };
            let bars = &had.bars[had.bars.len().saturating_sub(BARS)..];
            let (Some(open), Some(last)) = (bars.first(), bars.last()) else {
                continue;
            };
            let (close, change) = (
                last.close.to_f64(),
                last.close.to_f64() / open.close.to_f64() - 1.0,
            );
            let line = Line::from(vec![
                name,
                Span::raw(format!(" {}", format_price(close, had.decimals))),
                Span::styled(
                    format!(
                        " {}{:.2}%",
                        if change >= 0.0 { "▲" } else { "▼" },
                        change.abs() * 100.0
                    ),
                    Style::new().fg(ui::direction_color(change)),
                ),
            ]);
            frame.render_widget(Paragraph::new(line), heading);
            let drawn = format!("{symbol} {interval:?} {} {} {close}", bars.len(), last.ts);
            let plot_of = Plot {
                bars,
                shape: Shape::Area,
                lines: &[],
                panel: None,
                profile: None,
                cursor: None,
                axis: Axis::new(chart::range(bars), false),
                marks: &[],
                levels: &[],
                segments: &[],
                room: 0,
            };
            let render = |width, height| chart::render(&plot_of, width, height);
            (self.pictures).picture(frame, plot, (at, drawn), render);
        }
    }

    fn on_key(&mut self, key: KeyEvent, _: &mut Shared) -> Cmd {
        let (len, columns) = (self.symbols.len(), self.columns as isize);
        let step = |at: usize, by: isize| at.saturating_add_signed(by).min(len.saturating_sub(1));
        match key.code {
            KeyCode::Left | KeyCode::Char('h') => self.selected = step(self.selected, -1),
            KeyCode::Right | KeyCode::Char('l') => self.selected = step(self.selected, 1),
            KeyCode::Up | KeyCode::Char('k') => self.selected = step(self.selected, -columns),
            KeyCode::Down | KeyCode::Char('j') => self.selected = step(self.selected, columns),
            KeyCode::Home => self.selected = 0,
            KeyCode::End => self.selected = len.saturating_sub(1),
            KeyCode::Char(']') => self.step_timeframe(1),
            KeyCode::Char('[') => self.step_timeframe(-1),
            KeyCode::Char('o') => return Cmd::AskCharts,
            KeyCode::Enter => {
                if let Some((symbol, _)) = self.symbols.get(self.selected) {
                    return Cmd::Chart(symbol.clone(), Some(self.timeframe), true);
                }
            }
            _ => {}
        }
        Cmd::None
    }

    fn on_mouse(&mut self, mouse: MouseEvent, shared: &mut Shared) -> Cmd {
        let MouseEventKind::Down(MouseButton::Left) = mouse.kind else {
            return Cmd::None;
        };
        let clicked = (self.cells.iter())
            .find(|(cell, _)| cell.contains((mouse.column, mouse.row).into()))
            .map(|(_, index)| *index);
        match clicked {
            Some(index) if index == self.selected => self.on_key(KeyCode::Enter.into(), shared),
            Some(index) => {
                self.selected = index;
                Cmd::None
            }
            None => Cmd::None,
        }
    }

    fn tend(&mut self, shared: &mut Shared) -> bool {
        self.load(shared);
        let keys: Vec<Key> = self
            .symbols
            .iter()
            .map(|(symbol, _)| self.key_of(symbol))
            .collect();
        (shared.bars).tend_some(keys, DOWNLOADS, &shared.catalog, &shared.tx)
    }

    fn saved(&self, _: &Shared) -> Value {
        let timeframe = TIMEFRAMES[self.timeframe].0;
        match &self.of {
            Of::Watchlist => json!({"timeframe": timeframe}),
            Of::Basket(name) => json!({"basket": name, "timeframe": timeframe}),
            Of::Group(category, region) => {
                json!({"category": category.key(), "region": region, "timeframe": timeframe})
            }
        }
    }

    fn shows(&self, saved: &Value) -> bool {
        Charts::of(saved) == self.of
    }

    fn market(&self, _: &Shared) -> Option<String> {
        let (symbol, _) = self.symbols.get(self.selected)?;
        (!symbol.starts_with(basket::VENUE)).then(|| symbol.clone())
    }
}
