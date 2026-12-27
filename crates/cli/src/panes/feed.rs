//! One live feed per symbol: a `quantika-cli tape --json` that runs for as long as a pane shows
//! its symbol, which every pane showing it shares, and what it has said.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::thread;
use std::time::{Duration, Instant};

use quantika_core::time::{SECOND, now};
use quantika_core::{Side, Ts};
use quantika_run::project::{self, Running};
use serde_json::Value;

use super::Shared;
use crate::app::Event;

/// The trades it keeps, the newest: more than fit a tall pane.
pub const KEPT: usize = 500;
/// What the share of buys is over.
const WINDOW: Duration = Duration::from_secs(60);
/// The seconds of the book it keeps: a quarter of an hour.
pub const SECONDS: i64 = 900;

/// The book as it stood at the end of a second it changed in.
pub struct Second {
    /// Since 1970, by this computer's clock.
    pub at: i64,
    pub bids: Vec<(f64, f64)>,
    pub asks: Vec<(f64, f64)>,
}

/// What traded in a second: at each price, how much was bought and how much sold.
#[derive(Clone)]
pub struct Traded {
    /// Since 1970, by the venue's clock.
    pub at: i64,
    pub prices: Vec<(f64, f64, f64)>,
}

#[derive(Clone)]
pub struct Trade {
    pub ts: Ts,
    pub price: f64,
    pub qty: f64,
    pub side: Option<Side>,
}

/// How many trades came at once, and how much they bought and sold.
#[derive(Clone)]
pub struct Flow {
    pub at: Instant,
    pub count: u64,
    pub bought: f64,
    pub sold: f64,
}

/// What the feed has said, which its thread writes and the pane draws.
#[derive(Clone, Default)]
pub struct Heard {
    /// The bid, its size, the ask and its size.
    pub quote: Option<[f64; 4]>,
    /// The newest first.
    pub trades: VecDeque<Trade>,
    /// The book's best levels, price and size, the best first: empty from venues that send none.
    pub bids: Vec<(f64, f64)>,
    pub asks: Vec<(f64, f64)>,
    /// The book of each second it changed in, of the last [`SECONDS`] and the one before them,
    /// the oldest first: no source gives a book's past, so it starts with the feed.
    pub seconds: VecDeque<Arc<Second>>,
    /// What traded in each second of the last [`SECONDS`], the oldest first: live, and before
    /// that as the history line says.
    pub traded: VecDeque<Arc<Traded>>,
    /// When the first trade heard live was: what traded before it is the history line's.
    live_since: Option<Ts>,
    /// Those of the last minute.
    pub flows: VecDeque<Flow>,
    /// The most decimals a price and a size have had, for all to line up.
    pub decimals: (usize, usize),
    /// What it ran into, until something comes again.
    pub trouble: Option<String>,
    /// It ended, and why.
    pub ended: Option<String>,
    /// Whether it has said anything, if only that nothing trades.
    pub connected: bool,
}

