//! Deribit: its perpetuals and futures, its options, and its volatility indices, DVOL, by REST.
//! Prices only, with no key: orders don't go there.

use quantika_core::time::{DAY, fmt_date, now};
use quantika_core::{AssetClass, Bar, Instrument, InstrumentId, Interval, Price, Qty, Ts};
use serde_json::Value;

use crate::options::{Chain, Contract, Listed, eight_utc};
use crate::{History, Ticker, made_of, rows, yearly};

pub const VENUE: &str = "deribit";
const MS: Ts = 1_000_000;
/// How a volatility index is asked for here: `BTC-DVOL`.
const DVOL: &str = "-DVOL";
/// The most bars an answer brings.
const PAGE: usize = 5000;

pub(crate) fn get(path: &str) -> Result<Value, String> {
    let url = format!("https://www.deribit.com/api/v2/public/{path}");
    let json = crate::get(&url, "Deribit")?;
    match json["error"]["message"].as_str() {
        // "Invalid params", and in its data which, and why: "instrument_name: not found".
        Some(message) => {
            let data = |field: &str| json["error"]["data"][field].as_str().unwrap_or("");
            let (which, why) = (data("param"), data("reason"));
            Err(format!("Deribit: {message} {which}: {why}"))
        }
        None => Ok(json["result"].clone()),
    }
}

// --- Instruments and history ---

/// `name`'s finished `interval` bars from `from` to `to`: a contract's, or with `BTC-DVOL` those
/// of its options' volatility.
pub fn history(name: &str, interval: Interval, from: Ts, to: Ts) -> Result<History, String> {
    let from = from.max(0);
    if let Some(coin) = name.strip_suffix(DVOL) {
        return volatility(coin, interval, from, to);
    }
    let resolution = match interval {
        Interval::M1 => "1",
        Interval::M5 => "5",
        Interval::M15 => "15",
        Interval::M30 => "30",
        Interval::H1 => "60",
        Interval::D1 => "1D",
        Interval::W1 => {
            return made_of(interval, from, |from| history(name, Interval::D1, from, to));
        }
    };
    let instrument = parse_instrument(
        &get(&format!("get_instrument?instrument_name={name}"))?,
        name,
    )?;
    let mut pages = Vec::new();
    let mut until = to.min(now());
    // An answer has the last of what was asked for: the pages go back from now.
    while until > from {
        let page = parse_chart(&get(&format!(
            "get_tradingview_chart_data?instrument_name={name}&resolution={resolution}\
             &start_timestamp={}&end_timestamp={}",
            from / MS,
            until / MS
        ))?);
        let Some(first) = page.first() else { break };
        until = first.ts - MS;
        let full = page.len() >= PAGE;
        pages.push(page);
        if !full {
            break;
        }
    }
    let bars = pages.into_iter().rev().flatten();
    Ok(History {
        instrument,
        bars: finished(bars, interval, to),
    })
}

/// Those of `bars` that ended, and before `to`.
fn finished(bars: impl Iterator<Item = Bar>, interval: Interval, to: Ts) -> Vec<Bar> {
    let now = now();
    bars.filter(|bar| bar.ts < to && bar.ts + interval.nanos() <= now)
        .collect()
}

/// ponytail: a contract settled in its coin is taken as one settled in dollars, so a backtest's
/// profits on it are a little off when the coin moves far.
fn parse_instrument(json: &Value, name: &str) -> Result<Instrument, String> {
    let text = |field: &str| json[field].as_str().unwrap_or("?");
    let (Some(tick), Some(least)) = (
        json["tick_size"].as_f64(),
        json["min_trade_amount"].as_f64(),
    ) else {
        return Err(format!("Deribit has no {name}"));
    };
    // The least trade of a contract settled in its coin is in dollars.
    let in_dollars = text("instrument_type") == "reversed" && text("kind") == "future";
    let (base, quote) = (text("base_currency"), text("quote_currency"));
    let (asset_class, what) = match (text("kind"), text("settlement_period")) {
        ("option", _) => (AssetClass::Other, "option"),
        (_, "perpetual") => (AssetClass::Future, "perpetual"),
        _ => (AssetClass::Future, "future"),
    };
    Ok(Instrument {
        id: InstrumentId(0),
        symbol: name.to_owned(),
        venue: VENUE.to_owned(),
        asset_class,
        currency: quote.to_owned(),
        tick: Price::from_f64(tick),
        lot: Qty::from_f64(if in_dollars { 0.0001 } else { least }),
        multiplier: 1,
        name: match what {
            "option" => format!("{name} option"),
            what => format!("{base}/{quote} {what}"),
        },
    })
}

