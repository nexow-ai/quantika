//! Every economy at a glance: each country's latest policy rate, inflation, unemployment, 10-year
//! yield, house prices, growth, debt and current account, a column each in its own colors, and
//! Enter charts one's history. `v` shows a country's government bond yields by maturity instead:
//! now, a month ago and a year ago.

use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

use crossterm::event::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind};
use quantika_core::Ts;
use quantika_core::time::{DAY, fmt_date, now};
use quantika_data::curves::{self, Tenor};
use quantika_data::economy::{self, INDICATORS, Reading};
use quantika_data::library;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use serde_json::{Value, json};

use super::pictures::{Lines, Pictures};
use super::{Action, Cmd, Shared, View, hint, keep, kept, kept_line};
use crate::app::Event;
use crate::chart::{Fill, Series};
use crate::heat::{Grid, Placed, Scale, legend};
use crate::theme::MUTED;
use crate::ui::{TabHits, tab_line};

/// A country's latest of each indicator, in `INDICATORS`' order.
type Row = (&'static str, [Option<Reading>; INDICATORS.len()]);

/// A country's yields by maturity, as asked for.
type Yields = Result<Vec<Tenor>, String>;

/// The curves' days back from the last, and their colors, never green or red: those say up
/// and down here.
const THEN: [(&str, Ts, Color); 3] = [
    ("now", 0, Color::Cyan),
    ("a month ago", 30 * DAY, Color::Yellow),
    ("a year ago", 365 * DAY, Color::LightMagenta),
];

const TABLE: &[Action] = &[
    ("↵ Chart", KeyCode::Enter),
    ("v Curves", KeyCode::Char('v')),
    ("r Refresh", KeyCode::Char('r')),
];

const WAITING: &[Action] = &[("v Curves", KeyCode::Char('v'))];

/// The curves' before it has the country's.
const ASKING: &[Action] = &[
    ("v Table", KeyCode::Char('v')),
    ("] Country", KeyCode::Char(']')),
];

const CURVES: &[Action] = &[
    ("v Table", KeyCode::Char('v')),
    ("] Country", KeyCode::Char(']')),
    ("r Refresh", KeyCode::Char('r')),
];

/// Every country's latest of every indicator, a row a country, in the library's order.
fn table(readings: Vec<Reading>) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    for reading in readings {
        let Some(column) = INDICATORS.iter().position(|i| i.key == reading.indicator) else {
            continue;
        };
        let at = match rows
            .iter()
            .position(|(country, _)| *country == reading.country)
        {
            Some(at) => at,
            None => {
                rows.push((reading.country, Default::default()));
                rows.len() - 1
            }
        };
        rows[at].1[column] = Some(reading);
    }
    rows.sort_by_key(|(country, _)| {
        library::countries()
            .position(|code| code == *country)
            .unwrap_or(usize::MAX)
    });
    rows
}

/// A country's curve at each of `THEN`'s days: by its maturities' order, from the last day any
/// has a yield of.
fn curves(tenors: &[Tenor]) -> Vec<Series> {
    let last = (tenors.iter())
        .filter_map(|tenor| tenor.yields.last().map(|(at, _)| *at))
        .max()
        .unwrap_or(0);
    (THEN.iter())
        .map(|&(_, back, color)| Series {
            points: (tenors.iter().enumerate())
                .filter_map(|(index, tenor)| Some((index as f64, tenor.on(last - back)?)))
                .collect(),
            color,
            fill: Fill::None,
        })
        .collect()
}

pub struct Economy {
    /// Whether it shows a country's curves, which, and the cell selected of the table.
    curving: bool,
    country: String,
    at: (usize, usize),
    rows: Option<Result<Vec<Row>, String>>,
    asked: Option<Receiver<Vec<Reading>>>,
    /// Whether it asked for new figures, or looked for those kept, and when those shown were
    /// kept, while they're shown.
    sent: bool,
    looked: bool,
    kept: Option<i64>,
    yields: HashMap<String, Yields>,
    asking: Option<(String, Receiver<Yields>)>,
    placed: Placed,
    tabs: TabHits,
    pictures: Pictures,
}

impl Economy {
    pub fn open(saved: &Value) -> Economy {
        Economy {
            curving: saved["view"] == "curves",
            country: saved["country"].as_str().unwrap_or("US").to_owned(),
            at: (0, 0),
            rows: None,
            asked: None,
            sent: false,
            looked: false,
            kept: None,
            yields: HashMap::new(),
            asking: None,
            placed: Placed::default(),
            tabs: TabHits::default(),
            pictures: Pictures::default(),
        }
    }

