//! What the glass screen's panels ask for. Most is Quantika's own commands' `--json`, each run in
//! a process of its own by one of a few threads, so that a panel shows what `quantika-cli news`
//! prints; the rest is read here. All of it reads or works something out: what trades, pays or
//! changes something goes through the screen, which asks the user.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use quantika_core::Ts;
use quantika_core::time::{DAY, Interval, SECOND, fmt_date, now};
use quantika_data::geo;
use quantika_data::library::{self, Category};
use quantika_data::options::{Contract, Greeks};
use quantika_data::yahoo::{self, Quote};
use quantika_data::{RunInfo, Watch};
use quantika_run::basket::{self, Basket};
use quantika_run::project::{self, Running};
use quantika_run::{commands, country};
use serde_json::{Value, json};

use super::{Words, lock, named, own};
use crate::app;
use crate::claude::AGENTS;
use crate::panes::companion::{self, EMAIL, VPN};
use crate::panes::signals::{KINDS, scan};
use crate::panes::{globe, options, surface};
use crate::{session, usage, widget};

/// The commands a panel may run. `fetch` and `backtest` keep what they find in the project, and
/// none trades, pays or signs in.
const READS: [&str; 20] = [
    "backtest",
    "bars",
    "calendar",
    "country",
    "curves",
    "economy",
    "fetch",
    "library",
    "ls",
    "mc",
    "news",
    "options",
    "portfolio",
    "quote",
    "search",
    "strategies",
    "sweep",
    "tickers",
    "walk",
    "world",
];
/// And what they may of the accounts.
const ACCOUNT: [&str; 4] = ["list", "performance", "records", "statement"];
/// How many are asked at once.
const AT_ONCE: usize = 4;
/// How long most may take. What works on the past has no limit, and ends as its panel is closed.
const PATIENCE: Duration = Duration::from_secs(60);
/// The world's odds take a while the first time, and are kept.
const LONG: [&str; 6] = ["backtest", "fetch", "mc", "sweep", "walk", "world"];
/// How many markets are looked through for signals, and how many of them at once.
const SCANNED: usize = 90;
const DOWNLOADS: usize = 6;
/// How often a stream's lines are handed over, at most.
const STREAM_EVERY: Duration = Duration::from_millis(200);
/// The points a small chart has, at most, one of a list of them, and a whole run's.
const POINTS: usize = 120;
const LINE: usize = 60;
const CURVE: usize = 1500;
/// How many of a run's trades are shown, the last ones.
const FILLS: usize = 2000;

/// The threads that find what the panels ask for, and what's on its way to the page.
pub struct Tools {
    asked: Sender<(u64, Words)>,
    says: Sender<String>,
    scripts: Receiver<String>,
    running: Arc<Mutex<HashMap<u64, Running>>>,
}

impl Drop for Tools {
    fn drop(&mut self) {
        self.leave_all();
    }
}

impl Tools {
    pub fn new() -> Tools {
        let (asked, asks) = mpsc::channel::<(u64, Words)>();
        let (says, scripts) = mpsc::channel();
        let (asks, running) = (Arc::new(Mutex::new(asks)), Arc::default());
        for _ in 0..AT_ONCE {
            let (asks, says) = (Arc::clone(&asks), says.clone());
            let running: Arc<Mutex<HashMap<u64, Running>>> = Arc::clone(&running);
            thread::spawn(move || {
                loop {
                    let next = lock(&asks).recv();
                    let Ok((id, words)) = next else { return };
                    let script = match answer(id, &words, &running) {
                        Ok(found) => format!("glass.got({id},{found})"),
                        Err(why) => format!("glass.got({id},null,{})", json!(why)),
                    };
                    lock(&running).remove(&id);
                    if says.send(script).is_err() {
                        return;
                    }
                }
            });
        }
        Tools {
            asked,
            says,
            scripts,
            running,
        }
    }

    /// Finds what `words` ask for, and hands it to the page as the answer to `id`.
    pub fn get(&self, id: u64, words: Words) {
        let _ = self.asked.send((id, words));
    }

    /// Hands the page `symbol`'s live quotes, book and trades as they come, until it's left.
    pub fn follow(&self, id: u64, symbol: &str) {
        self.stream(id, start(&["tape", symbol, "--json"]), |line| line);
    }