impl Heard {
    /// Takes a line `quantika-cli tape --json` printed.
    fn take(&mut self, line: &str, at: Instant) {
        let Ok(said) = serde_json::from_str::<Value>(line) else {
            return;
        };
        self.connected = true;
        let read = |value: &Value, decimals: &mut usize| -> Option<f64> {
            let text = value.as_str()?;
            let after = text.split_once('.').map_or(0, |(_, after)| after.len());
            *decimals = after.max(*decimals);
            text.parse().ok()
        };
        let (prices, sizes) = (&mut self.decimals.0, &mut self.decimals.1);
        let quote = &said["quote"];
        let mut whole = || {
            Some([
                read(&quote["bid"], prices)?,
                read(&quote["bid_qty"], sizes)?,
                read(&quote["ask"], prices)?,
                read(&quote["ask_qty"], sizes)?,
            ])
        };
        let quote = whole();
        let mut trade = |trade: &Value| {
            Some(Trade {
                ts: trade["ts"].as_i64()?,
                price: read(&trade["price"], &mut self.decimals.0)?,
                qty: read(&trade["qty"], &mut self.decimals.1)?,
                side: match trade["side"].as_str() {
                    Some("buy") => Some(Side::Buy),
                    Some("sell") => Some(Side::Sell),
                    _ => None,
                },
            })
        };
        let [live, past]: [Vec<Trade>; 2] = [&said, &said["history"]].map(|said| {
            (said["trades"].as_array().into_iter().flatten())
                .filter_map(&mut trade)
                .collect()
        });
        let mut levels = |key: &str| -> Option<Vec<(f64, f64)>> {
            (said["book"][key].as_array()?.iter())
                .map(|level| {
                    Some((
                        read(&level[0], &mut self.decimals.0)?,
                        read(&level[1], &mut self.decimals.1)?,
                    ))
                })
                .collect()
        };
        if let (Some(bids), Some(asks)) = (levels("bids"), levels("asks")) {
            self.keep(now() / SECOND, &bids, &asks);
            (self.bids, self.asks) = (bids, asks);
        }
        self.add_traded(&live, &past, &said["history"]);
        // The recent trades go behind those heard live already, the oldest last.
        let oldest = self.trades.back().map_or(Ts::MAX, |trade| trade.ts);
        (self.trades).extend(past.into_iter().rev().filter(|trade| trade.ts < oldest));
        for trade in live {
            self.trades.push_front(trade);
        }
        self.trades.truncate(KEPT);
        if let Some(count) = said["count"].as_u64() {
            self.flows.push_back(Flow {
                at,
                count,
                bought: said["bought"].as_f64().unwrap_or(0.0),
                sold: said["sold"].as_f64().unwrap_or(0.0),
            });
        }
        self.forget(at);
        if quote.is_some() || said["count"].is_u64() {
            self.trouble = None;
        }
        self.quote = quote.or(self.quote);
    }

    /// Counts what traded, by second and price: the `live` trades, and before the first of those
    /// heard the history line's `past` ones, and before those its bars, where they last a second
    /// and say how much was bought, each at its close.
    ///
    /// ponytail: a flood of more than the tape's 200 trades a tenth of a second counts only the
    /// newest 200, and a trade whose side nobody knows isn't counted.
    fn add_traded(&mut self, live: &[Trade], past: &[Trade], history: &Value) {
        if self.live_since.is_none() {
            self.live_since = live.iter().map(|trade| trade.ts).min();
        }
        let since = self.live_since.unwrap_or(Ts::MAX);
        let past = past.iter().filter(|trade| trade.ts < since);
        let first = past.clone().map(|trade| trade.ts).min().unwrap_or(since);
        for trade in live.iter().chain(past) {
            match trade.side {
                Some(Side::Buy) => self.trade(trade.ts, trade.price, trade.qty, 0.0),
                Some(Side::Sell) => self.trade(trade.ts, trade.price, 0.0, trade.qty),
                None => {}
            }
        }
        if history["step"].as_i64() == Some(SECOND) {
            let number = |value: &Value| value.as_str()?.parse::<f64>().ok();
            for bar in history["bars"].as_array().into_iter().flatten() {
                let (Some(ts), Some(close), Some(volume), Some(bought)) = (
                    bar["ts"].as_i64(),
                    number(&bar["close"]),
                    number(&bar["volume"]),
                    number(&bar["bought"]),
                ) else {
                    continue;
                };
                if ts + SECOND <= first {
                    self.trade(ts, close, bought, volume - bought);
                }
            }
        }
        let newest = self.traded.back().map_or(0, |traded| traded.at);
        while (self.traded.front()).is_some_and(|traded| traded.at <= newest - SECONDS) {
            self.traded.pop_front();
        }
    }

    /// Counts `bought` and `sold` at `price` in the second of `ts`.
    fn trade(&mut self, ts: Ts, price: f64, bought: f64, sold: f64) {
        let at = ts.div_euclid(SECOND);
        let k = self.traded.partition_point(|traded| traded.at < at);
        if self.traded.get(k).is_none_or(|traded| traded.at != at) {
            let prices = Vec::new();
            self.traded.insert(k, Arc::new(Traded { at, prices }));
        }
        let traded = Arc::make_mut(&mut self.traded[k]);
        match traded.prices.iter_mut().find(|(at, ..)| *at == price) {
            Some((_, was_bought, was_sold)) => {
                (*was_bought, *was_sold) = (*was_bought + bought, *was_sold + sold)
            }
            None => traded.prices.push((price, bought, sold)),
        }
    }