/// The bars of a chart's answer: a list of each of its columns.
fn parse_chart(json: &Value) -> Vec<Bar> {
    let column = |name: &str| rows(&json[name]);
    let (opens, highs) = (column("open"), column("high"));
    let (lows, closes, volumes) = (column("low"), column("close"), column("volume"));
    (column("ticks").iter().enumerate())
        .filter_map(|(i, ts)| {
            let at = |values: &[Value]| values.get(i)?.as_f64();
            Some(Bar {
                ts: ts.as_i64()? * MS,
                open: Price::from_f64(at(opens)?),
                high: Price::from_f64(at(highs)?),
                low: Price::from_f64(at(lows)?),
                close: Price::from_f64(at(closes)?),
                volume: Qty::from_f64(at(volumes)?),
            })
        })
        .collect()
}

/// `coin`'s DVOL: what its options say its price will move in a year, in percent.
fn volatility(coin: &str, interval: Interval, from: Ts, to: Ts) -> Result<History, String> {
    let resolution = match interval {
        Interval::M1 => "60",
        Interval::H1 => "3600",
        Interval::D1 => "1D",
        _ => {
            let part = match interval {
                Interval::W1 => Interval::D1,
                _ => Interval::M1,
            };
            return made_of(interval, from, |from| volatility(coin, part, from, to));
        }
    };
    let mut pages = Vec::new();
    let mut until = to.min(now()) / MS;
    while until > from / MS {
        let json = get(&format!(
            "get_volatility_index_data?currency={coin}&resolution={resolution}\
             &start_timestamp={}&end_timestamp={until}",
            from / MS
        ))?;
        pages.push(parse_volatility(&json));
        // Where the bars before these end, if there are any.
        match json["continuation"].as_i64() {
            Some(before) if before < until => until = before,
            _ => break,
        }
    }
    let instrument = Instrument {
        id: InstrumentId(0),
        symbol: format!("{coin}{DVOL}"),
        venue: VENUE.to_owned(),
        asset_class: AssetClass::Index,
        currency: "USD".into(),
        tick: Price::from_f64(0.01),
        lot: Qty::from_f64(1.0),
        multiplier: 1,
        name: format!("Deribit {coin} volatility index"),
    };
    let bars = pages.into_iter().rev().flatten();
    Ok(History {
        instrument,
        bars: finished(bars, interval, to),
    })
}

/// `[ms, open, high, low, close]` each, the oldest first.
fn parse_volatility(json: &Value) -> Vec<Bar> {
    (rows(&json["data"]).iter())
        .filter_map(|row| {
            let price = |i: usize| row[i].as_f64().map(Price::from_f64);
            Some(Bar {
                ts: row[0].as_i64()? * MS,
                open: price(1)?,
                high: price(2)?,
                low: price(3)?,
                close: price(4)?,
                volume: Qty::from_f64(0.0),
            })
        })
        .collect()
}

// --- Everything it trades ---

/// What Deribit lists its contracts by: those settled in bitcoin, in ether and in USDC.
const SETTLED_IN: [&str; 3] = ["BTC", "ETH", "USDC"];

/// The last 24 hours of `kind`, `future` or `option`, settled in `currency`.
fn summary(currency: &str, kind: &str) -> Result<Value, String> {
    get(&format!(
        "get_book_summary_by_currency?currency={currency}&kind={kind}"
    ))
}

