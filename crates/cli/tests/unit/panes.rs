use std::fs;
use std::path::Path;
use std::sync::mpsc::{Receiver, sync_channel};

use crossterm::event::KeyModifiers;
use quantika_core::time::{DAY, HOUR, MINUTE, SECOND};
use quantika_core::{Bar, Price, Qty};
use quantika_data::library::Category;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::Color;

use super::replay::{Tape, What};
use super::*;

#[path = "../common/mod.rs"]
mod common;

/// Everything panes need, with something of each to show: a series, a run, quotes, a live run,
/// an OANDA account. Its folder goes with it, and so do the programs it started.
struct Rig {
    shared: Shared,
    root: PathBuf,
    _rx: Receiver<Event>,
}

impl Drop for Rig {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

impl Rig {
    fn new(name: &str) -> Rig {
        let root =
            std::env::temp_dir().join(format!("quantika-panes-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("bin")).unwrap();
        // Never the user's own Claude.
        stub(&root.join("bin/claude"), "#!/bin/sh\nexec cat\n");
        let catalog = Catalog::open(&root.join("data")).unwrap();
        let (tx, rx) = sync_channel(1024);
        let mut shared = Shared::new(root.clone(), catalog, tx);
        let path = format!("{}:/usr/bin:/bin", root.join("bin").display());
        shared.terms.env.push(("PATH".into(), path));
        let mut rig = Rig {
            shared,
            root,
            _rx: rx,
        };
        common::seed(&rig.root.join("data"));
        // The two runs that `fill` lists.
        for spec in [
            "buy_hold --symbols SPY",
            "sma_cross --symbols SPY fast=5 slow=20",
        ] {
            backtested(&mut rig, spec);
        }
        rig.fill();
        rig
    }

    fn fill(&mut self) {
        let shared = &mut self.shared;
        shared.strategies = Vec::new();
        shared.quotes = ["SPY", "BTC-USD"]
            .map(|symbol| Quote {
                label: symbol.into(),
                symbol: symbol.into(),
                name: symbol.into(),
                price: 100.0,
                decimals: 2,
                change: 1.0,
                open: true,
                hours: None,
                chart: Vec::new(),
            })
            .to_vec();
        shared.series = vec![series("BTCUSDT", "binance", Interval::H1)];
        shared.runs = vec![run(1, 0.1, 0.3), run(2, 0.2, 0.1)];
        for (symbol, interval) in TIMEFRAMES.map(|frame| ("SPY".to_owned(), frame.1)) {
            shared
                .bars
                .on_bars((symbol, interval), Ok((bars(1200, interval), 2)));
        }
        let account = json!({"id": "101", "positions": [{"instrument": "EUR_USD",
            "unrealizedPL": "12.3", "long": {"units": "1000", "averagePrice": "1.08500"},
            "short": {"units": "0"}}]});
        let group = quantika_data::library::search(Some(Category::Indices), Some("US"), "");
        let group = group.map(|market| market.symbol.to_owned()).take(20);
        let watched = shared.catalog.watchlist().unwrap().into_iter();
        for symbol in watched.map(|watch| watch.symbol).chain(group) {
            let key = (symbol, Interval::D1);
            shared.bars.on_bars(key, Ok((bars(300, Interval::D1), 2)));
        }
        for alert in shared.catalog.alerts().unwrap() {
            shared.catalog.remove_alert(alert.id).unwrap();
        }
        let fired = shared.catalog.add_alert("SPY", Some(true), 90.0).unwrap();
        shared.catalog.fire_alert(fired, 91.0).unwrap();
        let accounts = shared.accounts.dir.clone();
        shared.accounts.seen = Some(crate::accounts::sample(&accounts));
        shared
            .accounts
            .on_quoted("AAPL".into(), Ok(Box::new(apple())));
        shared.oanda = Default::default();
        for env in &mut shared.oanda {
            assert!(env.due());
            env.set(Ok(json!({ "account": account })));
        }
    }

    fn open(&mut self, saved: Value) -> Pane {
        Pane::open(&mut self.shared, &saved).unwrap()
    }

    /// The screen after drawing `pane`, which has the keys, alone on one of `width` by `height`:
    /// its header is the first row.
    fn screen(&mut self, pane: &mut Pane, width: u16, height: u16) -> Buffer {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        let drawn = terminal.draw(|frame| {
            let rows = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]);
            let [head, area] = rows.areas(frame.area());
            pane.draw(frame, head, area, true, &mut self.shared);
        });
        drawn.unwrap().buffer.clone()
    }

    /// The same, as text: its colors too, as a selection or a line moves without a word changing.
    fn draw(&mut self, pane: &mut Pane, width: u16, height: u16) -> String {
        format!("{:?}", self.screen(pane, width, height))
    }

    /// The same, as its rows of text.
    fn rows(&mut self, pane: &mut Pane, width: u16, height: u16) -> Vec<String> {
        let buffer = self.screen(pane, width, height);
        (0..height)
            .map(|y| (0..width).map(|x| buffer[(x, y)].symbol()).collect())
            .collect()
    }

