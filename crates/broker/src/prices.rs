//! What markets were at the last time they were looked at, and what a new look says they did since.

use std::collections::HashMap;

use quantika_core::time::{MINUTE, SECOND};
use quantika_core::{Bar, Money, Price, Qty, Ts};
use quantika_data::yahoo;

use crate::{Product, Result};

/// A market as it's seen now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look {
    pub price: Price,
    /// When it was that price.
    pub at: Ts,
    /// How late its prices come: 0 for one that's live.
    pub delay: Ts,
    /// Whether it's trading.
    pub open: bool,
    /// The open, the high and the low of its session, where that's known.
    pub day: Option<[Price; 3]>,
}

/// A market as it was last seen, with all it did until then matched.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mark {
    pub look: Look,
    /// When that was: later than its price for one that comes late, or hasn't traded since.
    pub looked: Ts,
    /// A price too far from the last to believe before another look says the same.
    pub doubt: Option<Price>,
}

impl Mark {
    /// Whether an order sent `now` fills at its price: it's live, and that's what it's at.
    pub fn is_live(&self, now: Ts) -> bool {
        let fresh = now - self.look.at <= 90 * SECOND;
        self.look.open && self.look.delay == 0 && fresh && self.doubt.is_none()
    }

    /// Whether `price` is too far from its last to believe the first time it's seen.
    pub fn far(&self, price: Price) -> bool {
        far(self.look.price, price)
    }

    /// Whether it was trading around `ts`.
    ///
    /// ponytail: within the hour, as history can come in bars of one.
    pub fn trades(&self, ts: Ts) -> bool {
        self.look.open && ts - self.looked <= 60 * MINUTE
    }
}

fn far(from: Price, to: Price) -> bool {
    (to.0 - from.0).abs() > from.0.abs() / 5
}

/// Every market's, by its symbol. A currency is one as well: `EUR=X`, how many euros a dollar
/// buys.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Marks(pub HashMap<String, Mark>);

/// Whether `currency` is a coin worth a dollar, which accounts can hold as they do a currency.
pub fn is_dollar_coin(currency: &str) -> bool {
    matches!(currency, "USDT" | "USDC")
}

/// The market that says what a dollar is in `currency`, and whether it's the other way round, as
/// a dollar's coins are quoted.
pub fn rate_symbol(currency: &str) -> (String, bool) {
    match is_dollar_coin(currency) {
        true => (format!("{currency}-USD"), true),
        false => (format!("{currency}=X"), false),
    }
}

/// `price` after a split of its share, `new` for every `old`.
pub(crate) fn split_price(price: Price, (new, old): (i64, i64)) -> Price {
    Price((i128::from(price.0) * i128::from(old) / i128::from(new)) as i64)
}

/// A bar of one price.
pub(crate) fn point(ts: Ts, price: Price) -> Bar {
    Bar {
        ts,
        open: price,
        high: price,
        low: price,
        close: price,
        volume: Qty::ZERO,
    }
}

impl Marks {
    /// What one of the currency `from` is worth in `to`.
    pub fn rate(&self, from: &str, to: &str) -> Result<f64> {
        let per_dollar = |currency: &str| {
            if currency == "USD" {
                return Ok(1.0);
            }
            let (symbol, dollars) = rate_symbol(currency);
            let rate = (self.0.get(&symbol)).map_or(0.0, |mark| mark.look.price.to_f64());
            match rate > 0.0 {
                true if dollars => Ok(1.0 / rate),
                true => Ok(rate),
                false => Err(format!("no rate for {currency} yet")),
            }
        };
        match from == to {
            true => Ok(1.0),
            false => Ok(per_dollar(to)? / per_dollar(from)?),
        }
    }

    pub fn convert(&self, amount: Money, from: &str, to: &str) -> Result<Money> {
        Ok(amount * self.rate(from, to)?)
    }

    pub fn price(&self, product: &Product) -> Result<Price> {
        match self.0.get(&product.symbol) {
            Some(mark) => Ok(mark.look.price),
            None => Err(format!("no price for {} yet", product.symbol).into()),
        }
    }

    /// Puts `symbol` at `price`, as it was at the moment an order filled.
    pub(crate) fn put(&mut self, symbol: &str, price: Price) {
        self.0.entry(symbol.to_owned()).or_default().look.price = price;
    }

