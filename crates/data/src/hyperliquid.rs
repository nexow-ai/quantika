//! Hyperliquid's perpetuals: instruments, candle history, and the live market feed of best bids
//! and offers, trades, and bars as they close.
//!
//! Order entry is in quantika-exec. History comes from mainnet; the live feed from the testnet
//! when orders go there, so fills and prices come from the same book, and so do the bars it
//! missed, which it fetches when it connects.
//!
//! ponytail: Hyperliquid keeps the latest 5000 candles of each interval, so history starts at
//! most 5000 bars back. Spot isn't here, and builder-deployed perpetuals, named as `xyz:TSLA`,
//! have prices and books but no orders.

use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use quantika_core::time::now;
use quantika_core::{
    AssetClass, Bar, Event, Instrument, InstrumentId, Interval, Price, Qty, Quote, Side, Trade, Ts,
};
use serde_json::{Value, json};

use crate::book::{Book, Recent};
use crate::ticks::Recorder;
use crate::ws::{self, Message};
use crate::{History, Ticker, caught_up, note, rows, yearly};

pub const VENUE: &str = "hyperliquid";
/// Nanoseconds in a millisecond, Hyperliquid's unit of time.
pub const MS: Ts = 1_000_000;
/// How long after a bar's end it's taken as closed if no later one has started: Hyperliquid
/// sends a candle as it changes, never as it closes.
const SETTLE: Ts = 2_000 * MS;
/// The server drops a connection that has sent it nothing for a minute.
const PING: Duration = Duration::from_secs(30);
/// How often a book is asked for whole: its stream sends one only every 5 to 10 seconds. Each
/// ask weighs 2 of the 1200 an address may spend a minute.
const WHOLE: Duration = Duration::from_secs(1);

/// Where info requests go, by HTTP.
fn info_url(testnet: bool) -> &'static str {
    match testnet {
        true => "https://api.hyperliquid-testnet.xyz/info",
        false => "https://api.hyperliquid.xyz/info",
    }
}

/// The WebSocket API, for the feed, and for orders in quantika-exec.
pub fn ws_url(testnet: bool) -> &'static str {
    match testnet {
        true => "wss://api.hyperliquid-testnet.xyz/ws",
        false => "wss://api.hyperliquid.xyz/ws",
    }
}

/// What the info endpoint answers to `request`.
pub fn info(testnet: bool, request: &Value) -> Result<Value, String> {
    crate::post(info_url(testnet), &request.to_string(), "Hyperliquid")
}

/// The perpetuals' metadata, which numbers them for orders.
pub fn meta(testnet: bool) -> Result<Value, String> {
    info(testnet, &json!({"type": "meta"}))
}

/// The metadata of the perpetuals `coin` is listed with: Hyperliquid's own, or for one named
/// as `xyz:TSLA`, those its builder deployed.
pub fn meta_of(testnet: bool, coin: &str) -> Result<Value, String> {
    match coin.split_once(':') {
        Some((dex, _)) => info(testnet, &json!({"type": "meta", "dex": dex})),
        None => meta(testnet),
    }
}

/// Every perpetual that can be traded.
pub fn tickers() -> Result<Vec<Ticker>, String> {
    let json = info(false, &json!({"type": "metaAndAssetCtxs"}))?;
    Ok(parse_tickers(&json))
}

/// The answer is a pair: the metadata, and each asset's state in the same order.
fn parse_tickers(json: &Value) -> Vec<Ticker> {
    (rows(&json[0]["universe"]).iter().zip(rows(&json[1])))
        .filter(|(asset, _)| asset["isDelisted"] != true)
        .filter_map(|(asset, state)| {
            let (price, before) = (number(&state["markPx"])?, number(&state["prevDayPx"])?);
            Some(Ticker {
                symbol: format!("{VENUE}:{}", asset["name"].as_str()?),
                price,
                change: Some((price / before - 1.0) * 100.0).filter(|c| c.is_finite())?,
                turnover: number(&state["dayNtlVlm"])?,
                funding: number(&state["funding"]).map(|rate| yearly(rate, 1.0)),
                open_interest: number(&state["openInterest"]).map(|open| open * price),
                name: String::new(),
            })
        })
        .collect()
}

