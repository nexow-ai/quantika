//! Live prices by symbol, for anything that shows or trades them: [`follow`] some symbols, and
//! each of their prices comes as it trades. One connection a source serves every symbol anyone
//! follows: Yahoo's stream for its own symbols, `AAPL`, `EURUSD=X`, `BTC-USD`, and Binance's for
//! `binance:BTCUSDT`, whose price is halfway between its best bid and ask. Other venues' symbols
//! never come: ask them as before.
//!
//! Yahoo's stream sends a market's price once every few seconds at most, two or three seconds
//! after it was that, and a stock's before and after its session too, which [`Tick::regular`]
//! tells apart. A market that's delayed comes as late here, by [`Tick::at`]. Binance's come as
//! the price changes, at once.

use std::collections::{BTreeSet, HashMap};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::thread;
use std::time::Duration;

use base64ct::{Base64, Encoding};
use futures_util::{SinkExt, StreamExt};
use quantika_core::Ts;
use quantika_core::time::now;
use serde_json::{Value, json};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use crate::binance::MS;
use crate::note;
use crate::ws::{self, Message};

/// A price as it trades.
#[derive(Clone, Debug, PartialEq)]
pub struct Tick {
    /// As it was followed.
    pub symbol: String,
    pub price: f64,
    /// When it was that price, by the source's clock. Binance's quotes are when they came.
    pub at: Ts,
    /// Whether it's of its market's regular session: a stock's before and after it aren't.
    pub regular: bool,
    /// Since the last close, in percent, where the source says.
    pub change: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Source {
    Yahoo,
    Binance,
}

/// The source of `symbol`, and its name there: None for a venue with no stream here.
fn source(symbol: &str) -> Option<(Source, &str)> {
    match symbol.split_once(':') {
        None => Some((Source::Yahoo, symbol)),
        Some(("yahoo", name)) => Some((Source::Yahoo, name)),
        Some(("binance", name)) => Some((Source::Binance, name)),
        Some(_) => None,
    }
}

/// Whether `symbol`'s prices come live here.
pub fn covers(symbol: &str) -> bool {
    source(symbol).is_some_and(|(_, name)| !name.is_empty())
}

struct Follower {
    /// Each symbol as it was followed, by its source and its name there.
    wants: HashMap<(Source, String), Vec<String>>,
    send: Box<dyn FnMut(Tick) -> bool + Send>,
}

#[derive(Default)]
struct Hub {
    next: u64,
    followers: HashMap<u64, Follower>,
    /// Each source's connection, which takes all it's to follow each time that changes.
    sources: HashMap<Source, (UnboundedSender<BTreeSet<String>>, BTreeSet<String>)>,
}

fn hub() -> std::sync::MutexGuard<'static, Hub> {
    static HUB: OnceLock<Mutex<Hub>> = OnceLock::new();
    let hub = HUB.get_or_init(Mutex::default);
    hub.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Hub {
    fn add(&mut self, symbols: &[String], send: impl FnMut(Tick) -> bool + Send + 'static) -> u64 {
        let id = self.next;
        self.next += 1;
        let follower = Follower {
            wants: wants(symbols),
            send: Box::new(send),
        };
        self.followers.insert(id, follower);
        id
    }

    /// Tells each source what all followers want of it, where that changed.
    fn tell(&mut self) {
        for source in [Source::Yahoo, Source::Binance] {
            let all: BTreeSet<String> = (self.followers.values())
                .flat_map(|one| one.wants.keys())
                .filter(|(of, _)| *of == source)
                .map(|(_, name)| name.clone())
                .collect();
            if let Some((_, told)) = self.sources.get(&source)
                && *told == all
            {
                continue;
            }
            if all.is_empty() && !self.sources.contains_key(&source) {
                continue;
            }
            let (to, told) = (self.sources)
                .entry(source)
                .or_insert_with(|| (start(source), BTreeSet::new()));
            let _ = to.send(all.clone());
            *told = all;
        }
    }

    /// Sends `name`'s price from `source` to all who follow it, and forgets those who stopped.
    fn deliver(&mut self, source: Source, name: &str, tick: &Tick) {
        let key = (source, name.to_owned());
        let mut gone = Vec::new();
        for (id, one) in &mut self.followers {
            for symbol in one.wants.get(&key).into_iter().flatten() {
                let tick = Tick {
                    symbol: symbol.clone(),
                    ..tick.clone()
                };
                if !(one.send)(tick) {
                    gone.push(*id);
                    break;
                }
            }
        }
        if !gone.is_empty() {
            self.followers.retain(|id, _| !gone.contains(id));
            self.tell();
        }
    }
}

/// What [`follow`] follows, until it's dropped.
pub struct Following(u64);

impl Following {
    /// Follows `symbols` from now on, in place of those before.
    pub fn set(&self, symbols: &[String]) {
        let mut hub = hub();
        if let Some(one) = hub.followers.get_mut(&self.0) {
            one.wants = wants(symbols);
        }
        hub.tell();
    }
}

impl Drop for Following {
    fn drop(&mut self) {
        let mut hub = hub();
        hub.followers.remove(&self.0);
        hub.tell();
    }
}

fn wants(symbols: &[String]) -> HashMap<(Source, String), Vec<String>> {
    let mut wants: HashMap<_, Vec<String>> = HashMap::new();
    for symbol in symbols.iter().filter(|symbol| covers(symbol)) {
        let Some((source, name)) = source(symbol) else {
            continue;
        };
        let all = wants.entry((source, name.to_owned())).or_default();
        if !all.contains(symbol) {
            all.push(symbol.clone());
        }
    }
    wants
}

/// Sends each price of `symbols` to `send` as it comes, on a thread of the source's, until
/// what this returns is dropped or `send` says false, as a channel's sender does once nobody
/// receives: `follow(&symbols, move |tick| tx.send(tick).is_ok())`. `send` mustn't wait, nor
/// follow anything itself.
pub fn follow(symbols: &[String], send: impl FnMut(Tick) -> bool + Send + 'static) -> Following {
    let mut hub = hub();
    let id = hub.add(symbols, send);
    hub.tell();
    Following(id)
}

/// Starts `source`'s connection, on a thread of its own, which follows what it's sent.
fn start(source: Source) -> UnboundedSender<BTreeSet<String>> {
    let (to, asked) = unbounded_channel();
    thread::spawn(move || match ws::runtime() {
        Ok(runtime) => runtime.block_on(keep(source, asked)),
        Err(err) => note(format!("live prices: {err}")),
    });
    to
}

impl Source {
    fn url(self) -> &'static str {
        match self {
            Source::Yahoo => "wss://streamer.finance.yahoo.com/?version=2",
            Source::Binance => "wss://data-stream.binance.vision/stream",
        }
    }

