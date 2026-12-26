//! What the accounts a project connects hold: `quantika-cli portfolio`, read only, which the
//! Portfolio pane runs and shows.

use std::fs;
use std::path::Path;

use quantika_broker::Ledger;
use quantika_data::yahoo::format_price;
use quantika_exec::portfolio::{self, Holding, Holdings, VENUES};
use serde_json::{Value, json};

use crate::accounts::{Held, Seen};
use crate::keys;

pub const USAGE: &str = "portfolio [--live] [--json]
         What the accounts the project connects hold, read only: each venue's balances and
         positions, and totals per currency, unconverted. Its test accounts, or the live ones.";

/// What was read of each venue's account, or why not.
pub type Read = Vec<(String, Result<Holdings, String>)>;

/// The venues the project in `root` connects, in its `quantika.json`; else those whose keys
/// are `set` as variables.
fn venues_in(root: Option<&Path>, set: impl Fn(&str) -> bool) -> Vec<&'static str> {
    let text = root.and_then(|root| fs::read_to_string(root.join(keys::FILE)).ok());
    let json: Value = text
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    let named: Vec<&str> = (VENUES.into_iter())
        .filter(|venue| json["connections"][venue].is_object())
        .collect();
    if !named.is_empty() {
        return named;
    }
    (VENUES.into_iter())
        .filter(|venue| match *venue {
            "binance" => set("QUANTIKA_BINANCE_KEY"),
            "alpaca" => set("QUANTIKA_ALPACA_KEY"),
            "hyperliquid" => {
                set("QUANTIKA_HYPERLIQUID_SECRET_FILE") || set("QUANTIKA_HYPERLIQUID_ACCOUNT")
            }
            "oanda" => set("QUANTIKA_OANDA_PRACTICE_TOKEN") || set("QUANTIKA_OANDA_LIVE_TOKEN"),
            _ => set("QUANTIKA_IBKR_ADDRESS"),
        })
        .collect()
}

/// Whether `venue`'s keys for its live account, or its test one, are where it reads them.
fn has_keys(venue: &str, live: bool, set: impl Fn(&str) -> bool) -> bool {
    match venue {
        "binance" => set("QUANTIKA_BINANCE_KEY") && set("QUANTIKA_BINANCE_SECRET_FILE"),
        "alpaca" => set("QUANTIKA_ALPACA_KEY") && set("QUANTIKA_ALPACA_SECRET_FILE"),
        "hyperliquid" => {
            set("QUANTIKA_HYPERLIQUID_SECRET_FILE") || set("QUANTIKA_HYPERLIQUID_ACCOUNT")
        }
        "oanda" if live => set("QUANTIKA_OANDA_LIVE_TOKEN"),
        "oanda" => set("QUANTIKA_OANDA_PRACTICE_TOKEN"),
        // IBKR's Gateway holds its login.
        _ => true,
    }
}

/// Reads `venues`' accounts, all at once.
fn read(venues: &[&str], live: bool) -> Read {
    let set = |var: &str| std::env::var_os(var).is_some();
    let which = if live { "live" } else { "test" };
    std::thread::scope(|scope| {
        let reading: Vec<_> = (venues.iter())
            .map(|venue| {
                scope.spawn(move || match has_keys(venue, live, set) {
                    true => portfolio::read(venue, live),
                    false => Err(format!(
                        "no {which} keys: quantika-cli keys set NAME --venue {venue}, then name \
                         it in the project's quantika.json"
                    )),
                })
            })
            .collect();
        (venues.iter().zip(reading))
            .map(|(venue, thread)| {
                let read = thread
                    .join()
                    .unwrap_or_else(|_| Err("its reading crashed".into()));
                ((*venue).to_owned(), read)
            })
            .collect()
    })
}

