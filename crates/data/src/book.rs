//! Order books, kept in step with a venue's changes, and a market's recent bars and trades, for
//! the tape to show what rests and what traded before it started.

use std::collections::BTreeMap;

use quantika_core::{Bar, Price, Qty, Side, Trade, Ts};
use serde_json::{Value, json};

/// The most price levels a side keeps: changes far from the price add levels the venue's
/// snapshot never had, and a book that runs for days would keep them all.
const MOST: usize = 5000;

/// The bids and asks resting at each price, as of `ts`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Book {
    pub ts: Ts,
    pub bids: BTreeMap<Price, Qty>,
    pub asks: BTreeMap<Price, Qty>,
}

impl Book {
    /// A book of `bids` and `asks`, as a venue's snapshot lists them.
    pub fn of(ts: Ts, bids: &[(Price, Qty)], asks: &[(Price, Qty)]) -> Book {
        let mut book = Book {
            ts,
            ..Book::default()
        };
        book.change(bids, asks);
        book
    }

    /// Sets each level's size to the one given: none removes it.
    pub(crate) fn change(&mut self, bids: &[(Price, Qty)], asks: &[(Price, Qty)]) {
        for (side, levels) in [(&mut self.bids, bids), (&mut self.asks, asks)] {
            for &(price, qty) in levels {
                match qty > Qty::default() {
                    true => drop(side.insert(price, qty)),
                    false => drop(side.remove(&price)),
                }
            }
        }
        while self.bids.len() > MOST {
            self.bids.pop_first();
        }
        while self.asks.len() > MOST {
            self.asks.pop_last();
        }
    }

    /// The best bid and ask as a venue said them, between two of its whole books: the levels they
    /// crossed are gone.
    pub fn top(&mut self, ts: Ts, bid: Option<(Price, Qty)>, ask: Option<(Price, Qty)>) {
        if let Some((best, qty)) = bid {
            self.bids.retain(|price, _| *price < best);
            self.bids.insert(best, qty);
        }
        if let Some((best, qty)) = ask {
            self.asks.retain(|price, _| *price > best);
            self.asks.insert(best, qty);
        }
        self.ts = ts;
    }

    /// The best bid and ask.
    pub fn best(&self) -> Option<(Price, Price)> {
        Some((*self.bids.keys().next_back()?, *self.asks.keys().next()?))
    }

    /// The `most` best levels of each side, best first, prices and sizes as strings as exact as
    /// the venue's.
    pub fn json(&self, most: usize) -> Value {
        let level = |(price, qty): (&Price, &Qty)| json!([price.to_string(), qty.to_string()]);
        json!({
            "ts": self.ts,
            "bids": self.bids.iter().rev().take(most).map(level).collect::<Vec<_>>(),
            "asks": self.asks.iter().take(most).map(level).collect::<Vec<_>>(),
        })
    }
}

/// A change to a Binance book: the levels whose sizes changed, and the numbers of the first and
/// last updates it holds. A futures market's also names the last update of the change before.
#[derive(Clone, Debug, PartialEq)]
pub struct Diff {
    pub ts: Ts,
    pub first: u64,
    pub last: u64,
    pub previous: Option<u64>,
    pub bids: Vec<(Price, Qty)>,
    pub asks: Vec<(Price, Qty)>,
}

/// What a change did to a [`Synced`] book.
#[derive(Debug, PartialEq, Eq)]
pub enum Taken {
    Applied,
    /// The snapshot or an earlier change had it already.
    Stale,
    /// One was missed: the book is wrong until a new snapshot.
    Gap,
}

/// A snapshot of a Binance book, kept in step by its changes as Binance says to: a spot
/// change follows when it starts at most one past the last update applied; a futures change,
/// once the first is in, when the update it says came before is the last applied.
pub struct Synced {
    pub book: Book,
    at: u64,
    started: bool,
}

impl Synced {
    /// `book`, Binance's snapshot as of its update `at`.
    pub fn new(book: Book, at: u64) -> Synced {
        Synced {
            book,
            at,
            started: false,
        }
    }

    pub fn take(&mut self, diff: &Diff) -> Taken {
        let futures = diff.previous.is_some();
        let stale = match futures {
            true => !self.started && diff.last < self.at,
            false => diff.last <= self.at,
        };
        if stale {
            return Taken::Stale;
        }
        let follows = match (futures, self.started) {
            (true, true) => diff.previous == Some(self.at),
            (true, false) => diff.first <= self.at,
            (false, _) => diff.first <= self.at + 1,
        };
        if !follows {
            return Taken::Gap;
        }
        self.book.change(&diff.bids, &diff.asks);
        (self.book.ts, self.at, self.started) = (diff.ts, diff.last, true);
        Taken::Applied
    }
}

/// A market's recent bars, with how much of each was bought where the venue says, and its
/// recent trades, oldest first: what the tape shows before its own trades come.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Recent {
    /// How long a bar lasts.
    pub step: Ts,
    pub bars: Vec<(Bar, Option<Qty>)>,
    pub trades: Vec<Trade>,
}

