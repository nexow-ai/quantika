//! Quantika's own tools: widgets it builds itself, each one fetch and one frame, kept so a pane
//! opens on the last one at once. `quantika-cli tool` runs them, and a widget pane of
//! `{"pane": "widget", "tool": NAME, "values": [VALUE, …]}` shows them, with no trust asked: the
//! command is Quantika's own, and each value is checked against what the tool takes.

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use quantika_core::time::now;
use quantika_data::catalog::Watch;
use quantika_data::library::{self, Category};
use quantika_data::yahoo::{self, Snapshot};
use quantika_data::{Ticker, curves, shared_home};
use quantika_run::commands::symbol_like;
use quantika_run::listings;
use serde_json::{Value, json};

pub const USAGE: &str = "tool [NAME [VALUE…] [--cached | --now | --follow] | warm] [--json]
         Quantika's own tools, each a frame for a widget pane: lists them, or prints NAME's,
         the copy kept if it's fresh. --cached prints the kept one only, --now fetches anew, and
         --follow keeps printing each new one, first the one kept, and with --now fetches the
         first anew. warm fetches every tool's that's stale.";

/// The version that made a kept frame: another's is fetched again.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The longest wait after failures, which double it each time from the tool's period.
const MOST_WAIT: Duration = Duration::from_secs(30 * 60);

/// A value a tool takes.
pub struct Param {
    pub name: &'static str,
    /// Its choices, the first its default; none where it takes a symbol.
    pub choices: &'static [&'static str],
    /// Its default where it takes a symbol.
    pub default: &'static str,
}

pub struct Tool {
    pub name: &'static str,
    /// The section of the pane picker it's in.
    pub desk: &'static str,
    pub title: &'static str,
    pub about: &'static str,
    pub params: &'static [Param],
    /// How long its frame stays fresh.
    pub every: Duration,
    /// Its frame for its values, checked.
    make: fn(&[String]) -> Result<Value, String>,
}

const MINUTE: u64 = 60;

pub const TOOLS: &[Tool] = &[
    Tool {
        name: "movers",
        desk: "Crypto",
        title: "Movers",
        about: "What moved most today: coins or stocks",
        params: &[Param {
            name: "venue",
            choices: &[
                "binance",
                "binance-usdm",
                "hyperliquid",
                "deribit",
                "dex",
                STOCKS,
            ],
            default: "",
        }],
        every: Duration::from_secs(5 * MINUTE),
        make: movers,
    },
    Tool {
        name: "indices",
        desk: "Markets",
        title: "World indices",
        about: "Every stock index in the library, and its day",
        params: &[],
        every: Duration::from_secs(5 * MINUTE),
        make: indices,
    },
    Tool {
        name: "curve",
        desk: "Macro",
        title: "Yield curves",
        about: "Countries' bond yields by maturity, now and before",
        params: &[Param {
            name: "country",
            choices: &[
                "world", "US", "EU", "GB", "DE", "JP", "CN", "CA", "AU", "NO",
            ],
            default: "",
        }],
        every: Duration::from_secs(60 * MINUTE),
        make: curve,
    },
];

pub fn find(name: &str) -> Option<&'static Tool> {
    TOOLS.iter().find(|tool| tool.name == name)
}

/// `given`'s values for `tool`, each checked against what it takes, and the defaults of those
/// left out.
pub fn values(tool: &Tool, given: &[String]) -> Result<Vec<String>, String> {
    if given.len() > tool.params.len() {
        let names: Vec<_> = tool.params.iter().map(|param| param.name).collect();
        return Err(format!(
            "{} takes {}",
            tool.name,
            match names[..] {
                [] => "no values".to_owned(),
                _ => names.join(" and "),
            }
        ));
    }
    (tool.params.iter().enumerate())
        .map(
            |(at, param)| match (given.get(at).map(String::as_str), param.choices) {
                (None, []) => Ok(param.default.to_owned()),
                (None, choices) => Ok(choices[0].to_owned()),
                (Some(value), []) if symbol_like(value) => Ok(value.to_owned()),
                (Some(value), []) => Err(format!("{}: {value:?} isn't a symbol", param.name)),
                (Some(value), choices) if choices.contains(&value) => Ok(value.to_owned()),
                (Some(value), choices) => Err(format!(
                    "{}: no {value:?}: {}",
                    param.name,
                    choices.join(", ")
                )),
            },
        )
        .collect()
}

