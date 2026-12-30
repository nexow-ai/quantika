//! quantika-cli: the terminal app with no arguments, and commands with them.

mod accounts;
mod alerts;
mod app;
mod blob;
mod bots;
mod brief;
mod browser;
mod chart;
mod claude;
mod control;
mod controls;
mod examples;
mod face;
mod form;
mod git;
mod glass;
mod globe;
mod grid;
mod heat;
mod keymap;
mod keys;
mod kwami;
mod layout;
mod media;
mod modal;
mod oanda;
mod panes;
mod portfolio;
mod programs;
mod projects;
mod session;
mod shell;
mod skills;
mod soul;
mod surface;
mod term;
mod theme;
mod tools;
mod ui;
mod usage;
mod voice;
mod welcome;
mod widget;

use std::io::{self, IsTerminal, stdout};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use crossterm::event::{
    DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
    KeyboardEnhancementFlags, PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};
use crossterm::execute;
use crossterm::style::Print;
use crossterm::terminal::{BeginSynchronizedUpdate, EndSynchronizedUpdate, SetTitle};
use quantika_core::time::{SECOND, fmt_rfc3339, fmt_ts, now, parse_date};
use quantika_core::{Bar, Interval, Price};
use quantika_data::library::{self, Category};
use quantika_data::os;
use quantika_data::yahoo::Action;
use quantika_data::{Catalog, PROJECT_HOME, adopt, shared_home};
use quantika_run::commands::To;
use quantika_run::{catalog, commands, live, say};
use serde_json::json;

use app::{App, Event};

