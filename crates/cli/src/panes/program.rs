//! Programs: a shell, or a coding agent, Claude Code or another, which its pane first asks for.

use std::path::Path;

use crossterm::event::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;
use serde_json::{Value, json};

use super::{Cmd, Shared, View};
use crate::claude::AGENTS;
use crate::term::{Kind, SCROLL_HINTS, button_style};
use crate::ui::TabHits;

const MENU_HINTS: &str = "↑↓ choose  Enter, 1-9 or a-c start  Alt+W closes the pane";
/// The keys that start each agent, in order.
const MENU_KEYS: &str = "123456789abc";

/// Every coding agent, as the menu lists them: Claude Code, then the others.
fn agents() -> impl Iterator<Item = Kind> {
    std::iter::once(Kind::Claude).chain(AGENTS.iter().map(Kind::Agent))
}

/// A program that runs, by its number in `Shared::terms`.
pub struct Program {
    pub number: u64,
    kind: Kind,
}

impl Program {
    /// Starts `kind` as `saved` says: Claude with its conversation, a shell in its folder.
    pub fn open(shared: &mut Shared, kind: Kind, saved: &Value) -> Result<Box<dyn View>, String> {
        let dir = saved["cwd"].as_str().map(Path::new);
        let number = match dir.filter(|dir| kind == Kind::Shell && dir.is_dir()) {
            Some(dir) => shared.terms.start_in(dir),
            None => (shared.terms).start(kind, saved["session"].as_str(), saved["prompt"].as_str()),
        }
        .map_err(|err| format!("Can't start {}: {err}", kind.label()))?;
        Ok(Box::new(Program { number, kind }))
    }

    /// The folder it works in now.
    fn dir(&self, shared: &Shared) -> Value {
        let dir = shared.terms.get(self.number).and_then(|term| term.cwd());
        json!(dir.filter(|_| self.kind == Kind::Shell))
    }

    /// What opens another like it.
    fn like(&self) -> Value {
        match self.kind {
            Kind::Agent(agent) => json!({"program": agent.program}),
            Kind::Shell | Kind::Claude => json!({}),
        }
    }
}

impl View for Program {
    fn key(&self) -> &'static str {
        match self.kind {
            Kind::Shell => "terminal",
            Kind::Claude => "claude",
            Kind::Agent(_) => "agent",
        }
    }

    fn title(&self, shared: &Shared) -> String {
        let term = shared.terms.get(self.number);
        term.map_or(self.kind.name(), |term| term.title())
            .to_owned()
    }

    fn hints(&self, shared: &Shared) -> Option<&'static str> {
        let scrolls = (shared.terms.get(self.number)).is_some_and(|term| term.scrolls());
        scrolls.then_some(SCROLL_HINTS)
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, focused: bool, shared: &mut Shared) {
        if let Some(term) = shared.terms.get_mut(self.number) {
            term.draw(frame, area, focused);
        }
    }

    fn on_key(&mut self, key: KeyEvent, shared: &mut Shared) -> Cmd {
        if let Some(term) = shared.terms.get_mut(self.number) {
            term.on_key(key);
        }
        Cmd::None
    }

    fn on_mouse(&mut self, mouse: MouseEvent, shared: &mut Shared) -> Cmd {
        if let Some(term) = shared.terms.get_mut(self.number) {
            match mouse.kind {
                MouseEventKind::ScrollUp => term.wheel(true, mouse.column, mouse.row),
                MouseEventKind::ScrollDown => term.wheel(false, mouse.column, mouse.row),
                MouseEventKind::Down(MouseButton::Left) => {
                    term.click_install(mouse.column, mouse.row);
                }
                _ => {}
            }
        }
        Cmd::None
    }

    fn saved(&self, shared: &Shared) -> Value {
        let mut saved = self.like();
        if let Some(session) = shared.terms.get(self.number).and_then(|t| t.session()) {
            saved["session"] = json!(session);
        }
        saved
    }

    fn copied(&self, shared: &Shared) -> Value {
        let mut saved = self.like();
        saved["cwd"] = self.dir(shared);
        saved
    }

    fn close(&mut self, shared: &mut Shared) -> Value {
        let mut saved = self.saved(shared);
        saved["cwd"] = self.dir(shared);
        shared.terms.close(self.number);
        saved
    }

    /// Never: opening one again starts another.
    fn shows(&self, _: &Value) -> bool {
        false
    }
}