/// Where `tool`'s frame for `values` is kept: each value's characters but letters, digits, -
/// and _ written as %XX, so no two lists of values share a file.
fn path(tool: &Tool, values: &[String]) -> PathBuf {
    shared_home().join("frames").join(file(tool, values))
}

fn file(tool: &Tool, values: &[String]) -> String {
    let mut name = tool.name.to_owned();
    for value in values {
        name = name + "+" + &escape(value);
    }
    name + ".json"
}

/// `text` as a file's name: its characters but letters, digits, - and _ written as %XX.
pub fn escape(text: &str) -> String {
    (text.chars())
        .map(
            |c| match c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                true => c.to_string(),
                false => format!("%{:02X}", u32::from(c)),
            },
        )
        .collect()
}

/// The frame kept at `path`, if it reads, and when it was made, in unix milliseconds.
fn kept(path: &Path) -> Option<(String, i64)> {
    let line = fs::read_to_string(path).ok()?.trim().to_owned();
    crate::widget::frame(&line).ok()?;
    let json: Value = serde_json::from_str(&line).ok()?;
    // Another version's may be drawn, but isn't fresh.
    let made = match json["version"] == VERSION {
        true => json["made"].as_i64().unwrap_or(0),
        false => 0,
    };
    Some((line, made))
}

fn millis() -> i64 {
    now() / 1_000_000
}

/// `tool`'s frame for `values`: the kept one if it was made `fresh` ago at most, else one
/// fetched and kept, once for every Quantika on this computer: one that waits while another
/// fetches takes its frame. Fails with why, and what was kept, if anything was.
fn frame(tool: &Tool, values: &[String], fresh: i64) -> Result<String, (String, Option<String>)> {
    frame_at(&path(tool, values), tool, values, fresh)
}

/// As [`frame`], kept at `path`.
fn frame_at(
    path: &Path,
    tool: &Tool,
    values: &[String],
    fresh: i64,
) -> Result<String, (String, Option<String>)> {
    let asked = millis();
    let young = |made: i64| asked - made < fresh * 1000;
    let kept = kept(path);
    if let Some((line, made)) = &kept
        && young(*made)
    {
        return Ok(line.clone());
    }
    let stale = kept.map(|(line, _)| line);
    let dir = path.parent().unwrap_or(Path::new("."));
    let lock = fs::create_dir_all(dir).and_then(|()| File::create(path.with_extension("lock")));
    let lock = lock.map_err(|err| (format!("{}: {err}", dir.display()), stale.clone()))?;
    // Released when it's dropped, as when this ends.
    lock.lock()
        .map_err(|err| (err.to_string(), stale.clone()))?;
    if let Some((line, made)) = self::kept(path)
        && (young(made) || made > asked)
    {
        return Ok(line);
    }
    let mut frame = (tool.make)(values).map_err(|why| (why, stale.clone()))?;
    if !frame.is_object() {
        return Err((format!("{}'s frame isn't an object", tool.name), stale));
    }
    let made = millis();
    if frame["at"].is_null() {
        frame["at"] = (made / 1000).into();
    }
    (frame["made"], frame["version"]) = (made.into(), VERSION.into());
    let line = frame.to_string();
    if let Err(why) = crate::widget::frame(&line) {
        return Err((format!("{}'s frame: {why}", tool.name), stale));
    }
    // Written whole beside it, then put in its place: a reader never finds half of it.
    let part = path.with_extension(format!("{}.part", std::process::id()));
    if fs::write(&part, &line)
        .and_then(|()| fs::rename(&part, path))
        .is_err()
    {
        let _ = fs::remove_file(&part);
    }
    Ok(line)
}