    /// Shows the figures that came: none is an error.
    pub fn take(&mut self, readings: Vec<Reading>) {
        self.asked = None;
        // Those it has stay, rather than an error in their place.
        if readings.is_empty() && matches!(self.rows, Some(Ok(_))) {
            return;
        }
        self.rows = Some(match readings.is_empty() {
            true => Err("No economy's figures could be had.".into()),
            false => Ok(table(readings)),
        });
        self.kept = None;
    }

    /// Shows a country's yields as they came.
    pub fn take_yields(&mut self, country: &str, tenors: Yields) {
        self.yields.insert(country.to_owned(), tenors);
        self.asking = None;
    }

    fn shown(&self) -> &[Row] {
        match &self.rows {
            Some(Ok(rows)) => rows,
            _ => &[],
        }
    }

    fn selected(&self) -> Option<(&'static str, &'static str)> {
        let (country, _) = self.shown().get(self.at.1)?;
        Some((country, INDICATORS.get(self.at.0)?.key))
    }

    fn step(&mut self, by: isize) {
        let at = (curves::COUNTRIES.iter()).position(|(code, _)| *code == self.country);
        let count = curves::COUNTRIES.len() as isize;
        let next = (at.unwrap_or(0) as isize + by).rem_euclid(count);
        self.country = curves::COUNTRIES[next as usize].0.to_owned();
    }

    fn draw_table(&mut self, frame: &mut Frame, area: Rect, focused: bool) {
        let muted = Style::new().fg(MUTED);
        let rows = self.shown();
        let column = |index: usize| {
            (rows.iter()).filter_map(move |(_, row)| Some(row[index].as_ref()?.value))
        };
        let scales: Vec<Scale> = (0..INDICATORS.len())
            .map(|index| Scale::of(column(index), false))
            .collect();
        let (at, row) = (self.at, &rows[self.at.1]);
        let indicator = &INDICATORS[at.0];
        let (least, most) = scales[at.0].ends();
        let mut said = vec![Span::styled(
            format!("{}, {}: ", indicator.label, indicator.unit),
            muted,
        )];
        match column(at.0).next() {
            // Its source didn't answer: the reason is in the notes.
            None => said.push(Span::styled("none came, r asks again", muted)),
            Some(_) => {
                said.push(Span::styled(format!("{least:.1} "), muted));
                said.extend(legend(scales[at.0]));
                said.push(Span::styled(format!(" {most:.1}"), muted));
            }
        }
        let (flag, name) = library::region(row.0);
        if let Some(reading) = &row.1[at.0] {
            said.push(Span::raw(format!(
                "   {flag} {name}: {:.1} in {}",
                reading.value,
                &fmt_date(reading.at)[..7]
            )));
            if let Some(then) = reading.year_ago {
                said.push(Span::styled(format!(", {then:.1} a year before"), muted));
            }
        }
        let [about, body] =
            Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(area);
        frame.render_widget(Paragraph::new(Line::from(said)), about);

        let across: Vec<String> = INDICATORS.iter().map(|i| i.label.to_owned()).collect();
        let down: Vec<String> = (rows.iter())
            .map(|(country, _)| {
                let (flag, name) = library::region(country);
                // Of one width, so the grid's right-aligning lines them up on the left.
                format!("{flag} {:<14}", name.chars().take(14).collect::<String>())
            })
            .collect();
        let cell = |(column, row): (usize, usize)| match &rows[row].1[column] {
            Some(reading) => (
                format!("{:.1}", reading.value),
                scales[column].style(reading.value),
            ),
            None => ("·".to_owned(), muted),
        };
        let grid = Grid {
            across: &across,
            down: &down,
            at,
            focused,
            names: 18,
            least: 8,
            cell: &cell,
        };
        if let Some(placed) = grid.place(body) {
            grid.draw(frame, placed);
            self.placed = placed;
        }
    }

