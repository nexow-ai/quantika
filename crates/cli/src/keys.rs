//! Keys to the venues' accounts, kept outside every project, in `~/.config/quantika/keys`, a
//! folder only the user opens; and a project's connections, in its `quantika.json`, which name
//! the keys it uses. A quantika-cli in a project puts them in the variables the venues read.

use std::fs::{self, DirBuilder, OpenOptions};
use std::io::{self, BufRead, IsTerminal, Read, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;

use serde_json::{Value, json};

pub const USAGE: &str =
    "keys [set NAME --venue VENUE [--key KEY] [--secret-file FILE] [--use test|live] | remove NAME]
         Keys to the venues' accounts, kept in ~/.config/quantika/keys, outside every project:
         lists them, never their secrets. set asks for the key, and for the secret without
         showing it, or takes it from FILE, as Binance's Ed25519 private key. The key is the API
         key for binance and alpaca, and the account for oanda and hyperliquid. For elevenlabs,
         Kwami's voice, the secret is the API key and the key a voice ID, or none for LEX's. For
         cartesia, deepgram, openai and gemini, its other voices, the secret is the API key. A
         project's quantika.json names those it uses, for its test accounts and its live ones,
         which --use writes there:
         {\"connections\": {\"binance\": {\"test\": \"NAME\", \"live\": \"NAME\"},
                          \"ibkr\": {\"address\": \"127.0.0.1:4002\", \"account\": \"DU1\"}}}
         The live keys are used for live --mainnet only, and a variable already set wins.";

/// The venues whose keys are kept here; IBKR's Gateway holds its own login. ElevenLabs' is
/// Kwami's voice's.
const VENUES: [&str; 9] = [
    "binance",
    "alpaca",
    "hyperliquid",
    "oanda",
    "elevenlabs",
    "cartesia",
    "deepgram",
    "openai",
    "gemini",
];

/// The project file that names the keys it uses.
pub const FILE: &str = "quantika.json";

/// The variables this process set from a project's connections: the programs it starts for
/// others, terminals and widgets, go without them.
pub static APPLIED: OnceLock<Vec<&'static str>> = OnceLock::new();

/// Where the keys are: a folder only the user opens.
pub fn folder() -> PathBuf {
    crate::session::config_path().with_file_name("keys")
}

/// A key: its venue, its public part, and the file with its secret.
#[derive(Debug, PartialEq)]
struct Key {
    venue: String,
    key: String,
    secret: PathBuf,
}

fn named(name: &str) -> Result<(), String> {
    let allowed = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    match !name.is_empty() && name.chars().all(allowed) {
        true => Ok(()),
        false => Err(format!(
            "{name:?} isn't a key's name: letters, digits, - and _"
        )),
    }
}

fn read(keys: &Path, name: &str) -> Result<Key, String> {
    named(name)?;
    let dir = keys.join(name);
    let text = |file: &str| fs::read_to_string(dir.join(file)).map(|text| text.trim().to_owned());
    let venue = text("venue").map_err(|_| {
        format!("no key {name}: quantika-cli keys set {name} --venue VENUE makes it")
    })?;
    Ok(Key {
        venue,
        key: text("key").unwrap_or_default(),
        secret: dir.join("secret"),
    })
}

/// `quantika-cli keys …`.
pub fn command(args: &[String]) -> Result<(), String> {
    let keys = folder();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        [] => {
            print!("{}", list(&keys));
            Ok(())
        }
        ["-h" | "--help" | "help"] => {
            println!("quantika-cli {USAGE}");
            Ok(())
        }
        ["remove", name] => {
            read(&keys, name)?;
            fs::remove_dir_all(keys.join(name)).map_err(|err| format!("{name}: {err}"))?;
            println!("Removed {name}");
            Ok(())
        }
        ["set", name, ref rest @ ..] => {
            let option = |flag: &str| {
                let at = rest.iter().position(|word| *word == flag)?;
                rest.get(at + 1).copied()
            };
            let venue = option("--venue")
                .ok_or_else(|| format!("set {name} --venue what? {}", VENUES.join(", ")))?;
            let key = match option("--key") {
                Some(key) => key.to_owned(),
                None => ask(&format!("{}: ", asked(venue).0), true)?,
            };
            let secret = match option("--secret-file") {
                Some(file) => fs::read(file).map_err(|err| format!("{file}: {err}"))?,
                // Its secret is a file, too long to type, unless it's piped in.
                None if venue == "binance" && io::stdin().is_terminal() => {
                    let typed = ask(&format!("{}: ", asked(venue).1), true)?;
                    let file = crate::welcome::expand(typed.trim(), &crate::welcome::home());
                    fs::read(&file).map_err(|err| format!("{}: {err}", file.display()))?
                }
                None => ask(&format!("{}, not shown: ", asked(venue).1), false)?.into_bytes(),
            };
            let using = option("--use");
            if using.is_some_and(|which| !["test", "live"].contains(&which)) {
                return Err("--use what? test or live".into());
            }
            set(&keys, name, venue, &key, &secret)?;
            println!("Saved {name}, for {venue}");
            if let Some(which) = using {
                let here = std::env::current_dir().map_err(|err| err.to_string())?;
                let root = project(&here).unwrap_or(here);
                uses(&root, venue, which, name)?;
                println!("This project uses it as its {which} account");
            }
            Ok(())
        }
        _ => Err(format!("usage: quantika-cli {USAGE}")),
    }
}

/// The keys' names, sorted.
fn names(keys: &Path) -> Vec<String> {
    let mut names: Vec<String> = (fs::read_dir(keys).into_iter().flatten().flatten())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// Kwami's voice: the first ElevenLabs key by name, its API key, and the voice picked in the Kwami
/// pane, else the key's, else the default. None without a key.
pub fn voice() -> Option<(String, String)> {
    let keys = folder();
    let key = (names(&keys).iter())
        .filter_map(|name| read(&keys, name).ok())
        .find(|key| key.venue == "elevenlabs")?;
    let secret = fs::read_to_string(&key.secret).ok()?.trim().to_owned();
    let named = (!key.key.is_empty()).then_some(key.key);
    let voice =
        (crate::face::settings().voice.or(named)).unwrap_or_else(|| crate::voice::VOICE.to_owned());
    (!secret.is_empty()).then_some((secret, voice))
}

/// The secret of `venue`'s first key by name, if there is one.
pub fn secret(venue: &str) -> Option<String> {
    let keys = folder();
    let key = (names(&keys).iter())
        .filter_map(|name| read(&keys, name).ok())
        .find(|key| key.venue == venue)?;
    let secret = fs::read_to_string(&key.secret).ok()?.trim().to_owned();
    (!secret.is_empty()).then_some(secret)
}

/// The keys by name, with their venues and the start of their public parts, never a secret.
fn list(keys: &Path) -> String {
    let mut out = String::new();
    for name in names(keys) {
        if let Ok(key) = read(keys, &name) {
            let shown: String = key.key.chars().take(4).collect();
            let shown = if key.key.chars().count() > 4 {
                shown + "…"
            } else {
                shown
            };
            out += &format!("{name:<20} {:<12} {shown}\n", key.venue);
        }
    }
    if out.is_empty() {
        out = "No keys yet: quantika-cli keys set NAME --venue binance\n".into();
    }
    out
}

/// Saves key `name`, of `venue`: folders only the user opens, and files only they read.
fn set(keys: &Path, name: &str, venue: &str, key: &str, secret: &[u8]) -> Result<(), String> {
    named(name)?;
    if !VENUES.contains(&venue) {
        return Err(format!("no venue {venue:?}: {}", VENUES.join(", ")));
    }
    let wrong = |err: io::Error| format!("{}: {err}", keys.display());
    let dir = keys.join(name);
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&dir)
        .map_err(wrong)?;
    for (file, bytes) in [
        ("venue", venue.as_bytes()),
        ("key", key.as_bytes()),
        ("secret", secret),
    ] {
        let mut out = (OpenOptions::new().write(true).create(true).truncate(true))
            .mode(0o600)
            .open(dir.join(file))
            .map_err(wrong)?;
        out.write_all(bytes).map_err(wrong)?;
    }
    Ok(())
}

/// A line typed in answer to `question`, shown as it's typed only if `shown`; or, with no
/// terminal, all that comes in.
fn ask(question: &str, shown: bool) -> Result<String, String> {
    let wrong = |err: io::Error| err.to_string();
    if !io::stdin().is_terminal() {
        let mut text = String::new();
        io::stdin().read_to_string(&mut text).map_err(wrong)?;
        return Ok(text.trim().to_owned());
    }
    eprint!("{question}");
    let stty = |arg: &str| {
        Command::new("stty")
            .arg(arg)
            .stdin(Stdio::inherit())
            .status()
    };
    if !shown {
        stty("-echo").map_err(wrong)?;
    }
    let mut line = String::new();
    let read = io::stdin().lock().read_line(&mut line);
    if !shown {
        let _ = stty("echo");
        eprintln!();
    }
    read.map_err(wrong)?;
    Ok(line.trim().to_owned())
}

/// The project the folder `dir` is in: the nearest with a `quantika.json`, or data of its own,
/// short of the home folder.
pub fn project(dir: &Path) -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    (dir.ancestors())
        .take_while(|dir| Some(*dir) != home.as_deref() && dir.parent().is_some())
        .find(|dir| dir.join(FILE).is_file() || dir.join(quantika_data::PROJECT_HOME).is_dir())
        .map(Path::to_owned)
}