const USAGE: &str = "usage:
  quantika-cli [FOLDER]         the terminal app, in a project folder
  quantika-cli glass [FOLDER] [--window]
                                the glass screen, which `quantika` opens: lines that compare
                                markets, and Kwami to trade by voice. Full screen, or in a window
  quantika-cli fetch SYMBOL… [--interval 1d] [--from YYYY-MM-DD]
                                Yahoo's SPY, or binance:BTCUSDT, binance-usdm:BTCUSDT,
                                hyperliquid:BTC, deribit:BTC-PERPETUAL, dex:solana:POOL,
                                alpaca:SPY, oanda:EUR_USD, ibkr:SPY
  quantika-cli fetch --library CATEGORY [--region R] [--interval 1d]
                                a category of the library's, or a region of it, four at a time:
                                those fetched in the last six hours are skipped
  quantika-cli fetch SYMBOL… --ticks --from YYYY-MM-DD [--to YYYY-MM-DD]
                                Binance's trades of each day, to replay
  quantika-cli ls [--json]       the series stored
  quantika-cli bars SYMBOL [--interval 1d] [--from YYYY-MM-DD] [--to YYYY-MM-DD] [--raw] [--json]
                                a symbol's bars from where fetch gets them, printed, not stored:
                                time,open,high,low,close,volume a line, or with --json
                                {\"symbol\", \"interval\", \"bars\": [[unix seconds, o, h, l, c, v]…]}.
                                --raw has them at the prices they traded at, and --json then
                                lists the dividends and splits they aren't adjusted for
  quantika-cli strategies
  quantika-cli bench [--instruments 100] [--bars 100000]
  quantika-cli --version
  quantika-cli ";

/// Where data is kept, for the help.
const DATA: &str =
    "Each project keeps its data in .quantika/ in its folder: its catalog, bars, layout and
live run. It starts as a copy of Quantika's shared data, ~/.local/share/quantika, the first time
the app opens it, and quantika-cli uses it in the project's folders. QUANTIKA_HOME says where
instead.";

/// Set by the Quantika window for a second tab on a project, as a duplicate: see `App::fresh`.
const FRESH_VAR: &str = "QUANTIKA_FRESH";
/// Saves the terminal's title, and puts it back.
const TITLE_PUSH: &str = "\x1b[22;0t";
const TITLE_POP: &str = "\x1b[23;0t";
const FRAME: Duration = Duration::from_millis(16);
/// The same while the Quantika window shows another project, for what it keeps of this one not to
/// be old.
const UNSEEN_FRAME: Duration = Duration::from_secs(1);
/// How long one batch may drain events before a frame gets a chance to draw.
const DRAIN_BUDGET: Duration = Duration::from_millis(8);
/// Bounded so a flood like `yes` blocks the reader instead of growing memory.
const CHANNEL_SIZE: usize = 32;
/// quantika-cli's help: every command and how to use it.
fn help() -> String {
    let usages = [
        commands::BACKTEST_USAGE,
        commands::SWEEP_USAGE,
        commands::WALK_USAGE,
        commands::MC_USAGE,
        commands::LIVE_USAGE,
        quantika_run::account::ACCOUNT_USAGE,
        quantika_run::account::ORDER_USAGE,
        quantika_run::account::ORDERS_USAGE,
        quantika_run::account::CLOSE_USAGE,
        quantika_run::library::USAGE,
        quantika_run::listings::TICKERS_USAGE,
        quantika_run::listings::OPTIONS_USAGE,
        quantika_run::listings::QUOTE_USAGE,
        quantika_run::listings::SEARCH_USAGE,
        quantika_run::world::ECONOMY_USAGE,
        quantika_run::world::CURVES_USAGE,
        quantika_run::world::NEWS_USAGE,
        quantika_run::world::CALENDAR_USAGE,
        quantika_run::world::WORLD_USAGE,
        quantika_run::country::USAGE,
        quantika_run::tape::USAGE,
        oanda::USAGE,
        control::USAGE,
        widget::USAGE,
        tools::USAGE,
        keys::USAGE,
        portfolio::USAGE,
        panes::companion::VPN.usage,
        panes::companion::EMAIL.usage,
    ];
    format!("{USAGE}{}\n\n{DATA}", usages.join("\n  quantika-cli "))
}

/// The commands. Any other first argument is the folder the app opens.
const COMMANDS: [&str; 36] = [
    "glass",
    "app",
    "bars",
    "fetch",
    "ls",
    "strategies",
    "backtest",
    "sweep",
    "walk",
    "mc",
    "live",
    "account",
    "buy",
    "sell",
    "orders",
    "close",
    "tape",
    "oanda",
    "bench",
    "keys",
    "library",
    "tickers",
    "options",
    "quote",
    "search",
    "economy",
    "curves",
    "news",
    "calendar",
    "world",
    "country",
    "portfolio",
    "widget",
    "tool",
    "vpn",
    "email",
];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some(command) if COMMANDS.contains(&command) => {
            let here = std::env::current_dir().ok();
            // A bot of the project's, by name, as its words.
            let rest = match command {
                "live" => {
                    let project = here.as_deref().and_then(keys::project);
                    bots::expand(project.as_deref(), &args[1..])
                }
                _ => args[1..].to_vec(),
            };
            // The keys the project names, the live ones only for a run with real money, or to
            // read what the live accounts hold.
            let flag = |name: &str| rest.iter().any(|arg| arg == name);
            let live = (command == "live" && flag("--mainnet"))
                || (command == "portfolio" && flag("--live"));
            if let Some(here) = &here {
                // SAFETY: no other thread has started yet.
                unsafe { keys::apply(here, &keys::ALL, live) };
            }
            run(command, &rest)
        }
        Some("-h" | "--help" | "help") => {
            println!("{}", help());
            Ok(())
        }
        Some("-V" | "--version") => {
            println!("quantika-cli {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        folder => tui(folder.map(str::to_owned)),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("quantika-cli: {err}");
            ExitCode::FAILURE
        }
    }
}

/// The value after `--name` in `args`, if it is there.
fn option<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    let at = args.iter().position(|arg| arg == name)?;
    args.get(at + 1).map(String::as_str)
}

