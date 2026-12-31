//! Quantika's commands, apart from the terminal app: what runs a strategy, whether it's one of
//! Quantika's or a project's own. `quantika-cli` runs them, and so does the program a project's
//! strategies are built into: see [`project`].

pub mod account;
pub mod basket;
pub mod commands;
pub mod country;
pub mod library;
pub mod listings;
pub mod live;
pub mod past;
pub mod performance;
pub mod prices;
pub mod project;
pub mod tape;
mod venue;
pub mod world;

use std::fmt::Display;
use std::io::{self, Write};
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use quantika_data::{Catalog, default_home};
use quantika_strategies::Entry;

pub fn catalog() -> Result<Catalog, String> {
    let home = default_home();
    Catalog::open(&home).map_err(|err| format!("{}: {err}", home.display()))
}

/// Runs `command`, one of those that take or list strategies: here, or if it needs one of the
/// project's own, in the program they're built into, which takes this process's place.
pub fn run(command: &str, args: &[String]) -> Result<(), String> {
    let root = std::env::current_dir().map_err(|err| format!("this folder: {err}"))?;
    if let Some(project) = project::needed(&root, command, args)? {
        return Err(project.exec(command, args));
    }
    run_here(command, args)
}

/// The main function of the program a project's `strategies`, by file name, are built into.
pub fn main(strategies: &'static [(&'static str, Entry)]) -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (command, args) = args.split_first().map_or(("", &[][..]), |(c, a)| (c, a));
    match commands::register(strategies).and_then(|()| run_here(command, args)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("quantika-cli: {err}");
            ExitCode::FAILURE
        }
    }
}

/// Prints `text` and a newline, unless whoever reads it has left, as `head` does of a long list.
pub fn say(text: impl Display) -> Result<(), String> {
    let mut out = io::stdout().lock();
    match writeln!(out, "{text}").and_then(|()| out.flush()) {
        Err(err) if err.kind() != io::ErrorKind::BrokenPipe => Err(err.to_string()),
        _ => Ok(()),
    }
}

/// Whether `args` ask for JSON, and the rest of them.
fn json_or_text(args: &[String]) -> (bool, Vec<String>) {
    let rest: Vec<String> = (args.iter().filter(|arg| *arg != "--json"))
        .cloned()
        .collect();
    (rest.len() < args.len(), rest)
}

fn run_here(command: &str, args: &[String]) -> Result<(), String> {
    let said = match command {
        "strategies" if args == ["--json"] => commands::strategies_json(),
        "strategies" => commands::strategies(),
        "backtest" => commands::report_text(&commands::backtest(&catalog()?, args)?),
        "sweep" => {
            let (json, words) = json_or_text(args);
            let swept = commands::sweep(&catalog()?, &words)?;
            match json {
                true => swept.json(),
                false => swept.text(),
            }
        }
        "walk" => commands::walk(&catalog()?, args)?,
        "mc" => match json_or_text(args) {
            (true, words) => commands::mc_json(&catalog()?, &words)?,
            (false, words) => commands::mc(&catalog()?, &words)?,
        },
        "live" => {
            println!("Ctrl+C stops the run.");
            live::serve(&catalog()?, args, stop_on_signal())?
        }
        other => return Err(format!("no command {other}")),
    };
    print!("{said}");
    Ok(())
}

/// Set by Ctrl+C, or SIGTERM or on Windows its console closing, which stop the run and keep it, as the TUI's s does.
fn stop_on_signal() -> &'static AtomicBool {
    static STOP: AtomicBool = AtomicBool::new(false);
    thread::spawn(|| {
        let Ok(runtime) = quantika_data::ws::runtime() else {
            return;
        };
        let stopped = runtime.block_on(async {
            #[cfg(unix)]
            let mut term = {
                use tokio::signal::unix::{SignalKind, signal};
                signal(SignalKind::terminate()).ok()?
            };
            #[cfg(windows)]
            let mut term = tokio::signal::windows::ctrl_close().ok()?;
            tokio::select! {
                said = tokio::signal::ctrl_c() => said.ok(),
                _ = term.recv() => Some(()),
            }
        });
        if stopped.is_some() {
            STOP.store(true, Ordering::Relaxed);
        }
    });
    &STOP
}
