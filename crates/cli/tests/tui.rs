//! The terminal app end to end: the real `quantika-cli` in a pseudo-terminal, driven by the bytes
//! a terminal sends for keys and the mouse, and read off the screen it draws. Each test has a
//! home, settings, a catalog and a project of its own, and finds stand-ins for `curl` and
//! `claude` first on its `PATH`, so nothing here needs the network or the user's own files.
//!
//! Tests wait for what they expect to see rather than sleep, and fail with the screen as it was.

mod common;

use std::fs;
use std::io::{Read, Write};
use std::num::NonZeroU16;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use common::seed;
use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};
use quantika_core::time::{DAY, SECOND, now};
use serde_json::{Value, json};

/// How long to wait for the screen to show something: far longer than it takes, as a busy CI
/// runner is slow, and only a failing test waits it out.
const PATIENCE: Duration = Duration::from_secs(20);

const ENTER: &str = "\r";
const DOWN: &str = "\x1b[B";
const F1: &str = "\x1bOP";
const CTRL_Q: &str = "\x11";
const SHIFT_RIGHT: &str = "\x1b[1;2C";
const ALT_RIGHT: &str = "\x1b[1;3C";

/// Alt and a character: `alt('T')` is Alt+Shift+T.
fn alt(c: char) -> String {
    format!("\x1b{c}")
}

