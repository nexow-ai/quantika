//! Market data: what storage keeps and the engine is fed.

use bytemuck::{Pod, Zeroable};

use crate::instrument::InstrumentId;
use crate::num::{Money, Price, Qty};
use crate::order::{Fill, OrderId, Side};
use crate::time::{DAY, Ts};

/// One bar, as stored on disk: 56 bytes, read zero-copy from a memory map. `ts` is when the bar
/// opened; the engine hands it out when it closes, at `ts + interval`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Pod, Zeroable)]
pub struct Bar {
    pub ts: Ts,
    pub open: Price,
    pub high: Price,
    pub low: Price,
    pub close: Price,
    pub volume: Qty,
}

/// `bars` merged into bars `span` long: the first's open, the highest high, the lowest low, the
/// last's close and all the volume. Each starts on a multiple of `span` from a Monday (UTC), so
/// weeks start on Mondays, and what divides a day starts with it.
pub fn resample(bars: &[Bar], span: Ts) -> Vec<Bar> {
    const MONDAY: Ts = 4 * DAY; // 5 January 1970.
    let mut out: Vec<Bar> = Vec::with_capacity(bars.len() / 2 + 1);
    for bar in bars {
        let ts = bar.ts - (bar.ts - MONDAY).rem_euclid(span);
        match out.last_mut() {
            Some(last) if last.ts == ts => {
                last.high = last.high.max(bar.high);
                last.low = last.low.min(bar.low);
                last.close = bar.close;
                last.volume += bar.volume;
            }
            _ => out.push(Bar { ts, ..*bar }),
        }
    }
    out
}

/// The best bid and offer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Quote {
    pub ts: Ts,
    pub bid: Price,
    pub bid_qty: Qty,
    pub ask: Price,
    pub ask_qty: Qty,
}

/// A trade on the market, anyone's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Trade {
    pub ts: Ts,
    pub price: Price,
    pub qty: Qty,
    /// Whether whoever didn't wait bought or sold, where the venue says. Not kept with ticks.
    pub taker: Option<Side>,
}

/// What the engine reacts to: market data, and what venues say of our orders.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A bar of instrument `id` that closed at `ts`.
    Bar {
        id: InstrumentId,
        ts: Ts,
        bar: Bar,
    },
    Quote {
        id: InstrumentId,
        quote: Quote,
    },
    Trade {
        id: InstrumentId,
        trade: Trade,
    },
    /// One of our orders filled, in part or whole.
    Fill(Fill),
    /// One of our orders left the book: filled, canceled, expired, or turned down by its venue.
    Closed {
        order: OrderId,
        ts: Ts,
    },
    /// The live venue has read the account, as a run starts and after it reconnects: the
    /// engine takes what it holds from its venue's `account()` (quantika-engine's `Venue`).
    Account {
        ts: Ts,
    },
    /// Money moved into the live venue's account from outside the run, or out of it below
    /// zero: a deposit, a withdrawal or a transfer between wallets. In the base currency.
    Transfer {
        ts: Ts,
        amount: Money,
    },
}

impl Event {
    pub fn ts(&self) -> Ts {
        match self {
            Event::Bar { ts, .. }
            | Event::Closed { ts, .. }
            | Event::Account { ts }
            | Event::Transfer { ts, .. } => *ts,
            Event::Quote { quote, .. } => quote.ts,
            Event::Trade { trade, .. } => trade.ts,
            Event::Fill(fill) => fill.ts,
        }
    }
}

const _: () = assert!(size_of::<Bar>() == 56);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::{HOUR, parse_date};

    fn bar(ts: Ts, open: f64, high: f64, low: f64, close: f64) -> Bar {
        Bar {
            ts,
            open: Price::from_f64(open),
            high: Price::from_f64(high),
            low: Price::from_f64(low),
            close: Price::from_f64(close),
            volume: Qty::from_f64(1.0),
        }
    }

    #[test]
    fn four_hours_of_hourly_bars_make_one() {
        let hourly = [
            bar(3 * HOUR, 9.0, 9.5, 8.0, 9.2), // The end of the 0:00 bar.
            bar(4 * HOUR, 10.0, 11.0, 9.0, 10.5),
            bar(5 * HOUR, 10.5, 12.0, 10.0, 11.0),
            bar(7 * HOUR, 11.0, 11.5, 8.5, 9.0), // 6:00 is missing, as when a market is shut.
            bar(8 * HOUR, 9.0, 9.0, 9.0, 9.0),
        ];
        let four = resample(&hourly, 4 * HOUR);
        assert_eq!(four.len(), 3);
        assert_eq!(four[0], Bar { ts: 0, ..hourly[0] });
        let whole = Bar {
            volume: Qty::from_f64(3.0),
            ..bar(4 * HOUR, 10.0, 12.0, 8.5, 9.0)
        };
        assert_eq!(four[1], whole);
        assert_eq!(four[2].ts, 8 * HOUR);
    }

    #[test]
    fn weeks_start_on_mondays() {
        let day = |date| bar(parse_date(date).unwrap(), 1.0, 1.0, 1.0, 1.0);
        // A Sunday, a Monday, a Wednesday and the next Monday.
        let days = ["2026-12-13", "2026-12-14", "2026-12-16", "2026-12-21"].map(day);
        let weeks: Vec<Ts> = resample(&days, 7 * DAY).iter().map(|bar| bar.ts).collect();
        let mondays = ["2026-12-07", "2026-12-14", "2026-12-21"];
        assert_eq!(weeks, mondays.map(|date| parse_date(date).unwrap()));
    }
}
