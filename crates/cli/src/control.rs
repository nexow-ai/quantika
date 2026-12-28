//! The running app's socket, for agents in its terminals. `quantika-cli app VERB …` sends a
//! request there and prints the answer. Each terminal the app starts gets the socket's path as
//! `QUANTIKA_SOCKET`, so an agent's commands reach the Quantika it runs in.
//!
//! One JSON request a line and one JSON answer a line: `{"verb": "state"}` gets
//! `{"ok": true, "text": "…", …}`, or `{"ok": false, "error": "…"}`.

use std::fs::{self, DirBuilder, Permissions};
use std::io::{self, BufRead, BufReader, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::mpsc::{self, Sender, SyncSender};
use std::thread;
use std::time::Duration;

use quantika_run::{account, prices};
use serde_json::{Value, json};

use crate::app::Event;

/// The variable that holds the socket's path, in the app's terminals.
pub const VAR: &str = "QUANTIKA_SOCKET";

/// This app's socket, once it listens: for the terminals it starts.
pub static PATH: OnceLock<PathBuf> = OnceLock::new();

pub const USAGE: &str = "app VERB …   drives the Quantika this terminal is in (QUANTIKA_SOCKET):
    state                       its panes by number, kind and title, the focus and any prompt
    screen [N]                  the text on screen, or in pane N
    commands                    every F1 command, by name, with its keys
    do \"NAME\" [--answer TEXT]   runs an F1 command; TEXT answers the prompt it opens
    keys KEY…                   presses keys: a, !, enter, esc, tab, up, alt+m, ctrl+q, f1…
    keys --text TEXT            types TEXT
    open KIND [JSON] [--new] [--beside N --side left|right|up|down]
                                shows KIND (chart, watchlist, widget, … as Alt+T lists them),
                                as JSON describes it: open chart '{\"symbol\":\"SPY\"}'
    dashboard [NAME] [--new] [--template] [--export FILE] [--import FILE]
                                shows the project's screen NAME, on its top row, or adds it: a
                                desk of the gallery's (Overview, Crypto, Quant Lab, …), one of
                                your templates, or with --new an empty one; --template keeps the
                                one shown for any project, --export saves it to share, --import
                                adds one shared; state lists them, and do \"Close the screen\"
                                and the like do the rest
    focus N | close N | zoom N | turn N | swap N M | split N SIDE [KIND]
    tell N TEXT                 asks the coding agent in pane N TEXT, a line and Enter, once it
                                says it waits: never a shell, nor an agent at work or at a prompt.
                                open claude '{\"prompt\":\"…\"}' starts a new one on a job
  --json prints the answer as it came. A prompt for real money waits for the user, whatever
  is sent.";

/// Where the apps' sockets are: a folder only the user can open.
fn folder() -> PathBuf {
    match std::env::var_os("XDG_RUNTIME_DIR").filter(|dir| !dir.is_empty()) {
        Some(dir) => PathBuf::from(dir).join("quantika"),
        None => crate::session::config_path().with_file_name("sockets"),
    }
}

/// What the app answers a question about real money while another prompt is open there.
pub const BUSY: &str = "another prompt is open in Quantika";
/// And when the user doesn't say yes.
pub const REFUSED: &str = "not let to run: the user didn't type yes in Quantika";

/// Takes the socket away when the app ends.
pub struct Listening(PathBuf);

impl Drop for Listening {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// Listens for requests, each handed to the app as an [`Event::Control`] with where to answer.
pub fn listen(tx: SyncSender<Event>) -> io::Result<Listening> {
    listen_in(&folder(), tx)
}

fn listen_in(dir: &Path, tx: SyncSender<Event>) -> io::Result<Listening> {
    DirBuilder::new().recursive(true).mode(0o700).create(dir)?;
    fs::set_permissions(dir, Permissions::from_mode(0o700))?;
    // Those of apps that ended without taking theirs away.
    for entry in fs::read_dir(dir)?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let ours = name.starts_with("app-") && name.ends_with(".sock");
        if ours && UnixStream::connect(entry.path()).is_err() {
            let _ = fs::remove_file(entry.path());
        }
    }
    let path = dir.join(format!("app-{}.sock", std::process::id()));
    let listener = UnixListener::bind(&path)?;
    let _ = PATH.set(path.clone());
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let tx = tx.clone();
            thread::spawn(move || serve(stream, &tx));
        }
    });
    Ok(Listening(path))
}