pub fn command(args: &[String]) -> Result<(), String> {
    let json = args.iter().any(|arg| arg == "--json");
    let flag = |name: &str| args.iter().any(|arg| arg == name);
    let words: Vec<String> = (args.iter().filter(|arg| !arg.starts_with("--")).cloned()).collect();
    let Some(name) = words.first() else {
        return list(json);
    };
    if name == "warm" {
        warm();
        return Ok(());
    }
    let tool = find(name).ok_or_else(|| {
        let names: Vec<_> = TOOLS.iter().map(|tool| tool.name).collect();
        format!("no tool {name}: there are {}", names.join(", "))
    })?;
    let values = values(tool, &words[1..])?;
    let every = tool.every.as_secs() as i64;
    let line = match (flag("--cached"), flag("--now"), flag("--follow")) {
        (true, ..) => kept(&path(tool, &values))
            .map(|(line, _)| line)
            .ok_or_else(|| format!("no frame of {name} kept yet"))?,
        (_, now, true) => return follow(tool, &values, now),
        (_, true, _) => frame(tool, &values, 0).map_err(|(why, _)| why)?,
        _ => match frame(tool, &values, every) {
            Ok(line) => line,
            // The last one kept, said to be old by its time.
            Err((why, Some(line))) => {
                eprintln!("{why}");
                line
            }
            Err((why, None)) => return Err(why),
        },
    };
    println!("{line}");
    Ok(())
}

/// Prints `tool`'s frame for `values` at once, the kept one even if old, then each new one,
/// as long as what reads them listens, the first fetched anew if `now`. A failure is said, and
/// it waits longer each time.
fn follow(tool: &Tool, values: &[String], now: bool) -> Result<(), String> {
    let mut out = std::io::stdout().lock();
    let mut said = |line: &str| writeln!(out, "{line}").and_then(|()| out.flush()).is_ok();
    let mut last = kept(&path(tool, values)).map(|(line, _)| line);
    if let Some(line) = &last
        && !said(line)
    {
        return Ok(());
    }
    let every = tool.every.as_secs() as i64;
    let mut failed = 0;
    let mut fresh = if now { 0 } else { every };
    loop {
        let wait = match frame(tool, values, std::mem::replace(&mut fresh, every)) {
            Ok(line) => {
                failed = 0;
                if last.as_ref() != Some(&line) {
                    if !said(&line) {
                        return Ok(());
                    }
                    last = Some(line.clone());
                }
                let made = serde_json::from_str::<Value>(&line)
                    .ok()
                    .and_then(|f| f["made"].as_i64());
                let age = made.map_or(0, |made| (millis() - made).max(0) / 1000);
                Duration::from_secs((every - age).max(1) as u64)
            }
            Err((why, _)) => {
                eprintln!("{why}");
                failed = (failed + 1).min(16);
                (tool.every * 2u32.pow(failed)).min(MOST_WAIT)
            }
        };
        thread::sleep(wait);
    }
}

/// Fetches every tool's frame of its defaults that isn't fresh, all at once. Quiet: one that
/// fails is fetched when its pane opens.
fn warm() {
    thread::scope(|scope| {
        for tool in TOOLS {
            scope.spawn(move || {
                let values = values(tool, &[]).unwrap_or_default();
                let _ = frame(tool, &values, tool.every.as_secs() as i64);
            });
        }
    });
}

fn list(json: bool) -> Result<(), String> {
    match json {
        true => {
            let tools: Vec<Value> = (TOOLS.iter())
                .map(|tool| {
                    let params: Vec<Value> = (tool.params.iter())
                        .map(|param| match param.choices {
                            [] => json!({"name": param.name, "symbol": true, "default": param.default}),
                            choices => json!({"name": param.name, "choices": choices}),
                        })
                        .collect();
                    json!({"name": tool.name, "desk": tool.desk, "title": tool.title,
                           "about": tool.about, "params": params,
                           "every": tool.every.as_secs()})
                })
                .collect();
            println!("{}", Value::from(tools));
        }
        false => {
            for tool in TOOLS {
                let params: String = (tool.params.iter())
                    .map(|param| format!(" [{}]", param.name.to_uppercase()))
                    .collect();
                println!(
                    "{:<9} {:<10} {}{params}: {}",
                    tool.desk, tool.name, tool.title, tool.about
                );
            }
        }
    }
    Ok(())
}