    /// Runs the project's widget `name` and hands the page what it has to draw, or what's wrong
    /// with it, until it's left. Only once the user let the project's programs run.
    pub fn widget(&self, id: u64, name: &str) {
        let started = here().and_then(|root| {
            let config = session::load_config(&session::config_path());
            if !app::trusts(&config, &root) {
                return Err("This project's widgets may not run yet".into());
            }
            let mut all = widget::specs(&root).into_iter();
            let spec = all.find(|(had, _)| had == name);
            widget::start(&root, &spec.ok_or("there's no such widget")?.1?)
        });
        self.stream(id, started, |line| match widget::frame(&line) {
            Ok(_) => line,
            Err(why) => json!({"wrong": why}).to_string(),
        });
    }

    /// Hands the page the lines of JSON a program prints, each as `look` has it, until it's left.
    fn stream(
        &self,
        id: u64,
        started: Result<project::Asked, String>,
        look: impl Fn(String) -> String + Send + Sync + 'static,
    ) {
        let says = self.says.clone();
        let asked = match started {
            Ok(asked) => asked,
            Err(why) => return drop(says.send(format!("glass.ended({id},{})", json!(why)))),
        };
        lock(&self.running).insert(id, asked.running());
        thread::spawn(move || {
            let came = Mutex::new((Vec::<String>::new(), Instant::now()));
            let ended = asked.follow(|line, trouble| {
                let mut came = lock(&came);
                let line = match trouble {
                    true => json!({"trouble": line}).to_string(),
                    // Only what's JSON goes into a script.
                    false if serde_json::from_str::<Value>(line).is_ok() => look(line.to_owned()),
                    false => return,
                };
                // A book is whole each time, so the last is all there is to show.
                if line.starts_with("{\"book\"") {
                    came.0.retain(|had| !had.starts_with("{\"book\""));
                }
                came.0.push(line);
                if came.1.elapsed() >= STREAM_EVERY {
                    let lines = std::mem::take(&mut came.0).join(",");
                    came.1 = Instant::now();
                    let _ = says.send(format!("glass.heard({id},[{lines}])"));
                }
            });
            // What came since they were last handed over.
            let lines = std::mem::take(&mut lock(&came).0).join(",");
            let _ = says.send(format!("glass.heard({id},[{lines}])"));
            let why = ended.err().unwrap_or_else(|| "It ended".into());
            let _ = says.send(format!("glass.ended({id},{})", json!(why)));
        });
    }

    /// Ends what `id` asked for.
    pub fn leave(&self, id: u64) {
        let running = lock(&self.running).remove(&id);
        if let Some(running) = running {
            running.cancel();
        }
    }

    /// Ends all that's asked for: the page is another now.
    pub fn leave_all(&self) {
        for (_, running) in lock(&self.running).drain() {
            running.cancel();
        }
    }

    /// What's for the page, to run there.
    pub fn scripts(&self) -> impl Iterator<Item = String> + '_ {
        self.scripts.try_iter()
    }
}

fn start(words: &[&str]) -> Result<project::Asked, String> {
    let quantika = std::env::current_exe().map_err(|err| err.to_string())?;
    project::start(&quantika, &here()?, words)
}

/// The project that's open.
fn here() -> Result<PathBuf, String> {
    std::env::current_dir().map_err(|err| err.to_string())
}

/// Whether a panel may have `words` run.
fn may(words: &[String]) -> bool {
    let word = |at: usize| words.get(at).map_or("", String::as_str);
    READS.contains(&word(0)) || word(0) == "account" && ACCOUNT.contains(&word(1))
}

/// What `words` come to, as JSON.
fn answer(
    id: u64,
    words: &[String],
    running: &Mutex<HashMap<u64, Running>>,
) -> Result<String, String> {
    let first = words.first().map_or("", String::as_str);
    if let Some(found) = within(first, words.get(1..).unwrap_or_default()) {
        return found.map(|found| found.to_string());
    }
    if !may(words) {
        return Err(format!("{first} isn't for a panel"));
    }
    let args: Vec<&str> = words.iter().map(String::as_str).collect();
    let asked = start(&args)?;
    let process = asked.running();
    lock(running).insert(id, process.clone());
    if !LONG.contains(&first) {
        thread::spawn(move || {
            thread::sleep(PATIENCE);
            process.cancel();
        });
    }
    let said = asked.answer()?;
    match args.contains(&"--json") {
        // Checked, as it goes into a script.
        true => serde_json::from_str::<Value>(&said)
            .map(|_| said.trim().to_owned())
            .map_err(|_| format!("{first} said something else than was asked")),
        false => Ok(json!(said).to_string()),
    }
}