/// The coins whose options have a volatility index.
const VOLATILITIES: [&str; 2] = ["BTC", "ETH"];

/// Every perpetual, future and volatility index.
pub fn tickers() -> Result<Vec<Ticker>, String> {
    let mut all = Vec::new();
    for currency in SETTLED_IN {
        all.extend(parse_tickers(&summary(currency, "future")?));
    }
    let now = now() / MS;
    // Without them when Deribit has them switched off, as it does now and then: the futures stay.
    for coin in VOLATILITIES {
        let json = get(&format!(
            "get_volatility_index_data?currency={coin}&resolution=3600\
             &start_timestamp={}&end_timestamp={now}",
            now - DAY / MS
        ));
        all.extend(json.ok().and_then(|json| volatility_ticker(coin, &json)));
    }
    Ok(all)
}

/// `coin`'s volatility index now, from its last day of hours.
fn volatility_ticker(coin: &str, json: &Value) -> Option<Ticker> {
    let hours = rows(&json["data"]);
    let (first, last) = (hours.first()?[1].as_f64()?, hours.last()?[4].as_f64()?);
    Some(Ticker {
        symbol: format!("{VENUE}:{coin}{DVOL}"),
        price: last,
        change: (last / first - 1.0) * 100.0,
        ..Ticker::default()
    })
}

fn parse_tickers(json: &Value) -> Vec<Ticker> {
    (rows(json).iter())
        .filter_map(|row| {
            let price = row["mark_price"].as_f64()?;
            // What's open is in dollars already where the contract is, and in the coin elsewhere.
            let unit = if row["quote_currency"] == "USD" {
                1.0
            } else {
                price
            };
            Some(Ticker {
                symbol: format!("{VENUE}:{}", row["instrument_name"].as_str()?),
                price,
                // None if it hasn't traded, which is no change.
                change: row["price_change"].as_f64().unwrap_or(0.0),
                turnover: row["volume_usd"].as_f64()?,
                funding: row["funding_8h"].as_f64().map(|rate| yearly(rate, 8.0)),
                open_interest: row["open_interest"].as_f64().map(|open| open * unit),
                name: String::new(),
            })
        })
        .collect()
}

// --- Options ---

/// The last 24 hours of the contract `symbol`, with what it's marked at. Its `ticker` says that too,
/// but only to a few a second.
pub(crate) fn now_of(symbol: &str) -> Result<Value, String> {
    let json = get(&format!(
        "get_book_summary_by_instrument?instrument_name={symbol}"
    ))?;
    Ok(json[0].clone())
}

/// What each of `symbols`, perpetuals or options, is marked at now, of those that trade.
///
/// ponytail: one request each. Its other summaries have all of a currency's, a thousand rows.
pub fn marks(symbols: &[&str]) -> Result<Vec<(String, f64)>, String> {
    let (mut found, mut error) = (Vec::new(), None);
    for symbol in symbols {
        match now_of(symbol) {
            Ok(now) => found.extend(mark(&now).map(|price| ((*symbol).to_owned(), price))),
            Err(why) => error = Some(why),
        }
    }
    match error {
        // One that's over is an error, and no reason to say nothing of the others.
        Some(why) if found.is_empty() => Err(why),
        _ => Ok(found),
    }
}

/// What a contract is marked at, by [`now_of`] it: bitcoin's and ether's options in dollars,
/// though they're paid for in the coin.
fn mark(now: &Value) -> Option<f64> {
    let price = now["mark_price"].as_f64()?;
    let price = match now["quote_currency"] == now["base_currency"] {
        true => price * now["underlying_price"].as_f64()?,
        false => price,
    };
    (price > 0.0).then_some(price)
}

