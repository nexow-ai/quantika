//! Kwami: its blob, the conversation, and a line to write to it. A project's Kwami panes share
//! one Kwami, which ends with the last of them.

use std::path::Path;
use std::rc::Rc;
use std::time::Instant;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use serde_json::Value;
use unicode_width::UnicodeWidthChar;

use super::pictures::Pictures;
use super::{Action, Cmd, Shared, View};
use crate::blob::Blob;
use crate::kwami::{self, Said};
use crate::modal::LineInput;
use crate::surface::Ticker;
use crate::theme::{self, MUTED, NOTE};

const ACTIONS: &[Action] = &[("↵ Send", KeyCode::Enter), ("Esc Stop", KeyCode::Esc)];

pub struct Kwami {
    brain: Rc<kwami::Kwami>,
    blob: Blob,
    pictures: Pictures,
    input: LineInput,
    /// How many lines it's scrolled up from the newest.
    scroll: usize,
    /// What it suggests asking, which ↑ and ↓ fill in.
    asks: Vec<String>,
    since: Instant,
    /// What wakes the app to draw the blob moving.
    _ticker: Ticker,
}

impl Kwami {
    pub fn open(shared: &mut Shared) -> Kwami {
        let brain = match shared.kwami.upgrade() {
            Some(brain) => brain,
            None => {
                let brain = kwami::Kwami::start(&shared.root, &shared.quantika, shared.tx.clone());
                let brain = Rc::new(brain);
                shared.kwami = Rc::downgrade(&brain);
                brain
            }
        };
        Kwami {
            brain,
            blob: Blob::default(),
            pictures: Pictures::default(),
            input: LineInput::default(),
            scroll: 0,
            asks: try_asking(&shared.root),
            since: Instant::now(),
            _ticker: Ticker::start(&shared.tx),
        }
    }
}

/// Asked of Kwami where the project suggests nothing.
const ASKS: [&str; 3] = [
    "What moved most today across markets, and why?",
    "Backtest sma_cross on QQQ since 2020 and open the run",
    "Open a chart of gold beside a tape of bitcoin",
];

/// Three things to ask: the project's own, under "Try asking:" in its AGENTS.md, then Quantika's.
fn try_asking(root: &Path) -> Vec<String> {
    let rules = std::fs::read_to_string(root.join("AGENTS.md")).unwrap_or_default();
    let mut lines = rules
        .lines()
        .skip_while(|line| line.trim() != "Try asking:")
        .skip(1);
    let own = (lines.by_ref())
        .skip_while(|line| line.trim().is_empty())
        .map_while(|line| line.trim().strip_prefix("- "))
        .map(str::to_owned);
    own.chain(ASKS.map(str::to_owned)).take(3).collect()
}

/// `text` in lines of at most `width` columns, broken between words where it can.
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let (mut line, mut used) = (String::new(), 0);
        for word in paragraph.split_inclusive(' ') {
            let wide: usize = word.chars().map(|c| c.width().unwrap_or(0)).sum();
            if used + wide > width && used > 0 {
                lines.push(std::mem::take(&mut line).trim_end().to_owned());
                used = 0;
            }
            for c in word.chars() {
                let wide = c.width().unwrap_or(0);
                if used + wide > width && used > 0 {
                    lines.push(std::mem::take(&mut line));
                    used = 0;
                }
                line.push(c);
                used += wide;
            }
        }
        lines.push(line.trim_end().to_owned());
    }
    lines
}

/// The conversation as lines `width` wide.
fn lines(said: &[Said], width: usize) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    for said in said {
        let (text, style, gap) = match said {
            Said::You(text) => (format!("› {text}"), Style::new().fg(theme::accent()), true),
            Said::Kwami(text) => (text.trim().to_owned(), Style::new(), false),
            Said::Step(text) => (
                text.clone(),
                Style::new().fg(MUTED).add_modifier(Modifier::ITALIC),
                false,
            ),
            Said::Sources(text) => (format!("Sources: {text}"), Style::new().fg(MUTED), false),
        };
        if gap && !lines.is_empty() {
            lines.push(Line::default());
        }
        lines.extend(
            wrap(&text, width)
                .into_iter()
                .map(|line| Line::styled(line, style)),
        );
    }
    lines
}

