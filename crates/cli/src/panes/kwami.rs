//! Kwami: its blob, the conversation, and a line to write to it. A project's Kwami panes share
//! one Kwami, which ends with the last of them.

use std::path::Path;
use std::rc::Rc;
use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Margin, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Paragraph};
use serde_json::Value;
use unicode_width::UnicodeWidthChar;

use super::pictures::Pictures;
use super::{Action, Cmd, Shared, View};
use crate::blob::{Blob, Mood};
use crate::kwami::{self, Said};
use crate::media;
use crate::modal::LineInput;
use crate::surface::Ticker;
use crate::theme::{self, MUTED, NOTE, RISE};

/// Kwami's pink, of its blob.
const PINK: Color = Color::Rgb(0xFF, 0x00, 0x66);
/// How often the blob is drawn: about 15 times a second.
const FRAME: Duration = Duration::from_millis(66);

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
            _ticker: Ticker::every(&shared.tx, FRAME),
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

/// The conversation as lines `width` wide: what each says, under their name.
fn lines(said: &[Said], width: usize) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    let mut last = None;
    for said in said {
        let you = matches!(said, Said::You(_));
        if last != Some(you) {
            if !lines.is_empty() {
                lines.push(Line::default());
            }
            let (name, color) = match you {
                true => ("You", theme::accent()),
                false => ("Kwami", PINK),
            };
            lines.push(Line::styled(
                name,
                Style::new().fg(color).add_modifier(Modifier::BOLD),
            ));
            last = Some(you);
        }
        let (text, style) = match said {
            Said::You(text) | Said::Kwami(text) => (text.trim().to_owned(), Style::new()),
            Said::Step(text) => (
                text.clone(),
                Style::new().fg(MUTED).add_modifier(Modifier::ITALIC),
            ),
            Said::Sources(text) => (format!("Sources: {text}"), Style::new().fg(MUTED)),
        };
        let wrapped = wrap(&text, width.saturating_sub(2).max(1));
        lines.extend(
            wrapped
                .into_iter()
                .map(|line| Line::styled(format!("  {line}"), style)),
        );
    }
    lines
}

/// What the pane says before anything's been said: what to ask, and how.
fn welcome(asks: &[String], width: usize) -> Vec<Line<'static>> {
    let muted = Style::new().fg(MUTED);
    let about = "Ask Kwami about markets, your project or Quantika, or to open and run things for \
                 you. Alt+K talks to it.";
    let mut lines = vec![Line::styled(
        "Kwami",
        Style::new().fg(PINK).add_modifier(Modifier::BOLD),
    )];
    lines.extend(wrap(about, width).into_iter().map(Line::raw));
    lines.push(Line::default());
    lines.push(Line::styled("↑ fills in one of these:", muted));
    for ask in asks {
        let wrapped = wrap(ask, width.saturating_sub(4).max(1));
        lines.extend(wrapped.into_iter().enumerate().map(|(at, line)| {
            let mark = if at == 0 { "  › " } else { "    " };
            Line::from(vec![
                Span::styled(mark, Style::new().fg(theme::accent())),
                Span::styled(line, muted),
            ])
        }));
    }
    lines
}