fn serve(stream: UnixStream, tx: &SyncSender<Event>) {
    let Ok(mut out) = stream.try_clone() else {
        return;
    };
    let pid = peer(&stream);
    for line in BufReader::new(stream).lines().map_while(Result::ok) {
        let answer = match serde_json::from_str::<Value>(&line) {
            Ok(mut request) => {
                // Who asks, whatever the request says.
                if let Some(request) = request.as_object_mut() {
                    request.insert("pid".into(), pid.map_or(Value::Null, Value::from));
                }
                let (answer, answered) = mpsc::channel();
                if tx.send(Event::Control(request, answer)).is_err() {
                    return;
                }
                answered
                    .recv()
                    .unwrap_or_else(|_| failed("Quantika has quit"))
            }
            Err(err) => failed(&format!("not a JSON request: {err}")),
        };
        if writeln!(out, "{answer}").is_err() {
            return;
        }
    }
}

pub fn failed(why: &str) -> Value {
    json!({"ok": false, "error": why})
}

/// Where an answer goes once it's ready.
pub type Answer = Sender<Value>;

/// Before a command that trades real money runs: the Quantika it was started from asks the user
/// there and waits for their yes. Started from none, it asks on the terminal it runs in, and with
/// none, it doesn't run.
pub fn allow(what: &str) -> Result<(), String> {
    eprintln!("This trades real money: it waits for the user's yes");
    if let Some(answer) = ask_own(&json!({"verb": "confirm", "what": what})) {
        return said(answer).map(drop);
    }
    let asks = format!("{what} trades real money. Type yes to run it: ");
    let no_one = format!(
        "{what} trades real money, and there's no one to say yes: run it in Quantika or in a \
         terminal"
    );
    ask_on(Path::new("/dev/tty"), &asks, &no_one)
}

/// Runs `command` on the accounts of virtual money, and returns what it says. The Quantika it was
/// started from does it, which may write them where a Claude pane's sandbox can't, and asks the
/// user for a yes if an account needs one. Started from none, it's done here, and asked on the
/// terminal it runs in.
pub fn trade(command: &str, args: &[String]) -> Result<String, String> {
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        let usage = match command {
            "account" => account::ACCOUNT_USAGE,
            "orders" => account::ORDERS_USAGE,
            "close" => account::CLOSE_USAGE,
            _ => account::ORDER_USAGE,
        };
        return Ok(format!("usage: quantika-cli {usage}"));
    }
    let who = match std::env::var("QUANTIKA_WHO") {
        Ok(who) => who,
        Err(_) if std::env::var_os("CLAUDECODE").is_some() => "claude".to_owned(),
        Err(_) => "command".to_owned(),
    };
    let request = json!({"verb": "trade", "command": command, "args": args, "who": who});
    if let Some(answer) = ask_own(&request) {
        return said(answer);
    }
    let ask = |what: &str| {
        let no_one =
            format!("there's no one to type yes to {what}: run it in Quantika or in a terminal");
        let asks = format!("Type yes to {what}: ");
        ask_on(Path::new("/dev/tty"), &asks, &no_one).map(|()| true)
    };
    account::run(&prices::folder(), command, args, &who, Some(&ask))
}

/// Has the program of `key`'s pane do `args`, and returns what it says, or that the user is asked
/// first. The Quantika it was started from does it, where the program's folder isn't hidden.
pub fn companion(key: &str, usage: &str, args: &[String]) -> Result<String, String> {
    if args.is_empty() || args.iter().any(|arg| arg == "--help" || arg == "-h") {
        return Ok(format!("usage: quantika-cli {usage}"));
    }
    match ask_own(&json!({"verb": key, "args": args})) {
        Some(answer) => said(answer),
        None => Err(format!(
            "quantika-cli {key} works in a pane of Quantika. Anywhere else, run {key} itself"
        )),
    }
}

/// What an answer says, or why it's not one.
fn said(answer: Value) -> Result<String, String> {
    match answer["ok"].as_bool() {
        Some(true) => Ok(answer["text"].as_str().unwrap_or_default().to_owned()),
        _ => Err(answer["error"].as_str().unwrap_or(REFUSED).to_owned()),
    }
}

