//! Binance's options, by REST: chains with what each is worth, its implied volatility and its
//! greeks, and bars. Prices only, with no key: orders don't go there.

use std::collections::HashMap;

use quantika_core::time::{DAY, civil_from_days, now};
use quantika_core::{AssetClass, Instrument, InstrumentId, Interval, Price, Qty, Ts};
use serde_json::Value;

use crate::options::{Chain, Contract, Greeks, Listed, eight_utc};
use crate::{History, binance, rows};

pub const VENUE: &str = "binance-options";
const REST: &str = "https://eapi.binance.com/eapi/v1";

fn number(value: &Value) -> Option<f64> {
    value.as_str()?.parse().ok()
}

/// A price where 0 says there's none.
fn some(value: &Value) -> Option<f64> {
    number(value).filter(|&price| price > 0.0)
}

/// `symbol`'s finished `interval` bars from `from` to `to`: what Binance has of a contract's life.
pub fn history(symbol: &str, interval: Interval, from: Ts, to: Ts) -> Result<History, String> {
    let (_, _, call) =
        parse_name(symbol).ok_or_else(|| format!("Binance has no option {symbol}"))?;
    let bars = binance::klines(REST, symbol, interval, from, to)?;
    let coin = symbol.split('-').next().unwrap_or(symbol);
    Ok(History {
        instrument: Instrument {
            id: InstrumentId(0),
            symbol: symbol.to_owned(),
            venue: VENUE.to_owned(),
            asset_class: AssetClass::Other,
            currency: "USDT".into(),
            tick: Price::from_f64(0.001),
            lot: Qty::from_f64(0.01),
            multiplier: 1,
            name: format!("{coin} {} {symbol}", if call { "call" } else { "put" }),
        },
        bars,
    })
}

/// A contract's expiry, strike and whether it's a call, by its name: `BTC-261225-85000-C`.
fn parse_name(name: &str) -> Option<(Ts, f64, bool)> {
    let [_, date, strike, kind] = name.split('-').collect::<Vec<_>>()[..] else {
        return None;
    };
    Some((parse_date(date)?, strike.parse().ok()?, kind == "C"))
}

/// An expiry as contracts are named after it: `261225`.
pub(crate) fn parse_date(date: &str) -> Option<Ts> {
    let digits = |range: std::ops::Range<usize>| date.get(range)?.parse::<u32>().ok();
    let (year, month, day) = (digits(0..2)?, digits(2..4)?, digits(4..6)?);
    Some(eight_utc(2000 + i64::from(year), month, day))
}

/// What the options `symbols` are marked at, of those that trade.
pub fn marks(symbols: &[&str]) -> Result<Vec<(String, f64)>, String> {
    let one = match symbols {
        [symbol] => format!("?symbol={symbol}"),
        _ => String::new(),
    };
    let json = binance::get(&format!("{REST}/mark{one}"))?;
    let mark = |row: &Value| {
        let symbol = row["symbol"].as_str()?;
        let price = some(&row["markPrice"])?;
        (symbols.contains(&symbol)).then(|| (symbol.to_owned(), price))
    };
    Ok(rows(&json).iter().filter_map(mark).collect())
}

/// The option `symbol`, if it trades.
pub fn find(symbol: &str) -> Result<Option<Listed>, String> {
    let info = binance::get(&format!("{REST}/exchangeInfo"))?;
    let all = rows(&info["optionSymbols"]).iter();
    let mut found = all.filter(|one| one["symbol"] == symbol && one["status"] == "TRADING");
    let Some(terms) = found.next() else {
        return Ok(None);
    };
    let price = marks(&[symbol])?.pop();
    let pair = terms["underlying"].as_str().unwrap_or_default();
    Ok(price.map(|(_, price)| Listed {
        underlying: format!("{}:{pair}", binance::Market::UsdM.venue()),
        currency: terms["quoteAsset"].as_str().unwrap_or("USDT").to_owned(),
        size: terms["unit"].as_f64().unwrap_or(1.0),
        price,
    }))
}

/// What the coin of `symbol` was at as it expired, once Binance says so.
pub fn delivered(symbol: &str) -> Result<Option<f64>, String> {
    let (expiry, ..) =
        parse_name(symbol).ok_or_else(|| format!("Binance has no option {symbol}"))?;
    let coin = symbol.split('-').next().unwrap_or(symbol);
    let json = binance::get(&format!("{REST}/exerciseHistory?{}", ended(coin, expiry)))?;
    Ok(delivery(&json, expiry))
}

/// Asks for one of the options on `coin` that ended at `expiry`: all of a day's are at one price.
/// It's asked for the day until the next ones end, as Binance finds none in the moment itself.
fn ended(coin: &str, expiry: Ts) -> String {
    let (from, to) = (expiry / 1_000_000, (expiry + DAY) / 1_000_000 - 1);
    format!("underlying={coin}USDT&startTime={from}&endTime={to}&limit=1")
}

fn delivery(json: &Value, expiry: Ts) -> Option<f64> {
    let mut found = rows(json).iter();
    let row = found.find(|row| row["expiryDate"] == expiry / 1_000_000)?;
    number(&row["realStrikePrice"])
}

