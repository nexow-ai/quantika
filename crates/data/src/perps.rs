//! Perpetuals as their venues have them, with no key: the price each is marked at, how much of
//! one a unit of margin holds, and the funding that keeps it near its coin, which those who hold
//! it pay each other. Binance's, Hyperliquid's and Deribit's.

use quantika_core::Ts;
use quantika_core::time::{DAY, now};
use serde_json::{Value, json};

use crate::binance::Market::UsdM;
use crate::{binance, deribit, hyperliquid, rows};

const MS: Ts = 1_000_000;

/// Binance's says how much each account can borrow only to that account: what a new one can.
const BINANCE_LEVERAGE: f64 = 20.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Perpetual {
    pub name: String,
    /// What it's quoted and paid in here. Deribit pays bitcoin's and ether's in the coin, which
    /// is counted in dollars.
    pub currency: String,
    pub leverage: f64,
    /// What its venue marks it at.
    pub price: f64,
    /// What its longs last paid its shorts, a part of its value, or were paid under 0.
    pub funding: f64,
    /// How many hours that's for.
    pub every: f64,
}

/// A number, or one sent as a string.
fn number(value: &Value) -> Option<f64> {
    value.as_f64().or_else(|| value.as_str()?.parse().ok())
}

/// The perpetual `symbol` of `venue`, as it is now.
pub fn find(venue: &str, symbol: &str) -> Result<Perpetual, String> {
    let none = || format!("{venue} has no perpetual {symbol} that trades now");
    match venue {
        hyperliquid::VENUE => {
            let json = states(symbol)?;
            parse_hyperliquid(&json, symbol).ok_or_else(none)?
        }
        deribit::VENUE => {
            let terms = deribit::get(&format!("get_instrument?instrument_name={symbol}"))?;
            let now = deribit::get(&format!("ticker?instrument_name={symbol}"))?;
            parse_deribit(&terms, &now).ok_or_else(none)
        }
        _ => {
            let rest = UsdM.rest(false);
            let all = binance::get(&format!("{rest}/exchangeInfo"))?;
            let now = binance::get(&format!("{rest}/premiumIndex?symbol={symbol}"))?;
            // Those that aren't funded every 8 hours.
            let hours = binance::get(&format!("{rest}/fundingInfo"))?;
            parse_binance(&all, &now, &hours, symbol).ok_or_else(none)
        }
    }
}

fn parse_binance(all: &Value, now: &Value, hours: &Value, symbol: &str) -> Option<Perpetual> {
    let named = |rows: &'_ [Value]| rows.iter().find(|row| row["symbol"] == symbol).cloned();
    let terms = named(rows(&all["symbols"]))?;
    // Bitcoin's in March has a day that it ends, and one that's leaving only closes.
    let trades = terms["status"] == "TRADING";
    let lasts = (terms["contractType"].as_str()).is_some_and(|kind| kind.ends_with("PERPETUAL"));
    let every = named(rows(hours)).and_then(|row| number(&row["fundingIntervalHours"]));
    (trades && lasts).then_some(Perpetual {
        name: format!("{} perpetual", terms["baseAsset"].as_str()?),
        currency: terms["quoteAsset"].as_str()?.to_owned(),
        leverage: BINANCE_LEVERAGE,
        price: number(&now["markPrice"])?,
        funding: number(&now["lastFundingRate"]).unwrap_or(0.0),
        every: every.unwrap_or(8.0),
    })
}

/// Hyperliquid's perpetuals with their states, or those that `coin` was deployed with: `xyz:TSLA`.
fn states(coin: &str) -> Result<Value, String> {
    let dex = coin.split_once(':').map_or("", |(dex, _)| dex);
    hyperliquid::info(false, &json!({"type": "metaAndAssetCtxs", "dex": dex}))
}

