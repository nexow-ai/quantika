//! Headlines: the world's business, a country's, the coins', a symbol's or a search's, the
//! newest first, asked for again every five minutes. Those new since it last asked are marked,
//! and Enter opens one in the browser.

use std::collections::HashSet;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind};
use quantika_core::time::{SECOND, now};
use quantika_data::library;
use quantika_data::news::{self, About, Story};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use serde_json::{Value, json};

use super::pictures::ago;
use super::{Action, Cmd, Shared, View, hint, keep, kept, kept_line};
use crate::app::Event;
use crate::term;
use crate::theme::{self, MUTED};
use crate::ui::{TabHits, tab_line};

/// What it has a tab for: the world's business, countries', and the coins'.
const TOPICS: [&str; 13] = [
    "world", "US", "GB", "EU", "DE", "JP", "CN", "IN", "TW", "AU", "NZ", "CA", "crypto",
];

/// How often it asks again.
const EVERY: Duration = Duration::from_secs(300);

const WAITING: &[Action] = &[
    ("] Next", KeyCode::Char(']')),
    ("/ Search", KeyCode::Char('/')),
];

const SHOWN: &[Action] = &[
    ("↵ Open", KeyCode::Enter),
    ("] Next", KeyCode::Char(']')),
    ("/ Search", KeyCode::Char('/')),
    ("r Refresh", KeyCode::Char('r')),
];

/// What a topic's headlines are of: a tab's, `symbol:` and a symbol, or `search:` and words.
fn about(topic: &str) -> About {
    match topic {
        "world" => About::World,
        "crypto" => About::Search("bitcoin OR ethereum OR crypto when:1d".into()),
        _ => match topic.split_once(':') {
            Some(("symbol", symbol)) => About::Symbol(symbol.into()),
            Some((_, words)) => About::Search(words.into()),
            None => About::Region(topic.into()),
        },
    }
}

/// A topic, in a tab and in the title.
fn named(topic: &str, long: bool) -> String {
    match topic {
        "world" => "World".into(),
        "crypto" => "Crypto".into(),
        _ => match topic.split_once(':') {
            Some((_, what)) => what.into(),
            None => {
                let (flag, name) = library::region(topic);
                format!("{flag} {}", if long { name } else { topic })
            }
        },
    }
}

pub struct News {
    topic: String,
    typing: Option<String>,
    stories: Option<Result<Vec<Story>, String>>,
    asked: Option<Receiver<Result<Vec<Story>, String>>>,
    when: Option<Instant>,
    /// Whether it looked for the stories kept of its topic, and when they're from, while shown.
    looked: bool,
    kept: Option<i64>,
    /// The links new since it last asked of the same topic.
    new: HashSet<String>,
    row: usize,
    top: usize,
    /// Where its stories were drawn, for clicks.
    list: Rect,
    tabs: TabHits,
}

impl News {
    pub fn open(saved: &Value) -> News {
        News {
            topic: saved["topic"].as_str().unwrap_or(TOPICS[0]).to_owned(),
            typing: None,
            stories: None,
            asked: None,
            when: None,
            looked: false,
            kept: None,
            new: HashSet::new(),
            row: 0,
            top: 0,
            list: Rect::default(),
            tabs: TabHits::default(),
        }
    }

    /// Shows the headlines that came, marking those it hadn't of the same topic.
    pub fn take(&mut self, stories: Result<Vec<Story>, String>) {
        // Those it has stay, rather than an error in their place.
        if stories.is_err() && matches!(self.stories, Some(Ok(_))) {
            self.asked = None;
            return;
        }
        if let (Some(Ok(had)), Ok(came)) = (&self.stories, &stories) {
            let had: HashSet<&str> = had.iter().map(|story| story.link.as_str()).collect();
            self.new = (came.iter())
                .filter(|story| !had.contains(story.link.as_str()))
                .map(|story| story.link.clone())
                .collect();
        }
        self.stories = Some(stories);
        (self.asked, self.kept) = (None, None);
    }

    fn topics(&self) -> Vec<String> {
        let mut topics: Vec<String> = TOPICS.map(str::to_owned).to_vec();
        if !topics.contains(&self.topic) {
            topics.push(self.topic.clone());
        }
        topics
    }

    fn show(&mut self, topic: String) {
        if topic != self.topic {
            self.topic = topic;
            (self.stories, self.asked, self.when) = (None, None, None);
            (self.looked, self.kept) = (false, None);
            (self.row, self.top) = (0, 0);
            self.new.clear();
        }
    }