/// `read` as JSON, for the pane: a venue's holdings with its name, or why there are none.
fn json(read: &Read) -> Value {
    (read.iter())
        .map(|(venue, holdings)| match holdings {
            Ok(holdings) => {
                let mut json = holdings.json();
                json["venue"] = json!(venue);
                json
            }
            Err(why) => json!({"venue": venue, "error": why}),
        })
        .collect()
}

/// What [`json()`] made, read back.
pub fn parse(text: &str) -> Result<Read, String> {
    let json: Value = serde_json::from_str(text).map_err(|err| format!("not JSON: {err}"))?;
    let number = |value: &Value| value.as_f64();
    let read = (json.as_array().into_iter().flatten())
        .map(|venue| {
            let name = venue["venue"].as_str().unwrap_or_default().to_owned();
            if let Some(why) = venue["error"].as_str() {
                return (name, Err(why.to_owned()));
            }
            let rows = (venue["rows"].as_array().into_iter().flatten())
                .map(|row| Holding {
                    name: row["name"].as_str().unwrap_or_default().to_owned(),
                    qty: number(&row["qty"]).unwrap_or(0.0),
                    value: number(&row["value"]),
                    gain: number(&row["gain"]),
                    currency: row["currency"].as_str().unwrap_or_default().to_owned(),
                })
                .collect();
            let totals = (venue["totals"].as_array().into_iter().flatten())
                .filter_map(|total| Some((total[0].as_str()?.to_owned(), number(&total[1])?)))
                .collect();
            let note = venue["note"].as_str().map(str::to_owned);
            (name, Ok(Holdings { rows, totals, note }))
        })
        .collect();
    Ok(read)
}

/// What the accounts of virtual money hold, each as if it were a venue's.
pub fn owned(seen: &Seen) -> Read {
    let account = |held: &Held| {
        let own = held.currency();
        let cash = held.dealer.book.of(Ledger::Cash);
        let cash = cash
            .filter(|(_, _, amount)| !amount.is_zero())
            .map(|(_, currency, amount)| Holding {
                name: "Cash".to_owned(),
                qty: amount.to_f64(),
                value: Some(amount.to_f64()),
                gain: None,
                currency: currency.to_owned(),
            });
        let positions = held.stands.lines.iter().filter_map(|line| {
            let product = seen.world.products.get(&line.product)?;
            Some(Holding {
                name: product.title(),
                qty: line.qty.to_f64(),
                value: Some(line.value.to_f64()),
                gain: Some(line.result.to_f64()),
                currency: own.to_owned(),
            })
        });
        let holdings = Holdings {
            rows: cash.chain(positions).collect(),
            totals: vec![(own.to_owned(), held.stands.equity.to_f64())],
            note: None,
        };
        (format!("{}, virtual money", held.name()), Ok(holdings))
    };
    seen.held.iter().map(account).collect()
}

/// What all the accounts read are worth, by currency, in the order they come.
pub fn totals(read: &Read) -> Vec<(String, f64)> {
    let mut all = Holdings::default();
    for (_, holdings) in read {
        for (currency, total) in holdings.iter().flat_map(|holdings| &holdings.totals) {
            match all.totals.iter_mut().find(|(known, _)| known == currency) {
                Some((_, sum)) => *sum += total,
                None => all.totals.push((currency.clone(), *total)),
            }
        }
    }
    all.totals
}

/// An amount: 2 decimals from a thousand up, 4 from one, else 8, grouped by thousands.
pub fn amount(x: f64) -> String {
    let decimals = match x.abs() {
        big if big >= 1000.0 => 2,
        unit if unit >= 1.0 => 4,
        _ => 8,
    };
    format_price(x, decimals)
}

