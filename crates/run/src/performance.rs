//! How an account did: what it made each month whatever was paid in or taken out, how far it fell,
//! the positions it closed, and what the S&P 500 made over the same days.

use std::collections::HashMap;

use quantika_broker::{Account, Day, Entry, Ledger, Store, rate_symbol};
use quantika_core::time::{DAY, civil_from_days, days_from_civil, now};
use quantika_core::{Bar, Interval, Money, Qty, Ts};

use crate::account::gain;
use crate::{commands, past};

/// The S&P 500 with its dividends, which an account is measured against.
pub const INDEX: &str = "^SP500TR";

/// A month of an account, or what of one it was open.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Month {
    /// Its first day, by its midnight.
    pub start: Ts,
    pub made: Money,
    /// That in percent, and what the index made meanwhile.
    pub grew: f64,
    pub index: Option<f64>,
}

/// The deepest fall from the most it had been worth.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fall {
    /// In percent, below zero.
    pub part: f64,
    pub from: Ts,
    pub to: Ts,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Performance {
    /// What 100 it had as it opened came to by the end of each day, and 100 in the index.
    pub grew: Vec<(Ts, f64)>,
    pub index: Vec<(Ts, f64)>,
    /// The first one first.
    pub months: Vec<Month>,
    pub fall: Option<Fall>,
}

impl Performance {
    /// What it made in all, in percent.
    pub fn made(&self) -> f64 {
        self.grew.last().map_or(0.0, |(_, worth)| worth - 100.0)
    }

    /// What the index did.
    pub fn index_made(&self) -> Option<f64> {
        self.index.last().map(|(_, worth)| worth - 100.0)
    }
}

/// An account, open or ended, with what its [`Performance`] is worked out from.
#[derive(Clone, Debug)]
pub struct Record {
    pub account: Account,
    pub days: Vec<(Ts, Day)>,
    /// How many positions it closed, and how many of them made something.
    pub closed: (usize, usize),
}

impl Record {
    pub fn of(store: &Store, account: Account) -> quantika_broker::Result<Record> {
        let entries = store.entries(account.id, 0)?;
        Ok(Record {
            days: store.days(account.id)?,
            closed: closed(entries.iter().map(|(_, entry)| entry)),
            account,
        })
    }

    /// How many days it was open, or has been.
    pub fn open_for(&self) -> i64 {
        let last = (self.account.ended.or(self.account.clock)).unwrap_or_else(now);
        last.div_euclid(DAY) - self.account.opened.div_euclid(DAY) + 1
    }
}

/// The first day of the month that `ts` is in.
fn month(ts: Ts) -> Ts {
    let (year, month, _) = civil_from_days(ts.div_euclid(DAY));
    days_from_civil(year, month, 1) * DAY
}

/// How an account did over `days`, those it was open, against an index whose level at the end of
/// each `level` says.
///
/// What's paid in counts from the start of its day and what's taken out until the end of it, so
/// neither is a gain or a loss: this is what each unit of its money made, as funds report it.
pub fn performance(days: &[(Ts, Day)], level: impl Fn(Ts) -> Option<f64>) -> Performance {
    let mut all = Performance::default();
    let Some((first, _)) = days.first() else {
        return all;
    };
    let base = level(first - DAY);
    let (mut worth, mut was) = (100.0, Day::default());
    let (mut peak, mut deepest) = ((100.0, *first), 0.0);
    // What each was at as the month before ended.
    let (mut had, mut index_had) = (100.0, base);
    for (ts, day) in days {
        let moved = (day.paid_in - was.paid_in).to_f64();
        let (paid, taken) = (moved.max(0.0), (-moved).max(0.0));
        let start = was.equity.to_f64() + paid;
        let part = |equity: Money| match start > 0.0 {
            true => ((equity.to_f64() + taken) / start).max(0.0),
            false => 1.0,
        };
        let low = worth * part(day.low).min(part(day.equity));
        if low / peak.0 - 1.0 < deepest {
            deepest = low / peak.0 - 1.0;
            all.fall = Some(Fall {
                part: deepest * 100.0,
                from: peak.1,
                to: *ts,
            });
        }
        worth *= part(day.equity);
        if worth > peak.0 {
            peak = (worth, *ts);
        }
        let now = level(*ts);
        if all
            .months
            .last()
            .is_none_or(|last| last.start != month(*ts))
        {
            if let Some((_, before)) = all.grew.last() {
                (had, index_had) = (*before, level(ts - DAY));
            }
            all.months.push(Month {
                start: month(*ts),
                made: Money::ZERO,
                grew: 0.0,
                index: None,
            });
        }
        if let Some(last) = all.months.last_mut() {
            last.made += day.equity - was.equity - (day.paid_in - was.paid_in);
            last.grew = if had > 0.0 {
                (worth / had - 1.0) * 100.0
            } else {
                0.0
            };
            last.index = now
                .zip(index_had)
                .map(|(now, had)| (now / had - 1.0) * 100.0);
        }
        all.grew.push((*ts, worth));
        all.index
            .extend(now.zip(base).map(|(now, base)| (*ts, now / base * 100.0)));
        was = *day;
    }
    all
}

