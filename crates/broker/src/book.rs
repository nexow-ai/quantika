//! An account's journal and what it adds up to.

use std::collections::BTreeMap;

use quantika_core::num::SCALE;
use quantika_core::time::fmt_ts;
use quantika_core::{Money, Price, Qty, Ts};
use quantika_data::yahoo::format_price;

use crate::{Product, Result};

named! {
    /// What a posting moves. Below zero is a profit in those that say what was made, as each
    /// balances the cash it came as.
    Ledger {
        /// Money, by currency: below zero it's borrowed.
        Cash = "cash",
        /// Positions, at what they cost: below zero for one sold short.
        Held = "held",
        /// The other side of what a contract cost, which nobody pays while it's open, less what
        /// was paid of its result since.
        Owed = "owed",
        /// What closing positions made.
        Gain = "gain",
        /// Interest and dividends.
        Income = "income",
        /// What was paid in, less what was taken out.
        Capital = "capital",
        /// What conversions took of one currency for another.
        Exchange = "exchange",
    }
}

named! {
    /// Why an entry is there.
    What {
        Deposit = "deposit",
        Withdrawal = "withdrawal",
        Conversion = "conversion",
        Fill = "fill",
        Dividend = "dividend",
        Split = "split",
        /// What a future made or lost since the night before, which is paid every night.
        Settlement = "settlement",
        /// A position in one month's contract moved to another's, each at its own price.
        Roll = "roll",
        /// What those who hold a perpetual pay each other.
        Funding = "funding",
        /// An option that's over: paid what it's worth, or nothing.
        Expiry = "expiry",
        /// The shares that one over its strike bought or sold at that.
        Exercise = "exercise",
        Interest = "interest",
        /// What an account was below zero once all it held was closed, which the broker bears.
        WriteOff = "write-off",
    }
}

/// An amount moved in or out of a ledger, or of a product's or a currency's part of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Posting {
    pub ledger: Ledger,
    pub product: Option<i64>,
    pub currency: String,
    pub amount: Money,
    /// Of the product, where it's held.
    pub qty: Qty,
}

/// Something that happened to an account. Its postings add up to zero in each currency.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub ts: Ts,
    pub what: What,
    pub product: Option<i64>,
    pub order: Option<i64>,
    pub price: Option<Price>,
    /// What makes it the only one of its kind in an account, `dividend:12:2026-12-24`: posted
    /// again, it's the same one, and nothing happens twice.
    pub key: String,
    pub postings: Vec<Posting>,
}

impl Entry {
    fn new(ts: Ts, what: What, key: String) -> Entry {
        Entry {
            ts,
            what,
            product: None,
            order: None,
            price: None,
            key,
            postings: Vec::new(),
        }
    }

    /// Of `product`, which its postings to `Held`, `Owed`, `Gain` and `Income` are then of.
    fn of(mut self, product: &Product, price: Option<Price>) -> Entry {
        (self.product, self.price) = (Some(product.id), price);
        self
    }

    /// Adds a posting, unless it moves nothing.
    fn post(mut self, ledger: Ledger, currency: &str, amount: Money, qty: Qty) -> Entry {
        if !amount.is_zero() || !qty.is_zero() {
            let own = matches!(ledger, Ledger::Cash | Ledger::Capital | Ledger::Exchange);
            self.postings.push(Posting {
                ledger,
                product: self.product.filter(|_| !own),
                currency: currency.to_owned(),
                amount,
                qty,
            });
        }
        self
    }

    /// `amount` paid into an account in its own currency, or with less than zero taken out.
    pub fn deposit(ts: Ts, currency: &str, amount: Money) -> Entry {
        let what = match amount < Money::ZERO {
            true => What::Withdrawal,
            false => What::Deposit,
        };
        let amount = rounded(amount, currency);
        Entry::new(ts, what, format!("{}:{ts}", what.name()))
            .post(Ledger::Cash, currency, amount, Qty::ZERO)
            .post(Ledger::Capital, currency, -amount, Qty::ZERO)
    }

    /// An amount of one currency given for one of another. `why` tells it from any other between
    /// the two.
    pub fn conversion(
        (ts, why): (Ts, &str),
        (from, given): (&str, Money),
        (to, taken): (&str, Money),
    ) -> Entry {
        let (given, taken) = (rounded(given, from), rounded(taken, to));
        Entry::new(
            ts,
            What::Conversion,
            format!("conversion:{why}:{from}:{to}"),
        )
        .post(Ledger::Cash, from, -given, Qty::ZERO)
        .post(Ledger::Exchange, from, given, Qty::ZERO)
        .post(Ledger::Cash, to, taken, Qty::ZERO)
        .post(Ledger::Exchange, to, -taken, Qty::ZERO)
    }