/// What `venue`'s key and its secret are, to ask for them.
fn asked(venue: &str) -> (&'static str, &'static str) {
    match venue {
        "binance" => ("The API key", "The file with its Ed25519 private key"),
        "alpaca" => ("The API key ID", "Its secret key"),
        "oanda" => (
            "The account, as 101-004-1234567-001",
            "Its personal access token",
        ),
        "hyperliquid" => (
            "The account's address, 0x and on",
            "The private key of its API wallet",
        ),
        _ => ("The key, or Enter for none", "The secret"),
    }
}

/// Has the project in `root` use the key `name` as `venue`'s `which`, test or live, keeping the
/// rest of its file.
fn uses(root: &Path, venue: &str, which: &str, name: &str) -> Result<(), String> {
    let file = root.join(FILE);
    let mut json = match fs::read_to_string(&file) {
        Ok(text) => serde_json::from_str::<Value>(&text)
            .ok()
            .filter(Value::is_object)
            .ok_or_else(|| format!("{FILE} isn't JSON: name {name} in it yourself"))?,
        Err(_) => json!({}),
    };
    if !json["connections"].is_object() {
        json["connections"] = json!({});
    }
    if !json["connections"][venue].is_object() {
        json["connections"][venue] = json!({});
    }
    json["connections"][venue][which] = json!(name);
    let text = serde_json::to_string_pretty(&json).map_err(|err| err.to_string())?;
    crate::session::write_atomic(&file, format!("{text}\n").as_bytes())
        .map_err(|err| format!("{FILE}: {err}"))
}