impl View for Kwami {
    fn key(&self) -> &'static str {
        "kwami"
    }

    fn actions(&self) -> &'static [Action] {
        ACTIONS
    }

    fn hints(&self, _: &Shared) -> Option<&'static str> {
        Some("↵ send · Esc stops · Ctrl+N new conversation · PgUp/PgDn scroll")
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, focused: bool, _: &mut Shared) {
        let talk = self.brain.talk();
        let tall = (area.height / 3).clamp(3, 14);
        let [top, middle, note, bottom] = Layout::vertical([
            Constraint::Length(tall),
            Constraint::Fill(1),
            Constraint::Length(u16::from(talk.note.is_some())),
            Constraint::Length(1),
        ])
        .areas(area);
        // The blob, centred, about twice as wide in cells as it's tall.
        let blob = top.centered_horizontally(Constraint::Length((tall * 2 + 2).min(top.width)));
        let seconds = self.since.elapsed().as_secs_f64();
        let (mood, level) = (talk.mood, talk.level);
        let colors = [
            theme::pixel(theme::accent()),
            theme::pixel(Color::LightCyan),
            theme::pixel(theme::BRANCH),
        ];
        let state = (0, format!("{seconds}"));
        self.pictures.picture(frame, blob, state, |width, height| {
            Some(
                self.blob
                    .frame(seconds, mood, level, colors, (width, height)),
            )
        });

        let mut said = talk.said.clone();
        said.extend(talk.live.iter().cloned());
        if said.is_empty() {
            let hello = "Ask Kwami about markets, your project or Quantika, or to open and run \
                         things for you. ↑ fills in one of these:";
            said.push(Said::Step(hello.into()));
            said.extend(self.asks.iter().map(|ask| Said::Step(format!("  {ask}"))));
        }
        if talk.busy && !matches!(talk.live.last(), Some(Said::Kwami(_))) {
            said.push(Said::Step("…".into()));
        }
        let width = usize::from(middle.width.max(1));
        let lines = lines(&said, width);
        let room = usize::from(middle.height);
        self.scroll = self.scroll.min(lines.len().saturating_sub(room));
        let end = lines.len() - self.scroll;
        let shown = lines[end.saturating_sub(room)..end].to_vec();
        frame.render_widget(Paragraph::new(shown), middle);
        if let Some(why) = &talk.note {
            let line = Line::styled(why.clone(), Style::new().fg(NOTE));
            frame.render_widget(Paragraph::new(line), note);
        }
        drop(talk);

        let [prompt, input] =
            Layout::horizontal([Constraint::Length(2), Constraint::Fill(1)]).areas(bottom);
        frame.render_widget(Span::styled("› ", Style::new().fg(theme::accent())), prompt);
        if focused {
            self.input.draw(frame, input);
        } else if self.input.text().is_empty() {
            frame.render_widget(
                Span::styled("Write to Kwami", Style::new().fg(MUTED)),
                input,
            );
        } else {
            frame.render_widget(Span::raw(self.input.text().to_owned()), input);
        }
    }

    fn on_key(&mut self, key: KeyEvent, _: &mut Shared) -> Cmd {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Enter => {
                let text = std::mem::take(&mut self.input);
                self.brain.say(text.text(), false);
                self.scroll = 0;
            }
            KeyCode::Esc => self.brain.stop(),
            KeyCode::Char('n') if ctrl => {
                self.brain.forget();
                return Cmd::Say("Kwami starts a new conversation.".into());
            }
            // A suggestion, in place of nothing or another.
            KeyCode::Up | KeyCode::Down
                if !self.asks.is_empty()
                    && (self.input.text().is_empty()
                        || self.asks.iter().any(|ask| ask == self.input.text())) =>
            {
                let len = self.asks.len();
                let shown = self.asks.iter().position(|ask| ask == self.input.text());
                let at = match (key.code, shown) {
                    (KeyCode::Up, None) => 0,
                    (KeyCode::Up, Some(at)) => (at + 1) % len,
                    (_, None) => len - 1,
                    (_, Some(at)) => (at + len - 1) % len,
                };
                self.input = LineInput::new(&self.asks[at]);
            }
            KeyCode::PageUp => self.scroll += 5,
            KeyCode::PageDown => self.scroll = self.scroll.saturating_sub(5),
            _ => {
                self.input.edit_key(key);
            }
        }
        Cmd::None
    }

    /// Draws it again while the blob moves: always, as it breathes.
    fn tend(&mut self, _: &mut Shared) -> bool {
        true
    }

    fn saved(&self, _: &Shared) -> Value {
        serde_json::json!({})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_suggests_the_project_s_own_asks_then_quantika_s() {
        let root = std::env::temp_dir().join(format!("quantika-asks-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        assert_eq!(try_asking(&root), ASKS, "with no AGENTS.md");
        let rules = "# Rules\n\nTry asking:\n\n- Which basket did best?\n- Sweep its weights\n\n## More\n- not this\n";
        std::fs::write(root.join("AGENTS.md"), rules).unwrap();
        assert_eq!(
            try_asking(&root),
            ["Which basket did best?", "Sweep its weights", ASKS[0]]
        );
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn words_wrap_between_them_and_a_long_one_is_broken() {
        assert_eq!(wrap("the quick brown fox", 10), ["the quick", "brown fox"]);
        assert_eq!(wrap("abcdefghijkl", 5), ["abcde", "fghij", "kl"]);
        assert_eq!(wrap("one\n\ntwo", 10), ["one", "", "two"]);
    }
}