fn run(command: &str, args: &[String]) -> Result<(), String> {
    match command {
        "fetch" => {
            let interval = match option(args, "--interval") {
                Some(name) => Interval::parse(name).ok_or_else(|| format!("no interval {name}"))?,
                None => Interval::D1,
            };
            let date = |name| match option(args, name) {
                Some(date) => (parse_date(date).map(Some))
                    .ok_or_else(|| format!("{date} isn't a YYYY-MM-DD date")),
                None => Ok(None),
            };
            let (from, to) = (date("--from")?, date("--to")?);
            let ticks = args.iter().any(|arg| arg == "--ticks");
            match (ticks, from, to) {
                (true, None, _) => return Err("fetch --ticks from when? --from YYYY-MM-DD".into()),
                (false, _, Some(_)) => return Err("--to goes with --ticks".into()),
                _ => {}
            }
            let mut symbols = Vec::new();
            let mut words = args.iter();
            while let Some(word) = words.next() {
                match word.as_str() {
                    "--interval" | "--from" | "--to" | "--library" | "--region" => {
                        words.next();
                    }
                    "--ticks" => {}
                    flag if flag.starts_with("--") => {
                        return Err(format!("fetch has no option {flag}"));
                    }
                    symbol => symbols.push(symbol),
                }
            }
            if let Some(key) = option(args, "--library") {
                if ticks || from.is_some() || !symbols.is_empty() {
                    return Err("fetch --library takes its symbols from the library, whole".into());
                }
                let category = Category::from_key(key).ok_or_else(|| {
                    let keys: Vec<_> = Category::ALL.iter().map(|c| c.key()).collect();
                    format!("no category {key}: there are {}", keys.join(", "))
                })?;
                let region = option(args, "--region");
                let symbols: Vec<&str> = (library::search(Some(category), region, ""))
                    .map(|market| market.symbol)
                    .collect();
                if symbols.is_empty() {
                    return Err(format!(
                        "the library has no {key} of {}",
                        region.unwrap_or("")
                    ));
                }
                return match commands::fetch_many(catalog()?.home(), &symbols, interval)? {
                    0 => Ok(()),
                    n => Err(format!("{n} of {} fetch(es) failed", symbols.len())),
                };
            }
            if option(args, "--region").is_some() {
                return Err("--region goes with --library".into());
            }
            if symbols.is_empty() {
                return Err("fetch which symbols?".into());
            }
            let catalog = catalog()?;
            let mut failed = 0;
            for symbol in symbols {
                let fetched = match (ticks, from) {
                    (true, Some(from)) => {
                        commands::fetch_ticks(&catalog, symbol, from, to.unwrap_or_else(now))
                    }
                    _ => commands::fetch(&catalog, symbol, interval, from),
                };
                match fetched {
                    Ok(said) => println!("{said}"),
                    Err(err) => {
                        eprintln!("{err}");
                        failed += 1;
                    }
                }
            }
            match failed {
                0 => Ok(()),
                n => Err(format!("{n} fetch(es) failed")),
            }
        }
        "ls" if args.iter().any(|arg| arg == "--json") => {
            println!("{}", commands::ls_json(&catalog()?)?);
            Ok(())
        }
        "ls" => {
            print!("{}", commands::ls(&catalog()?)?);
            Ok(())
        }
        "app" => control::command(args),
        "glass" => glass::command(args),
        "bars" => bars(args),
        "widget" => widget::command(args),
        "tool" => tools::command(args),
        "keys" => keys::command(args),
        "portfolio" => portfolio::command(args),
        "account" | "buy" | "sell" | "orders" | "close" => say(control::trade(command, args)?),
        "vpn" | "email" => {
            let cli = panes::companion::Cli::of(command).ok_or("no such program")?;
            say(control::companion(cli.key, cli.usage, args)?)
        }
        "library" => quantika_run::library::run(args),
        "tickers" => quantika_run::listings::run_tickers(args),
        "options" => quantika_run::listings::run_options(args),
        "quote" => quantika_run::listings::run_quote(args),
        "search" => quantika_run::listings::run_search(args),
        "economy" => quantika_run::world::run_economy(args),
        "curves" => quantika_run::world::run_curves(args),
        "news" => quantika_run::world::run_news(args),
        "calendar" => quantika_run::world::run_calendar(args),
        "world" => quantika_run::world::run_world(args),
        "country" => quantika_run::country::run(args),
        "tape" => quantika_run::tape::run(args),
        "oanda" => oanda::command(args),
        "bench" => {
            let number = |name: &str, default: usize| -> Result<usize, String> {
                option(args, name).map_or(Ok(default), |n| {
                    n.parse().map_err(|_| format!("{name}: {n} isn't a number"))
                })
            };
            let (instruments, bars) = (number("--instruments", 100)?, number("--bars", 100_000)?);
            print!("{}", commands::bench(instruments.max(1), bars.max(2)));
            Ok(())
        }
        // The ones that run a strategy, which may be the project's. Real money waits for the
        // user's yes, as an account of virtual money does the first time: in the Quantika it was
        // started from, maybe by an agent, else on its terminal.
        command => {
            let asks = |arg: &String| arg == "--mainnet" || arg == "--account";
            if command == "live" && args.iter().any(asks) {
                // Its words checked first: a yes to a run that can't start is a wasted one.
                match commands::live_spec(args)?.2 {
                    To::Mainnet => {
                        control::allow(&format!("quantika-cli live {}", args.join(" ")))?
                    }
                    // Only if it hasn't their yes yet, which is for good.
                    To::Account(name) => {
                        control::trade("account", &["agents".into(), "on".into(), name])?;
                    }
                    To::Test | To::Paper => {}
                }
            }
            quantika_run::run(command, args)
        }
    }
}

