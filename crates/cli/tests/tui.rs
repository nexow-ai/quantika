//! The terminal app end to end: the real `quantika-cli` in a pseudo-terminal, driven by the bytes
//! a terminal sends for keys and the mouse, and read off the screen it draws. Each test has a
//! home, settings, a catalog and a project of its own, and finds stand-ins for `curl` and
//! `claude` first on its `PATH`, so nothing here needs the network or the user's own files.
//!
//! Tests wait for what they expect to see rather than sleep, and fail with the screen as it was.

#![cfg(unix)] // Its stand-ins for programs are shell scripts.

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
const BACKSPACE: &str = "\x7f";
const DOWN: &str = "\x1b[B";
const END: &str = "\x1b[F";
const F1: &str = "\x1bOP";
const CTRL_Q: &str = "\x11";
const ESC: &str = "\x1b";
/// As terminals that tell it from Tab send it.
const CTRL_TAB: &str = "\x1b[9;5u";
/// The rows over the panes, the screens', and the columns on their left, the projects', as many
/// as on their right, the tools'.
const TOP: u16 = 1;
const BAR: u16 = 4;
const RIGHT: char = 'C';
const LEFT: char = 'D';
const ABOVE: char = 'A';
const BELOW: char = 'B';
/// What the grid asks.
const GRID: &str = "What should this pane show?";

/// Alt and a character: `alt('T')` is Alt+Shift+T.
fn alt(c: char) -> String {
    format!("\x1b{c}")
}

/// Alt+an arrow goes to the pane on that side.
fn go(side: char) -> String {
    format!("\x1b[1;3{side}")
}

/// Alt+Shift+an arrow splits the pane on that side.
fn split(side: char) -> String {
    format!("\x1b[1;4{side}")
}

/// Ctrl+Shift+an arrow moves the pane's border.
fn resize(side: char) -> String {
    format!("\x1b[1;6{side}")
}