/// `coin` in an answer of [`states`]: an error if it's paid in a coin that isn't USDC.
fn parse_hyperliquid(json: &Value, coin: &str) -> Option<Result<Perpetual, String>> {
    let coins = rows(&json[0]["universe"]);
    let at = coins.iter().position(|one| one["name"] == coin)?;
    if coins[at]["isDelisted"] == true {
        return None;
    }
    if json[0]["collateralToken"].as_u64().unwrap_or(0) != 0 {
        return Some(Err(format!(
            "{coin} is paid in a coin that an account can't hold"
        )));
    }
    let now = &json[1][at];
    Some(Ok(Perpetual {
        name: format!("{} perpetual", coin.split(':').next_back()?),
        currency: "USDC".to_owned(),
        leverage: number(&coins[at]["maxLeverage"])?,
        price: number(&now["markPx"])?,
        funding: number(&now["funding"]).unwrap_or(0.0),
        every: 1.0,
    }))
}

fn parse_deribit(terms: &Value, now: &Value) -> Option<Perpetual> {
    let lasts = terms["settlement_period"] == "perpetual" && terms["is_active"] == true;
    lasts.then_some(Perpetual {
        name: format!("{} perpetual", terms["base_currency"].as_str()?),
        currency: terms["counter_currency"].as_str()?.to_owned(),
        leverage: number(&terms["max_leverage"])?,
        price: number(&now["mark_price"])?,
        funding: number(&now["funding_8h"]).unwrap_or(0.0),
        every: 8.0,
    })
}

/// What `venue` marks its `symbols` at now, of those that trade.
pub fn marks(venue: &str, symbols: &[&str]) -> Result<Vec<(String, f64)>, String> {
    match venue {
        hyperliquid::VENUE => {
            let mut found = Vec::new();
            let dex = |coin: &str| coin.split_once(':').map(|(dex, _)| dex.to_owned());
            let mut dexes: Vec<&&str> = symbols.iter().collect();
            dexes.sort_by_key(|coin| dex(coin));
            dexes.dedup_by_key(|coin| dex(coin));
            for one in dexes {
                let json = states(one)?;
                let mine = symbols.iter().filter(|coin| dex(coin) == dex(one));
                found.extend(mine.filter_map(|coin| {
                    let perp = parse_hyperliquid(&json, coin)?.ok()?;
                    Some(((*coin).to_owned(), perp.price))
                }));
            }
            Ok(found)
        }
        // ponytail: one request each. Its summaries have all of a currency's, a thousand rows.
        deribit::VENUE => (symbols.iter())
            .map(|symbol| {
                let now = deribit::get(&format!("ticker?instrument_name={symbol}"))?;
                let price = number(&now["mark_price"]).filter(|_| now["state"] == "open");
                Ok(price.map(|price| ((*symbol).to_owned(), price)))
            })
            .filter_map(Result::transpose)
            .collect(),
        _ => {
            let one = match symbols {
                [symbol] => format!("?symbol={symbol}"),
                _ => String::new(),
            };
            let json = binance::get(&format!("{}/premiumIndex{one}", UsdM.rest(false)))?;
            let all = json.as_array().cloned().unwrap_or_else(|| vec![json]);
            let mark = |row: &Value| {
                let symbol = row["symbol"].as_str()?;
                let price = number(&row["markPrice"]).filter(|price| *price > 0.0)?;
                (symbols.contains(&symbol)).then(|| (symbol.to_owned(), price))
            };
            Ok(all.iter().filter_map(mark).collect())
        }
    }
}