    fn press(&mut self, pane: &mut Pane, code: KeyCode) -> Cmd {
        pane.view.on_key(code.into(), &mut self.shared)
    }
}

fn stub(path: &Path, script: &str) {
    use std::os::unix::fs::PermissionsExt;
    fs::write(path, script).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn series(symbol: &str, venue: &str, interval: Interval) -> SeriesInfo {
    SeriesInfo {
        id: 1,
        instrument: quantika_core::Instrument {
            id: quantika_core::InstrumentId::default(),
            symbol: symbol.into(),
            venue: venue.into(),
            asset_class: quantika_core::AssetClass::Crypto,
            currency: "USDT".into(),
            tick: Price::from_f64(0.01),
            lot: Qty::from_f64(0.001),
            multiplier: 1,
            name: symbol.into(),
        },
        interval,
        first: 0,
        last: 0,
        count: 10,
        updated_at: 0,
    }
}

fn run(id: i64, total_return: f64, max_drawdown: f64) -> RunInfo {
    RunInfo {
        id,
        created_at: 0,
        strategy: "sma_cross".into(),
        spec: "sma_cross --symbols SPY".into(),
        // The bars that `common::seed` stores.
        from: 19_001 * DAY,
        to: 19_300 * DAY,
        metrics: vec![
            ("total_return".into(), total_return),
            ("max_drawdown".into(), max_drawdown),
        ],
    }
}

fn bars(count: i64, interval: Interval) -> Vec<Bar> {
    (0..count)
        .map(|n| {
            let price = |by: f64| Price::from_f64(100.0 + (n as f64 / 9.0).sin() * 20.0 + by);
            Bar {
                ts: n * interval.nanos(),
                open: price(0.0),
                high: price(2.0),
                low: price(-2.0),
                close: price(1.0),
                volume: Qty::from_f64(10.0),
            }
        })
        .collect()
}

/// Apple as a ticket sees it: 344 dollars, 340 the day before, and open for another two hours.
fn apple() -> crate::accounts::Asked {
    use quantika_broker::{Look, offered};
    let look = Look {
        price: Price::from_f64(344.0),
        at: now(),
        open: true,
        ..Look::default()
    };
    let class = quantika_core::AssetClass::Equity;
    let found = quantika_run::prices::Market {
        ways: offered("AAPL", class, ("USD", 2), "Apple Inc.").unwrap(),
        look,
        zone: -5 * HOUR,
        most: None,
        close: Some(Price::from_f64(340.0)),
        session: Some((now() - 4 * HOUR, now() + 2 * HOUR + 30 * SECOND)),
        funding: None,
    };
    (found, vec![("AAPL".into(), look)])
}

/// Every state of every kind of pane worth trying: afresh, and showing something.
fn states() -> Vec<Value> {
    let mut states: Vec<Value> = KINDS.iter().map(|kind| json!({"pane": kind.key})).collect();
    states.extend([
        json!({"pane": "chart", "symbol": "SPY", "timeframe": "4h", "style": "area", "log": true, "lowpass": 20, "compare": ["QQQ", "^N225"], "versus": "ratio"}),
        json!({"pane": "chart", "symbol": "SPY", "timeframe": "1d", "style": "heikin-ashi", "log": false, "lowpass": null, "indicators": ["bollinger", "profile", "macd"]}),
        json!({"pane": "data", "venues": true}),
        json!({"pane": "backtest", "run": 1}),
        json!({"pane": "sweep", "spec": "sma_cross --symbols SPY fast=5,10 slow=50,100"}),
        json!({"pane": "tape", "symbol": "binance:BTCUSDT"}),
        json!({"pane": "monte-carlo", "spec": "sma_cross --symbols SPY --paths 500"}),
        json!({"pane": "replay", "run": 1, "at": 60}),
        json!({"pane": "correlation", "days": 250}),
        json!({"pane": "basket", "basket": "dollar", "window": "all"}),
        json!({"pane": "charts", "basket": "dollar", "timeframe": "1wk"}),
        json!({"pane": "charts", "category": "indices", "region": "US", "timeframe": "1h"}),
        json!({"pane": "replay", "symbol": "SPY", "interval": "1d", "at": 3}),
        json!({"pane": "account", "env": "live"}),
        json!({"pane": "account", "tab": "orders"}),
        json!({"pane": "account", "tab": "fills"}),
        json!({"pane": "account", "tab": "statement"}),
        json!({"pane": "account", "tab": "performance"}),
        json!({"pane": "account", "tab": "records"}),
        json!({"pane": "ticket", "symbol": "AAPL", "size": "risk 1%", "sl": "3%", "tp": "2R"}),
        json!({"pane": "terminal", "name": "logs"}),
        json!({"pane": "claude"}),
        json!({"pane": "widget", "widget": "nowhere"}),
        json!({"pane": "portfolio", "live": true}),
        json!({"pane": "whatsapp", "chat": "15550109999@s.whatsapp.net"}),
        json!({"pane": "browser", "url": "https://example.com/news"}),
        json!({"pane": "markets", "category": "stocks", "region": "JP", "view": "list"}),
        json!({"pane": "markets", "category": "indices", "region": "US", "view": "deltas"}),
        json!({"pane": "markets", "category": "memes", "region": "binance", "view": "map"}),
        json!({"pane": "markets", "category": "forex", "region": "EU", "find": "yen"}),
        json!({"pane": "correlation", "days": 120, "category": "indices", "region": "US"}),
        json!({"pane": "surface", "symbol": "curve:US"}),
        json!({"pane": "surface", "symbol": "SPY"}),
        json!({"pane": "options", "symbol": "SPY"}),
        json!({"pane": "economy", "view": "table", "country": "US"}),
        json!({"pane": "economy", "view": "curves", "country": "JP"}),
        json!({"pane": "calendar", "region": "all", "impact": "medium"}),
        json!({"pane": "news", "topic": "JP"}),
        json!({"pane": "globe", "layer": "war", "map": "night"}),
        json!({"pane": "country", "code": "UA"}),
        json!({"pane": "signals", "category": "indices", "region": "US", "kind": "52-week"}),
    ]);
    states
}

#[test]
fn every_pane_draws_at_any_size() {
    let mut rig = Rig::new("draw");
    for saved in states() {
        let mut pane = rig.open(saved.clone());
        assert_eq!(saved["pane"], pane.view.key(), "KINDS and the view agree");
        assert!(!pane.title(&rig.shared).is_empty(), "{saved}");
        for (width, height) in [(1, 1), (18, 4), (80, 24), (200, 60)] {
            let screen = rig.draw(&mut pane, width, height);
            assert!(!screen.is_empty());
        }
        pane.close(&mut rig.shared);
    }
    assert!(
        rig.shared.terms.is_empty(),
        "closing a pane ends its program"
    );
}

#[test]
fn a_chart_saved_as_candles_or_not_opens_in_that_shape() {
    let mut rig = Rig::new("candles");
    let style = |rig: &mut Rig, saved| rig.open(saved).saved(&rig.shared)["style"].clone();
    let line = style(
        &mut rig,
        json!({"pane": "chart", "symbol": "SPY", "candles": false}),
    );
    assert_eq!(line, "area", "a line with its area, as it was");
    assert_eq!(
        style(&mut rig, json!({"pane": "chart", "symbol": "SPY"})),
        "candles"
    );
}

#[test]
fn every_pane_reopens_as_it_was() {
    let mut rig = Rig::new("reopen");
    for state in states() {
        let mut pane = rig.open(state.clone());
        let saved = pane.saved(&rig.shared);
        for (key, value) in state.as_object().unwrap() {
            assert_eq!(&saved[key], value, "{state} saves its {key}");
        }
        let mut again = rig.open(saved.clone());
        assert_eq!(again.saved(&rig.shared), saved, "{state}");
        assert_eq!(again.title(&rig.shared), pane.title(&rig.shared));
        // Closing says enough to reopen it too.
        let closed = pane.close(&mut rig.shared);
        for (key, value) in saved.as_object().unwrap() {
            assert_eq!(&closed[key], value, "{state} closes with its {key}");
        }
        again.close(&mut rig.shared);
    }
    let Err(err) = Pane::open(&mut rig.shared, &json!({"pane": "order book"})) else {
        panic!("a kind this version hasn't is an error, not a crash");
    };
    assert!(err.contains("order book"), "{err}");
}

#[test]
fn a_pane_opened_with_nothing_named_shows_something_and_one_named_shows_that() {
    let mut rig = Rig::new("blank");
    let mut newest = run(7, 0.1, 0.1);
    newest.spec = "sma_cross --symbols QQQ fast=10".into();
    rig.shared.runs.push(newest);
    let blank = |rig: &Rig, saved: Value| super::blank(&rig.shared, saved);
    for (kind, key, shows) in [
        ("chart", "symbol", json!("^GSPC")),
        ("tape", "symbol", json!("binance:BTCUSDT")),
        ("backtest", "run", json!(7)),
        ("replay", "run", json!(7)),
        (
            "monte-carlo",
            "spec",
            json!("sma_cross --symbols QQQ fast=10"),
        ),
        ("browser", "url", json!("https://finviz.com/map")),
    ] {
        assert_eq!(blank(&rig, json!({"pane": kind}))[key], shows, "{kind}");
        // Nor an empty one, as a pane that showed nothing saved it.
        assert_eq!(
            blank(&rig, json!({"pane": kind, key: ""}))[key],
            shows,
            "{kind}"
        );
    }
    // A sweep tries values around the newest run's.
    let sweep = blank(&rig, json!({"pane": "sweep"}));
    let spec = sweep["spec"].as_str().unwrap();
    assert!(
        spec.starts_with("sma_cross") && spec.contains("QQQ"),
        "{spec}"
    );
    assert!(spec.contains("fast=") && spec.contains(','), "{spec}");
    // What's named stays, and a replay of bars isn't a run's.
    let named = json!({"pane": "chart", "symbol": "SPY", "timeframe": "4h"});
    assert_eq!(blank(&rig, named.clone()), named);
    let bars = json!({"pane": "replay", "symbol": "SPY", "interval": "1d"});
    assert_eq!(blank(&rig, bars.clone()), bars);
    assert_eq!(
        blank(&rig, json!({"pane": "runs"})),
        json!({"pane": "runs"})
    );
    // With no runs, those that run one run the sample, and the rest wait for it.
    rig.shared.runs.clear();
    assert_eq!(blank(&rig, json!({"pane": "monte-carlo"}))["spec"], SAMPLE);
    assert!(blank(&rig, json!({"pane": "backtest"}))["run"].is_null());
}

#[test]
fn every_action_a_pane_names_does_something() {
    let mut rig = Rig::new("actions");
    // What an action runs says so, and stays until its pane closes.
    let quantika = rig.root.join("bin/quantika-cli");
    stub(&quantika, "#!/bin/sh\necho x >> asked\nexec sleep 60\n");
    rig.shared.quantika = quantika;
    let asked = |rig: &Rig| fs::read(rig.root.join("asked")).map_or(0, |said| said.len());
    for state in states() {
        let actions = rig.open(state.clone()).view.actions();
        for &(name, code) in actions {
            rig.fill(); // As one before may have changed it.
            let mut pane = rig.open(state.clone());
            let before = rig.draw(&mut pane, 160, 40);
            let runs = asked(&rig);
            let cmd = rig.press(&mut pane, code);
            let told = !matches!(cmd, Cmd::None);
            // Enter on the first venue, Yahoo, opens no account: only OANDA's rows do. A replay
            // opened with nothing named starts at the newest run's first bar, before which
            // there's none to go back to. Kwami, asked nothing, has nothing to send or stop, a
            // blank ticket nothing to clear, and a basket, offline, nothing to work out again.
            let quiet = (state["venues"] == true && code == KeyCode::Enter)
                || (state["pane"] == "basket" && code == KeyCode::Char('r'))
                || (state == json!({"pane": "replay"}) && code == KeyCode::Left)
                || (state == json!({"pane": "ticket"}) && code == KeyCode::Esc)
                || state == json!({"pane": "kwami"});
            let after = rig.draw(&mut pane, 160, 40);
            if !(told || before != after || quiet) {
                until(&format!("{name:?} in {state} does anything"), || {
                    asked(&rig) > runs
                });
            }
        }
    }
}

#[test]
fn a_price_that_changes_flashes_which_way_it_went_and_then_stops() {
    let mut rig = Rig::new("flash");
    let mut pane = rig.open(json!({"pane": "watchlist"}));
    // What's under the first digit of BTC's price, whose row isn't the selected one.
    let ground = |rig: &mut Rig, pane: &mut Pane, price: f64| {
        let quote = (rig.shared.quotes.iter_mut()).find(|quote| quote.symbol == "BTC-USD");
        quote.unwrap().price = price;
        let screen = rig.screen(pane, 60, 20);
        let text = format!("{price:.2}");
        let (x, y) = (0..20)
            .flat_map(|y| (0..60).map(move |x| (x, y)))
            .find(|&(x, y)| {
                (text.chars().zip(x..60)).all(|(c, x)| screen[(x, y)].symbol() == c.to_string())
            })
            .unwrap_or_else(|| panic!("no {text} in {screen:?}"));
        screen[(x, y)].bg
    };
    let still = ground(&mut rig, &mut pane, 200.0);
    assert_eq!(still, Color::Reset, "the first price is no move");
    let up = ground(&mut rig, &mut pane, 201.0);
    assert_ne!(up, still);
    assert_eq!(ground(&mut rig, &mut pane, 201.0), up, "for a moment");
    let down = ground(&mut rig, &mut pane, 199.0);
    assert!(down != up && down != still);
    thread::sleep(Flashes::LAST);
    assert!(pane.view.tend(&mut rig.shared), "it's drawn again");
    assert_eq!(ground(&mut rig, &mut pane, 199.0), still);
    assert!(!pane.view.tend(&mut rig.shared));
}

#[test]
fn the_actions_that_fit_are_clicked_and_the_rest_are_behind_the_dots() {
    let mut rig = Rig::new("row");
    let mut pane = rig.open(json!({"pane": "watchlist"}));
    let click = |rect: Rect| MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: rect.x + 1,
        row: rect.y,
        modifiers: crossterm::event::KeyModifiers::NONE,
    };
    rig.draw(&mut pane, 160, 20);
    let all = pane.view.actions().len();
    assert_eq!(pane.actions_shown(), all);
    for &(_, code) in pane.view.actions() {
        let rect = pane.action_rect(code).unwrap();
        assert_eq!(pane.action_at(click(rect)), Some(Some(code)));
    }
    rig.draw(&mut pane, 40, 20);
    let shown = pane.actions_shown();
    assert!((1..all).contains(&shown), "{shown} of {all} fit 40 columns");
    let dots = pane.actions.rect(all).expect("a … for the rest");
    assert_eq!(pane.action_at(click(dots)), Some(None));
    let (_, last) = pane.view.actions()[all - 1];
    assert_eq!(pane.action_rect(last), None);
}

#[test]
fn no_market_icon_is_a_pane_s() {
    use quantika_data::library::{self, Category};
    let panes: Vec<&str> = KINDS.iter().map(|kind| kind.glyph).collect();
    for category in Category::ALL {
        let regions = library::regions(category).into_iter();
        let icons = [category.title().0.to_owned()]
            .into_iter()
            .chain(regions.map(|code| library::region(code).0));
        for icon in icons {
            assert!(
                !panes.contains(&icon.as_str()),
                "{category:?}'s {icon} is a pane's"
            );
        }
    }
}

#[test]
fn the_watchlist_titles_its_groups_and_never_selects_a_title() {
    let mut rig = Rig::new("groups");
    let mut pane = rig.open(json!({"pane": "watchlist"}));
    let charted = |rig: &mut Rig, pane: &mut Pane| match rig.press(pane, KeyCode::Enter) {
        Cmd::Chart(symbol, None, true) => symbol,
        _ => panic!("Enter charts the selected"),
    };
    // Before it's drawn, the first title stands for its first quote.
    assert_eq!(charted(&mut rig, &mut pane), "SPY");
    let rows = rig.rows(&mut pane, 60, 10);
    assert!(rows[2].contains("⌂ Stocks & ETFs"), "{rows:#?}");
    assert!(
        rows[3].contains("SPY") && rows[5].contains("BTC-USD"),
        "{rows:#?}"
    );
    assert!(rows[4].contains("₿ Crypto"), "{rows:#?}");
    for (key, symbol) in [
        (KeyCode::Down, "BTC-USD"),
        (KeyCode::Up, "SPY"),
        (KeyCode::Up, "SPY"),
        (KeyCode::End, "BTC-USD"),
        (KeyCode::Home, "SPY"),
    ] {
        rig.press(&mut pane, key);
        assert_eq!(charted(&mut rig, &mut pane), symbol, "after {key:?}");
    }
}

#[test]
fn data_rows_chart_at_their_interval_and_prefill_a_backtest() {
    let mut rig = Rig::new("data");
    let mut pane = rig.open(json!({"pane": "data"}));
    let Cmd::Chart(symbol, timeframe, true) = rig.press(&mut pane, KeyCode::Enter) else {
        panic!("Enter charts the series");
    };
    assert_eq!(symbol, "binance:BTCUSDT");
    assert_eq!(timeframe.map(|t| TIMEFRAMES[t].0), Some("1h"));
    let Cmd::AskBacktest(Some(spec)) = rig.press(&mut pane, KeyCode::Char('b')) else {
        panic!("b asks for a backtest");
    };
    assert!(
        spec.contains("--symbols binance:BTCUSDT --interval 1h"),
        "{spec}"
    );

    rig.press(&mut pane, KeyCode::Char('v'));
    assert_eq!(pane.title(&rig.shared), "Venues");
    assert!(
        matches!(rig.press(&mut pane, KeyCode::Enter), Cmd::None),
        "Yahoo has no account"
    );
    // The economies are last, after the curves, IBKR and OANDA's live account.
    rig.press(&mut pane, KeyCode::End);
    for _ in 0..3 {
        assert!(matches!(rig.press(&mut pane, KeyCode::Enter), Cmd::None));
        rig.press(&mut pane, KeyCode::Up);
    }
    assert!(matches!(
        rig.press(&mut pane, KeyCode::Enter),
        Cmd::Account(Env::Live)
    ));
    rig.press(&mut pane, KeyCode::Char('v'));
    assert_eq!(pane.title(&rig.shared), "Data", "and back");

    rig.shared.quotes.clear();
    let mut watchlist = rig.open(json!({"pane": "watchlist"}));
    assert!(
        matches!(rig.press(&mut watchlist, KeyCode::Enter), Cmd::None),
        "no quote yet"
    );
}

#[test]
fn runs_sort_newest_first_or_best_first_and_compare_in_the_order_marked() {
    let mut rig = Rig::new("runs");
    rig.shared.runs = vec![run(1, 0.1, 0.3), run(2, f64::NAN, 0.1), run(3, 0.5, 0.2)];
    let mut pane = rig.open(json!({"pane": "runs"}));
    let order = |rig: &mut Rig, pane: &mut Pane| {
        rig.draw(pane, 120, 30);
        let opened = |rig: &mut Rig, pane: &mut Pane| match rig.press(pane, KeyCode::Enter) {
            Cmd::OpenRun(id) => id,
            _ => panic!("Enter opens the selected run"),
        };
        rig.press(pane, KeyCode::Home);
        let mut ids = vec![opened(rig, pane)];
        for _ in 1..3 {
            rig.press(pane, KeyCode::Down);
            ids.push(opened(rig, pane));
        }
        ids
    };
    assert_eq!(order(&mut rig, &mut pane), [3, 2, 1]);
    rig.press(&mut pane, KeyCode::Char('s'));
    assert_eq!(
        order(&mut rig, &mut pane),
        [3, 1, 2],
        "no return sorts last"
    );
    rig.press(&mut pane, KeyCode::Char('s'));
    rig.press(&mut pane, KeyCode::Char('s'));
    assert_eq!(
        order(&mut rig, &mut pane),
        [2, 3, 1],
        "the least drawdown is best"
    );

    for key in [
        KeyCode::End,
        KeyCode::Char(' '),
        KeyCode::Home,
        KeyCode::Char(' '),
    ] {
        rig.press(&mut pane, key);
    }
    let screen = rig.rows(&mut pane, 120, 30).concat();
    assert!(
        screen.contains("━ #1 ━ #2"),
        "the runs compared are named over them"
    );
}

#[test]
fn the_live_run_is_followed_and_stopped() {
    use crate::live::{Holding, Run, Snapshot, Update};
    use quantika_core::time::now;
    use std::io::{BufRead, BufReader};
    use std::os::unix::net::UnixStream;

    let mut rig = Rig::new("live");
    let mut pane = rig.open(json!({"pane": "live"}));
    let (conn, daemon) = UnixStream::pair().unwrap();
    let live = &mut rig.shared.live;
    assert_eq!(live.stop(), "No live run to stop");
    live.attach(Run::new(live.spec.clone()), conn);
    let snap = |equity, closed| Snapshot {
        at: now(),
        equity,
        closed,
        lag: Some(42_000_000),
        holdings: vec![Holding {
            symbol: "BTCUSDT".into(),
            qty: 0.5,
            entry: 50_000.0,
            mark: 50_100.0,
            pnl: 50.0,
        }],
        orders: Vec::new(),
    };
    live.on_update(Update::Snap(snap(100_000.0, false)));
    live.on_update(Update::Snap(snap(100_050.0, true)));
    live.on_update(Update::Said("binance feed: reconnecting".into(), true));
    let run = live.run.as_ref().unwrap();
    assert_eq!((run.start, run.equity.len()), (Some(100_000.0), 1));

    let screen = rig.rows(&mut pane, 80, 40).concat();
    for shown in [
        "lag 42 ms",
        "P&L 50.00",
        "BTCUSDT",
        "50,100",
        "reconnecting",
    ] {
        assert!(screen.contains(shown), "{shown} isn't on the screen");
    }

    // Closing its pane leaves it running: it's a process of its own.
    pane.close(&mut rig.shared);
    assert!(rig.shared.live.is_running());

    let live = &mut rig.shared.live;
    assert_eq!(live.stop(), "Stopping the live run");
    let mut said = String::new();
    BufReader::new(daemon).read_line(&mut said).unwrap();
    assert_eq!(said, "stop\n");
    let ended = live.on_update(Update::Done(Ok("run #1".into())));
    assert_eq!(ended.as_deref(), Some("The live run stopped"));
    assert!(!live.is_running());
    assert_eq!(live.stop(), "No live run to stop");
}

#[test]
fn a_copy_of_a_program_is_another_one_like_it() {
    let mut rig = Rig::new("copy");
    let mut claude = rig.open(json!({"pane": "claude"}));
    let session = claude.saved(&rig.shared)["session"].clone();
    assert!(session.is_string(), "its conversation, to go on with");
    let copy = claude.copied(&rig.shared);
    assert!(copy.get("session").is_none(), "a copy has one of its own");
    assert_eq!(claude.close(&mut rig.shared)["session"], session);

    let bin = rig.root.join("bin");
    let mut shell = rig.open(json!({"pane": "terminal", "cwd": bin}));
    assert_eq!(
        shell.copied(&rig.shared)["cwd"],
        json!(bin),
        "in the same folder"
    );
    assert_eq!(shell.close(&mut rig.shared)["cwd"], json!(bin));
    // A folder that's gone is no reason not to have a shell.
    let mut gone = rig.open(json!({"pane": "terminal", "cwd": "/nowhere"}));
    gone.close(&mut rig.shared);
}

#[test]
fn the_agent_pane_asks_which_and_then_runs_it() {
    let mut rig = Rig::new("agents");
    let mut pane = rig.open(json!({"pane": "agent"}));
    assert!(
        rig.shared.terms.is_empty(),
        "nothing runs until one is picked"
    );
    // Claude Code, then the others, each by its key.
    let others = &crate::claude::AGENTS;
    let (first, last) = (others[0].program, others[others.len() - 1].program);
    for (key, program) in [
        (KeyCode::Enter, "claude"),
        (KeyCode::Char('1'), "claude"),
        (KeyCode::Char('2'), first),
        (KeyCode::Char('c'), last),
    ] {
        let Cmd::Run(agent) = rig.press(&mut pane, key) else {
            panic!("{key:?} picks an agent");
        };
        assert_eq!(agent.name(), program, "{key:?}");
    }
    let none = rig.press(&mut pane, KeyCode::Char('d'));
    assert!(matches!(none, Cmd::None), "no agent has it");
    stub(&rig.root.join("bin").join(first), "#!/bin/sh\nexec cat\n");
    let mut agent = rig.open(json!({"pane": "agent", "program": first}));
    assert_eq!(agent.saved(&rig.shared)["program"], first);
    assert_eq!(agent.view.key(), "agent");
    agent.close(&mut rig.shared);
    // Claude Code's is saved as it always was, with its conversation, however it was picked.
    for asked in [
        json!({"pane": "agent", "program": "claude"}),
        json!({"pane": "claude"}),
    ] {
        let mut claude = rig.open(asked);
        let saved = claude.saved(&rig.shared);
        assert_eq!(saved["pane"], "claude");
        assert!(saved["session"].is_string(), "{saved}");
        claude.close(&mut rig.shared);
    }
}

#[test]
fn a_narrow_pane_never_cuts_a_number() {
    let mut rig = Rig::new("narrow");
    rig.shared.runs = vec![run(1, 1.0416, 0.1869)];
    let mut runs = rig.open(json!({"pane": "runs"}));
    let mut backtest = rig.open(json!({"pane": "backtest", "run": 1}));
    let mut watchlist = rig.open(json!({"pane": "watchlist"}));
    let whole = |rows: &[String], end: &str, number: &str| {
        for row in rows {
            assert_eq!(row.contains(end), row.contains(number), "{row}");
        }
    };
    for width in 18..130 {
        let rows = rig.rows(&mut runs, width, 10);
        whole(&rows, "4.16%", "104.16%");
        whole(&rows, "8.69%", "18.69%");
        assert!(
            rows[2].contains("#1") && rows[2].contains("104.16%"),
            "{width}: {}",
            rows[2]
        );
        let rows = rig.rows(&mut backtest, width, 30);
        whole(&rows, "4.16%", "104.16%");
        whole(&rows, "8.69%", "18.69%");
        let text = rows.concat();
        for number in ["Return 104.16%", "Sharpe ", "Max drawdown 18.69"] {
            assert!(text.contains(number), "{width}: no {number:?} in {rows:#?}");
        }
        whole(&rig.rows(&mut watchlist, width, 10), "0.00 ", "100.00 ");
    }
    // What they're sorted by always shows.
    for _ in 0..4 {
        rig.press(&mut runs, KeyCode::Char('s'));
    }
    let rows = rig.rows(&mut runs, 30, 10);
    assert!(rows[1].contains("▼trades"), "{}", rows[1]);
}

/// Whether the program that wrote its id in `file` runs.
fn runs(rig: &Rig, file: &str) -> bool {
    let id = fs::read_to_string(rig.root.join(file)).unwrap_or_default();
    !id.trim().is_empty() && Path::new("/proc").join(id.trim()).exists()
}

/// Waits until `right`, for as long as a busy machine may need.
#[track_caller]
fn until(what: &str, mut right: impl FnMut() -> bool) {
    for _ in 0..6000 {
        if right() {
            return;
        }
        thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("never {what}");
}

/// A sweep of three parameters: what quantika-cli would say of `fast` by `slow` by `size`, with
/// a return of what `value` gives. It refuses a `fast` that isn't under `slow`.
fn swept(value: impl Fn(f64, f64, f64) -> Option<f64>) -> String {
    let (fast, slow, size) = ([10.0, 5.0], [20.0, 10.0, 30.0], [1.0, 2.0]);
    let mut runs = Vec::new();
    for (f, s, z) in (fast.iter())
        .flat_map(|f| slow.iter().map(move |s| (f, s)))
        .flat_map(|(f, s)| size.iter().map(move |z| (*f, *s, *z)))
        .filter(|(f, s, _)| f < s)
    {
        let value = value(f, s, z);
        runs.push(json!({"params": [f, s, z], "metrics": [value, 1.0 - f / 100.0]}));
    }
    json!({
        "backtest": "sma_cross --symbols SPY",
        "axes": [
            {"name": "fast", "values": fast},
            {"name": "slow", "values": slow},
            {"name": "size", "values": size},
        ],
        "by": "total_return",
        "metrics": [
            {"name": "total_return", "lower_is_better": false},
            {"name": "max_drawdown", "lower_is_better": true},
        ],
        "runs": runs,
        "refused": {"count": 2, "why": "fast must be under slow"},
        "notes": [],
        "seconds": 0.25,
    })
    .to_string()
}

/// Ticks until the sweep in `pane` has ended.
fn wait_for_sweep(rig: &mut Rig, pane: &mut Pane) {
    for _ in 0..1000 {
        pane.view.tend(&mut rig.shared);
        if !pane
            .view
            .actions()
            .iter()
            .any(|(name, _)| *name == "s Stop")
        {
            return;
        }
        thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("the sweep never ended");
}

#[test]
fn a_sweep_maps_two_parameters_and_backtests_a_cell() {
    let mut rig = Rig::new("sweep");
    let quantika = rig.root.join("bin/quantika-cli");
    // The best is fast 5, slow 20, size 2: 50%. A run with no number is never the best.
    let said = swept(|f, s, z| match (f, s) {
        (10.0, 30.0) => None,
        _ => Some((z - 1.0) * 0.3 + if f == 5.0 { 0.2 } else { -0.4 } - (s - 20.0).abs() / 100.0),
    });
    fs::write(rig.root.join("said"), &said).unwrap();
    stub(&quantika, "#!/bin/sh\necho \"$@\" > asked\ncat said\n");
    rig.shared.quantika = quantika;

    let spec = "sma_cross --symbols SPY fast=5,10 slow=10,20,30 size=1,2";
    let mut pane = rig.open(json!({"pane": "sweep", "spec": spec}));
    let rows = rig.rows(&mut pane, 100, 24).join("\n");
    assert!(rows.contains("Enter runs its 12 backtests"), "{rows}");
    assert!(
        !rig.root.join("asked").exists(),
        "it runs only when asked to"
    );
    rig.press(&mut pane, KeyCode::Enter);
    wait_for_sweep(&mut rig, &mut pane);
    let asked = fs::read_to_string(rig.root.join("asked")).unwrap();
    assert_eq!(asked.trim(), format!("sweep {spec} --json"));

    let rows = rig.rows(&mut pane, 100, 24);
    let screen = rows.join("\n");
    for shown in [
        "10 backtests in 0.25 s · 2 refused, as: fast must be under slow",
        "fast=5 slow=20 size=2",
        "Return 50.00%",
        "total return  -50.00%",
        "the best of the rest in each cell",
        "fast →",
        "slow ↓",
        "›50.00%‹",
    ] {
        assert!(screen.contains(shown), "no {shown:?}:\n{screen}");
    }
    // Values in order, whatever order they came in: fast across, slow down.
    let row = |value: &str| -> Vec<String> {
        let mut map = rows.iter().skip_while(|row| !row.contains("slow ↓"));
        let row = map.find(|row| row.trim_start().starts_with(&format!("{value} ")));
        row.unwrap().split_whitespace().map(str::to_owned).collect()
    };
    assert_eq!(row("10"), ["10", "40.00%", "·"], "slow 10 refused fast 10");
    assert_eq!(row("20"), ["20", "›50.00%‹", "-10.00%"]);
    assert_eq!(row("30"), ["30", "40.00%", "—"]);

    let backtest = |rig: &mut Rig, pane: &mut Pane| match rig.press(pane, KeyCode::Enter) {
        Cmd::Backtest(spec) => Some(spec),
        _ => None,
    };
    let best = "sma_cross --symbols SPY fast=5 slow=20 size=2";
    assert_eq!(backtest(&mut rig, &mut pane).as_deref(), Some(best));
    rig.press(&mut pane, KeyCode::Right);
    let beside = "sma_cross --symbols SPY fast=10 slow=20 size=2";
    assert_eq!(backtest(&mut rig, &mut pane).as_deref(), Some(beside));
    rig.press(&mut pane, KeyCode::Up);
    assert_eq!(backtest(&mut rig, &mut pane), None, "it was refused");
    let rows = rig.rows(&mut pane, 100, 24).join("\n");
    assert!(
        rows.contains("fast=10 slow=10  fast must be under slow"),
        "{rows}"
    );
    rig.press(&mut pane, KeyCode::Char('b'));
    assert_eq!(backtest(&mut rig, &mut pane).as_deref(), Some(best));

    // x goes on to slow, which was down, so they swap; again, to size. The run stays selected.
    rig.press(&mut pane, KeyCode::Char('x'));
    let saved = pane.saved(&rig.shared);
    assert_eq!(
        (&saved["across"], &saved["down"]),
        (&json!("slow"), &json!("fast"))
    );
    rig.press(&mut pane, KeyCode::Char('x'));
    let saved = pane.saved(&rig.shared);
    assert_eq!(
        (&saved["across"], &saved["down"]),
        (&json!("size"), &json!("fast"))
    );
    assert_eq!(backtest(&mut rig, &mut pane).as_deref(), Some(best));
    // Another metric: the least drawdown is the best, which is fast 10's.
    rig.press(&mut pane, KeyCode::Char('m'));
    rig.press(&mut pane, KeyCode::Char('b'));
    assert_eq!(pane.saved(&rig.shared)["by"], "max_drawdown");
    let least = backtest(&mut rig, &mut pane).unwrap();
    assert!(least.contains("fast=10"), "{least}");

    // It draws at any size, and a click selects a cell, then backtests it.
    for (width, height) in [(1, 1), (18, 4), (18, 8), (30, 9), (200, 60)] {
        rig.rows(&mut pane, width, height);
    }
    let rows = rig.rows(&mut pane, 100, 24);
    let y = rows
        .iter()
        .position(|row| row.trim_start().starts_with("5 "))
        .unwrap();
    let x = rows[y].chars().position(|c| c == '9').unwrap();
    let click = MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: x as u16,
        row: y as u16,
        modifiers: crossterm::event::KeyModifiers::NONE,
    };
    assert!(matches!(
        pane.view.on_mouse(click, &mut rig.shared),
        Cmd::None
    ));
    let Cmd::Backtest(clicked) = pane.view.on_mouse(click, &mut rig.shared) else {
        panic!("a click on the selected cell backtests it");
    };
    assert!(clicked.contains("fast=5"), "{clicked}");

    // In 3D: the metric is the height, and the arrows turn it, not move the cell.
    rig.press(&mut pane, KeyCode::Char('3'));
    assert!(
        pane.view
            .actions()
            .iter()
            .any(|(name, _)| *name == "3 Flat")
    );
    let rows = rig.rows(&mut pane, 100, 24).join("\n");
    for shown in ["max drawdown", "size → 1 … 2   fast ↗ 5 … 10"] {
        assert!(rows.contains(shown), "no {shown:?}:\n{rows}");
    }
    rig.press(&mut pane, KeyCode::Right);
    rig.press(&mut pane, KeyCode::Right);
    let rows = rig.rows(&mut pane, 100, 24).join("\n");
    assert!(rows.contains("fast ↑ 5 … 10"), "{rows}");
    assert_eq!(backtest(&mut rig, &mut pane), Some(clicked));
    assert_eq!(pane.saved(&rig.shared)["3d"], true);
    for (width, height) in [(1, 1), (18, 4), (30, 9)] {
        rig.rows(&mut pane, width, height);
    }
    rig.press(&mut pane, KeyCode::Char('3'));
    assert!(rig.rows(&mut pane, 100, 24).join("\n").contains("fast ↓"));
}

#[test]
fn an_options_chain_shows_both_sides_with_their_greeks_and_charts_the_one_selected() {
    use quantika_data::options::{Chain, Contract};
    let mut rig = Rig::new("options");
    rig.shared.offline = true;
    let mut pane = rig.open(json!({"pane": "options", "symbol": "deribit:BTC"}));
    assert_eq!(pane.title(&rig.shared), "Options, deribit:BTC");
    assert!(rig.rows(&mut pane, 120, 30).join("\n").contains("Offline"));

    let now = quantika_core::time::now();
    let contract = |days: i64, strike: f64, call: bool, iv: f64| Contract {
        symbol: format!(
            "deribit:BTC-{days}d-{strike}-{}",
            if call { "C" } else { "P" }
        ),
        expiry: now + days * DAY,
        strike,
        call,
        bid: Some(strike / 100.0),
        ask: Some(strike / 100.0 + 1.0),
        last: None,
        mark: None,
        iv: Some(iv),
        volume: Some(12.0),
        open_interest: Some(1500.0),
        underlying: 100.0,
        greeks: None,
    };
    let mut contracts = Vec::new();
    for (strike, iv) in [
        (80.0, 0.6),
        (90.0, 0.55),
        (100.0, 0.5),
        (110.0, 0.52),
        (120.0, 0.58),
    ] {
        for (days, call) in [(30, true), (30, false), (90, true), (90, false)] {
            contracts.push(contract(days, strike, call, iv));
        }
    }
    let mut chain = Chain::new(100.0, "USD", contracts);
    chain.fill_greeks(0.0, now);
    let greeks = "greeks by Black's model, off each expiry's future".to_owned();
    let made = options::Made { chain, greeks };
    pane.is_mut::<options::Options>().unwrap().take(Ok(made));
    let rows = rig.rows(&mut pane, 200, 40).join("\n");
    for shown in [
        "calls",
        "puts",
        "strike",
        "volume",
        "price",
        "IV at the money 50.0%",
        "greeks by Black's",
        // The call at the money, and its put.
        "0.529",
        "-0.471",
        "■ calls  ■ puts  │ 100",
    ] {
        assert!(rows.contains(shown), "no {shown:?}:\n{rows}");
    }

    // The strike at the money is selected, its call: Enter charts it. The arrows pick another.
    let charted = |rig: &mut Rig, pane: &mut Pane| match rig.press(pane, KeyCode::Enter) {
        Cmd::Chart(symbol, None, true) => symbol,
        _ => panic!("no chart"),
    };
    assert_eq!(charted(&mut rig, &mut pane), "deribit:BTC-30d-100-C");
    rig.press(&mut pane, KeyCode::Right);
    rig.press(&mut pane, KeyCode::Up);
    assert_eq!(charted(&mut rig, &mut pane), "deribit:BTC-30d-90-P");
    // The next expiry, which it has already, at the money again.
    rig.press(&mut pane, KeyCode::Char(']'));
    assert_eq!(charted(&mut rig, &mut pane), "deribit:BTC-90d-100-P");
    let Cmd::Show(surface) = rig.press(&mut pane, KeyCode::Char('s')) else {
        panic!("no surface");
    };
    assert_eq!(surface, json!({"pane": "surface", "symbol": "deribit:BTC"}));

    // Narrower, fewer columns: the volatility before the volume.
    let rows = rig.rows(&mut pane, 50, 12).join("\n");
    assert!(rows.contains("IV") && !rows.contains("volume"), "{rows}");
    for (width, height) in [(1, 1), (18, 4), (30, 9)] {
        rig.rows(&mut pane, width, height);
    }
    assert_eq!(pane.saved(&rig.shared)["symbol"], "deribit:BTC");
}

#[test]
fn the_economy_shows_each_country_s_figures_and_curves_and_charts_one() {
    use quantika_data::curves::Tenor;
    use quantika_data::economy::Reading;
    let mut rig = Rig::new("economy");
    rig.shared.offline = true;
    let mut pane = rig.open(json!({"pane": "economy"}));
    assert!(rig.rows(&mut pane, 120, 30).join("\n").contains("Offline"));
    let reading = |country, indicator, value, year_ago| Reading {
        country,
        indicator,
        value,
        at: 20_773 * DAY,
        year_ago,
    };
    let readings = vec![
        reading("JP", "RATE", 0.5, None),
        reading("JP", "CPI", -0.2, Some(1.1)),
        reading("US", "RATE", 4.3, None),
        reading("US", "CPI", 2.9, Some(3.4)),
    ];
    pane.is_mut::<economy::Economy>().unwrap().take(readings);
    let rows = rig.rows(&mut pane, 120, 30).join("\n");
    // The library's order: the United States first. Its policy rate selected.
    for shown in [
        "Rate",
        "Inflation",
        "United States",
        "Japan",
        "-0.2",
        "4.3 in 2026-11",
    ] {
        assert!(rows.contains(shown), "no {shown:?}:\n{rows}");
    }
    assert!(rows.find("United States") < rows.find("Japan"), "{rows}");
    rig.press(&mut pane, KeyCode::Right);
    let rows = rig.rows(&mut pane, 120, 30).join("\n");
    assert!(rows.contains("Inflation, % in a year: -2.9 "), "{rows}");
    assert!(rows.contains("2.9 in 2026-11, 3.4 a year before"), "{rows}");
    rig.press(&mut pane, KeyCode::Down);
    let Cmd::Chart(symbol, None, true) = rig.press(&mut pane, KeyCode::Enter) else {
        panic!("no chart");
    };
    assert_eq!(symbol, "econ:JP.CPI");

    // Its curves: now, a month ago and a year ago, and the spread now.
    rig.press(&mut pane, KeyCode::Char('v'));
    assert_eq!(pane.title(&rig.shared), "Economy, 🇺🇸 United States yields");
    let tenor = |name: &str, base: f64| Tenor {
        name: name.into(),
        yields: (0..400)
            .map(|day| (day * DAY, base + day as f64 / 1000.0))
            .collect(),
    };
    let tenors = vec![tenor("3M", 4.0), tenor("2Y", 3.8), tenor("10Y", 4.1)];
    let economy = pane.is_mut::<economy::Economy>().unwrap();
    economy.take_yields("US", Ok(tenors));
    let rows = rig.rows(&mut pane, 120, 30).join("\n");
    for shown in [
        "■ now",
        "■ a year ago",
        "10Y 4.50% less 2Y 4.20%: +0.30",
        "the US Treasury",
    ] {
        assert!(rows.contains(shown), "no {shown:?}:\n{rows}");
    }
    rig.press(&mut pane, KeyCode::Char(']'));
    let saved = pane.saved(&rig.shared);
    assert_eq!(
        (&saved["view"], &saved["country"]),
        (&json!("curves"), &json!("EU"))
    );
    for (width, height) in [(1, 1), (18, 4), (30, 9)] {
        rig.rows(&mut pane, width, height);
    }
}

#[test]
fn the_calendar_counts_down_to_the_next_release_and_keeps_to_a_country_s() {
    use quantika_core::time::{HOUR, MINUTE};
    use quantika_data::calendar::{Event as Release, Impact};
    let mut rig = Rig::new("calendar");
    rig.shared.offline = true;
    let mut pane = rig.open(json!({"pane": "calendar"}));
    assert!(rig.rows(&mut pane, 120, 30).join("\n").contains("Offline"));
    let now = quantika_core::time::now();
    let release = |at, region, currency: &str, title: &str, impact| Release {
        at,
        region,
        currency: currency.into(),
        title: title.into(),
        impact,
        forecast: "0.3%".into(),
        previous: "0.2%".into(),
    };
    let week = vec![
        release(now - HOUR, "US", "USD", "Core PCE m/m", Impact::High),
        release(
            now + 2 * HOUR + 30 * MINUTE,
            "EU",
            "EUR",
            "ECB rate",
            Impact::High,
        ),
        release(now + 30 * HOUR, "JP", "JPY", "Tankan", Impact::Low),
    ];
    pane.is_mut::<calendar::Calendar>().unwrap().take(Ok(week));
    let rows = rig.rows(&mut pane, 120, 30).join("\n");
    for shown in ["times UTC", "ECB rate in 2h", "est 0.3%", "was 0.2%"] {
        assert!(rows.contains(shown), "no {shown:?}:\n{rows}");
    }
    // The one before is a line up: above the screen when the next is tomorrow, after 21:30 UTC.
    rig.press(&mut pane, KeyCode::Up);
    let rows = rig.rows(&mut pane, 120, 30).join("\n");
    assert!(rows.contains("Core PCE m/m"), "{rows}");
    rig.press(&mut pane, KeyCode::Down);
    // The next is selected: Enter shows its news.
    let Cmd::Show(news) = rig.press(&mut pane, KeyCode::Enter) else {
        panic!("no news");
    };
    assert_eq!(
        news,
        json!({"pane": "news", "topic": "search:EUR ECB rate"})
    );
    // Those that move markets more, then one country's.
    rig.press(&mut pane, KeyCode::Char('i'));
    assert!(!rig.rows(&mut pane, 120, 30).join("\n").contains("Tankan"));
    rig.press(&mut pane, KeyCode::Char(']'));
    let rows = rig.rows(&mut pane, 120, 30).join("\n");
    assert!(
        rows.contains("Core PCE") && !rows.contains("ECB rate in"),
        "{rows}"
    );
    let saved = pane.saved(&rig.shared);
    assert_eq!(
        (&saved["region"], &saved["impact"]),
        (&json!("US"), &json!("medium"))
    );
    for (width, height) in [(1, 1), (18, 4), (30, 9)] {
        rig.rows(&mut pane, width, height);
    }
}

#[test]
fn the_news_marks_the_new_stories_and_searches_and_opens_none_offline() {
    use quantika_core::time::MINUTE;
    use quantika_data::news::Story;
    let mut rig = Rig::new("news");
    rig.shared.offline = true;
    let mut pane = rig.open(json!({"pane": "news"}));
    assert_eq!(pane.title(&rig.shared), "News, World");
    assert!(rig.rows(&mut pane, 120, 30).join("\n").contains("Offline"));
    let now = quantika_core::time::now();
    let story = |title: &str, minutes: i64| Story {
        title: title.into(),
        link: format!("https://example.com/{title}"),
        source: "Reuters".into(),
        at: now - minutes * MINUTE,
    };
    let stories = vec![story("Stocks rise", 5), story("Oil slips", 90)];
    pane.is_mut::<news::News>().unwrap().take(Ok(stories));
    let rows = rig.rows(&mut pane, 120, 30).join("\n");
    assert!(rows.contains("5 min  Stocks rise  Reuters"), "{rows}");
    assert!(!rows.contains("• "), "{rows}");
    // Asked again: what it hadn't is marked.
    let stories = vec![story("Fed holds", 1), story("Stocks rise", 6)];
    pane.is_mut::<news::News>().unwrap().take(Ok(stories));
    let rows = rig.rows(&mut pane, 120, 30).join("\n");
    let line = |title: &str| rows.lines().find(|line| line.contains(title)).unwrap();
    assert!(line("Fed holds").contains("• "), "{rows}");
    assert!(!line("Stocks rise").contains("• "), "{rows}");
    let Cmd::Say(said) = rig.press(&mut pane, KeyCode::Enter) else {
        panic!("nothing said");
    };
    assert!(said.contains("Offline"), "{said}");

    rig.press(&mut pane, KeyCode::Char(']'));
    assert_eq!(pane.title(&rig.shared), "News, 🇺🇸 United States");
    rig.press(&mut pane, KeyCode::Char('/'));
    for c in "fed rates".chars() {
        rig.press(&mut pane, KeyCode::Char(c));
    }
    rig.press(&mut pane, KeyCode::Enter);
    assert_eq!(pane.saved(&rig.shared)["topic"], "search:fed rates");
    assert!(
        rig.rows(&mut pane, 120, 30)
            .join("\n")
            .contains("fed rates")
    );
    for (width, height) in [(1, 1), (18, 4), (30, 9)] {
        rig.rows(&mut pane, width, height);
    }
}

#[test]
fn signals_list_what_each_market_did_lately_and_chart_one_daily() {
    let mut rig = Rig::new("signals");
    let today = quantika_core::time::now().div_euclid(DAY) * DAY;
    // Daily bars to today, each a range of 2 around its close.
    let daily = |closes: &[f64], volume: &dyn Fn(usize) -> f64| -> Vec<Bar> {
        let first = today - (closes.len() as i64 - 1) * DAY;
        (closes.iter().enumerate())
            .map(|(at, &close)| Bar {
                ts: first + at as i64 * DAY,
                open: Price::from_f64(close),
                high: Price::from_f64(close + 1.0),
                low: Price::from_f64(close - 1.0),
                close: Price::from_f64(close),
                volume: Qty::from_f64(volume(at)),
            })
            .collect()
    };
    // A long fall, then a climb to a year's high; and a jump out of a range on volume.
    let mut climb: Vec<f64> = (0..400).map(|day| 200.0 - day as f64 / 4.0).collect();
    climb.extend((1..=60).map(|day| 100.0 + day as f64 * 2.0));
    let mut jump: Vec<f64> = (0..80).map(|day| [99.0, 101.0][day % 2]).collect();
    jump.push(108.0);
    let spike = |at| if at == 80 { 5000.0 } else { 1000.0 };
    for (symbol, bars) in [
        ("CLIMB", daily(&climb, &|_| 1000.0)),
        ("JUMP", daily(&jump, &spike)),
    ] {
        let watch = quantika_data::Watch {
            symbol: symbol.into(),
            label: symbol.into(),
            name: format!("{symbol} Inc."),
        };
        rig.shared.catalog.add_watch(&watch).unwrap();
        let key = (symbol.to_owned(), Interval::D1);
        rig.shared.bars.on_bars(key, Ok((bars, 2)));
    }
    let mut pane = rig.open(json!({"pane": "signals"}));
    let watched = rig.shared.catalog.watchlist().unwrap().len();
    assert_eq!(pane.title(&rig.shared), "Signals, the watchlist");
    let rows = rig.rows(&mut pane, 120, 20).join("\n");
    let read = format!("{watched} of {watched} markets read");
    assert!(rows.contains(&read), "{rows}");
    for shown in [
        "CLIMB      RSI 100",
        "CLIMB      52-week high",
        "JUMP       5.0× volume",
        "today",
        "220.00   +0.9%   CLIMB Inc.",
        "108.00   +6.9%   JUMP Inc.",
    ] {
        assert!(rows.contains(shown), "no {shown:?}:\n{rows}");
    }
    // Only the RSI's, and Enter charts it, daily.
    rig.press(&mut pane, KeyCode::Char(']'));
    rig.press(&mut pane, KeyCode::Char(']'));
    let rows = rig.rows(&mut pane, 120, 20).join("\n");
    assert!(
        rows.contains("RSI 1") && !rows.contains("volume  "),
        "{rows}"
    );
    let Cmd::Chart(symbol, Some(timeframe), true) = rig.press(&mut pane, KeyCode::Enter) else {
        panic!("no chart");
    };
    assert_eq!((symbol.as_str(), TIMEFRAMES[timeframe].0), ("CLIMB", "1d"));
    assert_eq!(pane.saved(&rig.shared)["kind"], "RSI");

    // One that couldn't be had is counted.
    let watch = quantika_data::Watch {
        symbol: "NOPE".into(),
        label: "NOPE".into(),
        name: "NOPE".into(),
    };
    rig.shared.catalog.add_watch(&watch).unwrap();
    let key = ("NOPE".to_owned(), Interval::D1);
    rig.shared.bars.on_bars(key, Err("no such symbol".into()));
    let rows = rig.rows(&mut pane, 120, 20).join("\n");
    let read = format!("{watched} of {} markets read", watched + 1);
    assert!(
        rows.contains(&read) && rows.contains("1 couldn't be had"),
        "{rows}"
    );
    for (width, height) in [(1, 1), (18, 4), (30, 9)] {
        rig.rows(&mut pane, width, height);
    }
}

#[test]
fn a_surface_shows_its_mesh_and_turns_and_spins() {
    use quantika_data::curves::Tenor;
    let mut rig = Rig::new("surface");
    rig.shared.offline = true;
    let mut pane = rig.open(json!({"pane": "surface", "symbol": "curve:US"}));
    assert!(pane.title(&rig.shared).contains("United States yields"));
    let rows = rig.rows(&mut pane, 120, 30).join("\n");
    for shown in ["BTC IV", "yields", "Offline"] {
        assert!(rows.contains(shown), "no {shown:?}:\n{rows}");
    }
    let day = quantika_core::time::DAY;
    let tenor = |name: &str, base: f64| Tenor {
        name: name.into(),
        yields: (0..60)
            .map(|at| (at * day, base + at as f64 / 100.0))
            .collect(),
    };
    let tenors = [tenor("3M", 4.0), tenor("2Y", 4.2), tenor("10Y", 4.5)];
    let made = surface::curve("US", &tenors).unwrap();
    pane.is_mut::<surface::Surface>().unwrap().take(Ok(made));
    let rows = rig.rows(&mut pane, 120, 30).join("\n");
    for shown in [
        "United States: government bond yields by maturity",
        "yield  4.03% ",
        " 5.09%",
        "maturity → 3M … 10Y   week ↗ 1970-01-04 … 1970-03-01",
    ] {
        assert!(rows.contains(shown), "no {shown:?}:\n{rows}");
    }
    assert!(
        pane.view
            .actions()
            .iter()
            .any(|(name, _)| *name == "space Spin")
    );
    rig.press(&mut pane, KeyCode::Right);
    rig.press(&mut pane, KeyCode::Right);
    let rows = rig.rows(&mut pane, 120, 30).join("\n");
    assert!(rows.contains("week ↑"), "{rows}");
    // Space spins it, on as time goes, and again stops it.
    assert!(!pane.view.tend(&mut rig.shared), "still");
    rig.press(&mut pane, KeyCode::Char(' '));
    thread::sleep(std::time::Duration::from_millis(50));
    assert!(pane.view.tend(&mut rig.shared));
    rig.press(&mut pane, KeyCode::Char(' '));
    assert!(!pane.view.tend(&mut rig.shared));
    for (width, height) in [(1, 1), (18, 4), (30, 9), (200, 60)] {
        rig.rows(&mut pane, width, height);
    }
    // ] goes on to the next, and / asks for any symbol's options.
    rig.press(&mut pane, KeyCode::Char(']'));
    assert_eq!(pane.saved(&rig.shared)["symbol"], "curve:EU");
    rig.press(&mut pane, KeyCode::Char('/'));
    for c in "aapl".chars() {
        rig.press(&mut pane, KeyCode::Char(c));
    }
    rig.press(&mut pane, KeyCode::Enter);
    assert_eq!(pane.title(&rig.shared), "Surface, AAPL options' volatility");
    let rows = rig.rows(&mut pane, 160, 30).join("\n");
    assert!(rows.contains("AAPL IV"), "a tab of its own:\n{rows}");
}

#[test]
fn a_sweep_stops_and_says_why_it_failed() {
    let mut rig = Rig::new("sweep-stops");
    let quantika = rig.root.join("bin/quantika-cli");
    stub(&quantika, "#!/bin/sh\necho $$ > started\nsleep 60\n");
    rig.shared.quantika = quantika.clone();
    let mut pane = rig.open(json!({"pane": "sweep", "spec": "sma_cross --symbols SPY fast=5,10"}));
    rig.press(&mut pane, KeyCode::Enter);
    until("running", || runs(&rig, "started"));
    let rows = rig.rows(&mut pane, 80, 20).join("\n");
    assert!(rows.contains("Running its 2 backtests… "), "{rows}");
    rig.press(&mut pane, KeyCode::Char('s'));
    until("over", || !runs(&rig, "started"));
    assert!(rig.rows(&mut pane, 80, 20).join("\n").contains("Stopped."));

    // Closing the pane stops it too.
    fs::remove_file(rig.root.join("started")).unwrap();
    rig.press(&mut pane, KeyCode::Enter);
    until("running", || runs(&rig, "started"));
    pane.close(&mut rig.shared);
    drop(pane);
    until("over", || !runs(&rig, "started"));

    let mut pane = rig.open(json!({"pane": "sweep", "spec": "sma_cross --symbols SPY fast=5"}));
    for (script, why) in [
        (
            "echo 'quantika-cli: no 1d bars of SPY' >&2; exit 1",
            "no 1d bars of SPY",
        ),
        ("echo '{}'", "unreadable sweep"),
    ] {
        stub(&quantika, &format!("#!/bin/sh\n{script}\n"));
        rig.press(&mut pane, KeyCode::Enter);
        wait_for_sweep(&mut rig, &mut pane);
        let rows = rig.rows(&mut pane, 80, 20).join("\n");
        assert!(rows.contains(why), "{rows}");
    }
}

#[test]
fn a_tape_follows_a_symbol_pauses_and_ends_with_its_pane() {
    let mut rig = Rig::new("tape");
    let quantika = rig.root.join("bin/quantika-cli");
    let line = |quote: Value, trades: Value, bought: f64, sold: f64| {
        let count = trades.as_array().unwrap().len();
        json!({"quote": quote, "trades": trades, "count": count, "bought": bought, "sold": sold})
    };
    let quote =
        |bid: &str, ask: &str| json!({"bid": bid, "bid_qty": "2.5", "ask": ask, "ask_qty": "1"});
    let first = line(
        quote("61234.1", "61234.25"),
        json!([
            {"ts": 1_766_325_605_123_000_000_i64, "price": "61234.25", "qty": "0.75", "side": "buy"},
            {"ts": 1_766_325_605_200_000_000_i64, "price": "61234.1", "qty": "0.25", "side": "sell"},
        ]),
        0.75,
        0.25,
    );
    let next = line(
        quote("61240", "61240.5"),
        json!([{"ts": 1_766_325_606_000_000_000_i64, "price": "61240.5", "qty": "3", "side": null}]),
        0.0,
        0.0,
    );
    // The second line waits for a file, and then it stays quiet.
    let script = format!(
        "#!/bin/sh\necho \"$@\" > asked\necho $$ > started\necho '{first}'\n\
         while [ ! -e go ]; do sleep 0.02; done\n\
         echo 'binance feed: reconnecting' >&2\nwhile [ -e go ]; do sleep 0.02; done\n\
         echo '{next}'\nexec sleep 60\n"
    );
    stub(&quantika, &script);
    rig.shared.quantika = quantika;
    let mut pane = rig.open(json!({"pane": "tape", "symbol": "binance:BTCUSDT"}));
    let screen = |rig: &mut Rig, pane: &mut Pane| {
        pane.view.tend(&mut rig.shared);
        rig.rows(pane, 100, 20).join("\n")
    };
    until("connected", || {
        screen(&mut rig, &mut pane).contains("last minute")
    });
    let asked = fs::read_to_string(rig.root.join("asked")).unwrap();
    assert_eq!(asked.trim(), "tape binance:BTCUSDT --json");
    let shown = screen(&mut rig, &mut pane);
    for part in [
        // All with as many decimals as the most precise.
        "bid 61,234.10 × 2.50",
        "ask 61,234.25 × 1.00",
        "spread 0.15 (0.02 bp)",
        "last minute 2 trades  ▲ 75% ━━━━━━━━━━━━━━━━━━━━ 25% ▼",
    ] {
        assert!(shown.contains(part), "no {part:?}:\n{shown}");
    }
    // The newest first, each with its side.
    let rows: Vec<&str> = shown
        .lines()
        .filter(|row| row.contains("14:00:0"))
        .collect();
    assert!(rows[0].contains("▼ 61,234.10 0.25 14:00:05.200"), "{shown}");
    assert!(rows[1].contains("▲ 61,234.25 0.75 14:00:05.123"), "{shown}");

    // What the feed runs into shows, until something comes again. Paused, neither does.
    rig.press(&mut pane, KeyCode::Char('p'));
    assert_eq!(pane.title(&rig.shared), "binance:BTCUSDT tape paused");
    fs::write(rig.root.join("go"), "").unwrap();
    thread::sleep(std::time::Duration::from_millis(100));
    assert!(!screen(&mut rig, &mut pane).contains("reconnecting"));
    rig.press(&mut pane, KeyCode::Char('p'));
    until("in trouble", || {
        screen(&mut rig, &mut pane).contains("reconnecting")
    });
    fs::remove_file(rig.root.join("go")).unwrap();
    until("back", || screen(&mut rig, &mut pane).contains("61,240.50"));
    let shown = screen(&mut rig, &mut pane);
    assert!(!shown.contains("reconnecting"), "{shown}");
    assert!(shown.contains("last minute 3 trades"), "{shown}");

    let Cmd::Chart(symbol, None, true) = rig.press(&mut pane, KeyCode::Char('c')) else {
        panic!("c charts it");
    };
    assert_eq!(symbol, "binance:BTCUSDT");
    for (width, height) in [(1, 1), (18, 4), (30, 6), (200, 60)] {
        rig.rows(&mut pane, width, height);
    }
    assert!(runs(&rig, "started"));
    pane.close(&mut rig.shared);
    drop(pane);
    until("over", || !runs(&rig, "started"));
}

#[test]
fn tapes_of_one_symbol_share_its_feed_until_the_last_closes() {
    let mut rig = Rig::new("tape-shared");
    let quantika = rig.root.join("bin/quantika-cli");
    let line = json!({"quote": {"bid": "1", "bid_qty": "1", "ask": "2", "ask_qty": "1"}});
    // A second line once there's a file.
    let script = format!(
        "#!/bin/sh\necho x >> tries\necho $$ > started\necho '{line}'\n\
         while [ ! -e go ]; do sleep 0.02; done\necho '{line}'\nexec sleep 60\n"
    );
    stub(&quantika, &script);
    rig.shared.quantika = quantika;
    let tape = json!({"pane": "tape", "symbol": "binance:BTCUSDT"});
    let (mut one, mut two) = (rig.open(tape.clone()), rig.open(tape.clone()));
    for pane in [&mut one, &mut two] {
        pane.view.tend(&mut rig.shared);
        until("told", || {
            rig.rows(pane, 60, 6).join("\n").contains("bid 1")
        });
    }
    let tries = |rig: &Rig| fs::read_to_string(rig.root.join("tries")).unwrap().len() / 2;
    assert_eq!(tries(&rig), 1, "one feed for both");
    // Each redraws once for what it hasn't seen, whoever looked first.
    until("both looked", || {
        !one.view.tend(&mut rig.shared) && !two.view.tend(&mut rig.shared)
    });
    fs::write(rig.root.join("go"), "").unwrap();
    until("one has news", || one.view.tend(&mut rig.shared));
    assert!(two.view.tend(&mut rig.shared), "and so has the other");
    one.close(&mut rig.shared);
    drop(one);
    let mut three = rig.open(tape);
    three.view.tend(&mut rig.shared);
    assert_eq!(tries(&rig), 1, "the third joins the one still running");
    assert!(runs(&rig, "started"));
    drop((two, three));
    until("over", || !runs(&rig, "started"));
}

#[test]
fn an_order_book_shows_asks_over_bids_beside_the_trades_or_the_quote_alone() {
    let mut rig = Rig::new("book");
    let quantika = rig.root.join("bin/quantika-cli");
    let book = json!({
        "book": {"ts": 0, "bids": [["100.0", "1.0"], ["99.9", "2.0"]],
            "asks": [["100.1", "1.5"], ["100.2", "2.5"]]},
        "trades": [{"ts": 1_766_325_606_000_000_000_i64, "price": "100.1", "qty": "0.5",
            "side": "buy"}],
        "count": 1, "bought": 0.5, "sold": 0.0,
    });
    // The recent trades come after, and go behind the one heard live.
    let history = json!({"history": {"step": 1, "bars": [], "trades": [
        {"ts": 1_766_325_600_000_000_000_i64, "price": "99.9", "qty": "7", "side": "sell"}]}});
    let quote = json!({"quote": {"bid": "500.1", "bid_qty": "3", "ask": "500.2", "ask_qty": "4"}});
    let script = format!(
        "#!/bin/sh\ncase \"$2\" in\n alpaca:*) echo '{quote}' ;;\n \
         *) echo '{book}'; echo '{history}' ;;\nesac\nexec sleep 60\n"
    );
    stub(&quantika, &script);
    rig.shared.quantika = quantika;
    let mut pane = rig.open(json!({"pane": "book", "symbol": "binance:BTCUSDT"}));
    assert_eq!(pane.title(&rig.shared), "binance:BTCUSDT book");
    let screen = |rig: &mut Rig, pane: &mut Pane, width: u16| {
        pane.view.tend(&mut rig.shared);
        rig.rows(pane, width, 16).join("\n")
    };
    until("both lines", || {
        screen(&mut rig, &mut pane, 100).contains("7.0")
    });
    let shown = screen(&mut rig, &mut pane, 100);
    // Within 10 bp of the middle, 1 bid against 1.5 asked.
    for part in [
        "mid 100.05",
        "spread 0.1 (",
        "±10 bp  bids ▲ 40%",
        "60% ▼ asks",
    ] {
        assert!(shown.contains(part), "no {part:?}:\n{shown}");
    }
    let ladder: Vec<Vec<&str>> = (shown.lines())
        .filter(|row| row.contains('▆'))
        .map(|row| row.split_whitespace().take(3).collect())
        .collect();
    let rows = [
        ["100.2", "2.5", "4.0"],
        ["100.1", "1.5", "1.5"],
        ["100.0", "1.0", "1.0"],
        ["99.9", "2.0", "3.0"],
    ];
    assert_eq!(ladder, rows.map(Vec::from), "{shown}");
    let trades: Vec<String> = (shown.lines())
        .filter_map(|row| row.split(['▲', '▼']).nth(1))
        .filter(|row| row.contains("14:00:"))
        .map(|row| row.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect();
    assert!(trades[0].contains("100.1 0.5 14:00:06"), "{shown}");
    assert!(trades[1].contains("99.9 7.0 14:00:00"), "{shown}");
    // Narrow, the book alone.
    assert!(!screen(&mut rig, &mut pane, 50).contains("14:00:"));
    for (width, height) in [(1, 1), (18, 4), (30, 6), (200, 60)] {
        rig.rows(&mut pane, width, height);
    }

    let mut quoted = rig.open(json!({"pane": "book", "symbol": "alpaca:SPY"}));
    until("quoted", || {
        screen(&mut rig, &mut quoted, 100).contains("no book from its venue")
    });
    let shown = screen(&mut rig, &mut quoted, 100);
    assert!(shown.contains("mid 500.15"), "{shown}");
    let ladder: Vec<&str> = (shown.lines())
        .filter(|row| row.contains('▆'))
        .filter_map(|row| row.split_whitespace().next())
        .collect();
    assert_eq!(ladder, ["500.2", "500.1"], "{shown}");
}

#[test]
fn an_order_surface_maps_the_book_since_its_feed_began_flat_or_in_3d() {
    let mut rig = Rig::new("liquidity");
    let quantika = rig.root.join("bin/quantika-cli");
    let book = json!({"book": {"ts": 0, "bids": [["100.0", "1.0"], ["99.0", "2.0"]],
        "asks": [["101.0", "1.5"], ["102.0", "2.5"]]}});
    let quote = json!({"quote": {"bid": "500.1", "bid_qty": "3", "ask": "500.2", "ask_qty": "4"}});
    let script = format!(
        "#!/bin/sh\ncase \"$2\" in\n alpaca:*) echo '{quote}' ;;\n *) echo '{book}' ;;\nesac\n\
         exec sleep 60\n"
    );
    stub(&quantika, &script);
    rig.shared.quantika = quantika;
    let mut pane = rig.open(json!({"pane": "liquidity", "symbol": "binance:BTCUSDT"}));
    assert_eq!(pane.title(&rig.shared), "binance:BTCUSDT liquidity");
    let screen = |rig: &mut Rig, pane: &mut Pane, width: u16| {
        pane.view.tend(&mut rig.shared);
        rig.rows(pane, width, 20).join("\n")
    };
    until("the book", || {
        screen(&mut rig, &mut pane, 80).contains("liquidity since")
    });
    let shown = screen(&mut rig, &mut pane, 80);
    let clock = |text: &str| {
        text.len() == 8
            && text.chars().enumerate().all(|(at, c)| match at {
                2 | 5 => c == ':',
                _ => c.is_ascii_digit(),
            })
    };
    let caption = (shown.lines()).find_map(|row| row.trim().strip_prefix("liquidity since "));
    let (since, why) = caption.and_then(|rest| rest.split_once(": ")).unwrap();
    assert!(
        clock(since) && why == "no source gives past depth",
        "{shown}"
    );
    assert!(shown.contains("mid 100.5"), "{shown}");
    // Prices down the right, from the best bid to the best ask, farther apart than 10 basis
    // points either side of the middle, and times along the bottom.
    let prices: Vec<f64> = (shown.lines())
        .filter_map(|row| row.split_whitespace().last()?.parse().ok())
        .collect();
    assert!(prices.len() >= 3, "{shown}");
    assert!(
        prices.iter().all(|price| (100.0..=101.0).contains(price)),
        "{prices:?}"
    );
    let last = shown.lines().last().unwrap_or_default();
    assert!(last.split_whitespace().all(clock), "{shown}");

    // In 3D, and kept so.
    assert!(
        pane.view
            .actions()
            .iter()
            .any(|(name, _)| *name == "3 In 3D")
    );
    rig.press(&mut pane, KeyCode::Char('3'));
    assert_eq!(pane.view.saved(&rig.shared)["3d"], true);
    let shown = screen(&mut rig, &mut pane, 80);
    assert!(
        shown.contains("price") && shown.contains("100.0 … 101.0"),
        "{shown}"
    );
    assert!(shown.contains("resting"), "{shown}");
    assert!(
        pane.view
            .actions()
            .iter()
            .any(|(name, _)| *name == "3 Flat")
    );
    let saved = pane.view.saved(&rig.shared);
    let mut again = rig.open(json!({"pane": "liquidity", "symbol": saved["symbol"], "3d": true}));
    again.view.tend(&mut rig.shared);
    assert!(rig.rows(&mut again, 80, 20).join("\n").contains("resting"));
    for (width, height) in [(1, 1), (18, 4), (30, 6), (200, 60)] {
        rig.rows(&mut pane, width, height);
        rig.press(&mut pane, KeyCode::Char('3'));
        rig.rows(&mut pane, width, height);
    }

    let mut quoted = rig.open(json!({"pane": "liquidity", "symbol": "alpaca:SPY"}));
    until("quoted", || {
        screen(&mut rig, &mut quoted, 100).contains("sends no book")
    });
}

#[test]
fn a_trade_surface_counts_what_traded_live_and_before_once() {
    let mut rig = Rig::new("footprint");
    let quantika = rig.root.join("bin/quantika-cli");
    // A trade live 2 seconds ago, then the history line: the same trade again, a sale before it,
    // a bar of a second as that sale was, and one before.
    let script = r#"#!/bin/sh
now=$(date +%s)
s() { echo "$((now - $1))000000000"; }
echo "{\"trades\": [{\"ts\": $(s 2), \"price\": \"100.5\", \"qty\": \"3\", \"side\": \"buy\"}], \"count\": 1, \"bought\": 3.0, \"sold\": 0.0}"
bar() { echo "{\"ts\": $(s $1), \"open\": \"$2\", \"high\": \"$2\", \"low\": \"$2\", \"close\": \"$2\", \"volume\": \"$3\", \"bought\": \"$4\"}"; }
echo "{\"history\": {\"step\": 1000000000, \"bars\": [$(bar 30 99.0 5 1), $(bar 5 100.5 9 9)], \"trades\": [{\"ts\": $(s 5), \"price\": \"100.0\", \"qty\": \"2\", \"side\": \"sell\"}, {\"ts\": $(s 2), \"price\": \"100.5\", \"qty\": \"3\", \"side\": \"buy\"}]}}"
exec sleep 60
"#;
    stub(&quantika, script);
    rig.shared.quantika = quantika;
    let mut pane = rig.open(json!({"pane": "footprint", "symbol": "binance:BTCUSDT"}));
    assert_eq!(pane.title(&rig.shared), "binance:BTCUSDT footprint");
    let screen = |rig: &mut Rig, pane: &mut Pane| {
        pane.view.tend(&mut rig.shared);
        rig.rows(pane, 100, 26).join("\n")
    };
    until("both lines", || {
        screen(&mut rig, &mut pane).contains("4.0×1.0")
    });
    let shown = screen(&mut rig, &mut pane);
    // Sold × bought: the bar's 4 and 1 at 99, the sale of 2 at 100, the live 3 at 100.5, once.
    for part in [
        "traded since ",
        "rows of 0.5",
        "4.0×1.0",
        "2.0×0",
        "0×3.0",
        "cumulative delta -2.0",
        "100.5",
        "99.0",
        "▆",
    ] {
        assert!(shown.contains(part), "no {part:?}:\n{shown}");
    }
    assert!(!shown.contains("×9") && !shown.contains("×6"), "{shown}");
    for (width, height) in [(1, 1), (18, 4), (30, 6), (200, 60)] {
        rig.rows(&mut pane, width, height);
    }
}

#[test]
fn a_flooded_tape_keeps_the_newest_and_wakes_the_app_once() {
    let mut rig = Rig::new("flood");
    let quantika = rig.root.join("bin/quantika-cli");
    let line = json!({"trades": [{"ts": 0, "price": "7", "qty": "1", "side": "buy"}],
        "count": 1000, "bought": 1000.0, "sold": 0.0});
    let last = json!({"trades": [{"ts": 0, "price": "8", "qty": "1", "side": "sell"}],
        "count": 1, "bought": 0.0, "sold": 1.0});
    let script = format!("#!/bin/sh\nyes '{line}' | head -n 5000\necho '{last}'\nexec sleep 60\n");
    stub(&quantika, &script);
    rig.shared.quantika = quantika;
    let mut pane = rig.open(json!({"pane": "tape", "symbol": "binance:BTCUSDT"}));
    pane.view.tend(&mut rig.shared);
    // Nobody looks meanwhile, as when another pane is zoomed.
    let sides = |rig: &mut Rig, pane: &mut Pane, height: u16| -> Vec<String> {
        let rows = rig.rows(pane, 60, height).into_iter();
        let words = |row: String| row.split_whitespace().take(2).collect::<Vec<_>>().join(" ");
        rows.map(words)
            .filter(|row| row.starts_with(['▲', '▼']))
            .collect()
    };
    until("through", || {
        sides(&mut rig, &mut pane, 8)
            .first()
            .is_some_and(|row| row == "▼ 8")
    });
    let shown = sides(&mut rig, &mut pane, 600);
    assert_eq!(shown.len(), 500);
    assert!(shown[1..].iter().all(|row| row == "▲ 7"));
    let top = rig.rows(&mut pane, 60, 8).join("\n");
    assert!(top.contains("last minute 5000001 trades"), "{top}");
    let wakes = rig
        ._rx
        .try_iter()
        .filter(|event| matches!(event, Event::Wake))
        .count();
    assert_eq!(wakes, 1, "the app's queue holds 32");
}

#[test]
fn a_tape_that_ends_says_why_and_connects_again_when_asked() {
    let mut rig = Rig::new("tape-ends");
    let quantika = rig.root.join("bin/quantika-cli");
    let why = "quantika-cli: Alpaca's stock data and orders need an API key";
    stub(
        &quantika,
        &format!("#!/bin/sh\necho x >> tries\necho \"{why}\" >&2\nexit 1\n"),
    );
    rig.shared.quantika = quantika;
    let mut pane = rig.open(json!({"pane": "tape", "symbol": "alpaca:SPY"}));
    let screen = |rig: &mut Rig, pane: &mut Pane| {
        pane.view.tend(&mut rig.shared);
        rig.rows(pane, 80, 10).join("\n")
    };
    until("told", || {
        screen(&mut rig, &mut pane).contains("need an API key. r tries again.")
    });
    let tries = |rig: &Rig| {
        fs::read_to_string(rig.root.join("tries"))
            .unwrap_or_default()
            .len()
            / 2
    };
    for _ in 0..20 {
        screen(&mut rig, &mut pane);
    }
    assert_eq!(tries(&rig), 1, "not over and over by itself");
    rig.press(&mut pane, KeyCode::Char('r'));
    until("tried again", || tries(&rig) == 2);
}

/// What quantika-cli would say of `trades` trades that mostly won.
fn drawn(trades: u64) -> Value {
    let moments: Vec<u64> = (0..=trades).collect();
    let fan: Vec<Vec<f64>> = (moments.iter())
        .map(|&at| {
            [-0.02, -0.01, 0.01, 0.02, 0.03]
                .map(|by| by * at as f64)
                .to_vec()
        })
        .collect();
    let last = fan[fan.len() - 1].clone();
    let traded: Vec<f64> = moments.iter().map(|&at| at as f64 * 0.015).collect();
    json!({
        "backtest": "sma_cross --symbols SPY",
        "trades": trades,
        "paths": 500,
        "seed": 1,
        "shares": [0.05, 0.25, 0.5, 0.75, 0.95],
        "moments": moments,
        "fan": fan,
        "traded": traded,
        "lost": 0.2345,
        "total_return": {"traded": traded[traded.len() - 1], "shares": last},
        "max_drawdown": {"traded": 0.1234, "shares": [0.05, 0.1, 0.15, 0.2, 0.4]},
        "notes": ["USD from Yahoo"],
        "seconds": 0.5,
    })
}

#[test]
fn a_monte_carlo_says_the_chance_of_a_loss_and_draws_others_when_asked() {
    let mut rig = Rig::new("monte-carlo");
    let quantika = rig.root.join("bin/quantika-cli");
    fs::write(rig.root.join("said"), drawn(20).to_string()).unwrap();
    stub(&quantika, "#!/bin/sh\necho \"$@\" >> asked\ncat said\n");
    rig.shared.quantika = quantika.clone();
    let spec = "sma_cross --symbols SPY --paths 500";
    let mut pane = rig.open(json!({"pane": "monte-carlo", "spec": spec}));
    let waiting = rig.rows(&mut pane, 100, 30).join("\n");
    assert!(
        waiting.contains("Enter runs a backtest and draws its trades 500 times."),
        "{waiting}"
    );
    assert!(
        !rig.root.join("asked").exists(),
        "it runs only when asked to"
    );
    let run = |rig: &mut Rig, pane: &mut Pane| {
        rig.press(pane, KeyCode::Enter);
        until("done", || {
            pane.view.tend(&mut rig.shared);
            pane.view
                .actions()
                .iter()
                .any(|(name, _)| *name == "↵ Draw others")
        });
    };
    run(&mut rig, &mut pane);
    let shown = rig.rows(&mut pane, 110, 40).join("\n");
    for part in [
        "Chance of a loss 23.45%",
        "As traded 30.00%",
        "Middle path 20.00%",
        "20 trades drawn 500 times in 0.50 s · drawdowns from trade to trade · USD from Yahoo",
        "So few trades say little about the next ones",
        "as traded        5%       25%       50%       75%       95%",
        "return          30.00%   -40.00%   -20.00%    20.00%    40.00%    60.00%",
        "max drawdown    12.34%     5.00%    10.00%    15.00%    20.00%    40.00%",
        "━ as traded  ━ middle path  ▓ half of them  ░ nine in ten",
        "0 trades",
    ] {
        assert!(shown.contains(part), "no {part:?}:\n{shown}");
    }
    // Narrow, the worst and the middle stay longest, whole.
    let narrow = rig.rows(&mut pane, 46, 40).join("\n");
    assert!(
        narrow.contains("-40.00%") && narrow.contains("20.00%"),
        "{narrow}"
    );
    for (width, height) in [(1, 1), (18, 4), (18, 12), (200, 60)] {
        rig.rows(&mut pane, width, height);
    }

    // Others: the next seed, in the place of the last.
    run(&mut rig, &mut pane);
    run(&mut rig, &mut pane);
    let asked = fs::read_to_string(rig.root.join("asked")).unwrap();
    let seeds: Vec<&str> = asked.lines().collect();
    assert_eq!(
        seeds,
        [
            format!("mc {spec} --json"),
            format!("mc {spec} --seed 2 --json"),
            format!("mc {spec} --seed 3 --json"),
        ]
    );
    assert_eq!(pane.saved(&rig.shared)["spec"], format!("{spec} --seed 3"));
    let Cmd::AskMonteCarlo(Some(edited)) = rig.press(&mut pane, KeyCode::Char('e')) else {
        panic!("e edits it");
    };
    assert_eq!(edited, format!("{spec} --seed 3"));

    // Enough trades aren't called few, and what can't be read says so.
    fs::write(rig.root.join("said"), drawn(30).to_string()).unwrap();
    run(&mut rig, &mut pane);
    assert!(
        !rig.rows(&mut pane, 110, 40)
            .concat()
            .contains("So few trades")
    );
    for (script, why) in [
        (
            "echo 'quantika-cli: it closed no trades to draw from' >&2; exit 1",
            "it closed no trades",
        ),
        ("echo '{\"trades\": 3}'", "unreadable Monte Carlo"),
    ] {
        stub(&quantika, &format!("#!/bin/sh\n{script}\n"));
        rig.press(&mut pane, KeyCode::Enter);
        until("told", || {
            pane.view.tend(&mut rig.shared);
            rig.rows(&mut pane, 80, 20).concat().contains(why)
        });
    }
}

#[test]
fn a_run_s_monte_carlo_is_asked_from_its_pane_and_from_the_runs() {
    let mut rig = Rig::new("ask-monte-carlo");
    let mut run = rig.open(json!({"pane": "backtest", "run": 1}));
    assert!(matches!(
        rig.press(&mut run, KeyCode::Char('m')),
        Cmd::MonteCarlo(1)
    ));
    // One opened with none named shows the newest.
    let mut newest = rig.open(json!({"pane": "backtest"}));
    assert!(matches!(
        rig.press(&mut newest, KeyCode::Char('m')),
        Cmd::MonteCarlo(2)
    ));
    let mut runs = rig.open(json!({"pane": "runs"}));
    rig.rows(&mut runs, 100, 20);
    assert!(matches!(
        rig.press(&mut runs, KeyCode::Char('m')),
        Cmd::MonteCarlo(2)
    ));
}

/// Backtests `spec` over the seeded bars and keeps the run, as its id.
fn backtested(rig: &mut Rig, spec: &str) -> i64 {
    let words: Vec<String> = spec.split_whitespace().map(str::to_owned).collect();
    let id = crate::commands::backtest(&rig.shared.catalog, &words)
        .unwrap()
        .id;
    rig.shared.runs = rig.shared.catalog.runs().unwrap();
    id
}

#[test]
fn a_replay_has_nothing_from_after_its_moment() {
    let mut rig = Rig::new("replay");
    let id = backtested(&mut rig, "sma_cross --symbols SPY fast=5 slow=20");
    let tape = Tape::read(&rig.shared, &What::Run(id), 0).unwrap();
    let all = tape.bars();
    assert_eq!((all.len(), tape.fills.len() > 4), (300, true));
    for count in 1..=all.len() {
        let seen = tape.seen(count);
        assert_eq!(seen.bars, &all[..count]);
        let now = tape.closed(&all[count - 1]);
        assert!(seen.fills.iter().all(|fill| fill.ts < now));
        assert!(seen.equity.iter().all(|point| point.0 <= now));
        // And it lacks nothing from before.
        let next = tape.fills.get(seen.fills.len());
        assert!(next.is_none_or(|fill| fill.ts >= now), "{count}");
        let next = tape.equity.get(seen.equity.len());
        assert!(next.is_none_or(|point| point.0 > now), "{count}");
        // A point a bar, after the one it started from.
        assert_eq!(seen.equity.len(), count + 1);
        assert!(seen.fills.iter().all(|fill| tape.bar_of(fill) < count));
    }
    // Each fill is on the bar it came in, at that bar's open, as market orders fill.
    for fill in &tape.fills {
        assert_eq!(all[tape.bar_of(fill)].open, fill.price);
    }
    assert_eq!(tape.seen(300).fills.len(), tape.fills.len());

    // Over part of the bars, it plays those, from the run's first to its last.
    let spec = "sma_cross --symbols SPY fast=5 slow=20 --from 2022-03-01 --to 2022-06-01";
    let id = backtested(&mut rig, spec);
    let tape = Tape::read(&rig.shared, &What::Run(id), 0).unwrap();
    let days = [tape.bars().first(), tape.bars().last()]
        .map(|bar| quantika_core::time::fmt_date(bar.unwrap().ts));
    assert_eq!(days, ["2022-03-01", "2022-05-31"]);
}

#[test]
fn a_replay_steps_plays_and_stops_at_the_end() {
    let mut rig = Rig::new("replay-keys");
    let id = backtested(&mut rig, "sma_cross --symbols SPY fast=5 slow=20");
    let mut pane = rig.open(json!({"pane": "replay", "run": id}));
    assert_eq!(pane.title(&rig.shared), format!("run #{id} replay"));
    let shown = |rig: &mut Rig, pane: &mut Pane| rig.rows(pane, 120, 40).join("\n");
    let first = shown(&mut rig, &mut pane);
    for part in [
        "‖ 2022-01-08",
        "bar 1 of 300",
        "5 a second",
        "Equity 100,000 +0.00%",
        "Holds nothing",
    ] {
        assert!(first.contains(part), "no {part:?}:\n{first}");
    }
    assert!(
        !first.contains("2022-01-09"),
        "tomorrow isn't there yet:\n{first}"
    );
    let at = |rig: &Rig, pane: &Pane| pane.saved(&rig.shared)["at"].as_u64().unwrap();
    for (key, expected) in [
        (KeyCode::Right, 2),
        (KeyCode::Right, 3),
        (KeyCode::Left, 2),
        (KeyCode::PageDown, 22),
        (KeyCode::PageUp, 2),
        (KeyCode::PageUp, 1),
        (KeyCode::End, 300),
        (KeyCode::Right, 300),
        (KeyCode::Home, 1),
    ] {
        rig.press(&mut pane, key);
        assert_eq!(at(&rig, &pane), expected, "{key:?}");
    }
    // f goes from fill to fill, buys and sells in turn, then to the end.
    let mut holds = Vec::new();
    while at(&rig, &pane) < 300 {
        rig.press(&mut pane, KeyCode::Char('f'));
        holds.push(shown(&mut rig, &mut pane).contains("Long "));
    }
    assert!(holds.len() > 4, "{holds:?}");
    let turns = holds.iter().take(holds.len() - 1).enumerate();
    assert!(
        turns.into_iter().all(|(n, long)| *long == (n % 2 == 0)),
        "{holds:?}"
    );

    // At the end, playing starts over. It ends there again by itself, paused. The session keeps
    // where it was meanwhile, not every bar.
    for _ in 0..10 {
        rig.press(&mut pane, KeyCode::Char('+'));
    }
    assert!(shown(&mut rig, &mut pane).contains("250 a second"));
    rig.press(&mut pane, KeyCode::Char(' '));
    assert!(shown(&mut rig, &mut pane).contains("▶ 2022-01-08"));
    until("halfway", || {
        pane.view.tend(&mut rig.shared);
        !rig.rows(&mut pane, 120, 2).concat().contains("bar 1 of")
    });
    assert_eq!(at(&rig, &pane), 300, "where it rested last");
    until("played", || {
        pane.view.tend(&mut rig.shared);
        rig.rows(&mut pane, 120, 2)
            .concat()
            .contains("‖ 2022-11-03")
    });
    // A step pauses it.
    rig.press(&mut pane, KeyCode::Char('-'));
    rig.press(&mut pane, KeyCode::Char(' '));
    rig.press(&mut pane, KeyCode::Right);
    assert!(shown(&mut rig, &mut pane).contains("‖ "));
    for (width, height) in [(1, 1), (18, 4), (30, 8), (200, 60)] {
        rig.rows(&mut pane, width, height);
    }
    let Cmd::AskReplay = rig.press(&mut pane, KeyCode::Enter) else {
        panic!("Enter asks for another");
    };
}

#[test]
fn a_replay_of_the_past_shows_the_account_that_trades_it() {
    use quantika_broker::{AccountKind, Broker, Event as Did, Order, offered};
    use quantika_core::{AssetClass, Money, Side, time::parse_date};

    let mut rig = Rig::new("past");
    let saved = json!({"pane": "replay", "past": true, "symbol": "AAPL"});
    let mut pane = rig.open(saved.clone());
    let screen = rig.rows(&mut pane, 100, 24).join("\n");
    assert!(screen.contains("No account is in the past"), "{screen}");
    assert!(matches!(
        rig.press(&mut pane, KeyCode::Enter),
        Cmd::OpenAccount
    ));

    // Ten bought at 300 on 2 March, split four for one on the 4th, with a stop loss at 72 then.
    let day = |date: &str| parse_date(date).unwrap();
    let bar = |date: &str, close: f64| Bar {
        ts: day(date) + 14 * HOUR,
        open: Price::from_f64(close),
        high: Price::from_f64(close + 1.0),
        low: Price::from_f64(close - 1.0),
        close: Price::from_f64(close),
        volume: Qty::from_f64(1_000.0),
    };
    let dir = rig.root.join("then");
    let mut broker = Broker::open(&dir).unwrap();
    let cash = Money::from_f64(100_000.0);
    let from = day("2020-03-02");
    let opened = broker.open_past("Crash", "USD", AccountKind::Margin, cash, from);
    let account = opened.unwrap();
    let look = quantika_broker::Look {
        price: Price::from_f64(300.0),
        at: from,
        ..Default::default()
    };
    broker.look(&[("AAPL".into(), look)], from).unwrap();
    let ways = offered("AAPL", AssetClass::Equity, ("USD", 2), "Apple").unwrap();
    let order = Order {
        stop_loss: Some(Price::from_f64(288.0)),
        ..Order::new(Side::Buy, Some(Qty::from_f64(10.0)), "you")
    };
    broker.place(account.id, &ways[0], order, from).unwrap();
    let split = quantika_data::yahoo::Action::Split(4, 1);
    let end = |date: &str| day(date) + 23 * HOUR;
    let aapl = || "AAPL".to_owned();
    let did = [
        (
            end("2020-03-02"),
            Did::Bar(aapl(), bar("2020-03-02", 300.0)),
        ),
        (day("2020-03-04") + 14 * HOUR, Did::Action(aapl(), split)),
        (end("2020-03-04"), Did::Bar(aapl(), bar("2020-03-04", 80.0))),
    ];
    broker.advance(&did).unwrap();
    broker.set_clock(day("2020-03-05")).unwrap();
    rig.shared.accounts.then = Some(crate::accounts::look(&broker, &[], &mut Default::default()));

    // The bars as they'd come, at the prices since the split.
    let bars = vec![bar("2020-03-02", 75.0), bar("2020-03-04", 80.0)];
    let clock = day("2020-03-05");
    let replay = pane.is_mut::<Replay>().unwrap();
    replay.asked = Some((clock, 1));
    let charted = quantika_run::past::Charted {
        bars,
        splits: vec![(day("2020-03-04") + 14 * HOUR, 4.0)],
        tick: Price::from_f64(0.01),
    };
    replay.said.lock().unwrap().bars = Some((aapl(), clock, Ok(charted)));
    assert!(pane.view.tend(&mut rig.shared));
    let screen = rig.rows(&mut pane, 100, 30).join("\n");
    for shown in ["2020-03-04", "day 4 of Crash", "Long 40 at 75.00", "72.00"] {
        assert!(screen.contains(shown), "{shown} isn't in\n{screen}");
    }
    assert_eq!(pane.view.title(&rig.shared), "AAPL in the past, Crash");
    assert_eq!(pane.view.saved(&rig.shared)["past"], true);
    assert!(pane.view.shows(&saved));

    // It doesn't go back, and shows another market when asked to.
    assert!(matches!(rig.press(&mut pane, KeyCode::Left), Cmd::None));
    assert!(matches!(
        rig.press(&mut pane, KeyCode::Enter),
        Cmd::AskLine(..)
    ));
    // An agent's keys go through the account's yes.
    rig.shared.from_socket = true;
    let Cmd::Trade(_, words) = rig.press(&mut pane, KeyCode::Right) else {
        panic!("it went on by itself");
    };
    assert_eq!(
        words,
        [["account", "play", &account.number].map(str::to_owned)]
    );
}

#[test]
fn a_replay_of_a_series_has_no_fills_and_one_of_two_symbols_has_each() {
    let mut rig = Rig::new("replay-series");
    // QQQ, the same bars as SPY's.
    let catalog = &rig.shared.catalog;
    let (id, spy) = catalog.instrument("SPY", "yahoo").unwrap().unwrap();
    let bars = catalog
        .open_series(id, Interval::D1)
        .unwrap()
        .bars()
        .to_vec();
    let qqq = quantika_core::Instrument {
        symbol: "QQQ".into(),
        ..spy
    };
    let id = catalog.put_instrument(&qqq).unwrap();
    catalog
        .save_bars(id, Interval::D1, &bars, "test", true)
        .unwrap();

    let mut data = rig.open(json!({"pane": "data"}));
    let Cmd::ReplayBars(symbol, interval) = rig.press(&mut data, KeyCode::Char('p')) else {
        panic!("p replays the series");
    };
    assert_eq!(
        (symbol.as_str(), interval),
        ("binance:BTCUSDT", Interval::H1)
    );
    let mut pane = rig.open(json!({"pane": "replay", "symbol": "SPY", "interval": "1d", "at": 40}));
    assert_eq!(pane.title(&rig.shared), "SPY 1d replay");
    let shown = rig.rows(&mut pane, 120, 40).join("\n");
    assert!(
        shown.contains("bar 40 of 300") && !shown.contains("Equity"),
        "{shown}"
    );
    let mut none = rig.open(json!({"pane": "replay", "symbol": "SPY", "interval": "1h"}));
    let shown = rig.rows(&mut none, 120, 10).join("\n");
    assert!(shown.contains("No 1h bars of SPY are stored."), "{shown}");
    let mut gone = rig.open(json!({"pane": "replay", "run": 99}));
    let shown = rig.rows(&mut gone, 120, 10).join("\n");
    assert!(
        shown.contains("Run #99 isn't in the catalog any more."),
        "{shown}"
    );

    let id = backtested(&mut rig, "sma_cross --symbols SPY,QQQ fast=5 slow=20");
    let mut pane = rig.open(json!({"pane": "replay", "run": id}));
    rig.press(&mut pane, KeyCode::Char('f'));
    let first = rig.rows(&mut pane, 120, 40).join("\n");
    assert!(first.contains("SPY, one of 2: s for the next"), "{first}");
    assert!(first.contains("Long "), "{first}");
    rig.press(&mut pane, KeyCode::Char('s'));
    let second = rig.rows(&mut pane, 120, 40).join("\n");
    assert!(
        second.contains("QQQ, one of 2") && second.contains("Long "),
        "{second}"
    );
}

#[test]
fn a_correlation_shows_each_pair_of_the_watchlist_and_says_what_is_missing() {
    let mut rig = Rig::new("correlation");
    for watch in rig.shared.catalog.watchlist().unwrap() {
        rig.shared.catalog.remove_watch(&watch.symbol).unwrap();
    }
    let mut pane = rig.open(json!({"pane": "correlation"}));
    let shown = rig.rows(&mut pane, 100, 20).join("\n");
    assert!(shown.contains("It takes two symbols"), "{shown}");

    // B is A upside down, and C, which began late, has few days in common with either.
    let up = bars(300, Interval::D1);
    let mirror: Vec<Bar> = (up.iter())
        .scan((0.0, 100.0), |(last, price), bar| {
            let close = bar.close.to_f64();
            let share = if *last == 0.0 {
                0.0
            } else {
                close / *last - 1.0
            };
            (*last, *price) = (close, *price * (1.0 - share));
            Some(Bar {
                close: Price::from_f64(*price),
                ..*bar
            })
        })
        .collect();
    for (label, bars) in [("A", up.clone()), ("B", mirror), ("C", up[290..].to_vec())] {
        let watch = quantika_data::Watch {
            symbol: label.into(),
            label: format!("{label}-long-name"),
            name: label.into(),
        };
        rig.shared.catalog.add_watch(&watch).unwrap();
        rig.shared
            .bars
            .on_bars((label.into(), Interval::D1), Ok((bars, 2)));
    }
    let mut pane = rig.open(json!({"pane": "correlation"}));
    let shown = rig.rows(&mut pane, 100, 20).join("\n");
    for part in [
        "A-long-name with B-long-name    -1.00    moved opposite each other    over 120 days",
        "last 120 days    apart -1",
        "›-1.00‹",
    ] {
        assert!(shown.contains(part), "no {part:?}:\n{shown}");
    }
    rig.press(&mut pane, KeyCode::Right);
    let shown = rig.rows(&mut pane, 100, 20).join("\n");
    assert!(
        shown.contains("with C-long-name    9 days in common, too few to say"),
        "{shown}"
    );
    rig.press(&mut pane, KeyCode::Char('d'));
    assert_eq!(pane.saved(&rig.shared)["days"], 250);
    rig.press(&mut pane, KeyCode::Down);
    let Cmd::Chart(symbol, None, true) = rig.press(&mut pane, KeyCode::Enter) else {
        panic!("Enter charts the row's symbol");
    };
    assert_eq!(symbol, "B");

    // One that couldn't come is named, and leaves the others be.
    let watch = quantika_data::Watch {
        symbol: "NOPE".into(),
        label: "NOPE".into(),
        name: "NOPE".into(),
    };
    rig.shared.catalog.add_watch(&watch).unwrap();
    assert!(
        rig.rows(&mut pane, 100, 20)
            .join("\n")
            .contains("3 of 4 in")
    );
    let key = ("NOPE".to_owned(), Interval::D1);
    rig.shared.bars.on_bars(key, Err("no such symbol".into()));
    let shown = rig.rows(&mut pane, 100, 20).join("\n");
    assert!(
        shown.contains("no bars of NOPE") && shown.contains("-1.00"),
        "{shown}"
    );
    for (width, height) in [(1, 1), (18, 4), (30, 8), (200, 60)] {
        rig.rows(&mut pane, width, height);
    }
    let shown = rig.rows(&mut pane, 30, 20).join("\n");
    assert!(shown.contains("2 of 4 across"), "{shown}");
}

#[test]
fn markets_show_a_category_by_region_as_a_list_a_heat_map_and_a_map() {
    let mut rig = Rig::new("markets");
    let mut pane = rig.open(json!({"pane": "markets", "category": "indices", "region": "US"}));
    let title = pane.title(&rig.shared);
    assert!(
        title.contains("Indices") && title.contains("United States"),
        "{title}"
    );
    let shown = rig.rows(&mut pane, 120, 20).join("\n");
    for part in ["Indices", "Stocks", " US", " CA", "SP500", "S&P 500", "DOW"] {
        assert!(shown.contains(part), "no {part:?}:\n{shown}");
    }
    let Cmd::Chart(symbol, None, true) = rig.press(&mut pane, KeyCode::Enter) else {
        panic!("Enter charts the market selected");
    };
    assert_eq!(symbol, "^GSPC");
    rig.press(&mut pane, KeyCode::Down);
    let Cmd::Watch(watch) = rig.press(&mut pane, KeyCode::Char('a')) else {
        panic!("a watches it");
    };
    assert_eq!(
        (watch.symbol.as_str(), watch.label.as_str()),
        ("^DJI", "DOW")
    );
    let Cmd::Show(saved) = rig.press(&mut pane, KeyCode::Char('c')) else {
        panic!("c shows the group's correlation");
    };
    assert_eq!(
        saved,
        json!({"pane": "correlation", "category": "indices", "region": "US"})
    );

    // The heat map, from the daily bars there are, and the map.
    let key = ("^GSPC".to_owned(), Interval::D1);
    rig.shared
        .bars
        .on_bars(key, Ok((bars(300, Interval::D1), 2)));
    rig.press(&mut pane, KeyCode::Char('v'));
    assert_eq!(pane.saved(&rig.shared)["view"], "deltas");
    let shown = rig.rows(&mut pane, 120, 20).join("\n");
    for part in [
        "1d",
        "1w",
        "YTD",
        "1y",
        "SP500",
        "%",
        "…",
        "each span on its own scale",
    ] {
        assert!(shown.contains(part), "no {part:?}:\n{shown}");
    }
    rig.press(&mut pane, KeyCode::Char('v'));
    let shown = rig.rows(&mut pane, 120, 20).join("\n");
    assert!(
        shown.contains("SP500") && shown.contains("NASDAQ"),
        "{shown}"
    );
    rig.press(&mut pane, KeyCode::Char('v'));
    assert_eq!(pane.saved(&rig.shared)["view"], "list");

    // The next category keeps the country, and the arrows go through the countries.
    rig.press(&mut pane, KeyCode::Char(']'));
    let saved = pane.saved(&rig.shared);
    assert_eq!(
        (saved["category"].as_str(), saved["region"].as_str()),
        (Some("stocks"), Some("US"))
    );
    rig.press(&mut pane, KeyCode::Right);
    assert_ne!(pane.saved(&rig.shared)["region"], "US");
    rig.press(&mut pane, KeyCode::Char('['));
    rig.press(&mut pane, KeyCode::Char('['));
    assert_eq!(
        pane.saved(&rig.shared)["category"],
        "economy",
        "round to the last"
    );

    // A search goes through the whole library, and charts what it hasn't as a symbol.
    for code in "/toyota".chars().map(KeyCode::Char) {
        rig.press(&mut pane, code);
    }
    rig.press(&mut pane, KeyCode::Enter);
    assert!(pane.title(&rig.shared).contains("toyota"));
    let shown = rig.rows(&mut pane, 120, 20).join("\n");
    assert!(
        shown.contains("Toyota") && shown.contains("found"),
        "{shown}"
    );
    let Cmd::Chart(symbol, ..) = rig.press(&mut pane, KeyCode::Enter) else {
        panic!("Enter charts what's found");
    };
    // Its American shares come first.
    assert_eq!(symbol, "TM");
    rig.press(&mut pane, KeyCode::Char('/'));
    rig.press(&mut pane, KeyCode::Esc);
    for code in "/zzqx1".chars().map(KeyCode::Char) {
        rig.press(&mut pane, code);
    }
    rig.press(&mut pane, KeyCode::Enter);
    let shown = rig.rows(&mut pane, 120, 20).join("\n");
    assert!(shown.contains("nothing in the library"), "{shown}");
    let Cmd::Chart(symbol, ..) = rig.press(&mut pane, KeyCode::Enter) else {
        panic!("Enter charts a symbol the library hasn't");
    };
    assert_eq!(symbol, "ZZQX1");

    // A venue's market isn't Yahoo's, which the watchlist takes.
    let mut pane = rig.open(json!({"pane": "markets", "category": "crypto"}));
    let Cmd::Say(said) = rig.press(&mut pane, KeyCode::Char('a')) else {
        panic!("a says why it doesn't");
    };
    assert!(said.contains("Yahoo's symbols"), "{said}");
}

#[test]
fn a_correlation_of_a_library_group_is_of_its_first_markets() {
    let mut rig = Rig::new("group");
    let saved = json!({"pane": "correlation", "category": "indices", "region": "US"});
    let mut pane = rig.open(saved.clone());
    let title = pane.title(&rig.shared);
    assert!(
        title.contains("Indices") && title.contains("United States"),
        "{title}"
    );
    let shown = rig.rows(&mut pane, 160, 30).join("\n");
    assert!(shown.contains("SP500") && shown.contains("DOW"), "{shown}");
    assert!(pane.view.shows(&saved));
    assert!(!pane.view.shows(&json!({"pane": "correlation"})));
    let watchlist = rig.open(json!({"pane": "correlation"}));
    assert!(
        watchlist
            .view
            .shows(&json!({"pane": "correlation", "days": 60}))
    );
    assert_eq!(watchlist.title(&rig.shared), "Correlation");
}

#[test]
fn alerts_show_how_far_their_prices_are_and_when_they_fired() {
    let mut rig = Rig::new("alerts");
    let catalog = &rig.shared.catalog;
    for alert in catalog.alerts().unwrap() {
        catalog.remove_alert(alert.id).unwrap();
    }
    let mut pane = rig.open(json!({"pane": "alerts"}));
    let shown = rig.rows(&mut pane, 90, 12).join("\n");
    assert!(shown.contains("a adds an alert"), "{shown}");
    // With none, round prices near the watched ones, which Enter asks to add.
    let squeezed: Vec<String> = (shown.lines())
        .map(|row| row.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect();
    for row in [
        "SPY over 103.00 100.00 +3.00% away",
        "SPY under 97.00 100.00 -3.00% away",
    ] {
        assert!(
            squeezed.iter().any(|shown| shown.contains(row)),
            "{row}:\n{shown}"
        );
    }
    assert!(
        matches!(rig.press(&mut pane, KeyCode::Enter), Cmd::AskAlert(Some(text)) if text == "SPY > 103.00")
    );
    rig.press(&mut pane, KeyCode::Down);
    assert!(
        matches!(rig.press(&mut pane, KeyCode::Enter), Cmd::AskAlert(Some(text)) if text == "SPY < 97.00")
    );
    rig.press(&mut pane, KeyCode::Home);
    let catalog = &rig.shared.catalog;
    catalog.add_alert("NOPE", None, 5.0).unwrap();
    catalog.add_alert("EURUSD=X", Some(false), 1.0725).unwrap();
    let fired = catalog.add_alert("SPY", Some(true), 700.0).unwrap();
    catalog.fire_alert(fired, 701.5).unwrap();
    assert!(
        rig.rows(&mut pane, 90, 12)
            .join("\n")
            .contains("no price yet")
    );
    for (symbol, price, decimals) in [("SPY", 690.0, 2), ("EURUSD=X", 1.1, 4)] {
        let last = LastPrice {
            symbol: symbol.into(),
            price,
            decimals,
        };
        rig.shared.prices.insert(symbol.into(), last);
    }
    let shown = rig.rows(&mut pane, 90, 12).join("\n");
    let row = |symbol: &str| -> String {
        let row = shown.lines().find(|row| row.contains(symbol)).unwrap();
        row.split_whitespace().collect::<Vec<_>>().join(" ")
    };
    assert_eq!(
        row("EURUSD=X"),
        "● EURUSD=X under 1.0725 1.1000 -2.50% away"
    );
    assert_eq!(row("NOPE"), "? NOPE at 5.00 — Yahoo has no price");
    assert!(
        row("SPY").starts_with("✓ SPY over 700.00 690.00 20"),
        "{shown}"
    );
    assert!(row("SPY").ends_with(" at 701.50"), "{shown}");

    // The fired one waits again when asked to, and one that waits stays as it is.
    rig.press(&mut pane, KeyCode::End);
    assert!(matches!(
        rig.press(&mut pane, KeyCode::Char('r')),
        Cmd::AlertsChanged
    ));
    let waiting = |rig: &Rig| -> usize {
        let alerts = rig.shared.catalog.alerts().unwrap();
        alerts.iter().filter(|alert| alert.fired.is_none()).count()
    };
    assert_eq!(waiting(&rig), 3);
    assert!(matches!(
        rig.press(&mut pane, KeyCode::Char('r')),
        Cmd::None
    ));
    rig.press(&mut pane, KeyCode::Home);
    assert!(matches!(
        rig.press(&mut pane, KeyCode::Char('d')),
        Cmd::AlertsChanged
    ));
    assert_eq!(waiting(&rig), 2);
    // Another Quantika's shows here too.
    let other = Catalog::open(&rig.root.join("data")).unwrap();
    other.add_alert("QQQ", Some(true), 1.0).unwrap();
    assert!(pane.view.tend(&mut rig.shared));
    assert!(!pane.view.tend(&mut rig.shared));
    assert!(rig.rows(&mut pane, 90, 12).join("\n").contains("QQQ"));
    for (width, height) in [(1, 1), (18, 4), (30, 8), (200, 60)] {
        rig.rows(&mut pane, width, height);
    }
    let mut watchlist = rig.open(json!({"pane": "watchlist"}));
    let Cmd::AskAlert(Some(symbol)) = rig.press(&mut watchlist, KeyCode::Char('!')) else {
        panic!("! asks for one of the selected symbol");
    };
    assert_eq!(symbol, "SPY");
}

#[test]
fn a_widget_asks_first_then_draws_every_chart_and_runs_again_when_its_files_change() {
    let mut rig = Rig::new("widget");
    let folder = rig.root.join("widgets");
    fs::create_dir_all(&folder).unwrap();
    let pixel = image::Rgba([0, 200, 255, 255]);
    image::RgbaImage::from_pixel(4, 4, pixel)
        .save(folder.join("dot.png"))
        .unwrap();
    let frame = json!({"title": "Markets", "charts": [
        {"type": "heatmap", "format": "percent", "rows": ["BTC", "ETH"], "columns": ["1d", "1w"],
         "values": [[0.012, -0.034], [0.021, null]]},
        {"type": "heatmap", "format": "compact", "by": "column", "rows": ["BTC", "ETH"],
         "columns": ["1d", "1w"], "values": [[1e6, 2e6], [3e5, null]]},
        {"type": "table", "format": "price", "columns": ["symbol", "price"], "rows": [["BTC", 61234.5]]},
        {"type": "stat", "items": [{"label": "Breadth", "value": 0.62, "change": 0.05}]},
        {"type": "bars", "labels": ["SOL"], "values": [3.5]},
        {"type": "text", "lines": ["hello from the widget"]},
        {"type": "line", "x": "time", "series": [
            {"name": "BTC", "points": [[1_766_300_000, 1], [1_766_386_400, 2]]},
            {"name": "ETH", "points": [[1_766_300_000, 2], [1_766_386_400, 1]]}]},
        {"type": "candles", "bars": [[1_766_300_000, 1, 2, 0.5, 1.5], [1_766_386_400, 1.5, 3, 1, 2]]},
        {"type": "svg", "svg": "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"4\" height=\"4\"/>"},
        {"type": "png", "path": "widgets/dot.png"},
    ]});
    let spec = |extra: Value| {
        let mut spec = json!({"title": "Markets", "run": ["sh", "widgets/markets.sh"]});
        if let Value::Object(extra) = extra {
            spec.as_object_mut().unwrap().extend(extra);
        }
        fs::write(folder.join("markets.json"), spec.to_string()).unwrap();
    };
    spec(json!({}));
    // A frame, then, once told, an error and a line that isn't a frame.
    let script = format!(
        "echo $$ > started\nprintf '%s\\n' '{frame}'\nwhile [ ! -e go ]; do sleep 0.02; done\n\
         echo warming >&2\necho nope\nexec sleep 60\n"
    );
    fs::write(folder.join("markets.sh"), script).unwrap();
    let mut pane = rig.open(json!({"pane": "widget", "widget": "markets"}));

    // Nothing runs before the user lets the project's widgets run.
    assert!(matches!(pane.view.opened(), Cmd::Trust));
    assert!(rig.draw(&mut pane, 80, 24).contains("Enter asks whether"));
    assert!(matches!(rig.press(&mut pane, KeyCode::Enter), Cmd::Trust));
    assert!(!pane.view.tend(&mut rig.shared) && !runs(&rig, "started"));
    rig.shared.trusted = true;

    let screen = |rig: &mut Rig, pane: &mut Pane| {
        pane.view.tend(&mut rig.shared);
        rig.rows(pane, 120, 100).join("\n")
    };
    until("drawn", || {
        screen(&mut rig, &mut pane).contains("hello from the widget")
    });
    let shown = screen(&mut rig, &mut pane);
    for part in [
        "BTC · 1d  +1.20%",
        "-3.40%",
        // The other heat map follows the selection, its legend that column's.
        "1d: 300.0K",
        "BTC · 1d  1.0M",
        "61,234.50",
        "Breadth 0.6200 ▲5.00%",
        "SOL █",
        "■ BTC  ■ ETH",
        "last 2 +100.00%  high 3  low 0.5000",
    ] {
        assert!(shown.contains(part), "no {part:?}:\n{shown}");
    }
    assert_eq!(pane.title(&rig.shared), "Markets");
    rig.press(&mut pane, KeyCode::Right);
    let shown = screen(&mut rig, &mut pane);
    assert!(
        shown.contains("BTC · 1w  -3.40%") && shown.contains("BTC · 1w  2.0M"),
        "{shown}"
    );
    for (width, height) in [(1, 1), (18, 4), (80, 24), (200, 60)] {
        rig.rows(&mut pane, width, height);
    }

    // A line that isn't a frame says so, over the last one that was.
    fs::write(rig.root.join("go"), "").unwrap();
    until("refused", || {
        screen(&mut rig, &mut pane).contains("Not a frame: not JSON")
    });
    assert!(screen(&mut rig, &mut pane).contains("hello from the widget"));

    // Its program changed: it runs again, the old one ended. This one fails, and says why.
    let second = r#"{"charts": [{"type": "text", "lines": ["second run"]},
        {"type": "surface", "format": "percent", "x": [1, 2, 3], "y": [10, 20],
         "values": [[0.5, 0.4, 0.45], [0.45, 0.4, null]], "names": ["strike", "days"]}]}"#;
    let second = second.replace('\n', " ");
    let script = format!("printf '%s\\n' '{second}'\necho 'no data for BTC' >&2\nexit 4\n");
    fs::write(folder.join("markets.sh"), script).unwrap();
    until("run again", || {
        screen(&mut rig, &mut pane).contains("second run")
    });
    // Its surface, which the arrows turn: it has no heat map for them to move in.
    let shown = screen(&mut rig, &mut pane);
    for part in ["+40.00% ", " +50.00%", "strike → 1 … 3   days ↗ 10 … 20"] {
        assert!(shown.contains(part), "no {part:?}:\n{shown}");
    }
    rig.press(&mut pane, KeyCode::Right);
    rig.press(&mut pane, KeyCode::Right);
    assert!(screen(&mut rig, &mut pane).contains("days ↑ 10 … 20"));
    until("the first ended", || !runs(&rig, "started"));
    until("failed", || {
        screen(&mut rig, &mut pane).contains("It failed: no data for BTC")
    });

    // Its JSON changed: run every second, it's run again once it ends.
    let script = "n=$(cat runs 2>/dev/null || echo 0)\nn=$((n+1))\necho $n > runs\n\
                  printf '{\"charts\": [{\"type\": \"text\", \"lines\": [\"run %s\"]}]}\\n' $n\n";
    fs::write(folder.join("markets.sh"), script).unwrap();
    spec(json!({"every": 1}));
    until("run every second", || {
        screen(&mut rig, &mut pane).contains("run 2")
    });
    assert!(!screen(&mut rig, &mut pane).contains("It failed"));
    pane.close(&mut rig.shared);
}

#[test]
fn a_widget_s_globe_shows_its_features_and_goes_from_one_to_the_next() {
    let mut rig = Rig::new("globe");
    let folder = rig.root.join("widgets");
    fs::create_dir_all(&folder).unwrap();
    let point = |name: &str, lon: f64, lat: f64, value: f64| {
        json!({"type": "Feature", "geometry": {"type": "Point", "coordinates": [lon, lat]},
               "properties": {"name": name, "value": value, "open": "^GSPC"}})
    };
    // The plain map: no tiles asked for.
    let frame = json!({"title": "Exchanges", "charts": [{"type": "globe", "format": "percent",
        "map": "plain", "view": {"lat": 45, "lon": -40, "zoom": 2, "tilt": 35},
        "geojson": {"type": "FeatureCollection", "features": [
            point("NYSE", -74.01, 40.71, 0.012), point("LSE", -0.09, 51.51, -0.004)]}}]});
    let spec = json!({"title": "Exchanges", "run": ["sh", "widgets/globe.sh"]});
    fs::write(folder.join("globe.json"), spec.to_string()).unwrap();
    let script = format!("printf '%s\\n' '{frame}'\nexec sleep 60\n");
    fs::write(folder.join("globe.sh"), script).unwrap();
    rig.shared.trusted = true;
    let mut pane = rig.open(json!({"pane": "widget", "widget": "globe"}));
    let screen = |rig: &mut Rig, pane: &mut Pane| {
        pane.view.tend(&mut rig.shared);
        rig.rows(pane, 120, 40).join("\n")
    };
    until("drawn", || {
        screen(&mut rig, &mut pane).contains("its 2 features")
    });
    let shown = screen(&mut rig, &mut pane);
    for part in [
        "-0.40% ",
        " +1.20%",
        "] [ its 2 features",
        "plain · zoom 2.0",
        "t Tilt",
    ] {
        assert!(shown.contains(part), "no {part:?}:\n{shown}");
    }
    // Enter opens nothing until a place is selected, then what that place says.
    assert!(matches!(rig.press(&mut pane, KeyCode::Enter), Cmd::None));
    rig.press(&mut pane, KeyCode::Char(']'));
    let opened = rig.press(&mut pane, KeyCode::Enter);
    assert!(matches!(&opened, Cmd::Chart(symbol, None, true) if symbol == "^GSPC"));
    rig.press(&mut pane, KeyCode::Char('+'));
    let shown = screen(&mut rig, &mut pane);
    for part in ["▸ NYSE +1.20%", "plain · zoom 3.0"] {
        assert!(shown.contains(part), "no {part:?}:\n{shown}");
    }
    // Round from the first to the last, and back.
    rig.press(&mut pane, KeyCode::Char('['));
    assert!(screen(&mut rig, &mut pane).contains("▸ LSE -0.40%"));
    rig.press(&mut pane, KeyCode::Char(']'));
    assert!(screen(&mut rig, &mut pane).contains("▸ NYSE"));
    for (width, height) in [(1, 1), (18, 4), (80, 24), (200, 60)] {
        rig.rows(&mut pane, width, height);
    }
    pane.close(&mut rig.shared);
}

#[test]
fn a_tool_runs_quantika_s_own_command_unasked_and_r_fetches_it_anew() {
    let mut rig = Rig::new("tool");
    let quantika = rig.root.join("bin/quantika-cli");
    let frame =
        json!({"title": "Movers on binance", "charts": [{"type": "text", "lines": ["up most"]}]});
    stub(
        &quantika,
        &format!("#!/bin/sh\necho \"$@\" >> asked\nprintf '%s\\n' '{frame}'\nexec sleep 60\n"),
    );
    rig.shared.quantika = quantika;
    // A project not let run its programs: its own, not Quantika's.
    rig.shared.trusted = false;
    let mut pane = rig.open(json!({"pane": "widget", "tool": "movers", "values": ["dex"]}));
    assert!(matches!(pane.view.opened(), Cmd::None), "no trust asked");
    let screen = |rig: &mut Rig, pane: &mut Pane| {
        pane.view.tend(&mut rig.shared);
        rig.rows(pane, 100, 20).join("\n")
    };
    until("drawn", || screen(&mut rig, &mut pane).contains("up most"));
    let log = rig.root.join("asked");
    let asked = || fs::read_to_string(&log).unwrap_or_default();
    assert_eq!(asked(), "tool movers dex --follow\n");
    assert!(screen(&mut rig, &mut pane).contains("r Fetch now"));
    rig.press(&mut pane, KeyCode::Char('r'));
    until("fetched anew", || {
        asked().ends_with("tool movers dex --follow --now\n")
    });
    let saved = pane.view.saved(&rig.shared);
    assert_eq!(saved, json!({"tool": "movers", "values": ["dex"]}));
    // / asks for its values, says which there are, and runs it for those given, once checked.
    let Cmd::AskLine(title, now) = rig.press(&mut pane, KeyCode::Char('/')) else {
        panic!("/ asks for its values");
    };
    assert!(
        title.contains("venue: binance, binance-usdm, hyperliquid"),
        "{title}"
    );
    assert_eq!(now, "dex");
    let widget = pane.is_mut::<Widget>().unwrap();
    let wrong = widget.set_values("kraken", &rig.shared).unwrap_err();
    assert!(wrong.contains("no \"kraken\""), "{wrong}");
    widget.set_values(" hyperliquid ", &rig.shared).unwrap();
    until("run for its new values", || {
        screen(&mut rig, &mut pane);
        asked().ends_with("tool movers hyperliquid --follow\n")
    });
    let saved = pane.view.saved(&rig.shared);
    assert_eq!(saved, json!({"tool": "movers", "values": ["hyperliquid"]}));
    let shows = json!({"pane": "widget", "tool": "movers", "values": ["hyperliquid"]});
    assert!(pane.view.shows(&shows));
    assert!(
        !pane
            .view
            .shows(&json!({"pane": "widget", "tool": "movers"})),
        "binance's"
    );
    assert!(
        !pane
            .view
            .shows(&json!({"pane": "widget", "widget": "movers"}))
    );
    pane.close(&mut rig.shared);
    // The defaults where none are given, and nothing run for a tool or a value there isn't.
    let pane = rig.open(json!({"pane": "widget", "tool": "movers"}));
    assert!(
        pane.view
            .shows(&json!({"pane": "widget", "tool": "movers", "values": ["binance"]}))
    );
    // Not even the project's own widget of that name, which would run unasked.
    fs::create_dir_all(rig.root.join("widgets")).unwrap();
    let nope = json!({"title": "Nope", "run": ["sh", "-c", "echo nope >> asked; sleep 60"]});
    fs::write(rig.root.join("widgets/nope.json"), nope.to_string()).unwrap();
    for (saved, why) in [
        (
            json!({"pane": "widget", "tool": "nope"}),
            "No tool named nope",
        ),
        (
            json!({"pane": "widget", "tool": "movers", "values": ["$(id)"]}),
            "no \"$(id)\"",
        ),
    ] {
        let mut pane = rig.open(saved.clone());
        let shown = screen(&mut rig, &mut pane);
        assert!(shown.contains(why), "no {why:?}:\n{shown}");
        rig.press(&mut pane, KeyCode::Char('r'));
        assert!(screen(&mut rig, &mut pane).contains(why));
        let kept = pane.view.saved(&rig.shared);
        assert_eq!(kept["tool"], saved["tool"], "kept as the tool it was");
        assert!(kept["widget"].is_null());
    }
    thread::sleep(std::time::Duration::from_millis(300));
    assert_eq!(asked().lines().count(), 3, "nothing more ran: {}", asked());
}

#[test]
fn a_widget_s_rows_open_what_they_name_and_its_title_says_when_its_data_is_from() {
    let mut rig = Rig::new("opens");
    let folder = rig.root.join("widgets");
    fs::create_dir_all(&folder).unwrap();
    let two_hours = quantika_core::time::now() / quantika_core::time::SECOND - 7_200;
    let frame = json!({"title": "Movers", "at": two_hours, "charts": [{"type": "table",
        "format": "percent", "columns": ["symbol", "price", "day"],
        "formats": [null, "price", null],
        "rows": [["PEPE", 0.001_846, 0.123], ["BTC", 61_234.5, -0.004], ["X", 1, 0]],
        "open": ["binance:PEPEUSDT", {"pane": "options", "symbol": "BTC"}, null]}]});
    let spec = json!({"title": "Movers", "run": ["sh", "widgets/movers.sh"]});
    fs::write(folder.join("movers.json"), spec.to_string()).unwrap();
    fs::write(
        folder.join("movers.sh"),
        format!("printf '%s\\n' '{frame}'\nexec sleep 60\n"),
    )
    .unwrap();
    rig.shared.trusted = true;
    let mut pane = rig.open(json!({"pane": "widget", "widget": "movers"}));
    let screen = |rig: &mut Rig, pane: &mut Pane| {
        pane.view.tend(&mut rig.shared);
        rig.rows(pane, 100, 20).join("\n")
    };
    until("drawn", || screen(&mut rig, &mut pane).contains("PEPE"));
    let shown = screen(&mut rig, &mut pane);
    for part in ["0.001846", "+12.30%", "61,234.50", "-0.40%", "↵ Open"] {
        assert!(shown.contains(part), "no {part:?}:\n{shown}");
    }
    let title = pane.title(&rig.shared);
    assert!(
        title.starts_with("Movers · from ") && title.ends_with("UTC, 2 h ago"),
        "{title}"
    );
    // The first row's chart, the second's pane, and nothing from the third.
    let opened = rig.press(&mut pane, KeyCode::Enter);
    assert!(matches!(&opened, Cmd::Chart(symbol, None, true) if symbol == "binance:PEPEUSDT"));
    rig.press(&mut pane, KeyCode::Down);
    let opened = rig.press(&mut pane, KeyCode::Enter);
    assert!(
        matches!(&opened, Cmd::Show(saved) if *saved == json!({"pane": "options", "symbol": "BTC"}))
    );
    rig.press(&mut pane, KeyCode::End);
    assert!(matches!(rig.press(&mut pane, KeyCode::Enter), Cmd::None));
    // s sorts by each column in turn, words rising and numbers falling, and S turns it over;
    // Enter opens the row shown.
    let order = |rig: &mut Rig, pane: &mut Pane| {
        let shown = screen(rig, pane);
        let mut at: Vec<(usize, &str)> = (["PEPE", "BTC", "X "].iter())
            .map(|name| (shown.find(name).unwrap(), *name))
            .collect();
        at.sort();
        at.into_iter()
            .map(|(_, name)| name.trim())
            .collect::<Vec<_>>()
            .join(" ")
    };
    rig.press(&mut pane, KeyCode::Char('s'));
    assert_eq!(order(&mut rig, &mut pane), "BTC PEPE X");
    assert!(screen(&mut rig, &mut pane).contains("symbol▲"));
    rig.press(&mut pane, KeyCode::Home);
    let opened = rig.press(&mut pane, KeyCode::Enter);
    assert!(matches!(&opened, Cmd::Show(saved) if saved["pane"] == "options"));
    rig.press(&mut pane, KeyCode::Char('s'));
    assert_eq!(
        order(&mut rig, &mut pane),
        "BTC X PEPE",
        "by price, falling"
    );
    rig.press(&mut pane, KeyCode::Char('S'));
    assert_eq!(order(&mut rig, &mut pane), "PEPE X BTC");
    assert!(screen(&mut rig, &mut pane).contains("price▲"));
    rig.press(&mut pane, KeyCode::Char('s'));
    rig.press(&mut pane, KeyCode::Char('s'));
    assert_eq!(
        order(&mut rig, &mut pane),
        "PEPE BTC X",
        "as it came, after the last"
    );
    for (width, height) in [(1, 1), (18, 4), (80, 24), (200, 60)] {
        rig.rows(&mut pane, width, height);
    }
    pane.close(&mut rig.shared);
}

#[test]
fn the_portfolio_shows_each_venue_s_holdings_and_totals_and_reads_the_live_ones_on_m() {
    let mut rig = Rig::new("portfolio");
    let quantika = rig.root.join("bin/quantika-cli");
    let row = |name: &str, qty: f64, value: f64, gain: Option<f64>| json!({"name": name, "qty": qty, "value": value, "gain": gain, "currency": "USDT"});
    let read = json!([
        {"venue": "binance", "rows": [row("USDT", 1000.5, 1000.5, None),
                                      row("BTCUSDT", -0.01, -650.0, Some(-2.5))],
         "totals": [["USDT", 1000.5]], "note": "USD-M futures: 401: Invalid API-key"},
        {"venue": "oanda", "error": "no test keys: quantika-cli keys set NAME --venue oanda"},
        {"venue": "hyperliquid", "rows": [], "totals": [["USDT", 20.0]], "note": null},
    ]);
    stub(
        &quantika,
        &format!("#!/bin/sh\necho \"$@\" >> asked\ncat <<'EOF'\n{read}\nEOF\n"),
    );
    rig.shared.quantika = quantika.clone();
    let mut pane = rig.open(json!({"pane": "portfolio"}));
    let screen = |rig: &mut Rig, pane: &mut Pane| {
        pane.view.tend(&mut rig.shared);
        rig.rows(pane, 120, 30).join("\n")
    };
    until("read", || screen(&mut rig, &mut pane).contains("BTCUSDT"));
    let shown = screen(&mut rig, &mut pane);
    for part in [
        "binance",
        "1,000.50",
        "BTCUSDT",
        "-0.01000000",
        "-650.0000",
        "-2.5000",
        "USD-M futures: 401: Invalid API-key",
        "no test keys: quantika-cli keys set NAME --venue oanda",
        "Nothing held",
        "Totals  100,455.00 EUR   1,020.50 USDT",
    ] {
        assert!(shown.contains(part), "no {part:?}:\n{shown}");
    }
    assert_eq!(pane.title(&rig.shared), "Portfolio, test accounts");
    rig.press(&mut pane, KeyCode::Char('m'));
    assert_eq!(pane.title(&rig.shared), "Portfolio, live accounts");
    let asked = || fs::read_to_string(rig.root.join("asked")).unwrap_or_default();
    until("the live ones read", || {
        asked().contains("portfolio --json --live")
    });
    assert!(asked().starts_with("portfolio --json\n"), "{}", asked());
    for (width, height) in [(1, 1), (18, 4), (80, 24), (200, 60)] {
        rig.rows(&mut pane, width, height);
    }

    // One that fails, with no venue connected, waits its turn too: it isn't run again at once.
    let log = rig.root.join("asked");
    fs::remove_file(&log).unwrap();
    stub(
        &quantika,
        "#!/bin/sh\necho \"$@\" >> asked\necho 'no venue connected' >&2\nexit 1\n",
    );
    let mut pane = rig.open(json!({"pane": "portfolio"}));
    until("the failure shown", || {
        screen(&mut rig, &mut pane).contains("no venue connected")
    });
    for _ in 0..10 {
        screen(&mut rig, &mut pane);
        std::thread::sleep(std::time::Duration::from_millis(30));
    }
    assert_eq!(fs::read_to_string(&log).unwrap(), "portfolio --json\n");
}

#[test]
fn panes_open_on_what_they_were_last_told_and_say_how_old_it_is() {
    let mut rig = Rig::new("kept");
    rig.shared.offline = true;
    let at = now() - 2 * HOUR;
    let story = json!([[
        "Gold climbs on rate bets",
        "https://example.com/gold",
        "Wire",
        at
    ]]);
    keep(&rig.shared, "news+world", story);
    keep(
        &rig.shared,
        "economy",
        json!([["US", "RATE", 4.25, at, 5.5]]),
    );
    let seen = json!({"^GSPC": [6123.45, 2, 1.25, null, null, [6000.0, 6123.45]]});
    keep(&rig.shared, "markets+indices+US", seen);
    for (saved, says) in [
        (json!({"pane": "news"}), "Gold climbs on rate bets"),
        (json!({"pane": "economy"}), "United States: 4.2 in"),
        (
            json!({"pane": "markets", "category": "indices", "region": "US", "view": "list"}),
            "6,123.45",
        ),
    ] {
        let mut pane = rig.open(saved.clone());
        assert!(pane.view.tend(&mut rig.shared), "{saved}");
        let shown = rig.rows(&mut pane, 140, 30).join("\n");
        let kept = shown.contains("Kept from") && shown.contains("offline");
        assert!(shown.contains(says) && kept, "{saved}:\n{shown}");
    }
}

#[test]
fn the_projects_pane_lists_them_and_copies_renames_and_archives_one() {
    let mut rig = Rig::new("projects");
    let config = rig.shared.config.clone();
    let folder = config.with_file_name("projects");
    let tides = folder.join("tides");
    fs::create_dir_all(tides.join(quantika_data::PROJECT_HOME)).unwrap();
    let saved = json!({"root": tides, "layout": {"pane": "chart"}});
    crate::session::save(&config, &tides, &saved).unwrap();
    crate::session::save_config(&config, &json!({"projects": folder})).unwrap();
    rig.shared.root = tides.clone();
    let mut pane = rig.open(json!({"pane": "projects"}));
    // Once a row starts with `first` and says `state`.
    let rows = |rig: &mut Rig, pane: &mut Pane, first: &str, state: &str| {
        until(first, || {
            pane.view.tend(&mut rig.shared);
            let rows = rig.rows(pane, 100, 8);
            rows.iter()
                .any(|row| row.starts_with(first) && row.contains(state))
        });
        rig.rows(pane, 100, 8)
    };
    let listed = rig.rows(&mut pane, 100, 8);
    assert!(
        listed[3].starts_with("tides") && listed[3].contains("here"),
        "at once: {listed:#?}"
    );
    assert_eq!(listed[4].trim(), "", "{listed:#?}");

    let Cmd::AskLine(title, copy) = rig.press(&mut pane, KeyCode::Char('c')) else {
        panic!("no name asked");
    };
    assert_eq!(
        (title.as_str(), copy.as_str()),
        ("Copy tides as", "tides copy")
    );
    let projects = pane.is_mut::<Projects>().unwrap();
    assert!(projects.answer("../away", &rig.shared).is_err());
    rig.press(&mut pane, KeyCode::Char('c'));
    let projects = pane.is_mut::<Projects>().unwrap();
    assert!(matches!(
        projects.answer("tides copy", &rig.shared),
        Ok(Cmd::None)
    ));
    let listed = rows(&mut rig, &mut pane, "tides copy", "recent");
    assert!(listed[1].starts_with("Copied as tides copy"), "{listed:#?}");
    assert!(
        listed[3].starts_with("tides copy"),
        "the copy, selected: {listed:#?}"
    );

    // Another project is renamed at once.
    rig.press(&mut pane, KeyCode::Char('R'));
    let projects = pane.is_mut::<Projects>().unwrap();
    assert!(matches!(
        projects.answer("reef", &rig.shared),
        Ok(Cmd::None)
    ));
    assert!(folder.join("reef").is_dir() && !folder.join("tides copy").exists());
    // The one open here, once the app has closed.
    rig.press(&mut pane, KeyCode::Down);
    rig.press(&mut pane, KeyCode::Char('R'));
    let projects = pane.is_mut::<Projects>().unwrap();
    let Ok(Cmd::RenameHere(to)) = projects.answer("harbor", &rig.shared) else {
        panic!("not renamed once closed");
    };
    assert_eq!(to, folder.join("harbor"));
    assert!(tides.is_dir());

    rig.press(&mut pane, KeyCode::Up);
    rig.press(&mut pane, KeyCode::Char('a'));
    let listed = rows(&mut rig, &mut pane, "reef", "archived");
    assert!(listed[1].starts_with("Archived reef"), "{listed:#?}");
    let Cmd::OpenProject(root) = rig.press(&mut pane, KeyCode::Enter) else {
        panic!("not opened");
    };
    assert_eq!(
        root,
        folder.join("reef"),
        "the one archived, still selected"
    );
    assert!(
        crate::projects::archived(&config).is_empty(),
        "opened, it's back"
    );
    fs::remove_dir_all(config.parent().unwrap()).unwrap();
}

/// The commands that a yes, or `typed`, to what the key `code` asks comes to, as lines.
fn trades(rig: &mut Rig, pane: &mut Pane, code: char, typed: &str) -> Result<Vec<String>, String> {
    let lines = |all: Vec<Words>| all.iter().map(|words| words.join(" ")).collect();
    match rig.press(pane, KeyCode::Char(code)) {
        Cmd::Trade(_, all) => Ok(lines(all)),
        Cmd::AskTrade(_, _, trades) => trades(typed).map(lines),
        _ => Err("it asks nothing".into()),
    }
}

#[test]
fn an_account_shows_all_it_has_and_its_keys_say_what_to_trade() {
    let mut rig = Rig::new("account");
    let mut pane = rig.open(json!({"pane": "account"}));
    let number = {
        let (held, _) = rig.shared.accounts.current().unwrap();
        held.dealer.account.number.clone()
    };
    assert_eq!(pane.title(&rig.shared), "Account: Main");
    // The S&P 500 made a tenth since the day before it opened, and so did the dollar in euros.
    for (symbol, was) in [("^SP500TR", 15_000.0), ("EUR=X", 0.9)] {
        let day = |ago: i64, close: f64| Bar {
            ts: now() - ago * DAY,
            close: Price::from_f64(close),
            ..bars(1, Interval::D1)[0]
        };
        let bars = vec![day(41, was), day(40, 1.0), day(0, was * 1.1)];
        let key = (symbol.to_owned(), Interval::D1);
        rig.shared.bars.on_bars(key, Ok((bars, 2)));
    }
    let screen = rig.rows(&mut pane, 150, 30).join("\n");
    // 100,000, 500 made on SAP, 90 on Apple's and 135 lost on the S&P 500, at 0.9 a dollar.
    for text in [
        "Value 100,455.00 EUR",
        "In all ▲ 455.00 +0.46%",
        "Close-out",
        "only you may trade it",
        "Positions 2",
        "Orders 4",
        "S&P 500, same days ▲ +21.00%",
        "● AAPL",
        "○ ^GSPC",
        "320.00",
        "380.00",
        "-135.00",
    ] {
        assert!(screen.contains(text), "{text} in\n{screen}");
    }
    // In the window its figures are large, over the same facts.
    theme::IN_TEST.set(true);
    let large = rig.rows(&mut pane, 150, 30).join("\n");
    theme::IN_TEST.set(false);
    for text in [
        "100,455.00",
        "+455.00",
        "Cash ",
        "for orders",
        "S&P 500, same days ▲ +21.00%",
        " · since ",
        "only you may trade it",
    ] {
        assert!(large.contains(text), "{text} in\n{large}");
    }

    // The first position: Apple's shares.
    let account = format!("--account {number}");
    let keys = |rig: &mut Rig, pane: &mut Pane, code, typed| trades(rig, pane, code, typed);
    let close = keys(&mut rig, &mut pane, 'x', "").unwrap();
    assert_eq!(close, [format!("close AAPL --as share {account}")]);
    let reverse = keys(&mut rig, &mut pane, 'r', "").unwrap();
    assert_eq!(reverse, [format!("sell AAPL 50 --as share {account}")]);
    let all = keys(&mut rig, &mut pane, 'F', "").unwrap();
    assert_eq!(all, [format!("close --all {account}")]);
    let on_it = keys(&mut rig, &mut pane, 'X', "").unwrap();
    assert_eq!(on_it, [format!("close --all AAPL {account}")]);
    // Its stop loss moves, and its target goes: what's as it was isn't sent again.
    let exits = keys(&mut rig, &mut pane, 'e', "3% 380").unwrap();
    assert_eq!(
        exits,
        [format!("sell AAPL all --stop 3% --as share {account}")]
    );
    let exits = keys(&mut rig, &mut pane, 'e', "320 -").unwrap();
    assert!(
        exits.len() == 1 && exits[0].starts_with("orders cancel "),
        "{exits:?}"
    );
    assert!(keys(&mut rig, &mut pane, 'e', "").is_err());
    // The short one gets out with a buy.
    rig.press(&mut pane, KeyCode::Down);
    let reverse = keys(&mut rig, &mut pane, 'r', "").unwrap();
    assert_eq!(reverse, [format!("buy ^GSPC 6 --as cfd {account}")]);
    let cash = keys(&mut rig, &mut pane, '$', "-250").unwrap();
    assert_eq!(cash, [format!("account withdraw 250 {account}")]);

    rig.press(&mut pane, KeyCode::Char(']'));
    let screen = rig.rows(&mut pane, 150, 30).join("\n");
    assert!(screen.contains("buy 10 AAPL at 330.00 or less"), "{screen}");
    assert!(screen.contains("4.07% away"), "{screen}");
    let waits = |screen: &str| {
        let line = screen.lines().find(|line| line.contains("buy 1 ^GSPC"));
        line.unwrap().to_owned()
    };
    let shut = waits(&screen);
    assert!(shut.contains("Fills when its market opens"), "{screen}");
    // And when that is, once it's known.
    let opens = quantika_core::time::now() + 21 * HOUR + MINUTE / 2;
    let seen = rig.shared.accounts.seen.as_mut().unwrap();
    seen.world.opens.insert("^GSPC".to_owned(), opens);
    let shut = waits(&rig.rows(&mut pane, 150, 30).join("\n"));
    assert!(shut.contains("UTC, in 21 h 0 min"), "{shut}");
    // The newest first: that one, and then the one with a price.
    rig.press(&mut pane, KeyCode::Down);
    let new = keys(&mut rig, &mut pane, 'e', "331.5").unwrap();
    assert!(new[0].ends_with("--limit 331.5"), "{new:?}");
    let cancel = keys(&mut rig, &mut pane, 'x', "").unwrap();
    assert!(cancel[0].starts_with("orders cancel "), "{cancel:?}");

    rig.press(&mut pane, KeyCode::Char(']'));
    let screen = rig.rows(&mut pane, 150, 30).join("\n");
    assert!(screen.contains("Sold 50 SAP.DE at 190.00"), "{screen}");
    assert!(screen.contains("+500.00 EUR"), "{screen}");

    // The statement, a month at a time: that it opened in ends where the next begins.
    rig.press(&mut pane, KeyCode::Char(']'));
    for _ in 0..12 {
        rig.press(&mut pane, KeyCode::Left);
    }
    let screen = rig.rows(&mut pane, 150, 30).join("\n");
    assert!(
        screen.contains("began with 0.00, paid in 100,000.00"),
        "{screen}"
    );
    assert!(screen.contains("+100,000.00 EUR"), "{screen}");
    rig.press(&mut pane, KeyCode::Char('w'));
    let csv = fs::read_to_string(rig.root.join(format!("statement-{number}.csv"))).unwrap();
    assert_eq!(csv.lines().count(), 1 + 5, "{csv}");
    assert!(
        csv.lines().last().unwrap().ends_with("EUR,9500,100500"),
        "{csv}"
    );

    // Its return next to the index's, by months, and then every account there was.
    rig.press(&mut pane, KeyCode::Char(']'));
    let screen = rig.rows(&mut pane, 150, 40).join("\n");
    for text in [
        "Return +0.46%  S&P 500 +21.00%, 20.54 points behind it",
        "━ this account  ━ S&P 500",
        "Made, EUR",
    ] {
        assert!(screen.contains(text), "{text} in\n{screen}");
    }
    let mut old = {
        let (held, _) = rig.shared.accounts.current().unwrap();
        held.record()
    };
    old.account.name = "Before".into();
    old.account.ended = Some(now() - DAY);
    for (_, day) in &mut old.days {
        day.equity += day.paid_in;
    }
    let seen = rig.shared.accounts.seen.as_mut().unwrap();
    seen.past = std::sync::Arc::new(vec![old]);
    rig.press(&mut pane, KeyCode::Char(']'));
    let screen = rig.rows(&mut pane, 150, 40);
    let at = |name: &str| screen.iter().position(|line| line.starts_with(name));
    let (before, main) = (at("Before").unwrap(), at("Main").unwrap());
    assert!(before < main, "the best first\n{}", screen.join("\n"));
    assert!(screen[main].contains("open") && screen[main].contains("-20.54"));
}

#[test]
fn with_no_account_the_pane_opens_one() {
    let mut rig = Rig::new("no-account");
    rig.shared.accounts.seen = None;
    let mut pane = rig.open(json!({"pane": "account"}));
    // There's a file: they're being read.
    let screen = rig.rows(&mut pane, 100, 10).join("\n");
    assert!(screen.contains("Reading your accounts"), "{screen}");
    assert!(matches!(rig.press(&mut pane, KeyCode::Enter), Cmd::None));
    fs::remove_dir_all(&rig.shared.accounts.dir).unwrap();
    let screen = rig.rows(&mut pane, 100, 10).join("\n");
    assert!(
        screen.contains("No account is open. Enter opens one"),
        "{screen}"
    );
    assert_eq!(pane.view.actions()[0].0, "Enter Open an account");
    assert!(matches!(
        rig.press(&mut pane, KeyCode::Enter),
        Cmd::OpenAccount
    ));
}

/// Types `text` in `pane`'s field, then goes to the next.
fn typed(rig: &mut Rig, pane: &mut Pane, text: &str) {
    for c in text.chars() {
        rig.press(pane, KeyCode::Char(c));
    }
    rig.press(pane, KeyCode::Tab);
}

#[test]
fn a_ticket_says_what_its_order_would_do_and_sends_that() {
    let mut rig = Rig::new("ticket");
    let mut pane = rig.open(json!({"pane": "ticket", "symbol": "AAPL"}));
    assert_eq!(pane.title(&rig.shared), "Order: AAPL, Main");
    let shows = |rig: &mut Rig, pane: &mut Pane, texts: &[&str]| {
        for (width, height) in [(110, 34), (60, 40)] {
            let screen = rig.rows(pane, width, height).join("\n");
            for text in texts {
                assert!(screen.contains(text), "{text} in\n{screen}");
            }
        }
    };
    let head = [
        "AAPL  Apple Inc.",
        "344.00 USD +1.18%",
        "Quantity",
        "Stop loss",
    ];
    shows(&mut rig, &mut pane, &head);
    // It starts at how many.
    assert!(
        matches!(rig.press(&mut pane, KeyCode::Enter), Cmd::Say(why) if why.contains("How many"))
    );
    typed(&mut rig, &mut pane, "risk 1%");
    shows(&mut rig, &mut pane, &["risk goes with a stop loss"]);
    typed(&mut rig, &mut pane, "334");
    typed(&mut rig, &mut pane, "2R");
    // A hundredth of 100,455 euros is 1,116.17 dollars, 10 a share: 111, with 25 held already.
    shows(
        &mut rig,
        &mut pane,
        &[
            "111 = 38,184.00 USD = 34,365.60 EUR",
            "334.00, loses 1,224.00 EUR, 1.2% of account",
            "364.00, makes 2,448.00 EUR",
            "-38,184.00",
            "+17,182.80",
            "Buy 111 AAPL",
            "Fills at once",
            "46,684.00 USD is borrowed",
            "take the place of the position's",
        ],
    );

    // In a narrow pane, what it was and what it is.
    let rows = rig.rows(&mut pane, 42, 48);
    let used = rows.iter().find(|row| row.contains("Margin used"));
    let words: Vec<&str> = used.unwrap().split_whitespace().collect();
    assert_eq!(words[3..], ["4,877.25", "22,060.05"], "{rows:#?}");

    // The other fields come before, as the last goes on to the first.
    typed(&mut rig, &mut pane, "");
    let words = |cmd: Cmd| match cmd {
        Cmd::Trade(_, all) if all.len() == 1 => all[0].join(" "),
        Cmd::Say(why) => why,
        _ => "nothing".to_owned(),
    };
    for (key, times) in [(KeyCode::Tab, 2), (KeyCode::Char('l'), 1)] {
        for _ in 0..times {
            rig.press(&mut pane, key);
        }
    }
    // A limit order's price starts at the one now.
    shows(
        &mut rig,
        &mut pane,
        &["344", "0.00% over the price", "Good until"],
    );
    rig.press(&mut pane, KeyCode::Tab);
    typed(&mut rig, &mut pane, "340");
    shows(
        &mut rig,
        &mut pane,
        &["340.00, 1.16% under the price", "1.16% away"],
    );
    let sent = words(rig.press(&mut pane, KeyCode::Enter));
    assert_eq!(
        sent,
        "buy AAPL risk 1% --as share --limit 340 --sl 334 --tp 2R --account Main"
    );
    // A second Enter doesn't send it again.
    let again = words(rig.press(&mut pane, KeyCode::Enter));
    assert!(again.contains("How many"), "{again}");

    // More than there's margin for is said before it's sent, and where it is.
    typed(&mut rig, &mut pane, "5000");
    shows(&mut rig, &mut pane, &["of margin and", "you can buy"]);
    rig.press(&mut pane, KeyCode::Esc);
    let state = pane.saved(&rig.shared);
    assert_eq!(state["symbol"], "AAPL");
    assert!(state["size"].is_null(), "{state}");

    // What goes with any market stays for another one, and a price doesn't.
    typed(&mut rig, &mut pane, "risk 1%");
    typed(&mut rig, &mut pane, "334");
    typed(&mut rig, &mut pane, "2R");
    typed(&mut rig, &mut pane, "SAP.DE");
    let state = pane.saved(&rig.shared);
    let kept = [&state["symbol"], &state["size"], &state["sl"], &state["tp"]];
    assert_eq!(
        kept,
        ["SAP.DE".into(), "risk 1%".into(), Value::Null, "2R".into()].each_ref()
    );
    shows(&mut rig, &mut pane, &["Looking for SAP.DE"]);
    (rig.shared.accounts).on_quoted("SAP.DE".into(), Err("Yahoo is down".into()));
    shows(&mut rig, &mut pane, &["Yahoo is down"]);

    // An agent can fill one in.
    let filled = json!({"pane": "ticket", "symbol": "AAPL", "side": "sell", "as": "cfd",
        "size": "5", "type": "trailing stop", "trail": "2%", "until": "today"});
    let mut pane = rig.open(filled);
    shows(
        &mut rig,
        &mut pane,
        &["AAPL CFD", "6.88 behind its best price", "Sell 5 AAPL CFD"],
    );
    let sent = words(rig.press(&mut pane, KeyCode::Enter));
    assert_eq!(
        sent,
        "sell AAPL 5 --as cfd --trail 2% --until today --account Main"
    );

    // A basket's goes to the command as it is, an order a member.
    let mut pane =
        rig.open(json!({"pane": "ticket", "symbol": "basket:crypto", "size": "1000 USD"}));
    shows(&mut rig, &mut pane, &["A basket: an order for each member"]);
    let sent = words(rig.press(&mut pane, KeyCode::Enter));
    assert_eq!(sent, "buy basket:crypto 1000 USD --account Main");
}

#[test]
fn a_ticket_s_buttons_show_however_small_it_is_and_do_what_they_say() {
    let mut rig = Rig::new("buttons");
    for in_window in [false, true] {
        theme::IN_TEST.set(in_window);
        for (width, height) in [(30, 13), (44, 20), (60, 40), (80, 50), (120, 60), (240, 70)] {
            let mut pane = rig.open(json!({"pane": "ticket", "symbol": "AAPL"}));
            // Clicks the last of the cells that say `text`.
            let click = |rig: &mut Rig, pane: &mut Pane, text: &str| {
                let rows = rig.rows(pane, width, height);
                let found = rows.iter().enumerate().rev().find_map(|(y, row)| {
                    Some((row[..row.rfind(text)?].chars().count() as u16, y as u16))
                });
                let (column, row) =
                    found.unwrap_or_else(|| panic!("{text} at {width}x{height}: {rows:#?}"));
                let mouse = MouseEvent {
                    kind: MouseEventKind::Down(MouseButton::Left),
                    column,
                    row,
                    modifiers: KeyModifiers::NONE,
                };
                pane.view.on_mouse(mouse, &mut rig.shared)
            };
            typed(&mut rig, &mut pane, "5");
            // The other side is only picked: what's sent is what was shown.
            assert!(matches!(click(&mut rig, &mut pane, "Sell"), Cmd::None));
            let sent = click(&mut rig, &mut pane, "Sell 5 AAPL");
            let Cmd::Trade(_, words) = sent else {
                panic!("nothing sent at {width}x{height}");
            };
            assert_eq!(words[0].join(" "), "sell AAPL 5 --as share --account Main");
            assert!(matches!(click(&mut rig, &mut pane, "Buy"), Cmd::None));
            if height < 40 {
                continue;
            }
            click(&mut rig, &mut pane, "25%");
            click(&mut rig, &mut pane, "stop limit");
            let screen = rig.rows(&mut pane, width, height).join("\n");
            assert!(screen.contains("Stop price") && screen.contains("Limit price"));
            click(&mut rig, &mut pane, "market");
            for _ in 0..3 {
                click(&mut rig, &mut pane, "−"); // The last is the target's.
            }
            let Cmd::Trade(_, words) = rig.press(&mut pane, KeyCode::Enter) else {
                panic!("nothing sent at {width}x{height}");
            };
            assert_eq!(
                words[0].join(" "),
                "buy AAPL 25% --as share --tp 0.5% --account Main"
            );
        }
    }
    theme::IN_TEST.set(false);
}

#[test]
fn with_no_account_a_ticket_shows_the_market_and_a_button_that_opens_one() {
    let mut rig = Rig::new("no-ticket");
    rig.shared.accounts.seen = Some(Default::default());
    let mut pane = rig.open(json!({"pane": "ticket", "symbol": "AAPL"}));
    let rows = rig.rows(&mut pane, 60, 30);
    let row = rows.iter().rposition(|row| row.contains("Open an account"));
    let mouse = MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: 30,
        row: row.unwrap() as u16,
        modifiers: KeyModifiers::NONE,
    };
    assert!(matches!(
        pane.view.on_mouse(mouse, &mut rig.shared),
        Cmd::OpenAccount
    ));
}

#[test]
fn b_trades_the_market_selected_in_a_pane() {
    let mut rig = Rig::new("buy");
    for (state, market) in [
        (json!({"pane": "chart", "symbol": "SPY"}), "SPY"),
        (json!({"pane": "watchlist"}), "SPY"),
        (json!({"pane": "account"}), "AAPL"),
        (
            json!({"pane": "tape", "symbol": "binance:BTCUSDT"}),
            "binance:BTCUSDT",
        ),
        (
            json!({"pane": "book", "symbol": "binance:BTCUSDT"}),
            "binance:BTCUSDT",
        ),
        (
            json!({"pane": "markets", "category": "indices", "region": "US"}),
            "^GSPC",
        ),
    ] {
        let mut pane = rig.open(state.clone());
        rig.draw(&mut pane, 120, 40);
        assert!(
            matches!(rig.press(&mut pane, KeyCode::Char('b')), Cmd::Order),
            "{state}"
        );
        assert_eq!(
            pane.view.market(&rig.shared).as_deref(),
            Some(market),
            "{state}"
        );
        pane.close(&mut rig.shared);
    }
    let econ = rig.open(json!({"pane": "economy"}));
    assert_eq!(econ.view.market(&rig.shared), None);
}

#[test]
fn a_chart_shows_what_the_account_has_in_its_market() {
    let rig = Rig::new("levels");
    let accounts = &rig.shared.accounts;
    // Bought 25 at 340 with a stop loss at 320, a target at 380 and more wanted at 330.
    let on = accounts.on_chart("AAPL");
    let mut prices: Vec<f64> = on.levels.iter().map(|(price, _)| *price).collect();
    prices.sort_by(f64::total_cmp);
    assert_eq!(prices, [320.0, 330.0, 340.0, 380.0]);
    let [(what, line)] = &on.held[..] else {
        panic!("{} held", on.held.len());
    };
    assert_eq!((what.as_str(), line.qty.to_f64()), ("held", 25.0));
    assert!(matches!(on.fills[..], [(_, 340.0, true)]), "{:?}", on.fills);
    // One that's closed leaves its two fills.
    let sold = accounts.on_chart("SAP.DE");
    assert!(sold.levels.is_empty() && sold.held.is_empty());
    assert!(matches!(
        sold.fills[..],
        [(_, 180.0, true), (_, 190.0, false)]
    ));
    assert!(accounts.on_chart("SPY").levels.is_empty());
}

#[test]
fn a_chart_draws_the_account_s_prices_in_its_unit() {
    let mut rig = Rig::new("lines");
    let mut series = bars(300, Interval::D1);
    for bar in &mut series {
        let price = |to: f64| Price::from_f64(to);
        (bar.open, bar.high, bar.low, bar.close) =
            (price(338.0), price(350.0), price(325.0), price(344.0));
    }
    let key = ("AAPL".to_owned(), Interval::D1);
    rig.shared.bars.on_bars(key, Ok((series, 2)));
    let mut pane = rig.open(json!({"pane": "chart", "symbol": "AAPL", "timeframe": "1d"}));
    let rows = rig.rows(&mut pane, 100, 40);
    let screen = rows.join("\n");
    assert!(screen.contains("25 held +90.00 EUR"), "{screen}");
    // In the window its price is large, and what its title says is there too.
    for width in [85, 130] {
        theme::IN_TEST.set(true);
        let large = rig.rows(&mut pane, width, 40).join("\n");
        theme::IN_TEST.set(false);
        assert!(large.contains("AAPL  344.00"), "{large}");
        let said = "25 held +90.00 EUR · on screen ▲";
        assert!(large.contains(said), "{large}");
    }
    // 380 is further than half of what's shown again: it doesn't flatten the chart.
    let ends = |text: &str| rows.iter().any(|row| row.trim_end().ends_with(text));
    for (price, drawn) in [
        ("320.00", true),
        ("330.00", true),
        ("340.00", true),
        ("380.00", false),
    ] {
        assert_eq!(ends(price), drawn, "{price} in\n{screen}");
    }
}

#[test]
fn a_chart_of_yahoo_s_forms_its_last_bar_from_the_prices_that_come_live() {
    let mut rig = Rig::new("chart-live");
    let mut series = bars(30, Interval::D1);
    for bar in &mut series {
        let price = Price::from_f64(100.0);
        (bar.open, bar.high, bar.low, bar.close) = (price, price, price, price);
    }
    let last = series.last().unwrap().ts;
    rig.shared
        .bars
        .on_bars(("AAPL".to_owned(), Interval::D1), Ok((series, 2)));
    let mut pane = rig.open(json!({"pane": "chart", "symbol": "AAPL", "timeframe": "1d"}));
    assert_eq!(pane.view.follows(&rig.shared), ["AAPL"]);
    let came = |rig: &mut Rig, pane: &mut Pane, price, regular| {
        let tick = quantika_data::live::Tick {
            symbol: "AAPL".into(),
            price,
            at: last + HOUR,
            regular,
            change: None,
        };
        rig.shared.live_prices = [("AAPL".to_owned(), tick)].into();
        pane.view.tend(&mut rig.shared);
        rig.rows(pane, 100, 30).join("\n")
    };
    // After hours, nothing; in the session, the day's bar goes to it.
    let screen = came(&mut rig, &mut pane, 90.0, false);
    assert!(
        screen.contains("O 100.00  H 100.00  L 100.00  C 100.00"),
        "{screen}"
    );
    let screen = came(&mut rig, &mut pane, 101.5, true);
    assert!(
        screen.contains("O 100.00  H 101.50  L 100.00  C 101.50"),
        "{screen}"
    );
    // A venue's symbol has its own feed: nothing to follow.
    let venue = rig.open(json!({"pane": "chart", "symbol": "binance:BTCUSDT"}));
    assert!(venue.view.follows(&rig.shared).is_empty());
}

#[test]
fn a_chart_reads_the_bar_under_the_pointer_and_marks_its_price_and_time() {
    let mut rig = Rig::new("crosshair");
    let mut series = bars(300, Interval::D1);
    for (k, bar) in series.iter_mut().enumerate() {
        let price = |to: f64| Price::from_f64(to);
        let close = 100.0 + k as f64;
        (bar.open, bar.high, bar.low, bar.close) = (
            price(close),
            price(close + 1.0),
            price(close - 1.0),
            price(close),
        );
    }
    let when = |k: usize| quantika_core::time::fmt_date(series[k].ts);
    let key = ("AAPL".to_owned(), Interval::D1);
    rig.shared.bars.on_bars(key, Ok((series.clone(), 2)));
    let mut pane = rig.open(json!({"pane": "chart", "symbol": "AAPL", "timeframe": "1d"}));
    // Not in the Quantika window: no pointer, and no crosshair.
    let screen = rig.rows(&mut pane, 100, 40).join("\n");
    assert!(
        screen.contains(&format!("{}  O 399.00", when(299))),
        "{screen}"
    );
    rig.shared.crosshairs.clear();

    // In it, off the picture: where it is.
    rig.shared.pointer = Some((0, 0));
    let screen = rig.rows(&mut pane, 100, 40).join("\n");
    assert!(
        screen.contains(&format!("{}  O 399.00", when(299))),
        "{screen}"
    );
    assert_eq!(
        rig.shared.crosshairs.len(),
        1,
        "it follows the pointer there"
    );
    let picture = rig.shared.crosshairs.pop().unwrap();

    // Over the picture's 41st column, at the top of its prices: a bar a column, so the 41st shown.
    let (width, height) = crate::media::cell_size();
    let (width, height) = (u32::from(width), u32::from(height));
    let x = (u32::from(picture.x) + 40) * width + width / 2;
    rig.shared.pointer = Some((x, u32::from(picture.y) * height + height / 2));
    let rows = rig.rows(&mut pane, 100, 40);
    let screen = rows.join("\n");
    let k = 300 - usize::from(picture.width) + 40;
    assert!(
        screen.contains(&format!("{}  O {}.00", when(k), 100 + k)),
        "{screen}"
    );
    // Its time on the bottom row, under it.
    let at = usize::from(picture.x) + 40 - when(k).len() / 2;
    let bottom: String = rows[39].chars().skip(at).collect();
    assert!(bottom.starts_with(&when(k)), "{}", rows[39]);
    // Clear of the axis's own times.
    let after: String = bottom.chars().skip(when(k).len()).take(1).collect();
    let before: String = rows[39].chars().skip(at - 1).take(1).collect();
    assert_eq!(
        (before.as_str(), after.as_str()),
        (" ", " "),
        "{}",
        rows[39]
    );
    // Under a popup, it's left alone.
    rig.shared.crosshairs.clear();
    rig.shared.covered = ratatui::layout::Rect::new(0, 0, 100, 40);
    let screen = rig.rows(&mut pane, 100, 40).join("\n");
    assert!(
        screen.contains(&format!("{}  O 399.00", when(299))),
        "{screen}"
    );
}

#[test]
fn a_chart_keeps_levels_and_lines_drawn_on_each_market_and_a_level_becomes_an_alert() {
    let mut rig = Rig::new("drawings");
    let mut series = bars(300, Interval::D1);
    for (k, bar) in series.iter_mut().enumerate() {
        let close = Price::from_f64(100.0 + k as f64);
        (bar.open, bar.high, bar.low, bar.close) = (close, close, close, close);
    }
    let ts = |k: usize| series[k].ts;
    rig.shared
        .bars
        .on_bars(("AAPL".to_owned(), Interval::D1), Ok((series.clone(), 2)));
    let mut pane = rig.open(json!({"pane": "chart", "symbol": "AAPL", "timeframe": "1d"}));
    // Each key goes where the chart was last drawn aiming: here, at the cursor's close.
    let key = |rig: &mut Rig, pane: &mut Pane, code| {
        let cmd = rig.press(pane, code);
        rig.rows(pane, 100, 40);
        cmd
    };
    let drawn = |rig: &Rig, pane: &Pane| pane.view.saved(&rig.shared)["drawings"].clone();
    rig.rows(&mut pane, 100, 40);
    for _ in 0..10 {
        key(&mut rig, &mut pane, KeyCode::Left);
    }
    key(&mut rig, &mut pane, KeyCode::Char('h'));
    assert_eq!(drawn(&rig, &pane), json!({"AAPL": [{"level": 389.0}]}));
    // A line from bar 284 to 287.
    for _ in 0..5 {
        key(&mut rig, &mut pane, KeyCode::Left);
    }
    let said = key(&mut rig, &mut pane, KeyCode::Char('t'));
    assert!(matches!(said, Cmd::Say(_)), "it says how to end it");
    for _ in 0..3 {
        key(&mut rig, &mut pane, KeyCode::Right);
    }
    key(&mut rig, &mut pane, KeyCode::Char('t'));
    let line = json!({"line": [[ts(284), 384.0], [ts(287), 387.0]]});
    assert_eq!(
        drawn(&rig, &pane),
        json!({"AAPL": [{"level": 389.0}, line]})
    );
    // Its level, the nearest, as an alert: under the last close.
    assert!(matches!(
        key(&mut rig, &mut pane, KeyCode::Char('!')),
        Cmd::AskAlert(Some(text)) if text == "AAPL < 389.00"
    ));
    // Kept with the layout, and drawn: the level's price on the right, over what's drawn there.
    let saved = pane.view.saved(&rig.shared);
    let mut layout = saved.clone();
    layout["pane"] = json!("chart");
    let mut again = rig.open(layout);
    assert_eq!(again.view.saved(&rig.shared), saved);
    let screen = rig.rows(&mut again, 100, 40).join("\n");
    assert!(screen.contains("389.00"), "{screen}");

    // `d` takes off the nearest, at the cursor's bar: the line, on it, then the level.
    key(&mut rig, &mut pane, KeyCode::Char('d'));
    assert_eq!(drawn(&rig, &pane), json!({"AAPL": [{"level": 389.0}]}));
    key(&mut rig, &mut pane, KeyCode::Char('d'));
    assert_eq!(drawn(&rig, &pane), json!({}));
    // With no level, an alert is asked for of its market alone.
    assert!(matches!(
        key(&mut rig, &mut pane, KeyCode::Char('!')),
        Cmd::AskAlert(Some(text)) if text == "AAPL"
    ));
    // A line begun and ended on one bar is none, and Esc drops one begun.
    key(&mut rig, &mut pane, KeyCode::Char('t'));
    key(&mut rig, &mut pane, KeyCode::Char('t'));
    key(&mut rig, &mut pane, KeyCode::Char('t'));
    key(&mut rig, &mut pane, KeyCode::Esc);
    key(&mut rig, &mut pane, KeyCode::Left);
    key(&mut rig, &mut pane, KeyCode::Char('t'));
    key(&mut rig, &mut pane, KeyCode::Char('t'));
    assert_eq!(drawn(&rig, &pane), json!({}));
}

#[test]
fn the_portfolio_lists_accounts_of_virtual_money_with_the_venues() {
    let mut rig = Rig::new("owned");
    let read = crate::portfolio::owned(rig.shared.accounts.seen.as_ref().unwrap());
    // What the account is worth, and its rows add up to that: at 0.9 a dollar, its S&P 500 by
    // what it made.
    let totals = crate::portfolio::totals(&read);
    assert_eq!(totals, [("EUR".to_owned(), 100_455.0)]);
    let mut pane = rig.open(json!({"pane": "portfolio"}));
    let screen = rig.rows(&mut pane, 80, 30).join("\n");
    for text in [
        "Main, virtual money",
        "Cash",
        "AAPL",
        "^GSPC",
        "EUR",
        "Totals  100,455.00",
    ] {
        assert!(screen.contains(text), "{text} in\n{screen}");
    }
    let mut live = rig.open(json!({"pane": "portfolio", "live": true}));
    let screen = rig.rows(&mut live, 80, 30).join("\n");
    assert!(!screen.contains("virtual money"), "{screen}");
}

#[test]
fn a_basket_shows_what_each_member_did() {
    use quantika_run::basket::{Basket, Day, Rebalance};
    let mut rig = Rig::new("basket");
    let mut pane = rig.open(json!({"pane": "basket", "basket": "test"}));
    // 5 units of A and half a unit of B: 100, 150, then 125.
    let day = |at: i64, level: f64, closes: [f64; 2]| Day {
        bar: Bar {
            ts: at * DAY,
            open: Price::from_f64(level),
            high: Price::from_f64(level),
            low: Price::from_f64(level),
            close: Price::from_f64(level),
            volume: Qty::default(),
        },
        closes: closes.to_vec(),
        units: vec![5.0, 0.5],
    };
    let basket = Basket {
        name: "test".into(),
        title: "Test basket".into(),
        start: 0,
        currency: "USD".into(),
        rebalance: Rebalance::Never,
        geometric: false,
        members: vec![("A".into(), 0.5), ("B".into(), 0.5)],
    };
    let days = vec![
        day(0, 100.0, [10.0, 100.0]),
        day(1, 150.0, [20.0, 100.0]),
        day(2, 125.0, [20.0, 50.0]),
    ];
    pane.is_mut::<BasketPane>()
        .unwrap()
        .worked(Ok((basket, days)));
    let shown = rig.rows(&mut pane, 100, 30).join("\n");
    assert!(
        shown.contains("Test basket · USD · rebalanced never · +25.00% since 1970-01-01"),
        "{shown}"
    );
    let row = |name: &str| {
        let line = shown
            .lines()
            .find(|line| line.starts_with(&format!("{name} ")));
        line.unwrap_or_default()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    };
    // Its weight, its drift to 80% of the basket, its move and what it made of the basket's 25%.
    assert!(
        row("A").starts_with("A 50.0% +30.00% +100.00% +50.00%"),
        "{shown}"
    );
    assert!(
        row("B").starts_with("B 50.0% -30.00% -50.00% -25.00%"),
        "{shown}"
    );
    assert!(
        matches!(rig.press(&mut pane, KeyCode::Enter), Cmd::Chart(symbol, None, true) if symbol == "A")
    );
    rig.press(&mut pane, KeyCode::Char('d'));
    assert_eq!(pane.saved(&rig.shared)["window"], "all");
    assert_eq!(pane.saved(&rig.shared)["chart"]["symbol"], "basket:test");
}

#[test]
fn a_grid_charts_a_basket_s_index_then_its_members() {
    let mut rig = Rig::new("charts");
    let mut pane = rig.open(json!({"pane": "charts", "basket": "gold-silver"}));
    for (symbol, by) in [("basket:gold-silver", 1.0), ("GLD", 2.0), ("SLV", 0.5)] {
        let bars: Vec<Bar> = (bars(200, Interval::D1).into_iter())
            .map(|bar| Bar {
                close: Price::from_f64(bar.close.to_f64() * by),
                ..bar
            })
            .collect();
        rig.shared
            .bars
            .on_bars((symbol.into(), Interval::D1), Ok((bars, 2)));
    }
    let shown = rig.rows(&mut pane, 100, 20).join("\n");
    for symbol in ["basket:gold-silver", "GLD", "SLV"] {
        assert!(shown.contains(&format!("{symbol} ")), "{symbol}:\n{shown}");
    }
    assert!(shown.contains('▲') || shown.contains('▼'), "{shown}");
    // Arrows pick one, Enter charts it at the grid's timeframe, and ] [ skip what's made of
    // shorter bars.
    rig.press(&mut pane, KeyCode::Right);
    let cmd = rig.press(&mut pane, KeyCode::Enter);
    assert!(matches!(&cmd, Cmd::Chart(symbol, Some(6), true) if symbol == "GLD"));
    assert_eq!(pane.view.market(&rig.shared).as_deref(), Some("GLD"));
    rig.press(&mut pane, KeyCode::Char('['));
    assert_eq!(pane.saved(&rig.shared)["timeframe"], "1h");
    rig.press(&mut pane, KeyCode::Char(']'));
    rig.press(&mut pane, KeyCode::Char(']'));
    assert_eq!(pane.saved(&rig.shared)["timeframe"], "1wk");
    // One that can't be read says why.
    let mut none = rig.open(json!({"pane": "charts", "basket": "nothing"}));
    let shown = rig.rows(&mut none, 100, 10).join("\n");
    assert!(
        shown.contains("Nothing to chart: no basket nothing"),
        "{shown}"
    );
}

#[test]
fn the_world_board_shows_every_kind_of_market_and_trades_charts_and_lists_them() {
    let mut rig = Rig::new("world");
    rig.shared.offline = true;
    let seen = |price: f64, change: f64, open| {
        json!([
            price,
            2,
            change,
            null,
            null,
            [price * 0.99, price],
            open,
            null
        ])
    };
    let kept = json!({"^GSPC": seen(6912.4, 0.41, true), "^N225": seen(50123.0, -0.61, false),
        "ETH-USD": seen(2987.65, -1.72, true)});
    keep(&rig.shared, "world", kept);
    let mut pane = rig.open(json!({"pane": "world"}));
    assert!(pane.view.tend(&mut rig.shared));
    let buffer = rig.screen(&mut pane, 160, 40);
    let rows: Vec<String> = (0..40)
        .map(|y| (0..160).map(|x| buffer[(x, y)].symbol()).collect())
        .collect();
    let shown = rows.join("\n");
    let title = pane.view.title(&rig.shared);
    assert!(title.starts_with("World board · Kept from"), "{title}");
    for says in [
        "Tokyo",
        "New York",
        "Americas ›",
        "Agriculture ›",
        "SP500",
        "6,912.40",
        "▲0.41%",
        "50,123.00",
        "2,987.65",
        "▼1.72%",
    ] {
        assert!(shown.contains(says), "{says}:\n{shown}");
    }
    // The shut market's price is dimmed, the open one's isn't.
    let cell = |text: &str| {
        let y = rows.iter().position(|row| row.contains(text)).unwrap();
        let cells: Vec<&str> = (0..160).map(|x| buffer[(x, y as u16)].symbol()).collect();
        let x = (0..cells.len()).find(|&x| cells[x..].concat().starts_with(text));
        (x.unwrap() as u16, y as u16)
    };
    let fg = |text: &str| buffer[cell(text)].fg;
    assert_eq!(fg("50,123.00"), crate::theme::MUTED);
    assert_ne!(fg("6,912.40"), crate::theme::MUTED);

    // The arrows go from market to market and block to block; a title has none.
    let market = |rig: &Rig, pane: &Pane| pane.view.market(&rig.shared);
    assert_eq!(market(&rig, &pane).as_deref(), Some("^GSPC"));
    rig.press(&mut pane, KeyCode::Down);
    rig.press(&mut pane, KeyCode::Right);
    assert_eq!(market(&rig, &pane).as_deref(), Some("^GDAXI"));
    let cmd = rig.press(&mut pane, KeyCode::Char('c'));
    assert!(matches!(cmd, Cmd::Chart(symbol, None, true) if symbol == "^GDAXI"));
    assert!(matches!(rig.press(&mut pane, KeyCode::Enter), Cmd::Order));
    rig.press(&mut pane, KeyCode::Up);
    rig.press(&mut pane, KeyCode::Up);
    assert_eq!(market(&rig, &pane), None);

    // A title opens its kind's list in the board's place, and Esc goes back.
    rig.press(&mut pane, KeyCode::Enter);
    let listed = rig.rows(&mut pane, 160, 40).join("\n");
    assert!(
        listed.contains("Indices") && !listed.contains("Agriculture ›"),
        "{listed}"
    );
    rig.press(&mut pane, KeyCode::Esc);
    assert!(
        rig.rows(&mut pane, 160, 40)
            .join("\n")
            .contains("Agriculture ›")
    );

    // A click selects a market, and a second one trades it.
    let (x, y) = cell("ETH ");
    let click = MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: x,
        row: y,
        modifiers: crossterm::event::KeyModifiers::NONE,
    };
    assert!(matches!(
        pane.view.on_mouse(click, &mut rig.shared),
        Cmd::None
    ));
    assert_eq!(market(&rig, &pane).as_deref(), Some("ETH-USD"));
    assert!(matches!(
        pane.view.on_mouse(click, &mut rig.shared),
        Cmd::Order
    ));
}

