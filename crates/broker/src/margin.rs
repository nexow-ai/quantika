//! What an account is worth at the prices now, the margin it uses, what it earns for a night, and
//! what to close first when its margin runs out.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use quantika_core::num::SCALE;
use quantika_core::time::{YEAR, fmt_date};
use quantika_core::{Money, Price, Qty, Ts};
use quantika_data::options::{self, Terms};

use crate::product::fx_margin;
use crate::{Book, Entry, Kind, Ledger, Look, Marks, Product, Result};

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
    /// The first of the positions whose margin is counted together with its, its own if none is:
    /// options sold, and all that's held on the same thing.
    pub with: i64,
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
    /// `open` says trades now, or with nothing lost what ties up the most. Options sold go with
    /// all that covers them, or what's left would tie up more.
    pub fn worst(&self, open: impl Fn(i64) -> bool) -> Option<Worst> {
        if self.level().is_none_or(|level| level >= CLOSE_OUT) {
            return None;
        }
        // With nothing of its own left, it has no currency to pay another back with.
        let owes = self.borrowed.0 > Money::ZERO && self.equity > Money::ZERO;
        let owed = owes.then_some((self.currency, self.borrowed.1, Worst::Currencies));
        let mut together: BTreeMap<i64, Vec<&Line>> = BTreeMap::new();
        for line in &self.lines {
            together.entry(line.with).or_default().push(line);
        }
        (together.into_values())
            .filter(|lines| lines.iter().all(|line| open(line.product)))
            .map(|lines| {
                let sum = |of: fn(&Line) -> Money| {
                    let all = lines.iter().map(|line| of(line));
                    all.fold(Money::ZERO, |sum, one| sum + one)
                };
                let ids = lines.iter().map(|line| line.product).collect();
                let (result, margin) = (sum(|line| line.result), sum(|line| line.margin));
                (result, margin, Worst::Positions(ids))
            })
            .chain(owed)
            .min_by_key(|(result, margin, _)| ((*result).min(Money::ZERO), -*margin))
            .map(|(.., worst)| worst)
    }
}

/// What to close for an account that ran out of margin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Worst {
    /// One, or all that's counted together.
    Positions(Vec<i64>),
    /// What it owes in one currency to hold others: they pay it back.
    Currencies,
}

/// An option that's held, or sold.
struct Leg<'a> {
    terms: Terms<'a>,
    /// Of how many of what it's on, below zero for one sold.
    units: f64,
    price: f64,
    /// Until it expires.
    years: f64,
    /// How far what it's on moves in a year, by its price: none where that's less than it's worth
    /// to exercise it.
    vol: Option<f64>,
}