/// The level of the index in the currency of `account` at the end of a day, by the daily `bars` of
/// the markets it takes: the last close until then, and for one in the past, until it's then.
pub fn level<'a>(
    bars: impl Fn(&str) -> Option<&'a [Bar]>,
    account: &Account,
) -> impl Fn(Ts) -> Option<f64> {
    let currency = account.currency.as_str();
    let bars = |symbol: &str| Some(past::over(symbol, bars(symbol)?, account.clock));
    let index = bars(INDEX);
    let rate = (currency != "USD").then(|| bars(&rate_symbol(currency).0));
    let at = |bars: Option<&[Bar]>, ts: Ts| {
        let bars = bars?;
        let until = bars.partition_point(|bar| bar.ts.div_euclid(DAY) <= ts.div_euclid(DAY));
        Some(bars[until.checked_sub(1)?].close.to_f64())
    };
    move |ts| {
        let rate = rate.map_or(Some(1.0), |bars| at(bars, ts))?;
        Some(at(index, ts)? * rate)
    }
}

/// The daily bars that [`level`] needs from `from` on, for accounts in `currencies`.
pub fn index_bars(currencies: &[&str], from: Ts) -> Result<HashMap<String, Vec<Bar>>, String> {
    let rates = currencies.iter().filter(|one| **one != "USD");
    let mut symbols: Vec<String> = rates.map(|one| rate_symbol(one).0).collect();
    symbols.push(INDEX.to_owned());
    symbols.sort();
    symbols.dedup();
    let mut found = HashMap::new();
    for symbol in symbols {
        // Far enough back that a holiday or two leaves a day before the first.
        let history = commands::history(&symbol, Interval::D1, from - 10 * DAY, now())?;
        found.insert(symbol, history.bars);
    }
    Ok(found)
}

/// How many positions `entries` opened and closed whole, and how many of them made something,
/// with their dividends, funding and nightly settlements.
///
/// ponytail: one that moved to another month's contract counts as closed there.
pub fn closed<'a>(entries: impl IntoIterator<Item = &'a Entry>) -> (usize, usize) {
    let mut held: HashMap<i64, (Qty, f64)> = HashMap::new();
    let (mut closed, mut won) = (0, 0);
    for entry in entries {
        let Some(product) = entry.product else {
            continue;
        };
        let (qty, made) = held.entry(product).or_default();
        let had = !qty.is_zero();
        let parts = entry.postings.iter();
        for part in parts.filter(|part| part.product == Some(product)) {
            *qty += part.qty;
            if part.ledger == Ledger::Income {
                *made -= part.amount.to_f64();
            }
        }
        *made += gain(entry).map_or(0.0, |(gain, _)| gain.to_f64());
        if had && qty.is_zero() {
            (closed, won) = (closed + 1, won + usize::from(*made > 0.0));
            held.remove(&product);
        }
    }
    (closed, won)
}

#[cfg(test)]
mod tests {
    use quantika_broker::AccountKind;
    use quantika_core::Price;
    use quantika_core::time::{HOUR, parse_date};

    use super::*;

    fn day(date: &str, equity: f64, low: f64, paid_in: f64) -> (Ts, Day) {
        let day = Day {
            equity: Money::from_f64(equity),
            low: Money::from_f64(low),
            paid_in: Money::from_f64(paid_in),
        };
        (parse_date(date).unwrap(), day)
    }