/// The option `symbol`, if it trades.
pub fn option(symbol: &str) -> Result<Option<Listed>, String> {
    let terms = get(&format!("get_instrument?instrument_name={symbol}"))?;
    let price = marks(&[symbol])?.pop();
    let coin = symbol.split('-').next().unwrap_or(symbol);
    let listed = |(_, price)| {
        Some(Listed {
            underlying: format!("{VENUE}:{coin}-PERPETUAL"),
            currency: terms["counter_currency"].as_str()?.to_owned(),
            size: terms["contract_size"].as_f64()?,
            price,
        })
    };
    Ok(price.and_then(listed))
}

/// What the coin of the option `symbol` was at as it expired, once Deribit says so.
///
/// By the coin's prices of each day, as the option itself is forgotten two days later.
pub fn delivered(symbol: &str) -> Result<Option<f64>, String> {
    let ended = |date| Some((symbol.split('-').next()?, parse_date(date)?));
    let (root, end) = (symbol.split('-').nth(1).and_then(ended))
        .ok_or_else(|| format!("Deribit has no option {symbol}"))?;
    // There's one a day, the newest first: some around it, should a day lack.
    let first = ((now() - end) / DAY - 10).max(0);
    let days = get(&format!(
        "get_delivery_prices?index_name={}&offset={first}&count=20",
        index(root)
    ))?;
    Ok(delivery(&days["data"], end))
}

/// The index that options on `root` are settled by: `btc_usd` for `BTC`.
fn index(root: &str) -> String {
    let root = root.to_lowercase();
    match root.contains('_') {
        true => root,
        false => root + "_usd",
    }
}

fn delivery(days: &Value, end: Ts) -> Option<f64> {
    let day = fmt_date(end);
    let row = rows(days).iter().find(|row| row["date"] == day.as_str())?;
    row["delivery_price"].as_f64()
}

/// The options on `base`, `BTC`, `ETH`, or one settled in USDC, like `SOL_USDC`: of `expiry`, or of
/// all.
pub fn chain(base: &str, expiry: Option<Ts>) -> Result<Chain, String> {
    let settled_in = match base {
        "BTC" | "ETH" => base,
        _ => "USDC",
    };
    let chain = parse_chain(&summary(settled_in, "option")?, base);
    match chain.contracts.is_empty() {
        true => Err(format!("Deribit has no options on {base}")),
        false => Ok(chain.only(expiry)),
    }
}

fn parse_chain(json: &Value, base: &str) -> Chain {
    let mine: Vec<&Value> = (rows(json).iter())
        .filter(|row| {
            let name = row["instrument_name"].as_str().unwrap_or_default();
            name.split('-').next() == Some(base)
        })
        .collect();
    let price = (mine.iter()).find_map(|row| row["estimated_delivery_price"].as_f64());
    let contracts = mine.into_iter().filter_map(parse_contract).collect();
    Chain::new(price.unwrap_or(0.0), "USD", contracts)
}

fn parse_contract(row: &Value) -> Option<Contract> {
    let name = row["instrument_name"].as_str()?;
    let [_, date, strike, kind] = name.split('-').collect::<Vec<_>>()[..] else {
        return None;
    };
    let underlying = row["underlying_price"].as_f64()?;
    // Bitcoin's and ether's options are paid for in the coin.
    let in_coin = row["quote_currency"] == row["base_currency"];
    let dollars = |field: &str| {
        let price = row[field].as_f64()?;
        Some(if in_coin { price * underlying } else { price })
    };
    Some(Contract {
        symbol: format!("{VENUE}:{name}"),
        expiry: parse_date(date)?,
        // A point in a strike is a d: 2d5.
        strike: strike.replace('d', ".").parse().ok()?,
        call: kind == "C",
        bid: dollars("bid_price"),
        ask: dollars("ask_price"),
        last: dollars("last"),
        mark: dollars("mark_price"),
        iv: (row["mark_iv"].as_f64())
            .filter(|&iv| iv > 0.0)
            .map(|iv| iv / 100.0),
        volume: row["volume"].as_f64(),
        open_interest: row["open_interest"].as_f64(),
        underlying,
        greeks: None,
    })
}