/// What the longs of `symbol` paid its shorts since `from`, each time: a part of its value, below
/// 0 when the shorts paid.
pub fn funding(venue: &str, symbol: &str, from: Ts) -> Result<Vec<(Ts, f64)>, String> {
    let now = now();
    let mut all: Vec<(Ts, f64)> = Vec::new();
    let mut since = from;
    // No answer has more than 20 days of those paid every hour.
    while since < now {
        let until = (since + 20 * DAY).min(now);
        let (from, to) = (since / MS, until / MS);
        let (json, time, rate) = match venue {
            hyperliquid::VENUE => {
                let asked = json!({"type": "fundingHistory", "coin": symbol, "startTime": from,
                    "endTime": to});
                let json = hyperliquid::info(false, &asked)?;
                (json, "time", "fundingRate")
            }
            deribit::VENUE => {
                let json = deribit::get(&format!(
                    "get_funding_rate_history?instrument_name={symbol}&start_timestamp={from}\
                     &end_timestamp={to}"
                ))?;
                (json, "timestamp", "interest_1h")
            }
            _ => {
                let json = binance::get(&format!(
                    "{}/fundingRate?symbol={symbol}&startTime={from}&endTime={to}&limit=1000",
                    UsdM.rest(false)
                ))?;
                (json, "fundingTime", "fundingRate")
            }
        };
        let paid = |row: &Value| Some((row[time].as_i64()? * MS, number(&row[rate])?));
        all.extend(rows(&json).iter().filter_map(paid));
        since = until;
    }
    all.sort_by_key(|(ts, _)| *ts);
    all.dedup_by_key(|(ts, _)| *ts);
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Answers as the venues sent them on 26 December 2026, cut to the fields read.

    #[test]
    fn a_perpetual_is_what_its_venue_says_and_only_one_that_trades() {
        let kind = |symbol: &str, kind: &str, status: &str| {
            json!({"symbol": symbol, "contractType": kind, "status": status,
                "baseAsset": "BTC", "quoteAsset": "USDT"})
        };
        let all = json!({"symbols": [kind("BTCUSDT", "PERPETUAL", "TRADING"),
            kind("TSLAUSDT", "TRADIFI_PERPETUAL", "TRADING"),
            kind("BTCUSDT_270326", "CURRENT_QUARTER", "TRADING"),
            kind("OLDUSDT", "PERPETUAL", "SETTLING")]});
        let now = json!({"markPrice": "49412.70000000", "lastFundingRate": "0.00001462"});
        let hours = json!([{"symbol": "TSLAUSDT", "fundingIntervalHours": 4}]);
        let find = |symbol: &str| parse_binance(&all, &now, &hours, symbol);
        let btc = find("BTCUSDT").unwrap();
        assert_eq!(
            (btc.price, btc.funding, btc.every),
            (49_412.7, 0.00001462, 8.0)
        );
        assert_eq!((btc.currency.as_str(), btc.leverage), ("USDT", 20.0));
        assert_eq!(find("TSLAUSDT").unwrap().every, 4.0);
        assert_eq!((find("BTCUSDT_270326"), find("OLDUSDT")), (None, None));

        let states = |token: u32| {
            json!([{"collateralToken": token, "universe": [
                {"name": "BTC", "maxLeverage": 40}, {"name": "OLD", "maxLeverage": 3,
                "isDelisted": true}, {"name": "xyz:TSLA", "maxLeverage": 20}]},
                [{"funding": "-0.0000056432", "markPx": "49406.2"}, {"markPx": "1"},
                {"funding": "0.0", "markPx": "480.5"}]])
        };
        let find = |token, coin: &str| parse_hyperliquid(&states(token), coin);
        let tesla = find(0, "xyz:TSLA").unwrap().unwrap();
        assert_eq!(
            (tesla.name.as_str(), tesla.price),
            ("TSLA perpetual", 480.5)
        );
        assert_eq!(find(0, "BTC").unwrap().unwrap().funding, -0.0000056432);
        assert_eq!((find(0, "OLD"), find(0, "NEW")), (None, None));
        assert!(find(360, "BTC").unwrap().is_err(), "another coin's");

        let terms = json!({"settlement_period": "perpetual", "is_active": true,
            "base_currency": "BTC", "counter_currency": "USD", "max_leverage": 50});
        let now = json!({"mark_price": 49404.18, "funding_8h": 6.937e-5});
        let btc = parse_deribit(&terms, &now).unwrap();
        assert_eq!((btc.currency.as_str(), btc.price), ("USD", 49_404.18));
        let march = json!({"settlement_period": "month", "is_active": true});
        assert_eq!(parse_deribit(&march, &now), None);
    }
}
