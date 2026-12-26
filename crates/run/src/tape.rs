//! `quantika-cli tape`: a symbol's live quotes and trades, as a table for people or as lines of
//! JSON for the app's Tape pane, which runs it as a process of its own: ending that ends the
//! venue's connection at once, and a flood of trades is batched before the app sees any.

use std::collections::VecDeque;
use std::io::{self, Write};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use quantika_core::time::{DAY, SECOND, now};
use quantika_core::{Event, InstrumentId, Interval, Price, Quote, Side, Trade, Ts};
use quantika_data::binance::{self, Market};
use quantika_data::book::{Book, Recent};
use quantika_data::{alpaca, binance_options, deribit, dex, hyperliquid, ibkr, oanda, yahoo};
use serde_json::{Value, json};

use crate::commands::split_symbol;

pub const USAGE: &str = "tape SYMBOL [--json]
         A symbol's live trades as they happen, until Ctrl+C: binance:BTCUSDT,
         binance-usdm:BTCUSDT, hyperliquid:BTC, deribit:BTC-PERPETUAL, or alpaca:SPY with its
         keys. oanda:EUR_USD has quotes only. Whether each was a buy or a sell is the venue's
         word, but for Alpaca's, which are guessed from the quotes. --json prints quotes too, ten
         times a second at most, and for Binance, Hyperliquid and Deribit the order book's 100
         best levels a side as it changes, for OANDA its few price tiers, after a first line of
         the recent bars, with how much was bought, and trades.";

/// How long trades gather before they're printed, each time on a tenth of a second of the clock,
/// for the app to draw what several tapes say at once.
const EVERY: Duration = Duration::from_millis(100);
/// The longest it prints nothing as JSON, for it to notice when nobody reads any more.
const QUIET: Duration = Duration::from_secs(1);
/// The most trades of one batch printed as JSON, the newest. All are counted.
const MOST: usize = 200;
/// The most levels of each side of the book printed as JSON, the best.
const LEVELS: usize = 100;

/// Tells buys from sells where the venue doesn't, by the last quote and trade.
#[derive(Default)]
struct Sides {
    quote: Option<Quote>,
    last: Option<(Price, Option<Side>)>,
}

impl Sides {
    /// What the venue says, else Lee and Ready's rule: at the ask or over it a buy, at the bid or under it a sell; with
    /// no quote, or between, a buy if the price last came up to it and a sell if it came down.
    ///
    /// Only a guess: quotes and trades come apart, and a quote has often moved by the time its
    /// trade shows. On Binance's BTCUSDT it was right two times in three.
    fn of(&mut self, trade: &Trade) -> Option<Side> {
        let price = trade.price;
        let (over, under) = (self.quote).map_or((false, false), |quote| {
            (price >= quote.ask, price <= quote.bid)
        });
        let side = trade.taker.or(match (over, under) {
            (true, false) => Some(Side::Buy),
            (false, true) => Some(Side::Sell),
            _ => self.last.and_then(|(last, side)| match price.cmp(&last) {
                std::cmp::Ordering::Greater => Some(Side::Buy),
                std::cmp::Ordering::Less => Some(Side::Sell),
                std::cmp::Ordering::Equal => side,
            }),
        });
        self.last = Some((price, side));
        side
    }
}

/// What came in [`EVERY`].
#[derive(Default)]
struct Batch {
    quote: Option<Quote>,
    /// The newest, the last last.
    trades: VecDeque<(Trade, Option<Side>)>,
    count: u64,
    /// How much was bought and sold.
    bought: f64,
    sold: f64,
    /// The book, if it changed.
    book: Option<Book>,
}

impl Batch {
    fn take(&mut self, event: &Event, sides: &mut Sides) {
        match *event {
            Event::Quote { quote, .. } => {
                sides.quote = Some(quote);
                self.quote = Some(quote);
            }
            Event::Trade { trade, .. } => {
                let side = sides.of(&trade);
                self.count += 1;
                match side {
                    Some(Side::Buy) => self.bought += trade.qty.to_f64(),
                    Some(Side::Sell) => self.sold += trade.qty.to_f64(),
                    None => {}
                }
                if self.trades.len() == MOST {
                    self.trades.pop_front();
                }
                self.trades.push_back((trade, side));
            }
            _ => {}
        }
    }