/// An expiry as contracts are named after it: `26MAR27`, or `1JAN27`.
pub(crate) fn parse_date(text: &str) -> Option<Ts> {
    const MONTHS: [&str; 12] = [
        "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC",
    ];
    let at = text.find(|c: char| c.is_ascii_alphabetic())?;
    let (day, rest) = text.split_at(at);
    let month = MONTHS.iter().position(|month| rest.starts_with(month))?;
    let year: i64 = rest.get(3..)?.parse().ok()?;
    let ts = eight_utc(2000 + year, month as u32 + 1, day.parse().ok()?);
    (ts > DAY).then_some(ts)
}

#[cfg(test)]
mod tests {
    use quantika_core::time::{HOUR, parse_date as date};
    use serde_json::json;

    use super::*;

    // Answers as Deribit sent them, cut to the fields read.

    #[test]
    fn a_chart_s_columns_become_bars() {
        let json = json!({"status": "ok", "ticks": [1796198400000i64, 1796284800000i64],
            "open": [46000.0, 47000.5], "high": [47500.0, 48000.0], "low": [45500.0, 46500.0],
            "close": [47000.5, 47800.0], "volume": [43516.76641147, 77137.28709734],
            "cost": [1.0, 2.0]});
        let bars = parse_chart(&json);
        assert_eq!(bars.len(), 2);
        assert_eq!(bars[1].ts, 1_796_284_800_000 * MS);
        assert_eq!(bars[1].high, Price::from_f64(48_000.0));
        assert_eq!(bars[0].volume, Qty::from_f64(43_516.76641147));
        assert!(parse_chart(&json!({"status": "no_data", "ticks": []})).is_empty());
    }

    #[test]
    fn an_option_ends_at_its_coin_s_price_of_the_day() {
        let days = json!([{"date": "2026-12-26", "delivery_price": 49050.65},
            {"date": "2026-12-25", "delivery_price": 49697.15}]);
        let end = |text| parse_date(text).unwrap();
        assert_eq!(delivery(&days, end("25DEC26")), Some(49_697.15));
        assert_eq!(delivery(&days, end("27DEC26")), None);
        assert_eq!(
            (index("BTC"), index("SOL_USDC")),
            ("btc_usd".into(), "sol_usdc".into())
        );
    }

    #[test]
    fn a_mark_is_in_dollars() {
        let row = |quoted: &str, price: f64| {
            json!({"base_currency": "BTC", "quote_currency": quoted, "mark_price": price,
                "underlying_price": 50_000.0})
        };
        assert_eq!(mark(&row("BTC", 0.02)), Some(1_000.0));
        assert_eq!(mark(&row("USDC", 1_001.5)), Some(1_001.5));
        assert_eq!(mark(&row("USD", 49_404.18)), Some(49_404.18), "a perpetual");
        assert_eq!(mark(&json!({})), None);
    }

    #[test]
    fn a_volatility_index_s_rows_become_bars() {
        let json = json!({"data": [[1796169600000i64, 49.73, 51.25, 45.6, 51.17]],
            "continuation": null});
        let bars = parse_volatility(&json);
        assert_eq!(bars[0].low, Price::from_f64(45.6));
        assert_eq!(bars[0].volume, Qty::from_f64(0.0));
        let ticker = volatility_ticker("BTC", &json).unwrap();
        assert_eq!(
            (ticker.symbol.as_str(), ticker.price),
            ("deribit:BTC-DVOL", 51.17)
        );
        assert!((ticker.change - 2.8956).abs() < 1e-3, "{}", ticker.change);
        assert_eq!(volatility_ticker("SOL", &json!({"data": []})), None);
    }

