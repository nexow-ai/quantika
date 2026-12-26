//! Prediction markets' odds as prices, keyless: `odds:KXEUUK-25-34` is a Kalshi market's, by its
//! ticker, and `odds:SLUG` a Polymarket market's, by the slug in its address. Each is the chance
//! of its first answer, Yes for most, in percent from 0 to 100: it's charted, signaled and
//! backtested as any price. Kalshi's tickers are capitals, Polymarket's slugs aren't.
//!
//! Where Polymarket is blocked, as from some countries and networks, only its list of markets
//! answers, not their prices: its slugs don't chart there, and Kalshi's tickers still do.

use std::collections::HashMap;
use std::thread;
use std::time::Duration;

use quantika_core::time::{MINUTE, SECOND, now, parse_rfc3339};
use quantika_core::{
    AssetClass, Bar, Instrument, InstrumentId, Interval, Price, Qty, Ts, resample,
};
use serde_json::{Value, json};

use crate::curves::flat;
use crate::{History, get, made_of, rows};

pub const VENUE: &str = "odds";

const KALSHI: &str = "https://api.elections.kalshi.com/trade-api/v2";
const GAMMA: &str = "https://gamma-api.polymarket.com";
const CLOB: &str = "https://clob.polymarket.com";

/// The most candles, or points, asked for in one request: Kalshi answers no more.
const MOST: i64 = 5000;

/// Kalshi's kinds of question never put on the map, though they name a country: games and shows.
const NOT: [&str; 2] = ["Sports", "Entertainment"];

/// Pages of Kalshi's open events looked through at most, of 200 each.
const PAGES: usize = 60;

/// How long between two requests to Kalshi when going through all it has: it turns away more.
const PACE: Duration = Duration::from_millis(300);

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

/// A question as it is now.
#[derive(Clone, Debug, PartialEq)]
pub struct Question {
    pub symbol: String,
    pub title: String,
    /// The chance of its first answer, in percent: between what's bid and asked, or its last.
    pub price: f64,
    /// Whether it trades.
    pub open: bool,
    /// What a contract on that answer pays, in cents, once it's decided, and since when.
    pub pays: Option<(f64, Ts)>,
}

/// The questions `names`, of those there are.
pub fn questions_now(names: &[&str]) -> Result<Vec<Question>, String> {
    let (slugs, mut tickers): (Vec<&str>, Vec<&str>) =
        (names.iter()).partition(|name| name.chars().any(|c| c.is_ascii_lowercase()));
    let mut found: Vec<Question> = Vec::new();
    // Kalshi moves those settled some weeks ago to another list.
    for list in ["markets", "historical/markets"] {
        if tickers.is_empty() {
            break;
        }
        let json = kalshi_get(&format!("{KALSHI}/{list}?tickers={}", tickers.join(",")))?;
        found.extend(rows(&json["markets"]).iter().filter_map(of_kalshi));
        tickers.retain(|ticker| !found.iter().any(|one| one.symbol == *ticker));
    }
    // ponytail: one request each, as its list misses a question for a minute as it closes.
    for slug in slugs {
        found.extend(polymarket_get(slug)?.as_ref().and_then(of_polymarket));
    }
    Ok(found)
}

fn of_kalshi(market: &Value) -> Option<Question> {
    let (bid, ask) = (
        number(&market["yes_bid_dollars"]),
        number(&market["yes_ask_dollars"]),
    );
    let open = market["status"] == "active";
    // With nobody on one side its quotes say 0 and 1.
    let between = match (bid, ask) {
        (Some(bid), Some(ask)) if open && bid > 0.0 && ask < 1.0 => Some((bid + ask) / 2.0),
        _ => None,
    };
    let price = between.or(number(&market["last_price_dollars"]))?;
    let pays = match market["result"].as_str() {
        Some("yes") => Some(1.0),
        Some("no") => Some(0.0),
        // Neither: what each is worth of a dollar.
        _ => number(&market["settlement_value_dollars"]),
    };
    let at = market["settlement_ts"].as_str().and_then(parse_rfc3339);
    let answer = market["yes_sub_title"].as_str().unwrap_or_default();
    let title = market["title"].as_str()?;
    Some(Question {
        symbol: market["ticker"].as_str()?.to_owned(),
        title: match title.contains(answer) {
            true => title.to_owned(),
            false => format!("{title}: {answer}"),
        },
        price: price * 100.0,
        open,
        // It's final only once it's settled: a result can be disputed till then.
        pays: pays.zip(at).map(|(pays, at)| (pays * 100.0, at)),
    })
}