    /// `qty` of `product`, to which `position` is what's held already, bought at `price`, or
    /// with less than zero sold. What it closes makes its result; what's owned is paid for.
    pub fn fill(
        (ts, key): (Ts, String),
        product: &Product,
        position: Position,
        qty: Qty,
        price: Price,
    ) -> Entry {
        let currency = product.pays_in();
        let value = rounded(product.value(qty, price), currency);
        let against = position.qty.0.signum() * qty.0.signum() < 0;
        let closing = match against {
            true => position.qty.0.abs().min(qty.0.abs()),
            false => 0,
        };
        // Of the cost and of this trade's value, what's closed takes its share, and all that is
        // left when that is all of it: so nothing is ever lost to rounding.
        let share = |of: Money, whole: Qty| match whole.0.abs() == closing {
            true => of,
            false => rounded(of * (closing as f64 / whole.0.abs() as f64), currency),
        };
        let (cost, closed) = match closing {
            0 => (Money::ZERO, Money::ZERO),
            _ => (share(position.cost, position.qty), share(value, qty)),
        };
        // A sale's value is below zero, so this is what it cost less what it fetched.
        let gain = cost + closed;
        let held = value - closed - cost;
        let (cash, owed) = match product.kind.owned() {
            true => (-value, Money::ZERO),
            false => {
                // Of what it made, some can have been paid already.
                let paid = match closing {
                    0 => Money::ZERO,
                    _ => share(-(position.cost + position.owed), position.qty),
                };
                (-gain - paid, paid - held)
            }
        };
        Entry::new(ts, What::Fill, key)
            .of(product, Some(price))
            .post(Ledger::Cash, currency, cash, Qty::ZERO)
            .post(Ledger::Held, currency, held, qty)
            .post(Ledger::Owed, currency, owed, Qty::ZERO)
            .post(Ledger::Gain, currency, gain, Qty::ZERO)
    }

    /// What the `position` in the future `product` made since it was last paid, at `price` in the
    /// night of `day`.
    pub fn settle((ts, day): (Ts, &str), product: &Product, held: Position, price: Price) -> Entry {
        let currency = product.pays_in();
        let made = rounded(product.value(held.qty, price), currency) + held.owed;
        Entry::new(
            ts,
            What::Settlement,
            format!("settlement:{}:{day}", product.id),
        )
        .of(product, Some(price))
        .post(Ledger::Cash, currency, made, Qty::ZERO)
        .post(Ledger::Owed, currency, -made, Qty::ZERO)
    }

    /// `paid` on each of the `qty` of `product` held as its market opened on `day`, in what it's
    /// quoted in: owed by whoever is short.
    pub fn dividend((ts, day): (Ts, &str), product: &Product, qty: Qty, paid: f64) -> Entry {
        let amount = Money::from_f64(qty.to_f64() * paid / product.per() as f64);
        Entry::income((ts, What::Dividend, day), product, amount)
    }

    /// `new` of `product` in place of every `old` of the `qty` held.
    pub fn split(
        (ts, day): (Ts, &str),
        product: &Product,
        qty: Qty,
        (new, old): (i64, i64),
    ) -> Entry {
        let (new, old) = (i128::from(new), i128::from(old));
        let more = Qty(qty.0 / old * new + qty.0 % old * new / old - qty.0);
        Entry::new(ts, What::Split, format!("split:{}:{day}", product.id))
            .of(product, None)
            .post(Ledger::Held, product.pays_in(), Money::ZERO, more)
    }

    /// What holding `product` for the night of `day` earns, or costs with less than zero.
    pub fn carry((ts, day): (Ts, &str), product: &Product, amount: Money) -> Entry {
        Entry::income((ts, What::Interest, day), product, amount)
    }

    /// What holding `product` earns at `ts`, or costs with less than zero, for keeping its price
    /// near its coin's.
    pub fn funding(ts: Ts, product: &Product, amount: Money) -> Entry {
        Entry::income((ts, What::Funding, &fmt_ts(ts)), product, amount)
    }

    fn income((ts, what, day): (Ts, What, &str), product: &Product, amount: Money) -> Entry {
        let currency = product.pays_in();
        let amount = rounded(amount, currency);
        Entry::new(ts, what, format!("{}:{}:{day}", what.name(), product.id))
            .of(product, None)
            .post(Ledger::Cash, currency, amount, Qty::ZERO)
            .post(Ledger::Income, currency, -amount, Qty::ZERO)
    }

    /// What a balance in `currency` earns for the night of `day`, or costs with less than zero.
    pub fn interest((ts, day): (Ts, &str), currency: &str, amount: Money) -> Entry {
        let amount = rounded(amount, currency);
        Entry::new(ts, What::Interest, format!("interest:{currency}:{day}"))
            .post(Ledger::Cash, currency, amount, Qty::ZERO)
            .post(Ledger::Income, currency, -amount, Qty::ZERO)
    }

    /// The `short` an account is below zero, borne by the broker.
    pub fn write_off(ts: Ts, currency: &str, short: Money) -> Entry {
        Entry::new(ts, What::WriteOff, format!("write-off:{ts}"))
            .post(Ledger::Cash, currency, short, Qty::ZERO)
            .post(Ledger::Capital, currency, -short, Qty::ZERO)
    }