/// `quantika-cli bars`: a symbol's bars, printed.
fn bars(args: &[String]) -> Result<(), String> {
    let interval = match option(args, "--interval") {
        Some(name) => Interval::parse(name).ok_or_else(|| format!("no interval {name}"))?,
        None => Interval::D1,
    };
    let date = |name| match option(args, name) {
        Some(date) => parse_date(date).ok_or_else(|| format!("{date} isn't a YYYY-MM-DD date")),
        None => Ok(now()),
    };
    let to = date("--to")?;
    let from = match option(args, "--from") {
        Some(_) => date("--from")?,
        None => to - 365 * 24 * 3600 * SECOND,
    };
    let mut symbols = Vec::new();
    let mut words = args.iter();
    while let Some(word) = words.next() {
        match word.as_str() {
            "--interval" | "--from" | "--to" => drop(words.next()),
            "--json" | "--raw" => {}
            flag if flag.starts_with("--") => return Err(format!("bars has no option {flag}")),
            symbol => symbols.push(symbol),
        }
    }
    let [symbol] = symbols[..] else {
        return Err("bars of one symbol: quantika-cli bars SPY".into());
    };
    let raw = args.iter().any(|arg| arg == "--raw");
    let (history, actions) = match raw {
        true => commands::traded(symbol, interval, from, to)?,
        false => (commands::history(symbol, interval, from, to)?, Vec::new()),
    };
    let bars = history.bars;
    let row = |bar: &Bar| {
        let price = |price: Price| price.to_f64();
        (
            price(bar.open),
            price(bar.high),
            price(bar.low),
            price(bar.close),
        )
    };
    if args.iter().any(|arg| arg == "--json") {
        let bars: Vec<_> = (bars.iter())
            .map(|bar| {
                let (open, high, low, close) = row(bar);
                json!([bar.ts / SECOND, open, high, low, close, bar.volume.to_f64()])
            })
            .collect();
        let mut said = json!({"symbol": symbol, "interval": interval.name(), "bars": bars});
        if raw {
            said["currency"] = json!(history.instrument.currency);
            let since = actions.iter().filter(|(ts, _)| *ts >= from);
            said["actions"] = (since.map(|(ts, action)| match action {
                Action::Dividend(paid) => json!({"time": fmt_rfc3339(*ts), "dividend": paid}),
                Action::Split(new, old) => json!({"time": fmt_rfc3339(*ts), "split": [new, old]}),
            }))
            .collect();
        }
        return say(said);
    }
    let mut text = "time,open,high,low,close,volume".to_owned();
    for bar in &bars {
        let (open, high, low, close) = row(bar);
        let (time, volume) = (fmt_ts(bar.ts), bar.volume.to_f64());
        text += &format!("\n{time},{open},{high},{low},{close},{volume}");
    }
    say(text)
}

