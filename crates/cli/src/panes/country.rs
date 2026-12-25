//! A country on one page: its travel warning, the deaths of the last 90 days, its markets,
//! figures and yields, this week's releases, the odds of what's asked of it, its headlines and
//! what it trades, each part as it comes. Enter charts a line's market or opens its story, `o`
//! opens its source, `n` shows the country's news, and `]` and `[` go to the next country and
//! back.

use std::collections::HashMap;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::thread;

use crossterm::event::{KeyCode, KeyEvent, MouseEvent};
use quantika_data::library;
use quantika_run::country::{self, Part};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Cell, Paragraph};
use serde_json::{Value, json};

use super::{Action, Cmd, List, Shared, View, keep, kept, kept_line, muted};
use crate::app::Event;
use crate::theme::{self, MUTED};

const KEYS: &[Action] = &[
    ("↵ Chart", KeyCode::Enter),
    ("o Source", KeyCode::Char('o')),
    ("n News", KeyCode::Char('n')),
    ("] Next", KeyCode::Char(']')),
    ("[ Back", KeyCode::Char('[')),
    ("r Refresh", KeyCode::Char('r')),
];

/// A part of a country's page as it came: which country's, and its rows or why it has none.
type Came = (String, Part, Result<Vec<Value>, String>);

/// A line of the page.
struct Shown {
    text: String,
    /// The country's name, a part's title, a row of it, or what's said where it has none.
    kind: Kind,
    symbol: String,
    link: String,
}

#[derive(PartialEq)]
enum Kind {
    /// The country's own, first.
    Name,
    Title,
    Row,
    Note,
}

pub struct Page {
    code: String,
    parts: HashMap<Part, Result<Vec<Value>, String>>,
    asked: Option<Receiver<Came>>,
    /// Whether it asked for the parts, or looked for those kept, and when those shown were
    /// kept, while any is.
    sent: bool,
    looked: bool,
    kept: Option<i64>,
    list: List,
}

impl Page {
    pub fn open(saved: &Value) -> Page {
        let code = saved["code"].as_str().unwrap_or("US").to_uppercase();
        Page {
            // One it doesn't know is the first it does.
            code: match country::name(&code) {
                Some(_) => code,
                None => country::codes()[0].to_owned(),
            },
            parts: HashMap::new(),
            asked: None,
            sent: false,
            looked: false,
            kept: None,
            list: List::default(),
        }
    }

    /// Goes to the country `by` after this one, by [`country::codes`]' order.
    fn step(&mut self, by: isize) {
        let codes = country::codes();
        let at = codes
            .iter()
            .position(|code| *code == self.code)
            .unwrap_or(0);
        let next = (at as isize + by).rem_euclid(codes.len() as isize) as usize;
        self.code = codes[next].to_owned();
        self.parts.clear();
        (self.sent, self.looked, self.kept, self.asked) = (false, false, None, None);
        self.list.state.select(Some(0));
    }

    /// Shows a part that came: an error never takes the place of rows it has.
    fn take(&mut self, part: Part, rows: Result<Vec<Value>, String>) {
        if rows.is_err() && matches!(self.parts.get(&part), Some(Ok(_))) {
            return;
        }
        self.parts.insert(part, rows);
    }

    /// What's kept of it: each part's rows that came, by the part's key.
    fn to_json(&self) -> Value {
        let parts = (self.parts.iter())
            .filter_map(|(part, rows)| Some((part.key().to_owned(), json!(rows.as_ref().ok()?))));
        Value::Object(parts.collect())
    }

    fn name(&self) -> String {
        country::name(&self.code).unwrap_or_else(|| self.code.clone())
    }

    /// The page, line by line: each part's title, then its rows, or what it has instead.
    fn lines(&self, offline: bool) -> Vec<Shown> {
        let note = |text: &str| Shown {
            text: text.to_owned(),
            kind: Kind::Note,
            symbol: String::new(),
            link: String::new(),
        };
        let mut lines = vec![Shown {
            kind: Kind::Name,
            ..note(&self.name())
        }];
        for part in Part::ALL {
            lines.push(Shown {
                kind: Kind::Title,
                ..note(part.title())
            });
            match self.parts.get(&part) {
                None if offline => lines.push(note("Offline: it asks once Quantika is online.")),
                None => lines.push(note("Asking…")),
                Some(Err(err)) => lines.push(note(&format!("Couldn't be had: {err}"))),
                Some(Ok(rows)) if rows.is_empty() => lines.push(note(part.none())),
                Some(Ok(rows)) => lines.extend(rows.iter().map(|row| {
                    let text = |key: &str| row[key].as_str().unwrap_or_default().to_owned();
                    Shown {
                        text: text("text"),
                        kind: Kind::Row,
                        symbol: text("symbol"),
                        link: text("link"),
                    }
                })),
            }
        }
        lines
    }