    /// As a line of JSON. Prices and sizes are strings, as exact as the venue's.
    fn json(&self) -> Value {
        let mut line = json!({});
        if let Some(quote) = self.quote {
            line["quote"] = json!({
                "bid": quote.bid.to_string(),
                "bid_qty": quote.bid_qty.to_string(),
                "ask": quote.ask.to_string(),
                "ask_qty": quote.ask_qty.to_string(),
            });
        }
        if let Some(book) = &self.book {
            line["book"] = book.json(LEVELS);
        }
        if self.count > 0 {
            let trades = (self.trades.iter()).map(|(trade, side)| {
                json!({
                    "ts": trade.ts,
                    "price": trade.price.to_string(),
                    "qty": trade.qty.to_string(),
                    "side": side.map(Side::name),
                })
            });
            line["trades"] = trades.collect();
            line["count"] = json!(self.count);
            line["bought"] = json!(self.bought);
            line["sold"] = json!(self.sold);
        }
        line
    }

    /// As a table's rows.
    fn text(&self) -> String {
        (self.trades.iter())
            .map(|(trade, side)| {
                format!(
                    "{}  {:<4} {:>16} {:>18}\n",
                    clock(trade.ts),
                    side.map_or("", Side::name),
                    trade.price.to_string(),
                    trade.qty.to_string()
                )
            })
            .collect()
    }
}

/// The time of day of `ts` to the millisecond, UTC: `14:30:05.123`.
pub fn clock(ts: Ts) -> String {
    let of_day = ts.rem_euclid(DAY);
    let (seconds, millis) = (of_day / SECOND, of_day % SECOND / 1_000_000);
    let (hour, minute, second) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    format!("{hour:02}:{minute:02}:{second:02}.{millis:03}")
}

/// Whether `symbol` is of a venue with live trades or quotes, or why it isn't.
pub fn check(symbol: &str) -> Result<(), String> {
    match split_symbol(symbol)? {
        (yahoo::VENUE, _) => Err(format!(
            "Yahoo has no live trades: name a venue's, like alpaca:{symbol} or binance:BTCUSDT"
        )),
        (ibkr::VENUE, _) => Err("Interactive Brokers sends bars here, not trades".into()),
        (venue @ (binance_options::VENUE | dex::VENUE), _) => {
            Err(format!("{venue} sends prices here, not live trades"))
        }
        (_, "") => Err(format!("{symbol} which?")),
        _ => Ok(()),
    }
}

/// Starts `symbol`'s feed into `events`, and its book's into `books`, if given, where its venue
/// sends one. What it returns keeps OANDA's running.
fn start(
    symbol: &str,
    events: Sender<Event>,
    books: Option<Sender<Book>>,
) -> Result<Option<oanda::Feed>, String> {
    check(symbol)?;
    let (venue, name) = split_symbol(symbol)?;
    let symbols = vec![(name.to_owned(), InstrumentId(0))];
    // Feeds send bars too: as few as they can, from now on.
    let (next, interval) = (vec![now()], Interval::D1);
    match Market::from_venue(venue) {
        Some(market) => {
            // Its stream says nothing about a symbol there isn't, but there's no book of one.
            let first = binance::snapshot(market, name)?;
            binance::feed(market, false, symbols, next, interval, events, None);
            if let Some(books) = books {
                binance::book(market, name, Some(first), books);
            }
        }
        None if venue == hyperliquid::VENUE => {
            hyperliquid::asset(&hyperliquid::meta_of(false, name)?, name).ok_or_else(|| {
                format!("hyperliquid has no {name}: its names look like BTC, or xyz:TSLA")
            })?;
            hyperliquid::feed(false, symbols, next, interval, events, None);
            if let Some(books) = books {
                hyperliquid::book(name, books);
            }
        }
        None if venue == deribit::VENUE => {
            deribit::instrument(name)?;
            deribit::live(name, events, books);
        }
        None if venue == alpaca::VENUE => {
            let keys = alpaca::Keys::from_env()?;
            alpaca::feed(keys, symbols, next, interval, events, None);
        }
        None => {
            let client = oanda::Client::data()?;
            oanda::instrument(&client, name)?;
            let feed = oanda::feed(client, symbols, next, interval, events, books, None);
            return Ok(Some(feed));
        }
    }
    Ok(None)
}