    /// Keeps the book as of the second `at`, the last it changed in.
    fn keep(&mut self, at: i64, bids: &[(f64, f64)], asks: &[(f64, f64)]) {
        // A clock set back stays in the second it was in.
        let at = self.seconds.back().map_or(at, |last| last.at.max(at));
        let second = Arc::new(Second {
            at,
            bids: bids.to_vec(),
            asks: asks.to_vec(),
        });
        match self.seconds.back_mut() {
            Some(last) if last.at == at => *last = second,
            _ => self.seconds.push_back(second),
        }
        // The one before the first shown says what rested as it started.
        while self
            .seconds
            .get(1)
            .is_some_and(|next| next.at <= at - SECONDS)
        {
            self.seconds.pop_front();
        }
    }

    /// Lets go of what's over a minute old by `now`.
    fn forget(&mut self, now: Instant) {
        while (self.flows.front()).is_some_and(|flow| now.duration_since(flow.at) > WINDOW) {
            self.flows.pop_front();
        }
    }
}

/// A `quantika-cli tape` that runs, which every pane showing its symbol shares. Dropping the
/// last of them ends it.
pub struct Feed {
    heard: Arc<Mutex<Heard>>,
    /// How many times it has said something: a pane redraws once it's more than it drew.
    said: Arc<AtomicU64>,
    /// Whether the app was woken since a pane last looked.
    woke: Arc<AtomicBool>,
    running: Running,
}

impl Drop for Feed {
    fn drop(&mut self) {
        self.running.cancel();
    }
}

impl Feed {
    fn start(symbol: &str, shared: &Shared) -> Result<Feed, String> {
        let words = ["tape", symbol, "--json"];
        let asked = project::start(&shared.quantika, &shared.root, &words)?;
        let feed = Feed {
            heard: Arc::default(),
            said: Arc::default(),
            woke: Arc::default(),
            running: asked.running(),
        };
        let (heard, said) = (Arc::clone(&feed.heard), Arc::clone(&feed.said));
        let woke = Arc::clone(&feed.woke);
        let tx = shared.tx.clone();
        thread::spawn(move || {
            let tell = |change: &dyn Fn(&mut Heard)| {
                change(&mut heard.lock().unwrap_or_else(PoisonError::into_inner));
                said.fetch_add(1, Ordering::AcqRel);
                // Once, until a pane has looked: a flood never fills the app's queue.
                if !woke.swap(true, Ordering::AcqRel) {
                    let _ = tx.send(Event::Wake);
                }
            };
            let ended = asked.follow(|line, trouble| {
                tell(&|heard| match trouble {
                    true => heard.trouble = Some(line.to_owned()),
                    false => heard.take(line, Instant::now()),
                });
            });
            let why = ended.err().unwrap_or_else(|| "The feed ended".into());
            tell(&|heard| heard.ended = Some(why.clone()));
        });
        Ok(feed)
    }

    /// How many times it has said something, as a pane looks.
    pub fn said(&self) -> u64 {
        self.woke.store(false, Ordering::Release);
        self.said.load(Ordering::Acquire)
    }

    /// Its quote: the bid, its size, the ask and its size.
    pub fn quote(&self) -> Option<[f64; 4]> {
        self.heard
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .quote
    }

    /// Its trades, the newest first.
    pub fn trades(&self) -> Vec<Trade> {
        let heard = self.heard.lock().unwrap_or_else(PoisonError::into_inner);
        heard.trades.iter().cloned().collect()
    }

    pub fn heard(&self) -> Heard {
        let mut heard = self.heard.lock().unwrap_or_else(PoisonError::into_inner);
        heard.forget(Instant::now());
        heard.clone()
    }
}

impl Shared {
    /// `symbol`'s live feed: the one a pane has already, or a new one.
    pub fn feed(&mut self, symbol: &str) -> Result<Arc<Feed>, String> {
        if let Some(feed) = self.feeds.get(symbol).and_then(Weak::upgrade) {
            return Ok(feed);
        }
        let feed = Arc::new(Feed::start(symbol, self)?);
        self.feeds.retain(|_, feed| feed.strong_count() > 0);
        self.feeds.insert(symbol.to_owned(), Arc::downgrade(&feed));
        Ok(feed)
    }

    /// Lets the next pane that asks for `symbol`'s feed start another: the one running ends as
    /// the panes that have it let go.
    pub fn feed_again(&mut self, symbol: &str) {
        self.feeds.remove(symbol);
    }
}