/// `coin`'s asset number in `meta`, which orders name it by, and its size's decimals.
pub fn asset(meta: &Value, coin: &str) -> Option<(u32, u32)> {
    let universe = meta["universe"].as_array()?;
    let index = universe.iter().position(|asset| asset["name"] == coin)?;
    let decimals = universe[index]["szDecimals"].as_u64()?;
    Some((index as u32, decimals as u32))
}

/// Hyperliquid's name for `interval`.
fn interval_name(interval: Interval) -> &'static str {
    match interval {
        Interval::W1 => "1w",
        other => other.name(),
    }
}

/// A decimal string as Hyperliquid sends numbers.
fn number(value: &Value) -> Option<f64> {
    value.as_str()?.parse().ok()
}

fn price(value: &Value) -> Option<Price> {
    number(value).map(Price::from_f64)
}

fn qty(value: &Value) -> Option<Qty> {
    number(value).map(Qty::from_f64)
}

// --- Instruments and history ---

fn parse_instrument(meta: &Value, coin: &str) -> Result<Instrument, String> {
    let (_, decimals) =
        asset(meta, coin).ok_or_else(|| format!("{VENUE} has no perpetual {coin}"))?;
    let step = |places: u32| 10f64.powi(-(places as i32));
    Ok(Instrument {
        id: InstrumentId(0),
        symbol: coin.to_owned(),
        venue: VENUE.to_owned(),
        asset_class: AssetClass::Future,
        currency: "USDC".into(),
        // At most 6 decimals less the size's; orders also round to 5 significant figures.
        tick: Price::from_f64(step(6u32.saturating_sub(decimals))),
        lot: Qty::from_f64(step(decimals)),
        multiplier: 1,
        name: format!("{coin}/USDC perpetual"),
    })
}

/// `coin`'s finished `interval` bars from `from` to `to`, from mainnet.
pub fn history(coin: &str, interval: Interval, from: Ts, to: Ts) -> Result<History, String> {
    let instrument = parse_instrument(&meta_of(false, coin)?, coin)?;
    let bars = candles(false, coin, interval, from, to)?;
    Ok(History { instrument, bars })
}

/// `coin`'s finished `interval` bars from `from` to `to`. One request brings all there are.
fn candles(
    testnet: bool,
    coin: &str,
    interval: Interval,
    from: Ts,
    to: Ts,
) -> Result<Vec<Bar>, String> {
    let now = now();
    let req = json!({
        "coin": coin,
        "interval": interval_name(interval),
        "startTime": from.max(0) / MS,
        "endTime": to.min(now) / MS,
    });
    let json = info(testnet, &json!({"type": "candleSnapshot", "req": req}))?;
    let rows = json.as_array().ok_or("Hyperliquid sent no candles")?;
    let bars: Vec<Bar> = (rows.iter().map(candle))
        .collect::<Option<_>>()
        .ok_or("Hyperliquid sent a candle that isn't one")?;
    // It sends the one still forming too.
    let finished = |bar: &Bar| bar.ts >= from && bar.ts + interval.nanos() <= now;
    Ok(bars.into_iter().filter(finished).collect())
}

/// A candle as Hyperliquid sends it: `{"t": open time, "o": "1.5", …, "v": "10"}`.
fn candle(json: &Value) -> Option<Bar> {
    Some(Bar {
        ts: json["t"].as_i64()? * MS,
        open: price(&json["o"])?,
        high: price(&json["h"])?,
        low: price(&json["l"])?,
        close: price(&json["c"])?,
        volume: qty(&json["v"])?,
    })
}

// --- Live feed ---

