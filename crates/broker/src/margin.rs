//! What an account is worth at the prices now, the margin it uses, what it earns for a night, and
//! what to close first when its margin runs out.

use std::collections::{BTreeMap, HashMap};

use quantika_core::time::fmt_date;
use quantika_core::{Money, Price, Qty, Ts};

use crate::product::fx_margin;
use crate::{Book, Entry, Kind, Ledger, Marks, Product, Result};

/// A position as it stands, its amounts in the account's currency.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub product: i64,
    pub qty: Qty,
    pub price: Price,
    /// What all of it is worth, below zero for a short.
    pub value: Money,
    /// What it made or lost since it was opened.
    pub result: Money,
    pub margin: Money,
}

/// What an account is worth and may still do, in its currency.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Standing {
    /// Its cash, what it owns and its contracts' results: all it would have if it closed all.
    pub equity: Money,
    /// The part of that its positions, and the currencies it owes, tie up.
    pub used: Money,
    /// The part that the orders waiting to open more will.
    pub reserved: Money,
    pub paid_in: Money,
    /// What it made since, each at the rates now. They and what was paid in make its equity.
    pub open: Money,
    pub closed: Money,
    pub income: Money,
    pub currency: Money,
    pub lines: Vec<Line>,
    /// All it has in each currency, in that currency: cash, what it owns and its contracts'
    /// results.
    pub within: Vec<(String, Money)>,
    /// What's owed in those where that's below zero, and the margin of it.
    pub borrowed: (Money, Money),
}

/// Under this share of the margin it uses, an account's positions are closed for it.
pub const CLOSE_OUT: f64 = 0.5;

impl Standing {
    /// What it can still put up for more, below zero in a margin call.
    pub fn free(&self) -> Money {
        self.equity - self.used - self.reserved
    }

    /// Its equity over the margin it uses: under 1 is a margin call, under [`CLOSE_OUT`] the end
    /// of a position. None with none used.
    pub fn level(&self) -> Option<f64> {
        (!self.used.is_zero()).then(|| self.equity.to_f64() / self.used.to_f64())
    }

    /// What's closed next for an account under [`CLOSE_OUT`]: what lost it the most, of what
    /// `open` says trades now, or with nothing lost what ties up the most.
    pub fn worst(&self, open: impl Fn(i64) -> bool) -> Option<Worst> {
        if self.level().is_none_or(|level| level >= CLOSE_OUT) {
            return None;
        }
        // With nothing of its own left, it has no currency to pay another back with.
        let owes = self.borrowed.0 > Money::ZERO && self.equity > Money::ZERO;
        let owed = owes.then_some((self.currency, self.borrowed.1, Worst::Currencies));
        (self.lines.iter())
            .filter(|line| open(line.product))
            .map(|line| (line.result, line.margin, Worst::Position(line.product)))
            .chain(owed)
            .min_by_key(|(result, margin, _)| ((*result).min(Money::ZERO), -*margin))
            .map(|(.., worst)| worst)
    }
}

/// What to close for an account that ran out of margin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Worst {
    Position(i64),
    /// What it owes in one currency to hold others: they pay it back.
    Currencies,
}

/// How `book` stands at `marks`, in the `currency` of its account. With `whole`, a cash account's,
/// all it holds is paid for in full.
pub fn standing(
    currency: &str,
    whole: bool,
    book: &Book,
    products: &HashMap<i64, Product>,
    marks: &Marks,
) -> Result<Standing> {
    let mut now = Standing::default();
    let mut within: BTreeMap<&str, Money> = BTreeMap::new();
    for (_, cash_in, amount) in book.of(Ledger::Cash) {
        *within.entry(cash_in).or_default() += amount;
    }
    for (_, owed_in, amount) in book.of(Ledger::Owed) {
        *within.entry(owed_in).or_default() += amount;
    }
    for (id, held) in book.positions() {
        let product = (products.get(&id)).ok_or_else(|| format!("no product {id}"))?;
        let paid = product.pays_in();
        let price = marks.price(product)?;
        let value = product.value(held.qty, price);
        *within.entry(paid).or_default() += value;
        let ours = |amount: Money| marks.convert(amount, paid, currency);
        let worth = ours(value)?;
        let part = if whole { 1_000_000 } else { product.margin };
        now.lines.push(Line {
            product: id,
            qty: held.qty,
            price,
            value: worth,
            result: ours(value - held.cost)?,
            margin: worth.abs() * (part as f64 / 1e6),
        });
    }
    let sum = |ledger| -> Result<Money> {
        let mut sum = Money::ZERO;
        for (_, of, amount) in book.of(ledger) {
            sum += marks.convert(amount, of, currency)?;
        }
        Ok(sum)
    };
    now.paid_in = -sum(Ledger::Capital)?;
    now.closed = -sum(Ledger::Gain)?;
    now.income = -sum(Ledger::Income)?;
    now.currency = -sum(Ledger::Exchange)?;
    now.open = now
        .lines
        .iter()
        .fold(Money::ZERO, |sum, line| sum + line.result);

    let mut part = 0;
    for (one, amount) in within.into_iter().filter(|(_, amount)| !amount.is_zero()) {
        let worth = marks.convert(amount, one, currency)?;
        now.within.push((one.to_owned(), amount));
        now.equity += worth;
        now.borrowed.0 += (-worth).max(Money::ZERO);
        part = part.max(fx_margin(one, currency));
    }
    now.borrowed.1 = now.borrowed.0 * (part as f64 / 1e6);
    now.used = (now.lines.iter()).fold(now.borrowed.1, |sum, line| sum + line.margin);
    Ok(now)
}

/// What the night that starts `day` earns and costs an account, as entries of that midnight: each
/// balance at the rate of its currency in `rates`, in percent a year; a contract on margin as if
/// it were borrowed for, and a currency's pair as if one were lent to borrow the other. A future
/// has it in its price, and pays what that made since the night before.
///
/// ponytail: a year is 365 days for all, where the money markets count 360 for some.
pub fn night(
    midnight: Ts,
    book: &Book,
    products: &HashMap<i64, Product>,
    marks: &Marks,
    rates: &HashMap<String, f64>,
) -> Result<Vec<Entry>> {
    let day = fmt_date(midnight);
    let nightly = |currency: &str| {
        // A dollar's coins earn what the dollar does.
        let of = if currency.starts_with("USD") {
            "USD"
        } else {
            currency
        };
        rates.get(of).copied().unwrap_or(0.0) / 100.0 / 365.0
    };
    let mut entries = Vec::new();
    for (_, currency, amount) in book.of(Ledger::Cash) {
        let earned = amount * nightly(currency);
        entries.push(Entry::interest((midnight, &day), currency, earned));
    }
    for (id, held) in book.positions() {
        let product = (products.get(&id)).ok_or_else(|| format!("no product {id}"))?;
        let price = marks.price(product)?;
        let earns = match product.kind {
            Kind::Future => {
                entries.push(Entry::settle((midnight, &day), product, held, price));
                continue;
            }
            Kind::Cfd if !product.on_future() => -nightly(product.pays_in()),
            Kind::Fx => nightly(product.base().unwrap_or("")) - nightly(product.pays_in()),
            _ => continue,
        };
        let amount = product.value(held.qty, price) * earns;
        entries.push(Entry::carry((midnight, &day), product, amount));
    }
    entries.retain(|entry| !entry.postings.is_empty());
    Ok(entries)
}