    #[test]
    fn what_is_paid_in_or_taken_out_makes_nothing() {
        let days = [
            day("2026-11-29", 101_000.0, 99_000.0, 100_000.0),
            // It doubles what it has, and makes a tenth of that.
            day("2026-11-30", 222_200.0, 202_000.0, 201_000.0),
            // It loses a tenth, and half of what's left is taken out.
            day("2026-12-01", 99_990.0, 99_990.0, 101_010.0),
            day("2026-12-02", 109_989.0, 99_990.0, 101_010.0),
        ];
        // The index rises a point a day, from 100 as it opened.
        let first = days[0].0 - DAY;
        let level = |ts: Ts| Some(100.0 + ((ts - first) / DAY) as f64);
        let all = performance(&days, level);
        let worth: Vec<f64> = all.grew.iter().map(|(_, worth)| worth.round()).collect();
        assert_eq!(worth, [101.0, 111.0, 100.0, 110.0]);
        assert!((all.made() - 9.989).abs() < 1e-9, "{}", all.made());
        assert!((all.index_made().unwrap() - 4.0).abs() < 1e-9);

        let [november, december] = all.months[..] else {
            panic!("{:?}", all.months)
        };
        assert_eq!(november.start, parse_date("2026-11-01").unwrap());
        assert_eq!(november.made, Money::from_f64(21_200.0));
        assert!((november.grew - 11.1).abs() < 1e-9);
        assert!((november.index.unwrap() - 2.0).abs() < 1e-9);
        assert_eq!(december.made, Money::from_f64(-12_221.0));
        assert!((december.grew + 1.0).abs() < 1e-9, "{december:?}");
        assert!((december.index.unwrap() - 2.0 / 1.02).abs() < 1e-9);

        // From the best day to the worst, not since it opened.
        let fall = all.fall.unwrap();
        assert!((fall.part + 10.0).abs() < 1e-9, "{fall:?}");
        assert_eq!((fall.from, fall.to), (days[1].0, days[2].0));

        // One that lost it all stays there.
        let gone = [
            day("2026-11-29", 0.0, -5.0, 100.0),
            day("2026-11-30", 0.0, 0.0, 100.0),
        ];
        let all = performance(&gone, |_| None);
        assert_eq!((all.made(), all.index_made()), (-100.0, None));
        assert_eq!(all.fall.unwrap().part, -100.0);
        assert_eq!(performance(&[], |_| None), Performance::default());
    }

    #[test]
    fn a_position_counts_once_all_of_it_is_closed_and_with_all_it_paid() {
        let class = quantika_core::AssetClass::Equity;
        let product = |id: i64, symbol: &str| {
            let ways = quantika_broker::offered(symbol, class, ("USD", 2), symbol).unwrap();
            let way = ways.into_iter().next().unwrap();
            quantika_broker::Product { id, ..way }
        };
        let (apple, tesla) = (product(1, "AAPL"), product(2, "TSLA"));
        let mut book = quantika_broker::Book::default();
        let mut entries = Vec::new();
        for (product, qty, price) in [
            (&apple, 10.0, 100.0),
            (&tesla, -5.0, 300.0),
            (&apple, -5.0, 90.0),
            (&tesla, 5.0, 310.0),
            // What it lost on the first half, it makes on the second.
            (&apple, -5.0, 115.0),
            (&tesla, 1.0, 310.0),
        ] {
            let key = (0, entries.len().to_string());
            let (qty, price) = (Qty::from_f64(qty), Price::from_f64(price));
            let entry = Entry::fill(key, product, book.position(product.id), qty, price);
            book.apply(&entry).unwrap();
            entries.push(entry);
        }
        assert_eq!(closed(&entries), (2, 1));
        assert_eq!(closed(&entries[..3]), (0, 0));
    }

    #[test]
    fn the_index_is_in_the_currency_of_the_account() {
        let bars = |closes: [f64; 3]| {
            let days = ["2026-12-23", "2026-12-24", "2026-12-28"].into_iter();
            let bar = |(day, close)| Bar {
                ts: parse_date(day).unwrap(),
                open: Price::from_f64(close),
                high: Price::from_f64(close),
                low: Price::from_f64(close),
                close: Price::from_f64(close),
                volume: Qty::ZERO,
            };
            days.zip(closes).map(bar).collect::<Vec<Bar>>()
        };
        let (index, euro) = (bars([10_000.0, 10_100.0, 10_200.0]), bars([0.9, 0.8, 0.9]));
        let of = |symbol: &str| match symbol {
            INDEX => Some(&index[..]),
            "EUR=X" => Some(&euro[..]),
            _ => None,
        };
        let account = |currency: &str, clock: Option<Ts>| Account {
            id: 1,
            number: String::new(),
            name: "Main".into(),
            currency: currency.into(),
            kind: AccountKind::Margin,
            opened: 0,
            night: 0,
            agents: false,
            ended: None,
            verdict: None,
            clock,
        };
        let day = |day: &str| parse_date(day).unwrap();
        let at = |currency: &str, on: &str| level(of, &account(currency, None))(day(on));
        assert_eq!(at("USD", "2026-12-26"), Some(10_100.0), "shut, so the last");
        assert_eq!(at("EUR", "2026-12-26"), Some(8_080.0));
        assert_eq!(at("EUR", "2026-12-28"), Some(9_180.0));
        assert_eq!(at("USD", "2026-12-20"), None);
        assert_eq!(at("CHF", "2026-12-28"), None, "no rate yet");

        // In the past, a day's close isn't known before it closed.
        let then = |hour: i64| {
            let clock = day("2026-12-28") + hour * HOUR;
            level(of, &account("USD", Some(clock)))(day("2026-12-28"))
        };
        assert_eq!((then(8), then(9)), (Some(10_100.0), Some(10_200.0)));
    }
}