    fn step(&mut self, by: isize) {
        let topics = self.topics();
        let at = topics.iter().position(|topic| *topic == self.topic);
        let next = (at.unwrap_or(0) as isize + by).rem_euclid(topics.len() as isize);
        self.show(topics[next as usize].clone());
    }

    fn shown(&self) -> &[Story] {
        match &self.stories {
            Some(Ok(stories)) => stories,
            _ => &[],
        }
    }

    fn go(&mut self, by: isize) {
        let last = self.shown().len().saturating_sub(1);
        self.row = (self.row as isize + by).clamp(0, last as isize) as usize;
    }

    fn open_selected(&self, shared: &Shared) -> Cmd {
        let Some(story) = self.shown().get(self.row) else {
            return Cmd::None;
        };
        if shared.offline {
            return Cmd::Say("Offline: the story can't be opened.".into());
        }
        match term::open_url(&story.link) {
            Ok(()) => Cmd::Say(format!("Opened {}", story.source)),
            Err(err) => Cmd::Say(format!("Can't open it: {err}")),
        }
    }
}

/// Stories as they're kept.
fn to_json(stories: &[Story]) -> Value {
    (stories.iter())
        .map(|story| json!([story.title, story.link, story.source, story.at]))
        .collect()
}

/// Stories as [`to_json`] kept them: none if any doesn't read.
fn from_json(kept: &Value) -> Option<Vec<Story>> {
    (kept.as_array()?.iter())
        .map(|story| {
            Some(Story {
                title: story[0].as_str()?.to_owned(),
                link: story[1].as_str()?.to_owned(),
                source: story[2].as_str()?.to_owned(),
                at: story[3].as_i64()?,
            })
        })
        .collect()
}

