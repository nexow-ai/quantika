//! The panes of programs that stand on their own, each drawing itself in a terminal of its pane:
//! vpn-cli's list of every VPN. One that's missing shows its installer, run once the user says
//! yes. Only the user's own keys do anything here: an agent's or Kwami's are refused, and a frame
//! never opens it. What they ask of the program with `quantika-cli vpn …` runs at once where it only
//! reads, and else waits in a new pane for the user's `y`.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::thread;

use crossterm::event::{KeyCode, KeyEvent, MouseEvent, MouseEventKind};
use portable_pty::CommandBuilder;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::widgets::{Paragraph, Wrap};
use serde_json::{Value, json};

use super::{Action, Cmd, Shared, View};
use crate::app::Event;
use crate::term::{SCROLL_HINTS, Term};
use crate::theme::{MUTED, NOTE};

/// A program with a pane of its own.
pub struct Cli {
    /// Its pane's row in [`super::KINDS`].
    pub key: &'static str,
    name: &'static str,
    program: &'static str,
    /// The oldest version that does what the pane needs of it.
    oldest: [u32; 3],
    /// Its own installer, run with `sh -c`.
    install: &'static str,
    /// How an address starts that it prints for the user to sign in at, opened as it shows; none
    /// where it opens it itself.
    sign_in: &'static str,
    /// What to say to keys that aren't the user's.
    only_you: &'static str,
    /// What an agent or a command has it do: at once, as it changes nothing, and once the user
    /// says yes. The rest is the user's alone.
    reads: &'static [&'static str],
    acts: &'static [&'static str],
    /// How they find out what came of it.
    pub after: &'static str,
}

pub const VPN: Cli = Cli {
    key: "vpn",
    name: "vpn-cli",
    program: "vpn",
    oldest: [3, 0, 0],
    install: "curl -fsSL https://raw.githubusercontent.com/alexcolls/vpn-cli/main/install.sh | sh",
    sign_in: "https://login.tailscale.com/",
    only_you: "Only you turn a VPN on or off: keys from agents and Kwami don't reach it",
    reads: &["list", "status", "stats", "check"],
    acts: &["connect", "disconnect"],
    after: "quantika-cli vpn status says which VPN is on.",
};

pub const VPN_USAGE: &str = "vpn COMMAND …   has vpn-cli, in the Quantika this terminal is in:
    list [NAME] | status | stats | check   say what they find, as JSON with --json
    connect [NAME] [--country XX] [--goal speed|privacy] | disconnect [NAME]
                                ask the user in a new pane, and don't wait: status says
                                what came of it. The rest of vpn-cli is the user's to run.";

/// How long a command that only reads may take, in seconds.
const READS: &str = "120";
/// The most characters in what the user is asked to run, so that it all shows.
const ASKED: usize = 200;

impl Cli {
    /// The one whose pane is `key`'s.
    pub fn of(key: &str) -> Option<&'static Cli> {
        (key == VPN.key).then_some(&VPN)
    }

    /// Whether `args`, which an agent or a command asks for, wait for the user's yes; or why they
    /// don't run.
    pub fn waits(&self, args: &[String]) -> Result<bool, String> {
        let first = args.first().map_or("", String::as_str);
        if self.reads.contains(&first) {
            // An option may do more than read: `stats --forget` deletes them.
            let option = |arg: &&String| arg.starts_with('-') && *arg != "--json";
            return match args[1..].iter().find(option) {
                Some(option) => Err(format!("{first} takes no {option} here")),
                None => Ok(false),
            };
        }
        if !self.acts.contains(&first) {
            return Err(format!(
                "Not run: only {} are for commands and agents. The rest of {} is for the user, \
                 in its pane or a terminal",
                [self.reads, self.acts].concat().join(", "),
                self.name
            ));
        }
        match self.words(args).chars().count() > ASKED {
            true => Err("Not run: that's too long to ask the user".into()),
            false => Ok(true),
        }
    }

    /// `args` as the user is asked about them: one with anything but plain letters is quoted,
    /// and what wouldn't show, or would move the text around it, is spelled out.
    fn words(&self, args: &[String]) -> String {
        let plain = |c: char| c.is_ascii_alphanumeric() || "-_./:=@".contains(c);
        let word = |arg: &String| match !arg.is_empty() && arg.chars().all(plain) {
            true => arg.clone(),
            false => format!("{arg:?}"),
        };
        let words = std::iter::once(self.program.to_owned()).chain(args.iter().map(word));
        words.collect::<Vec<_>>().join(" ")
    }

    /// What the program says to `args`, which only read, with no terminal to ask anything on.
    pub fn read(&self, args: &[String], path: &str) -> Result<String, String> {
        let program = find(self, path).ok_or_else(|| {
            format!(
                "{} isn't here, or is too old: its pane installs it",
                self.name
            )
        })?;
        let out = Command::new("setsid")
            .args(["-w", "timeout", READS])
            .arg(program)
            .args(args)
            .env("PATH", path)
            .env("NO_COLOR", "1")
            .stdin(Stdio::null())
            .output()
            .map_err(|err| format!("can't run {}: {err}", self.name))?;
        let said = [&out.stdout[..], &out.stderr[..]].concat();
        let said = String::from_utf8_lossy(&said).trim().to_owned();
        match out.status.success() {
            true => Ok(said),
            false if said.is_empty() => Err(format!("{} failed: {}", self.name, out.status)),
            false => Err(said),
        }
    }
}

