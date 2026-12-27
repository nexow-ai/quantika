//! `quantika-cli library`: the markets Quantika knows, listed for people and agents, and checked
//! against where they come from.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

use quantika_data::library::{self, Category, Market};
use quantika_data::{Ticker, Watch, yahoo};
use serde_json::{Value, json};

use crate::commands::split_symbol;
use crate::listings::{expiries, tickers};
use crate::say;

pub const USAGE: &str = "library [CATEGORY] [--region R] [--find TEXT] [--json]
         The markets Quantika knows: its categories and their regions, or those of one category,
         one region (US, JP, metals, binance…) or with every word of TEXT. fetch, bars, backtest
         and the rest take their symbols, and any other.
  quantika-cli library check [CATEGORY] [--region R]
         Asks Yahoo and the venues for each, and says which don't answer.";

/// How many requests to Yahoo go at once, and how many symbols each asks for.
const AT_ONCE: usize = 4;
const A_REQUEST: usize = 20;
/// Which of Yahoo's timeframes tells a market that still trades: a month's.
const MONTH: usize = 4;

pub fn run(args: &[String]) -> Result<(), String> {
    let (mut check, mut json) = (false, false);
    let (mut category, mut region, mut text) = (None, None, String::new());
    let mut words = args.iter();
    while let Some(word) = words.next() {
        let mut value = || words.next().ok_or(format!("{word} what?"));
        match word.as_str() {
            "check" => check = true,
            "--json" => json = true,
            "--region" => region = Some(value()?.clone()),
            "--find" => text = value()?.clone(),
            flag if flag.starts_with("--") => return Err(format!("library has no option {flag}")),
            key => {
                category = Some(Category::from_key(key).ok_or_else(|| {
                    let keys: Vec<_> = Category::ALL.iter().map(|c| c.key()).collect();
                    format!("no category {key}: there are {}", keys.join(", "))
                })?);
            }
        }
    }
    let whole = category.is_none() && region.is_none() && text.is_empty();
    let markets: Vec<_> = library::search(category, region.as_deref(), &text).collect();
    if markets.is_empty() {
        return Err("the library has no such market; any symbol of Yahoo's works too".into());
    }
    match (check, json) {
        (true, _) => checked(&markets),
        (_, true) => say(as_json(&markets)),
        _ if whole => say(overview()),
        _ => say(listed(&markets).trim_end()),
    }
}

fn as_json(markets: &[&Market]) -> Value {
    (markets.iter())
        .map(|m| {
            json!({"category": m.category.key(), "region": m.region, "symbol": m.symbol,
                "label": m.label, "name": m.name, "sector": m.sector})
        })
        .collect()
}

/// The categories, each with how many markets its regions have.
fn overview() -> String {
    let mut text = String::new();
    for category in Category::ALL {
        let count = |region| library::search(Some(category), region, "").count();
        let (icon, name) = category.title();
        text += &format!("{icon} {name} ({}), {}\n ", category.key(), count(None));
        for code in library::regions(category) {
            text += &format!(" {} {code} {}", library::region(code).0, count(Some(code)));
        }
        text += "\n";
    }
    text + &format!("{} markets", library::all().len())
}

/// `markets`, under their categories and regions.
fn listed(markets: &[&Market]) -> String {
    let mut text = String::new();
    let mut under = None;
    for market in markets {
        if under.replace((market.category, market.region)) != Some((market.category, market.region))
        {
            let (icon, name) = library::region(market.region);
            let of = market.category.title().1;
            text += &format!("{icon} {name}, {}\n", of.to_lowercase());
        }
        text += &format!(
            "  {:<24} {:<14} {}\n",
            market.symbol, market.label, market.name
        );
    }
    text
}

/// Prints what's wrong with `markets`. An error if any don't answer.
fn checked(markets: &[&'static Market]) -> Result<(), String> {
    let options =
        |market: &&Market| matches!(market.category, Category::Options | Category::CryptoOptions);
    let (yahoos, venues): (Vec<&Market>, Vec<&Market>) = (markets.iter().copied())
        .partition(|market| !market.symbol.contains(':') && !options(market));
    let mut wrong = check_yahoo(&yahoos)?;
    let mut trading: HashMap<&str, HashSet<String>> = HashMap::new();
    for market in venues {
        if options(&market) {
            // As with Yahoo, asked for this many a venue is busy now and then.
            let found = expiries(market.symbol).or_else(|_| {
                thread::sleep(Duration::from_secs(3));
                expiries(market.symbol)
            });
            match found {
                Ok(expiries) if !expiries.is_empty() => {}
                Ok(_) => wrong.push((market, Wrong::NoOptions)),
                Err(err) => {
                    eprintln!("{err}");
                    wrong.push((market, Wrong::NoOptions));
                }
            }
            continue;
        }
        let (venue, _) = split_symbol(market.symbol)?;
        if !trading.contains_key(venue) {
            trading.insert(venue, names(tickers(venue)?));
        }
        if !trading[venue].contains(market.symbol) {
            wrong.push((market, Wrong::Silent));
        }
    }
    for (market, what) in &wrong {
        println!("{:<24} {}: {}", market.symbol, market.name, what.text());
    }
    let quiet = wrong.iter().filter(|w| w.1 != Wrong::NoHistory).count();
    println!("{} checked", markets.len());
    match quiet {
        0 => Ok(()),
        n => Err(format!("{n} don't trade any more")),
    }
}

/// What's wrong with a market.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Wrong {
    Silent,
    Stale,
    NoOptions,
    /// It has a price, but none from before: charts of it have nothing to show.
    NoHistory,
}