/// What a table of tickers shows of `ticker`: its symbol without its venue, or its name.
fn label(ticker: &Ticker) -> String {
    match ticker.name.is_empty() {
        true => (ticker.symbol.split_once(':'))
            .map_or(&ticker.symbol[..], |(_, bare)| bare)
            .to_owned(),
        false => ticker.name.clone(),
    }
}

/// A table of `rows`, each opening its chart.
fn tickers_table(title: &str, rows: &[&Ticker]) -> Value {
    let cells: Vec<Value> = (rows.iter())
        .map(|t| json!([label(t), t.price, t.change / 100.0, t.turnover]))
        .collect();
    let open: Vec<Value> = (rows.iter())
        .map(|t| match symbol_like(&t.symbol) {
            true => Value::from(t.symbol.clone()),
            false => Value::Null,
        })
        .collect();
    json!({"type": "table", "title": title, "columns": ["market", "price", "day", "traded"],
           "formats": [null, "price", "percent", "compact"], "rows": cells, "open": open})
}

/// How many of a venue's most traded markets the movers are found among: a thin one's moves
/// say little.
const MOST_TRADED: usize = 150;
const MOVERS: usize = 15;
/// The movers' name for the library's US stocks.
const STOCKS: &str = "stocks";

/// `quotes` as an exchange's tickers: what each trades in a day is its volume at its price.
fn as_tickers(quotes: Vec<Snapshot>) -> Vec<Ticker> {
    (quotes.into_iter())
        .map(|quote| Ticker {
            turnover: quote.volume.unwrap_or(0.0) * quote.price,
            price: quote.price,
            change: quote.change,
            symbol: quote.symbol,
            ..Ticker::default()
        })
        .collect()
}

fn movers(values: &[String]) -> Result<Value, String> {
    let (of, mut tickers) = match values[0].as_str() {
        STOCKS => {
            let stocks = library::search(Some(Category::Stocks), Some("US"), "");
            let symbols: Vec<&str> = stocks.map(|stock| stock.symbol).collect();
            ("US stocks", as_tickers(yahoo::quote(&symbols)?))
        }
        venue => (venue, listings::tickers(venue)?),
    };
    tickers.retain(|t| t.price > 0.0 && t.change.is_finite() && t.turnover.is_finite());
    tickers.sort_by(|a, b| b.turnover.total_cmp(&a.turnover));
    tickers.truncate(MOST_TRADED);
    tickers.sort_by(|a, b| b.change.total_cmp(&a.change));
    let up: Vec<&Ticker> = tickers.iter().take(MOVERS).collect();
    let down: Vec<&Ticker> = tickers.iter().rev().take(MOVERS).collect();
    Ok(
        json!({"title": format!("Movers: {of}, the {} most traded", tickers.len()),
              "charts": [tickers_table("Up most", &up), tickers_table("Down most", &down)]}),
    )
}

fn indices(_: &[String]) -> Result<Value, String> {
    let markets: Vec<_> = (library::all().iter())
        .filter(|market| market.category == Category::Indices)
        .collect();
    let watch: Vec<Watch> = (markets.iter())
        .map(|market| Watch {
            symbol: market.symbol.to_owned(),
            label: market.label.to_owned(),
            name: market.name.to_owned(),
        })
        .collect();
    let (quotes, _) = yahoo::quotes(&watch, 0).ok_or("Yahoo has no quotes now: offline?")?;
    let mut rows = Vec::new();
    let mut open = Vec::new();
    for market in &markets {
        let Some(quote) = quotes.iter().find(|quote| quote.symbol == market.symbol) else {
            continue;
        };
        let (flag, _) = library::region(market.region);
        rows.push(json!([
            format!("{flag} {}", market.name),
            quote.price,
            quote.change / 100.0
        ]));
        open.push(Value::from(market.symbol));
    }
    if rows.is_empty() {
        return Err("Yahoo had none of the indices".into());
    }
    let mut moved: Vec<(&str, f64)> = (markets.iter())
        .filter_map(|market| {
            let quote = quotes.iter().find(|quote| quote.symbol == market.symbol)?;
            Some((market.label, quote.change / 100.0))
        })
        .collect();
    moved.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
    moved.truncate(12);
    let (labels, changes): (Vec<Value>, Vec<Value>) = (moved.into_iter())
        .map(|(label, change)| (Value::from(label), Value::from(change)))
        .unzip();
    Ok(json!({"title": "World indices", "charts": [
        {"type": "table", "columns": ["index", "price", "day"],
         "formats": [null, "price", "percent"], "rows": rows, "open": open},
        {"type": "bars", "title": "Moved most today", "format": "percent", "labels": labels,
         "values": changes},
    ]}))
}