/// `symbol`'s recent bars and trades, fetched on a thread of their own, where its venue has them.
fn recent(symbol: &str) -> Option<Receiver<Result<Recent, String>>> {
    let (venue, name) = split_symbol(symbol).ok()?;
    let (venue, name) = (venue.to_owned(), name.to_owned());
    let market = Market::from_venue(&venue);
    let venues = [hyperliquid::VENUE, deribit::VENUE];
    (market.is_some() || venues.contains(&venue.as_str())).then_some(())?;
    let (send, came) = mpsc::channel();
    thread::spawn(move || {
        let recent = match market {
            Some(market) => binance::recent(market, &name),
            None if venue == hyperliquid::VENUE => hyperliquid::recent(&name),
            None => deribit::recent(&name),
        };
        drop(send.send(recent));
    });
    Some(came)
}

/// How long after `now` the next batch is due.
fn left(now: Ts) -> Duration {
    let every = EVERY.as_nanos() as i64;
    Duration::from_nanos((every - now.rem_euclid(every)) as u64)
}

/// Prints the live trades of the symbol `args` name until it's stopped, or nobody reads them.
pub fn run(args: &[String]) -> Result<(), String> {
    let as_json = args.iter().any(|arg| arg == "--json");
    let names: Vec<&String> = args.iter().filter(|arg| *arg != "--json").collect();
    let [symbol] = names[..] else {
        return Err(format!("usage: quantika-cli {USAGE}"));
    };
    let (events, received) = mpsc::channel();
    let (books, booked) = mpsc::channel();
    let _feed = start(symbol, events, as_json.then_some(books))?;
    let mut recent = as_json.then(|| recent(symbol)).flatten();
    let mut out = io::stdout().lock();
    let (mut sides, mut printed) = (Sides::default(), Instant::now());
    loop {
        let mut batch = Batch::default();
        let until = Instant::now() + left(now());
        while let Some(left) = until.checked_duration_since(Instant::now()) {
            match received.recv_timeout(left) {
                Ok(event) => batch.take(&event, &mut sides),
                Err(RecvTimeoutError::Timeout) => break,
                Err(RecvTimeoutError::Disconnected) => return Err("the feed ended".into()),
            }
        }
        batch.book = booked.try_iter().last();
        let mut said = String::new();
        if let Some(came) = recent.as_ref().and_then(|came| came.try_recv().ok()) {
            let history = came.map_or_else(|err| json!({"error": err}), |recent| recent.json());
            said = format!("{}\n", json!({"history": history}));
            recent = None;
        }
        let quiet = batch.count == 0 && batch.quote.is_none() && batch.book.is_none();
        if quiet && said.is_empty() && printed.elapsed() < QUIET {
            continue;
        }
        printed = Instant::now();
        said += &match as_json {
            true => format!("{}\n", batch.json()),
            false => batch.text(),
        };
        // Nobody reads any more: an end like any other.
        if out
            .write_all(said.as_bytes())
            .and_then(|()| out.flush())
            .is_err()
        {
            return Ok(());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quantika_core::Qty;

    fn quote(bid: f64, ask: f64) -> Event {
        Event::Quote {
            id: InstrumentId(0),
            quote: Quote {
                ts: 0,
                bid: Price::from_f64(bid),
                bid_qty: Qty::from_f64(1.5),
                ask: Price::from_f64(ask),
                ask_qty: Qty::from_f64(2.0),
            },
        }
    }

    fn trade(price: f64, qty: f64) -> Event {
        Event::Trade {
            id: InstrumentId(0),
            trade: Trade {
                ts: 1_766_325_605_123_000_000,
                price: Price::from_f64(price),
                qty: Qty::from_f64(qty),
                taker: None,
            },
        }
    }

    #[test]
    fn a_trade_s_side_goes_by_the_quote_and_then_by_where_the_price_came_from() {
        use Side::{Buy, Sell};
        let mut sides = Sides::default();
        let of = |sides: &mut Sides, event: Event| {
            let mut batch = Batch::default();
            batch.take(&event, sides);
            batch.trades.pop_back().and_then(|(_, side)| side)
        };
        // Before any quote: nothing to go by, then the way the price moved, and then the same
        // as the trade before at the same price.
        for (price, side) in [
            (100.0, None),
            (100.0, None),
            (101.0, Some(Buy)),
            (101.0, Some(Buy)),
            (100.5, Some(Sell)),
        ] {
            assert_eq!(of(&mut sides, trade(price, 1.0)), side, "{price}");
        }
        of(&mut sides, quote(99.0, 100.0));
        for (price, side) in [
            (100.0, Buy),
            (100.2, Buy),
            (99.0, Sell),
            (98.0, Sell),
            // Between the two, up from 98, then down.
            (99.5, Buy),
            (99.4, Sell),
        ] {
            assert_eq!(of(&mut sides, trade(price, 1.0)), Some(side), "{price}");
        }
        // The venue's word goes before the quote's.
        let Event::Trade { id, trade: sold } = trade(100.2, 1.0) else {
            unreachable!()
        };
        let sold = Trade {
            taker: Some(Sell),
            ..sold
        };
        assert_eq!(of(&mut sides, Event::Trade { id, trade: sold }), Some(Sell));
        of(&mut sides, trade(99.4, 1.0));
        // Bid and ask at one price say nothing about a trade there: it came up from 99.4.
        of(&mut sides, quote(100.0, 100.0));
        assert_eq!(of(&mut sides, trade(100.0, 1.0)), Some(Buy));
    }

    #[test]
    fn a_flood_keeps_the_newest_trades_and_counts_them_all() {
        let (mut batch, mut sides) = (Batch::default(), Sides::default());
        batch.take(&quote(99.0, 100.0), &mut sides);
        for k in 0..100_000 {
            let price = if k % 4 == 0 { 99.0 } else { 100.0 };
            batch.take(&trade(price, 0.5), &mut sides);
        }
        assert_eq!((batch.trades.len(), batch.count), (MOST, 100_000));
        assert_eq!((batch.bought, batch.sold), (37_500.0, 12_500.0));
        let line = batch.json();
        assert_eq!(line["trades"].as_array().unwrap().len(), MOST);
        assert_eq!(line["quote"]["bid_qty"], "1.5");
        assert_eq!(
            line["trades"][MOST - 1],
            json!({"ts": 1_766_325_605_123_000_000_i64, "price": "100", "qty": "0.5",
                "side": "buy"})
        );
        assert!(line.to_string().len() < 20_000, "a line stays short");
        assert_eq!(Batch::default().json(), json!({}), "quiet");
        // A book of a thousand levels a side shows its best hundred.
        let levels: Vec<_> = (1..=1000)
            .map(|k| (Price::from_f64(k as f64), Qty::from_f64(1.0)))
            .collect();
        let (bids, asks) = levels.split_at(500);
        batch.book = Some(Book::of(0, bids, asks));
        let line = batch.json();
        assert_eq!(line["book"]["bids"].as_array().unwrap().len(), LEVELS);
        assert_eq!(line["book"]["bids"][0][0], "500");
        assert_eq!(line["book"]["asks"][0][0], "501");
        assert!(
            line.to_string().len() < 30_000,
            "a line with its book stays short"
        );
        assert_eq!(batch.text().lines().count(), MOST);
    }

    #[test]
    fn times_and_symbols_read_right() {
        assert_eq!(clock(1_766_325_605_123_000_000), "14:00:05.123");
        // Batches end on the clock's tenths, and one that starts there lasts a whole one.
        assert_eq!(left(1_766_325_605_123_000_000), Duration::from_millis(77));
        assert_eq!(left(1_766_325_605_100_000_000), EVERY);
        assert!(check("binance:BTCUSDT").is_ok() && check("oanda:EUR_USD").is_ok());
        assert!(check("deribit:BTC-PERPETUAL").is_ok());
        assert!(check("SPY").unwrap_err().contains("alpaca:SPY"));
        assert!(check("ibkr:SPY").unwrap_err().contains("bars"));
        assert!(check("kraken:XBT").unwrap_err().contains("no venue kraken"));
        assert!(check("binance:").is_err());
        assert!(
            run(&[])
                .unwrap_err()
                .starts_with("usage: quantika-cli tape")
        );
    }
}
