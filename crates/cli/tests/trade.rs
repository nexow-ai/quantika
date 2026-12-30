//! Accounts of virtual money end to end: the real `quantika-cli`, with folders of its own and a
//! stand-in for `curl` that answers as Yahoo does. Accounts are opened through `quantika-broker`
//! where they need a past, so nothing here needs the network, nor waits for time to go by.

#![cfg(unix)] // Its stand-in for curl is a shell script.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use portable_pty::{CommandBuilder, PtySize, native_pty_system};
use quantika_broker::{AccountKind, Broker, Look, Order, offered};
use quantika_core::time::{DAY, HOUR, MINUTE, SECOND, fmt_ts, now, parse_date};
use quantika_core::{AssetClass, Money, Price, Qty, Side, Ts};
use serde_json::{Value, json};

/// Answers as Yahoo does from the files next to it, a chart's first and then the one after it if
/// there is, and is offline to any other site.
const CURL: &str = r#"#!/bin/sh
here=$(dirname "$0")
for url; do :; done
echo "$url" >> "$here/asked"
case "$url" in
  https://fc.yahoo.com/) printf '.yahoo.com\tTRUE\t/\tTRUE\t0\tA3\td=test\n' ;;
  *v1/test/getcrumb) echo crumb ;;
  *v7/finance/quote*) cat "$here/quote.json" ;;
  *v8/finance/chart/*) name=${url#*chart/}; chart="$here/chart-${name%%\?*}.json"
    cat "$chart"; [ ! -e "$chart.next" ] || mv "$chart.next" "$chart" ;;
  *) echo "curl: (6) Could not resolve host" >&2; exit 6 ;;
esac
"#;

/// A test's own machine, removed when it ends.
struct Desk(PathBuf);

impl Drop for Desk {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl Desk {
    fn new(name: &str) -> Desk {
        let dir =
            std::env::temp_dir().join(format!("quantika-trade-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        for folder in ["bin", "home", "share/quantika/bis"] {
            fs::create_dir_all(dir.join(folder)).unwrap();
        }
        let curl = dir.join("bin/curl");
        fs::write(&curl, CURL).unwrap();
        fs::set_permissions(&curl, fs::Permissions::from_mode(0o755)).unwrap();
        let desk = Desk(dir);
        // What the central banks set, as the BIS's file of it, fresh enough not to be asked for.
        let rates = "FREQ,Frequency,REF_AREA,Reference area,Series,2026-10,2026-11\n\
                     M,Monthly,US,United States,M:US,4.50,4.25\n\
                     M,Monthly,XM,Euro area,M:XM,2.00,2.00\n";
        fs::write(desk.0.join("share/quantika/bis/WS_CBPOL.csv"), rates).unwrap();
        desk
    }

    fn accounts(&self) -> PathBuf {
        self.0.join("share/quantika/accounts")
    }

    /// Apple's quote, at `price` at `at`, live and trading.
    fn quotes(&self, price: f64, at: Ts) {
        self.quotes_late(price, at, 0);
    }

    /// The same of a market whose prices come so many `minutes` late.
    fn quotes_late(&self, price: f64, at: Ts, minutes: i64) {
        let quote = json!({"symbol": "AAPL", "currency": "USD", "regularMarketPrice": price,
            "regularMarketTime": at / SECOND, "marketState": "REGULAR",
            "exchangeDataDelayedBy": minutes,
            "quoteType": "EQUITY", "priceHint": 2, "longName": "Apple Inc.",
            "gmtOffSetMilliseconds": -18_000_000});
        let json = json!({"quoteResponse": {"result": [quote], "error": null}});
        fs::write(self.0.join("bin/quote.json"), json.to_string()).unwrap();
    }

    /// What Apple did: its bars, by their open, high, low and close, and half a dollar a share as
    /// a dividend at `paid`.
    fn trades(&self, bars: &[(Ts, [f64; 4])], paid: Ts) {
        let column = |at: usize| bars.iter().map(|bar| bar.1[at]).collect::<Vec<_>>();
        let chart = json!({"chart": {"error": null, "result": [{
            "meta": {"currency": "USD", "instrumentType": "EQUITY", "priceHint": 2, "longName": "Apple Inc."},
            "timestamp": bars.iter().map(|bar| bar.0 / SECOND).collect::<Vec<_>>(),
            "events": {"dividends": {"1": {"amount": 0.5, "date": paid / SECOND}}},
            "indicators": {
                "quote": [{"open": column(0), "high": column(1), "low": column(2),
                    "close": column(3), "volume": vec![1000; bars.len()]}],
                "adjclose": [{"adjclose": column(3)}],
            },
        }]}});
        fs::write(self.0.join("bin/chart-AAPL.json"), chart.to_string()).unwrap();
    }

    fn env(&self) -> [(&'static str, String); 6] {
        let path = |name: &str| self.0.join(name).display().to_string();
        [
            ("PATH", format!("{}:/usr/bin:/bin", path("bin"))),
            ("HOME", path("home")),
            ("XDG_DATA_HOME", path("share")),
            ("XDG_RUNTIME_DIR", path("home")),
            ("LANG", "C.UTF-8".into()),
            // As an agent could say of itself: it isn't believed.
            ("QUANTIKA_WHO", "you".into()),
        ]
    }

    /// `quantika-cli` with `args`, with no terminal to ask anything on.
    fn cli(&self, args: &[&str]) -> Result<String, String> {
        let mut command = Command::new(env!("CARGO_BIN_EXE_quantika-cli"));
        command
            .args(args)
            .env_clear()
            .envs(self.env())
            .current_dir(&self.0)
            .stdin(Stdio::null());
        // SAFETY: setsid is safe to call between fork and exec.
        unsafe {
            command.pre_exec(|| match libc::setsid() {
                -1 => Err(std::io::Error::last_os_error()),
                _ => Ok(()),
            });
        }
        let out = command.output().unwrap();
        let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).trim().to_owned();
        match out.status.success() {
            true => Ok(text(&out.stdout)),
            false => Err(text(&out.stderr)),
        }
    }

    fn json(&self, args: &[&str]) -> Value {
        let mut args = args.to_vec();
        args.push("--json");
        serde_json::from_str(&self.cli(&args).unwrap()).unwrap()
    }

    /// `quantika-cli` with `args` in a terminal of its own, where `typed` answers its question:
    /// what it showed, and whether it succeeded.
    fn typed(&self, args: &[&str], typed: &str) -> (String, bool) {
        let size = PtySize {
            rows: 40,
            cols: 160,
            ..PtySize::default()
        };
        let pty = native_pty_system().openpty(size).unwrap();
        let mut command = CommandBuilder::new(env!("CARGO_BIN_EXE_quantika-cli"));
        command.args(args);
        command.env_clear();
        for (name, value) in self.env() {
            command.env(name, value);
        }
        let mut child = pty.slave.spawn_command(command).unwrap();
        drop(pty.slave);
        let mut input = pty.master.take_writer().unwrap();
        let mut output = BufReader::new(pty.master.try_clone_reader().unwrap());
        let mut shown = String::new();
        let mut asked = false;
        let mut byte = Vec::new();
        // A byte at a time: the question ends without a new line.
        while matches!(output.read_until(b' ', &mut byte), Ok(1..)) {
            shown += &String::from_utf8_lossy(&byte);
            byte.clear();
            if !asked && shown.contains("Type yes to") && shown.ends_with(": ") {
                asked = true;
                input.write_all(format!("{typed}\n").as_bytes()).unwrap();
            }
        }
        let status = child.wait().unwrap();
        assert!(asked, "never asked: {shown}");
        (shown, status.success())
    }

    /// Opens an account in dollars at `at`, which commands may trade.
    fn opened(&self, at: Ts) -> (Broker, i64) {
        let mut broker = Broker::open(&self.accounts()).unwrap();
        let cash = Money::from_f64(100_000.0);
        let account = broker.open_account("Main", "USD", AccountKind::Margin, cash, at);
        let account = account.unwrap().id;
        broker.let_agents(account, true).unwrap();
        (broker, account)
    }
}

#[test]
fn an_account_opens_once_yes_is_typed_and_never_without() {
    let desk = Desk::new("open");
    let open = ["account", "open", "Main", "--currency", "usd"];
    let refused = desk.cli(&open).unwrap_err();
    assert!(
        refused.contains("there's no one to type yes to open Main"),
        "{refused}"
    );
    let (shown, opened) = desk.typed(&open, "no");
    assert!(!opened && shown.contains("yes wasn't typed"), "{shown}");
    assert_eq!(desk.json(&["account", "list"]), json!([]));

    let (shown, opened) = desk.typed(&open, "yes");
    assert!(opened && shown.contains("100,000.00 USD"), "{shown}");
    let account = desk.json(&["account"]);
    assert_eq!(
        (&account["account"], &account["agents"]),
        (&json!("Main"), &json!(true))
    );
    assert_eq!(account["value"], json!(100_000.0));
    let twice = desk.cli(&open).unwrap_err();
    assert_eq!(
        twice,
        "quantika-cli: there's an account called Main already"
    );
}

#[test]
fn an_order_on_a_shut_market_says_when_that_opens() {
    let desk = Desk::new("shut");
    desk.opened(now());
    // Apple's last session began three days and an hour ago.
    let began = now() - 3 * DAY - HOUR;
    desk.quotes(200.0, began + 6 * HOUR);
    let quote = desk.0.join("bin/quote.json");
    let shut = fs::read_to_string(&quote).unwrap();
    fs::write(&quote, shut.replace("REGULAR", "CLOSED")).unwrap();
    let session = json!({"start": began / SECOND, "end": (began + 6 * HOUR) / SECOND,
        "gmtoffset": -18_000});
    let chart = json!({"chart": {"error": null, "result": [
        {"meta": {"currentTradingPeriod": {"regular": session}}},
    ]}});
    fs::write(desk.0.join("bin/chart-AAPL.json"), chart.to_string()).unwrap();
    let said = desk.cli(&["buy", "AAPL", "10"]).unwrap();
    let asked = "Order 1: buy 10 AAPL at the next price. Fills ";
    let opens = format!(" {} UTC, in ", &fmt_ts(began)[11..]);
    assert!(said.starts_with(asked) && said.contains(&opens), "{said}");
    let waits = desk.cli(&["orders"]).unwrap();
    assert!(
        waits.starts_with(asked) && waits.contains(&opens),
        "{waits}"
    );
}

#[test]
fn a_share_is_bought_and_sold_at_its_price_and_only_while_commands_may() {
    let desk = Desk::new("trade");
    desk.opened(now());
    desk.quotes(200.0, now() - 30 * SECOND);
    let bought = desk.json(&["buy", "AAPL", "5%", "--sl", "5%", "--tp", "2R"]);
    assert_eq!(
        (&bought[0]["status"], &bought[0]["qty"]),
        (&json!("filled"), &json!(25.0))
    );
    assert_eq!(
        (&bought[0]["price"], &bought[0]["who"]),
        (&json!(200.0), &json!("command"))
    );
    let account = desk.json(&["account"]);
    assert_eq!(account["cash"], json!({"USD": 95_000.0}));
    let held = &account["positions"][0];
    assert_eq!(
        (&held["stop_loss"], &held["take_profit"]),
        (&json!(190.0), &json!(220.0))
    );
    assert_eq!(
        (&held["qty"], &held["margin"]),
        (&json!(25.0), &json!(2_500.0))
    );

    let too_many = desk.cli(&["buy", "AAPL", "1000"]).unwrap_err();
    assert!(too_many.contains("you can buy 975"), "{too_many}");

    desk.quotes(210.0, now());
    let not_held = desk.cli(&["close", "aapl", "--as", "cfd"]).unwrap_err();
    assert!(not_held.contains("there's no AAPL to close"), "{not_held}");
    let not_on_it = desk.cli(&["close", "--all", "msft"]).unwrap_err();
    assert!(
        not_on_it.contains("there's no MSFT to close"),
        "{not_on_it}"
    );
    let sold = desk.cli(&["close", "--all", "aapl"]).unwrap();
    assert_eq!(
        sold,
        "Sold 25 AAPL at 210.00, 5,250.00 USD: made 250.00 USD"
    );
    let account = desk.json(&["account"]);
    assert_eq!(
        (&account["value"], &account["orders"]),
        (&json!(100_250.0), &json!([]))
    );
    let orders = desk.json(&["orders", "--all"]);
    let statuses = orders
        .as_array()
        .unwrap()
        .iter()
        .map(|order| order["status"].as_str());
    assert_eq!(
        statuses.collect::<Option<Vec<_>>>().unwrap(),
        ["filled", "cancelled", "cancelled", "filled"]
    );
    assert_eq!(orders[3]["made"], json!(250.0));

    let did = desk.json(&["account", "performance"]);
    assert_eq!(
        (&did["closed"], &did["won"], &did["months"][0]["made"]),
        (&json!(1), &json!(1), &json!(250.0))
    );
    let made = did["return"].as_f64().unwrap();
    assert!((made - 0.25).abs() < 1e-9, "{did}");
    assert_eq!(desk.json(&["account", "records"])[0]["account"], "Main");

    desk.cli(&["account", "agents", "off"]).unwrap();
    let refused = desk.cli(&["buy", "AAPL", "1"]).unwrap_err();
    let asks = "no one to type yes to let commands and agents trade Main";
    assert!(refused.contains(asks), "{refused}");
    let (shown, bought) = desk.typed(&["buy", "AAPL", "1"], "yes");
    assert!(
        bought && shown.contains("Bought 1 AAPL at 210.00"),
        "{shown}"
    );
}

#[test]
fn a_basket_is_bought_as_its_members_each_in_its_own_currency_and_closed_as_them() {
    let desk = Desk::new("basket");
    desk.opened(now());
    let at = (now() - 30 * SECOND) / SECOND;
    let quote = |symbol: &str, currency: &str, price: f64, kind: &str| {
        json!({"symbol": symbol, "currency": currency, "regularMarketPrice": price,
            "regularMarketTime": at, "marketState": "REGULAR", "quoteType": kind,
            "priceHint": 2, "longName": symbol})
    };
    let quotes = [
        quote("AAPL", "USD", 200.0, "EQUITY"),
        quote("SAP.DE", "EUR", 100.0, "EQUITY"),
        quote("EUR=X", "EUR", 0.8, "CURRENCY"),
    ];
    let quotes = json!({"quoteResponse": {"result": quotes, "error": null}});
    fs::write(desk.0.join("bin/quote.json"), quotes.to_string()).unwrap();
    fs::create_dir_all(desk.0.join("baskets")).unwrap();
    // Long Apple and short SAP.
    let two = r#"{"start": "2024-01-01", "members": {"AAPL": 0.5, "SAP.DE": -0.5}}"#;
    fs::write(desk.0.join("baskets/two.json"), two).unwrap();

    let not_how = desk.cli(&["buy", "basket:two", "10"]).unwrap_err();
    assert!(not_how.contains("10000 USD or 10%"), "{not_how}");
    let not_at = desk
        .cli(&["buy", "basket:two", "10%", "--sl", "5%"])
        .unwrap_err();
    assert!(not_at.contains("at the price now"), "{not_at}");
    let none = desk
        .cli(&["buy", "basket:three", "1000", "USD"])
        .unwrap_err();
    assert!(none.contains("no basket three"), "{none}");
    assert_eq!(desk.json(&["orders", "--all"]), json!([]), "nothing went");

    // 5,000 dollars each: 25 Apple at 200 dollars, and 40 SAP at 100 euros, 0.8 euros a dollar.
    let bought = desk.json(&["buy", "basket:two", "10000", "USD"]);
    let did = |order: &Value| {
        (
            order["symbol"].clone(),
            order["side"].clone(),
            order["qty"].clone(),
        )
    };
    let did: Vec<_> = bought.as_array().unwrap().iter().map(did).collect();
    assert_eq!(
        did,
        [
            (json!("AAPL"), json!("buy"), json!(25.0)),
            (json!("SAP.DE"), json!("sell"), json!(40.0)),
        ]
    );
    let held = desk.json(&["account"])["positions"].clone();
    let held: Vec<_> = (held.as_array().unwrap().iter())
        .map(|one| (one["symbol"].clone(), one["qty"].clone()))
        .collect();
    assert_eq!(
        held,
        [
            (json!("AAPL"), json!(25.0)),
            (json!("SAP.DE"), json!(-40.0))
        ]
    );

    let closed = desk.cli(&["close", "basket:two"]).unwrap();
    assert!(
        closed.contains("Sold 25 AAPL") && closed.contains("Bought 40 SAP.DE"),
        "{closed}"
    );
    assert_eq!(desk.json(&["account"])["positions"], json!([]));
}

#[test]
fn an_account_left_alone_catches_up_on_all_that_happened_to_it() {
    let desk = Desk::new("alone");
    // From ten in the morning two days ago: its shares, and what they did, come before midnight.
    let midnight = now().div_euclid(DAY) * DAY - 2 * DAY;
    let start = midnight + 10 * HOUR;
    let (mut broker, account) = desk.opened(start);
    let look = Look {
        price: Price::from_f64(200.0),
        at: start,
        delay: 0,
        open: true,
        day: None,
    };
    broker.look(&[("AAPL".into(), look)], start).unwrap();
    let ways = offered("AAPL", AssetClass::Equity, ("USD", 2), "Apple Inc.");
    let order = Order {
        stop_loss: Some(Price::from_f64(190.0)),
        ..Order::new(Side::Buy, Some(Qty::from_f64(10.0)), "you")
    };
    broker
        .place(account, &ways.unwrap()[0], order, start)
        .unwrap();
    drop(broker);

    // A dividend, and half an hour later a fall through the stop loss.
    let at = |minutes: i64| start + minutes * MINUTE;
    let bars = [
        (at(10), [200.0, 201.0, 199.0, 200.5]),
        (at(60), [199.0, 199.0, 185.0, 186.0]),
    ];
    desk.trades(&bars, at(30));

    let account = desk.json(&["account"]);
    assert_eq!(
        (&account["positions"], &account["orders"]),
        (&json!([]), &json!([]))
    );
    // 5 of dividend and 100 lost, then a night's 4.25% on 99,905.00, and the next's on more.
    let nights = if now() - (midnight + 2 * DAY) > 20 * MINUTE {
        2
    } else {
        1
    };
    let value = [99_905.0, 99_916.63, 99_928.26][nights];
    assert_eq!(account["value"], json!(value), "{account}");
    let statement = desk.json(&["account", "statement"]);
    let entries = statement.as_array().unwrap();
    let texts: Vec<_> = entries
        .iter()
        .map(|entry| entry["text"].as_str().unwrap())
        .collect();
    let story = [
        "Paid in",
        "Bought 10 AAPL at 200.00",
        "Dividend of AAPL",
        "Sold 10 AAPL at 190.00",
    ];
    assert_eq!(texts[..4], story);
    assert_eq!(texts[4..], vec!["Interest on USD"; nights]);
    assert_eq!(
        (&entries[2]["cash"], &entries[3]["made"]),
        (&json!({"USD": 5.0}), &json!(-100.0))
    );

    // Asked again, nothing happens twice.
    assert_eq!(desk.json(&["account"])["value"], json!(value));
    assert_eq!(desk.json(&["account", "statement"]), statement);
    let asked = fs::read_to_string(desk.0.join("bin/asked")).unwrap();
    assert!(
        asked.contains("/chart/AAPL?") && asked.contains("interval=1m"),
        "{asked}"
    );
}

#[test]
fn an_account_in_the_past_goes_on_when_told_to_and_knows_no_more() {
    let desk = Desk::new("past");
    desk.quotes(200.0, now());
    let day = |date: &str| parse_date(date).unwrap() + 14 * HOUR + 30 * MINUTE;
    let bars = [
        (day("2020-02-13"), [320.0, 326.0, 318.0, 324.0]),
        (day("2020-02-14"), [325.0, 330.0, 322.0, 328.0]),
        (day("2020-02-18"), [326.0, 327.0, 320.0, 321.0]),
        (day("2020-02-19"), [290.0, 312.0, 280.0, 285.0]),
    ];
    desk.trades(&bars, day("2020-02-18"));

    let open = ["account", "open", "Then", "--currency", "USD", "--from"];
    let past = [&open[..], &["2020-02-14"]].concat();
    let refused = desk.cli(&past).unwrap_err();
    assert!(refused.contains("yes"), "{refused}");
    let (shown, opened) = desk.typed(&past, "yes");
    assert!(opened && shown.contains("2020-02-14 00:00 UTC"), "{shown}");
    let (shown, again) = desk.typed(&["account", "open", "B", "--from", "2020-01-01"], "yes");
    assert!(!again && shown.contains("in the past already"), "{shown}");

    // It fills at the next open, not at what was known, nor at today's price.
    let then = ["--account", "Then"];
    let buy = [&["buy", "AAPL", "10", "--sl", "300"], &then[..]].concat();
    let sent = desk.cli(&buy).unwrap();
    assert!(sent.contains("at the next price"), "{sent}");
    assert_eq!(desk.json(&["account", "Then"])["positions"], json!([]));
    let played = desk.cli(&["account", "play"]).unwrap();
    assert!(
        played.contains("2020-02-14  Bought 10 AAPL at 325.00"),
        "{played}"
    );
    let account = desk.json(&["account", "Then"]);
    assert_eq!(
        (&account["clock"], &account["value"]),
        (&json!("2020-02-15T00:00:00Z"), &json!(100_030.0))
    );

    // Its dividend, then a gap through its stop, which fills at that open.
    let played = desk.cli(&["account", "play", "2020-02-20"]).unwrap();
    for did in ["Dividend of AAPL", "2020-02-19  Sold 10 AAPL at 290.00"] {
        assert!(played.contains(did), "{played}");
    }
    assert!(!played.contains("Interest"), "{played}");
    assert_eq!(desk.json(&["account", "Then"])["value"], json!(99_655.0));
    let back = desk.cli(&["account", "play", "2020-02-17"]).unwrap_err();
    assert!(back.contains("2020-02-20"), "{back}");

    // One of now comes first, and knows nothing of it.
    assert_eq!(desk.json(&["account"])["account"], json!("Then"));
    drop(desk.opened(now()));
    assert_eq!(desk.json(&["account"])["account"], json!("Main"));
    let list = desk.cli(&["account", "list"]).unwrap();
    assert!(list.contains("In the past"), "{list}");
}

#[test]
fn a_strategy_trades_an_account_its_user_lets_it_until_that_ends() {
    let desk = Desk::new("strategy");
    let (broker, _) = desk.opened(now());
    drop(broker);
    // A quarter of an hour late, so what closed that long ago is news, and what hasn't is not.
    let late = now() - 15 * MINUTE;
    desk.quotes_late(200.0, late, 15);
    let open = |back: i64| late - back * MINUTE - 30 * SECOND;
    let mut bars: Vec<(Ts, [f64; 4])> = (2..8).rev().map(|back| (open(back), [200.0; 4])).collect();
    desk.trades(&bars, 0);
    let chart = desk.0.join("bin/chart-AAPL.json");
    let before = fs::read(&chart).unwrap();
    bars.push((open(1), [201.0; 4]));
    desk.trades(&bars, 0);
    fs::rename(&chart, chart.with_extension("json.next")).unwrap();
    fs::write(&chart, before).unwrap();

    let words = "live buy_hold --symbols AAPL --interval 1m --budget 1000 --account main";
    let words: Vec<&str> = words.split(' ').collect();
    desk.cli(&["account", "agents", "off"]).unwrap();
    let why = desk.cli(&words).unwrap_err();
    assert!(why.contains("there's no one to type yes"), "{why}");
    let (_, let_it) = desk.typed(&["account", "agents", "on"], "yes");
    assert!(let_it);

    // Not for ever, should it not end.
    let mut run = Command::new("perl")
        .args([
            "-e",
            "alarm 60; exec @ARGV",
            env!("CARGO_BIN_EXE_quantika-cli"),
        ])
        .args(&words)
        .env_clear()
        .envs(desk.env())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(run.stdout.take().unwrap()).lines();
    let mut said = |what: &str| {
        let line = lines
            .by_ref()
            .map_while(Result::ok)
            .find(|line| line.contains(what));
        line.unwrap_or_else(|| panic!("it never said {what:?}"))
    };
    said("buy_hold for Main on AAPL, 1m bars: warmed up on 6 bars");
    said("AAPL  close 201  position 0");
    // It waits for the price of the moment it was sent, as anyone's order does.
    let order = (0..100)
        .map(|_| {
            std::thread::sleep(std::time::Duration::from_millis(100));
            desk.json(&["orders"])
        })
        .find(|orders| orders.as_array().is_some_and(|all| !all.is_empty()));
    let order = order.expect("it sent no order");
    assert_eq!(
        (&order[0]["who"], &order[0]["qty"], &order[0]["kind"]),
        (&json!("buy_hold"), &json!(4.0), &json!("share")),
        "{order}"
    );
    desk.quotes_late(202.0, now() + SECOND, 15);
    said("fill  buy 4 AAPL at 202, fee 0");
    // What its user pays in isn't something it made.
    desk.cli(&["account", "deposit", "500"]).unwrap();
    said("transfer  500 into the account");
    let (_, ended) = desk.typed(&["account", "end", "Main"], "yes");
    assert!(ended);
    said("1 fills, run #1");
    assert!(run.wait().unwrap().success());
}