    /// What asks it to start following `names`, or to stop.
    fn asks(self, names: Vec<&String>, start: bool) -> String {
        match self {
            Source::Yahoo => {
                let key = if start { "subscribe" } else { "unsubscribe" };
                Value::Object([(key.to_owned(), json!(names))].into_iter().collect())
            }
            Source::Binance => {
                let streams: Vec<String> = (names.iter())
                    .map(|name| format!("{}@bookTicker", name.to_lowercase()))
                    .collect();
                let method = if start { "SUBSCRIBE" } else { "UNSUBSCRIBE" };
                json!({"method": method, "params": streams, "id": 1})
            }
        }
        .to_string()
    }

    /// The name and the price in one of its messages, which came at `came`.
    fn parse(self, text: &str, came: Ts) -> Option<(String, Tick)> {
        let message: Value = serde_json::from_str(text).ok()?;
        match self {
            Source::Yahoo => yahoo_tick(&Base64::decode_vec(message["message"].as_str()?).ok()?),
            Source::Binance => {
                let data = &message["data"];
                let number = |key| data[key].as_str()?.parse::<f64>().ok();
                let tick = Tick {
                    symbol: String::new(),
                    price: (number("b")? + number("a")?) / 2.0,
                    at: came,
                    regular: true,
                    change: None,
                };
                Some((data["s"].as_str()?.to_owned(), tick))
            }
        }
    }
}