/// Each symbol's bar as its candles come, and the open time of the next one to send. A bar goes
/// out once a later one starts, or [`SETTLE`] after its end.
struct Bars {
    step: Ts,
    forming: Vec<Option<Bar>>,
    next: Vec<Ts>,
}

impl Bars {
    fn update(&mut self, k: usize, id: InstrumentId, candle: Bar) -> Option<Event> {
        if candle.ts < self.next[k] {
            return None; // Sent already.
        }
        let later = self.forming[k].is_some_and(|bar| bar.ts < candle.ts);
        let closed = later.then(|| self.close(k, id)).flatten();
        self.forming[k] = Some(candle);
        closed
    }

    /// The bars that ended [`SETTLE`] or more before `now`.
    fn settled(&mut self, symbols: &[(String, InstrumentId)], now: Ts) -> Vec<Event> {
        let mut closed = Vec::new();
        for (k, (_, id)) in symbols.iter().enumerate() {
            if (self.forming[k]).is_some_and(|bar| bar.ts + self.step + SETTLE <= now) {
                closed.extend(self.close(k, *id));
            }
        }
        closed
    }

    fn close(&mut self, k: usize, id: InstrumentId) -> Option<Event> {
        // One from before a reconnect that REST has brought since isn't sent twice.
        let bar = self.forming[k]
            .take()
            .filter(|bar| bar.ts >= self.next[k])?;
        self.next[k] = bar.ts + self.step;
        Some(Event::Bar {
            id,
            ts: bar.ts + self.step,
            bar,
        })
    }
}

/// The events a message carries for `symbols`: quotes, trades, and a bar its candle closes.
/// A trade as Hyperliquid sends it, its side the taker's: `B` bought, `A` sold.
fn parse_trade(trade: &Value) -> Option<Trade> {
    Some(Trade {
        ts: trade["time"].as_i64()? * MS,
        price: price(&trade["px"])?,
        qty: qty(&trade["sz"])?,
        taker: match trade["side"].as_str() {
            Some("B") => Some(Side::Buy),
            Some("A") => Some(Side::Sell),
            _ => None,
        },
    })
}

fn parse_message(text: &str, symbols: &[(String, InstrumentId)], bars: &mut Bars) -> Vec<Event> {
    let Ok(message) = serde_json::from_str::<Value>(text) else {
        return Vec::new();
    };
    let data = &message["data"];
    let find = |coin: &Value| symbols.iter().position(|(s, _)| coin == s.as_str());
    match message["channel"].as_str() {
        Some("bbo") => {
            let Some(k) = find(&data["coin"]) else {
                return Vec::new();
            };
            // A side with no orders is null.
            let (bid, ask) = (&data["bbo"][0], &data["bbo"][1]);
            let quote = || {
                Some(Quote {
                    ts: data["time"].as_i64()? * MS,
                    bid: price(&bid["px"])?,
                    bid_qty: qty(&bid["sz"])?,
                    ask: price(&ask["px"])?,
                    ask_qty: qty(&ask["sz"])?,
                })
            };
            (quote().into_iter())
                .map(|quote| Event::Quote {
                    id: symbols[k].1,
                    quote,
                })
                .collect()
        }
        Some("trades") => (data.as_array().into_iter().flatten())
            .filter_map(|trade| {
                let k = find(&trade["coin"])?;
                Some(Event::Trade {
                    id: symbols[k].1,
                    trade: parse_trade(trade)?,
                })
            })
            .collect(),
        Some("candle") => {
            let (Some(k), Some(bar)) = (find(&data["s"]), candle(data)) else {
                return Vec::new();
            };
            bars.update(k, symbols[k].1, bar).into_iter().collect()
        }
        _ => Vec::new(),
    }
}

