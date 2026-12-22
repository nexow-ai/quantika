//! `quantika-cli tickers` and `quantika-cli options`: what a venue trades now, and the options on
//! something, for people, agents and the app.

use quantika_core::Ts;
use quantika_core::num::compact;
use quantika_core::time::{DAY, fmt_date, now, parse_date};
use quantika_data::binance::{self, Market};
use quantika_data::options::{Chain, Contract};
use quantika_data::yahoo::format_price;
use quantika_data::{Ticker, binance_options, deribit, dex, hyperliquid};
use serde_json::{Value, json};

use crate::commands::split_symbol;
use crate::{json_or_text, say};

pub const TICKERS_USAGE: &str = "tickers VENUE [--json]
         All a venue trades, the busiest first: price, change and dollars traded in 24 hours, and
         perpetuals' funding a year and open interest. binance, binance-usdm, hyperliquid,
         deribit, or dex for the pools trending on every chain (dex:solana for one's).";
pub const OPTIONS_USAGE: &str = "options SYMBOL [--expiry YYYY-MM-DD] [--json]
         The options on SYMBOL: each expiry's implied volatility and open interest, or with
         --expiry its contracts. binance:BTCUSDT has Binance's, deribit:BTC-PERPETUAL Deribit's.";

/// Everything `venue` trades, or `dex:solana`'s trending pools.
pub fn tickers(venue: &str) -> Result<Vec<Ticker>, String> {
    if let Some(market) = Market::from_venue(venue) {
        return binance::tickers(market);
    }
    match venue.split_once(':').unwrap_or((venue, "")) {
        (hyperliquid::VENUE, "") => hyperliquid::tickers(),
        (deribit::VENUE, "") => deribit::tickers(),
        (dex::VENUE, "") => {
            let mut all = Vec::new();
            for (chain, _) in dex::CHAINS {
                all.extend(dex::tickers(chain)?);
            }
            Ok(all)
        }
        (dex::VENUE, chain) if dex::CHAINS.iter().any(|c| c.0 == chain) => dex::tickers(chain),
        (dex::VENUE, chain) => {
            let chains = dex::CHAINS.map(|chain| chain.0).join(", ");
            Err(format!("no chain {chain}: there are {chains}"))
        }
        _ => Err(format!("{venue} doesn't list what it trades")),
    }
}

/// The options on what `given` names, a coin of Deribit's or a pair of Binance's by any of their
/// contracts: of `expiry` only, or of all.
pub fn chain(given: &str, expiry: Option<Ts>) -> Result<Chain, String> {
    let (venue, symbol) = split_symbol(given)?;
    let base = symbol.split('-').next().unwrap_or(symbol);
    match Market::from_venue(venue) {
        Some(_) => binance_options::chain(symbol, expiry),
        None if venue == binance_options::VENUE => {
            binance_options::chain(&format!("{base}USDT"), expiry)
        }
        None if venue == deribit::VENUE => deribit::chain(base, expiry),
        None => Err(format!(
            "{given}: options are on Deribit's coins, like deribit:BTC-PERPETUAL, and Binance's \
             pairs, like binance:BTCUSDT"
        )),
    }
}

pub fn run_tickers(args: &[String]) -> Result<(), String> {
    let (as_json, rest) = json_or_text(args);
    let [venue] = &rest[..] else {
        return Err(format!("usage: quantika-cli {TICKERS_USAGE}"));
    };
    let mut tickers = tickers(venue)?;
    tickers.sort_by(|a, b| b.turnover.total_cmp(&a.turnover));
    match as_json {
        true => say(tickers_json(&tickers)),
        false => say(tickers_text(&tickers).trim_end()),
    }
}

fn tickers_json(tickers: &[Ticker]) -> Value {
    (tickers.iter())
        .map(|t| {
            json!({"symbol": t.symbol, "price": t.price, "change": t.change,
                "turnover": t.turnover, "funding": t.funding, "open_interest": t.open_interest,
                "name": t.name})
        })
        .collect()
}

fn tickers_text(tickers: &[Ticker]) -> String {
    let widest = tickers.iter().map(|t| t.symbol.chars().count()).max();
    let width = widest.unwrap_or(0).max(6);
    let mut text = format!(
        "{:<width$} {:>14} {:>9} {:>9} {:>9} {:>9}\n",
        "symbol", "price", "24h", "traded", "funding", "open"
    );
    for t in tickers {
        let line = format!(
            "{:<width$} {:>14} {:>+8.2}% {:>9} {:>9} {:>9} {}",
            t.symbol,
            format_price(t.price, t.decimals()),
            t.change,
            compact(t.turnover),
            t.funding.map_or("".into(), |rate| format!("{rate:+.1}%")),
            t.open_interest.map_or("".into(), compact),
            t.name
        );
        text += line.trim_end();
        text.push('\n');
    }
    text
}

pub fn run_options(args: &[String]) -> Result<(), String> {
    let (as_json, rest) = json_or_text(args);
    let (symbol, expiry) = match &rest[..] {
        [symbol] => (symbol, None),
        [symbol, flag, date] | [flag, date, symbol] if flag == "--expiry" => {
            let day = parse_date(date).ok_or_else(|| format!("{date} isn't a YYYY-MM-DD date"))?;
            (symbol, Some(day))
        }
        _ => return Err(format!("usage: quantika-cli {OPTIONS_USAGE}")),
    };
    let mut chain = chain(symbol, None)?;
    if let Some(day) = expiry {
        // Named by its date, as people do: it's at an hour of it.
        let at = (chain.expiries.iter().copied()).find(|at| fmt_date(*at) == fmt_date(day));
        let at = at.ok_or_else(|| {
            let dates: Vec<_> = chain.expiries.iter().map(|at| fmt_date(*at)).collect();
            format!("nothing expires then: {}", dates.join(", "))
        })?;
        chain = self::chain(symbol, Some(at))?;
    }
    match (as_json, expiry) {
        (true, _) => say(chain_json(symbol, &chain)),
        (false, None) => say(expiries_text(&chain).trim_end()),
        (false, Some(_)) => say(contracts_text(&chain).trim_end()),
    }
}

fn chain_json(symbol: &str, chain: &Chain) -> Value {
    let contracts: Vec<Value> = (chain.contracts.iter())
        .map(|c| {
            let greek = |of: fn(&quantika_data::options::Greeks) -> f64| c.greeks.as_ref().map(of);
            json!({"symbol": c.symbol, "expiry": fmt_date(c.expiry), "strike": c.strike,
                "type": if c.call { "call" } else { "put" }, "bid": c.bid, "ask": c.ask,
                "last": c.last, "mark": c.mark, "iv": c.iv, "volume": c.volume,
                "open_interest": c.open_interest, "underlying": c.underlying,
                "delta": greek(|g| g.delta), "gamma": greek(|g| g.gamma),
                "vega": greek(|g| g.vega), "theta": greek(|g| g.theta)})
        })
        .collect();
    let expiries: Vec<_> = chain.expiries.iter().map(|at| fmt_date(*at)).collect();
    json!({"symbol": symbol, "price": chain.price, "currency": chain.currency,
        "expiries": expiries, "contracts": contracts})
}

fn percent(iv: Option<f64>) -> String {
    iv.map_or("-".into(), |iv| format!("{:.1}%", iv * 100.0))
}

/// A line for each expiry.
fn expiries_text(chain: &Chain) -> String {
    let mut text = format!(
        "{} {}\n{:<10} {:>5} {:>6} {:>6} {:>7} {:>9}\n",
        format_price(chain.price, 2),
        chain.currency,
        "expiry",
        "days",
        "calls",
        "puts",
        "IV",
        "open"
    );
    for &expiry in &chain.expiries {
        let contracts = chain.expiring(expiry);
        let calls = contracts.iter().filter(|c| c.call).count();
        let open: Option<f64> = contracts.iter().map(|c| c.open_interest).sum();
        text += &format!(
            "{:<10} {:>5} {calls:>6} {:>6} {:>7} {:>9}\n",
            fmt_date(expiry),
            (expiry - now()).max(0) / DAY,
            contracts.len() - calls,
            percent(chain.at_the_money(expiry)),
            open.map_or("-".into(), compact),
        );
    }
    text
}

/// A line for each strike, its call on the left and its put on the right.
fn contracts_text(chain: &Chain) -> String {
    let side = |contract: Option<&Contract>| {
        let price = |of: fn(&Contract) -> Option<f64>| {
            contract
                .and_then(of)
                .map_or("-".into(), |x| format_price(x, 2))
        };
        format!(
            "{:>10} {:>10} {:>7} {:>8}",
            price(|c| c.bid),
            price(|c| c.ask),
            percent(contract.and_then(|c| c.iv)),
            contract
                .and_then(|c| c.open_interest)
                .map_or("-".into(), compact)
        )
    };
    let header = format!("{:>10} {:>10} {:>7} {:>8}", "bid", "ask", "IV", "open");
    let mut text = format!(
        "{} {}\n{:^38} {:>10} {:^38}\n{header} {:>10} {header}\n",
        format_price(chain.price, 2),
        chain.currency,
        "calls",
        "",
        "puts",
        "strike"
    );
    for (strike, call, put) in chain.strikes() {
        text += &format!("{} {strike:>10} {}\n", side(call), side(put));
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(line: &str) -> Vec<String> {
        line.split_whitespace().map(str::to_owned).collect()
    }

    #[test]
    fn venues_that_list_nothing_are_refused_unasked() {
        let said = |venue: &str| tickers(venue).unwrap_err();
        assert_eq!(said("alpaca"), "alpaca doesn't list what it trades");
        assert!(said("dex:doge").contains("solana"));
        assert!(run_tickers(&[]).unwrap_err().contains("tickers VENUE"));
    }

    #[test]
    fn options_are_asked_for_by_what_they_are_on() {
        assert!(
            chain("oanda:EUR_USD", None)
                .unwrap_err()
                .contains("deribit:BTC-PERPETUAL")
        );
        assert!(run_options(&[]).unwrap_err().contains("options SYMBOL"));
        let said = run_options(&words("deribit:BTC-PERPETUAL --expiry soon")).unwrap_err();
        assert_eq!(said, "soon isn't a YYYY-MM-DD date");
    }

    #[test]
    fn a_ticker_is_a_line_with_what_it_has() {
        let ticker = Ticker {
            symbol: "hyperliquid:BTC".into(),
            price: 48_925.5,
            change: -1.25,
            turnover: 2.5e9,
            funding: Some(10.95),
            open_interest: Some(1.1e9),
            name: String::new(),
        };
        let pool = Ticker {
            symbol: "dex:solana:3EEz".into(),
            price: 0.0018459,
            name: "SOLC / SOL".into(),
            ..Ticker::default()
        };
        let text = tickers_text(&[ticker.clone(), pool]);
        let lines: Vec<Vec<&str>> = text
            .lines()
            .map(|l| l.split_whitespace().collect())
            .collect();
        assert_eq!(
            lines[1],
            [
                "hyperliquid:BTC",
                "48,925.50",
                "-1.25%",
                "2.5B",
                "+10.9%",
                "1.1B"
            ]
        );
        assert_eq!(
            lines[2][1..],
            ["0.001846", "+0.00%", "0", "SOLC", "/", "SOL"]
        );
        assert_eq!(tickers_json(&[ticker])[0]["funding"], 10.95);
    }

    #[test]
    fn a_chain_is_a_line_an_expiry_or_a_strike() {
        let expiry = now() + 10 * DAY + DAY / 2;
        let contract = |strike: f64, call: bool, iv: f64| Contract {
            symbol: format!("deribit:{strike}{call}"),
            expiry,
            strike,
            call,
            bid: Some(1.5),
            ask: None,
            last: None,
            mark: Some(2.0),
            iv: Some(iv),
            volume: None,
            open_interest: Some(1000.0),
            underlying: 100.0,
            greeks: None,
        };
        let contracts = vec![
            contract(90.0, true, 0.7),
            contract(101.0, true, 0.5),
            contract(101.0, false, 0.6),
        ];
        let chain = Chain::new(100.0, "USD", contracts);
        let text = expiries_text(&chain);
        let line: Vec<&str> = text.lines().last().unwrap().split_whitespace().collect();
        assert_eq!(line[1..], ["10", "2", "1", "55.0%", "3.0K"], "{text}");
        let text = contracts_text(&chain);
        let line =
            |n: usize| -> Vec<&str> { text.lines().nth(n).unwrap().split_whitespace().collect() };
        assert_eq!(
            line(3),
            ["1.50", "-", "70.0%", "1.0K", "90", "-", "-", "-", "-"]
        );
        assert_eq!(line(4)[4..], ["101", "1.50", "-", "60.0%", "1.0K"]);
        let json = chain_json("deribit:BTC-PERPETUAL", &chain);
        assert_eq!(json["contracts"][2]["type"], "put");
        assert_eq!(json["contracts"][0]["delta"], Value::Null);
        assert_eq!(json["expiries"][0], fmt_date(expiry));
    }
}