/// The name and the price in one of Yahoo's messages: a protocol buffer of its `PricingData`,
/// where 1 is the symbol, 2 the price, 3 when in milliseconds, 7 the session, regular's 1,
/// and 8 the change in percent.
///
/// ponytail: Yahoo's prices are 32-bit floats, seven digits: a whole cent of a price over
/// 131,072 can be one off.
fn yahoo_tick(bytes: &[u8]) -> Option<(String, Tick)> {
    let mut at = 0;
    let varint = |at: &mut usize| {
        let mut value = 0u64;
        for shift in (0..64).step_by(7) {
            let byte = *bytes.get(*at)?;
            *at += 1;
            value |= u64::from(byte & 0x7f) << shift;
            if byte < 0x80 {
                return Some(value);
            }
        }
        None
    };
    let (mut name, mut price, mut when, mut session, mut change) = (None, None, None, 0, None);
    while at < bytes.len() {
        let key = varint(&mut at)?;
        let field = key >> 3;
        match key & 7 {
            0 => {
                let value = varint(&mut at)?;
                match field {
                    // A sint64, zigzag.
                    3 => when = Some((value >> 1) as i64 ^ -((value & 1) as i64)),
                    7 => session = value,
                    _ => {}
                }
            }
            1 => at += 8,
            2 => {
                let long = varint(&mut at)? as usize;
                let text = bytes.get(at..at.checked_add(long)?)?;
                if field == 1 {
                    name = Some(String::from_utf8(text.to_vec()).ok()?);
                }
                at += long;
            }
            5 => {
                let four: [u8; 4] = bytes.get(at..at + 4)?.try_into().ok()?;
                let value = f64::from(f32::from_le_bytes(four));
                match field {
                    2 => price = Some(value),
                    8 => change = Some(value),
                    _ => {}
                }
                at += 4;
            }
            _ => return None,
        }
    }
    let tick = Tick {
        symbol: String::new(),
        price: price.filter(|price| price.is_finite() && *price != 0.0)?,
        at: when? * MS,
        regular: session == 1,
        change,
    };
    Some((name?, tick))
}