    fn draw_curves(&mut self, frame: &mut Frame, area: Rect, offline: bool) {
        let muted = Style::new().fg(MUTED);
        let [top, about, body] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Fill(1),
        ])
        .areas(area);
        let titles: Vec<String> = (curves::COUNTRIES.iter())
            .map(|(code, _)| format!("{} {code}", library::region(code).0))
            .collect();
        let active = (curves::COUNTRIES.iter()).position(|(code, _)| *code == self.country);
        let (line, hits) = tab_line(&titles, &[], active.unwrap_or(0), top);
        frame.render_widget(Paragraph::new(line), top);
        self.tabs = hits;
        let tenors = match self.yields.get(&self.country) {
            None if offline => {
                return hint(
                    frame,
                    body,
                    "Offline: it asks for yields once Quantika is online.",
                );
            }
            None => {
                return hint(
                    frame,
                    body,
                    &format!("Asking for {}'s yields…", self.country),
                );
            }
            Some(Err(err)) => return hint(frame, body, err),
            Some(Ok(tenors)) => tenors,
        };
        let series = curves(tenors);
        let mut said = Vec::new();
        for (name, _, color) in THEN {
            said.push(Span::styled("■ ", Style::new().fg(color)));
            said.push(Span::raw(format!("{name}  ")));
        }
        let now_at = |name: &str| {
            let index = tenors.iter().position(|tenor| tenor.name == name)?;
            series[0]
                .points
                .iter()
                .find(|p| p.0 == index as f64)
                .map(|p| p.1)
        };
        if let (Some(two), Some(ten)) = (now_at("2Y"), now_at("10Y")) {
            said.push(Span::styled(
                format!("10Y {ten:.2}% less 2Y {two:.2}%: {:+.2} · ", ten - two),
                muted,
            ));
        }
        let source = (curves::COUNTRIES.iter()).find(|(code, _)| *code == self.country);
        said.push(Span::styled(
            format!("from {}", source.map_or("", |s| s.1)),
            muted,
        ));
        frame.render_widget(Paragraph::new(Line::from(said)), about);
        let label = |value: f64| format!("{value:.2}%");
        // Labels go every few columns, not at the points: a maturity's only near its own.
        let along = |x: f64| match (x - x.round()).abs() <= 0.25 {
            true => (tenors.get(x.round().max(0.0) as usize))
                .map_or(String::new(), |tenor| tenor.name.clone()),
            false => String::new(),
        };
        let lines = Lines {
            title: None,
            series,
            marks: Vec::new(),
            label: &label,
            along: Some(&along),
            slot: 0,
            key: format!("{} {}", self.country, tenors.len()),
        };
        self.pictures.lines(frame, body, lines);
    }
}

/// Readings as they're kept.
fn to_json(readings: &[Reading]) -> Value {
    (readings.iter())
        .map(|r| json!([r.country, r.indicator, r.value, r.at, r.year_ago]))
        .collect()
}

/// Readings as [`to_json`] kept them, of the countries and indicators it knows: none if any
/// doesn't read.
fn from_json(kept: &Value) -> Option<Vec<Reading>> {
    (kept.as_array()?.iter())
        .map(|r| {
            let country = r[0].as_str()?;
            let indicator = r[1].as_str()?;
            Some(Reading {
                country: library::countries().find(|known| *known == country)?,
                indicator: INDICATORS.iter().find(|i| i.key == indicator)?.key,
                value: r[2].as_f64()?,
                at: r[3].as_i64()?,
                year_ago: r[4].as_f64(),
            })
        })
        .collect()
}