/// What the Quantika this was started from, however far down, answers `request` once no other
/// prompt is open there. Every one running is asked, not only the one QUANTIKA_SOCKET names, which
/// an agent could unset. None if it was started from none.
fn ask_own(request: &Value) -> Option<Value> {
    for path in sockets() {
        loop {
            // A socket left by an app that ended, or one that can't be asked: the next.
            let Ok(answer) = ask_at(&path, request) else {
                break;
            };
            match answer["error"].as_str() {
                Some(BUSY) => thread::sleep(Duration::from_secs(1)),
                // An app older than the request doesn't know it, nor whether it's its own.
                Some(NOT_MINE) => break,
                Some(why) if why.starts_with("no verb") => break,
                _ => return Some(answer),
            }
        }
    }
    None
}

/// What an app answers a command that none of its terminals or programs started.
pub const NOT_MINE: &str = "not started from this Quantika";

/// Every app's socket: in this user's folder, and in the one their login gives them, should
/// XDG_RUNTIME_DIR be unset or changed. QUANTIKA_SOCKET's first, if it's set.
fn sockets() -> Vec<PathBuf> {
    let mut dirs = vec![folder()];
    if let Ok(me) = fs::metadata("/proc/self") {
        dirs.push(PathBuf::from(format!("/run/user/{}/quantika", me.uid())));
    }
    let mut paths: Vec<PathBuf> = std::env::var_os(VAR)
        .map(PathBuf::from)
        .into_iter()
        .collect();
    for entry in dirs
        .iter()
        .filter_map(|dir| fs::read_dir(dir).ok())
        .flatten()
        .flatten()
    {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with("app-") && name.ends_with(".sock") {
            paths.push(entry.path());
        }
    }
    // The same socket twice, through two names of its folder, would be asked twice.
    let mut seen = Vec::new();
    paths.retain(|path| {
        let real = fs::canonicalize(path).unwrap_or_else(|_| path.clone());
        let new = !seen.contains(&real);
        seen.push(real);
        new
    });
    paths
}

/// Asks on `tty`, the terminal the command runs in, for a typed yes to what `asks` says, or fails
/// with `no_one` where there's none to ask on.
fn ask_on(tty: &Path, asks: &str, no_one: &str) -> Result<(), String> {
    let no_one = || no_one.to_owned();
    // Apart: on a file, as in tests, the prompt goes after what's read.
    let mut out = fs::OpenOptions::new()
        .append(true)
        .open(tty)
        .map_err(|_| no_one())?;
    let input = fs::File::open(tty).map_err(|_| no_one())?;
    write!(out, "{asks}").map_err(|_| no_one())?;
    let mut line = String::new();
    BufReader::new(input)
        .read_line(&mut line)
        .map_err(|_| no_one())?;
    match line.trim() {
        "yes" => Ok(()),
        _ => Err("not run: yes wasn't typed".to_owned()),
    }
}

/// Whether process `pid` is `from`, or was started by it however far down: from its parents in
/// /proc. A process whose parent ended is taken by another, and isn't `from`'s any more.
pub fn descends(mut pid: u32, from: u32) -> bool {
    for _ in 0..256 {
        if pid == from {
            return true;
        }
        if pid <= 1 {
            return false;
        }
        let Ok(stat) = fs::read_to_string(format!("/proc/{pid}/stat")) else {
            return false;
        };
        // After its name, which may hold spaces and parentheses: its state, then its parent.
        let parent = stat
            .rsplit_once(')')
            .and_then(|(_, rest)| rest.split_whitespace().nth(1))
            .and_then(|parent| parent.parse().ok());
        match parent {
            Some(parent) => pid = parent,
            None => return false,
        }
    }
    false
}

/// The process on the other end of `stream`, as the kernel says: what it sends can't change it.
fn peer(stream: &UnixStream) -> Option<u32> {
    let mut cred = libc::ucred {
        pid: 0,
        uid: 0,
        gid: 0,
    };
    let mut len = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
    // SAFETY: SO_PEERCRED writes one ucred, which `cred` is, and `len` says so.
    let done = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            (&raw mut cred).cast(),
            &raw mut len,
        )
    };
    (done == 0)
        .then(|| u32::try_from(cred.pid).ok())
        .flatten()
        .filter(|&pid| pid > 0)
}

