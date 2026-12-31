//! The end-to-end lane: the real `quantika-cli` binary against a catalog of its own. Bars are
//! written through `quantika-data`, as `fetch` writes them, so nothing here needs the network.

mod common;

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use common::seed;

/// An empty `QUANTIKA_HOME` for test `name`.
fn home(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("quantika-cli-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn cli(home: &Path, args: &[&str]) -> Output {
    cli_in(Path::new("."), home, args)
}

/// Runs it in the folder `project`. A project's strategies are built in this workspace's target
/// folder, which has most of what they need.
fn cli_in(project: &Path, home: &Path, args: &[&str]) -> Output {
    let target = Path::new(env!("CARGO_TARGET_TMPDIR")).parent().unwrap();
    Command::new(env!("CARGO_BIN_EXE_quantika-cli"))
        .args(args)
        .current_dir(project)
        .env("QUANTIKA_HOME", home)
        .env("CARGO_TARGET_DIR", target)
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

fn stdout(out: &Output) -> String {
    assert!(
        out.status.success(),
        "failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout.clone()).unwrap()
}

fn stderr(out: &Output) -> String {
    assert!(!out.status.success(), "should have failed");
    String::from_utf8(out.stderr.clone()).unwrap()
}

#[test]
fn help_names_every_command() {
    let text = stdout(&cli(&home("help"), &["--help"]));
    for command in [
        "fetch",
        "ls",
        "strategies",
        "bench",
        "backtest NAME",
        "live NAME",
        "tape SYMBOL",
        "library [CATEGORY]",
        "account [NAME]",
        "buy|sell SYMBOL",
        "orders [--all]",
        "close SYMBOL",
    ] {
        assert!(text.contains(command), "--help lacks {command}:\n{text}");
    }
}

#[test]
fn a_command_that_trades_says_how_it_s_used() {
    let text = stdout(&cli(&home("trade-help"), &["buy", "--help"]));
    assert!(
        text.starts_with("usage: quantika-cli buy|sell SYMBOL HOW-MANY"),
        "{text}"
    );
    let text = stdout(&cli(&home("trade-help"), &["account", "-h"]));
    assert!(text.contains("open NAME [--currency EUR]"), "{text}");
}

#[test]
fn version_prints_the_package_version() {
    let expected = format!("quantika-cli {}\n", env!("CARGO_PKG_VERSION"));
    for flag in ["--version", "-V"] {
        assert_eq!(stdout(&cli(&home("version"), &[flag])), expected, "{flag}");
    }
}

#[test]
fn the_app_wants_a_terminal() {
    let err = stderr(&cli(&home("tui"), &[]));
    assert!(err.contains("the app needs a terminal"), "{err}");
}

#[test]
fn an_empty_catalog_says_how_to_fill_it() {
    let text = stdout(&cli(&home("empty"), &["ls"]));
    assert!(text.contains("quantika-cli fetch SPY"), "{text}");
}

#[test]
fn strategies_lists_the_registry() {
    let text = stdout(&cli(&home("strategies"), &["strategies"]));
    assert!(text.contains("buy_hold"), "{text}");
    assert!(
        text.contains("sma_cross") && text.contains("fast=20 slow=100"),
        "{text}"
    );
}

#[test]
fn backtests_run_from_the_catalog_and_are_kept() {
    let home = home("backtest");
    seed(&home);

    let listed = stdout(&cli(&home, &["ls"]));
    assert!(listed.contains("SPY") && listed.contains("300"), "{listed}");

    let args = [
        "backtest",
        "sma_cross",
        "--symbols",
        "SPY",
        "fast=5",
        "slow=30",
    ];
    let first = stdout(&cli(&home, &args));
    assert!(first.contains("run #1"), "{first}");
    for metric in ["cagr", "sharpe", "max_drawdown", "trades", "final_equity"] {
        assert!(first.contains(metric), "no {metric}:\n{first}");
    }

    // Same bars, same strategy, same numbers: only the engine's timing line may differ.
    let second = stdout(&cli(&home, &args));
    assert!(second.contains("run #2"), "{second}");
    let metrics = |text: &str| -> Vec<String> {
        (text.lines())
            .filter(|line| !line.trim_start().starts_with("engine"))
            .map(str::to_owned)
            .collect()
    };
    assert_eq!(metrics(&first), metrics(&second));
}

#[test]
fn backtests_say_what_is_missing() {
    let home = home("missing");
    seed(&home);
    let err = stderr(&cli(&home, &["backtest", "nope", "--symbols", "SPY"]));
    assert!(
        err.contains("no strategy nope: there are buy_hold, sma_cross"),
        "{err}"
    );
    let err = stderr(&cli(&home, &["backtest", "sma_cross", "--symbols", "QQQ"]));
    assert!(
        err.contains("quantika-cli fetch QQQ --interval 1d"),
        "{err}"
    );
    let err = stderr(&cli(
        &home,
        &["backtest", "sma_cross", "--symbols", "SPY", "fsat=5"],
    ));
    assert!(err.contains("sma_cross has no parameter fsat"), "{err}");
}

#[test]
fn a_projects_own_strategies_run_by_file_name() {
    let home = home("project");
    seed(&home);
    let project = home.join("my project");
    let strategies = project.join("strategies");
    std::fs::create_dir_all(&strategies).unwrap();
    let own = |name: &str| {
        include_str!("../../strategies/src/sma_cross.rs")
            .replace("\"sma_cross\"", &format!("{name:?}"))
    };
    std::fs::write(strategies.join("mine.rs"), own("mine")).unwrap();

    let listed = stdout(&cli_in(&project, &home, &["strategies"]));
    assert!(
        listed.contains("buy_hold") && listed.contains("mine"),
        "{listed}"
    );

    // The same code in the project as in Quantika, so the same numbers.
    let metrics = |name: &str| -> Vec<String> {
        let args = ["backtest", name, "--symbols", "SPY", "fast=5", "slow=30"];
        (stdout(&cli_in(&project, &home, &args)).lines())
            .filter(|line| !line.trim_start().starts_with("engine"))
            .map(str::to_owned)
            .collect()
    };
    let mine = metrics("mine");
    assert!(mine.iter().any(|line| line.contains("sharpe")), "{mine:?}");
    assert_eq!(mine, metrics("sma_cross"));

    // Swept as JSON, for the app's map: nothing else on stdout, and the same numbers too.
    let sweep = |name: &str| -> serde_json::Value {
        let args = [
            "sweep",
            name,
            "--symbols",
            "SPY",
            "fast=5,10",
            "slow=30",
            "--json",
        ];
        serde_json::from_str(&stdout(&cli_in(&project, &home, &args))).unwrap()
    };
    let (mine, theirs) = (sweep("mine"), sweep("sma_cross"));
    assert_eq!(mine["backtest"], "mine --symbols SPY");
    assert_eq!(mine["runs"].as_array().unwrap().len(), 2);
    assert_eq!(mine["runs"], theirs["runs"]);

    // Its Monte Carlo as JSON too, which keeps no run.
    let count = || {
        stdout(&cli_in(
            &project,
            &home,
            &["backtest", "buy_hold", "--symbols", "SPY"],
        ))
    };
    let last = |text: String| -> i64 { text.rsplit_once('#').unwrap().1.trim().parse().unwrap() };
    let before = last(count());
    let args = [
        "mc",
        "mine",
        "--symbols",
        "SPY",
        "fast=5",
        "slow=20",
        "--paths",
        "300",
        "--json",
    ];
    let said: serde_json::Value =
        serde_json::from_str(&stdout(&cli_in(&project, &home, &args))).unwrap();
    assert_eq!((&said["paths"], &said["trades"]), (&300.into(), &3.into()));
    assert_eq!(said["fan"].as_array().unwrap().len(), 4);
    assert_eq!(last(count()), before + 1, "only the one that counts them");

    // Elsewhere it isn't there.
    let args = ["backtest", "mine", "--symbols", "SPY"];
    let err = stderr(&cli(&home, &args));
    assert!(err.contains("no strategy mine"), "{err}");

    // An ENTRY with another name than its file, then a file that doesn't compile.
    std::fs::write(strategies.join("mine.rs"), own("yours")).unwrap();
    let err = stderr(&cli_in(&project, &home, &args));
    assert!(err.contains("its ENTRY is called yours, not mine"), "{err}");
    std::fs::write(strategies.join("mine.rs"), "oops").unwrap();
    let err = stderr(&cli_in(&project, &home, &args));
    assert!(err.contains("mine.rs:1"), "{err}");
    let last = err.lines().last().unwrap();
    assert!(last.contains("strategies/ doesn't compile"), "{err}");
}

#[test]
fn the_library_lists_markets_by_category_region_and_words() {
    let home = home("library");
    let text = stdout(&cli(&home, &["library"]));
    for said in ["Stocks (stocks)", "🇯🇵 JP", "Meme coins (memes)"] {
        assert!(text.contains(said), "{said}: {text}");
    }
    let json = stdout(&cli(
        &home,
        &["library", "indices", "--region", "TW", "--json"],
    ));
    let markets: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(markets[0]["symbol"], "^TWII");
    assert_eq!(markets.as_array().unwrap().len(), 1);
    let text = stdout(&cli(&home, &["library", "--find", "toyota motor"]));
    assert!(text.contains("🇯🇵 Japan, stocks\n  7203.T "), "{text}");
    let said = stderr(&cli(&home, &["library", "nfts"]));
    assert!(
        said.contains("no category nfts: there are indices"),
        "{said}"
    );
}

#[test]
fn what_a_venue_does_not_have_is_said_without_asking_it() {
    let home = home("tape");
    for (args, why) in [
        (&["tape"][..], "usage: quantika-cli tape SYMBOL"),
        (&["tape", "SPY"], "Yahoo has no live trades"),
        (&["tape", "ibkr:SPY", "--json"], "bars here, not trades"),
        (&["tape", "kraken:XBT"], "no venue kraken"),
        (
            &["tape", "binance-options:BTC-261227-60000-C"],
            "not live trades",
        ),
        (&["tickers"], "usage: quantika-cli tickers VENUE"),
        (&["tickers", "ibkr"], "ibkr doesn't list what it trades"),
        (&["tickers", "dex:dogechain"], "there are solana, base"),
        (&["options"], "usage: quantika-cli options SYMBOL"),
        (&["options", "ibkr:SPY"], "options are on Deribit's coins"),
        (&["bars", "dex:solana"], "a pool is dex:CHAIN:ADDRESS"),
        (&["bars", "curve:US"], "like curve:US10Y"),
        (
            &["bars", "curve:US10Y", "--interval", "1h"],
            "--interval 1d",
        ),
        (&["bars", "econ:US.GOLD"], "there are RATE, CPI"),
        (&["bars", "econ:XX.CPI"], "no country XX"),
        (&["quote"], "usage: quantika-cli quote SYMBOL"),
        (&["quote", "binance:BTCUSDT"], "quotes are Yahoo's"),
        (&["search", "--soon"], "search has no option --soon"),
        (&["economy", "XX"], "no country XX"),
        (&["curves", "US", "JP"], "usage: quantika-cli curves"),
        (
            &["news", "SPY", "--region", "US"],
            "usage: quantika-cli news",
        ),
        (&["news", "--region", "XX"], "no region XX"),
        (&["calendar", "--impact", "huge"], "low, medium or high"),
        (
            &["fetch", "--library", "nfts"],
            "no category nfts: there are indices",
        ),
        (
            &["fetch", "--library", "stocks", "SPY"],
            "takes its symbols from the library",
        ),
        (
            &["fetch", "--library", "stocks", "--region", "XX"],
            "the library has no stocks of XX",
        ),
        (
            &["fetch", "SPY", "--region", "US"],
            "--region goes with --library",
        ),
    ] {
        let err = stderr(&cli(&home, args));
        assert!(err.contains(why), "{args:?}: {err}");
    }
}

#[test]
fn bench_runs_small() {
    let text = stdout(&cli(
        &home("bench"),
        &["bench", "--instruments", "2", "--bars", "500"],
    ));
    assert!(!text.trim().is_empty());
}

/// The glass screen in a window that isn't there: it hands over its page, hears the page, says what
/// the window is to do, and ends once it's told to quit or the window is gone.
#[test]
fn the_glass_screen_ends_with_its_window() {
    let home = home("glass");
    let project = home.join("project");
    std::fs::create_dir_all(&project).unwrap();
    for quits in [true, false] {
        let mut engine = Command::new(env!("CARGO_BIN_EXE_quantika-cli"))
            .arg("glass")
            .arg(&project)
            .env("XDG_CONFIG_HOME", home.join("config"))
            .env("QUANTIKA_HOME", home.join("data"))
            .env("https_proxy", "http://127.0.0.1:9") // Its prices stay unread.
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let mut window = engine.stdin.take().unwrap();
        let mut said = BufReader::new(engine.stdout.take().unwrap())
            .lines()
            .map(|line| serde_json::from_str::<serde_json::Value>(&line.unwrap()).unwrap());

        let page = said.next().unwrap();
        assert!(page["page"].as_str().unwrap().contains("window.glass"));
        assert_eq!(page["full"], quits, "as the window last was");
        writeln!(window, r#"{{"do": "ready"}}"#).unwrap();
        assert!(said.any(|said| {
            said["run"]
                .as_str()
                .is_some_and(|run| run.contains("glass.set("))
        }));
        writeln!(window, r#"{{"do": "full"}}"#).unwrap();
        assert!(said.any(|said| said["fill"] == true));
        writeln!(window, r#"{{"do": "filled", "full": false}}"#).unwrap();
        if quits {
            writeln!(window, r#"{{"do": "quit"}}"#).unwrap();
        } else {
            drop(window);
        }

        // What it still says is read, as a window does, so it never waits for that.
        let rest = std::thread::spawn(move || said.count());
        let until = Instant::now() + Duration::from_secs(20);
        let ended = loop {
            match engine.try_wait().unwrap() {
                Some(ended) => break ended,
                None if Instant::now() > until => {
                    engine.kill().unwrap();
                    panic!("it goes on without its window");
                }
                None => std::thread::sleep(Duration::from_millis(20)),
            }
        };
        assert!(ended.success(), "{ended}");
        rest.join().unwrap();
    }
    let _ = std::fs::remove_dir_all(&home);
}