const LIVE: &str = "A live run is trading: a new address can drop its connection, and a venue that \
                    only knows your usual one may refuse its orders.";

/// Runs `$1` with `sh -c`, the rest its arguments. One that fails leaves what it said on screen
/// until Enter.
const RUN: &str = r#"script=$1
shift
sh -c "$script" sh "$@" && exit
printf '\nThat failed. Press Enter to go back.\n'
read -r _"#;

/// Runs its arguments, and leaves what they said on screen until Enter.
const SHOW: &str = r#""$@" && printf '\nPress Enter to go back.\n' && read -r _"#;

/// What Enter or y does, once asked.
#[derive(Clone, Debug, PartialEq)]
enum Then {
    Install,
    /// The program, where it was found.
    Open(PathBuf),
    /// The program with what an agent or a command asked of it. Only y does it, as Enter may have
    /// been meant for another pane.
    Run(PathBuf, Vec<String>),
}

enum Now {
    /// Looks for the program, or is about to.
    Looks(Option<Receiver<Option<PathBuf>>>),
    /// Waits for the user's yes, to what the question says.
    Asks(Then, String),
    /// By its number in `Shared::terms`.
    Runs(u64, Then),
    /// Says this, until Enter opens the program.
    Rests(String),
}

pub struct Companion {
    cli: &'static Cli,
    now: Now,
    /// What an agent or a command asks for, until the user answers.
    ask: Option<Vec<String>>,
    /// The addresses opened to sign in at, by the program that runs.
    opened: Vec<String>,
}

impl Companion {
    pub fn new(cli: &'static Cli) -> Companion {
        Companion {
            cli,
            now: Now::Looks(None),
            ask: None,
            opened: Vec::new(),
        }
    }

    /// As `saved` says: with an `ask`, the user is asked whether the program does that. Whoever
    /// opens it, by whatever way, it's only ever what [`Cli::waits`] lets through.
    pub fn open(cli: &'static Cli, saved: &Value) -> Result<Companion, String> {
        let mut pane = Companion::new(cli);
        if !saved["ask"].is_null() {
            let args: Vec<String> = serde_json::from_value(saved["ask"].clone())
                .map_err(|_| "ask is a list of words: [\"connect\"]")?;
            if !cli.waits(&args)? {
                let program = cli.program;
                return Err(format!(
                    "that only reads: run quantika-cli {program} {}",
                    args[0]
                ));
            }
            pane.ask = Some(args);
        }
        Ok(pane)
    }

    /// Whether it asks the user what an agent or a command asked for.
    pub fn asks(&self) -> bool {
        self.ask.is_some()
    }

    fn rest(&mut self, why: &str) {
        self.now = Now::Rests(format!("{why} Enter opens it."));
    }

    fn go(&mut self, then: Then, shared: &mut Shared) {
        let mut command = CommandBuilder::new("/bin/sh");
        command.args(["-c", RUN, "quantika"]);
        match &then {
            Then::Install => command.arg(self.cli.install),
            Then::Open(program) => command.args([Path::new("\"$1\""), program.as_path()]),
            Then::Run(program, args) => {
                command.args([Path::new(SHOW), program.as_path()]);
                command.args(args);
            }
        }
        command.env("PATH", path(shared));
        match shared.terms.run(command) {
            Ok(number) => self.now = Now::Runs(number, then),
            Err(err) => self.rest(&format!("Can't run {}: {err}.", self.cli.name)),
        }
    }