/// What isn't a command's, but worked out here from what they know.
fn within(first: &str, words: &[String]) -> Option<Result<Value, String>> {
    let word = |at: usize| words.get(at).map_or("", String::as_str);
    Some(match first {
        // With all its points, to be worked with day by day.
        "closes" => spark(words, usize::MAX),
        "spark" => spark(words, POINTS),
        "countries" => Ok((country::codes().into_iter())
            .filter_map(|code| Some(json!([code, country::name(code)?])))
            .collect()),
        "part" => match country::Part::named(word(1)) {
            Some(part) => country::part(word(0), part).map(Value::Array),
            None => Err(format!("no part {}", word(1))),
        },
        "signals" => signals(words),
        "baskets" => Ok((basket::names().iter())
            .filter_map(|name| Some(json!([name, Basket::named(name).ok()?.title])))
            .collect()),
        "chain" => chain(word(0), word(1).parse::<Ts>().ok().map(|at| at * SECOND)),
        "surface" => surface::make(word(0), now()).map(|made| {
            json!({"xs": made.mesh.xs, "ys": made.mesh.ys, "zs": made.mesh.zs, "z": made.z,
                "columns": made.columns, "rows": made.rows, "decimals": made.decimals,
                "about": made.about})
        }),
        "land" => Ok(land()),
        "runs" => runs(),
        "run" => run(word(0)),
        "moves" => globe::moves().map(|moves| json!(moves)),
        "agents" => Ok(agents()),
        "projects" => own::projects(),
        "widgets" => here().map(|root| own::widgets(&root)),
        "picture" => here().and_then(|root| own::picture(&root, word(0))),
        "store" => quantika_run::catalog()
            .map(|catalog| json!(usage::collect(catalog.home())))
            .map_err(|err| err.to_string()),
        "photo" => super::apps::photo(word(0)),
        "vpn" => vpn(word(0)),
        "mail" => mail(words),
        "basket" => made_of(word(0), word(1).parse().unwrap_or(365)),
        _ => return None,
    })
}

/// The coding agents, Claude Code first, and whether each is here.
fn agents() -> Value {
    let path = companion::path_of(&[]);
    let here = |program: &str| std::env::split_paths(&path).any(|dir| dir.join(program).is_file());
    std::iter::once(("Claude Code", "claude"))
        .chain(AGENTS.iter().map(|one| (one.label, one.program)))
        .map(|(label, program)| json!({"label": label, "program": program, "here": here(program)}))
        .collect()
}

/// What vpn-cli finds: only what changes nothing.
fn vpn(what: &str) -> Result<Value, String> {
    if !["list", "status", "stats", "check"].contains(&what) {
        return Err("no such question".into());
    }
    let words = [what.to_owned(), "--json".to_owned()];
    let said = VPN.does(&words, &companion::path_of(&[]))?;
    serde_json::from_str(&said).map_err(|_| "vpn-cli said something else than was asked".into())
}

/// The user's mail, for them to read: their addresses, an inbox, a message, or how one would go.
fn mail(words: &[String]) -> Result<Value, String> {
    let word = |at: usize| words.get(at).cloned().unwrap_or_default();
    let does = |words: &[String]| EMAIL.does(words, &companion::path_of(&[]));
    // Whatever is typed, it's never taken for an option.
    let after = |first: &str, rest: &[String]| {
        let rest = rest.iter().filter(|word| !word.is_empty()).cloned();
        [vec![first.to_owned(), "--".to_owned()], rest.collect()].concat()
    };
    match word(0).as_str() {
        "list" => does(&["list".to_owned()]).map(|said| addresses(&said)),
        "inbox" => does(&after("inbox", &[word(1)])).map(|said| inbox(&said)),
        "read" => {
            let said = does(&after("read", &[word(1), word(2)]))?;
            let (head, body) = said.split_once("\n\n").unwrap_or((&said, ""));
            Ok(json!({"head": headers(head), "body": body}))
        }
        "try" => {
            let words = send(words.get(1..).unwrap_or_default(), true);
            does(&words).map(Value::String)
        }
        _ => Err("no such question".into()),
    }
}

/// email-cli's words for a mail: from, to, subject and body, or an answer: its message and body.
/// `tried`, it only says how it would go.
pub fn send(mail: &[String], tried: bool) -> Words {
    let mut words: Words = Vec::new();
    let rest = match mail {
        [from, rest @ ..] if rest.len() == 3 => {
            words.push("send".into());
            if !from.is_empty() {
                words.push(format!("--from={from}"));
            }
            rest
        }
        rest => {
            words.push("reply".into());
            rest
        }
    };
    words.extend(tried.then(|| "--dry-run".to_owned()));
    words.push("--".into());
    words.extend_from_slice(rest);
    words
}