/// Streams `symbols`' quotes, trades and closed `interval` bars into `events`, from a thread of
/// its own, reconnecting when the connection drops, until `events`' receiver is gone. `symbols`
/// pairs each coin with the engine's id for it, and `next` gives each the open time of the
/// first bar it wants: those that close before the feed connects, or while it reconnects, come
/// from REST as it connects. With a `record` home, the quotes and trades are also kept there as
/// ticks, under `hyperliquid` or `hyperliquid-testnet`.
pub fn feed(
    testnet: bool,
    symbols: Vec<(String, InstrumentId)>,
    next: Vec<Ts>,
    interval: Interval,
    events: Sender<Event>,
    record: Option<PathBuf>,
) {
    thread::spawn(move || {
        let runtime = match ws::runtime() {
            Ok(runtime) => runtime,
            Err(err) => return note(format!("hyperliquid feed: {err}")),
        };
        let mut recorder = record.map(|home| Recorder::new(&home, &tick_venue(testnet), &symbols));
        let mut bars = Bars {
            step: interval.nanos(),
            forming: vec![None; symbols.len()],
            next,
        };
        let stream = stream(
            testnet,
            &symbols,
            interval,
            &events,
            recorder.as_mut(),
            &mut bars,
        );
        runtime.block_on(stream);
    });
}

/// The venue a feed's ticks are kept under: testnet prices aren't the market's.
pub fn tick_venue(testnet: bool) -> String {
    match testnet {
        true => format!("{VENUE}-testnet"),
        false => VENUE.to_owned(),
    }
}