/// `quantika-cli portfolio …`, in the project that's the current folder.
pub fn command(args: &[String]) -> Result<(), String> {
    let live = args.iter().any(|arg| arg == "--live");
    let here = std::env::current_dir().ok();
    let root = here.as_deref().and_then(keys::project);
    let venues = venues_in(root.as_deref(), |var| std::env::var_os(var).is_some());
    if venues.is_empty() {
        return Err(
            "no venue connected: name its keys in the project's quantika.json, as \
                    quantika-cli keys --help shows"
                .into(),
        );
    }
    let read = read(&venues, live);
    if args.iter().any(|arg| arg == "--json") {
        println!("{}", json(&read));
        return Ok(());
    }
    for (venue, holdings) in &read {
        println!("{venue}");
        match holdings {
            Err(why) => println!("  {why}"),
            Ok(holdings) => {
                for row in &holdings.rows {
                    let value = row.value.map(amount).unwrap_or_default();
                    let gain = row.gain.map(amount).unwrap_or_default();
                    let qty = amount(row.qty);
                    println!(
                        "  {:<22} {qty:>18} {value:>18} {gain:>14} {}",
                        row.name, row.currency
                    );
                }
                if let Some(note) = &holdings.note {
                    println!("  {note}");
                }
            }
        }
    }
    let totals: Vec<String> = (totals(&read).iter())
        .map(|(currency, total)| format!("{currency} {}", amount(*total)))
        .collect();
    println!("Totals: {}", totals.join(" · "));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn holding(name: &str, qty: f64, currency: &str) -> Holding {
        let (name, currency) = (name.to_owned(), currency.to_owned());
        Holding {
            name,
            qty,
            value: Some(qty),
            gain: None,
            currency,
        }
    }

    #[test]
    fn a_read_goes_to_json_and_back_and_its_totals_add_up_by_currency() {
        let usdt = |total: f64| ("USDT".to_owned(), total);
        let read: Read = vec![
            (
                "binance".into(),
                Ok(Holdings {
                    rows: vec![holding("USDT", 1000.0, "USDT"), holding("BTC", 0.5, "BTC")],
                    totals: vec![usdt(1000.0), ("BTC".into(), 0.5)],
                    note: Some("USD-M futures: 401: Invalid API-key".into()),
                }),
            ),
            ("alpaca".into(), Err("no test keys".into())),
            (
                "hyperliquid".into(),
                Ok(Holdings {
                    rows: vec![holding("USDT", 20.0, "USDT")],
                    totals: vec![usdt(20.0)],
                    note: None,
                }),
            ),
        ];
        let back = parse(&json(&read).to_string()).unwrap();
        assert_eq!(back, read);
        assert_eq!(totals(&read), [usdt(1020.0), ("BTC".into(), 0.5)]);
        assert!(parse("[").unwrap_err().starts_with("not JSON"));
    }

    #[test]
    fn the_venues_read_are_those_the_project_connects_else_those_with_keys() {
        let root = std::env::temp_dir().join(format!("quantika-portfolio-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let set = |var: &str| ["QUANTIKA_BINANCE_KEY", "QUANTIKA_IBKR_ADDRESS"].contains(&var);
        assert_eq!(venues_in(Some(&root), set), ["binance", "ibkr"]);
        assert_eq!(venues_in(None, |_| false), Vec::<&str>::new());
        let connections = json!({"connections": {"oanda": {"test": "practice"}, "ibkr": {}}});
        fs::write(root.join(keys::FILE), connections.to_string()).unwrap();
        assert_eq!(venues_in(Some(&root), set), ["oanda", "ibkr"]);
        // OANDA's live token is another variable; IBKR's Gateway keeps its own login.
        let practice = |var: &str| var == "QUANTIKA_OANDA_PRACTICE_TOKEN";
        assert!(has_keys("oanda", false, practice) && !has_keys("oanda", true, practice));
        assert!(has_keys("ibkr", true, |_| false) && !has_keys("binance", false, |_| false));
        assert_eq!(
            (amount(1520.5), amount(2.5), amount(0.75)),
            (
                "1,520.50".to_owned(),
                "2.5000".to_owned(),
                "0.75000000".to_owned()
            )
        );
        fs::remove_dir_all(&root).unwrap();
    }
}