/// The middle of `area` that's as many pixels wide as tall.
fn square(area: Rect) -> Rect {
    let (cell_width, cell_height) = media::cell_size();
    let (cell_width, cell_height) = (u32::from(cell_width.max(1)), u32::from(cell_height.max(1)));
    let side = (u32::from(area.width) * cell_width).min(u32::from(area.height) * cell_height);
    let cells = |pixels: u32| u16::try_from(pixels).unwrap_or(u16::MAX);
    area.centered_horizontally(Constraint::Length(cells(side / cell_width)))
        .centered_vertically(Constraint::Length(cells(side / cell_height)))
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
        // Wide, the blob stands beside the conversation; narrow, over it.
        let (stage, chat) = match area.width >= 90 {
            true => {
                let [stage, _, chat] = Layout::horizontal([
                    Constraint::Length((area.width * 2 / 5).min(72)),
                    Constraint::Length(2),
                    Constraint::Fill(1),
                ])
                .areas(area);
                (stage, chat)
            }
            false => {
                let tall = (area.height * 2 / 5).clamp(4, 18);
                let [stage, chat] =
                    Layout::vertical([Constraint::Length(tall), Constraint::Fill(1)]).areas(area);
                (stage, chat)
            }
        };
        // The blob, with what it's doing just under it.
        let blob = square(Rect {
            height: stage.height.saturating_sub(1),
            ..stage
        });
        let status = Rect {
            y: blob.bottom(),
            height: 1.min(stage.height),
            ..stage
        };
        let seconds = self.since.elapsed().as_secs_f64();
        let (mood, level) = (talk.mood, talk.level);
        // Idle, it's drawn about half as often: it hardly moves.
        let every = if mood == Mood::Idle && !talk.busy {
            8.0
        } else {
            15.0
        };
        let state = (0, format!("{}", (seconds * every).floor()));
        self.pictures.picture(frame, blob, state, |width, height| {
            Some(self.blob.frame(seconds, mood, level, (width, height)))
        });
        let (doing, color) = match mood {
            _ if talk.listening => ("Listening · Alt+K stops", RISE),
            Mood::Speaking => ("Speaking · Alt+K cuts in", PINK),
            Mood::Thinking => ("Thinking…", theme::accent()),
            _ if talk.busy => ("Working…", theme::accent()),
            _ => ("Alt+K to talk", MUTED),
        };
        frame.render_widget(
            Line::styled(doing, Style::new().fg(color)).centered(),
            status,
        );

        let mut said = talk.said.clone();
        said.extend(talk.live.iter().cloned());
        let waiting = talk.busy && !matches!(talk.live.last(), Some(Said::Kwami(_)));
        let note = talk.note.clone();
        drop(talk);
        // The conversation on a card, over glass in the Quantika window, with where to write
        // at its foot.
        theme::panel(chat);
        let edge = Style::new().fg(if focused { theme::accent() } else { MUTED });
        let card = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(edge);
        let inner = card.inner(chat).inner(Margin::new(1, 0));
        frame.render_widget(card, chat);
        let [log, note_row, rule, input] = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Length(u16::from(note.is_some())),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .areas(inner);
        if chat.width > 2 && rule.height > 0 {
            let line = format!("├{}┤", "─".repeat(usize::from(chat.width - 2)));
            let across = Rect {
                x: chat.x,
                width: chat.width,
                ..rule
            };
            frame.render_widget(Span::styled(line, edge), across);
        }
        let width = usize::from(log.width.max(1));
        let room = usize::from(log.height);
        let shown = match said.is_empty() {
            // Before anything's said, what to ask, in the middle.
            true => {
                let lines = welcome(&self.asks, width);
                let above = room.saturating_sub(lines.len()) / 2;
                let mut shown = vec![Line::default(); above];
                shown.extend(lines);
                shown
            }
            // The newest just over where it's written.
            false => {
                let mut lines = lines(&said, width);
                if waiting {
                    lines.push(Line::styled("  …", Style::new().fg(MUTED)));
                }
                self.scroll = self.scroll.min(lines.len().saturating_sub(room));
                let end = lines.len() - self.scroll;
                let lines = &lines[end.saturating_sub(room)..end];
                let mut shown = vec![Line::default(); room.saturating_sub(lines.len())];
                shown.extend_from_slice(lines);
                shown
            }
        };
        frame.render_widget(Paragraph::new(shown), log);
        if let Some(why) = note {
            frame.render_widget(Line::styled(why, Style::new().fg(NOTE)), note_row);
        }

        let [prompt, text] =
            Layout::horizontal([Constraint::Length(2), Constraint::Fill(1)]).areas(input);
        frame.render_widget(Span::styled("› ", Style::new().fg(theme::accent())), prompt);
        if focused {
            self.input.draw(frame, text);
        } else {
            frame.render_widget(Span::raw(self.input.text().to_owned()), text);
        }
        if self.input.text().is_empty() {
            let hint = Span::styled(
                "Write to Kwami, or press Alt+K to talk",
                Style::new().fg(MUTED),
            );
            frame.render_widget(hint, text);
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
