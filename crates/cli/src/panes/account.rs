//! An OANDA account: its positions, trades and orders, to close or cancel.

use std::thread;

use crossterm::event::{KeyCode, KeyEvent};
use quantika_data::oanda::Env;
use ratatui::Frame;
use ratatui::layout::Rect;
use serde_json::{Value, json};

use super::{Action, Cmd, Shared, View};
use crate::app::Event;
use crate::oanda;

pub struct Account {
    env: Env,
}

impl Account {
    pub fn open(saved: &Value) -> Account {
        let env = saved["env"].as_str().and_then(Env::parse);
        Account {
            env: env.unwrap_or(Env::Practice),
        }
    }
}

impl View for Account {
    fn key(&self) -> &'static str {
        "account"
    }

    fn title(&self, _: &Shared) -> String {
        format!("oanda {}", self.env.name())
    }

    fn actions(&self) -> &'static [Action] {
        use KeyCode::Char;
        match self.env {
            Env::Practice => &[
                ("x Close/cancel", Char('x')),
                ("r Refresh", Char('r')),
                ("m Live account", Char('m')),
            ],
            Env::Live => &[
                ("x Close/cancel", Char('x')),
                ("r Refresh", Char('r')),
                ("m Practice account", Char('m')),
            ],
        }
    }

    fn on_key(&mut self, key: KeyEvent, shared: &mut Shared) -> Cmd {
        if key.code == KeyCode::Char('m') {
            self.env = match self.env {
                Env::Practice => Env::Live,
                Env::Live => Env::Practice,
            };
            return Cmd::None;
        }
        let act = shared.oanda[self.env as usize].on_key(key.code);
        act.map_or(Cmd::None, |act| Cmd::OandaAct(self.env, act))
    }

    fn tend(&mut self, shared: &mut Shared) -> bool {
        let due = shared.oanda[self.env as usize].due();
        if due {
            let (env, tx) = (self.env, shared.tx.clone());
            thread::spawn(move || drop(tx.send(Event::Oanda(env, oanda::fetch(env)))));
        }
        due
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, _: bool, shared: &mut Shared) {
        shared.oanda[self.env as usize].draw(frame, area, self.env);
    }

    fn saved(&self, _: &Shared) -> Value {
        json!({"env": self.env.name()})
    }

    fn shows(&self, saved: &Value) -> bool {
        saved["env"] == self.env.name()
    }
}