/// The options on `underlying`, `BTCUSDT`, of every expiry, or of `expiry` with what's open of
/// each, which is asked for an expiry at a time.
pub fn chain(underlying: &str, expiry: Option<Ts>) -> Result<Chain, String> {
    let index = binance::get(&format!("{REST}/index?underlying={underlying}"))?;
    let price = number(&index["indexPrice"])
        .ok_or_else(|| format!("Binance has no options on {underlying}"))?;
    let coin = underlying.strip_suffix("USDT").unwrap_or(underlying);
    let marks = binance::get(&format!("{REST}/mark"))?;
    let tickers = binance::get(&format!("{REST}/ticker"))?;
    let mut chain = parse_chain(&marks, &tickers, coin, price).only(expiry);
    if let Some(expiry) = expiry {
        let (year, month, day) = civil_from_days(expiry / DAY);
        let open = binance::get(&format!(
            "{REST}/openInterest?underlyingAsset={coin}&expiration={:02}{month:02}{day:02}",
            year % 100
        ));
        // The rest is worth showing without it.
        open_interest(&mut chain, &open.unwrap_or_default());
    }
    Ok(chain)
}

fn parse_chain(marks: &Value, tickers: &Value, coin: &str, price: f64) -> Chain {
    let traded: HashMap<&str, &Value> = (rows(tickers).iter())
        .filter_map(|row| Some((row["symbol"].as_str()?, row)))
        .collect();
    let contracts = rows(marks).iter().filter_map(|mark| {
        let name = mark["symbol"].as_str()?;
        if name.split('-').next() != Some(coin) {
            return None;
        }
        let (expiry, strike, call) = parse_name(name)?;
        let traded = traded.get(name).copied().unwrap_or(&Value::Null);
        let greek = |field: &str| number(&mark[field]);
        Some(Contract {
            symbol: format!("{VENUE}:{name}"),
            expiry,
            strike,
            call,
            bid: some(&traded["bidPrice"]),
            ask: some(&traded["askPrice"]),
            last: some(&traded["lastPrice"]),
            mark: number(&mark["markPrice"]),
            iv: some(&mark["markIV"]),
            volume: number(&traded["volume"]),
            open_interest: None,
            underlying: price,
            greeks: greek("delta")
                .zip(greek("gamma"))
                .zip(greek("vega").zip(greek("theta")))
                .map(|((delta, gamma), (vega, theta))| Greeks {
                    delta,
                    gamma,
                    vega,
                    theta,
                }),
        })
    });
    Chain::new(price, "USDT", contracts.filter(alive).collect())
}

/// Whether it's still to expire: Binance goes on listing one for a while after.
fn alive(contract: &Contract) -> bool {
    contract.expiry > now()
}

/// Puts what's open of each contract in `chain`.
fn open_interest(chain: &mut Chain, json: &Value) {
    for row in rows(json) {
        let symbol = format!("{VENUE}:{}", row["symbol"].as_str().unwrap_or_default());
        if let Some(contract) = chain.contracts.iter_mut().find(|c| c.symbol == symbol) {
            contract.open_interest = number(&row["sumOpenInterest"]);
        }
    }
}

#[cfg(test)]
mod tests {
    use quantika_core::time::{HOUR, parse_date};
    use serde_json::json;

    use super::*;

    #[test]
    fn a_contract_s_name_says_what_it_is() {
        let expiry = parse_date("2026-12-25").unwrap() + 8 * HOUR;
        assert_eq!(
            parse_name("BTC-261225-85000-C"),
            Some((expiry, 85_000.0, true))
        );
        assert_eq!(parse_name("XRP-261225-1.25-P"), Some((expiry, 1.25, false)));
        assert_eq!(parse_name("BTCUSDT"), None);
    }

    #[test]
    fn an_option_ends_at_what_binance_says_of_its_day() {
        let (expiry, ..) = parse_name("BTC-261226-49000-C").unwrap();
        // It answers this with none: `startTime=1798271999999&endTime=1798272000001`.
        assert_eq!(
            ended("BTC", expiry),
            "underlying=BTCUSDT&startTime=1798272000000&endTime=1798358399999&limit=1"
        );
        let json = json!([{"symbol": "BTC-261226-50000-P", "strikePrice": "50000",
            "realStrikePrice": "49082.135", "expiryDate": 1_798_272_000_000_i64,
            "strikeResult": "REALISTIC_VALUE_STRICKEN"}]);
        assert_eq!(delivery(&json, expiry), Some(49_082.135));
        assert_eq!(delivery(&json, expiry - DAY), None);
        assert_eq!(delivery(&json!([]), expiry), None);
    }

    #[test]
    fn a_chain_is_what_each_is_worth_with_what_traded() {
        // As Binance sent them, but for the year: these never expire.
        let marks = json!([
            {"symbol": "BTC-991225-85000-C", "markPrice": "0.002", "bidIV": "-1.0",
                "markIV": "1.463", "delta": "0.00000179", "theta": "-0.01094322", "gamma": "0.0",
                "vega": "0.00034117"},
            {"symbol": "ETH-991225-3000-C", "markPrice": "1.0", "markIV": "0.5"},
            {"symbol": "BTC-201225-85000-C", "markPrice": "1.0", "markIV": "0.5"}
        ]);
        let tickers = json!([{"symbol": "BTC-991225-85000-C", "lastPrice": "10",
            "bidPrice": "0", "askPrice": "10", "volume": "0.41"}]);
        let mut chain = parse_chain(&marks, &tickers, "BTC", 48_743.35);
        let [call] = &chain.contracts[..] else {
            panic!("bitcoin's, and not expired: {chain:?}")
        };
        assert_eq!(
            (call.bid, call.ask, call.last),
            (None, Some(10.0), Some(10.0))
        );
        assert_eq!((call.iv, call.volume), (Some(1.463), Some(0.41)));
        assert_eq!(call.greeks.unwrap().theta, -0.01094322);
        let open = json!([{"symbol": "BTC-991225-85000-C", "sumOpenInterest": "418.09"},
            {"symbol": "BTC-991225-1-P", "sumOpenInterest": "1"}]);
        open_interest(&mut chain, &open);
        assert_eq!(chain.contracts[0].open_interest, Some(418.09));
    }
}