/// The variables the project in `root` gives values to, from its connections and the keys they
/// name, for `venues`: the live keys where `live`, else the test ones. Says on stderr what's
/// wrong with a connection.
fn values(root: &Path, keys: &Path, venues: &[&str], live: bool) -> Vec<(&'static str, String)> {
    let Ok(text) = fs::read_to_string(root.join(FILE)) else {
        return Vec::new();
    };
    let Ok(json) = serde_json::from_str::<Value>(&text) else {
        eprintln!("quantika-cli: {FILE} isn't JSON: its connections are skipped");
        return Vec::new();
    };
    let connections = &json["connections"];
    let mut values = Vec::new();
    let key = |venue: &str, which: &str| -> Option<Key> {
        let name = connections[venue][which].as_str()?;
        match read(keys, name) {
            Ok(key) if key.venue == venue => Some(key),
            Ok(key) => {
                eprintln!("quantika-cli: key {name} is {}'s, not {venue}'s", key.venue);
                None
            }
            Err(why) => {
                eprintln!("quantika-cli: {FILE}: {why}");
                None
            }
        }
    };
    let secret = |key: &Key| key.secret.to_string_lossy().into_owned();
    let which = if live { "live" } else { "test" };
    for venue in venues {
        match *venue {
            "binance" | "alpaca" => {
                if let Some(found) = key(venue, which) {
                    let (key_var, secret_var) = match *venue {
                        "binance" => ("QUANTIKA_BINANCE_KEY", "QUANTIKA_BINANCE_SECRET_FILE"),
                        _ => ("QUANTIKA_ALPACA_KEY", "QUANTIKA_ALPACA_SECRET_FILE"),
                    };
                    values.push((key_var, found.key.clone()));
                    values.push((secret_var, secret(&found)));
                }
            }
            "hyperliquid" => {
                if let Some(found) = key(venue, which) {
                    values.push(("QUANTIKA_HYPERLIQUID_SECRET_FILE", secret(&found)));
                    values.push(("QUANTIKA_HYPERLIQUID_ACCOUNT", found.key.clone()));
                }
            }
            // Practice's and live's at once: they're read from variables of their own.
            "oanda" => {
                for (which, token, account) in [
                    (
                        "test",
                        "QUANTIKA_OANDA_PRACTICE_TOKEN",
                        "QUANTIKA_OANDA_PRACTICE_ACCOUNT",
                    ),
                    (
                        "live",
                        "QUANTIKA_OANDA_LIVE_TOKEN",
                        "QUANTIKA_OANDA_LIVE_ACCOUNT",
                    ),
                ] {
                    if let Some(found) = key(venue, which) {
                        let text = fs::read_to_string(&found.secret).unwrap_or_default();
                        values.push((token, text.trim().to_owned()));
                        values.push((account, found.key.clone()));
                    }
                }
            }
            "ibkr" => {
                let ibkr = &connections["ibkr"];
                for (field, var) in [
                    ("address", "QUANTIKA_IBKR_ADDRESS"),
                    ("account", "QUANTIKA_IBKR_ACCOUNT"),
                ] {
                    if let Some(value) = ibkr[field].as_str() {
                        values.push((var, value.to_owned()));
                    }
                }
            }
            _ => {}
        }
    }
    values.retain(|(_, value)| !value.is_empty());
    values
}

/// Puts what the project the folder `dir` is in names into its venues' variables, for `venues`,
/// as [`values`] says, but for those already set: the user's own win. Keeps which in
/// [`APPLIED`].
///
/// # Safety
///
/// No other thread may be running: it sets environment variables.
pub unsafe fn apply(dir: &Path, venues: &[&str], live: bool) {
    let Some(root) = project(dir) else {
        return;
    };
    let mut applied = Vec::new();
    for (var, value) in values(&root, &folder(), venues, live) {
        if std::env::var_os(var).is_none() {
            // SAFETY: the caller's, that no other thread runs.
            unsafe { std::env::set_var(var, value) };
            applied.push(var);
        }
    }
    let _ = APPLIED.set(applied);
}

/// Every venue's, for a command.
pub const ALL: [&str; 5] = ["binance", "alpaca", "hyperliquid", "oanda", "ibkr"];

/// The variables this process set from the project's connections, for the programs it starts
/// for others, a terminal's shell or a widget's, to go without: they never see a secret.
pub fn applied() -> &'static [&'static str] {
    APPLIED.get().map_or(&[], Vec::as_slice)
}

#[cfg(test)]
#[path = "../tests/unit/keys.rs"]
mod tests;