#[test]
fn the_world_board_moves_with_prices_that_come_live_in_their_sessions() {
    let mut rig = Rig::new("world-live");
    rig.shared.offline = true;
    let seen = |price: f64, change: f64| json!([price, 2, change, null, null, [price], true, null]);
    let kept = json!({"^GSPC": seen(6912.4, 0.41), "^N225": seen(50123.0, -0.61)});
    keep(&rig.shared, "world", kept);
    let mut pane = rig.open(json!({"pane": "world"}));
    pane.view.tend(&mut rig.shared);
    let follows = pane.view.follows(&rig.shared);
    assert!(follows.contains(&"^GSPC".to_owned()) && follows.contains(&"BTC-USD".to_owned()));
    let tick = |symbol: &str, price, regular| {
        let tick = quantika_data::live::Tick {
            symbol: symbol.to_owned(),
            price,
            at: 0,
            regular,
            change: None,
        };
        (symbol.to_owned(), tick)
    };
    // Up from 6,912.40 at +0.41%: from the same close, 6,950 is +0.96%. After hours, none moves.
    rig.shared.live_prices = [tick("^GSPC", 6950.0, true), tick("^N225", 49000.0, false)].into();
    assert!(pane.view.tend(&mut rig.shared));
    let buffer = rig.screen(&mut pane, 160, 40);
    let shown: String = (0..40)
        .map(|y| {
            (0..160)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
                + "\n"
        })
        .collect();
    for says in ["6,950.00", "▲0.96%", "50,123.00", "▼0.61%"] {
        assert!(shown.contains(says), "{says}:\n{shown}");
    }
}