    /// Goes on with what a look for the program found.
    fn found(&mut self, program: Option<PathBuf>, shared: &mut Shared) {
        let cli = self.cli;
        // It changes the address everything goes out from, a live run's orders among it.
        let trades = cli.key == "vpn" && shared.live.is_running();
        if let (Some(program), Some(args)) = (&program, &self.ask) {
            let caution = if trades { LIVE } else { "" };
            let question = format!(
                "{caution}{}An agent or a command asks to run this:\n\n{}\n\ny runs it here; \
                 any other key doesn't.",
                if trades { "\n\n" } else { "" },
                cli.words(args)
            );
            self.now = Now::Asks(Then::Run(program.clone(), args.clone()), question);
            return;
        }
        match program {
            None => {
                let [major, minor, patch] = cli.oldest;
                let question = format!(
                    "This pane is {}, version {major}.{minor}.{patch} or newer, which isn't here. \
                     Its installer is:\n\n{}\n\nEnter or y runs it here; any other key doesn't.",
                    cli.name, cli.install
                );
                self.now = Now::Asks(Then::Install, question);
            }
            Some(program) if trades => {
                let question =
                    format!("{LIVE} Enter or y goes on to your VPNs; any other key doesn't.");
                self.now = Now::Asks(Then::Open(program), question);
            }
            Some(program) => self.go(Then::Open(program), shared),
        }
    }

    fn term<'a>(&self, shared: &'a mut Shared) -> Option<&'a mut Term> {
        match self.now {
            Now::Runs(number, _) => shared.terms.get_mut(number),
            _ => None,
        }
    }
}

impl View for Companion {
    fn key(&self) -> &'static str {
        self.cli.key
    }

    fn title(&self, _: &Shared) -> String {
        let name = super::kind(self.cli.key).map_or("", |kind| kind.name);
        match self.asks() {
            true => format!("{name} · asks you"),
            false => name.to_owned(),
        }
    }

    fn actions(&self) -> &'static [Action] {
        match self.now {
            Now::Asks(Then::Run(..), _) => &[
                ("y Run it", KeyCode::Char('y')),
                ("Esc Don't", KeyCode::Esc),
            ],
            Now::Asks(..) => &[("↵ Go on", KeyCode::Enter), ("Esc Not now", KeyCode::Esc)],
            Now::Rests(_) => &[("↵ Open", KeyCode::Enter)],
            Now::Looks(_) | Now::Runs(..) => &[],
        }
    }

    fn hints(&self, shared: &Shared) -> Option<&'static str> {
        let Now::Runs(number, _) = self.now else {
            return None;
        };
        let scrolls = shared.terms.get(number).is_some_and(Term::scrolls);
        scrolls.then_some(SCROLL_HINTS)
    }

    fn on_key(&mut self, key: KeyEvent, shared: &mut Shared) -> Cmd {
        if shared.from_socket {
            return Cmd::Say(self.cli.only_you.into());
        }
        if let Some(term) = self.term(shared) {
            term.on_key(key);
            return Cmd::None;
        }
        match &self.now {
            Now::Asks(then, _) => {
                let then = then.clone();
                let asked = matches!(then, Then::Run(..));
                match key.code {
                    KeyCode::Enter if asked => {}
                    KeyCode::Enter | KeyCode::Char('y' | 'Y') => {
                        // An installer's yes isn't one to what waits for the program.
                        if asked {
                            self.ask = None;
                        }
                        self.go(then, shared);
                    }
                    _ => {
                        self.ask = None;
                        let why = if asked { "wasn't run" } else { "isn't open" };
                        self.rest(&format!("{} {why}.", self.cli.name));
                    }
                }
            }
            Now::Rests(_) if key.code == KeyCode::Enter => self.now = Now::Looks(None),
            _ => {}
        }
        Cmd::None
    }

    fn on_mouse(&mut self, mouse: MouseEvent, shared: &mut Shared) -> Cmd {
        if shared.from_socket {
            return Cmd::Say(self.cli.only_you.into());
        }
        if let Some(term) = self.term(shared) {
            match mouse.kind {
                MouseEventKind::ScrollUp => term.wheel(true, mouse.column, mouse.row),
                MouseEventKind::ScrollDown => term.wheel(false, mouse.column, mouse.row),
                _ => {}
            }
        }
        Cmd::None
    }

    fn on_paste(&mut self, text: &str, shared: &mut Shared) {
        if let Some(term) = self.term(shared) {
            term.paste(text);
        }
    }

    /// Looks for the program and opens it, and what it says to sign in at; and looks again once
    /// its installer ends.
    fn tend(&mut self, shared: &mut Shared) -> bool {
        match &mut self.now {
            Now::Looks(looks @ None) => {
                let (found, looking) = channel();
                let (cli, path, wake) = (self.cli, path(shared), shared.tx.clone());
                thread::spawn(move || {
                    if found.send(find(cli, &path)).is_ok() {
                        let _ = wake.send(Event::Wake);
                    }
                });
                *looks = Some(looking);
                false
            }
            Now::Looks(Some(looking)) => match looking.try_recv() {
                Ok(program) => {
                    self.found(program, shared);
                    true
                }
                Err(TryRecvError::Disconnected) => {
                    self.now = Now::Looks(None);
                    false
                }
                Err(TryRecvError::Empty) => false,
            },
            Now::Runs(number, then) => {
                if let Some(term) = shared.terms.get(*number) {
                    if !self.cli.sign_in.is_empty() {
                        open_new(self.cli.sign_in, &term.contents(), &mut self.opened);
                    }
                    return false;
                }
                self.opened.clear();
                match then {
                    Then::Install => self.now = Now::Looks(None),
                    Then::Open(_) | Then::Run(..) => {
                        self.rest(&format!("{} has closed.", self.cli.name))
                    }
                }
                true
            }
            // One that started since is said too.
            Now::Asks(Then::Run(..), question)
                if self.cli.key == VPN.key
                    && shared.live.is_running()
                    && !question.starts_with(LIVE) =>
            {
                self.now = Now::Looks(None);
                true
            }
            Now::Asks(..) | Now::Rests(_) => false,
        }
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, focused: bool, shared: &mut Shared) {
        if let Some(term) = self.term(shared) {
            return term.draw(frame, area, focused);
        }
        let looks;
        let (text, color) = match &self.now {
            Now::Asks(_, question) => (question, NOTE),
            Now::Rests(why) => (why, MUTED),
            Now::Looks(_) | Now::Runs(..) => {
                looks = format!("Looking for {}…", self.cli.name);
                (&looks, MUTED)
            }
        };
        let text = Paragraph::new(text.as_str()).style(Style::new().fg(color));
        frame.render_widget(text.wrap(Wrap { trim: false }), area);
    }

    /// Ends the program; what it turned on stays as it is.
    fn close(&mut self, shared: &mut Shared) -> Value {
        if let Now::Runs(number, _) = self.now {
            shared.terms.close(number);
            self.now = Now::Looks(None);
        }
        json!({})
    }
}