/// Answers as Yahoo does, from the files next to it, notes every URL asked for, and is offline to
/// any other.
const CURL: &str = r#"#!/bin/sh
here=$(dirname "$0")
for url; do :; done
echo "$url" >> "$here/asked"
case "$url" in
  *finance.yahoo.com/v7/finance/spark*) cat "$here/spark.json" ;;
  *finance.yahoo.com/v8/finance/chart/*) cat "$here/chart.json" ;;
  *) echo "curl: (6) Could not resolve host" >&2; exit 6 ;;
esac
"#;

/// Says what it was started with, keeps the conversation where Claude Code does, and stays open.
const CLAUDE: &str = r#"#!/bin/sh
while [ $# -gt 0 ]; do
  case "$1" in
    --session-id|--resume)
      folder="$HOME/.claude/projects/$(printf %s "$PWD" | sed 's/[^a-zA-Z0-9]/-/g')"
      mkdir -p "$folder" && echo "{}" >> "$folder/$2.jsonl"
      echo "claude$1 $2" ;;
  esac
  shift
done
exec cat
"#;

/// A test's own machine: everything the app reads and writes, removed when the test ends.
struct Desk(PathBuf);

impl Drop for Desk {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl Desk {
    /// With a seeded catalog and an empty project called `tides`.
    fn new(name: &str) -> Desk {
        let dir = std::env::temp_dir().join(format!("quantika-tui-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        for folder in ["bin", "home", "config", "tides"] {
            fs::create_dir_all(dir.join(folder)).unwrap();
        }
        let desk = Desk(dir.canonicalize().unwrap());
        for (program, script) in [("curl", CURL), ("claude", CLAUDE)] {
            let path = desk.bin().join(program);
            fs::write(&path, script).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        }
        fs::write(desk.bin().join("spark.json"), spark().to_string()).unwrap();
        fs::write(desk.bin().join("chart.json"), chart().to_string()).unwrap();
        seed(&desk.data());
        desk
    }

    fn bin(&self) -> PathBuf {
        self.0.join("bin")
    }

    fn data(&self) -> PathBuf {
        self.0.join("data")
    }

    fn project(&self) -> PathBuf {
        self.0.join("tides")
    }

    /// The URLs asked of `curl` so far.
    fn asked(&self) -> String {
        fs::read_to_string(self.bin().join("asked")).unwrap_or_default()
    }

    /// The app in the project, on a screen of 160 columns by 40 rows.
    fn open(&self) -> Tui {
        Tui::open(self, 160, 40)
    }
}

/// Yahoo's quotes: the S&P 500 up and Bitcoin down.
fn spark() -> Value {
    let quote = |symbol: &str, price: f64, change: f64| {
        json!({"symbol": symbol, "response": [{
            "meta": {"regularMarketPrice": price, "regularMarketChangePercent": change, "priceHint": 2},
            "timestamp": [], "indicators": {"quote": [{"close": []}]},
        }]})
    };
    json!({"spark": {"result": [quote("^GSPC", 6912.4, 0.41), quote("BTC-USD", 46861.02, -1.72)]}})
}

/// Yahoo's history of whatever is asked: 200 days up to yesterday, closing a dollar higher each
/// day, the last at 299.
fn chart() -> Value {
    let today = now() - now().rem_euclid(DAY);
    let times: Vec<i64> = (0..200)
        .map(|day| (today - (200 - day) * DAY) / SECOND)
        .collect();
    let closes: Vec<f64> = (0..200).map(|day| 100.0 + f64::from(day)).collect();
    json!({"chart": {"result": [{
        "meta": {"currency": "USD", "instrumentType": "ETF", "priceHint": 2, "longName": "Canned"},
        "timestamp": times,
        "indicators": {
            "quote": [{
                "open": closes, "high": closes, "low": closes, "close": closes,
                "volume": vec![1000; 200],
            }],
            "adjclose": [{"adjclose": closes}],
        },
    }]}})
}

/// Answers what the app asks its terminal as it starts, for it not to wait the answers out.
#[derive(Default)]
struct Answers(Vec<u8>);

impl vt100::Callbacks for Answers {
    fn unhandled_csi(
        &mut self,
        _: &mut vt100::Screen,
        first: Option<u8>,
        _: Option<u8>,
        _: &[&[u16]],
        c: char,
    ) {
        // Its device attributes, and so no kitty keyboard, which is asked for just before.
        if (first, c) == (None, 'c') {
            self.0.extend(b"\x1b[?62c");
        }
    }
}

/// A screen's size as vt100 takes it.
fn cells(rows: u16, cols: u16) -> (NonZeroU16, NonZeroU16) {
    (rows.try_into().unwrap(), cols.try_into().unwrap())
}

type Input = Arc<Mutex<Box<dyn Write + Send>>>;

/// The app running in a pseudo-terminal, killed if the test ends before it does.
struct Tui {
    master: Box<dyn MasterPty + Send>,
    child: Box<dyn Child + Send + Sync>,
    input: Input,
    screen: Arc<Mutex<vt100::Parser<Answers>>>,
}

impl Drop for Tui {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Tui {
    fn open(desk: &Desk, cols: u16, rows: u16) -> Tui {
        let size = PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        };
        let pty = native_pty_system().openpty(size).unwrap();
        let mut command = CommandBuilder::new(env!("CARGO_BIN_EXE_quantika-cli"));
        command.arg(desk.project());
        command.cwd(desk.project());
        // Nothing of the user's: not their settings, their keys nor their coding agents.
        command.env_clear();
        let path = std::env::join_paths(
            [desk.bin(), "/usr/bin".into(), "/bin".into()]
                .iter()
                .map(Path::new),
        );
        command.env("PATH", path.unwrap());
        command.env("HOME", desk.0.join("home"));
        command.env("XDG_CONFIG_HOME", desk.0.join("config"));
        command.env("QUANTIKA_HOME", desk.data());
        command.env("SHELL", "/bin/sh");
        command.env("PS1", "$ ");
        command.env("LANG", "C.UTF-8");
        command.env("TERM", "xterm-256color");
        command.env("TERM_PROGRAM", "quantika"); // Draws no pictures, so it doesn't ask how.
        let child = pty.slave.spawn_command(command).unwrap();
        drop(pty.slave);

        let input: Input = Arc::new(Mutex::new(pty.master.take_writer().unwrap()));
        let (rows, cols) = cells(rows, cols);
        let parser = vt100::Parser::new_with_callbacks(rows, cols, 0, Answers::default());
        let screen = Arc::new(Mutex::new(parser));
        let mut output = pty.master.try_clone_reader().unwrap();
        let (answers, shown) = (input.clone(), screen.clone());
        thread::spawn(move || {
            let mut bytes = [0; 8192];
            while let Ok(count @ 1..) = output.read(&mut bytes) {
                let mut parser = shown.lock().unwrap();
                parser.process(&bytes[..count]);
                let answer = std::mem::take(&mut parser.callbacks_mut().0);
                drop(parser);
                if !answer.is_empty() {
                    let _ = answers.lock().unwrap().write_all(&answer);
                }
            }
        });
        Tui {
            master: pty.master,
            child,
            input,
            screen,
        }
    }

    fn text(&self) -> String {
        self.screen.lock().unwrap().screen().contents()
    }

    /// Types `keys`: text, or the bytes a terminal sends for a key.
    fn send(&self, keys: &str) -> &Tui {
        self.input
            .lock()
            .unwrap()
            .write_all(keys.as_bytes())
            .unwrap();
        self
    }

    /// Waits until the screen is `right`, which is described by `what`.
    #[track_caller]
    fn until(&self, what: &str, right: impl Fn(&str) -> bool) -> &Tui {
        let start = Instant::now();
        loop {
            let text = self.text();
            if right(&text) {
                return self;
            }
            assert!(start.elapsed() < PATIENCE, "never saw {what}:\n{text}");
            thread::sleep(Duration::from_millis(10));
        }
    }

    #[track_caller]
    fn sees(&self, text: &str) -> &Tui {
        self.until(&format!("{text:?}"), |screen| screen.contains(text))
    }

    #[track_caller]
    fn loses(&self, text: &str) -> &Tui {
        self.until(&format!("the end of {text:?}"), |screen| {
            !screen.contains(text)
        })
    }

    /// Where `text` is first on the screen, as a column and a row from 0.
    #[track_caller]
    fn find(&self, text: &str) -> (u16, u16) {
        self.sees(text);
        let parser = self.screen.lock().unwrap();
        let screen = parser.screen();
        let (rows, cols) = screen.size();
        for row in 0..rows.get() {
            // A cell at a time, as a column isn't a byte.
            let cells: Vec<&str> = (0..cols.get())
                .map(|col| screen.cell(row, col).map_or("", |cell| cell.contents()))
                .map(|cell| if cell.is_empty() { " " } else { cell })
                .collect();
            for col in 0..cells.len() {
                if cells[col..].concat().starts_with(text) {
                    return (col as u16, row);
                }
            }
        }
        panic!("{text:?} is broken over lines:\n{}", screen.contents());
    }

    /// Presses and lets go of the left button on the first `text` on the screen.
    #[track_caller]
    fn click(&self, text: &str) -> &Tui {
        let (col, row) = self.find(text);
        let (col, row) = (col + 1, row + 1);
        self.send(&format!("\x1b[<0;{col};{row}M\x1b[<0;{col};{row}m"))
    }

    fn resize(&self, cols: u16, rows: u16) -> &Tui {
        let (high, wide) = cells(rows, cols);
        let mut parser = self.screen.lock().unwrap();
        parser.screen_mut().set_size(high, wide);
        drop(parser);
        let size = PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        };
        self.master.resize(size).unwrap();
        self
    }

    /// Quits with Ctrl+Q, saying yes to closing the Terminal's tabs, and waits for it to end.
    #[track_caller]
    fn quit(mut self) {
        self.send(CTRL_Q).sees("Quit?").send("y");
        let start = Instant::now();
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                assert!(status.success(), "{status:?}:\n{}", self.text());
                return;
            }
            assert!(start.elapsed() < PATIENCE, "didn't quit:\n{}", self.text());
            thread::sleep(Duration::from_millis(10));
        }
    }
}

#[test]
fn it_opens_on_the_project_with_the_watchlists_quotes() {
    let desk = Desk::new("quotes");
    let tui = desk.open();
    tui.sees("tides")
        .sees("SP500")
        .sees("6,912.40")
        .sees("▲0.41%")
        .sees("▼1.72%");
    assert!(
        desk.asked().lines().all(|url| url.contains("/spark?")),
        "only quotes are asked for:\n{}",
        desk.asked()
    );
    tui.quit();
}

#[test]
fn a_watched_symbol_charts_and_its_chart_closes_and_comes_back() {
    let desk = Desk::new("chart");
    let tui = desk.open();
    tui.sees("6,912.40").send(ENTER);
    tui.sees("^GSPC · 1d · 299.00").sees("▲");
    tui.send("[")
        .sees("^GSPC · 4h")
        .send("]")
        .sees("^GSPC · 1d");
    tui.send(&alt('w')).loses("^GSPC · 1d");
    tui.send(&alt('T')).sees("^GSPC · 1d · 299.00");
    tui.quit();
}

#[test]
fn a_stored_series_backtests_from_the_form_and_the_run_opens() {
    let desk = Desk::new("backtest");
    let tui = desk.open();
    tui.sees("6,912.40").send(SHIFT_RIGHT).sees("300");
    tui.send("b").sees("Strategy").sees("sma_cross");
    // A mistake stays in the form, under its field.
    tui.send(DOWN).send("QQQ").send(ENTER);
    tui.sees("✗ no 1d bars of SPYQQQ");
    tui.send("\x7f\x7f\x7f").send(ENTER);
    tui.sees("#1 · 2022-01-0")
        .sees("Max drawdown")
        .sees("Fills ·");
    tui.quit();
}

#[test]
fn a_shell_runs_commands_and_keeps_its_output_when_the_screen_changes_size() {
    let desk = Desk::new("shell");
    let tui = desk.open();
    tui.sees("6,912.40").sees("claude--session-id");
    // F1's list runs a command from wherever the focus is.
    tui.send(F1).sees("Every command");
    tui.send("new terminal tab")
        .sees("New terminal tab")
        .send(ENTER);
    tui.loses("Every command").loses("claude--session-id");
    tui.send("echo $((6 * 7))-is-the-answer; pwd").send(ENTER);
    tui.sees("42-is-the-answer").sees("/tides");
    tui.resize(110, 30)
        .sees("42-is-the-answer")
        .sees("Watchlist");
    tui.resize(200, 50).sees("42-is-the-answer").sees("SP500");
    tui.send("echo still-$((40 + 2))")
        .send(ENTER)
        .sees("still-42");
    tui.quit();
}

#[test]
fn reopening_brings_back_the_charts_and_claudes_conversation() {
    let desk = Desk::new("reopen");
    let tui = desk.open();
    tui.sees("6,912.40").send(ENTER).sees("^GSPC · 1d · 299.00");
    let (col, row) = tui.find("claude--session-id ");
    let line = tui.text().lines().nth(row.into()).unwrap().to_owned();
    let id: String = (line
        .chars()
        .skip(usize::from(col) + "claude--session-id ".len()))
    .take(8)
    .collect();
    // At once: what was opened since the last save must be saved too.
    tui.quit();

    let tui = desk.open();
    tui.sees(&format!("claude--resume {id}"));
    tui.sees("^GSPC · 1d · 299.00");
    tui.quit();
}

#[test]
fn the_mouse_charts_a_symbol_and_opens_the_footers_popovers() {
    let desk = Desk::new("mouse");
    let tui = desk.open();
    tui.sees("6,912.40")
        .click("BTC ")
        .sees("BTC-USD · 1d · 299.00");
    tui.click("Theme ▴").sees("Quantika Steel").send("\x1b");
    tui.loses("Quantika Steel");
    tui.quit();
}

#[test]
fn alt_right_walks_through_every_tab_and_round() {
    let desk = Desk::new("walk");
    let tui = desk.open();
    tui.sees("SP500     6,912.40").send(ALT_RIGHT);
    tui.sees("SPY      1d       300").send(ALT_RIGHT);
    tui.sees("Yahoo Fi").loses("SPY      1d");
    // Claude's tab, the empty Monitor, and the Watchlist again.
    tui.send(ALT_RIGHT).send(ALT_RIGHT).send(ALT_RIGHT);
    tui.sees("SP500     6,912.40");
    tui.quit();
}