/// The app, in `folder`, or with none from home or `/`, as the app's icon starts it, in the
/// project worked in last, or else on the welcome. Ends by starting again in another folder, or
/// on the welcome, when asked to (Alt+O).
fn tui(folder: Option<String>) -> Result<(), String> {
    let welcome = std::env::var_os(welcome::VAR).is_some();
    // SAFETY: no other thread has started yet. Removed so programs started from here don't pass
    // it on to a later quantika-cli.
    unsafe { std::env::remove_var(welcome::VAR) };
    // SAFETY: as above. One started in another's terminal answers its own agents, not that one's.
    unsafe { std::env::remove_var(control::VAR) };
    let root = PathBuf::from(folder.as_deref().unwrap_or("."));
    let root = match os::real(&root) {
        Ok(root) if root.is_dir() => root,
        _ => return Err(format!("{} isn't a folder\n{USAGE}", root.display())),
    };
    if !stdout().is_terminal() {
        return Err("the app needs a terminal; see quantika-cli --help for commands".into());
    }
    let config = session::config_path();
    // An install that had projects before the examples came gets them now, once.
    let made = examples::upgrade(&config);
    let said = std::env::var(welcome::SAID).ok();
    // SAFETY: as above.
    unsafe { std::env::remove_var(welcome::SAID) };
    let made = said.or(made);
    let start = if welcome {
        None
    } else if folder.is_none() && session::nowhere(&root) {
        session::recent(&config).into_iter().next()
    } else {
        Some(root)
    };
    let switch = ratatui::run(|terminal| {
        // Wraps ratatui's hook, which leaves raw mode and the alternate screen. Only the main
        // thread's panic ends the app.
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if thread::current().name() == Some("main") {
                let _ = release_terminal();
                hook(info);
            }
        }));
        execute!(
            stdout(),
            EnableMouseCapture,
            EnableBracketedPaste,
            Print(TITLE_PUSH),
            SetTitle("Quantika")
        )?;
        // Where the terminal offers it, this tells Shift+Enter from Enter, so Shift+Enter can
        // start a new line in Claude. Asked before the input thread starts, which would
        // otherwise take the answer.
        if crossterm::terminal::supports_keyboard_enhancement().unwrap_or(false) {
            execute!(
                stdout(),
                PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES)
            )?;
        }
        // Also asks the terminal, so before anything reads input: the welcome and the input thread.
        media::init();
        let root = match start {
            Some(root) => Ok(Some(root)),
            None => welcome::run(terminal, &config),
        };
        let result = match root {
            Ok(Some(root)) => match project_catalog(&root, &config) {
                Ok(catalog) => event_loop(terminal, root, catalog, made),
                Err(err) => Err(io::Error::other(err)),
            },
            other => other.map(|_| None),
        };
        release_terminal()?;
        result
    })
    .map_err(|err| err.to_string())?;
    match switch {
        Some((folder, said)) => {
            Err(welcome::reexec(folder.as_deref(), said.as_deref()).to_string())
        }
        None => Ok(()),
    }
}

/// The catalog of the project in `root`: its own, `.quantika`, made from the shared data the
/// first time, with its layout moved in. `QUANTIKA_HOME` says where instead, and the home folder
/// and `/`, no projects, have the shared data.
fn project_catalog(root: &Path, config: &Path) -> Result<Catalog, String> {
    let home = match std::env::var_os("QUANTIKA_HOME") {
        Some(home) => PathBuf::from(home),
        None if session::nowhere(root) => shared_home(),
        None => {
            let own = adopt(root, &shared_home());
            let own = own.map_err(|err| format!("{}: {err}", root.join(PROJECT_HOME).display()))?;
            session::move_in(config, root);
            own
        }
    };
    Catalog::open(&home).map_err(|err| format!("{}: {err}", home.display()))
}

/// Has the next frame draw everything again, on a clear screen, as a terminal that changes size may
/// lose some of what it showed, and ratatui does so only if the size isn't the same afterwards.
pub fn forget(terminal: &mut ratatui::DefaultTerminal) -> io::Result<()> {
    // Not clear(), which asks where the cursor is: the input thread takes the answer.
    let size = terminal.size()?;
    terminal.resize(size.into())
}

fn release_terminal() -> io::Result<()> {
    if theme::THEMED.load(Ordering::Relaxed) {
        execute!(stdout(), Print(theme::RESET))?;
    }
    // Popping with nothing pushed is ignored, so this is safe either way.
    execute!(
        stdout(),
        PopKeyboardEnhancementFlags,
        DisableBracketedPaste,
        DisableMouseCapture,
        Print(media::PIXELS_OFF),
        Print(TITLE_POP)
    )
}

