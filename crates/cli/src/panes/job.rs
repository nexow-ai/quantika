//! A command of quantika-cli's that a pane runs in the background and shows the answer of. It
//! runs as a process of its own, so a project's own strategies work, it can be canceled, and one
//! that crashes takes nothing with it.

use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::thread;
use std::time::Instant;

use quantika_run::project::{self, Running};

use super::Shared;
use crate::app::Event;

/// Dropping it cancels it.
pub struct Job<T> {
    pub started: Instant,
    answer: Receiver<Result<T, String>>,
    running: Running,
}

impl<T: Send + 'static> Job<T> {
    /// Runs quantika-cli with `words` in the project, and `read`s what it prints.
    pub fn start(
        shared: &Shared,
        words: &[&str],
        read: fn(&str) -> Result<T, String>,
    ) -> Result<Job<T>, String> {
        let asked = project::start(&shared.quantika, &shared.root, words)?;
        let running = asked.running();
        let (sender, answer) = channel();
        let tx = shared.tx.clone();
        thread::spawn(move || {
            // Read here too, as it can be long.
            let answer = asked.answer().and_then(|said| read(&said));
            // Nobody waits for one canceled.
            if sender.send(answer).is_ok() {
                let _ = tx.send(Event::Wake);
            }
        });
        Ok(Job {
            started: Instant::now(),
            answer,
            running,
        })
    }

    /// The answer, once it's there.
    pub fn poll(&self) -> Option<Result<T, String>> {
        match self.answer.try_recv() {
            Ok(answer) => Some(answer),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err("it ended without an answer".into())),
        }
    }
}

impl<T> Drop for Job<T> {
    fn drop(&mut self) {
        self.running.cancel();
    }
}
