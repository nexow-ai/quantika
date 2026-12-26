//! The app's side of the accounts of virtual money: it keeps them up with their markets, and runs
//! the commands on them that come from its terminals.

use std::path::Path;
use std::sync::mpsc;
use std::thread;

use quantika_run::{account, prices};
use serde_json::{Value, json};

use super::{App, Event};
use crate::control;

impl App {
    /// Keeps the accounts up with their markets for as long as the app is open.
    pub fn watch_accounts(&self) {
        let dir = self.shared.accounts.clone();
        thread::spawn(move || prices::tend(&dir, |_, _| true));
    }

    /// Runs the command on the accounts that `request` is, and answers with what it says. It runs
    /// here, on a thread of its own, as the sandbox of a Claude pane can't write them.
    pub(super) fn trade(&self, request: Value, answer: control::Answer) {
        let pid = (request["pid"].as_u64()).and_then(|pid| u32::try_from(pid).ok());
        let Some(pid) = pid.filter(|&pid| control::descends(pid, std::process::id())) else {
            return drop(answer.send(control::failed(control::NOT_MINE)));
        };
        let (dir, tx) = (self.shared.accounts.clone(), self.shared.tx.clone());
        thread::spawn(move || {
            let ask = |what: &str| {
                let (told, yes) = mpsc::channel();
                let question =
                    json!({"verb": "confirm", "question": format!("Type yes to {what}")});
                let quit = || "Quantika has quit".to_owned();
                tx.send(Event::Control(question, told))
                    .map_err(|_| quit())?;
                let said = yes.recv().map_err(|_| quit())?;
                match said["error"].as_str() {
                    Some(control::BUSY) => Ok(false),
                    Some(why) => Err(why.to_owned()),
                    // Whoever gave up waiting for the yes may have asked again.
                    None if !Path::new(&format!("/proc/{pid}")).exists() => {
                        Err("the command was stopped".to_owned())
                    }
                    None => Ok(true),
                }
            };
            let word = |key: &str| request[key].as_str().unwrap_or_default();
            let args: Vec<String> = (request["args"].as_array().into_iter().flatten())
                .filter_map(|arg| arg.as_str().map(str::to_owned))
                .collect();
            let done = account::run(&dir, word("command"), &args, word("who"), &ask);
            let _ = answer.send(match done {
                Ok(text) => json!({"ok": true, "text": text}),
                Err(why) => control::failed(&why),
            });
        });
    }
}