impl Recent {
    pub fn json(&self) -> Value {
        let bars = self.bars.iter().map(|(bar, bought)| {
            json!({
                "ts": bar.ts,
                "open": bar.open.to_string(),
                "high": bar.high.to_string(),
                "low": bar.low.to_string(),
                "close": bar.close.to_string(),
                "volume": bar.volume.to_string(),
                "bought": bought.map(|qty| qty.to_string()),
            })
        });
        let trades = self.trades.iter().map(|trade| {
            json!({
                "ts": trade.ts,
                "price": trade.price.to_string(),
                "qty": trade.qty.to_string(),
                "side": trade.taker.map(Side::name),
            })
        });
        json!({
            "step": self.step,
            "bars": bars.collect::<Vec<_>>(),
            "trades": trades.collect::<Vec<_>>(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn levels(levels: &[(f64, f64)]) -> Vec<(Price, Qty)> {
        (levels.iter())
            .map(|&(price, qty)| (Price::from_f64(price), Qty::from_f64(qty)))
            .collect()
    }

    fn diff(first: u64, last: u64, previous: Option<u64>, bid: (f64, f64)) -> Diff {
        Diff {
            ts: last as Ts,
            first,
            last,
            previous,
            bids: levels(&[bid]),
            asks: Vec::new(),
        }
    }

    fn snapshot() -> Book {
        Book::of(
            0,
            &levels(&[(99.0, 1.0), (98.0, 2.0)]),
            &levels(&[(100.0, 3.0)]),
        )
    }

    #[test]
    fn a_book_sets_and_removes_levels_and_lists_the_best_first() {
        let mut book = snapshot();
        assert_eq!(
            book.best(),
            Some((Price::from_f64(99.0), Price::from_f64(100.0)))
        );
        book.change(
            &levels(&[(99.0, 0.0), (97.5, 4.0)]),
            &levels(&[(101.0, 1.0)]),
        );
        assert_eq!(
            book.json(2),
            json!({"ts": 0, "bids": [["98", "2"], ["97.5", "4"]], "asks": [["100", "3"], ["101", "1"]]})
        );
        // 5,010 more, all over the two there are: the 12 lowest go.
        let more: Vec<_> = (0..MOST + 10).map(|k| (1000.0 + k as f64, 1.0)).collect();
        book.change(&levels(&more), &[]);
        assert_eq!(book.bids.len(), MOST, "the farthest go");
        assert_eq!(book.bids.keys().next(), Some(&Price::from_f64(1010.0)));

        // The best bid down past two levels, the best ask in from 100 to 99.5.
        let mut book = snapshot();
        let level = |price, qty| Some((Price::from_f64(price), Qty::from_f64(qty)));
        book.top(5, level(98.5, 7.0), level(99.5, 1.0));
        assert_eq!(
            book.json(5),
            json!({"ts": 5, "bids": [["98.5", "7"], ["98", "2"]], "asks": [["99.5", "1"], ["100", "3"]]})
        );
    }

    #[test]
    fn a_spot_book_follows_its_changes_and_says_when_one_was_missed() {
        let mut synced = Synced::new(snapshot(), 10);
        assert_eq!(synced.take(&diff(5, 10, None, (99.0, 9.0))), Taken::Stale);
        // The first may start before the snapshot's update and end after it.
        assert_eq!(synced.take(&diff(8, 12, None, (99.0, 5.0))), Taken::Applied);
        assert_eq!(
            synced.take(&diff(13, 13, None, (98.0, 0.0))),
            Taken::Applied
        );
        assert_eq!(synced.book.bids.len(), 1);
        assert_eq!(synced.book.bids[&Price::from_f64(99.0)], Qty::from_f64(5.0));
        assert_eq!(synced.book.ts, 13);
        assert_eq!(
            synced.take(&diff(15, 16, None, (97.0, 1.0))),
            Taken::Gap,
            "14 is missing"
        );
        let mut late = Synced::new(snapshot(), 10);
        assert_eq!(
            late.take(&diff(12, 14, None, (97.0, 1.0))),
            Taken::Gap,
            "the snapshot is older"
        );
    }

    #[test]
    fn a_futures_book_follows_the_update_each_change_names_before_it() {
        let mut synced = Synced::new(snapshot(), 10);
        assert_eq!(synced.take(&diff(4, 9, Some(3), (99.0, 9.0))), Taken::Stale);
        assert_eq!(
            synced.take(&diff(11, 12, Some(9), (99.0, 9.0))),
            Taken::Gap,
            "it starts after 10"
        );
        let mut synced = Synced::new(snapshot(), 10);
        assert_eq!(
            synced.take(&diff(9, 12, Some(8), (99.0, 9.0))),
            Taken::Applied
        );
        // Futures' numbers jump: what counts is the one before.
        assert_eq!(
            synced.take(&diff(20, 25, Some(12), (98.0, 0.0))),
            Taken::Applied
        );
        assert_eq!(
            synced.take(&diff(30, 31, Some(26), (97.0, 1.0))),
            Taken::Gap
        );
    }

    #[test]
    fn recent_bars_and_trades_read_as_strings_as_exact_as_the_venue_s() {
        let bar = Bar {
            ts: 1_000,
            open: Price::from_f64(1.5),
            high: Price::from_f64(2.0),
            low: Price::from_f64(1.0),
            close: Price::from_f64(1.25),
            volume: Qty::from_f64(10.0),
        };
        let trade = Trade {
            ts: 2_000,
            price: Price::from_f64(1.25),
            qty: Qty::from_f64(0.5),
            taker: Some(Side::Sell),
        };
        let recent = Recent {
            step: 1_000_000_000,
            bars: vec![(bar, Some(Qty::from_f64(4.0))), (bar, None)],
            trades: vec![trade],
        };
        let line = recent.json();
        assert_eq!(line["bars"][0]["bought"], "4");
        assert_eq!(line["bars"][1]["bought"], Value::Null);
        assert_eq!(line["bars"][0]["close"], "1.25");
        assert_eq!(
            line["trades"][0],
            json!({"ts": 2_000, "price": "1.25", "qty": "0.5", "side": "sell"})
        );
    }
}