/// The addresses `email list` says: "➤ name  npub…@nostr  gmail  (created …)", the current one
/// marked.
fn addresses(said: &str) -> Value {
    let lines = said.lines().filter(|line| line.contains("@nostr"));
    lines
        .map(|line| {
            let current = line.starts_with('➤');
            let parts: Vec<&str> = (line.trim_start_matches('➤').trim().split("  "))
                .map(str::trim)
                .collect();
            let gmail = parts.iter().skip(2).find(|part| part.contains('@'));
            json!({"name": parts[0], "address": parts.get(1), "gmail": gmail, "current": current})
        })
        .collect()
}

/// A message's "From: …" and the like, and why it's not to be trusted, if that's said.
fn headers(said: &str) -> Value {
    let mut found = serde_json::Map::new();
    for line in said.lines() {
        if let Some((_, why)) = line.split_once("This message ") {
            // Only as a line of its own: a subject may say the same.
            if line.starts_with('⚠') {
                found.insert("warning".into(), json!(why));
                continue;
            }
        }
        if let Some((name, value)) = line.split_once(": ")
            && ["ID", "From", "To", "Subject", "Date"].contains(&name)
        {
            (found.entry(name.to_lowercase())).or_insert(json!(value));
        }
    }
    found.into()
}

/// The messages `email inbox` lists, and what it says before them.
fn inbox(said: &str) -> Value {
    let start = said.find("ID: ").unwrap_or(said.len());
    let (before, mails) = said.split_at(start);
    let mails: Vec<Value> = (mails.split("\n---"))
        .map(headers)
        .filter(|mail| mail["id"].is_string())
        .collect();
    let notes: Vec<&str> = (before.lines())
        .filter(|line| line.starts_with('⚠'))
        .collect();
    json!({"mails": mails, "notes": notes})
}

/// What a run's spec says of it: its symbols, its interval and its parameters.
fn told(spec: &str) -> (Vec<&str>, &str, String) {
    let words: Vec<&str> = spec.split_whitespace().collect();
    let after = |flag: &str| {
        let at = words.iter().position(|word| *word == flag)?;
        words.get(at + 1).copied()
    };
    let symbols = after("--symbols").unwrap_or_default().split(',').collect();
    let set = words.iter().filter(|word| word.contains('='));
    let set: Vec<&str> = set.filter(|word| !word.contains(':')).copied().collect();
    (
        symbols,
        after("--interval").unwrap_or("1d"),
        set.join(" ").replace('=', " "),
    )
}

fn why(err: Box<dyn std::error::Error + Send + Sync>) -> String {
    err.to_string()
}

fn metrics(run: &RunInfo) -> Value {
    (run.metrics.iter())
        .map(|(name, value)| (name.clone(), json!(value)))
        .collect::<serde_json::Map<_, _>>()
        .into()
}

/// Every `step`th of `points` that leaves `most` or fewer, and the last.
fn thin<T: Copy>(points: &[T], most: usize) -> Vec<T> {
    let step = points.len() / most + 1;
    let mut kept: Vec<T> = points.iter().copied().step_by(step).collect();
    if points.len() % step != 1 && step > 1 {
        kept.extend(points.last());
    }
    kept
}

/// The backtests and live runs kept, newest first.
fn runs() -> Result<Value, String> {
    let catalog = quantika_run::catalog()?;
    let runs = catalog.runs().map_err(why)?;
    let shown = runs.iter().map(|run| {
        let equity = catalog.run_equity(run.id)?;
        let line: Vec<f64> = (thin(&equity, LINE).iter())
            .map(|(_, worth)| *worth)
            .collect();
        let (symbols, interval, set) = told(&run.spec);
        Ok(
            json!({"id": run.id, "strategy": run.strategy, "spec": run.spec, "symbols": symbols,
            "interval": interval, "params": set, "from": run.from / SECOND, "to": run.to / SECOND,
            "metrics": metrics(run), "line": line}),
        )
    });
    shown
        .collect::<Result<Vec<Value>, _>>()
        .map(Value::Array)
        .map_err(why)
}