impl<'a> Leg<'a> {
    /// `units` of what the option `product` is on, which was at `on` as it was at `price`.
    fn of(product: &'a Product, units: f64, price: Price, on: Look) -> Option<Leg<'a>> {
        let terms = product.terms()?;
        let years = ((product.ends()? - on.at) as f64 / YEAR as f64).max(1e-9);
        let (spot, price) = (on.price.to_f64(), price.to_f64());
        let vol = options::implied(terms.call, spot, terms.strike, years, 0.0, price);
        Some(Leg {
            terms,
            units,
            price,
            years,
            vol,
        })
    }

    /// What it would be worth with what it's on moved from `spot` to `to`, `years` from now.
    fn worth(&self, spot: f64, to: f64, years: f64) -> f64 {
        let (left, now) = (self.years - years, self.terms.intrinsic(to));
        match self.vol {
            _ if left <= 0.0 => now,
            Some(vol) => options::value(self.terms.call, to, self.terms.strike, left, vol, 0.0),
            None => (now + self.price - self.terms.intrinsic(spot)).max(0.0),
        }
    }
}

/// What the option `product` would be at, from `price`, once what it's on went from `was` to `now`.
pub(crate) fn followed(product: &Product, price: Price, was: Look, now: Look) -> Option<Price> {
    let leg = Leg::of(product, 1.0, price, was)?;
    let years = (now.at - was.at) as f64 / YEAR as f64;
    let worth = leg.worth(was.price.to_f64(), now.price.to_f64(), years);
    Some(Price::from_f64(worth))
}

/// What moves less than most: the options on it need less.
const BROAD: [&str; 12] = [
    "^SPX", "^XSP", "^NDX", "^XND", "^RUT", "^DJX", "^OEX", "^XEO", "SPY", "QQQ", "IWM", "DIA",
];

/// What the options `legs` on something at `spot` tie up, in what they're paid in, with `linear`
/// of it held too: what they'd lose if it moved `far` either way, a part of it, now or until the
/// first of them expires, less what that makes by then. They lose the most at the ends or at a
/// strike between. It's never less than what they'd cost, nor than a tenth of what those sold with
/// nothing to cover them are on.
///
/// ponytail: they stay as volatile as they are. A jump in that costs those sold more.
fn tied(spot: f64, far: f64, linear: f64, legs: &[Leg]) -> f64 {
    let ends = [spot * (1.0 - far), spot * (1.0 + far)];
    let first = legs.iter().map(|leg| leg.years).fold(f64::MAX, f64::min);
    let strikes = legs.iter().map(|leg| leg.terms.strike);
    let between = strikes.filter(|strike| ends[0] < *strike && *strike < ends[1]);
    let lost = |to: f64, years: f64| {
        let legs = legs.iter();
        let options = legs.map(|leg| leg.units * (leg.price - leg.worth(spot, to, years)));
        options.sum::<f64>() - (linear * (to - spot)).max(0.0)
    };
    let worst = between
        .chain(ends)
        .map(|to| lost(to, 0.0).max(lost(to, first)));
    let cost = legs.iter().map(|leg| leg.units * leg.price).sum();
    let bare = |call: bool, covers: f64, price: f64| {
        let units = legs.iter().filter(|leg| leg.terms.call == call);
        let sold = -units.map(|leg| leg.units).sum::<f64>() - covers.max(0.0);
        0.1 * sold * price
    };
    let puts = legs.iter().filter(|leg| !leg.terms.call && leg.units < 0.0);
    let strike = puts.map(|leg| leg.terms.strike).fold(0.0, f64::max);
    (worst.chain([cost, bare(true, linear, spot), bare(false, -linear, strike)]))
        .fold(0.0, f64::max)
}

/// Puts what the options sold tie up in `lines`, the positions of an account in `currency`,
/// together with all it has on the same thing. Those only bought are paid in full.
fn hedge(
    lines: &mut [Line],
    products: &HashMap<i64, Product>,
    marks: &Marks,
    currency: &str,
) -> Result<()> {
    let product = |line: &Line| products.get(&line.product);
    let on = |line: &Line| product(line)?.underlying.as_deref();
    let sold = lines.iter().filter(|line| line.qty < Qty::ZERO);
    for underlying in sold.filter_map(on).collect::<BTreeSet<_>>() {
        let mark = marks.0.get(underlying);
        let look = mark
            .ok_or_else(|| format!("no price for {underlying} yet"))?
            .look;
        let spot = look.price.to_f64();
        let mut legs = Vec::new();
        let (mut linear, mut paid) = (0.0, "USD");
        for (line, one) in lines.iter().filter_map(|line| Some((line, product(line)?))) {
            let units = line.qty.to_f64() * one.size as f64 / 1e6;
            if on(line) == Some(underlying) {
                paid = one.pays_in();
                legs.extend(Leg::of(one, units, line.price, look));
            } else if one.symbol == underlying {
                linear += units;
            }
        }
        let far = if BROAD.contains(&underlying) {
            0.15
        } else {
            0.2
        };
        let all = tied(spot, far, linear, &legs);
        let all = marks.convert(Money::from_f64(all), paid, currency)?;
        // Those sold carry it, each its part.
        let sold: f64 = legs.iter().map(|leg| leg.units.min(0.0)).sum();
        let follows = |line: &Line| {
            let own = product(line).is_some_and(|one| one.symbol == underlying);
            own || on(line) == Some(underlying)
        };
        let ids = lines.iter().filter(|line| follows(line));
        let first = ids.map(|line| line.product).min().unwrap_or_default();
        for line in lines.iter_mut().filter(|line| follows(line)) {
            line.with = first;
            if on(line) == Some(underlying) {
                let size = products[&line.product].size as f64 / 1e6;
                line.margin = all * (line.qty.to_f64().min(0.0) * size / sold);
            }
        }
    }
    Ok(())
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
        // Who bets against an answer loses the rest of the dollar it pays.
        let risked = match product.kind == Kind::Outcome && held.qty < Qty::ZERO {
            true => ours(product.value(held.qty, Price(100 * SCALE - price.0)))?,
            false => worth,
        };
        now.lines.push(Line {
            product: id,
            qty: held.qty,
            price,
            value: worth,
            result: ours(value - held.cost)?,
            margin: risked.abs() * (part as f64 / 1e6),
            with: id,
        });
    }
    hedge(&mut now.lines, products, marks, currency)?;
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
