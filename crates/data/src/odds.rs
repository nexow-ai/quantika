//! Prediction markets' odds as prices, keyless: `odds:KXEUUK-25-34` is a Kalshi market's, by its
//! ticker, and `odds:SLUG` a Polymarket market's, by the slug in its address. Each is the chance
//! of its first answer, Yes for most, in percent from 0 to 100: it's charted, signaled and
//! backtested as any price. Kalshi's tickers are capitals, Polymarket's slugs aren't.
//!
//! Where Polymarket is blocked, as from some countries and networks, only its list of markets
//! answers, not their prices: its slugs don't chart there, and Kalshi's tickers still do.

use quantika_core::time::{MINUTE, SECOND, now, parse_rfc3339};
use quantika_core::{
    AssetClass, Bar, Instrument, InstrumentId, Interval, Price, Qty, Ts, resample,
};
use serde_json::Value;

use crate::curves::flat;
use crate::{History, get, made_of, rows};

pub const VENUE: &str = "odds";

const KALSHI: &str = "https://api.elections.kalshi.com/trade-api/v2";
const GAMMA: &str = "https://gamma-api.polymarket.com";
const CLOB: &str = "https://clob.polymarket.com";

/// The most candles, or points, asked for in one request: Kalshi answers no more.
const MOST: i64 = 5000;

/// `name`'s `interval` bars that opened in `from..to`: a Kalshi ticker's or a Polymarket slug's.
pub fn history(name: &str, interval: Interval, from: Ts, to: Ts) -> Result<History, String> {
    let minutes = match interval {
        Interval::M1 => 1,
        Interval::H1 => 60,
        Interval::D1 => 1440,
        Interval::M5 | Interval::M15 | Interval::M30 => {
            return made_of(interval, from, |from| history(name, Interval::M1, from, to));
        }
        Interval::W1 => {
            return made_of(interval, from, |from| history(name, Interval::D1, from, to));
        }
    };
    let (title, mut bars) = match name.chars().any(|c| c.is_ascii_lowercase()) {
        true => polymarket(name, minutes, from, to)?,
        false => kalshi(name, minutes, from, to)?,
    };
    bars.sort_by_key(|bar| bar.ts);
    bars.dedup_by_key(|bar| bar.ts);
    bars.retain(|bar| (from..to).contains(&bar.ts));
    Ok(History {
        instrument: Instrument {
            id: InstrumentId(0),
            symbol: name.to_owned(),
            venue: VENUE.to_owned(),
            asset_class: AssetClass::Other,
            // What a contract pays, in cents of it.
            currency: "USD".into(),
            tick: Price::from_f64(0.01),
            lot: Qty::from_f64(1.0),
            multiplier: 1,
            name: title,
        },
        bars,
    })
}

/// From `from` to `to`, in spans of at most [`MOST`] steps of `step`.
fn spans(from: Ts, to: Ts, step: Ts) -> impl Iterator<Item = (Ts, Ts)> {
    let long = MOST * step;
    (0..)
        .map(move |at| from + at * long)
        .take_while(move |start| *start < to)
        .map(move |start| (start, (start + long).min(to)))
}

/// What Kalshi answers at `url`, but for an error it answers, as one: else being turned away
/// for asking too often would read as having nothing.
fn kalshi_get(url: &str) -> Result<Value, String> {
    let json = get(url, "Kalshi")?;
    match json["error"]["message"].as_str() {
        Some(err) => Err(format!("Kalshi: {err}")),
        None => Ok(json),
    }
}

/// A number Kalshi writes as text, as dollars are.
fn number(value: &Value) -> Option<f64> {
    value.as_str()?.parse().ok().or(value.as_f64())
}

/// A Kalshi market's question and its candles of `minutes`.
fn kalshi(ticker: &str, minutes: i64, from: Ts, to: Ts) -> Result<(String, Vec<Bar>), String> {
    let market =
        kalshi_get(&format!("{KALSHI}/markets/{ticker}")).map_err(|err| match err.as_str() {
            "Kalshi: not found" => format!("Kalshi has no market {ticker}"),
            _ => err,
        })?;
    let market = &market["market"];
    let event = (market["event_ticker"].as_str())
        .ok_or_else(|| format!("Kalshi has no market {ticker}"))?;
    let series = kalshi_get(&format!("{KALSHI}/events/{event}"))?;
    let series = (series["event"]["series_ticker"].as_str())
        .ok_or_else(|| format!("Kalshi has no event {event}"))?;
    let opened = market["open_time"].as_str().and_then(parse_rfc3339);
    let step = minutes * MINUTE;
    let mut bars = Vec::new();
    for (start, end) in spans(from.max(opened.unwrap_or(0)), to.min(now()), step) {
        let url = format!(
            "{KALSHI}/series/{series}/markets/{ticker}/candlesticks?start_ts={}&end_ts={}&period_interval={minutes}",
            start / SECOND,
            end / SECOND
        );
        bars.extend(kalshi_bars(&kalshi_get(&url)?, step));
    }
    let title = market["title"].as_str().unwrap_or(ticker).to_owned();
    Ok((title, bars))
}