fn of_polymarket(market: &Value) -> Option<Question> {
    let listed = |key: &str| -> Vec<String> {
        serde_json::from_str(market[key].as_str().unwrap_or("[]")).unwrap_or_default()
    };
    let first: f64 = listed("outcomePrices").first()?.parse().ok()?;
    let closed = market["closed"] == true;
    let question = market["question"].as_str()?;
    // `2026-12-26 03:25:33.357001+00`.
    let at = market["closedTime"].as_str().and_then(|at| {
        let at = at.replacen(' ', "T", 1);
        parse_rfc3339(&format!("{}Z", at.get(..19)?))
    });
    Some(Question {
        symbol: market["slug"].as_str()?.to_owned(),
        title: match listed("outcomes").first() {
            Some(answer) if answer != "Yes" => format!("{question}: {answer}"),
            _ => question.to_owned(),
        },
        price: first * 100.0,
        open: !closed && market["acceptingOrders"] == true,
        pays: at.filter(|_| closed).map(|at| (first * 100.0, at)),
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

/// Polymarket's market `slug`, trading or over, if there's one.
fn polymarket_get(slug: &str) -> Result<Option<Value>, String> {
    let market = get(&format!("{GAMMA}/markets/slug/{slug}"), "Polymarket")?;
    Ok(Some(market).filter(|market| market["slug"] == slug))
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
    let market = polymarket_get(slug)?.ok_or_else(|| format!("Polymarket has no market {slug}"))?;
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

/// Kalshi's open questions that `country` finds a country in, but for games and shows: of each
/// country, the `each` changed last that are traded, each with its most traded answer. As JSON, a
/// list of objects with `title`, `answer`, `chance` from 0 to 1, `ticker`, `series`, `volume`,
/// the contracts traded over all its answers, and `at`, when it last changed, in RFC 3339. Asked
/// slowly, as all of Kalshi's questions are gone through to find them.
pub(crate) fn questions(
    country: impl Fn(&str) -> Option<&'static str>,
    each: usize,
) -> Result<String, String> {
    let mut found = Vec::new();
    let mut cursor = String::new();
    for page in 0..PAGES {
        if page > 0 {
            thread::sleep(PACE);
        }
        let url = format!("{KALSHI}/events?status=open&limit=200&cursor={cursor}");
        let json = kalshi_get(&url)?;
        for event in rows(&json["events"]) {
            let about = event["category"].as_str().unwrap_or_default();
            let title = event["title"].as_str().unwrap_or_default();
            if let Some(code) = country(title).filter(|_| !NOT.contains(&about)) {
                found.push((code, event.clone()));
            }
        }
        cursor = json["cursor"].as_str().unwrap_or_default().to_owned();
        if cursor.is_empty() {
            break;
        }
    }
    let mut asked = Vec::new();
    for event in latest(found, each) {
        thread::sleep(PACE);
        let (Some(ticker), Some(title)) = (event["event_ticker"].as_str(), event["title"].as_str())
        else {
            continue;
        };
        let Ok(markets) = kalshi_get(&format!("{KALSHI}/markets?event_ticker={ticker}")) else {
            continue;
        };
        let traded = |market: &Value| number(&market["volume_fp"]).unwrap_or(0.0);
        let markets = rows(&markets["markets"]);
        let volume: f64 = markets.iter().map(traded).sum();
        let most = (markets.iter())
            .filter_map(|market| Some((traded(market), chance(market)?, market)))
            .max_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
        if let Some((_, chance, market)) = most.filter(|_| volume > 0.0) {
            asked.push(json!({
                "title": title,
                "answer": market["yes_sub_title"].as_str().unwrap_or_default(),
                "chance": chance,
                "ticker": market["ticker"],
                "series": event["series_ticker"],
                "volume": volume,
                "at": market["updated_time"],
            }));
        }
    }
    Ok(Value::Array(asked).to_string())
}

/// Of the events `found`, each with its country's code, the `each` of each country that changed
/// last, the last first.
fn latest(mut found: Vec<(&str, Value)>, each: usize) -> Vec<Value> {
    let changed = |event: &Value| event["last_updated_ts"].as_str().and_then(parse_rfc3339);
    found.sort_by_key(|(_, event)| std::cmp::Reverse(changed(event)));
    let mut taken: HashMap<&str, usize> = HashMap::new();
    let mut take = |code| {
        let taken = taken.entry(code).or_default();
        *taken += 1;
        *taken <= each
    };
    (found.into_iter())
        .filter_map(|(code, event)| take(code).then_some(event))
        .collect()
}

/// A Kalshi market's chance, from 0 to 1: its last price, or where nothing traded, between its
/// best bid and ask.
fn chance(market: &Value) -> Option<f64> {
    let last = number(&market["last_price_dollars"]).filter(|last| *last > 0.0);
    let between =
        || Some((number(&market["yes_bid_dollars"])? + number(&market["yes_ask_dollars"])?) / 2.0);
    last.or_else(between)
        .filter(|chance| (0.0..=1.0).contains(chance))
}

#[cfg(test)]
mod tests {
    use quantika_core::time::HOUR;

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
    fn a_question_is_between_its_quotes_until_its_decided() {
        let kalshi = |status: &str, bid: &str, ask: &str, result: &str, at: Value| {
            let json = json!({"ticker": "KXEUUK-25-34", "status": status, "title": "Rejoin?",
                "yes_sub_title": "Before 2034", "yes_bid_dollars": bid, "yes_ask_dollars": ask,
                "last_price_dollars": "0.3000", "result": result, "settlement_ts": at});
            of_kalshi(&json).unwrap()
        };
        let open = kalshi("active", "0.3100", "0.3300", "", Value::Null);
        assert_eq!(open.title, "Rejoin?: Before 2034");
        assert_eq!((open.price, open.open, open.pays), (32.0, true, None));
        let bare = kalshi("active", "0.0000", "0.3300", "", Value::Null);
        assert_eq!(bare.price, 30.0, "nobody bids: its last");
        // Its result can be disputed until it's paid.
        let known = kalshi("determined", "0.0000", "1.0000", "yes", Value::Null);
        assert_eq!((known.open, known.pays), (false, None));
        let at = "2026-12-26T03:15:51.903876Z";
        let paid = kalshi("finalized", "0.0000", "1.0000", "no", json!(at));
        assert_eq!(paid.pays, Some((0.0, parse_rfc3339(at).unwrap())));

        let polymarket = |closed: bool, prices: &str| {
            let json = json!({"slug": "spread", "question": "Spread: Seahawks",
                "outcomes": "[\"Seahawks\", \"Rams\"]", "outcomePrices": prices,
                "closed": closed, "acceptingOrders": !closed,
                "closedTime": closed.then_some("2026-12-26 03:25:33.357001+00")});
            of_polymarket(&json).unwrap()
        };
        let open = polymarket(false, "[\"0.315\", \"0.685\"]");
        assert_eq!(
            (open.title.as_str(), open.price),
            ("Spread: Seahawks: Seahawks", 31.5)
        );
        assert_eq!((open.open, open.pays), (true, None));
        let at = parse_rfc3339("2026-12-26T03:25:33Z").unwrap();
        assert_eq!(polymarket(true, "[\"1\", \"0\"]").pays, Some((100.0, at)));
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

    #[test]
    fn of_each_country_only_those_changed_last_are_asked_of() {
        let event = |ticker: &str, at: &str| json!({"event_ticker": ticker, "last_updated_ts": at});
        let found = vec![
            ("MX", event("MX-OLD", "2026-11-30T23:22:10.994921Z")),
            ("MX", event("MX-NEW", "2026-12-23T15:57:27.510066Z")),
            ("GB", event("GB", "2026-12-01T00:00:00Z")),
            ("MX", event("MX-MID", "2026-12-20T00:00:00Z")),
        ];
        let tickers: Vec<_> = (latest(found, 2).iter())
            .map(|event| event["event_ticker"].as_str().unwrap().to_owned())
            .collect();
        assert_eq!(tickers, ["MX-NEW", "MX-MID", "GB"]);
    }

    #[test]
    fn a_market_s_chance_is_its_last_price_or_between_bid_and_ask() {
        let traded = json!({"last_price_dollars": "0.0700", "yes_bid_dollars": "0.0300"});
        assert_eq!(chance(&traded), Some(0.07));
        let quoted = json!({"last_price_dollars": "0.0000", "yes_bid_dollars": "0.0100",
            "yes_ask_dollars": "0.0600"});
        let between = chance(&quoted).unwrap();
        assert!((between - 0.035).abs() < 1e-12, "{between}");
        assert_eq!(chance(&json!({"last_price_dollars": "0.0000"})), None);
    }
}
