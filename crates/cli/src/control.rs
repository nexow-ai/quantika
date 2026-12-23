//! The running app's socket, for agents in its terminals. `quantika-cli app VERB …` sends a
//! request there and prints the answer. Each terminal the app starts gets the socket's path as
//! `QUANTIKA_SOCKET`, so an agent's commands reach the Quantika it runs in.
//!
//! One JSON request a line and one JSON answer a line: `{"verb": "state"}` gets
//! `{"ok": true, "text": "…", …}`, or `{"ok": false, "error": "…"}`.

use std::fs::{self, DirBuilder, Permissions};
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::mpsc::{self, Sender, SyncSender};
use std::thread;
use std::time::Duration;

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
    for line in BufReader::new(stream).lines().map_while(Result::ok) {
        let answer = match serde_json::from_str::<Value>(&line) {
            Ok(request) => {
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

/// Before a command that trades real money runs in a Quantika terminal, where an agent may have
/// run it: asks the user there, and waits for their yes. Outside one, the user ran it. Errs
/// unless they said yes, or when that Quantika can't be asked.
pub fn allow(what: &str) -> Result<(), String> {
    let Some(path) = std::env::var_os(VAR) else {
        return Ok(());
    };
    eprintln!("This trades real money: asking the user in Quantika to type yes");
    let request = json!({"verb": "confirm", "what": what});
    loop {
        let answer = ask_at(Path::new(&path), &request)?;
        match (answer["ok"].as_bool(), answer["error"].as_str()) {
            (Some(true), _) => return Ok(()),
            (_, Some(BUSY)) => thread::sleep(Duration::from_secs(1)),
            (_, error) => return Err(error.unwrap_or(REFUSED).to_owned()),
        }
    }
}

/// `quantika-cli app …`: sends `args` to the app this terminal is in, and prints its answer.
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
                .send(json!({"ok": true, "text": request["verb"]}))
                .unwrap();
            // The app quits with this one unanswered.
            let _ = rx.recv();
        });
        let answer = ask_at(&listening.0, &json!({"verb": "state"})).unwrap();
        assert_eq!(answer["text"], "state");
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
}