    /// Notes what `symbol` did until `to`, as history has it. Its session isn't known then.
    pub(crate) fn pass(&mut self, symbol: &str, to: Ts, bar: &Bar) {
        let mark = self.0.entry(symbol.to_owned()).or_default();
        mark.look = Look {
            price: bar.close,
            at: to,
            open: true,
            day: None,
            ..mark.look
        };
        (mark.looked, mark.doubt) = (mark.looked.max(to), None);
    }

    /// Splits the last price of `symbol`, if it's from before `ts`, when its share was.
    pub(crate) fn split(&mut self, symbol: &str, ts: Ts, split: (i64, i64)) {
        if let Some(mark) = self.0.get_mut(symbol).filter(|mark| mark.look.at < ts) {
            mark.look = Look {
                price: split_price(mark.look.price, split),
                at: ts,
                day: None,
                ..mark.look
            };
            mark.doubt = None;
        }
    }

    /// Notes a look at `symbol`, and returns since when it says something new, and what: from the
    /// last price to this one, by way of any high or low its session made meanwhile. None if
    /// nothing's new, or it's a price to doubt.
    pub(crate) fn see(&mut self, symbol: &str, look: Look, now: Ts) -> Option<(Ts, Bar)> {
        let look = Look {
            at: look.at.min(now),
            ..look
        };
        // Only a future's was ever less than nothing.
        if look.price <= Price::ZERO && yahoo::front(symbol).is_none() {
            return None;
        }
        let first = Mark {
            look,
            looked: now,
            doubt: None,
        };
        let Some(mark) = self.0.get_mut(symbol) else {
            self.0.insert(symbol.to_owned(), first);
            return Some((look.at, point(look.at, look.price)));
        };
        let Mark {
            look: last, looked, ..
        } = *mark;
        (mark.looked, mark.look.open, mark.look.delay) = (now, look.open, look.delay);
        if look.at <= last.at {
            mark.look.day = last.day.or(look.day);
            return None;
        }
        let far = |from| far(from, look.price);
        if far(last.price) && mark.doubt.is_none_or(far) {
            mark.doubt = Some(look.price);
            return None;
        }
        *mark = first;

        let mut bar = Bar {
            high: last.price.max(look.price),
            low: last.price.min(look.price),
            close: look.price,
            ..point(look.at, last.price)
        };
        let session = match (last.day, look.day) {
            (Some(was), Some(day)) => {
                (was[0] != day[0] && look.at - last.at > 30 * MINUTE).then_some(day)
            }
            // It was shut, and nobody says where it opened: that's as far as it's known the price
            // now, and not the one it closed at, which no one could trade at any more.
            _ => (!last.open).then_some([look.price; 3]),
        };
        if let Some([open, high, low]) = session {
            // Another session, all of which is news. It hadn't opened when last looked at, as
            // far as could be seen then.
            let shut = (looked - look.delay).clamp(last.at, look.at);
            let bar = Bar {
                open,
                high,
                low,
                ..bar
            };
            return Some((shut, bar));
        }
        if let (Some(was), Some([_, high, low])) = (last.day, look.day) {
            if high > was[1] {
                bar.high = bar.high.max(high);
            }
            if low < was[2] {
                bar.low = bar.low.min(low);
            }
        }
        Some((last.at, bar))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(price: f64) -> Price {
        Price::from_f64(price)
    }

    /// A share whose prices come 15 minutes late, `minutes` after its market opened.
    fn share(minutes: i64, price: f64, day: [f64; 3]) -> (Look, Ts) {
        let look = Look {
            price: p(price),
            at: minutes * MINUTE,
            delay: 15 * MINUTE,
            open: true,
            day: Some(day.map(p)),
        };
        (look, (minutes + 15) * MINUTE)
    }

    fn said(news: Option<(Ts, Bar)>) -> Option<(Ts, [f64; 4])> {
        let (since, bar) = news?;
        let prices = [bar.open, bar.high, bar.low, bar.close].map(Price::to_f64);
        Some((since / MINUTE, prices))
    }

    #[test]
    fn a_look_says_where_the_price_went_since_the_last() {
        let mut marks = Marks::default();
        let mut see = |(look, now)| said(marks.see("AAPL", look, now));
        assert_eq!(
            see(share(0, 100.0, [100.0, 100.0, 100.0])),
            Some((0, [100.0; 4]))
        );
        // It made a high between the two.
        let up = share(1, 101.0, [100.0, 103.0, 100.0]);
        assert_eq!(see(up), Some((0, [100.0, 103.0, 100.0, 101.0])));
        assert_eq!(see(up), None, "the same price again");
        // That high was before this look, and isn't news.
        let down = share(2, 99.0, [100.0, 103.0, 98.5]);
        assert_eq!(see(down), Some((1, [101.0, 101.0, 98.5, 99.0])));
        assert_eq!(
            see(share(1, 90.0, [100.0, 103.0, 90.0])),
            None,
            "older than the last"
        );
    }

    #[test]
    fn a_session_that_opened_starts_at_its_own_open_after_the_market_was_last_seen_shut() {
        let mut marks = Marks::default();
        let day = [100.0, 103.0, 98.5];
        marks.see("AAPL", share(390, 99.0, day).0, 405 * MINUTE);
        // It's looked at while it's shut, for the last time 14 minutes after it opened, as its
        // prices are 15 late.
        let shut = Look {
            open: false,
            ..share(390, 99.0, day).0
        };
        assert_eq!(marks.see("AAPL", shut, (1440 + 14) * MINUTE), None);
        let (look, now) = share(1440, 95.0, [94.0, 95.5, 93.0]);
        let bar = said(marks.see("AAPL", look, now));
        assert_eq!(bar, Some((1439, [94.0, 95.5, 93.0, 95.0])));
        // One whose open nobody says isn't at the price it closed at, but at the first seen.
        let quiet = |look: Look| Look { day: None, ..look };
        let shut = Look {
            open: false,
            ..share(390, 99.0, day).0
        };
        marks.see("FUND", quiet(shut), 405 * MINUTE);
        let (look, now) = share(1440, 95.0, day);
        let bar = said(marks.see("FUND", quiet(look), now));
        assert_eq!(bar, Some((390, [95.0; 4])));
        // A session that turns at midnight, as currencies' do, while they trade on.
        let mut see = |at: i64, price: f64, day: [f64; 3]| {
            let (look, now) = share(at, price, day);
            said(marks.see("EUR=X", look, now))
        };
        see(0, 0.93, [0.92, 0.94, 0.91]);
        let turned = see(1, 0.931, [0.9301, 0.9312, 0.93]);
        assert_eq!(
            turned,
            Some((0, [0.93, 0.931, 0.93, 0.931])),
            "only what's new"
        );
    }

    #[test]
    fn a_price_far_from_the_last_is_believed_the_second_time() {
        let mut marks = Marks::default();
        let at = |second: i64, price: f64| Look {
            price: p(price),
            at: second * SECOND,
            open: true,
            ..Look::default()
        };
        let mut see = |second, price| said(marks.see("BTC-USD", at(second, price), 100 * SECOND));
        see(1, 100.0);
        assert_eq!(see(2, 50.0), None);
        assert_eq!(
            see(3, 101.0),
            Some((0, [100.0, 101.0, 100.0, 101.0])),
            "it was a mistake"
        );
        assert_eq!(see(4, 50.0), None);
        assert_eq!(
            see(4, 50.5),
            Some((0, [101.0, 101.0, 50.5, 50.5])),
            "it wasn't"
        );
        assert_eq!(see(5, 0.0), None);
        assert_eq!(see(5, f64::NAN), None);
        let mark = marks.0["BTC-USD"];
        assert_eq!((mark.look.price, mark.look.at), (p(50.5), 4 * SECOND));
        assert!(mark.is_live(90 * SECOND) && !mark.is_live(95 * SECOND));
    }

    #[test]
    fn a_rate_is_the_ratio_of_two_dollar_markets() {
        let mut marks = Marks::default();
        for (symbol, price) in [("EUR=X", 0.8), ("JPY=X", 160.0), ("USDT-USD", 0.5)] {
            marks.put(symbol, p(price));
        }
        let rate = |from: &str, to: &str| marks.rate(from, to).unwrap();
        assert_eq!((rate("EUR", "JPY"), rate("JPY", "USD")), (200.0, 0.00625));
        assert_eq!((rate("USDT", "EUR"), rate("CHF", "CHF")), (0.4, 1.0));
        assert!(marks.rate("EUR", "CHF").is_err());
    }
}