/// Opens in the browser the addresses in `text` that start with `start`, but for those `opened`.
fn open_new(start: &str, text: &str, opened: &mut Vec<String>) {
    for url in text
        .split_whitespace()
        .filter(|word| word.starts_with(start))
    {
        if !opened.iter().any(|known| known == url) {
            // Where it can't, the address is still there to click.
            let _ = crate::term::open_url(url);
            opened.push(url.to_owned());
        }
    }
}

/// The PATH the programs are looked for on: the app's, and where their installers put them,
/// should that not be on it. A test's is its own alone: nothing there runs the user's.
pub fn path(shared: &Shared) -> String {
    let set = (shared.terms.env.iter()).find(|(key, _)| key == "PATH");
    if let Some((_, path)) = set {
        return path.clone();
    }
    let path = std::env::var("PATH").unwrap_or_default();
    match std::env::home_dir() {
        Some(home) => {
            let home = home.display();
            format!("{path}:{home}/.local/bin:{home}/.cargo/bin")
        }
        None => path,
    }
}

/// The first of `cli`'s program on `path` that's it, and new enough: another may have its name.
fn find(cli: &Cli, path: &str) -> Option<PathBuf> {
    std::env::split_paths(path)
        .map(|dir| dir.join(cli.program))
        .filter(|program| program.is_file())
        .find(|program| {
            let out = Command::new("timeout")
                .arg("10")
                .arg(program)
                .arg("--version")
                .env("PATH", path)
                .stdin(Stdio::null())
                .stderr(Stdio::null())
                .output();
            out.is_ok_and(|out| fits(cli, &String::from_utf8_lossy(&out.stdout)))
        })
}

/// Whether `said`, by a program asked its version, is `cli`'s: "vpn-cli 3.0.0".
fn fits(cli: &Cli, said: &str) -> bool {
    let mut words = said.split_whitespace();
    let name = words.next().unwrap_or_default();
    let version = words.next().unwrap_or_default();
    // A prerelease's, 3.1.0-rc.1, is taken for the one it comes before.
    let numbers: Vec<u32> = (version.split(['.', '-']).take(3))
        .map_while(|number| number.parse().ok())
        .collect();
    (name == cli.name || name == cli.program) && numbers.len() == 3 && numbers[..] >= cli.oldest[..]
}

#[cfg(test)]
#[path = "../../tests/unit/companion.rs"]
mod tests;