impl View for Economy {
    fn key(&self) -> &'static str {
        "economy"
    }

    fn title(&self, _: &Shared) -> String {
        match self.curving {
            true => {
                let (flag, name) = library::region(&self.country);
                format!("Economy, {flag} {name} yields")
            }
            false => "Economy".into(),
        }
    }

    fn actions(&self) -> &'static [Action] {
        match (self.curving, self.shown().is_empty()) {
            (true, _) if !self.yields.contains_key(&self.country) => ASKING,
            (true, _) => CURVES,
            (false, true) => WAITING,
            (false, false) => TABLE,
        }
    }

    /// The arrows go through its table, and Enter charts the figure selected. `v` shows
    /// countries' curves, which `[` and `]` go through, or the table again.
    fn on_key(&mut self, key: KeyEvent, _: &mut Shared) -> Cmd {
        let (columns, rows) = (INDICATORS.len(), self.shown().len());
        let at = &mut self.at;
        match key.code {
            KeyCode::Char('v') => self.curving = !self.curving,
            KeyCode::Char('r') if self.curving => drop(self.yields.remove(&self.country)),
            KeyCode::Char('r') => self.sent = false,
            KeyCode::Char(']') if self.curving => self.step(1),
            KeyCode::Char('[') if self.curving => self.step(-1),
            _ if self.curving => {}
            KeyCode::Left => at.0 = at.0.saturating_sub(1),
            KeyCode::Right => at.0 = (at.0 + 1).min(columns - 1),
            KeyCode::Up => at.1 = at.1.saturating_sub(1),
            KeyCode::Down => at.1 = (at.1 + 1).min(rows.saturating_sub(1)),
            KeyCode::PageUp => at.1 = at.1.saturating_sub(10),
            KeyCode::PageDown => at.1 = (at.1 + 10).min(rows.saturating_sub(1)),
            KeyCode::Enter => {
                if let Some((country, key)) = self.selected() {
                    let symbol = format!("{}:{country}.{key}", economy::VENUE);
                    return Cmd::Chart(symbol, None, true);
                }
            }
            _ => {}
        }
        Cmd::None
    }

    /// A click selects a cell, or a country's tab.
    fn on_mouse(&mut self, mouse: MouseEvent, _: &mut Shared) -> Cmd {
        match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) if self.curving => {
                if let Some(at) = self.tabs.at(mouse.column, mouse.row) {
                    self.country = curves::COUNTRIES[at].0.to_owned();
                }
            }
            MouseEventKind::Down(MouseButton::Left) => {
                if let Some(at) = self.placed.at(mouse) {
                    self.at = at;
                }
            }
            MouseEventKind::ScrollUp => self.at.1 = self.at.1.saturating_sub(3),
            MouseEventKind::ScrollDown => {
                self.at.1 = (self.at.1 + 3).min(self.shown().len().saturating_sub(1));
            }
            _ => {}
        }
        Cmd::None
    }

    fn tend(&mut self, shared: &mut Shared) -> bool {
        let mut changed = false;
        if let Some(asked) = &self.asked {
            match asked.try_recv() {
                Ok(readings) => {
                    if !readings.is_empty() {
                        keep(shared, "economy", to_json(&readings));
                    }
                    self.take(readings);
                    changed = true;
                }
                Err(TryRecvError::Disconnected) => self.asked = None,
                Err(TryRecvError::Empty) => {}
            }
        }
        if let Some((country, asked)) = &self.asking {
            match asked.try_recv() {
                Ok(tenors) => {
                    let country = country.clone();
                    self.take_yields(&country, tenors);
                    changed = true;
                }
                Err(TryRecvError::Disconnected) => self.asking = None,
                Err(TryRecvError::Empty) => {}
            }
        }
        if !self.looked {
            self.looked = true;
            if let Some((at, kept)) = kept(shared, "economy")
                && let Some(readings) = from_json(&kept)
                && self.rows.is_none()
            {
                self.take(readings);
                self.kept = Some(at);
                changed = true;
            }
        }
        if shared.offline {
            return changed;
        }
        let tx = shared.tx.clone();
        if !self.curving && !self.sent && self.asked.is_none() {
            self.sent = true;
            let (send, asked) = mpsc::channel();
            thread::spawn(move || {
                if send.send(economy::readings()).is_ok() {
                    let _ = tx.send(Event::Wake);
                }
            });
            self.asked = Some(asked);
            changed = true;
        } else if self.curving && !self.yields.contains_key(&self.country) && self.asking.is_none()
        {
            let (send, asked) = mpsc::channel();
            let country = self.country.clone();
            let from = now() - 400 * DAY;
            thread::spawn(move || {
                if send.send(curves::yields(&country, from, None)).is_ok() {
                    let _ = tx.send(Event::Wake);
                }
            });
            self.asking = Some((self.country.clone(), asked));
            changed = true;
        }
        changed
    }

    fn saved(&self, _: &Shared) -> Value {
        let view = if self.curving { "curves" } else { "table" };
        json!({"view": view, "country": self.country})
    }

    fn shows(&self, saved: &Value) -> bool {
        (saved["view"] == "curves") == self.curving
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, focused: bool, shared: &mut Shared) {
        (self.placed, self.tabs) = (Placed::default(), TabHits::default());
        if area.height < 4 {
            return;
        }
        if self.curving {
            return self.draw_curves(frame, area, shared.offline);
        }
        match &self.rows {
            None if shared.offline => {
                let said = "Offline: it asks for the economies' figures once Quantika is online.";
                hint(frame, area, said);
            }
            None => hint(
                frame,
                area,
                "Asking the BIS, the OECD and the IMF for every economy's figures…",
            ),
            Some(Err(err)) => hint(frame, area, err),
            Some(Ok(rows)) => {
                self.at.1 = self.at.1.min(rows.len() - 1);
                // How old they are, under them, while they're those kept.
                let area = match self.kept {
                    Some(at) => {
                        let [area, below] =
                            Layout::vertical([Constraint::Fill(1), Constraint::Length(1)])
                                .areas(area);
                        let line = Line::styled(kept_line(at, shared.offline), MUTED);
                        frame.render_widget(Paragraph::new(line), below);
                        area
                    }
                    None => area,
                };
                self.draw_table(frame, area, focused);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_curve_is_each_maturity_s_yield_on_its_day() {
        let tenor = |name: &str, yields: Vec<(Ts, f64)>| Tenor {
            name: name.into(),
            yields,
        };
        let year = 365 * DAY;
        let tenors = [
            tenor("3M", vec![(2 * DAY, 5.0), (year, 4.0)]),
            tenor(
                "10Y",
                vec![(0, 4.0), (year - 40 * DAY, 4.4), (year + DAY, 4.5)],
            ),
        ];
        let series = curves(&tenors);
        let points: Vec<_> = series.iter().map(|s| s.points.clone()).collect();
        assert_eq!(points[0], [(0.0, 4.0), (1.0, 4.5)]);
        assert_eq!(points[1], [(0.0, 5.0), (1.0, 4.4)]);
        assert_eq!(points[2], [(1.0, 4.0)]);
    }
}
