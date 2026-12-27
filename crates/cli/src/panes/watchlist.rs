//! The watchlist: live Yahoo quotes, group by group.

use crossterm::event::{KeyCode, KeyEvent, MouseEvent, MouseEventKind};
use quantika_core::Interval;
use quantika_data::library;
use quantika_data::yahoo::{self, Group, Quote};
use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Cell;
use unicode_width::UnicodeWidthStr;

use super::{Action, Cmd, Flashes, List, Shared, View, hint, right};
use crate::theme::{self, MUTED};
use crate::ui;

/// The rows: each group's title, then its quotes, by their index.
type Lines = Vec<(Group, Option<usize>)>;

fn lines(quotes: &[Quote]) -> Lines {
    let mut lines = Vec::with_capacity(quotes.len() + 10);
    for (at, quote) in quotes.iter().enumerate() {
        let group = yahoo::group(&quote.symbol);
        if lines.last().is_none_or(|&(last, _)| last != group) {
            lines.push((group, None));
        }
        lines.push((group, Some(at)));
    }
    lines
}

/// The least width with room for flags.
const WITH_FLAGS: u16 = 34;

/// The flag of `symbol`'s country, or as much space for one of none.
fn flag(symbol: &str) -> String {
    let icon = library::find(symbol).map(|market| library::region(market.region).0);
    icon.filter(|icon| icon.width() == 2)
        .unwrap_or_else(|| "  ".to_owned())
}

#[derive(Default)]
pub struct Watchlist {
    list: List,
    flashes: Flashes,
}

impl Watchlist {
    /// The quote selected. A title stands for its group's first.
    fn selected(&self, lines: &Lines) -> Option<usize> {
        let at = self.list.selected(lines.len())?;
        lines[at].1.or_else(|| lines.get(at + 1)?.1)
    }

    /// Moves the selection off a title: up to the last quote of the group above when going up,
    /// or else down to its group's first.
    fn off_title(&mut self, lines: &Lines, up: bool) {
        if let Some(at) = self.list.selected(lines.len())
            && lines[at].1.is_none()
        {
            self.list
                .step(if up && at > 0 { -1 } else { 1 }, lines.len());
        }
    }

    fn act(&self, code: KeyCode, go: bool, shared: &Shared) -> Cmd {
        let symbol =
            (self.selected(&lines(&shared.quotes))).map(|at| shared.quotes[at].symbol.clone());
        match (code, symbol) {
            (KeyCode::Enter, Some(symbol)) => Cmd::Chart(symbol, None, go),
            (KeyCode::Char('a'), _) => Cmd::AskWatch,
            (KeyCode::Char('d') | KeyCode::Delete, Some(symbol)) => Cmd::Unwatch(symbol),
            (KeyCode::Char('f'), Some(symbol)) => Cmd::Fetch(symbol, Interval::D1),
            (KeyCode::Char('b'), Some(_)) => Cmd::Order,
            (KeyCode::Char('!'), Some(symbol)) => Cmd::AskAlert(Some(symbol)),
            (KeyCode::Char('r'), _) => Cmd::Refresh,
            (KeyCode::Left | KeyCode::Char('['), _) => Cmd::Timeframe(-1),
            (KeyCode::Right | KeyCode::Char(']'), _) => Cmd::Timeframe(1),
            _ => Cmd::None,
        }
    }
}

impl View for Watchlist {
    fn key(&self) -> &'static str {
        "watchlist"
    }

    fn market(&self, shared: &Shared) -> Option<String> {
        let at = self.selected(&lines(&shared.quotes))?;
        Some(shared.quotes[at].symbol.clone())
    }

    fn actions(&self) -> &'static [Action] {
        use KeyCode::{Char, Enter, Left, Right};
        &[
            ("↵ Chart", Enter),
            ("b Buy or sell", Char('b')),
            ("a Add", Char('a')),
            ("d Remove", Char('d')),
            ("f Fetch", Char('f')),
            ("! Alert", Char('!')),
            ("r Refresh", Char('r')),
            ("→ Longer", Right),
            ("← Shorter", Left),
        ]
    }

    fn on_key(&mut self, key: KeyEvent, shared: &mut Shared) -> Cmd {
        let lines = lines(&shared.quotes);
        if !self.list.on_key(key.code, lines.len()) {
            return self.act(key.code, true, shared);
        }
        let up = matches!(key.code, KeyCode::Up | KeyCode::Char('k') | KeyCode::PageUp);
        self.off_title(&lines, up);
        Cmd::None
    }

    /// A click on a row charts it, on a title its group's first, and the focus stays here.
    fn on_mouse(&mut self, mouse: MouseEvent, shared: &mut Shared) -> Cmd {
        let lines = lines(&shared.quotes);
        let clicked = self.list.on_mouse(mouse, lines.len());
        self.off_title(&lines, mouse.kind == MouseEventKind::ScrollUp);
        match clicked {
            Some(_) => self.act(KeyCode::Enter, false, shared),
            None => Cmd::None,
        }
    }

    fn tend(&mut self, _: &mut Shared) -> bool {
        self.flashes.end()
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, focused: bool, shared: &mut Shared) {
        let muted = Style::new().fg(MUTED);
        let lines = lines(&shared.quotes);
        self.off_title(&lines, false);
        let flags = area.width >= WITH_FLAGS;
        let rows = (lines.iter())
            .map(|&(group, at)| {
                let Some(at) = at else {
                    let (icon, name) = group.title();
                    let bold = Style::new().add_modifier(Modifier::BOLD);
                    let title = Line::from(vec![
                        Span::styled(icon, bold.fg(theme::accent())),
                        Span::styled(format!(" {name}"), bold.fg(MUTED)),
                    ]);
                    return vec![Cell::from(title)];
                };
                let q = &shared.quotes[at];
                let color = ui::direction_color(f64::from(q.direction()));
                let dot = match q.open {
                    true => Span::raw("●"),
                    false => Span::styled("○", muted),
                };
                let price = Span::styled(q.price_text(), self.flashes.style(&q.symbol, q.price));
                let label = match flags {
                    true => format!("{} {}", flag(&q.symbol), q.label),
                    false => q.label.clone(),
                };
                vec![
                    Cell::from(label),
                    right(price),
                    right(Line::styled(q.change_text(), color)),
                    Cell::from(dot),
                ]
            })
            .collect();
        let change = yahoo::TIMEFRAMES[shared.timeframe].0;
        let columns = vec![
            (right(""), Constraint::Min(6), 0),
            (right("price"), Constraint::Length(12), 2),
            (right(change), Constraint::Length(9), 1),
            (right(""), Constraint::Length(1), 3),
        ];
        self.list.draw(frame, area, focused, columns, rows);
        if shared.quotes.is_empty() {
            let text = match shared.offline {
                true => "Yahoo can't be reached. r tries again.",
                false => "Loading quotes…",
            };
            hint(frame, self.list.rows, text);
        }
    }
}