/// Runs until the user quits. Returns `App::switch`, to open another folder or the welcome once
/// the terminal is released.
fn event_loop(
    terminal: &mut ratatui::DefaultTerminal,
    root: PathBuf,
    catalog: Catalog,
    made: Option<String>,
) -> io::Result<Option<(Option<PathBuf>, Option<String>)>> {
    // OANDA's keys, for its account panes, which ask it from here: the programs the app starts
    // put the project's in their own environments.
    // SAFETY: before this process starts any thread.
    unsafe { keys::apply(&root, &["oanda"], false) };
    let (tx, rx) = mpsc::sync_channel(CHANNEL_SIZE);
    let input = tx.clone();
    thread::spawn(move || {
        while let Ok(event) = crossterm::event::read() {
            if input.send(Event::Input(event)).is_err() {
                break;
            }
        }
    });
    let tick = tx.clone();
    thread::spawn(move || {
        while tick.send(Event::Tick).is_ok() {
            thread::sleep(Duration::from_secs(1));
        }
    });
    // The project's name, for the terminal's title or the Quantika window's tab.
    let name = root
        .file_name()
        .map(|name| name.to_string_lossy().into_owned());
    // And its folder, for the Quantika window to reopen this tab here next time.
    let folder = theme::user_var("QUANTIKA_ROOT", &root.to_string_lossy());
    execute!(
        stdout(),
        SetTitle(name.unwrap_or_else(|| "Quantika".into())),
        Print(folder)
    )?;
    // The mouse in pixels, for browser panes: the app takes them as cells, as the welcome does.
    let pixels = std::env::var_os(media::PIXEL_MOUSE).is_some();
    if pixels {
        execute!(stdout(), Print(media::PIXELS_ON))?;
    }
    let _ = std::env::set_current_dir(&root);
    let mut app = App::new(root, catalog, tx.clone());
    // Not on the screen, which they'd scroll: in the footer.
    let notes = tx.clone();
    quantika_data::send_notes(move |text| drop(notes.send(Event::Note(text))));
    // For the agents in its terminals: `quantika-cli app`.
    let _listening = match control::listen(tx.clone()) {
        Ok(listening) => Some(listening),
        Err(err) => {
            app.message = Some(format!("Agents can't reach this Quantika: {err}"));
            None
        }
    };
    app.fresh = std::env::var_os(FRESH_VAR).is_some();
    usage::watch(tx, app.in_window);
    app.watch_quotes();
    app.watch_accounts();
    app.watch_live();
    app.restore_session();
    app.message = app.message.take().or(made);
    let mut drawn: Option<Instant> = None;
    // How long until the next frame.
    let left = |app: &App, drawn: Option<Instant>| {
        let frame = if app.unseen() { UNSEEN_FRAME } else { FRAME };
        drawn.map_or(Duration::ZERO, |at| frame.saturating_sub(at.elapsed()))
    };
    loop {
        let first = match app.needs_draw {
            true => rx.recv_timeout(left(&app, drawn)),
            false => rx.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        match first {
            Ok(event) => {
                app.handle(event);
                let budget = Instant::now() + DRAIN_BUDGET;
                while Instant::now() < budget {
                    let Ok(event) = rx.try_recv() else { break };
                    app.handle(event);
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
        if app.should_quit {
            app.save_session(); // What was opened since the last tick.
            break;
        }
        if !app.to_terminal.is_empty() {
            execute!(stdout(), Print(std::mem::take(&mut app.to_terminal)))?;
            theme::THEMED.store(app.themed, Ordering::Relaxed);
        }
        if app.needs_draw && left(&app, drawn).is_zero() {
            // A frame shows whole, never half drawn: its pictures are hundreds of kilobytes, which
            // a terminal may show the cells under them emptied before.
            execute!(stdout(), BeginSynchronizedUpdate)?;
            if std::mem::take(&mut app.needs_clear) {
                forget(terminal)?;
            }
            let frame = terminal.draw(|frame| {
                app.draw(frame);
                ui::mark_flags(frame.buffer_mut());
            })?;
            app.answer(frame.buffer);
            execute!(stdout(), Print(theme::told()), EndSynchronizedUpdate)?;
            // Again, all of it, when the draw asked.
            app.needs_draw = app.needs_clear;
            drawn = Some(Instant::now());
        }
    }
    if pixels {
        execute!(stdout(), Print(media::PIXELS_OFF))?;
    }
    let (switch, renaming) = (app.switch.take(), app.renaming.take());
    let (root, config) = (app.shared.root.clone(), app.shared.config.clone());
    // Closed first, so none of its programs is left in the folder, nor saves into it.
    drop(app);
    if let Some(to) = renaming {
        let name = to
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        return Ok(Some(match projects::rename(&config, &root, &to) {
            Ok(()) => (Some(to), Some(format!("The project is {name} now"))),
            Err(err) => (Some(root), Some(format!("Not renamed: {err}"))),
        }));
    }
    Ok(switch.map(|folder| (folder, None)))
}