pub fn command(args: &[String]) -> Result<(), String> {
    if args.is_empty() || matches!(args[0].as_str(), "-h" | "--help" | "help") {
        println!("quantika-cli {USAGE}");
        return Ok(());
    }
    let raw = args.iter().any(|arg| arg == "--json");
    let args: Vec<String> = args
        .iter()
        .filter(|arg| *arg != "--json")
        .cloned()
        .collect();
    let answer = ask(&request(&args)?)?;
    if raw {
        println!("{answer}");
    } else if let Some(text) = answer["text"].as_str() {
        println!("{text}");
    }
    match answer["ok"].as_bool() {
        Some(true) => Ok(()),
        _ => Err(answer["error"].as_str().unwrap_or("no answer").to_owned()),
    }
}

/// Sends `request` to the app whose socket `QUANTIKA_SOCKET` names, and waits for its answer.
pub fn ask(request: &Value) -> Result<Value, String> {
    let path = std::env::var_os(VAR)
        .ok_or_else(|| format!("{VAR} isn't set: app commands work in a Quantika terminal pane"))?;
    ask_at(Path::new(&path), request)
}

/// The folders the other Quantikas running have open, as each says. One that doesn't answer
/// in 2 s is left out.
pub fn open_roots() -> Vec<PathBuf> {
    if cfg!(test) {
        return Vec::new(); // Never the user's own.
    }
    let own = PATH.get().and_then(|own| fs::canonicalize(own).ok());
    let others = sockets()
        .into_iter()
        .filter(|path| fs::canonicalize(path).ok() != own);
    let root = |path: PathBuf| -> Option<PathBuf> {
        let said = soon(&path, &json!({"verb": "state"}))?;
        said["root"].as_str().map(PathBuf::from)
    };
    others.filter_map(root).collect()
}

/// Brings the glass screen that's open to the front, with the project in `root` if one is given.
/// Returns whether there was one to: the terminal's apps say no.
pub fn show(root: Option<&Path>) -> bool {
    let request = json!({"verb": "show", "root": root});
    let shown = |path: &PathBuf| soon(path, &request).is_some_and(|said| said["ok"] == true);
    sockets().iter().any(shown)
}

/// What the Quantika at `path` answers `request`, unless it takes too long.
fn soon(path: &Path, request: &Value) -> Option<Value> {
    let mut stream = UnixStream::connect(path).ok()?;
    let wait = std::time::Duration::from_secs(2);
    stream.set_read_timeout(Some(wait)).ok()?;
    writeln!(stream, "{request}").ok()?;
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line).ok()?;
    serde_json::from_str(&line).ok()
}

pub fn ask_at(path: &Path, request: &Value) -> Result<Value, String> {
    let text = |err: io::Error| format!("can't reach Quantika at {}: {err}", path.display());
    let mut stream = UnixStream::connect(path).map_err(text)?;
    writeln!(stream, "{request}").map_err(text)?;
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line).map_err(text)?;
    serde_json::from_str(&line).map_err(|_| "Quantika closed the connection".to_owned())
}