/// Kept run `id`: its equity and how far below its best that is, its months and its trades.
fn run(id: &str) -> Result<Value, String> {
    let catalog = quantika_run::catalog()?;
    let id: i64 = id.parse().map_err(|_| "which run?")?;
    let runs = catalog.runs().map_err(why)?;
    let run = runs.iter().find(|run| run.id == id);
    let run = run.ok_or_else(|| format!("run {id} is gone"))?;
    let (mut best, mut equity) = (f64::MIN, Vec::new());
    for (at, worth) in catalog.run_equity(id).map_err(why)? {
        best = best.max(worth);
        equity.push((at / SECOND, worth, 1.0 - worth / best));
    }
    let fills = catalog.run_fills(id).map_err(why)?;
    let last = &fills[fills.len().saturating_sub(FILLS)..];
    let last: Vec<Value> = (last.iter())
        .map(|one| {
            json!([
                one.ts / SECOND,
                one.symbol,
                one.side,
                one.price.to_f64(),
                one.qty.to_string(),
                one.fee
            ])
        })
        .collect();
    let (symbols, interval, set) = told(&run.spec);
    Ok(
        json!({"id": id, "strategy": run.strategy, "spec": run.spec, "symbols": symbols,
        "interval": interval, "params": set, "from": run.from / SECOND, "to": run.to / SECOND,
        "metrics": metrics(run), "equity": thin(&equity, CURVE), "months": months(&equity),
        "traded": fills.len(), "fills": last}),
    )
}

/// What each month made, as a share of what it began with: its year, its number and that.
fn months(equity: &[(Ts, f64, f64)]) -> Vec<(i32, u32, f64)> {
    let mut made: Vec<(i32, u32, f64)> = Vec::new();
    let Some(&(_, mut began, _)) = equity.first() else {
        return made;
    };
    let mut last = began;
    for &(at, worth, _) in equity {
        let date = fmt_date(at * SECOND);
        let part = |range: std::ops::Range<usize>| date.get(range).and_then(|n| n.parse().ok());
        let (year, month) = (part(0..4).unwrap_or(0), part(5..7).unwrap_or(0) as u32);
        if made
            .last()
            .is_none_or(|one| (one.0, one.1) != (year, month))
        {
            made.push((year, month, 0.0));
            began = last;
        }
        if let Some(one) = made.last_mut() {
            one.2 = worth / began - 1.0;
        }
        last = worth;
    }
    made
}

/// The prices of `words`' symbols over the first of them, a place in [`super::RANGES`].
fn spark(words: &[String], most: usize) -> Result<Value, String> {
    let range = words.first().and_then(|word| word.parse::<usize>().ok());
    let range = range.filter(|at| *at < super::RANGES.len());
    let range = range.ok_or("no such range")?;
    let watch: Vec<_> = words[1..].iter().map(|symbol| named(symbol)).collect();
    let quotes = quotes(&watch, range, &mut Venues::new());
    let quotes = quotes.ok_or("No prices: is there a connection?")?;
    Ok(quotes.iter().map(|one| quote_json(one, most)).collect())
}

/// What the watchlist's markets did lately, or those of a category of the library and a region.
fn signals(words: &[String]) -> Result<Value, String> {
    let watch: Vec<Watch> = match words {
        [all] if all == "watch" => {
            let catalog = quantika_run::catalog()?;
            catalog.watchlist().map_err(|err| err.to_string())?
        }
        [category, region] => {
            let category = Category::from_key(category).ok_or("no such markets")?;
            let markets = library::search(Some(category), Some(region), "");
            markets.map(|one| named(one.symbol)).collect()
        }
        _ => return Err("signals of what?".into()),
    };
    let (next, found) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
    let watch: Vec<Watch> = watch.into_iter().take(SCANNED).collect();
    thread::scope(|scope| {
        for _ in 0..DOWNLOADS {
            scope.spawn(|| {
                while let Some(one) = watch.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let from = now() - 430 * DAY;
                    let bars = commands::history(&one.symbol, Interval::D1, from, now());
                    let Ok(bars) = bars else { continue };
                    let closes: Vec<f64> = (bars.bars.iter().rev().take(60).rev())
                        .map(|bar| bar.close.to_f64())
                        .collect();
                    let signals: Vec<Value> = (scan(&bars.bars).iter())
                        .map(|signal| {
                            let kind = KINDS.iter().find(|(kind, _)| *kind == signal.kind);
                            json!({"kind": kind.map(|(_, name)| name), "up": signal.up,
                                "said": signal.said, "strength": signal.strength,
                                "at": signal.at / SECOND})
                        })
                        .collect();
                    lock(&found).push(json!({"symbol": one.symbol, "label": one.label,
                        "name": one.name, "closes": closes, "signals": signals}));
                }
            });
        }
    });
    let found = found.into_inner().unwrap_or_default();
    if found.is_empty() && !watch.is_empty() {
        return Err("No prices: is there a connection?".into());
    }
    Ok(json!({"of": watch.len(), "markets": found}))
}

