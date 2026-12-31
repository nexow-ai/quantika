//! The program behind the window: `quantika-cli glass`, spoken to over its input and output, a line
//! of JSON at a time. What each says is in its `glass/screen.rs`.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Sender};
use std::thread;

use serde_json::Value;

/// What comes of an engine, in order: what it says, then that it ended, and why if it failed.
#[derive(Debug)]
pub enum Heard {
    Said(Value),
    Ended(Option<String>),
}

pub struct Engine(Sender<String>);

impl Engine {
    /// Starts `program`, on the project in `folder` or else the last one, and hands `hears` what
    /// comes of it until it returns false. Dropped, it hears no more, and ends.
    pub fn start(
        program: &Path,
        folder: Option<&Path>,
        hears: impl Fn(Heard) -> bool + Send + 'static,
    ) -> Result<Engine, String> {
        let mut command = Command::new(program);
        command.arg("glass").args(folder).env("PATH", path(program));
        command.stdin(Stdio::piped()).stdout(Stdio::piped());
        // It has no window of its own, nor has any program it runs.
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        let started = command.stderr(Stdio::piped()).spawn();
        let mut child = started.map_err(|err| format!("{}: {err}", program.display()))?;
        let (Some(mut input), Some(output), Some(errors)) =
            (child.stdin.take(), child.stdout.take(), child.stderr.take())
        else {
            return Err("quantika-cli started without its pipes".into());
        };
        // On a thread, so an engine that's busy never holds the window.
        let (tells, told) = mpsc::channel::<String>();
        thread::spawn(move || {
            for line in told {
                if writeln!(input, "{line}").is_err() {
                    break;
                }
            }
        });
        let why = thread::spawn(move || {
            let mut last = String::new();
            for line in BufReader::new(errors).lines().map_while(Result::ok) {
                eprintln!("{line}");
                last = line;
            }
            last.trim_start_matches("quantika-cli: ").to_owned()
        });
        thread::spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                if let Ok(said) = serde_json::from_str(&line)
                    && !hears(Heard::Said(said))
                {
                    return;
                }
            }
            let failed = !child.wait().is_ok_and(|ended| ended.success());
            let why = why.join().ok().filter(|why| !why.is_empty());
            let why = why.unwrap_or_else(|| "It ended without saying why".into());
            hears(Heard::Ended(failed.then_some(why)));
        });
        Ok(Engine(tells))
    }

    /// Tells it `message`, JSON of one line.
    pub fn tell(&self, message: String) {
        let _ = self.0.send(message); // One that ended hears nothing.
    }
}

/// The quantika-cli beside this program, else the one on PATH.
pub fn cli() -> PathBuf {
    let name = format!("quantika-cli{}", std::env::consts::EXE_SUFFIX);
    (std::env::current_exe().ok())
        .and_then(|exe| Some(exe.canonicalize().ok()?.with_file_name(&name)))
        .filter(|cli| cli.is_file())
        .unwrap_or_else(|| name.into())
}

/// PATH, and after it where the programs the panels run may be that a program started from a menu
/// isn't told of: where Homebrew and their installers put them, and `program`'s own folder, for the
/// agents to find.
fn path(program: &Path) -> std::ffi::OsString {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut all: Vec<PathBuf> = std::env::split_paths(&path).collect();
    let mut more = Vec::new();
    if cfg!(target_os = "macos") {
        more.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
    }
    if let Some(home) = std::env::home_dir() {
        more.extend([".local/bin", ".cargo/bin"].map(|dir| home.join(dir)));
    }
    more.extend(program.parent().map(Path::to_owned));
    for dir in more {
        if !dir.as_os_str().is_empty() && !all.contains(&dir) {
            all.push(dir);
        }
    }
    std::env::join_paths(all).unwrap_or(path)
}

#[cfg(all(test, unix))]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    /// What comes of a program with this `script`, once it's told `{"do":"quit"}`.
    fn heard(name: &str, script: &str) -> Vec<Heard> {
        let dir =
            std::env::temp_dir().join(format!("quantika-window-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let program = dir.join("quantika-cli");
        std::fs::write(&program, format!("#!/bin/sh\n{script}\n")).unwrap();
        std::fs::set_permissions(&program, PermissionsExt::from_mode(0o755)).unwrap();
        let (tx, heard) = mpsc::channel();
        let engine = Engine::start(&program, Some(&dir), move |one| tx.send(one).is_ok()).unwrap();
        engine.tell(r#"{"do":"quit"}"#.into());
        let all = heard.iter().collect();
        std::fs::remove_dir_all(&dir).unwrap();
        all
    }

    #[test]
    fn an_engine_is_heard_until_it_ends() {
        // It's told the folder and to quit, and its own folder is on PATH. What isn't JSON is no message.
        let all = heard(
            "ends",
            r#"read -r told; echo starting; [ "$1 $told" = 'glass {"do":"quit"}' ] && [ -d "$2" ] && command -v quantika-cli >/dev/null && echo '{"run":"x"}'"#,
        );
        let [Heard::Said(said), Heard::Ended(None)] = &all[..] else {
            panic!("{all:?}");
        };
        assert_eq!(said["run"], "x");

        let all = heard(
            "fails",
            "echo hm >&2; echo 'quantika-cli: no such folder' >&2; exit 1",
        );
        assert!(
            matches!(&all[..], [Heard::Ended(Some(why))] if why == "no such folder"),
            "{all:?}"
        );
    }
}
