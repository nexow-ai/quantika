//! A command of quantika-cli's that a pane runs in the background and shows the answer of. It
//! runs as a process of its own, so a project's own strategies work, it can be canceled, and one
//! that crashes takes nothing with it.

use std::path::Path;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::thread;
use std::time::Instant;

use quantika_run::project::{self, Running};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Wrap};

use super::Shared;
use crate::app::Event;
use crate::theme::{FALL, MUTED};

/// Dropping it cancels it.
struct Job<T> {
    started: Instant,
    answer: Receiver<Result<T, String>>,
    running: Running,
}

impl<T: Send + 'static> Job<T> {
    /// Runs quantika-cli with `words` in the project, and `read`s what it prints.
    fn start(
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
    fn poll(&self) -> Option<Result<T, String>> {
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

/// A pane's job, while it has one, and else why it has no answer.
pub struct Wait<T> {
    job: Option<Job<T>>,
    /// That it failed or was stopped, and whether it failed.
    said: Option<(String, bool)>,
}

impl<T> Default for Wait<T> {
    fn default() -> Wait<T> {
        Wait {
            job: None,
            said: None,
        }
    }
}

impl<T: Send + 'static> Wait<T> {
    pub fn start(&mut self, shared: &Shared, words: &[&str], read: fn(&str) -> Result<T, String>) {
        *self = match Job::start(shared, words, read) {
            Ok(job) => Wait {
                job: Some(job),
                said: None,
            },
            Err(err) => Wait {
                job: None,
                said: Some((err, true)),
            },
        };
    }

    pub fn is_running(&self) -> bool {
        self.job.is_some()
    }

    pub fn stop(&mut self) {
        self.job = None;
        self.said = Some(("Stopped.".into(), false));
    }

    /// Why there's no answer, once it failed or was stopped.
    pub fn said(&self) -> Option<&str> {
        self.said.as_ref().map(|(why, _)| why.as_str())
    }

    /// The answer, once.
    pub fn poll(&mut self) -> Option<T> {
        let answer = self.job.as_ref()?.poll()?;
        self.job = None;
        answer.map_err(|err| self.said = Some((err, true))).ok()
    }

    /// Says how it's going with `spec`'s `what`, such as `its 25 backtests`, in the project in
    /// `root`.
    pub fn draw(&self, frame: &mut Frame, area: Rect, (spec, what): (&str, &str), root: &Path) {
        let muted = Style::new().fg(MUTED);
        let ran = self.job.as_ref().map(|job| job.started.elapsed().as_secs());
        let mut lines = vec![Line::styled(spec, muted)];
        lines.push(match (ran, &self.said) {
            (Some(ran), _) => Line::raw(format!("Running {what}… {ran} s")),
            (None, Some((said, true))) => Line::styled(said.as_str(), Style::new().fg(FALL)),
            (None, Some((said, false))) => Line::styled(said.as_str(), muted),
            (None, None) => Line::styled(format!("Enter runs {what}."), muted),
        });
        // Long enough to wonder, and one of the project's own.
        let own = |name: &str| project::names(root).iter().any(|own| own == name);
        if ran.is_some_and(|ran| ran >= 5) && spec.split_whitespace().next().is_some_and(own) {
            let text = "The project's strategies take a few minutes to build the first time, \
                        then seconds.";
            lines.push(Line::styled(text, muted));
        }
        frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), area);
    }
}