/// `symbol`'s options that end at `expiry`, or at the first a week or more away: a row for each
/// strike, of it, its call and its put.
fn chain(symbol: &str, expiry: Option<Ts>) -> Result<Value, String> {
    let made = options::make(symbol, expiry, now())?;
    let chain = &made.chain;
    let has = |at: &Ts| !chain.expiring(*at).is_empty();
    let ready: Vec<Ts> = chain.expiries.iter().copied().filter(has).collect();
    let shown =
        (expiry.filter(|at| ready.contains(at))).or_else(|| options::opening(&ready, now()));
    let shown = shown.ok_or_else(|| format!("{symbol} has no options"))?;
    let one = |contract: Option<&Contract>| {
        contract.map(|one| {
            let greek = |of: fn(&Greeks) -> f64| one.greeks.as_ref().map(of);
            json!({"symbol": one.symbol, "bid": one.bid, "ask": one.ask, "last": one.last,
                "mark": one.mark, "iv": one.iv, "volume": one.volume,
                "open": one.open_interest, "underlying": one.underlying,
                "delta": greek(|g| g.delta), "gamma": greek(|g| g.gamma),
                "vega": greek(|g| g.vega), "theta": greek(|g| g.theta)})
        })
    };
    let rows = chain.strikes_at(shown).into_iter();
    let rows: Vec<Value> = rows
        .map(|(at, call, put)| json!([at, one(call), one(put)]))
        .collect();
    let seconds = |at: &Ts| at / SECOND;
    Ok(
        json!({"price": chain.price, "currency": chain.currency, "greeks": made.greeks,
        "expiries": chain.expiries.iter().map(seconds).collect::<Vec<_>>(),
        "expiry": seconds(&shown), "rows": rows}),
    )
}

/// Every country's code, name, middle and outlines, to a hundredth of a degree.
fn land() -> Value {
    let near = |x: f64| (x * 100.0).round() / 100.0;
    (geo::countries().iter())
        .map(|one| {
            let rings = one.rings.iter().map(|ring| {
                let points = ring.iter().map(|&(lon, lat)| [near(lon), near(lat)]);
                points.collect::<Vec<_>>()
            });
            json!([
                one.code,
                one.name,
                one.lat,
                one.lon,
                rings.collect::<Vec<_>>()
            ])
        })
        .collect()
}

/// What the basket `name` is made of, and what it and each of its members did over `days`.
fn made_of(name: &str, days: i64) -> Result<Value, String> {
    let (basket, all) = basket::breakdown(name)?;
    let from = now() - days * DAY;
    let shown = &all[all.partition_point(|day| day.bar.ts < from)..];
    let members = basket::members(&basket, shown).into_iter().map(|one| {
        let market = named(&one.symbol);
        json!({"symbol": one.symbol, "label": market.label, "name": market.name,
            "weight": one.weight, "now": one.now, "moved": one.moved, "made": one.made,
            "together": one.together})
    });
    let every = shown.len().div_ceil(260).max(1);
    let days = shown.iter().enumerate();
    let days = days.filter(|(at, _)| at % every == 0 || at + 1 == shown.len());
    let days =
        days.map(|(_, day)| json!([day.bar.ts / SECOND, day.bar.close.to_f64(), day.closes]));
    Ok(json!({"title": basket.title, "currency": basket.currency,
        "members": members.collect::<Vec<_>>(), "days": days.collect::<Vec<_>>()}))
}

fn quote_json(one: &Quote, most: usize) -> Value {
    let every = one.chart.len().div_ceil(most).max(1);
    let last = one.chart.len().saturating_sub(1);
    let points: Vec<(i64, f64)> = (one.chart.iter().enumerate())
        .filter(|(at, _)| at % every == 0 || *at == last)
        .map(|(_, (at, price))| (*at as i64, *price))
        .collect();
    json!({
        "symbol": one.symbol, "label": one.label, "name": one.name, "price": one.price,
        "decimals": one.decimals, "change": one.change, "open": one.open, "points": points,
        "hours": one.hours.map(|(from, to, _)| [from / SECOND, to / SECOND]),
    })
}