    fn selected(&self, offline: bool) -> Option<Shown> {
        let mut lines = self.lines(offline);
        let at = self.list.selected(lines.len())?;
        Some(lines.swap_remove(at))
    }

    /// Charts the line selected, or where nothing charts it, opens its story.
    fn chart(&self, offline: bool) -> Cmd {
        match self.selected(offline) {
            Some(line) if !line.symbol.is_empty() => Cmd::Chart(line.symbol, None, true),
            Some(line) if !line.link.is_empty() => self.source(offline),
            _ => Cmd::Say("Nothing charts that line, and it has no source.".into()),
        }
    }

    /// The page the line selected is from, in a browser pane.
    fn source(&self, offline: bool) -> Cmd {
        match self.selected(offline) {
            Some(_) if offline => Cmd::Say("Offline: its source can't be opened.".into()),
            Some(line) if !line.link.is_empty() => {
                Cmd::Show(json!({"pane": "browser", "url": line.link}))
            }
            _ => Cmd::Say("That line has no source.".into()),
        }
    }

    /// The country's headlines in a News pane: its business's, where the library knows it.
    fn news(&self) -> Cmd {
        let topic = match library::countries().any(|known| known == self.code) {
            true => self.code.clone(),
            false => {
                let name = self.name();
                // Its flag off its name.
                let name = name.split_once(' ').map_or(name.as_str(), |(_, name)| name);
                format!("search:\"{name}\"")
            }
        };
        Cmd::Show(json!({"pane": "news", "topic": topic}))
    }
}