/// The request `app` `args` make.
pub fn request(args: &[String]) -> Result<Value, String> {
    let (verb, rest) = args
        .split_first()
        .ok_or_else(|| format!("which verb?\n{USAGE}"))?;
    let number = |at: usize| -> Result<u64, String> {
        let text = rest
            .get(at)
            .ok_or_else(|| format!("{verb} which pane? a number"))?;
        text.parse()
            .map_err(|_| format!("{text:?} isn't a pane number"))
    };
    let option = |name: &str| -> Option<&String> {
        let at = rest.iter().position(|arg| arg == name)?;
        rest.get(at + 1)
    };
    Ok(match verb.as_str() {
        "state" | "commands" => json!({"verb": verb}),
        "screen" => match rest.first() {
            Some(_) => json!({"verb": verb, "pane": number(0)?}),
            None => json!({"verb": verb}),
        },
        "do" => {
            let name = rest
                .first()
                .ok_or("do which command? `app commands` lists them")?;
            json!({"verb": verb, "name": name, "answer": option("--answer")})
        }
        "keys" => match option("--text") {
            Some(text) => json!({"verb": verb, "text": text}),
            None if rest.is_empty() => return Err("keys which keys? enter, alt+m, a…".into()),
            None => json!({"verb": verb, "keys": rest}),
        },
        "open" => {
            let kind = rest
                .first()
                .ok_or("open which kind? chart, watchlist, widget…")?;
            let state = match rest.get(1).filter(|arg| !arg.starts_with("--")) {
                Some(text) => serde_json::from_str::<Value>(text)
                    .ok()
                    .filter(Value::is_object)
                    .ok_or_else(|| format!("{text:?} isn't a JSON object"))?,
                None => json!({}),
            };
            let beside = match option("--beside") {
                Some(text) => Some(text.parse::<u64>().map_err(|_| "--beside a pane number")?),
                None => None,
            };
            json!({
                "verb": verb, "kind": kind, "state": state, "new": rest.contains(&"--new".into()),
                "beside": beside, "side": option("--side"),
            })
        }
        "dashboard" => {
            // Its name's words: neither a flag nor a flag's file.
            let files = ["--export", "--import"];
            let name: Vec<&str> = (rest.iter().enumerate())
                .filter(|(at, arg)| {
                    let file = at
                        .checked_sub(1)
                        .is_some_and(|at| files.contains(&rest[at].as_str()));
                    !arg.starts_with("--") && !file
                })
                .map(|(_, arg)| arg.as_str())
                .collect();
            let name = (!name.is_empty()).then(|| name.join(" "));
            json!({
                "verb": verb, "name": name, "new": rest.contains(&"--new".into()),
                "template": rest.contains(&"--template".into()),
                "export": option("--export"), "import": option("--import"),
            })
        }
        "focus" | "close" | "zoom" | "turn" => json!({"verb": verb, "pane": number(0)?}),
        "tell" => {
            let text = rest
                .get(1..)
                .filter(|words| !words.is_empty())
                .ok_or("tell it what?")?;
            json!({"verb": verb, "pane": number(0)?, "text": text.join(" ")})
        }
        "swap" => json!({"verb": verb, "pane": number(0)?, "with": number(1)?}),
        "split" => {
            let side = rest
                .get(1)
                .ok_or("split to which side? left, right, up or down")?;
            json!({"verb": verb, "pane": number(0)?, "side": side, "kind": rest.get(2)})
        }
        other => return Err(format!("no verb {other}\n{USAGE}")),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(text: &str) -> Vec<String> {
        text.split_whitespace().map(str::to_owned).collect()
    }

    #[test]
    fn every_verb_makes_a_request_and_a_wrong_one_says_why() {
        for (args, expected) in [
            ("state", json!({"verb": "state"})),
            ("commands", json!({"verb": "commands"})),
            ("screen", json!({"verb": "screen"})),
            ("screen 2", json!({"verb": "screen", "pane": 2})),
            (
                "keys alt+m right enter",
                json!({"verb": "keys", "keys": ["alt+m", "right", "enter"]}),
            ),
            ("focus 3", json!({"verb": "focus", "pane": 3})),
            (
                "dashboard",
                json!({"verb": "dashboard", "name": null, "new": false, "template": false,
                    "export": null, "import": null}),
            ),
            (
                "dashboard Quant Lab --new --export a.json",
                json!({"verb": "dashboard", "name": "Quant Lab", "new": true, "template": false,
                    "export": "a.json", "import": null}),
            ),
            (
                "tell 2 add tests",
                json!({"verb": "tell", "pane": 2, "text": "add tests"}),
            ),
            ("close 1", json!({"verb": "close", "pane": 1})),
            ("zoom 2", json!({"verb": "zoom", "pane": 2})),
            ("turn 2", json!({"verb": "turn", "pane": 2})),
            ("swap 1 2", json!({"verb": "swap", "pane": 1, "with": 2})),
            (
                "split 1 down",
                json!({"verb": "split", "pane": 1, "side": "down", "kind": null}),
            ),
            (
                "split 1 right chart",
                json!({"verb": "split", "pane": 1, "side": "right", "kind": "chart"}),
            ),
        ] {
            assert_eq!(request(&words(args)).unwrap(), expected, "{args}");
        }
        let given = |args: &[&str]| {
            request(&args.iter().map(|arg| arg.to_string()).collect::<Vec<_>>()).unwrap()
        };
        assert_eq!(
            given(&["do", "Open a chart", "--answer", "SPY 1d"]),
            json!({"verb": "do", "name": "Open a chart", "answer": "SPY 1d"})
        );
        assert_eq!(
            given(&["keys", "--text", "SPY 700"]),
            json!({"verb": "keys", "text": "SPY 700"})
        );
        assert_eq!(
            given(&[
                "open",
                "chart",
                r#"{"symbol":"SPY"}"#,
                "--beside",
                "1",
                "--side",
                "down"
            ]),
            json!({"verb": "open", "kind": "chart", "state": {"symbol": "SPY"}, "new": false,
                   "beside": 1, "side": "down"})
        );
        assert_eq!(given(&["open", "widget", "--new"])["new"], true);
        for (args, why) in [
            ("", "which verb"),
            ("fly", "no verb fly"),
            ("focus", "which pane"),
            ("focus two", "isn't a pane number"),
            ("swap 1", "which pane"),
            ("keys", "which keys"),
            ("do", "which command"),
            ("open", "which kind"),
            ("open chart [1]", "isn't a JSON object"),
            ("open chart --beside one", "--beside a pane number"),
            ("split 1", "which side"),
        ] {
            let said = request(&words(args)).unwrap_err();
            assert!(said.contains(why), "{args:?}: {said}");
        }
    }

    #[test]
    fn a_request_reaches_the_app_through_a_folder_only_the_user_opens() {
        let dir = std::env::temp_dir().join(format!("quantika-control-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        // One left by an app that crashed, and a file that isn't one of ours.
        fs::create_dir_all(&dir).unwrap();
        drop(UnixListener::bind(dir.join("app-1.sock")).unwrap());
        fs::write(dir.join("notes"), "kept").unwrap();
        let (tx, rx) = mpsc::sync_channel(4);
        let listening = listen_in(&dir, tx).unwrap();
        let mode = fs::metadata(&dir).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o700);
        assert!(!dir.join("app-1.sock").exists() && dir.join("notes").exists());

        let app = thread::spawn(move || {
            let Ok(Event::Control(request, answer)) = rx.recv() else {
                panic!("a request comes");
            };
            answer
                .send(json!({"ok": true, "text": request["verb"], "pid": request["pid"]}))
                .unwrap();
            // The app quits with this one unanswered.
            let _ = rx.recv();
        });
        // Who asks is the kernel's to say, not the request's.
        let answer = ask_at(&listening.0, &json!({"verb": "state", "pid": 1})).unwrap();
        assert_eq!(answer["text"], "state");
        assert_eq!(answer["pid"], std::process::id());
        let gone = ask_at(&listening.0, &json!({"verb": "state"})).unwrap();
        assert_eq!(gone["error"], "Quantika has quit");
        app.join().unwrap();

        let mut stream = UnixStream::connect(&listening.0).unwrap();
        writeln!(stream, "nope").unwrap();
        let mut line = String::new();
        BufReader::new(stream).read_line(&mut line).unwrap();
        assert!(line.contains("not a JSON request"), "{line}");

        let path = listening.0.clone();
        drop(listening);
        assert!(!path.exists(), "taken away when the app ends");
        assert!(
            ask_at(&path, &json!({"verb": "state"}))
                .unwrap_err()
                .contains("can't reach")
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn real_money_asks_whoever_started_it_and_with_no_one_it_doesnt_run() {
        // A process and its own: however far down, and not the other way.
        let me = std::process::id();
        let mut child = std::process::Command::new("sh")
            .args(["-c", "sleep 30"])
            .spawn()
            .unwrap();
        assert!(descends(child.id(), me) && descends(me, me));
        assert!(!descends(me, child.id()) && !descends(1, me));
        assert!(!descends(u32::MAX, me), "a process that isn't there");
        child.kill().unwrap();
        child.wait().unwrap();

        // Started from no Quantika: its terminal is asked, and with none it doesn't run.
        let dir = std::env::temp_dir().join(format!("quantika-tty-{me}"));
        fs::create_dir_all(&dir).unwrap();
        let none = ask_on(&dir.join("none"), "Type yes: ", "there's no one to say yes");
        assert_eq!(none.unwrap_err(), "there's no one to say yes");
        let tty = dir.join("tty");
        for (typed, runs) in [
            ("yes\n", true),
            (" yes \n", true),
            ("y\n", false),
            ("", false),
        ] {
            fs::write(&tty, typed).unwrap();
            let said = ask_on(&tty, "Type yes: ", "there's no one to say yes");
            assert_eq!(said.is_ok(), runs, "{typed:?}");
            let shown = fs::read_to_string(&tty).unwrap();
            assert!(shown.ends_with("Type yes: "), "{shown}");
        }
        fs::remove_dir_all(&dir).unwrap();
    }
}