/// Asks which coding agent to run, then the pane runs it.
#[derive(Default)]
pub struct Agents {
    selected: usize,
    /// Where the choices were drawn, for clicks.
    choices: TabHits,
}

impl Agents {
    /// The agent `saved` names, by its program or as a `claude` pane, or the question.
    pub fn open(shared: &mut Shared, saved: &Value) -> Result<Box<dyn View>, String> {
        let named = |agent: &Kind| {
            saved["program"] == agent.name() || *agent == Kind::Claude && saved["pane"] == "claude"
        };
        match agents().find(named) {
            Some(agent) => Program::open(shared, agent, saved),
            None => Ok(Box::new(Agents::default())),
        }
    }

    fn pick(&self, choice: usize) -> Cmd {
        agents().nth(choice).map_or(Cmd::None, Cmd::Run)
    }
}

impl View for Agents {
    fn key(&self) -> &'static str {
        "agent"
    }

    fn hints(&self, _: &Shared) -> Option<&'static str> {
        Some(MENU_HINTS)
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, _: bool, _: &mut Shared) {
        self.choices = draw_menu(frame, area, self.selected);
    }

    fn on_key(&mut self, key: KeyEvent, _: &mut Shared) -> Cmd {
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => self.selected = self.selected.saturating_sub(1),
            KeyCode::Down | KeyCode::Char('j') => {
                self.selected = (self.selected + 1).min(agents().count() - 1);
            }
            KeyCode::Enter => return self.pick(self.selected),
            // ASCII keys, so the byte index is the choice's.
            KeyCode::Char(c) => {
                return MENU_KEYS.find(c).map_or(Cmd::None, |at| self.pick(at));
            }
            _ => {}
        }
        Cmd::None
    }

    fn on_mouse(&mut self, mouse: MouseEvent, _: &mut Shared) -> Cmd {
        let choice = self.choices.at(mouse.column, mouse.row);
        match (mouse.kind, choice) {
            (MouseEventKind::Down(MouseButton::Left), Some(choice)) => self.pick(choice),
            _ => Cmd::None,
        }
    }
}

/// The question, in the middle of where the program will run. Returns where each choice is, for
/// clicks.
fn draw_menu(frame: &mut Frame, area: Rect, selected: usize) -> TabHits {
    let choices: Vec<String> = (MENU_KEYS.chars().zip(agents()))
        .map(|(key, agent)| format!("  {key} {}  ", agent.label()))
        .collect();
    let width = (choices.iter().map(String::len).max().unwrap_or(0) as u16 + 8).min(area.width);
    let height = choices.len() as u16 + 2;
    let x = area.x + (area.width - width) / 2;
    let y = area.y + area.height.saturating_sub(height) / 2;
    let title = Line::styled(
        "Which agent should this pane run?",
        Style::new().fg(Color::Gray),
    );
    frame.render_widget(
        Paragraph::new(title).centered(),
        Rect::new(area.x, y, area.width, 1).intersection(area),
    );
    let mut hits = Vec::new();
    for (index, choice) in choices.iter().enumerate() {
        let row = Rect::new(x, y + 2 + index as u16, width, 1).intersection(area);
        let style = if index == selected {
            button_style()
        } else {
            Style::new().fg(Color::White)
        };
        let text = format!("{choice:<width$}", width = width as usize);
        frame.render_widget(Paragraph::new(text).style(style), row);
        hits.push((index, row));
    }
    TabHits(hits)
}