fn curve(values: &[String]) -> Result<Value, String> {
    let tenors = quantika_run::world::MATRIX;
    if values[0] == "world" {
        let recent = curves::recent();
        if recent.is_empty() {
            return Err("no country's curve could be had: offline?".into());
        }
        let rows: Vec<Value> = (recent.iter())
            .map(|(country, _)| {
                let (flag, name) = library::region(country);
                Value::from(format!("{flag} {name}"))
            })
            .collect();
        let cells: Vec<Value> = (recent.iter())
            .map(|(_, curve)| {
                let last = |tenor: &&str| {
                    let found = curve.iter().find(|t| t.name == *tenor)?;
                    found.yields.last().map(|(_, y)| y / 100.0)
                };
                Value::from_iter(
                    tenors
                        .iter()
                        .map(|tenor| last(tenor).map_or(Value::Null, Value::from)),
                )
            })
            .collect();
        return Ok(json!({"title": "Yield curves", "charts": [
            {"type": "heatmap", "format": "percent", "scale": "sequential", "rows": rows,
             "columns": tenors, "values": cells}]}));
    }
    let country = &values[0];
    let at = now();
    let curve = curves::yields(country, at - 380 * quantika_core::time::DAY, None)?;
    let day = quantika_core::time::DAY;
    let (month, year) = (at - 30 * day, at - 365 * day);
    let mut points: [Vec<Value>; 3] = Default::default();
    let mut rows = Vec::new();
    for tenor in &curve {
        let Some(months) = curves::months(&tenor.name) else {
            continue;
        };
        let years = f64::from(months) / 12.0;
        let (now, then, ago) = (tenor.on(at), tenor.on(month), tenor.on(year));
        for (line, value) in points.iter_mut().zip([now, then, ago]) {
            if let Some(value) = value {
                line.push(json!([years, value / 100.0]));
            }
        }
        let fraction = |y: Option<f64>| y.map_or(Value::Null, |y| Value::from(y / 100.0));
        let change = now.zip(ago).map(|(now, ago)| now - ago);
        rows.push(json!([
            tenor.name,
            fraction(now),
            fraction(then),
            fraction(ago),
            fraction(change)
        ]));
    }
    if rows.is_empty() {
        return Err(format!("no yields of {country} could be had"));
    }
    let [now_line, month_line, year_line] = points;
    let (flag, name) = library::region(country);
    Ok(
        json!({"title": format!("{flag} {name}, government bond yields"), "charts": [
            {"type": "line", "title": "By years to maturity", "format": "percent", "series": [
                {"name": "now", "points": now_line},
                {"name": "a month ago", "points": month_line},
                {"name": "a year ago", "points": year_line}]},
            {"type": "table", "format": "percent",
             "columns": ["maturity", "now", "month ago", "year ago", "in a year"], "rows": rows},
        ]}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tool_takes_only_its_values_and_keeps_each_list_of_them_apart() {
        let movers = find("movers").unwrap();
        assert_eq!(values(movers, &[]), Ok(vec!["binance".to_owned()]));
        assert_eq!(values(movers, &["dex".into()]), Ok(vec!["dex".to_owned()]));
        let wrong = values(movers, &["kraken".into()]).unwrap_err();
        assert!(
            wrong.starts_with("venue: no \"kraken\": binance, binance-usdm"),
            "{wrong}"
        );
        let many = values(movers, &["dex".into(), "binance".into()]).unwrap_err();
        assert_eq!(many, "movers takes venue");
        assert_eq!(
            values(find("indices").unwrap(), &["x".into()]).unwrap_err(),
            "indices takes no values"
        );
        let tool = Tool {
            name: "x",
            desk: "",
            title: "",
            about: "",
            params: &[Param {
                name: "symbol",
                choices: &[],
                default: "SPY",
            }],
            every: Duration::ZERO,
            make: |_| Ok(json!({})),
        };
        assert_eq!(values(&tool, &[]), Ok(vec!["SPY".to_owned()]));
        assert!(values(&tool, &["$(id)".into()]).is_err());
        let file = |values: &[&str]| {
            let values: Vec<String> = values.iter().map(|v| v.to_string()).collect();
            self::file(&tool, &values)
        };
        assert_eq!(file(&["^GSPC"]), "x+%5EGSPC.json");
        assert_ne!(file(&["a.b"]), file(&["a_b"]));
        assert_eq!(file(&["binance:BTCUSDT"]), "x+binance%3ABTCUSDT.json");
        // Every tool's default values read, and every desk is named.
        for tool in TOOLS {
            assert!(
                values(tool, &[]).is_ok() && !tool.desk.is_empty(),
                "{}",
                tool.name
            );
        }
    }

    #[test]
    fn stocks_move_among_the_most_traded_as_coins_do() {
        let quote = |symbol: &str, price, volume, change| Snapshot {
            symbol: symbol.into(),
            price,
            volume,
            change,
            ..Snapshot::default()
        };
        let tickers = as_tickers(vec![
            quote("NVDA", 200.0, Some(1e6), 1.5),
            quote("ZZZ", 5.0, None, 80.0),
        ]);
        assert_eq!((tickers[0].turnover, tickers[0].change), (2e8, 1.5));
        assert_eq!(tickers[1].turnover, 0.0, "one that didn't trade is last");
        assert_eq!(label(&tickers[0]), "NVDA");
        let table = tickers_table("Up most", &[&tickers[0]]);
        assert_eq!(table["rows"], json!([["NVDA", 200.0, 0.015, 2e8]]));
        assert_eq!(table["open"], json!(["NVDA"]));
    }

    #[test]
    fn a_frame_is_fetched_once_kept_whole_and_the_old_one_serves_when_fetching_fails() {
        let home = std::env::temp_dir().join(format!("quantika-tools-{}", std::process::id()));
        let _ = fs::remove_dir_all(&home);
        let path = home.join("frames/count.json");
        static FETCHED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        static FAIL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        let tool = Tool {
            name: "count",
            desk: "",
            title: "",
            about: "",
            params: &[],
            every: Duration::from_secs(60),
            make: |_| {
                use std::sync::atomic::Ordering::SeqCst;
                thread::sleep(Duration::from_millis(100));
                match FAIL.load(SeqCst) {
                    true => Err("offline".into()),
                    false => {
                        let n = FETCHED.fetch_add(1, SeqCst) + 1;
                        Ok(json!({"charts": [{"type": "text", "lines": [n.to_string()]}]}))
                    }
                }
            },
        };
        // Two at once fetch once, and the one that waited takes the other's.
        let (first, second) = thread::scope(|scope| {
            let one = scope.spawn(|| frame_at(&path, &tool, &[], 60));
            let two = scope.spawn(|| frame_at(&path, &tool, &[], 60));
            (one.join().unwrap(), two.join().unwrap())
        });
        assert_eq!(FETCHED.load(std::sync::atomic::Ordering::SeqCst), 1);
        assert_eq!(first, second);
        let line = first.unwrap();
        let made: Value = serde_json::from_str(&line).unwrap();
        assert!(made["at"].is_i64() && made["version"] == VERSION, "{line}");
        // Fresh: kept. Asked for anew: fetched again.
        assert_eq!(frame_at(&path, &tool, &[], 60).unwrap(), line);
        assert!(frame_at(&path, &tool, &[], 0).unwrap().contains("[\"2\"]"));
        // Failing: why, and the last good one, which stays.
        FAIL.store(true, std::sync::atomic::Ordering::SeqCst);
        let (why, old) = frame_at(&path, &tool, &[], 0).unwrap_err();
        assert!(why == "offline" && old.unwrap().contains("[\"2\"]"));
        let names: Vec<_> = (fs::read_dir(home.join("frames")).unwrap().flatten())
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        assert!(names.iter().all(|name| !name.contains("part")), "{names:?}");
        fs::remove_dir_all(&home).unwrap();
    }
}