impl Wrong {
    fn text(self) -> &'static str {
        match self {
            Wrong::Silent => "no answer",
            Wrong::Stale => "hasn't traded in a month",
            Wrong::NoOptions => "no options on it",
            Wrong::NoHistory => "a last price only, with no history",
        }
    }
}

fn names(tickers: Vec<Ticker>) -> HashSet<String> {
    tickers.into_iter().map(|ticker| ticker.symbol).collect()
}

/// What's wrong with Yahoo's `markets`, in their order.
fn check_yahoo(markets: &[&'static Market]) -> Result<Vec<(&'static Market, Wrong)>, String> {
    let requests: Vec<_> = markets.chunks(A_REQUEST).collect();
    let next = AtomicUsize::new(0);
    let answers = Mutex::new(HashMap::new());
    let failed = Mutex::new(None);
    thread::scope(|scope| {
        for _ in 0..AT_ONCE {
            scope.spawn(|| {
                while let Some(request) = requests.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let watch: Vec<_> = (request.iter())
                        .map(|market| Watch {
                            symbol: market.symbol.into(),
                            label: market.label.into(),
                            name: market.name.into(),
                        })
                        .collect();
                    // Asked for this many, it's busy now and then.
                    let answer = yahoo::quotes(&watch, MONTH).or_else(|| {
                        thread::sleep(Duration::from_secs(3));
                        yahoo::quotes(&watch, MONTH)
                    });
                    match answer {
                        Some(answer) => {
                            let found = watch.iter().map(|w| (w.symbol.clone(), judge(w, &answer)));
                            answers.lock().unwrap().extend(found);
                        }
                        None => *failed.lock().unwrap() = Some("Yahoo can't be reached".to_owned()),
                    }
                }
            });
        }
    });
    if let Some(failed) = failed.into_inner().unwrap() {
        return Err(failed);
    }
    let answers = answers.into_inner().unwrap();
    Ok((markets.iter())
        .filter_map(|market| Some((*market, answers[market.symbol]?)))
        .collect())
}

/// What `answer`, over a month, says is wrong with `watch`.
fn judge(watch: &Watch, answer: &(Vec<yahoo::Quote>, Vec<yahoo::LastPrice>)) -> Option<Wrong> {
    let (quotes, prices) = answer;
    if !prices.iter().any(|price| price.symbol == watch.symbol) {
        return Some(Wrong::Silent);
    }
    match quotes.iter().find(|quote| quote.symbol == watch.symbol) {
        None => Some(Wrong::NoHistory),
        // The price the month started from and now's, with none between.
        Some(quote) if quote.chart.len() < 3 => Some(Wrong::Stale),
        Some(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_say_where_each_market_is_from() {
        let markets: Vec<_> = library::search(None, Some("NZ"), "nzx 50").collect();
        let text = listed(&markets);
        assert!(
            text.starts_with("🇳🇿 New Zealand, indices\n  ^NZ50 "),
            "{text}"
        );
        let json = as_json(&markets);
        assert_eq!(json[0]["symbol"], "^NZ50");
        assert_eq!(json[0]["category"], "indices");
        let text = overview();
        for said in ["∑ Indices (indices)", "🇯🇵 JP", "◆ metals"] {
            assert!(text.contains(said), "{said}: {text}");
        }
    }

    #[test]
    fn words_that_mean_nothing_are_refused() {
        let run = |args: &[&str]| run(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>());
        assert!(run(&["nfts"]).unwrap_err().contains("crypto-futures"));
        assert!(run(&["--sector", "tech"]).unwrap_err().contains("--sector"));
        assert_eq!(run(&["--region"]).unwrap_err(), "--region what?");
        assert!(run(&["--find", "zzzzz"]).unwrap_err().contains("no such"));
    }

    #[test]
    fn a_market_is_judged_by_its_last_month() {
        let watch = |symbol: &str| Watch {
            symbol: symbol.into(),
            label: symbol.into(),
            name: symbol.into(),
        };
        let quote = |symbol: &str, prices: usize| yahoo::Quote {
            label: symbol.into(),
            symbol: symbol.into(),
            name: symbol.into(),
            price: 1.0,
            decimals: 2,
            change: 0.0,
            open: true,
            hours: None,
            chart: vec![(0.0, 1.0); prices],
        };
        let last = |symbol: &str| yahoo::LastPrice {
            symbol: symbol.into(),
            price: 1.0,
            decimals: 2,
        };
        let answer = (
            vec![quote("SPY", 22), quote("OLD", 2)],
            vec![last("SPY"), last("OLD"), last("^SET.BK")],
        );
        let judged = ["SPY", "OLD", "^SET.BK", "GONE"].map(|s| judge(&watch(s), &answer));
        use Wrong::*;
        assert_eq!(judged, [None, Some(Stale), Some(NoHistory), Some(Silent)]);
    }
}