/// The bars that a venue's own market has over each of [`super::RANGES`]: how long each is, and how
/// many days of them.
const VENUE: [(&str, i64); 5] = [
    ("5m", 1),
    ("1h", 30),
    ("1d", 91),
    ("1d", 365),
    ("1wk", 1826),
];
/// How long they're good for.
const GOOD: Duration = Duration::from_secs(30);

/// What a thread that asks for quotes keeps of the venues' own.
pub type Venues = HashMap<(String, usize), (Instant, Quote)>;

/// The chart of each of `watch` over `range`, a place in [`super::RANGES`], in their order:
/// Yahoo's, and those of venues, countries' figures and baskets. None if nothing answers.
pub fn quotes(watch: &[Watch], range: usize, had: &mut Venues) -> Option<Vec<Quote>> {
    let (venues, yahoos): (Vec<Watch>, Vec<Watch>) =
        (watch.iter().cloned()).partition(|one| one.symbol.contains(':'));
    let mut found = match yahoos.is_empty() {
        true => Vec::new(),
        false => yahoo::quotes(&yahoos, super::RANGES[range].1)?.0,
    };
    had.retain(|_, (at, _)| at.elapsed() < GOOD);
    let quotes = thread::scope(|scope| {
        let asked: Vec<_> = (venues.iter())
            .filter(|one| !had.contains_key(&(one.symbol.clone(), range)))
            .map(|one| scope.spawn(|| bars(one, range)))
            .collect();
        let quotes = asked
            .into_iter()
            .filter_map(|one| one.join().ok().flatten());
        quotes.collect::<Vec<_>>()
    });
    for one in quotes {
        had.insert((one.symbol.clone(), range), (Instant::now(), one));
    }
    let kept = (venues.iter()).filter_map(|one| had.get(&(one.symbol.clone(), range)));
    found.extend(kept.map(|(_, one)| one.clone()));
    let place = |one: &Quote| watch.iter().position(|had| had.symbol == one.symbol);
    found.sort_by_key(place);
    Some(found)
}