    #[test]
    fn contracts_are_described_with_what_a_trade_of_them_takes() {
        let perpetual = json!({"kind": "future", "settlement_period": "perpetual",
            "instrument_type": "reversed", "base_currency": "BTC", "quote_currency": "USD",
            "tick_size": 0.5, "min_trade_amount": 10.0});
        let perpetual = parse_instrument(&perpetual, "BTC-PERPETUAL").unwrap();
        assert_eq!(perpetual.name, "BTC/USD perpetual");
        assert_eq!(perpetual.tick, Price::from_f64(0.5));
        assert_eq!(
            perpetual.lot,
            Qty::from_f64(0.0001),
            "in bitcoin, not dollars"
        );
        let option = json!({"kind": "option", "settlement_period": "month",
            "instrument_type": "reversed", "base_currency": "BTC", "quote_currency": "BTC",
            "tick_size": 0.0001, "min_trade_amount": 0.1});
        let option = parse_instrument(&option, "BTC-26MAR27-82000-C").unwrap();
        assert_eq!(
            (option.currency.as_str(), option.lot),
            ("BTC", Qty::from_f64(0.1))
        );
        assert!(parse_instrument(&json!(null), "NOPE").is_err());
    }

    #[test]
    fn tickers_have_funding_and_what_is_open_in_dollars() {
        let json = json!([
            {"instrument_name": "BTC-PERPETUAL", "mark_price": 48000.0, "price_change": 8.5,
                "volume_usd": 10959740.0, "open_interest": 71507630.0, "quote_currency": "USD",
                "funding_8h": 0.0001},
            {"instrument_name": "SOL_USDC-PERPETUAL", "mark_price": 60.0, "price_change": null,
                "volume_usd": 0.0, "open_interest": 100.0, "quote_currency": "USDC"}
        ]);
        let tickers = parse_tickers(&json);
        assert_eq!(tickers[0].symbol, "deribit:BTC-PERPETUAL");
        assert_eq!(tickers[0].open_interest, Some(71_507_630.0));
        let funding = tickers[0].funding.unwrap();
        assert!((funding - 10.95).abs() < 1e-9, "{funding}% a year");
        assert_eq!((tickers[1].change, tickers[1].funding), (0.0, None));
        assert_eq!(tickers[1].open_interest, Some(6000.0));
    }

    #[test]
    fn a_chain_is_in_dollars_whatever_its_options_are_paid_in() {
        let json = json!([
            {"instrument_name": "BTC-26MAR27-82000-C", "bid_price": 0.007, "ask_price": 0.008,
                "last": null, "mark_price": 0.00765231, "mark_iv": 60.48, "volume": 21.8,
                "open_interest": 1315.0, "underlying_price": 49160.0,
                "estimated_delivery_price": 48777.87, "base_currency": "BTC",
                "quote_currency": "BTC"},
            {"instrument_name": "BTC-1JAN27-40000-P", "bid_price": null, "ask_price": 0.001,
                "mark_price": 0.0, "mark_iv": 0.0, "underlying_price": 48800.0,
                "estimated_delivery_price": 48777.87, "base_currency": "BTC",
                "quote_currency": "BTC"}
        ]);
        let chain = parse_chain(&json, "BTC");
        assert_eq!(chain.price, 48_777.87);
        let [put, call] = &chain.contracts[..] else {
            panic!("{chain:?}")
        };
        assert_eq!(call.symbol, "deribit:BTC-26MAR27-82000-C");
        assert_eq!(call.expiry, date("2027-03-26").unwrap() + 8 * HOUR);
        assert_eq!((call.strike, call.call), (82_000.0, true));
        assert!((call.bid.unwrap() - 344.12).abs() < 1e-9);
        assert!((call.iv.unwrap() - 0.6048).abs() < 1e-12);
        assert_eq!((put.bid, put.iv, put.call), (None, None, false));
        // USDC's are in dollars, and their names have a base of their own.
        let json = json!([{"instrument_name": "XRP_USDC-26DEC26-2d5-C", "mark_price": 0.0045,
            "underlying_price": 1.2, "estimated_delivery_price": 1.2, "base_currency": "XRP",
            "quote_currency": "USDC"}]);
        let chain = parse_chain(&json, "XRP_USDC");
        assert_eq!(
            (chain.contracts[0].strike, chain.contracts[0].mark),
            (2.5, Some(0.0045))
        );
        assert!(parse_chain(&json, "XRP").contracts.is_empty());
    }
}