impl View for News {
    fn key(&self) -> &'static str {
        "news"
    }

    fn title(&self, _: &Shared) -> String {
        format!("News, {}", named(&self.topic, true))
    }

    fn actions(&self) -> &'static [Action] {
        match self.shown().is_empty() {
            true => WAITING,
            false => SHOWN,
        }
    }

    fn hints(&self, _: &Shared) -> Option<&'static str> {
        (self.typing.is_some()).then_some("words to search the news for · ↵ search · Esc back")
    }

    /// The arrows go through its stories and Enter opens one; `[` and `]` go through its tabs,
    /// and `/` searches.
    fn on_key(&mut self, key: KeyEvent, shared: &mut Shared) -> Cmd {
        if let Some(text) = &mut self.typing {
            match key.code {
                KeyCode::Enter => {
                    let words = text.trim().to_owned();
                    self.typing = None;
                    if !words.is_empty() {
                        self.show(format!("search:{words}"));
                    }
                }
                KeyCode::Esc => self.typing = None,
                KeyCode::Backspace => drop(text.pop()),
                KeyCode::Char(c) => text.push(c),
                _ => {}
            }
            return Cmd::None;
        }
        match key.code {
            KeyCode::Up => self.go(-1),
            KeyCode::Down => self.go(1),
            KeyCode::PageUp => self.go(-10),
            KeyCode::PageDown => self.go(10),
            KeyCode::Home => self.row = 0,
            KeyCode::End => self.go(isize::MAX / 2),
            KeyCode::Char(']') => self.step(1),
            KeyCode::Char('[') => self.step(-1),
            KeyCode::Char('/') => self.typing = Some(String::new()),
            KeyCode::Char('r') => self.when = None,
            KeyCode::Enter => return self.open_selected(shared),
            _ => {}
        }
        Cmd::None
    }

    /// A click on a tab shows it, and one on a story selects it.
    fn on_mouse(&mut self, mouse: MouseEvent, _: &mut Shared) -> Cmd {
        match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                if let Some(at) = self.tabs.at(mouse.column, mouse.row) {
                    if let Some(topic) = self.topics().get(at) {
                        self.show(topic.clone());
                    }
                } else if (self.list.y..self.list.bottom()).contains(&mouse.row) {
                    self.row = self.top + usize::from(mouse.row - self.list.y);
                    self.go(0);
                }
            }
            MouseEventKind::ScrollUp => self.go(-3),
            MouseEventKind::ScrollDown => self.go(3),
            _ => {}
        }
        Cmd::None
    }

    fn tend(&mut self, shared: &mut Shared) -> bool {
        let mut changed = false;
        if let Some(asked) = &self.asked {
            match asked.try_recv() {
                Ok(stories) => {
                    if let Ok(stories) = &stories {
                        keep(shared, &format!("news+{}", self.topic), to_json(stories));
                    }
                    self.take(stories);
                    changed = true;
                }
                Err(TryRecvError::Disconnected) => self.asked = None,
                Err(TryRecvError::Empty) => {}
            }
        }
        if !self.looked {
            self.looked = true;
            if let Some((at, kept)) = kept(shared, &format!("news+{}", self.topic))
                && let Some(stories) = from_json(&kept)
                && self.stories.is_none()
            {
                (self.stories, self.kept) = (Some(Ok(stories)), Some(at));
                changed = true;
            }
        }
        let stale = self.when.is_none_or(|when| when.elapsed() >= EVERY);
        if self.asked.is_none() && stale && !shared.offline {
            let (send, asked) = mpsc::channel();
            let (about, tx) = (about(&self.topic), shared.tx.clone());
            thread::spawn(move || {
                if send.send(news::headlines(&about)).is_ok() {
                    let _ = tx.send(Event::Wake);
                }
            });
            (self.asked, self.when) = (Some(asked), Some(Instant::now()));
            changed = true;
        }
        changed
    }

    fn saved(&self, _: &Shared) -> Value {
        json!({"topic": self.topic})
    }

    fn shows(&self, saved: &Value) -> bool {
        saved["topic"].as_str().unwrap_or(TOPICS[0]) == self.topic
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, _: bool, shared: &mut Shared) {
        (self.tabs, self.list) = (TabHits::default(), Rect::default());
        if area.height < 3 {
            return;
        }
        let muted = Style::new().fg(MUTED);
        let [top, body] =
            Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(area);
        match &self.typing {
            Some(text) => {
                let line = Line::from(vec![
                    Span::styled("/ ", Style::new().fg(theme::accent())),
                    Span::raw(format!("{text}▏  ")),
                    Span::styled("fed rates, \"bank of japan\", nvidia earnings", muted),
                ]);
                frame.render_widget(Paragraph::new(line), top);
            }
            None => {
                let topics = self.topics();
                let titles: Vec<String> = topics.iter().map(|t| named(t, false)).collect();
                let active = topics.iter().position(|topic| *topic == self.topic);
                let (line, hits) = tab_line(&titles, &[], active.unwrap_or(0), top);
                frame.render_widget(Paragraph::new(line), top);
                self.tabs = hits;
            }
        }
        let stories = match &self.stories {
            None if shared.offline => {
                return hint(
                    frame,
                    body,
                    "Offline: it asks for news once Quantika is online.",
                );
            }
            None => return hint(frame, body, "Asking for the news…"),
            Some(Err(err)) => return hint(frame, body, err),
            Some(Ok(stories)) if stories.is_empty() => return hint(frame, body, "No news."),
            Some(Ok(stories)) => stories,
        };
        // How old they are, under them, while they're those kept.
        let body = match self.kept {
            Some(at) => {
                let [body, below] =
                    Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(body);
                let line = Line::styled(kept_line(at, shared.offline), muted);
                frame.render_widget(Paragraph::new(line), below);
                body
            }
            None => body,
        };
        let visible = usize::from(body.height);
        self.row = self.row.min(stories.len() - 1);
        self.top = self
            .top
            .min(self.row)
            .max((self.row + 1).saturating_sub(visible));
        let today = now();
        let lines: Vec<Line> = (stories.iter().enumerate().skip(self.top).take(visible))
            .map(|(index, story)| {
                let fresh = self.new.contains(&story.link);
                let mark = Span::styled(
                    if fresh { "• " } else { "  " },
                    Style::new().fg(theme::accent()),
                );
                let when = ago(((today - story.at).max(0) / SECOND) as f64);
                let mut title = Style::new();
                if index == self.row {
                    title = title.add_modifier(Modifier::REVERSED);
                }
                Line::from(vec![
                    mark,
                    Span::styled(format!("{when:>7}  "), muted),
                    Span::styled(story.title.clone(), title),
                    Span::styled(format!("  {}", story.source), muted),
                ])
            })
            .collect();
        frame.render_widget(Paragraph::new(lines), body);
        self.list = body;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_topic_is_a_tab_s_a_symbol_s_or_a_search_s() {
        assert_eq!(about("world"), About::World);
        assert_eq!(about("JP"), About::Region("JP".into()));
        assert_eq!(about("symbol:SPY"), About::Symbol("SPY".into()));
        assert_eq!(about("search:fed rates"), About::Search("fed rates".into()));
        assert_eq!(named("JP", true), "🇯🇵 Japan");
        assert_eq!(named("search:fed rates", false), "fed rates");
    }
}