/// Keeps `source`'s connection while there's anything to follow, following what `asked` says.
async fn keep(source: Source, mut asked: UnboundedReceiver<BTreeSet<String>>) {
    let mut wanted = BTreeSet::new();
    loop {
        while wanted.is_empty() {
            match asked.recv().await {
                Some(all) => wanted = all,
                None => return,
            }
        }
        match ws::connect(source.url()).await {
            Ok(mut socket) => {
                let (mut told, mut heard) = (BTreeSet::new(), ws::Heard::default());
                // Binance's best bid and ask change hundreds of times a second, their middle less.
                let mut last: HashMap<String, f64> = HashMap::new();
                loop {
                    let mut sent = true;
                    for (names, start) in [
                        (wanted.difference(&told).collect::<Vec<_>>(), true),
                        (told.difference(&wanted).collect(), false),
                    ] {
                        if !names.is_empty() {
                            let ask = Message::text(source.asks(names, start));
                            sent &= socket.send(ask).await.is_ok();
                        }
                    }
                    if !sent {
                        break;
                    }
                    told.clone_from(&wanted);
                    if wanted.is_empty() {
                        drop(socket.close(None).await);
                        break;
                    }
                    tokio::select! {
                        all = asked.recv() => match all {
                            Some(all) => wanted = all,
                            None => return,
                        },
                        message = socket.next() => match message {
                            Some(Ok(Message::Text(text))) => {
                                heard.heard();
                                if let Some((name, tick)) = source.parse(&text, now())
                                    && (source == Source::Yahoo
                                        || last.insert(name.clone(), tick.price) != Some(tick.price))
                                {
                                    hub().deliver(source, &name, &tick);
                                }
                            }
                            Some(Ok(_)) => heard.heard(),
                            Some(Err(err)) => {
                                note(format!("live prices: {err}"));
                                break;
                            }
                            None => break,
                        },
                        alive = heard.quiet() => {
                            if !alive || socket.send(Message::Ping(Default::default())).await.is_err() {
                                break;
                            }
                        }
                    }
                }
            }
            Err(err) => note(format!("live prices: {err}")),
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
        while let Ok(all) = asked.try_recv() {
            wanted = all;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_yahoo_message_is_its_symbol_price_time_and_session() {
        // BTC-USD's, as it came on 27 Dec 2026.
        let message = "CgdCVEMtVVNEFQ3DQUcY4Pr0mddoIgNVU0QqA0NDQzApOAFFHkBHP4kCAABef4QNbUI=";
        let (name, tick) = yahoo_tick(&Base64::decode_vec(message).unwrap()).unwrap();
        assert_eq!(name, "BTC-USD");
        assert_eq!(tick.price, 49603.05078125);
        assert_eq!(tick.at, 1_798_410_510_000 * MS);
        assert!(tick.regular);
        assert!((tick.change.unwrap() - 0.778).abs() < 0.001);
        // Before the session, which is 0, isn't sent: it isn't regular.
        let pre = "CgRBQVBMFQAAekMY4Pr0mddo";
        let (name, tick) = yahoo_tick(&Base64::decode_vec(pre).unwrap()).unwrap();
        assert_eq!(
            (name.as_str(), tick.price, tick.regular),
            ("AAPL", 250.0, false)
        );
        assert_eq!(yahoo_tick(b"\x0a\x09BTC"), None);
    }

    #[test]
    fn a_binance_quote_is_halfway_between_its_bid_and_ask() {
        let text = r#"{"stream":"btcusdt@bookTicker","data":{"u":1,"s":"BTCUSDT","b":"100.00","B":"1","a":"101.00","A":"2"}}"#;
        let (name, tick) = Source::Binance.parse(text, 7).unwrap();
        assert_eq!((name.as_str(), tick.price, tick.at), ("BTCUSDT", 100.5, 7));
        assert_eq!(Source::Binance.parse(r#"{"result":null,"id":1}"#, 7), None);
        let asks = |source: Source, start| {
            let asks = source.asks(vec![&"BTCUSDT".to_owned()], start);
            serde_json::from_str::<Value>(&asks).unwrap()
        };
        let streams = json!({"method": "SUBSCRIBE", "params": ["btcusdt@bookTicker"], "id": 1});
        assert_eq!(asks(Source::Binance, true), streams);
        assert_eq!(
            asks(Source::Yahoo, false),
            json!({"unsubscribe": ["BTCUSDT"]})
        );
    }

    #[test]
    fn each_follower_gets_its_own_symbols_as_it_named_them() {
        assert!(covers("AAPL") && covers("binance:BTCUSDT") && covers("yahoo:EURUSD=X"));
        assert!(!covers("hyperliquid:BTC") && !covers("binance:"));
        let symbols = |all: &[&str]| all.iter().map(|one| one.to_string()).collect::<Vec<_>>();
        // A hub of the test's own, which connects to nothing as it's never told to.
        let mut hub = Hub::default();
        let (one, ones) = std::sync::mpsc::channel();
        let (two, twos) = std::sync::mpsc::channel();
        hub.add(&symbols(&["AAPL", "yahoo:AAPL"]), move |tick| {
            one.send(tick).is_ok()
        });
        let second = hub.add(&symbols(&["AAPL", "binance:AAPL"]), move |tick| {
            two.send(tick).is_ok()
        });
        let tick = |price| Tick {
            symbol: String::new(),
            price,
            at: 1,
            regular: true,
            change: None,
        };
        hub.deliver(Source::Yahoo, "AAPL", &tick(1.0));
        let named: Vec<String> = ones.try_iter().map(|tick| tick.symbol).collect();
        assert_eq!(named, ["AAPL", "yahoo:AAPL"]);
        assert_eq!(twos.try_iter().count(), 1);
        hub.deliver(Source::Binance, "AAPL", &tick(2.0));
        assert_eq!((ones.try_iter().count(), twos.try_iter().count()), (0, 1));
        // One whose receiver is gone is forgotten.
        hub.followers.get_mut(&second).unwrap().wants = wants(&[]);
        drop(ones);
        hub.deliver(Source::Yahoo, "AAPL", &tick(3.0));
        assert_eq!(hub.followers.keys().collect::<Vec<_>>(), [&second]);
        assert!(hub.sources.is_empty());
    }
}