impl View for Page {
    fn key(&self) -> &'static str {
        "country"
    }

    fn title(&self, _: &Shared) -> String {
        format!("Country, {}", self.name())
    }

    fn actions(&self) -> &'static [Action] {
        KEYS
    }

    fn on_key(&mut self, key: KeyEvent, shared: &mut Shared) -> Cmd {
        let len = self.lines(shared.offline).len();
        if self.list.on_key(key.code, len) {
            return Cmd::None;
        }
        match key.code {
            KeyCode::Enter => return self.chart(shared.offline),
            KeyCode::Char('o') => return self.source(shared.offline),
            KeyCode::Char('n') => return self.news(),
            KeyCode::Char(']') => self.step(1),
            KeyCode::Char('[') => self.step(-1),
            KeyCode::Char('r') => {
                self.sent = false;
                return Cmd::Say(format!("Asking for {} again…", self.name()));
            }
            _ => {}
        }
        Cmd::None
    }

    /// A click selects a line, and one on the line selected charts it.
    fn on_mouse(&mut self, mouse: MouseEvent, shared: &mut Shared) -> Cmd {
        let len = self.lines(shared.offline).len();
        match self.list.on_mouse(mouse, len) {
            Some(true) => self.chart(shared.offline),
            _ => Cmd::None,
        }
    }

    fn tend(&mut self, shared: &mut Shared) -> bool {
        let mut changed = false;
        while let Some(asked) = &self.asked {
            match asked.try_recv() {
                Ok((code, part, rows)) if code == self.code => {
                    // Kept only when it says something new: else what's kept would seem newer
                    // than it is.
                    let new = rows.is_ok() && self.parts.get(&part) != Some(&rows);
                    self.take(part, rows);
                    if new {
                        keep(shared, &format!("country+{code}"), self.to_json());
                    }
                    changed = true;
                }
                Ok(_) => {}
                Err(TryRecvError::Disconnected) => self.asked = None,
                Err(TryRecvError::Empty) => break,
            }
        }
        if !self.looked {
            self.looked = true;
            if let Some((at, kept)) = kept(shared, &format!("country+{}", self.code)) {
                for part in Part::ALL {
                    if let Some(rows) = kept[part.key()].as_array() {
                        self.parts.entry(part).or_insert(Ok(rows.clone()));
                    }
                }
                self.kept = Some(at);
                changed = true;
            }
        }
        if shared.offline || self.sent {
            return changed;
        }
        self.sent = true;
        let (send, asked) = channel();
        for part in Part::ALL {
            let (send, tx, code) = (send.clone(), shared.tx.clone(), self.code.clone());
            thread::spawn(move || {
                let rows = country::part(&code, part);
                if send.send((code, part, rows)).is_ok() {
                    let _ = tx.send(Event::Wake);
                }
            });
        }
        self.asked = Some(asked);
        true
    }

    fn saved(&self, _: &Shared) -> Value {
        json!({"code": self.code})
    }

    fn shows(&self, saved: &Value) -> bool {
        saved["code"]
            .as_str()
            .is_some_and(|code| code.eq_ignore_ascii_case(&self.code))
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, focused: bool, shared: &mut Shared) {
        // How old what's shown is, under it, while what's kept is shown.
        let area = match self.kept {
            Some(at) if self.asked.is_some() || shared.offline => {
                let [area, below] =
                    Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(area);
                let line = Line::styled(kept_line(at, shared.offline), MUTED);
                frame.render_widget(Paragraph::new(line), below);
                area
            }
            _ => area,
        };
        let title = Style::new()
            .fg(theme::accent())
            .add_modifier(Modifier::BOLD);
        let rows = (self.lines(shared.offline).into_iter())
            .map(|line| {
                let cell = match line.kind {
                    Kind::Name => {
                        Cell::from(line.text).style(title.add_modifier(Modifier::UNDERLINED))
                    }
                    Kind::Title => Cell::from(line.text).style(title),
                    Kind::Note => muted(format!("  {}", line.text)),
                    Kind::Row => Cell::from(format!("  {}", line.text)),
                };
                vec![cell]
            })
            .collect();
        let columns = vec![(Cell::from(""), Constraint::Min(16), 0)];
        self.list.draw(frame, area, focused, columns, rows);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_shows_each_part_as_it_comes_and_charts_or_opens_its_lines() {
        let mut page = Page::open(&json!({"code": "br"}));
        assert_eq!(page.code, "BR");
        assert_eq!(page.lines(false)[0].text, "🇧🇷 Brazil");
        assert_eq!(page.lines(false)[2].text, "Asking…");
        let row = json!({"text": "KC=F     coffee", "symbol": "KC=F"});
        page.take(Part::Trade, Ok(vec![row]));
        page.take(Part::Warning, Ok(Vec::new()));
        let story = json!({"text": "Reuters · Brazil cuts", "link": "https://example.com/br"});
        page.take(Part::Headlines, Ok(vec![story]));
        page.take(Part::Headlines, Err("offline".into()));
        let lines = page.lines(false);
        assert_eq!(lines[2].text, "No travel warning.");
        let at = |text: &str| lines.iter().position(|line| line.text.starts_with(text));
        page.list.state.select(at("KC=F"));
        assert!(matches!(page.chart(false), Cmd::Chart(symbol, None, true) if symbol == "KC=F"));
        page.list.state.select(at("Reuters"));
        let opened = json!({"pane": "browser", "url": "https://example.com/br"});
        assert!(
            matches!(page.chart(false), Cmd::Show(shown) if shown == opened),
            "kept"
        );
        assert!(matches!(page.source(true), Cmd::Say(_)), "not offline");
        page.list.state.select(Some(0));
        assert!(
            matches!(page.chart(false), Cmd::Say(_)),
            "a title charts nothing"
        );
    }

    #[test]
    fn it_goes_from_country_to_country_and_names_their_news() {
        let mut page = Page::open(&json!({"code": "XX"}));
        assert_eq!(page.code, "US", "one it doesn't know");
        page.take(Part::Trade, Ok(Vec::new()));
        page.step(-1);
        assert!(page.parts.is_empty(), "the next asks for its own");
        page.step(1);
        assert_eq!(page.code, "US");
        assert!(matches!(page.news(), Cmd::Show(news) if news["topic"] == "US"));
        page.code = "TD".into();
        assert!(matches!(page.news(), Cmd::Show(news) if news["topic"] == "search:\"Chad\""));
        assert!(page.shows(&json!({"pane": "country", "code": "td"})));
    }
}
