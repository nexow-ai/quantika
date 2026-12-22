//! The watchlist: live Yahoo quotes.

use crossterm::event::{KeyCode, KeyEvent, MouseEvent};
use quantika_core::Interval;
use quantika_data::yahoo;
use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Cell;

use super::{Action, Cmd, List, Shared, View, hint, right};
use crate::theme::{MUTED, RISE};
use crate::ui;

#[derive(Default)]
pub struct Watchlist {
    list: List,
}

impl Watchlist {
    fn act(&self, code: KeyCode, go: bool, shared: &Shared) -> Cmd {
        let symbol =
            (self.list.selected(shared.quotes.len())).map(|at| shared.quotes[at].symbol.clone());
        match (code, symbol) {
            (KeyCode::Enter, Some(symbol)) => Cmd::Chart(symbol, None, go),
            (KeyCode::Char('a'), _) => Cmd::AskWatch,
            (KeyCode::Char('d') | KeyCode::Delete, Some(symbol)) => Cmd::Unwatch(symbol),
            (KeyCode::Char('f'), Some(symbol)) => Cmd::Fetch(symbol, Interval::D1),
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

    fn actions(&self) -> &'static [Action] {
        use KeyCode::{Char, Enter, Left, Right};
        &[
            ("↵ Chart", Enter),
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
        match self.list.on_key(key.code, shared.quotes.len()) {
            true => Cmd::None,
            false => self.act(key.code, true, shared),
        }
    }

    /// A click on a row charts it, and the focus stays here.
    fn on_mouse(&mut self, mouse: MouseEvent, shared: &mut Shared) -> Cmd {
        match self.list.on_mouse(mouse, shared.quotes.len()) {
            Some(_) => self.act(KeyCode::Enter, false, shared),
            None => Cmd::None,
        }
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, focused: bool, shared: &mut Shared) {
        let muted = Style::new().fg(MUTED);
        let rows = (shared.quotes.iter())
            .map(|q| {
                let color = ui::direction_color(f64::from(q.direction()));
                let dot = match q.open {
                    true => Span::styled("●", Style::new().fg(RISE)),
                    false => Span::styled("○", muted),
                };
                vec![
                    Cell::from(q.label.clone()),
                    right(q.price_text()),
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
