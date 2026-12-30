//! The app's side of `quantika-cli vpn` and `email`: what an agent or a command has a pane's program do.

use std::sync::mpsc;
use std::thread;

use ratatui::layout::Rect;

use serde_json::{Value, json};

use super::{App, Event};
use crate::control;
use crate::layout::PaneId;
use crate::panes::Companion;
use crate::panes::companion::{Cli, EMAIL, path};
use crate::programs;

/// What an agent that reads the Email pane gets instead: it may show Gmail, or a private key.
pub(super) const PRIVATE: &str = "Only the user sees this pane. quantika-cli email inbox lists the \
                                  mail that agents may read.";

impl App {
    /// Has `cli`'s program do what `request` asks. What only reads runs here, on a thread of its
    /// own, as a Claude pane's sandbox hides the program's folder. The rest opens a pane that asks
    /// the user, and isn't waited for: a yes may take a password, and long.
    pub(super) fn companion(
        &mut self,
        cli: &'static Cli,
        request: &Value,
        answer: control::Answer,
    ) {
        let pid = (request["pid"].as_u64()).and_then(|pid| u32::try_from(pid).ok());
        if !pid.is_some_and(|pid| programs::descends(pid, std::process::id())) {
            return drop(answer.send(control::failed(control::NOT_MINE)));
        }
        let args: Vec<String> = (request["args"].as_array().into_iter().flatten())
            .filter_map(|arg| arg.as_str().map(str::to_owned))
            .collect();
        let said = |said: Result<String, String>| match said {
            Ok(text) => json!({"ok": true, "text": text}),
            Err(why) => control::failed(&why),
        };
        match cli.waits(&args) {
            Err(why) => drop(answer.send(control::failed(&why))),
            Ok(false) => {
                let path = path(&self.shared);
                thread::spawn(move || drop(answer.send(said(cli.read(&args, &path)))));
            }
            Ok(true) if self.modal.is_some() => {
                drop(answer.send(control::failed(control::BUSY)));
            }
            Ok(true) => {
                let (path, tx) = (path(&self.shared), self.shared.tx.clone());
                thread::spawn(move || {
                    if let Err(why) = cli.check(&args, &path) {
                        return drop(answer.send(control::failed(&why)));
                    }
                    let open = json!({"verb": "open", "kind": cli.key, "state": {"ask": args}});
                    let (told, opened) = mpsc::channel();
                    let _ = tx.send(Event::Control(open, told));
                    let opened = opened
                        .recv()
                        .unwrap_or_else(|_| control::failed("Quantika quit"));
                    let _ = answer.send(match opened["ok"] == true {
                        false => opened,
                        true => said(Ok(format!(
                            "Nothing has run yet: a new pane asks the user, and only they say yes \
                             there. Tell them it waits. {}",
                            cli.after
                        ))),
                    });
                });
            }
        }
    }

    /// The areas of the panes on the screen that only the user sees.
    pub(super) fn private(&self) -> Vec<Rect> {
        (self.on_screen().into_iter())
            .filter(|id| self.is_private(*id))
            .map(|id| self.area_of(id))
            .collect()
    }

    pub(super) fn is_private(&self, id: PaneId) -> bool {
        (self.panes.get(&id)).is_some_and(|pane| pane.view.key() == EMAIL.key)
    }

    /// Whether pane `id` asks the user what an agent or a command asked for.
    pub(super) fn asks(&self, id: PaneId) -> bool {
        (self.panes.get(&id))
            .is_some_and(|pane| pane.is::<Companion>().is_some_and(Companion::asks))
    }
}