async fn stream(
    testnet: bool,
    symbols: &[(String, InstrumentId)],
    interval: Interval,
    events: &Sender<Event>,
    mut recorder: Option<&mut Recorder>,
    bars: &mut Bars,
) {
    loop {
        match connect(testnet, symbols, interval).await {
            // Subscribed first, so no bar closes unseen between the two.
            Ok(mut socket) => {
                if !catch_up(testnet, symbols, interval, bars, events).await {
                    return;
                }
                let mut clock = tokio::time::interval(Duration::from_secs(1));
                let mut ping = tokio::time::interval(PING);
                let mut heard = ws::Heard::default();
                loop {
                    let mut received = None;
                    let sent = tokio::select! {
                        message = socket.next() => match message {
                            Some(Ok(Message::Text(text))) => {
                                heard.heard();
                                received = Some(now());
                                parse_message(&text, symbols, bars)
                            }
                            Some(Ok(_)) => {
                                heard.heard();
                                Vec::new()
                            }
                            Some(Err(err)) => {
                                note(format!("hyperliquid feed: {err}"));
                                break;
                            }
                            None => break,
                        },
                        _ = clock.tick() => bars.settled(symbols, now()),
                        _ = ping.tick() => {
                            let ping = Message::text(json!({"method": "ping"}).to_string());
                            if socket.send(ping).await.is_err() {
                                break;
                            }
                            Vec::new()
                        }
                        // The ping above, every 30 seconds, is answered before a minute is up.
                        alive = heard.quiet() => {
                            if !alive {
                                note("hyperliquid feed: silent for a minute".into());
                                break;
                            }
                            Vec::new()
                        }
                    };
                    if !sent.iter().all(|event| events.send(*event).is_ok()) {
                        return; // Nobody is listening any more.
                    }
                    // Recorded once the engine has them: a disk write doesn't hold them up.
                    if let (Some(recorder), Some(received)) = (recorder.as_deref_mut(), received) {
                        for event in &sent {
                            recorder.record(event, received);
                        }
                    }
                }
            }
            Err(err) => note(format!("hyperliquid feed: {err}")),
        }
        note("hyperliquid feed: reconnecting".into());
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

/// Sends `coin`'s book into `books` from a thread of its own, until `books`' receiver is gone:
/// its 20 best levels a side, whole as Hyperliquid's stream sends them seconds apart and as it's
/// asked for every second, and in between with the best bid and ask the stream sends several
/// times a second.
///
/// ponytail: 20 levels a side, about 0.04% of BTC's price; `nSigFigs` would group wider ones.
pub fn book(coin: &str, books: Sender<Book>) {
    let coin = coin.to_owned();
    thread::spawn(move || {
        let runtime = match ws::runtime() {
            Ok(runtime) => runtime,
            Err(err) => return note(format!("hyperliquid book: {err}")),
        };
        runtime.block_on(keep_book(&coin, &books));
    });
}

async fn keep_book(coin: &str, books: &Sender<Book>) {
    loop {
        let connected = async {
            let mut socket = ws::connect(ws_url(false)).await?;
            for kind in ["l2Book", "bbo"] {
                let subscription = json!({"type": kind, "coin": coin});
                let message = json!({"method": "subscribe", "subscription": subscription});
                let sent = socket.send(Message::text(message.to_string())).await;
                sent.map_err(|err| err.to_string())?;
            }
            Ok::<_, String>(socket)
        };
        let mut book = None;
        match connected.await {
            Ok(mut socket) => {
                let (mut ping, mut heard) = (tokio::time::interval(PING), ws::Heard::default());
                let (mut whole, mut asked) = (tokio::time::interval(WHOLE), None);
                loop {
                    tokio::select! {
                        _ = whole.tick(), if asked.is_none() => {
                            let request = json!({"type": "l2Book", "coin": coin});
                            asked = Some(tokio::task::spawn_blocking(move || info(false, &request)));
                        }
                        got = async { asked.as_mut().expect("asked").await }, if asked.is_some() => {
                            asked = None;
                            // One not got leaves the stream's, seconds older.
                            if let Ok(Ok(data)) = got {
                                let text = json!({"channel": "l2Book", "data": data}).to_string();
                                if parse_book(&text, coin, &mut book)
                                    && books.send(book.clone().unwrap_or_default()).is_err()
                                {
                                    return;
                                }
                            }
                        }
                        message = socket.next() => match message {
                            Some(Ok(Message::Text(text))) => {
                                heard.heard();
                                if parse_book(&text, coin, &mut book)
                                    && books.send(book.clone().unwrap_or_default()).is_err()
                                {
                                    return;
                                }
                            }
                            Some(Ok(_)) => heard.heard(),
                            Some(Err(err)) => {
                                note(format!("hyperliquid book: {err}"));
                                break;
                            }
                            None => break,
                        },
                        _ = ping.tick() => {
                            let ping = Message::text(json!({"method": "ping"}).to_string());
                            if socket.send(ping).await.is_err() {
                                break;
                            }
                        }
                        alive = heard.quiet() => {
                            if !alive {
                                note("hyperliquid book: silent for a minute".into());
                                break;
                            }
                        }
                    }
                }
            }
            Err(err) => note(format!("hyperliquid book: {err}")),
        }
        note("hyperliquid book: reconnecting".into());
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

/// Brings `book` up to a message of `coin`'s: a whole book, `l2Book`'s, its bids then its asks
/// best first, or the best bid and ask, `bbo`'s, once there's a book. A whole book older than the
/// best bid and ask heard keeps them. Whether it changed.
fn parse_book(text: &str, coin: &str, book: &mut Option<Book>) -> bool {
    let Ok(message) = serde_json::from_str::<Value>(text) else {
        return false;
    };
    let data = &message["data"];
    let level = |level: &Value| Some((price(&level["px"])?, qty(&level["sz"])?));
    let ts = data["time"].as_i64().map(|ms| ms * MS);
    match (message["channel"].as_str(), ts, book.as_mut()) {
        _ if data["coin"] != coin => false,
        (Some("l2Book"), Some(ts), _) => {
            let side = |k: usize| -> Option<Vec<_>> {
                rows(&data["levels"][k]).iter().map(level).collect()
            };
            let (Some(bids), Some(asks)) = (side(0), side(1)) else {
                return false;
            };
            let mut whole = Book::of(ts, &bids, &asks);
            if let Some(newer) = book.as_ref().filter(|book| book.ts > ts) {
                let best = |level: Option<(&Price, &Qty)>| level.map(|(price, qty)| (*price, *qty));
                whole.top(
                    newer.ts,
                    best(newer.bids.last_key_value()),
                    best(newer.asks.first_key_value()),
                );
            }
            *book = Some(whole);
            true
        }
        // A side with no orders is null.
        (Some("bbo"), Some(ts), Some(book)) => {
            let (bid, ask) = (level(&data["bbo"][0]), level(&data["bbo"][1]));
            book.top(ts, bid, ask);
            true
        }
        _ => false,
    }
}

/// `coin`'s last 30 minutes' bars, a minute each, and its last trades. Hyperliquid's candles
/// don't say how much was bought.
pub fn recent(coin: &str) -> Result<Recent, String> {
    let (to, step) = (now(), Interval::M1.nanos());
    let bars = candles(false, coin, Interval::M1, to - 30 * step, to)?;
    let trades = info(false, &json!({"type": "recentTrades", "coin": coin}))?;
    let mut trades: Vec<Trade> = (rows(&trades).iter().map(parse_trade))
        .collect::<Option<_>>()
        .ok_or("Hyperliquid sent a trade that isn't one")?;
    trades.sort_by_key(|trade| trade.ts);
    Ok(Recent {
        step,
        bars: bars.into_iter().map(|bar| (bar, None)).collect(),
        trades,
    })
}

/// Connects and subscribes to `symbols`' best bids and offers, trades and candles.
async fn connect(
    testnet: bool,
    symbols: &[(String, InstrumentId)],
    interval: Interval,
) -> Result<ws::Socket, String> {
    let mut socket = ws::connect(ws_url(testnet)).await?;
    for (coin, _) in symbols {
        for subscription in [
            json!({"type": "bbo", "coin": coin}),
            json!({"type": "trades", "coin": coin}),
            json!({"type": "candle", "coin": coin, "interval": interval_name(interval)}),
        ] {
            let message = json!({"method": "subscribe", "subscription": subscription});
            let sent = socket.send(Message::text(message.to_string())).await;
            sent.map_err(|err| err.to_string())?;
        }
    }
    Ok(socket)
}

/// Sends the bars that closed since each symbol's next one, from REST. Says how many it found,
/// and what it couldn't fetch, which a later bar then skips over. False once nobody listens.
async fn catch_up(
    testnet: bool,
    symbols: &[(String, InstrumentId)],
    interval: Interval,
    bars: &mut Bars,
    events: &Sender<Event>,
) -> bool {
    let (step, to) = (interval.nanos(), now());
    let mut found = Vec::new();
    for (k, (coin, id)) in symbols.iter().enumerate() {
        let from = bars.next[k];
        if from + step > to {
            continue; // None has closed since.
        }
        let name = coin.clone();
        // curl blocks, and the stream runs on this thread.
        let fetched =
            tokio::task::spawn_blocking(move || candles(testnet, &name, interval, from, to));
        match fetched
            .await
            .map_err(|err| err.to_string())
            .and_then(|got| got)
        {
            Ok(got) => found.extend(got.into_iter().map(|bar| (k, *id, bar))),
            Err(err) => note(format!("hyperliquid feed: {coin}'s missed bars: {err}")),
        }
    }
    let caught = caught_up(found, &mut bars.next, step);
    if !caught.is_empty() {
        note(format!(
            "hyperliquid feed: caught up on {} bar(s) from REST",
            caught.len()
        ));
    }
    caught.into_iter().all(|event| events.send(event).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: InstrumentId = InstrumentId(3);
    const MINUTE: Ts = 60_000 * MS;

    fn symbols() -> Vec<(String, InstrumentId)> {
        vec![("BTC".into(), ID)]
    }

    fn bars() -> Bars {
        Bars {
            step: MINUTE,
            forming: vec![None],
            next: vec![0],
        }
    }

    #[test]
    fn a_book_is_whole_from_l2book_and_kept_at_its_best_by_bbo() {
        let mut book = None;
        let bbo = r#"{"channel": "bbo", "data": {"coin": "BTC", "time": 2,
            "bbo": [{"px": "99.5", "sz": "7", "n": 1}, null]}}"#;
        assert!(!parse_book(bbo, "BTC", &mut book), "nothing to keep yet");
        let whole = r#"{"channel": "l2Book", "data": {"coin": "BTC", "time": 1,
            "levels": [[{"px": "100", "sz": "1", "n": 1}, {"px": "99", "sz": "2", "n": 3}],
            [{"px": "101", "sz": "3", "n": 1}]]}}"#;
        assert!(parse_book(whole, "BTC", &mut book));
        assert!(!parse_book(
            &whole.replace("\"BTC\"", "\"ETH\""),
            "BTC",
            &mut book
        ));
        // The best bid down to 99.5, crossing 100; no ask said, so the asks stay.
        assert!(parse_book(bbo, "BTC", &mut book));
        assert_eq!(
            book.clone().unwrap().json(5),
            json!({"ts": 2 * MS, "bids": [["99.5", "7"], ["99", "2"]], "asks": [["101", "3"]]})
        );
        // A whole book from before that keeps the best bid and ask the book had since: 100.5
        // was asked for before 101 was the best.
        let older = r#"{"channel": "l2Book", "data": {"coin": "BTC", "time": 1,
            "levels": [[{"px": "100", "sz": "1", "n": 1}, {"px": "98", "sz": "4", "n": 1}],
            [{"px": "100.5", "sz": "5", "n": 1}, {"px": "102", "sz": "6", "n": 2}]]}}"#;
        assert!(parse_book(older, "BTC", &mut book));
        let asks = [["101", "3"], ["102", "6"]];
        let bids = [["99.5", "7"], ["98", "4"]];
        assert_eq!(
            book.unwrap().json(5),
            json!({"ts": 2 * MS, "bids": bids, "asks": asks})
        );
    }

    #[test]
    fn tickers_are_of_what_can_be_traded() {
        let state = |price: &str| {
            json!({"markPx": price, "prevDayPx": "40.0", "dayNtlVlm": "9.5", "openInterest": "3",
                "funding": "0.0000125"})
        };
        let json = json!([
            {"universe": [{"name": "MATIC", "isDelisted": true}, {"name": "kPEPE"}]},
            [state("1.0"), state("50.0")]
        ]);
        let ticker = Ticker {
            symbol: "hyperliquid:kPEPE".into(),
            price: 50.0,
            change: 25.0,
            turnover: 9.5,
            funding: Some(yearly(0.0000125, 1.0)),
            open_interest: Some(150.0),
            name: String::new(),
        };
        assert_eq!(parse_tickers(&json), [ticker]);
    }

    #[test]
    fn quotes_and_trades_become_events() {
        // As Hyperliquid sent them.
        let bbo = r#"{"channel": "bbo", "data": {"coin": "BTC", "time": 1797267521384, "bbo": [{"px": "46856.0", "sz": "3.85954", "n": 16}, {"px": "46857.0", "sz": "7.93407", "n": 39}]}}"#;
        let events = parse_message(bbo, &symbols(), &mut bars());
        let [Event::Quote { id, quote }] = events[..] else {
            panic!("{events:?}")
        };
        assert_eq!((id, quote.ts), (ID, 1_797_267_521_384 * MS));
        assert_eq!(
            (quote.bid, quote.ask_qty),
            (Price::from_f64(46_856.0), Qty::from_f64(7.93407))
        );
        let empty = bbo.replace(r#"{"px": "46857.0", "sz": "7.93407", "n": 39}"#, "null");
        assert!(
            parse_message(&empty, &symbols(), &mut bars()).is_empty(),
            "one side empty"
        );

        let trades = r#"{"channel": "trades", "data": [{"coin": "BTC", "side": "B", "px": "46856.0", "sz": "0.08536", "time": 1797267519944, "hash": "0x04", "tid": 334176048144445, "users": ["0xbb", "0x25"]}, {"coin": "ETH", "side": "A", "px": "1445.9", "sz": "1", "time": 1797267519944, "tid": 1}, {"coin": "BTC", "side": "B", "px": "46857.0", "sz": "0.00201", "time": 1797267519945, "tid": 2}]}"#;
        let events = parse_message(trades, &symbols(), &mut bars());
        let [
            Event::Trade { trade: first, .. },
            Event::Trade { trade: last, .. },
        ] = events[..]
        else {
            panic!("{events:?}")
        };
        assert_eq!(
            (first.qty, last.price, last.ts, first.taker),
            (
                Qty::from_f64(0.08536),
                Price::from_f64(46_857.0),
                1_797_267_519_945 * MS,
                Some(Side::Buy)
            )
        );
    }

    #[test]
    fn a_bar_closes_when_the_next_starts_or_it_settles() {
        let candle = |minute: i64, close: &str| {
            json!({"channel": "candle", "data": {"t": minute * 60_000, "T": minute * 60_000 + 59_999,
                "s": "BTC", "i": "1m", "o": "1", "c": close, "h": "3", "l": "0.5", "v": "10", "n": 5}})
            .to_string()
        };
        let mut bars = bars();
        let mut parse = |text: String| parse_message(&text, &symbols(), &mut bars);
        assert!(parse(candle(10, "1.5")).is_empty());
        assert!(parse(candle(10, "2")).is_empty(), "still forming");
        let closed = parse(candle(11, "2.5"));
        let [Event::Bar { id, ts, bar }] = closed[..] else {
            panic!("{closed:?}")
        };
        assert_eq!((id, bar.ts, ts), (ID, 10 * MINUTE, 11 * MINUTE));
        assert_eq!(bar.close, Price::from_f64(2.0), "its last update");
        assert!(parse(candle(10, "9")).is_empty(), "late, and sent already");

        // Nothing traded since minute 11: it goes out once it has settled.
        assert!(
            bars.settled(&symbols(), 12 * MINUTE + SETTLE - 1)
                .is_empty()
        );
        let settled = bars.settled(&symbols(), 12 * MINUTE + SETTLE);
        assert!(matches!(settled[..], [Event::Bar { bar, .. }] if bar.ts == 11 * MINUTE));
        assert_eq!(bars.next, [12 * MINUTE]);

        // A reconnect brought minutes 12 and 13 from REST: the stale 12 isn't sent again.
        bars.forming[0] = candle_bar(12);
        bars.next[0] = 14 * MINUTE;
        let mut parse = |text: String| parse_message(&text, &symbols(), &mut bars);
        assert!(parse(candle(14, "1")).is_empty());
    }

    fn candle_bar(minute: i64) -> Option<Bar> {
        Some(Bar {
            ts: minute * MINUTE,
            ..Bar::default()
        })
    }

    #[test]
    fn meta_gives_the_asset_and_its_steps() {
        let meta = json!({"universe": [
            {"name": "SOL", "szDecimals": 2, "maxLeverage": 20},
            {"name": "BTC", "szDecimals": 5, "maxLeverage": 40}]});
        assert_eq!(asset(&meta, "BTC"), Some((1, 5)));
        let btc = parse_instrument(&meta, "BTC").unwrap();
        assert_eq!(
            (btc.tick, btc.lot),
            (Price::from_f64(0.1), Qty::from_f64(0.00001))
        );
        assert_eq!((btc.currency.as_str(), btc.venue.as_str()), ("USDC", VENUE));
        assert!(parse_instrument(&meta, "NOPE").is_err());
        let bar = candle(
            &json!({"t": 1681923600000_i64, "T": 1681924499999_i64, "s": "BTC",
            "i": "15m", "o": "29295.0", "c": "29258.0", "h": "29309.0", "l": "29250.0",
            "v": "0.98639", "n": 189}),
        )
        .unwrap();
        assert_eq!(
            (bar.ts, bar.low, bar.volume),
            (
                1_681_923_600_000 * MS,
                Price::from_f64(29_250.0),
                Qty::from_f64(0.98639)
            )
        );
    }
}