/// Answers as Yahoo does, from the files next to it, notes every URL asked for, and is offline to
/// any other. Claude streams what's next to it too.
const CURL: &str = r#"#!/bin/sh
here=$(dirname "$0")
for url; do :; done
echo "$url" >> "$here/asked"
case "$url" in
  *finance.yahoo.com/v7/finance/spark*) cat "$here/spark.json" ;;
  *finance.yahoo.com/v8/finance/chart/*) cat "$here/chart.json" ;;
  *cloudflare.com/cdn-cgi/trace) printf 'fl=1\nip=203.0.113.7\nloc=CH\n' ;;
  # A request in a config on stdin, as Kwami's to Claude: the replies next to it, in turn.
  -) turn=$(( $(cat "$here/turns" 2>/dev/null || echo 0) + 1 )); echo $turn > "$here/turns"
     cat > "$here/sent-$turn"; cat "$here/claude-$turn.sse" ;;
  *) echo "curl: (6) Could not resolve host" >&2; exit 6 ;;
esac
"#;

/// Notes what it's told to show, in place of the desktop.
const NOTIFY: &str = r#"#!/bin/sh
echo "$*" >> "$(dirname "$0")/notified"
"#;

/// Says what it was started with, keeps the conversation where Claude Code does, and stays open.
/// A first prompt starting `ask:` is said too.
const CLAUDE: &str = r#"#!/bin/sh
while [ $# -gt 0 ]; do
  case "$1" in
    ask:*) echo "claude asked: ${1#ask:}" ;;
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
        for (program, script) in [("curl", CURL), ("claude", CLAUDE), ("notify-send", NOTIFY)] {
            let path = desk.bin().join(program);
            fs::write(&path, script).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        }
        fs::write(desk.bin().join("spark.json"), spark().to_string()).unwrap();
        fs::write(desk.bin().join("chart.json"), chart().to_string()).unwrap();
        seed(&desk.data());
        // Opened before, and left with one empty pane: it starts by asking what that shows.
        let root = desk.project().to_string_lossy().into_owned();
        let name: String = (root.chars())
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        let sessions = desk.0.join("config/quantika/sessions");
        fs::create_dir_all(&sessions).unwrap();
        let session = json!({"root": root, "layout": {"pane": ""}, "focus": 0, "closed": []});
        fs::write(sessions.join(format!("{name}.json")), session.to_string()).unwrap();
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

    /// Quantika's shared data, once a test makes it: projects then start with a copy of it.
    fn shared(&self) -> PathBuf {
        self.0.join("share/quantika")
    }

    /// The URLs asked of `curl` so far.
    fn asked(&self) -> String {
        fs::read_to_string(self.bin().join("asked")).unwrap_or_default()
    }

    /// The app in the project, its panes in 160 columns by 39 rows.
    fn open(&self) -> Tui {
        Tui::open(self, BAR + 160 + BAR, TOP + 39 + 1)
    }

    /// The app opened for the first time, with the watchlist picked for its first pane.
    #[track_caller]
    fn start(&self) -> Tui {
        let tui = self.open();
        tui.pick("Watchlist").sees("6,912.40");
        tui
    }

    /// The project's saved session, once there's one.
    fn session(&self) -> PathBuf {
        let mut folders = vec![self.0.join("config")];
        while let Some(folder) = folders.pop() {
            for entry in fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    folders.push(path);
                } else if fs::read_to_string(&path).unwrap().contains("\"layout\"") {
                    return path;
                }
            }
        }
        panic!("no session was saved");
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
        Tui::open_in(desk, &desk.project(), cols, rows)
    }

    /// The app in the folder `project`.
    fn open_in(desk: &Desk, project: &Path, cols: u16, rows: u16) -> Tui {
        let size = PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        };
        let pty = native_pty_system().openpty(size).unwrap();
        let mut command = CommandBuilder::new(env!("CARGO_BIN_EXE_quantika-cli"));
        command.arg(project);
        command.cwd(project);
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
        // A desk with shared data has projects keep their own, as Quantika does unless told.
        match desk.shared().is_dir() {
            true => command.env("XDG_DATA_HOME", desk.0.join("share")),
            false => command.env("QUANTIKA_HOME", desk.data()),
        }
        // Debian's `sh`, on a Mac too: the bash 3.2 there loses keys typed as it's resized.
        let dash = Path::new("/bin/dash").is_file();
        command.env("SHELL", if dash { "/bin/dash" } else { "/bin/sh" });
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
        self.drag(self.find(text), self.find(text))
    }

    /// Presses the left button at a column and row, moves the mouse and lets go there.
    fn drag(&self, from: (u16, u16), to: (u16, u16)) -> &Tui {
        let at = |button: u8, (col, row): (u16, u16), end: char| {
            format!("\x1b[<{button};{};{}{end}", col + 1, row + 1)
        };
        if from != to {
            self.send(&at(0, from, 'M')).send(&at(32, to, 'M'));
            return self.send(&at(0, to, 'm'));
        }
        self.send(&(at(0, from, 'M') + &at(0, to, 'm')))
    }

    /// Picks `kind` in the grid, by typing its name.
    #[track_caller]
    fn pick(&self, kind: &str) -> &Tui {
        self.sees(GRID).send(kind);
        self.until(&format!("the grid down to {kind}"), |text| {
            // In the panel's field, or on a narrow screen in the title.
            [format!("⌕ {kind}"), format!("{GRID} {kind}")]
                .iter()
                .any(|typed| text.contains(typed))
        });
        self.send(ENTER).loses(GRID)
    }

    /// Waits until pane `title`, like `2 Runs`, starts at `at`, a column and a row of the panes'.
    #[track_caller]
    fn pane_at(&self, title: &str, at: (u16, u16)) -> &Tui {
        let start = Instant::now();
        while self.find(&format!(" {title} ")) != (BAR + at.0, TOP + at.1) {
            assert!(
                start.elapsed() < PATIENCE,
                "{title:?} isn't at {at:?}:\n{}",
                self.text()
            );
            thread::sleep(Duration::from_millis(10));
        }
        self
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

    /// Quits with Ctrl+Q, saying yes to closing what runs, and waits for it to end.
    #[track_caller]
    fn quit(mut self) {
        self.send(CTRL_Q);
        let start = Instant::now();
        let mut asked = false;
        loop {
            if !asked && self.text().contains("Quit?") {
                asked = true;
                self.send("y");
            }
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
fn a_folder_never_opened_shows_home_and_the_trade_desk() {
    let desk = Desk::new("trade-desk");
    fs::remove_dir_all(desk.0.join("config/quantika/sessions")).unwrap();
    let tui = desk.open();
    tui.sees(" Home  Trade  Portfolio  + ")
        .sees("World board")
        .sees("New York");
    tui.send(CTRL_TAB);
    for title in ["Watchlist", "AAPL 1d", "3 ① Account", "4 ① Order: AAPL"] {
        tui.sees(title);
    }
    tui.sees("SP500").sees("6,912.40");
    // With no account yet, both of its panes have a button that opens one, as the footer has.
    tui.sees("No account is open")
        .until("three buttons that open an account", |screen| {
            screen.matches("Open an account").count() == 3
        });
    // Another screen: its tab stays where it is, shown or not, the next time too.
    tui.send(&alt('d')).sees("Screens: Trade is shown");
    tui.send("empty\r").sees(GRID).send(ESC).loses(GRID);
    tui.sees(" Home  Trade  Portfolio  Screen  + ")
        .sees("Alt+T picks");
    tui.send(CTRL_TAB).sees("World board");
    tui.send(CTRL_TAB).sees("AAPL 1d");
    tui.quit();
    let tui = desk.open();
    tui.sees(" Home  Trade  Portfolio  Screen  + ")
        .sees("AAPL 1d");
    tui.quit();
}

#[test]
fn the_first_time_a_grid_asks_what_to_show() {
    let desk = Desk::new("first");
    let tui = desk.open();
    tui.sees(GRID);
    tui.sees("MARKETS").sees("Chart").sees("Watchlist");
    // The next sections are below, at this size: the cards scroll to them.
    tui.send("\t\t\t").sees("RESEARCH").sees("Strategies");
    tui.send(END)
        .sees("Claude Code")
        .sees("APPS & WIDGETS")
        .sees("System");
    // Esc leaves the pane empty, and it says how to go on. The project's name is over it.
    tui.send(ESC).loses(GRID).sees("Alt+T picks").sees("tides");
    tui.send(&alt('t')).pick("Watchlist");
    tui.sees("SP500")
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
fn panes_split_every_way_and_go_resize_zoom_and_close() {
    let desk = Desk::new("split");
    let tui = desk.start();
    tui.pane_at("1 Watchlist", (0, 0));
    tui.send(&split(RIGHT)).pick("Runs");
    // With none, it backtests a sample to show.
    tui.pane_at("2 Runs", (80, 0)).sees("sma_cross  SPY");
    tui.send(&split(BELOW)).pick("Data");
    tui.pane_at("3 Data", (80, 20));
    tui.send(&go(LEFT)).send(&split(LEFT)).pick("Live");
    tui.pane_at("1 Live", (0, 0))
        .pane_at("2 Watchlist", (40, 0));
    tui.send(&go(RIGHT)).send(&split(ABOVE)).pick("Strategies");
    tui.pane_at("2 Strategies", (40, 0))
        .pane_at("3 Watchlist", (40, 20))
        .pane_at("5 Data", (80, 20));

    // Two columns a press; the Strategies pane has the focus, and the one beside it, in the same
    // half of the screen, grows with it.
    tui.send(&resize(RIGHT)).send(&resize(RIGHT));
    tui.pane_at("4 Runs", (84, 0)).pane_at("5 Data", (84, 20));
    tui.send(&resize(BELOW)).pane_at("3 Watchlist", (42, 21));

    // Zoomed, only the focused pane shows, and the rest come back as they were.
    tui.send(&alt('z')).pane_at("2 Strategies", (0, 0));
    tui.loses("Watchlist").loses("4 Runs");
    tui.send(&alt('z')).pane_at("4 Runs", (84, 0));

    // By number, by arrow, and closed: the one beside takes the room.
    tui.send(&alt('5')).send(&alt('w')).loses("Data");
    tui.pane_at("4 Runs", (84, 0)).sees("sma_cross  SPY");
    tui.send(&go(LEFT)).send(&alt('w')).loses("Strategies");
    tui.pane_at("2 Watchlist", (42, 0));
    tui.quit();
}

#[test]
fn a_split_is_taken_back_with_esc_and_refused_when_theres_no_room() {
    let desk = Desk::new("refuse");
    let tui = desk.start();
    tui.send(&split(RIGHT)).sees(GRID).sees("undo the split");
    tui.sees(" 2 empty ");
    tui.send(ESC).loses(GRID).loses("empty");
    tui.pane_at("1 Watchlist", (0, 0));

    // 39 columns don't hold two panes of 20.
    tui.resize(39, 24);
    tui.until("the pane at its new width", |text| {
        // Its last column is free.
        (text.lines().nth(TOP.into())).is_some_and(|line| line.trim_end().chars().count() == 38)
    });
    tui.send(&split(RIGHT)).sees("No room to split");
    assert!(!tui.text().contains(GRID));
    // Nor do panes that shrink with the screen crash it.
    tui.send(&split(BELOW)).pick("Data").sees(" 2 Data ");
    tui.resize(12, 4).resize(1, 1).resize(160, 40);
    tui.sees("1 Watchlist").sees("2 Data");
    tui.quit();
}

#[test]
fn a_watched_symbol_charts_and_its_chart_closes_and_comes_back() {
    let desk = Desk::new("chart");
    let tui = desk.start();
    tui.send(ENTER);
    tui.sees("^GSPC · 1d · 299.00").sees("2 ^GSPC 1d").sees("▲");
    tui.send("[")
        .sees("^GSPC · 4h")
        .send("]")
        .sees("^GSPC · 1d ·");
    // Another symbol takes the chart's place, and Alt+Shift+D makes a second chart.
    tui.send(&go(LEFT)).send(DOWN).send(ENTER);
    tui.sees("2 BTC-USD 1d").loses("^GSPC");
    tui.send(&alt('D')).sees("3 BTC-USD 1d");
    tui.send("[").sees("3 BTC-USD 4h").sees("2 BTC-USD 1d");
    tui.send(&alt('w')).loses("BTC-USD 4h");
    tui.send(&alt('T')).sees("3 BTC-USD 4h");
    tui.quit();
}

#[test]
fn a_stored_series_backtests_from_the_form_and_the_run_opens() {
    let desk = Desk::new("backtest");
    let tui = desk.start();
    tui.send(&alt('t')).pick("Data").sees("300");
    tui.send("b").sees("Strategy").sees("sma_cross");
    // A mistake stays in the form, under its field.
    tui.send(DOWN).send("QQQ").send(ENTER);
    tui.sees("✗ no 1d bars of SPYQQQ");
    tui.send("\x7f\x7f\x7f").send(ENTER);
    tui.sees("2 run #1")
        .sees("#1 · 2022-01-0")
        .sees("Max drawdown")
        .sees("Fills ·");
    // It opened beside Data, which kept the focus, and the runs list it.
    tui.send(&split(BELOW)).pick("Runs").sees("▼#");
    tui.pane_at("2 Runs", (0, 20)).sees("sma_cross  SPY");
    tui.quit();
}

#[test]
fn a_strategy_is_picked_from_its_pane_to_backtest() {
    let desk = Desk::new("strategies");
    let tui = desk.start();
    tui.send(&split(RIGHT)).pick("Strategies");
    tui.sees("sma_cross").sees("fast=20").send(ENTER);
    tui.sees("Strategy").send(ESC).loses("Strategy");
    // Its card shows the newest run, with none the sample it backtests to show; Enter asks for
    // another, and Esc leaves it.
    tui.send(&split(BELOW)).pick("Backtest");
    tui.sees("3 run #1")
        .sees("sma_cross --symbols SPY")
        .send(ENTER);
    tui.sees("Strategy").send(ESC).loses("Strategy");
    tui.sees("3 run #1");
    tui.quit();
}

#[test]
fn a_sweep_maps_its_parameters_and_a_cell_opens_as_a_run() {
    let desk = Desk::new("sweep");
    let tui = desk.start();
    tui.send(&split(RIGHT)).pick("Sweep map");
    // With no run, it sweeps the sample's, trying values around the strategy's own; e is its form.
    tui.sees("25 backtests in ").send("e");
    tui.sees("New sweep · 25 backtests").sees("10,15,20,30,40");
    tui.send(DOWN).send("\x15SPY").send(DOWN).send(DOWN);
    tui.send(DOWN).send(DOWN).send("\x155,10");
    tui.send(DOWN).send("\x1520..40:10");
    tui.sees("New sweep · 6 backtests").send(ENTER);
    tui.sees("6 backtests in ").sees("2 sma_cross sweep");
    tui.sees("fast →").sees("slow ↓").sees("sharpe");
    // The best is the first; the one on its right opens as a run beside the map, with the same
    // numbers in both.
    tui.sees("fast=5 slow=20").sees("Sharpe 11.76");
    tui.send("\x1b[C")
        .sees("fast=10 slow=20")
        .sees("Sharpe 10.96");
    tui.send(ENTER).sees("3 run #2");
    tui.until("the run with the cell's numbers", |text| {
        text.matches("Sharpe 10.96").count() == 2
    });
    tui.quit();

    // Reopened, it says what it would sweep, and runs it only when asked to.
    let tui = desk.open();
    tui.sees("Enter runs its 6 backtests.").sees("3 run #2");
    tui.send(&alt('2')).send(ENTER).sees("6 backtests in ");
    tui.quit();
}

#[test]
fn a_backtest_goes_on_to_its_monte_carlo_and_its_replay() {
    let desk = Desk::new("monte-carlo");
    let tui = desk.start();
    // The sample it backtests to show, and Enter for one of its own.
    tui.send(&split(RIGHT)).pick("Backtest").sees("2 run #1");
    tui.send(ENTER).sees("New backtest");
    tui.send(DOWN).send("\x15SPY").send(DOWN).send(DOWN);
    tui.send(DOWN).send(DOWN).send("\x155");
    tui.send(DOWN).send("\x1520").send(ENTER);
    tui.sees("2 run #2").sees("Trades 3");
    // From the run, and it keeps no other.
    tui.send("m").sees("sma_cross Monte Carlo");
    tui.sees("3 trades drawn 10000 times in ");
    tui.sees("Chance of a loss ").sees("So few trades");
    tui.sees("0 trades").sees("return").sees("max drawdown");
    tui.send(ENTER).sees("3 trades drawn 10000 times in ");
    tui.send(&split(BELOW)).pick("Runs").sees("▼#").sees("#2");
    assert!(!tui.text().contains("#3 "), "{}", tui.text());
    // The same run bar by bar, from the runs.
    tui.send("p").sees("run #2 replay").sees("bar 1 of 300");
    tui.send("\x1b[C").sees("bar 2 of 300").sees("2022-01-09");
    tui.send("f")
        .sees("Long ")
        .send("\x1b[F")
        .sees("bar 300 of 300");
    tui.send(" ").sees("▶ ").send(" ").sees("‖ ");
    tui.send(ENTER)
        .sees("Replay a run")
        .send("\x15#9")
        .send(ENTER);
    tui.sees("there's no run #9");
    tui.send(ENTER)
        .sees("Replay a run")
        .send("\x15spy")
        .send(ENTER);
    tui.sees("SPY 1d replay").sees("bar 1 of 300");
    // Picked, it draws the newest run's trades at once; e is its form, for one of its own.
    tui.send(&alt('t')).pick("Monte Carlo");
    tui.until("it drawn as the other Monte Carlo is", |text| {
        text.matches("3 trades drawn 100").count() == 2
    });
    tui.send("e").sees("New Monte Carlo");
    tui.sees("Times drawn").send(ESC).loses("Times drawn");
    tui.quit();
}

#[test]
fn panes_swap_with_alt_m_and_by_dropping_a_title_on_another() {
    let desk = Desk::new("swap");
    let tui = desk.start();
    tui.send(&split(RIGHT)).pick("Runs");
    tui.pane_at("1 Watchlist", (0, 0))
        .pane_at("2 Runs", (80, 0));
    // Runs, focused, goes left; then the two go one over the other.
    tui.send(&alt('m')).sees("Move: ←→↑↓");
    tui.send(&format!("\x1b[{LEFT}"));
    tui.pane_at("1 Runs", (0, 0))
        .pane_at("2 Watchlist", (80, 0));
    tui.send("r").send(ENTER).loses("Move: ←→↑↓");
    let below = tui.find(" 2 Watchlist ").1 - TOP;
    tui.pane_at("1 Runs", (0, 0))
        .pane_at("2 Watchlist", (0, below));
    // Watchlist's title dropped on Runs puts it back on top.
    tui.drag((BAR + 3, TOP + below), (40, 5));
    tui.pane_at("1 Watchlist", (0, 0))
        .pane_at("2 Runs", (0, below));
    tui.quit();
    let tui = desk.open();
    tui.pane_at("1 Watchlist", (0, 0))
        .pane_at("2 Runs", (0, below));
    tui.quit();
}

#[test]
fn an_alert_fires_once_and_stays_fired() {
    let desk = Desk::new("alert");
    let tui = desk.start();
    let notified = || fs::read_to_string(desk.bin().join("notified")).unwrap_or_default();
    // Of the watchlist's selected symbol, which is at 6,912.40.
    tui.send("!")
        .sees("Alert when a price gets to")
        .send("< 6,000")
        .send(ENTER);
    tui.sees("Alert set: ^GSPC under 6,000.00")
        .send(&split(RIGHT))
        .pick("Alerts");
    tui.sees("● ^GSPC").sees("-13.20% away");
    tui.send("a")
        .sees("Alert when a price")
        .send("^gspc > 6000")
        .send(ENTER);
    tui.sees("^GSPC is there already, at 6,912.40");
    // It gets there: Yahoo's next prices say so.
    let spark = desk.bin().join("spark.json");
    let lower = fs::read_to_string(&spark)
        .unwrap()
        .replace("6912.4", "5999.5");
    fs::write(&spark, lower).unwrap();
    tui.send(&go(LEFT))
        .send("r")
        .sees("! ^GSPC under 6,000.00: 5,999.50 now");
    tui.sees("✓ ^GSPC").send("r").sees("5,999.50");
    tui.quit();
    let tui = desk.open();
    tui.sees("✓ ^GSPC").sees(" at 5,999.50").sees("BTC");
    tui.quit();
    // The others show it themselves, without a program to stand in for.
    if cfg!(target_os = "linux") {
        assert_eq!(
            notified(),
            "--app-name=Quantika -- Quantika alert ^GSPC under 6,000.00: 5,999.50 now\n"
        );
    }
}

#[test]
fn the_watchlist_s_correlation_comes_from_daily_bars() {
    let desk = Desk::new("correlation");
    let tui = desk.start();
    tui.send(&split(RIGHT)).pick("Correlation");
    // Every symbol has the same history here.
    tui.sees("over 120 days")
        .sees("moved closely together")
        .sees("›1.00‹");
    tui.send("d").sees("last 250 days").sees("over 199 days");
    tui.send(DOWN).send(DOWN).send(ENTER).sees("· 1d · 299.00");
    let asked = desk.asked();
    let histories: Vec<&str> = asked.lines().filter(|url| url.contains("/v8/")).collect();
    let mut once = histories.clone();
    once.sort_unstable();
    once.dedup();
    assert_eq!(once.len(), histories.len(), "each symbol's once:\n{asked}");
    tui.quit();
}

#[test]
fn a_tape_says_which_symbols_have_one() {
    let desk = Desk::new("tape");
    let tui = desk.start();
    // Bitcoin on Binance, until it's told another.
    tui.send(&split(RIGHT)).pick("Tape");
    tui.sees("2 binance:BTCUSDT tape").send(ENTER);
    // The library's SPY with trades is Binance's perpetual; Yahoo's index has none.
    tui.sees("Follow a market's trades").send("spy");
    tui.sees("binance-usdm:SPYUSDT  State Street SPDR");
    tui.send(&BACKSPACE.repeat(3)).send("^gspc").send(ENTER);
    tui.sees("Yahoo has no live trades: name a venue's, like alpaca:^GSPC");
    // One that needs keys, which this home hasn't: it says so in the pane, and the rest goes on.
    tui.send(ENTER).sees("Follow a market's trades");
    tui.send("alpaca:spy").send(ENTER).sees("2 alpaca:SPY tape");
    tui.sees("QUANTIKA_ALPACA_KEY").sees("r tries again.");
    tui.send(&go(LEFT)).send(ENTER).sees("^GSPC · 1d · 299.00");
    tui.quit();
}

#[test]
fn a_shell_runs_commands_and_keeps_its_output_as_panes_come_and_go_around_it() {
    let desk = Desk::new("shell");
    let tui = desk.start();
    // F1's list runs a command from wherever the focus is.
    tui.send(F1).sees("Every command");
    tui.send("new terminal").sees("New terminal").send(ENTER);
    tui.loses("Every command").sees("$ ");
    tui.send("echo $((6 * 7))-is-the-answer; pwd").send(ENTER);
    tui.sees("42-is-the-answer").sees("/tides");
    // Shift+arrows and Ctrl+B are the program's now, not Quantika's.
    tui.send("cat -v").send(ENTER);
    tui.send("\x1b[1;2C\x02").sees("^[[1;2C^B");
    tui.send("\x03");
    tui.send(&split(BELOW)).pick("Runs");
    tui.sees("42-is-the-answer").sees("sma_cross  SPY");
    tui.send(&split(RIGHT)).pick("System");
    tui.sees("42-is-the-answer").send(&alt('w'));
    tui.send(&alt('w')).loses("sma_cross  SPY");
    tui.sees("42-is-the-answer");
    tui.resize(110, 30)
        .sees("42-is-the-answer")
        .sees("Watchlist");
    tui.resize(200, 50).sees("42-is-the-answer").sees("SP500");
    tui.send("echo still-$((40 + 2))")
        .send(ENTER)
        .sees("still-42");
    // Its shell ending closes the pane.
    tui.send("exit").send(ENTER).loses("still-42");
    tui.pane_at("1 Watchlist", (0, 0));
    tui.quit();
}

#[test]
fn an_agent_in_a_terminal_drives_the_app_and_real_money_waits_for_the_user() {
    let desk = Desk::new("agent");
    let tui = desk.start();
    tui.send(&split(RIGHT)).pick("Terminal").sees("$ ");
    // The stub curl, not the login shell's: no network.
    let path = format!("PATH={}:$PATH", desk.bin().display());
    tui.send(&path).send(ENTER);
    tui.send(&format!("q={}", env!("CARGO_BIN_EXE_quantika-cli")))
        .send(ENTER);
    // What they print says where panes are, as their titles do: out of the way of pane_at.
    tui.send("$q app open runs --beside 1 --side down >/dev/null")
        .send(ENTER);
    tui.sees("No runs yet").pane_at("2 Runs", (0, 20));
    tui.send("clear; $q app state").send(ENTER).sees("* 3 ");
    tui.send("$q app swap 1 2 >/dev/null")
        .send(ENTER)
        .pane_at("1 Runs", (0, 0));
    tui.send("$q app zoom 9")
        .send(ENTER)
        .sees("no pane 9: there are 3");
    // The focus stayed in the terminal all along: what's typed goes there.
    tui.send("echo still-typing")
        .send(ENTER)
        .sees("still-typing");
    // What a widget's program reads: the series stored, and any symbol's bars.
    tui.send("clear; $q ls --json | cut -c1-30").send(ENTER);
    tui.sees(r#"[{"symbol":"SPY","interval":"1"#);
    tui.send("$q bars ^GSPC --json | cut -c1-48").send(ENTER);
    tui.sees(r#"{"symbol":"^GSPC","interval":"1d","bars":[[1"#);
    // A job handed to a Claude Code of its own, which is asked it first. Below the runs, so
    // the terminal keeps its width.
    let ask = r#"'{"prompt":"ask:write tests"}' --beside 1 --side down"#;
    tui.send(&format!("$q app open claude {ask} >/dev/null"))
        .send(ENTER);
    tui.sees("claude asked: write tests");

    // Real money, asked for there: the user's yes, in the app, lets it run.
    let live = "$q live sma_cross --symbols binance:BTCUSDT --mainnet --budget 10";
    tui.send(&format!("{live} --max-drawdown 5")).send(ENTER);
    tui.sees("Real money: type yes to let a terminal run quantika-cli live sma_cross");
    tui.send(ESC)
        .sees("not let to run: the user didn't type yes in Quantika");
    // Unsetting the variable doesn't skip it: the app sees the command is one of its own.
    tui.send(&format!(
        "clear; env -u QUANTIKA_SOCKET {live} --max-drawdown 5 </dev/null"
    ))
    .send(ENTER);
    tui.sees("Real money: type yes to let a terminal run quantika-cli live sma_cross");
    tui.send(ESC)
        .sees("not let to run: the user didn't type yes in Quantika");
    // Without the variable, `app` commands don't know which Quantika to drive.
    tui.send("clear; unset QUANTIKA_SOCKET; $q app state")
        .send(ENTER);
    tui.sees("QUANTIKA_SOCKET isn't set");
    tui.quit();
}

#[test]
fn kwami_answers_what_is_written_to_it_and_shows_what_it_talks_about() {
    let desk = Desk::new("kwami");
    // Claude's two replies: a chart opened, then the answer.
    let events = |events: &[Value]| {
        let lines: Vec<String> = events
            .iter()
            .map(|event| format!("data: {event}\n"))
            .collect();
        lines.concat()
    };
    let args = ["app", "open", "chart", r#"{"symbol":"^GSPC"}"#];
    let call = json!({"args": args}).to_string();
    let opens = events(&[
        json!({"type": "content_block_start", "index": 0,
               "content_block": {"type": "tool_use", "id": "toolu_1", "name": "quantika", "input": {}}}),
        json!({"type": "content_block_delta", "index": 0,
               "delta": {"type": "input_json_delta", "partial_json": call}}),
        json!({"type": "content_block_stop", "index": 0}),
        json!({"type": "message_delta", "delta": {"stop_reason": "tool_use"}}),
        json!({"type": "message_stop"}),
    ]);
    let answers = events(&[
        json!({"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
        json!({"type": "content_block_delta", "index": 0,
               "delta": {"type": "text_delta", "text": "The S&P 500 is at 299."}}),
        json!({"type": "content_block_stop", "index": 0}),
        json!({"type": "message_delta", "delta": {"stop_reason": "end_turn"}}),
        json!({"type": "message_stop"}),
    ]);
    fs::write(desk.bin().join("claude-1.sse"), opens).unwrap();
    fs::write(desk.bin().join("claude-2.sse"), answers).unwrap();

    let tui = desk.start();
    tui.send(&split(RIGHT)).pick("Kwami");
    tui.sees("Ask Kwami about markets");
    // Not signed in to Claude: it says how.
    tui.send("How's the S&P?")
        .send(ENTER)
        .sees("ant auth login");
    let ant = desk.bin().join("ant");
    fs::write(&ant, "#!/bin/sh\necho token-for-tests\n").unwrap();
    fs::set_permissions(&ant, fs::Permissions::from_mode(0o755)).unwrap();
    tui.send("And now?").send(ENTER);
    tui.sees("The S&P 500 is at 299.")
        .sees("^GSPC · 1d")
        .sees("› quantika-cli app open chart");
    // What the chart opening said went back to Claude, and the sign-in never was on curl's line.
    let sent = fs::read_to_string(desk.bin().join("sent-2")).unwrap();
    assert!(
        sent.contains("tool_result") && sent.contains("token-for-tests"),
        "{sent}"
    );
    assert!(!desk.asked().contains("token"));
    tui.quit();
}

#[test]
fn a_widget_asks_once_then_shows_its_frames_live_and_ends_with_its_pane() {
    let desk = Desk::new("widget");
    let folder = desk.project().join("widgets");
    fs::create_dir_all(&folder).unwrap();
    let spec = json!({"title": "Crypto heat", "about": "Returns by period",
                      "run": ["sh", "widgets/heat.sh"]});
    fs::write(folder.join("heat.json"), spec.to_string()).unwrap();
    let frame = |btc: f64| {
        json!({"charts": [{"type": "heatmap", "format": "percent", "rows": ["BTC", "ETH"],
                           "columns": ["1d", "1w"], "values": [[btc, -0.034], [0.021, null]]}]})
    };
    // A frame, and another once told.
    let script = format!(
        "echo $$ > widgets/pid\nprintf '%s\\n' '{}'\nwhile [ ! -e widgets/go ]; do sleep 0.05; done\n\
         printf '%s\\n' '{}'\nexec sleep 600\n",
        frame(0.012),
        frame(0.099)
    );
    fs::write(folder.join("heat.sh"), script).unwrap();
    let tui = desk.start();
    tui.send(&split(RIGHT)).pick("Crypto heat");
    tui.sees("This project's widgets run its programs, in widgets/. Run them?");
    tui.send("y").sees("BTC · 1d  +1.20%");
    fs::write(folder.join("go"), "").unwrap();
    tui.sees("BTC · 1d  +9.90%");

    // Closing its pane ends its program.
    let pid = fs::read_to_string(folder.join("pid")).unwrap();
    let alive = || {
        let asked = std::process::Command::new("kill")
            .args(["-0", pid.trim()])
            .output();
        asked.unwrap().status.success()
    };
    assert!(alive());
    tui.send(&alt('w')).loses("BTC · 1d");
    let start = Instant::now();
    while alive() {
        assert!(start.elapsed() < PATIENCE, "its program still runs");
        thread::sleep(Duration::from_millis(10));
    }
    // Shown again, it isn't asked again, nor after a restart.
    tui.send(&split(RIGHT))
        .pick("Crypto heat")
        .sees("BTC · 1d  +9.90%");
    assert!(!tui.text().contains("Run them?"));
    tui.quit();
    let tui = desk.open();
    tui.sees("BTC · 1d  +9.90%");
    assert!(!tui.text().contains("Run them?"));
    tui.quit();
}

#[test]
fn a_project_starts_from_the_shared_data_and_then_keeps_its_own() {
    let desk = Desk::new("own");
    seed(&desk.shared());
    let tui = desk.start();
    let own = desk.project().join(".quantika");
    assert!(own.join("catalog.db").is_file() && own.join("bars").is_dir());
    assert_eq!(fs::read_to_string(own.join(".gitignore")).unwrap(), "*\n");
    // An alert set here is the project's alone, and so is its layout.
    tui.send("!").send(" < 6000").send(ENTER);
    tui.sees("Alert set: ^GSPC under 6,000.00");
    let start = Instant::now();
    while !own.join("layout.json").is_file() {
        assert!(start.elapsed() < PATIENCE, "no layout in the project");
        thread::sleep(Duration::from_millis(10));
    }
    tui.quit();
    let alerts = |home: &Path| {
        quantika_data::Catalog::open(home)
            .unwrap()
            .alerts()
            .unwrap()
            .len()
    };
    assert_eq!((alerts(&own), alerts(&desk.shared())), (1, 0));

    // quantika-cli finds the project's data from a folder in it, and else the shared data.
    fs::remove_dir_all(desk.shared()).unwrap();
    let ls = |dir: &Path| {
        let said = std::process::Command::new(env!("CARGO_BIN_EXE_quantika-cli"))
            .arg("ls")
            .current_dir(dir)
            .env_clear()
            .env("HOME", desk.0.join("home"))
            .env("XDG_DATA_HOME", desk.0.join("share"))
            .output()
            .unwrap();
        String::from_utf8_lossy(&said.stdout).into_owned()
    };
    let deep = desk.project().join("strategies/old");
    fs::create_dir_all(&deep).unwrap();
    assert!(ls(&deep).contains("SPY"), "{}", ls(&deep));
    assert!(ls(&desk.0).contains("no series yet"), "{}", ls(&desk.0));
}

#[test]
fn a_project_s_keys_reach_quantika_cli_but_never_a_terminal_s_shell() {
    let desk = Desk::new("keys");
    // A key kept outside the project, its secret typed in, and the project naming it.
    let mut set = std::process::Command::new(env!("CARGO_BIN_EXE_quantika-cli"))
        .args([
            "keys", "set", "practice", "--venue", "oanda", "--key", "101-1",
        ])
        .env_clear()
        .env("HOME", desk.0.join("home"))
        .env("XDG_CONFIG_HOME", desk.0.join("config"))
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    set.stdin.take().unwrap().write_all(b"token-123\n").unwrap();
    assert!(set.wait().unwrap().success());
    let connections = json!({"connections": {"oanda": {"test": "practice"}}});
    fs::write(
        desk.project().join("quantika.json"),
        connections.to_string(),
    )
    .unwrap();

    let tui = desk.start();
    tui.send(&split(RIGHT)).pick("Terminal").sees("$ ");
    // The stub curl, not the login shell's: no network.
    let path = format!("PATH={}:$PATH", desk.bin().display());
    tui.send(&path).send(ENTER);
    tui.send(&format!("q={}", env!("CARGO_BIN_EXE_quantika-cli")))
        .send(ENTER);
    tui.send("clear; $q keys; echo oanda vars: $(env | grep -c QUANTIKA_OANDA)")
        .send(ENTER);
    tui.sees("practice             oanda        101-…")
        .sees("oanda vars: 0");
    // Its own quantika-cli takes the key from the project, and goes as far as asking OANDA.
    tui.send("$q oanda accounts 2>&1 | tail -1").send(ENTER);
    tui.sees("Could not resolve host");
    assert!(!tui.text().contains("token-123") && !tui.text().contains("needs QUANTIKA"));
    tui.quit();
}

#[test]
fn what_is_typed_as_the_screen_changes_size_shows_at_once() {
    let desk = Desk::new("typed");
    let tui = desk.start();
    tui.send(&alt('t')).pick("Terminal").sees("$ ");
    // In place of the shell, which may write its prompt again amid what's typed.
    tui.send("exec cat\r").sees("exec cat");
    for turn in 0..60 {
        // Not at the next key, which never comes.
        tui.resize(if turn % 2 == 0 { 120 } else { 100 }, 30);
        let word = format!("k{turn},");
        tui.send(&word).sees(&word);
        tui.send("\x15").loses(&word); // Ctrl+U, for the line not to wrap.
    }
    tui.quit();
}

#[test]
fn a_screen_that_shrinks_and_grows_back_at_once_is_whole_again() {
    let desk = Desk::new("back");
    let tui = desk.start();
    tui.send(&split(RIGHT)).pick("Runs").sees("sma_cross  SPY");
    for _ in 0..20 {
        // A terminal forgets what was in the columns it loses.
        tui.resize(90, 40).resize(160, 40);
        tui.until("both panes to their right edges", |text| {
            let first = text.lines().nth(TOP.into()).unwrap_or_default();
            // The header of the one with the keys has them at its right, but for a free column.
            let right = first.chars().take((160 - BAR).into()).collect::<String>();
            let title = first.chars().skip(BAR.into()).collect::<String>();
            title.starts_with(" 1 ") && right.trim_end().chars().count() == 160 - 4 - 1
        });
        tui.sees("sma_cross  SPY").sees("6,912.40");
    }
    tui.quit();
}

#[test]
fn the_email_pane_is_email_clis_inbox_and_offers_its_installer_where_it_isnt() {
    let desk = Desk::new("email");
    let tui = desk.start();
    tui.send(ENTER).sees("^GSPC · 1d · 299.00");
    tui.send(&split(BELOW)).pick("Email");
    tui.sees("This pane is email-cli, version 0.4.0 or newer")
        .sees("alexcolls/email-cli --tag")
        .sees("It builds email-cli here");
    let inbox = "#!/bin/sh\n[ \"$1\" = --version ] && exec echo 'email 0.4.0'\n\
                 echo \"Lunch, with $# words\"; read -r _\n";
    let path = desk.bin().join("email");
    fs::write(&path, inbox).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    tui.send("n").sees("email-cli isn't open. Enter opens it.");
    // The user's own shows their Gmail too.
    tui.send(ENTER).sees("Lunch, with 0 words");
    tui.send(ENTER)
        .sees("email-cli has closed. Enter opens it.");
    tui.quit();
}

#[test]
fn the_vpn_pane_is_vpn_clis_own_list_and_offers_its_installer_where_it_isnt() {
    let desk = Desk::new("vpn");
    let tui = desk.start();
    tui.send(ENTER).sees("^GSPC · 1d · 299.00");
    tui.send(&split(BELOW)).pick("VPN");
    tui.sees("This pane is vpn-cli, version 3.0.0 or newer")
        .sees("alexcolls/vpn-cli/main/install.sh");
    let list = "#!/bin/sh\n[ \"$1\" = --version ] && exec echo 'vpn-cli 3.0.0'\n\
                echo 'Seen at 203.0.113.7'; read -r _\n";
    let path = desk.bin().join("vpn");
    fs::write(&path, list).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    // Not now; then it looks again.
    tui.send("n").sees("vpn-cli isn't open. Enter opens it.");
    tui.send(ENTER).sees("Seen at 203.0.113.7");
    tui.send(ENTER).sees("vpn-cli has closed. Enter opens it.");
    tui.quit();
}

#[test]
fn reopening_brings_back_the_layout_and_claudes_conversation() {
    let desk = Desk::new("reopen");
    let tui = desk.start();
    tui.send(ENTER).sees("^GSPC · 1d · 299.00");
    tui.send(&split(BELOW)).pick("Agent");
    tui.sees("Which agent should this pane run?").send("1");
    // Its conversation's id, whole, before anything moves it.
    let said = |text: &str| -> Option<String> {
        let (_, id) = text.split_once("claude--session-id ")?;
        let id: String = id.chars().take(36).collect();
        (id.len() == 36 && id.matches('-').count() == 4 && !id.contains(' ')).then_some(id)
    };
    tui.until("Claude's conversation", |text| said(text).is_some());
    let id = said(&tui.text()).unwrap();
    tui.send(&resize(LEFT)).pane_at("2 ^GSPC 1d", (78, 0));
    // At once: what was opened since the last save must be saved too.
    tui.quit();

    let tui = desk.open();
    tui.sees(&format!("claude--resume {id}"));
    tui.sees("^GSPC · 1d · 299.00");
    tui.pane_at("1 Watchlist", (0, 0))
        .pane_at("2 ^GSPC 1d", (78, 0));
    let (col, row) = tui.find("claude--resume");
    assert!(col > 78 && row > 20, "Claude is under the chart: {row}");
    assert!(!tui.text().contains(GRID));
    tui.quit();
}

#[test]
fn a_session_from_before_panes_split_opens_with_nothing_lost() {
    let desk = Desk::new("upgrade");
    desk.start().quit();
    let path = desk.session();
    let saved: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    let old = json!({
        "root": saved["root"],
        "tabs": [
            {"kind": "terminal", "session": null, "name": "logs"},
            {"kind": "claude", "session": "0a1b2c3d-0000-4000-8000-000000000000"},
        ],
        "tab": 1,
        "monitor": [
            {"chart": "SPY", "timeframe": "1d", "candles": true, "lowpass": null},
            {"runs": true},
        ],
        "monitor_tab": 0,
    });
    fs::write(&path, old.to_string()).unwrap();

    let tui = desk.open();
    tui.sees("1 Watchlist").sees("6,912.40").sees("3 SPY 1d");
    tui.sees("claude--session-id 0a1b2c3d");
    assert!(!tui.text().contains(GRID));
    // The other tabs come back one by one.
    tui.send(&alt('3')).send(&alt('T')).sees(" 4 logs ");
    tui.send(&alt('T')).sees("Runs").sees("No runs yet");
    tui.send(&alt('T')).sees("No closed pane to reopen");
    tui.quit();
    let saved = fs::read_to_string(&path).unwrap();
    assert!(
        saved.contains("\"layout\"") && !saved.contains("\"monitor\""),
        "{saved}"
    );
}

#[test]
fn the_mouse_picks_drags_and_clicks() {
    let desk = Desk::new("mouse");
    let tui = desk.open();
    // A card of the grid, a quote, then an action of the chart's row.
    tui.sees(GRID).click("Live prices").loses(GRID);
    tui.sees("6,912.40").click("   BTC   "); // The list's, not the footer's.
    // Its keys are in its header once it has the focus.
    tui.sees("BTC-USD · 1d · 299.00").click("BTC-USD · 1d ·");
    tui.sees("c Style")
        .click("c Style")
        .sees("BTC-USD · 1d · hollow candles · 299.00");
    tui.click("g Log scale")
        .sees("BTC-USD · 1d · hollow candles · log · 299.00");
    // The border between them, dragged to the left.
    tui.pane_at("2 BTC-USD 1d", (80, 0));
    tui.drag((BAR + 80, 12), (BAR + 60, 14))
        .pane_at("2 BTC-USD 1d", (60, 0));
    // A double click on a title renames the pane.
    tui.click("2 BTC-USD").click("2 BTC-USD").sees("Rename");
    tui.send(ESC).loses("Rename");
    tui.click(" ◐").sees("Quantika Pro").send(ESC);
    tui.loses("Quantika Pro");
    tui.quit();
}

#[test]
fn an_install_with_projects_gets_the_examples_once_and_they_open_full() {
    let desk = Desk::new("examples");
    let projects = desk.0.join("projects");
    let config = desk.0.join("config/quantika/config.json");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(&config, json!({"projects": projects}).to_string()).unwrap();
    // Made the first time this version starts, before its first frame.
    let tui = desk.open();
    tui.sees(GRID).send(ESC).loses(GRID);
    tui.quit();
    let examples = projects.join("Examples");
    let mut made: Vec<String> = (fs::read_dir(&examples).unwrap())
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    made.sort();
    let names = [
        "Crypto Desk",
        "FX & Commodities",
        "Meme Coins",
        "Options & Volatility",
        "Quant Lab",
        "Rates & Macro",
        "World Markets",
    ];
    assert_eq!(made, names);
    let saved: Value = serde_json::from_str(&fs::read_to_string(&config).unwrap()).unwrap();
    assert_eq!(
        saved["examples"], 1,
        "made once: one deleted isn't made again"
    );

    // Each opens as its dashboard.
    let tui = Tui::open_in(&desk, &examples.join("World Markets"), 160, 40);
    for title in [
        "^GSPC 1d",
        "News, World",
        "Calendar",
        "Correlation",
        "Markets, ",
    ] {
        tui.sees(title);
    }
    tui.quit();
    // Quant Lab fetches its bars the first time, backtests them, and its sweep and Monte Carlo
    // run on them: the canned bars only climb, so it closes no trade for the Monte Carlo.
    let tui = Tui::open_in(&desk, &examples.join("Quant Lab"), 160, 40);
    tui.sees("Run #1: return")
        .sees("25 backtests in")
        .sees("it closed no trades to draw from");
    tui.quit();
    assert!(desk.asked().contains("/chart/SPY?"), "{}", desk.asked());
    let session = fs::read_to_string(examples.join("Quant Lab/.quantika/layout.json")).unwrap();
    assert!(!session.contains("\"first\""), "run once: {session}");
}