/// Kalshi's candles of `step` as bars, in percent: what traded, or where nothing did, the last
/// price before, flat.
fn kalshi_bars(json: &Value, step: Ts) -> Vec<Bar> {
    let bar = |candle: &Value| {
        let end = candle["end_period_ts"].as_i64()? * SECOND;
        let price = &candle["price"];
        let close = number(&price["close_dollars"]).or(number(&price["previous_dollars"]))?;
        let [open, high, low] = ["open_dollars", "high_dollars", "low_dollars"]
            .map(|key| number(&price[key]).unwrap_or(close));
        let volume = number(&candle["volume_fp"]).or(candle["volume"].as_f64());
        Some(Bar {
            ts: end - step,
            open: Price::from_f64(open * 100.0),
            high: Price::from_f64(high * 100.0),
            low: Price::from_f64(low * 100.0),
            close: Price::from_f64(close * 100.0),
            volume: Qty::from_f64(volume.unwrap_or(0.0)),
        })
    };
    rows(&json["candlesticks"]).iter().filter_map(bar).collect()
}

/// A Polymarket market's question, with its first answer where that isn't Yes, and its prices
/// in bars of `minutes`.
fn polymarket(slug: &str, minutes: i64, from: Ts, to: Ts) -> Result<(String, Vec<Bar>), String> {
    let markets = get(&format!("{GAMMA}/markets?slug={slug}"), "Polymarket")?;
    let market =
        (rows(&markets).first()).ok_or_else(|| format!("Polymarket has no market {slug}"))?;
    // Lists in a string.
    let listed = |key: &str| -> Vec<String> {
        serde_json::from_str(market[key].as_str().unwrap_or("[]")).unwrap_or_default()
    };
    let token = (listed("clobTokenIds").into_iter().next())
        .ok_or_else(|| format!("Polymarket's {slug} has no prices"))?;
    let question = market["question"].as_str().unwrap_or(slug);
    let title = match listed("outcomes").first() {
        Some(first) if first != "Yes" => format!("{question}: {first}"),
        _ => question.to_owned(),
    };
    let opened = (market["startDate"]
        .as_str()
        .or(market["createdAt"].as_str()))
    .and_then(parse_rfc3339);
    let step = minutes * MINUTE;
    let mut bars = Vec::new();
    for (start, end) in spans(from.max(opened.unwrap_or(0)), to.min(now()), step) {
        let url = format!(
            "{CLOB}/prices-history?market={token}&startTs={}&endTs={}&fidelity={minutes}",
            start / SECOND,
            end / SECOND
        );
        let json = get(&url, "Polymarket").map_err(|err| {
            format!(
                "Polymarket's prices didn't come ({err}): where it's blocked, Kalshi's tickers still chart"
            )
        })?;
        bars.extend(polymarket_bars(&json, step));
    }
    Ok((title, bars))
}

/// Polymarket's prices, each a point in time, as bars of `step`, in percent.
fn polymarket_bars(json: &Value, step: Ts) -> Vec<Bar> {
    let point = |point: &Value| {
        Some(flat(
            point["t"].as_i64()? * SECOND,
            point["p"].as_f64()? * 100.0,
        ))
    };
    let mut points: Vec<Bar> = rows(&json["history"]).iter().filter_map(point).collect();
    points.sort_by_key(|bar| bar.ts);
    resample(&points, step)
}

#[cfg(test)]
mod tests {
    use quantika_core::time::HOUR;
    use serde_json::json;

    use super::*;

    #[test]
    fn kalshi_s_candles_are_bars_in_percent_and_flat_where_nothing_traded() {
        let json = json!({"candlesticks": [
            {"end_period_ts": 7200, "volume_fp": "2.00", "price": {"open_dollars": "0.0200",
                "high_dollars": "0.0800", "low_dollars": "0.0200", "close_dollars": "0.0800",
                "previous_dollars": "0.0300"}},
            {"end_period_ts": 10800, "volume_fp": "0.00", "price": {"previous_dollars": "0.0800"}},
            {"end_period_ts": 14400, "price": {}},
        ]});
        let bars = kalshi_bars(&json, HOUR);
        assert_eq!(bars.len(), 2, "one with no price at all is none");
        assert_eq!(
            bars[0].ts,
            3600 * SECOND,
            "a bar starts where its candle does"
        );
        assert_eq!((bars[0].low.to_f64(), bars[0].close.to_f64()), (2.0, 8.0));
        assert_eq!(bars[0].volume.to_f64(), 2.0);
        assert_eq!((bars[1].open.to_f64(), bars[1].high.to_f64()), (8.0, 8.0));
    }

    #[test]
    fn polymarket_s_points_are_bars_of_the_interval() {
        let json = json!({"history": [{"t": 7300, "p": 0.31}, {"t": 3700, "p": 0.3},
            {"t": 5000, "p": 0.42}, {"t": 4000, "p": 0.25}]});
        let bars = polymarket_bars(&json, HOUR);
        assert_eq!(bars.len(), 2);
        let first = &bars[0];
        assert_eq!(first.ts, 3600 * SECOND);
        let ohlc = [first.open, first.high, first.low, first.close].map(|p| p.to_f64());
        assert_eq!(ohlc, [30.0, 42.0, 25.0, 42.0]);
        assert_eq!(bars[1].close.to_f64(), 31.0);
    }

    #[test]
    fn long_spans_are_asked_in_parts_kalshi_answers() {
        let parts: Vec<_> = spans(0, 12_000 * MINUTE, MINUTE).collect();
        assert_eq!(
            parts,
            [
                (0, 5000 * MINUTE),
                (5000 * MINUTE, 10_000 * MINUTE),
                (10_000 * MINUTE, 12_000 * MINUTE)
            ]
        );
        assert_eq!(spans(5, 5, MINUTE).count(), 0);
    }
}