    /// Whether its postings add up to zero in each currency.
    fn balances(&self) -> bool {
        let mut sums: BTreeMap<&str, Money> = BTreeMap::new();
        for posting in &self.postings {
            *sums.entry(&posting.currency).or_default() += posting.amount;
        }
        sums.values().all(|sum| sum.is_zero())
    }
}

/// The decimals of `currency`, as ISO 4217 has them.
pub fn places(currency: &str) -> usize {
    match currency {
        "BIF" | "CLP" | "DJF" | "GNF" | "ISK" | "JPY" | "KMF" | "KRW" | "PYG" | "RWF" | "UGX"
        | "UYI" | "VND" | "VUV" | "XAF" | "XOF" | "XPF" => 0,
        "BHD" | "IQD" | "JOD" | "KWD" | "LYD" | "OMR" | "TND" => 3,
        _ => 2,
    }
}

/// `amount` as a person reads it: `1,040.16 EUR`.
pub fn amount_text(amount: Money, currency: &str) -> String {
    let amount = format_price(amount.to_f64(), places(currency));
    format!("{amount} {currency}")
}

/// `qty` without its sign, as a person reads it: `10,000` or `0.25`.
pub fn qty_text(qty: Qty) -> String {
    let text = qty.abs().to_string();
    let decimals = text
        .split_once('.')
        .map_or(0, |(_, decimals)| decimals.len());
    format_price(qty.abs().to_f64(), decimals)
}

/// `price` with its market's `decimals`, or with all it has of its own if those are more.
pub fn price_text(price: Price, decimals: usize) -> String {
    let text = price.to_string();
    let own = text.split_once('.').map_or(0, |(_, own)| own.len());
    format_price(price.to_f64(), own.max(decimals))
}

/// `amount` to the smallest coin of `currency`, halves away from zero.
pub fn rounded(amount: Money, currency: &str) -> Money {
    let coin = i128::from(SCALE) / 10_i128.pow(places(currency) as u32);
    let half = coin / 2 * amount.0.signum();
    Money((amount.0 + half) / coin * coin)
}

/// What's held of a product.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Position {
    /// Up for long, down for short.
    pub qty: Qty,
    /// What that cost in all, below zero for what a short was sold for. Kept rather than an
    /// average, which rounds.
    pub cost: Money,
    /// The other side of that for a contract, less what was paid of its result. Zero for what's
    /// owned.
    pub owed: Money,
}

/// What an account's entries add up to: each ledger's balance, by product where it's of one,
/// and by currency.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Book(BTreeMap<(Ledger, Option<i64>, String), (Money, Qty)>);

impl Book {
    /// Adds `entry`. One that doesn't balance is refused, and changes nothing.
    pub fn apply(&mut self, entry: &Entry) -> Result<()> {
        if !entry.balances() {
            return Err(format!("the entry {} doesn't balance", entry.key).into());
        }
        for posting in &entry.postings {
            let at = (posting.ledger, posting.product, posting.currency.clone());
            let (amount, qty) = self.0.entry(at.clone()).or_default();
            *amount += posting.amount;
            *qty += posting.qty;
            if amount.is_zero() && qty.is_zero() {
                self.0.remove(&at);
            }
        }
        Ok(())
    }

    /// Each part of `ledger`: its product and currency, with what's in it.
    pub fn of(&self, ledger: Ledger) -> impl Iterator<Item = (Option<i64>, &str, Money)> {
        (self.0.range((ledger, None, String::new())..))
            .take_while(move |((of, ..), _)| *of == ledger)
            .map(|((_, product, currency), (amount, _))| (*product, currency.as_str(), *amount))
    }

    /// Every currency there ever was some of, which can come more than once.
    pub fn currencies(&self) -> impl Iterator<Item = &str> {
        self.0.keys().map(|(_, _, currency)| currency.as_str())
    }

    pub fn cash(&self, currency: &str) -> Money {
        let at = (Ledger::Cash, None, currency.to_owned());
        self.0.get(&at).map_or(Money::ZERO, |(amount, _)| *amount)
    }

    /// Every position that's open, by its product.
    pub fn positions(&self) -> impl Iterator<Item = (i64, Position)> {
        (self.0.range((Ledger::Held, None, String::new())..))
            .take_while(|((ledger, ..), _)| *ledger == Ledger::Held)
            .filter_map(|((_, product, currency), &(cost, qty))| {
                let other = (Ledger::Owed, *product, currency.clone());
                let owed = self.0.get(&other).map_or(Money::ZERO, |(owed, _)| *owed);
                Some(((*product)?, Position { qty, cost, owed }))
            })
    }

    pub fn position(&self, product: i64) -> Position {
        (self.positions())
            .find(|(id, _)| *id == product)
            .map_or_else(Position::default, |(_, position)| position)
    }
}