/// `one`'s chart over `range`, by the `quantika-cli bars` that has every venue's.
fn bars(one: &Watch, range: usize) -> Option<Quote> {
    let (mut interval, mut days) = VENUE[range];
    if one.symbol.starts_with("econ:") {
        // A figure comes once a month, or a quarter.
        (interval, days) = ("1d", days.max(730));
    } else if one.symbol.starts_with("curve:") {
        // Yields come once a day: the day's change is from the one before.
        (interval, days) = ("1d", days.max(10));
    } else if one.symbol.starts_with("basket:") && range == 0 {
        (interval, days) = ("1h", 2);
    }
    let since = now() - days * DAY;
    let from = fmt_date(since);
    let words = [
        "bars",
        &one.symbol,
        "--interval",
        interval,
        "--from",
        &from,
        "--json",
    ];
    let said = start(&words).ok()?.answer().ok()?;
    let said: Value = serde_json::from_str(&said).ok()?;
    let chart: Vec<(f64, f64)> = (said["bars"].as_array()?.iter())
        .filter_map(|bar| Some((bar[0].as_f64()?, bar[4].as_f64()?)))
        .filter(|(at, _)| *at >= (since / SECOND) as f64)
        .collect();
    let chart = match one.symbol.starts_with("curve:") && range == 0 {
        true => chart[chart.len().saturating_sub(2)..].to_vec(),
        false => chart,
    };
    let (first, last) = (chart.first()?.1, chart.last()?.1);
    let decimals = |price: f64| {
        let text = price.to_string();
        text.split_once('.').map_or(0, |(_, after)| after.len())
    };
    let most = chart.iter().map(|(_, price)| decimals(*price)).max();
    Some(Quote {
        label: one.label.clone(),
        symbol: one.symbol.clone(),
        name: one.name.clone(),
        price: last,
        decimals: most.unwrap_or(2).clamp(2, 6),
        change: if first == 0.0 {
            0.0
        } else {
            (last / first - 1.0) * 100.0
        },
        open: true,
        hours: None,
        chart,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_inbox_is_read_as_email_cli_prints_it() {
        let said = "📬 Checking mail for work\n⚠️  relay.x is not reachable\n📨 2 message(s), 1 new\n\n\
                    ID: 1a2b3c4d\nFrom: Ana <a@b.c>\n⚠️  This message is not signed\nSubject: Hi: there\n\
                    Date: 2026-12-28 10:00\n---\nID: 5e6f7a8b\nFrom: b\nSubject: This message \
                    lies\nDate: 2026-12-27\n---";
        let read = inbox(said);
        assert_eq!(read["notes"][0], "⚠️  relay.x is not reachable");
        let mails = read["mails"].as_array().unwrap();
        assert_eq!((mails.len(), &mails[0]["from"]), (2, &json!("Ana <a@b.c>")));
        assert_eq!(mails[0]["warning"], "is not signed");
        assert_eq!(
            (&mails[0]["subject"], &mails[1]["id"]),
            (&json!("Hi: there"), &json!("5e6f7a8b"))
        );
        assert!(mails[1]["warning"].is_null());
        let list = addresses(
            "➤ work  npub1x@nostr  a@gmail.com  (created 2026-12-01)\n  home  npub1y@nostr  (created 2026-12-02)",
        );
        assert_eq!(
            (&list[0]["name"], &list[0]["gmail"]),
            (&json!("work"), &json!("a@gmail.com"))
        );
        assert_eq!(
            (&list[1]["current"], &list[1]["gmail"]),
            (&json!(false), &Value::Null)
        );
    }

    #[test]
    fn a_mail_s_words_are_never_options() {
        let words = |mail: &[&str], tried| {
            send(
                &mail
                    .iter()
                    .map(|word| (*word).to_owned())
                    .collect::<Words>(),
                tried,
            )
            .join(" ")
        };
        assert_eq!(
            words(&["me", "a@b", "s", "--b"], true),
            "send --from=me --dry-run -- a@b s --b"
        );
        assert_eq!(words(&["", "a@b", "s", "b"], false), "send -- a@b s b");
        assert_eq!(words(&["1a2b", "--no"], false), "reply -- 1a2b --no");
        assert!(vpn("connect").is_err() && mail(&["send".to_owned()]).is_err());
    }

    #[test]
    fn a_run_s_months_go_on_from_each_other() {
        let day = |date: &str| quantika_core::time::parse_date(date).unwrap() / SECOND;
        let equity = [
            (day("2026-01-02"), 100.0, 0.0),
            (day("2026-01-30"), 110.0, 0.0),
            (day("2026-02-10"), 99.0, 0.1),
            (day("2026-02-27"), 121.0, 0.0),
        ];
        let made = months(&equity);
        assert_eq!((made[0].0, made[0].1, made[1].1), (2026, 1, 2));
        assert!((made[0].2 - 0.1).abs() < 1e-9 && (made[1].2 - 0.1).abs() < 1e-9);
        assert_eq!(thin(&[1, 2, 3, 4, 5, 6], 2), [1, 5, 6]);
        assert_eq!(thin(&[1, 2, 3], 5), [1, 2, 3]);
        let (symbols, interval, set) = told("sma_cross --symbols SPY,econ:US.CPI fast=20 slow=100");
        assert_eq!(
            (symbols.len(), interval, set.as_str()),
            (2, "1d", "fast 20 slow 100")
        );
    }

    #[test]
    fn a_panel_runs_only_what_reads() {
        let words = |text: &str| -> Words { text.split(' ').map(str::to_owned).collect() };
        for reads in [
            "news AAPL --json",
            "account performance Main",
            "sweep sma_cross",
        ] {
            assert!(may(&words(reads)), "{reads}");
        }
        for acts in [
            "buy AAPL 1",
            "close --all",
            "orders cancel --all",
            "live sma_cross --mainnet",
            "account agents on",
            "account deposit 5",
            "account",
            "keys set x",
            "vpn connect",
            "email send",
            "glass",
            "",
        ] {
            assert!(!may(&words(acts)), "{acts}");
            assert!(
                answer(1, &words(acts), &Mutex::default()).is_err(),
                "{acts}"
            );
        }
    }

    #[test]
    fn a_small_chart_keeps_its_ends() {
        let chart = (0..1000).map(|at| (f64::from(at), f64::from(at))).collect();
        let one = Quote {
            label: "A".into(),
            symbol: "A".into(),
            name: "A".into(),
            price: 999.0,
            decimals: 2,
            change: 1.0,
            open: true,
            hours: None,
            chart,
        };
        let made = quote_json(&one, POINTS);
        let points = made["points"].as_array().unwrap();
        assert!(points.len() <= POINTS + 1);
        assert_eq!(
            (points[0][0].as_i64(), points.last().unwrap()[1].as_f64()),
            (Some(0), Some(999.0))
        );
    }
}
