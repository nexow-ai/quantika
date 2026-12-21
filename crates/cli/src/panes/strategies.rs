//! Quantika's strategies and the project's own, to backtest.

use crossterm::event::{KeyCode, KeyEvent, MouseEvent};
use quantika_run::project::{self, Info};
use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::widgets::Cell;

use super::{Action, Cmd, List, Shared, View, muted};

#[derive(Default)]
pub struct Strategies {
    list: List,
    shown: Vec<Info>,
    /// Whether the project's were built, for their parameters, since this opened.
    built: bool,
}

impl Strategies {
    fn act(&self) -> Cmd {
        (self.list.selected(self.shown.len()))
            .map_or(Cmd::None, |at| Cmd::AskStrategy(self.shown[at].name))
    }
}

impl View for Strategies {
    fn key(&self) -> &'static str {
        "strategies"
    }

    fn actions(&self) -> &'static [Action] {
        &[
            ("↵ Backtest", KeyCode::Enter),
            ("r Rebuild", KeyCode::Char('r')),
        ]
    }

    fn on_key(&mut self, key: KeyEvent, _: &mut Shared) -> Cmd {
        match key.code {
            code if self.list.on_key(code, self.shown.len()) => {}
            KeyCode::Enter => return self.act(),
            KeyCode::Char('r') => return Cmd::BuildStrategies,
            _ => {}
        }
        Cmd::None
    }

    /// A click selects a strategy, and a click on the one selected backtests it.
    fn on_mouse(&mut self, mouse: MouseEvent, _: &mut Shared) -> Cmd {
        match self.list.on_mouse(mouse, self.shown.len()) {
            Some(true) => self.act(),
            _ => Cmd::None,
        }
    }

    /// Reads the project's strategies again, as files come and go, and builds them once.
    fn tend(&mut self, shared: &mut Shared) -> bool {
        if !std::mem::replace(&mut self.built, true) {
            shared.build_strategies();
        }
        let now = shared.all_strategies();
        let changed = now != self.shown;
        self.shown = now;
        changed
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, focused: bool, shared: &mut Shared) {
        if self.shown.is_empty() {
            self.shown = shared.all_strategies();
        }
        let own = project::names(&shared.root);
        let rows = (self.shown.iter())
            .map(|info| {
                let params: Vec<String> = (info.params.iter())
                    .map(|(name, default)| format!("{name}={default}"))
                    .collect();
                let whose = match own.iter().any(|name| name == info.name) {
                    true => "yours",
                    false => "",
                };
                vec![
                    Cell::from(info.name),
                    muted(whose),
                    Cell::from(info.about),
                    muted(params.join(" ")),
                ]
            })
            .collect();
        let columns = vec![
            (Cell::from("strategy"), Constraint::Length(14), 0),
            (Cell::from(""), Constraint::Length(5), 3),
            (Cell::from(""), Constraint::Fill(2), 1),
            (Cell::from("parameters"), Constraint::Fill(1), 2),
        ];
        self.list.draw(frame, area, focused, columns, rows);
    }
}
