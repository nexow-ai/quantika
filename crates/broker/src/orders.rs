//! Orders: what's asked for, and the price that fills it.

use quantika_core::{Bar, OrderKind, Price, Qty, Side, Ts};
use quantika_engine::sim::fill_price;

use crate::prices::split_price;

named! {
    /// Where an order stands.
    Status {
        Working = "working",
        Filled = "filled",
        /// It was reached, and the account couldn't pay for it.
        Rejected = "rejected",
        Cancelled = "cancelled",
        Expired = "expired",
    }
}

/// An order, which fills whole or not at all. With no price in it, it fills at the next one there
/// is.
#[derive(Clone, Debug, PartialEq)]
pub struct Order {
    pub id: i64,
    pub account: i64,
    pub product: i64,
    pub side: Side,
    /// Always positive. None is all that's held of the product, however much that is by then:
    /// with a price, a position's stop loss or its take profit.
    pub qty: Option<Qty>,
    /// The worst price it takes, once its stop is reached if it has one.
    pub limit: Option<Price>,
    /// The price that sets it off. A trailing one's follows the best price since it was placed.
    pub stop: Option<Price>,
    /// How far behind that its stop trails.
    pub trail: Option<Price>,
    /// Where to get out of what it opens: both become orders of their own once it fills, in place
    /// of the ones the position had.
    pub stop_loss: Option<Price>,
    pub take_profit: Option<Price>,
    /// Whether it only closes, and never leaves the account holding the other way.
    pub reduce: bool,
    /// When it's given up.
    pub until: Option<Ts>,
    /// Who sent it: `you`, `claude`, a strategy's name, or `broker` for a close-out.
    pub who: String,
    pub placed: Ts,
    pub status: Status,
    /// Why it's there, or why it's no longer.
    pub reason: String,
    /// What it filled at, and when it did or was given up.
    pub price: Option<Price>,
    pub done: Option<Ts>,
}

impl Order {
    /// An order that fills at the next price, to which any of the others can be added.
    pub fn new(side: Side, qty: Option<Qty>, who: &str) -> Order {
        Order {
            id: 0,
            account: 0,
            product: 0,
            side,
            qty,
            limit: None,
            stop: None,
            trail: None,
            stop_loss: None,
            take_profit: None,
            reduce: false,
            until: None,
            who: who.to_owned(),
            placed: 0,
            status: Status::Working,
            reason: String::new(),
            price: None,
            done: None,
        }
    }

    /// Its quantity, below zero for a sale.
    pub fn signed(&self) -> Option<Qty> {
        self.qty.map(|qty| Qty(qty.0 * self.side.sign()))
    }

    /// Whether it waits for a price, rather than for the next one.
    pub fn waits(&self) -> bool {
        self.limit.is_some() || self.is_stop()
    }

    /// Whether what it waits for is a price that goes against its position.
    pub fn is_stop(&self) -> bool {
        self.stop.is_some() || self.trail.is_some()
    }

    /// The price it's expected to fill at.
    pub fn near(&self) -> Option<Price> {
        self.limit.or(self.stop)
    }

    /// Its turn among the orders the same prices reach: a stop's comes before a limit's, the
    /// worse case.
    pub(crate) fn turn(&self) -> u8 {
        match (self.is_stop(), self.limit) {
            (true, _) => 1,
            (false, Some(_)) => 2,
            (false, None) => 0,
        }
    }

    /// Its prices and quantity after a split of its share, `new` for every `old`.
    pub(crate) fn split(&mut self, new: i64, old: i64) {
        self.qty = (self.qty).map(|qty| Qty(qty.0 * i128::from(new) / i128::from(old)));
        for price in [
            &mut self.limit,
            &mut self.stop,
            &mut self.trail,
            &mut self.stop_loss,
            &mut self.take_profit,
        ] {
            *price = price.map(|price| split_price(price, (new, old)));
        }
    }

    /// Its prices `by` higher, for a contract that's worth that much more than the one it was for.
    pub(crate) fn shift(&mut self, by: Price) {
        for price in [
            &mut self.limit,
            &mut self.stop,
            &mut self.stop_loss,
            &mut self.take_profit,
        ] {
            *price = price.map(|price| Price(price.0 + by.0));
        }
    }

