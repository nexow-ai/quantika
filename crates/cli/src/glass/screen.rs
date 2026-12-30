//! The window the glass screen is in: Quantika desktop, the program that started this one. They
//! talk over this one's input and output, a line of JSON at a time.
//!
//! The window hears `page`, with the page's HTML, whether it fills the screen (`full`) and the
//! folder for what the web engine keeps (`keeps`); `run`, a script for the page; `fill`, to fill the
//! screen or come down from it; `front`, to come before the other windows; and `open`, the project
//! to start this program on again once it has ended.
//! This one hears what the page tells, and from the window itself `filled`, with whether it now
//! fills the screen, and `quit`.

use std::io::{BufRead, BufReader, Read, Write};
use std::sync::mpsc::{self, Receiver, SyncSender, TryRecvError};
use std::thread;

use serde_json::{Value, json};

use crate::app::Event;

pub struct Screen {
    out: Box<dyn Write>,
    told: Receiver<Value>,
    /// Whether the window is closed.
    pub gone: bool,
}

impl Screen {
    /// The window that writes to `input` and reads `out`. What it tells wakes the app with `tx`.
    pub fn new(
        input: impl Read + Send + 'static,
        out: impl Write + 'static,
        tx: SyncSender<Event>,
    ) -> Screen {
        let (tells, told) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(input).lines().map_while(Result::ok) {
                let Ok(said) = serde_json::from_str(&line) else {
                    continue;
                };
                if tells.send(said).is_err() {
                    return;
                }
                let _ = tx.send(Event::Wake);
            }
            drop(tells);
            let _ = tx.send(Event::Wake);
        });
        Screen {
            out: Box::new(out),
            told,
            gone: false,
        }
    }

    /// Tells the window `what`.
    pub fn say(&mut self, what: Value) {
        let said = writeln!(self.out, "{what}").and_then(|()| self.out.flush());
        self.gone |= said.is_err();
    }

    /// Runs `script` in the page.
    pub fn run(&mut self, script: &str) {
        self.say(json!({"run": script}));
    }

    /// What it told since it was last asked, the oldest first.
    pub fn told(&mut self) -> Vec<Value> {
        let mut all = Vec::new();
        loop {
            match self.told.try_recv() {
                Ok(told) => all.push(told),
                Err(TryRecvError::Empty) => return all,
                Err(TryRecvError::Disconnected) => {
                    self.gone = true;
                    return all;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::time::Duration;

    use super::*;

    /// The window's end of what it's told. Not a pipe: a program that another test starts could
    /// hold one open.
    struct Window(mpsc::Sender<Vec<u8>>);

    impl Write for Window {
        fn write(&mut self, said: &[u8]) -> io::Result<usize> {
            let sent = self.0.send(said.to_vec());
            sent.map(|()| said.len()).map_err(io::Error::other)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn the_window_and_the_screen_hear_each_other_until_one_closes() {
        let (window, hears) = mpsc::channel();
        let (tx, woken) = mpsc::sync_channel(8);
        // A line that isn't JSON is no message.
        let tells = "hello\n{\"do\":\"ready\"}\n".as_bytes();
        let mut screen = Screen::new(tells, Window(window), tx);
        let wakes = || woken.recv_timeout(Duration::from_secs(20)).unwrap();

        wakes();
        assert_eq!(screen.told(), [json!({"do": "ready"})]);
        screen.run("glass.set('note', \"a\nb\")");
        let line: Vec<u8> = hears.try_iter().flatten().collect();
        assert!(line.ends_with(b"}\n") && line.iter().filter(|b| **b == b'\n').count() == 1);
        let said: Value = serde_json::from_slice(&line).unwrap();
        assert_eq!(said["run"], "glass.set('note', \"a\nb\")");

        // Closed: it stops telling, and what's said to it is lost.
        wakes();
        assert!(screen.told().is_empty() && screen.gone);
        screen.gone = false;
        drop(hears);
        screen.run("again()");
        assert!(screen.gone);
    }
}