    /// The price `bar` fills it at, if it does. A trailing stop is moved, and one with a limit is
    /// that limit once it's reached.
    pub(crate) fn reach(&mut self, bar: &Bar) -> Option<Price> {
        let buy = self.side == Side::Buy;
        let at = |kind| {
            fill_price(
                if buy { Side::Buy } else { Side::Sell },
                kind,
                bar,
                Price::ZERO,
            )
        };
        let within = |price: Price, limit: Price| if buy { price <= limit } else { price >= limit };
        if let Some(trail) = self.trail {
            if let Some(price) = self.stop.and_then(|stop| at(OrderKind::Stop(stop))) {
                return Some(price);
            }
            let level = match buy {
                true => (bar.low + trail).min(self.stop.unwrap_or(Price(i64::MAX))),
                false => (bar.high - trail).max(self.stop.unwrap_or(Price(i64::MIN))),
            };
            self.stop = Some(level);
            // Whatever came first, the bar's best price came before its last.
            let back = within(level, bar.close);
            return back.then_some(level);
        }
        match (self.stop, self.limit) {
            (Some(stop), Some(limit)) => {
                let price = at(OrderKind::Stop(stop))?;
                self.stop = None;
                match within(price, limit) {
                    true => Some(price),
                    // Past its limit, unless the bar came back to it.
                    false => within(bar.close, limit).then_some(limit),
                }
            }
            (Some(stop), None) => at(OrderKind::Stop(stop)),
            (None, Some(limit)) => at(OrderKind::Limit(limit)),
            (None, None) => at(OrderKind::Market),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(price: f64) -> Price {
        Price::from_f64(price)
    }

    fn bar([open, high, low, close]: [f64; 4]) -> Bar {
        Bar {
            open: p(open),
            high: p(high),
            low: p(low),
            close: p(close),
            ..crate::prices::point(0, Price::ZERO)
        }
    }

    fn order(side: Side, limit: Option<f64>, stop: Option<f64>, trail: Option<f64>) -> Order {
        Order {
            limit: limit.map(p),
            stop: stop.map(p),
            trail: trail.map(p),
            ..Order::new(side, None, "you")
        }
    }

    #[test]
    fn a_trailing_stop_follows_the_best_price_and_never_steps_back() {
        let mut order = order(Side::Sell, None, None, Some(5.0));
        let mut reach = |prices| {
            let filled = order.reach(&bar(prices)).map(Price::to_f64);
            (filled, order.stop.unwrap().to_f64())
        };
        assert_eq!(reach([100.0; 4]), (None, 95.0));
        assert_eq!(reach([100.0, 104.0, 99.0, 103.0]), (None, 99.0));
        assert_eq!(reach([103.0, 103.0, 100.0, 100.0]), (None, 99.0));
        assert_eq!(reach([100.0, 101.0, 98.0, 98.5]), (Some(99.0), 99.0));
        // Up to a new high and back over 5 within a bar; and a gap past it.
        assert_eq!(reach([100.0, 112.0, 99.5, 106.0]), (Some(107.0), 107.0));
        assert_eq!(reach([90.0, 91.0, 89.0, 90.0]), (Some(90.0), 107.0));

        let mut short = self::order(Side::Buy, None, None, Some(5.0));
        assert_eq!(short.reach(&bar([100.0, 101.0, 97.0, 98.0])), None);
        assert_eq!(short.stop, Some(p(102.0)));
        assert_eq!(
            short.reach(&bar([98.0, 103.0, 98.0, 103.0])),
            Some(p(102.0))
        );
    }

    #[test]
    fn a_stop_with_a_limit_waits_for_it_once_the_stop_is_reached() {
        let new = || order(Side::Buy, Some(103.0), Some(102.0), None);
        let mut order = new();
        assert_eq!(order.reach(&bar([101.0, 101.9, 100.0, 101.0])), None);
        assert_eq!(order.stop, Some(p(102.0)), "not reached");
        assert_eq!(
            order.reach(&bar([101.0, 104.0, 101.0, 104.0])),
            Some(p(102.0))
        );
        // Opened past the limit, and stayed there; then it came back.
        let mut order = new();
        assert_eq!(order.reach(&bar([105.0, 106.0, 104.0, 105.0])), None);
        assert_eq!((order.stop, order.limit), (None, Some(p(103.0))));
        assert_eq!(
            order.reach(&bar([104.0, 104.0, 102.5, 103.5])),
            Some(p(103.0))
        );
        assert_eq!(
            new().reach(&bar([105.0, 106.0, 102.0, 102.5])),
            Some(p(103.0))
        );
    }
}
