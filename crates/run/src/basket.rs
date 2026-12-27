//! Baskets: weighted indexes of markets, used like any symbol as `basket:NAME`.
//!
//! A project's `baskets/NAME.json` says what's in one, or Quantika has it:
//! `{"start": "2015-01-01", "currency": "USD", "rebalance": "quarterly", "members": {"AAPL": 0.5, "MSFT": 0.5}}`.
//! It starts at 100 on the first day all its members traded on, from `start` on. At each
//! rebalance r a member is held in units u_i = w_i·I(r)/V_i(r), with cash c = I(r)(1−Σw) for what
//! the weights leave, so I(t) = c + Σu_i·V_i(t). A geometric one, as the dollar index is, moves
//! by I(t) = I(t−1)·Π(V_i(t)/V_i(t−1))^w_i.

use std::collections::BTreeSet;
use std::path::Path;
use std::thread;

use quantika_core::time::{self, DAY, HOUR, Interval, civil_from_days, parse_date};
use quantika_core::{AssetClass, Bar, Instrument, InstrumentId, Price, Qty, Ts};
use quantika_data::History;
use quantika_engine::stats;
use serde_json::Value;

use crate::commands::{self, split_symbol, symbol_like};
use crate::prices::known_as;

pub const VENUE: &str = "basket";

/// The most members a basket has.
const MEMBERS: usize = 50;

/// Those that come with Quantika: a project's of the same name come first.
const BUILT_IN: [(&str, &str); 5] = [
    (
        "dollar",
        r#"{"name": "US dollar index", "start": "2004-01-01", "geometric": true,
            "members": {"EURUSD=X": -0.576, "JPY=X": 0.136, "GBPUSD=X": -0.119, "CAD=X": 0.091,
                        "SEK=X": 0.042, "CHF=X": 0.036}}"#,
    ),
    (
        "big-tech",
        r#"{"name": "Big tech", "start": "2015-01-01", "rebalance": "quarterly",
            "members": {"AAPL": 0.125, "MSFT": 0.125, "NVDA": 0.125, "GOOGL": 0.125,
                        "AMZN": 0.125, "META": 0.125, "TSLA": 0.125, "AVGO": 0.125}}"#,
    ),
    (
        "crypto",
        r#"{"name": "Crypto", "start": "2021-01-01", "rebalance": "monthly",
            "members": {"BTC-USD": 0.5, "ETH-USD": 0.3, "SOL-USD": 0.1, "XRP-USD": 0.1}}"#,
    ),
    (
        "all-weather",
        r#"{"name": "All weather", "start": "2007-01-01", "rebalance": "yearly",
            "members": {"SPY": 0.3, "TLT": 0.4, "IEF": 0.15, "GLD": 0.075, "DBC": 0.075}}"#,
    ),
    (
        "gold-silver",
        r#"{"name": "Gold and silver", "start": "2007-01-01", "rebalance": "monthly",
            "members": {"GLD": 0.5, "SLV": 0.5}}"#,
    ),
];

/// When a basket's members are set back to their weights.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rebalance {
    Never,
    Daily,
    Weekly,
    Monthly,
    Quarterly,
    Yearly,
}

impl Rebalance {
    const ALL: [(&'static str, Rebalance); 6] = [
        ("never", Rebalance::Never),
        ("daily", Rebalance::Daily),
        ("weekly", Rebalance::Weekly),
        ("monthly", Rebalance::Monthly),
        ("quarterly", Rebalance::Quarterly),
        ("yearly", Rebalance::Yearly),
    ];

    /// The period the day `day` is in, which changes when one is due.
    fn period(self, day: i64) -> i64 {
        let (year, month, _) = civil_from_days(day);
        let month = i64::from(month) - 1;
        match self {
            Rebalance::Never => 0,
            Rebalance::Daily => day,
            Rebalance::Weekly => (day + 3).div_euclid(7),
            Rebalance::Monthly => year * 12 + month,
            Rebalance::Quarterly => year * 4 + month / 3,
            Rebalance::Yearly => year,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Basket {
    pub name: String,
    /// What it's called, its name if it doesn't say.
    pub title: String,
    /// It starts on the first day all its members traded on, from this one on.
    pub start: Ts,
    /// The currency it's in: a member in another is turned into it.
    pub currency: String,
    pub rebalance: Rebalance,
    pub geometric: bool,
    /// Each member's symbol and weight, which may be less than nothing: one it's short of.
    pub members: Vec<(String, f64)>,
}

impl Basket {
    /// The basket `name`: the project's `baskets/NAME.json`, or one Quantika has. Names are in
    /// small letters, as symbols in capitals are the same.
    pub fn named(name: &str) -> Result<Basket, String> {
        let name = &name.to_lowercase();
        let safe = |c: char| c.is_ascii_alphanumeric() || "-_".contains(c);
        if !(1..=40).contains(&name.len()) || !name.chars().all(safe) {
            return Err(format!(
                "no basket {name}: a name is letters, digits, - and _"
            ));
        }
        let file = Path::new("baskets").join(format!("{name}.json"));
        match std::fs::read_to_string(&file) {
            Ok(text) => Basket::parse(name, &text).map_err(|e| format!("{}: {e}", file.display())),
            Err(_) => match BUILT_IN.iter().find(|(built, _)| *built == name) {
                Some((_, text)) => Basket::parse(name, text),
                None => Err(format!(
                    "no basket {name}: there's no {} and Quantika has {}",
                    file.display(),
                    BUILT_IN.map(|(name, _)| name).join(", ")
                )),
            },
        }
    }

    /// The basket `text` says, checked: 1 to 50 members, none a basket, each of a weight that's a
    /// number and not 0.
    pub fn parse(name: &str, text: &str) -> Result<Basket, String> {
        let value: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let object = value.as_object().ok_or("a basket is a JSON object")?;
        const KEYS: [&str; 6] = [
            "name",
            "start",
            "currency",
            "rebalance",
            "geometric",
            "members",
        ];
        if let Some(key) = object.keys().find(|key| !KEYS.contains(&key.as_str())) {
            return Err(format!(
                "no {key:?} in a basket: it has {}",
                KEYS.join(", ")
            ));
        }
        let text = |key: &str| object.get(key).and_then(Value::as_str);
        let start = match text("start") {
            Some(day) => parse_date(day).ok_or(format!("start {day:?} isn't a YYYY-MM-DD day"))?,
            None => 0,
        };
        let currency = text("currency").unwrap_or("USD").to_owned();
        if currency.len() != 3 || !currency.chars().all(|c| c.is_ascii_uppercase()) {
            return Err(format!("currency {currency:?} isn't one like USD"));
        }
        let rebalance = text("rebalance").unwrap_or("never");
        let rebalance = (Rebalance::ALL.iter().find(|(name, _)| *name == rebalance))
            .map(|(_, rebalance)| *rebalance)
            .ok_or(format!(
                "rebalance {rebalance:?} isn't {}",
                Rebalance::ALL.map(|(name, _)| name).join(", ")
            ))?;
        let members = (object.get("members").and_then(Value::as_object))
            .ok_or(r#"members are like {"SPY": 0.6, "TLT": 0.4}"#)?;
        if !(1..=MEMBERS).contains(&members.len()) {
            return Err(format!(
                "{} members: a basket has 1 to {MEMBERS}",
                members.len()
            ));
        }
        let members = (members.iter())
            .map(|(symbol, weight)| {
                let symbol = known_as(symbol);
                let weight = weight.as_f64().filter(|w| w.is_finite() && *w != 0.0);
                match (symbol_like(&symbol), split_symbol(&symbol), weight) {
                    (false, ..) => Err(format!("{symbol:?} isn't a symbol")),
                    (_, Ok((VENUE, _)), _) => Err(format!("{symbol}: a basket isn't a member")),
                    (.., None) => Err(format!("{symbol}'s weight is a number, and not 0")),
                    (.., Some(weight)) => Ok((symbol, weight)),
                }
            })
            .collect::<Result<_, _>>()?;
        Ok(Basket {
            name: name.to_owned(),
            title: text("name").unwrap_or(name).to_owned(),
            start,
            currency,
            rebalance,
            geometric: object.get("geometric").and_then(Value::as_bool) == Some(true),
            members,
        })
    }

    /// Its `interval` bars from `from` to `to`, at 100 on the first day all members traded on.
    fn index(&self, interval: Interval, from: Ts, to: Ts) -> Result<Vec<Bar>, String> {
        let days = self.tallied(interval, from, to)?;
        Ok(days.into_iter().map(|day| day.bar).collect())
    }

    /// The same, with what each member closed at and what was held of it.
    fn tallied(&self, interval: Interval, from: Ts, to: Ts) -> Result<Vec<Day>, String> {
        // Each member's bars, all at once.
        let fetched: Vec<Result<History, String>> = thread::scope(|scope| {
            let fetches: Vec<_> = (self.members.iter())
                .map(|(symbol, _)| {
                    scope.spawn(move || commands::history(symbol, interval, from, to))
                })
                .collect();
            let joined = fetches.into_iter().map(|fetch| fetch.join());
            joined
                .map(|done| done.unwrap_or(Err("a fetch failed".into())))
                .collect()
        });
        let mut members = Vec::with_capacity(fetched.len());
        for ((symbol, weight), history) in self.members.iter().zip(fetched) {
            let history = history.map_err(|e| format!("{symbol}: {e}"))?;
            let mut keyed = keyed(interval, symbol, &history.bars);
            // In the basket's currency: stablecoins are dollars, and a pair of currencies is a
            // rate, as it's quoted: JPY=X's yen for a dollar would be a dollar.
            let money = |currency: &str| match currency {
                "USDT" | "USDC" | "FDUSD" => "USD".to_owned(),
                other => other.to_owned(),
            };
            let currency = money(&history.instrument.currency);
            if currency != self.currency && !symbol.ends_with("=X") {
                let pair = known_as(&format!("{currency}{}=X", self.currency));
                let rates = commands::history(&pair, interval, from, to)
                    .map_err(|e| format!("{symbol} is in {currency}, and {pair}: {e}"))?;
                keyed = converted(keyed, &self::keyed(interval, &pair, &rates.bars));
            }
            members.push((*weight, keyed));
        }
        let start = key(interval, VENUE, self.start.max(from));
        Ok(tally(self, interval, &members, start))
    }

    fn instrument(&self) -> Instrument {
        Instrument {
            id: InstrumentId(0),
            symbol: self.name.clone(),
            venue: VENUE.to_owned(),
            asset_class: AssetClass::Index,
            currency: self.currency.clone(),
            tick: Price::from_f64(0.01),
            lot: Qty::from_f64(1.0),
            multiplier: 1,
            name: self.title.clone(),
        }
    }
}

/// A day of a basket: its bar, and each member's close in the basket's currency and the units
/// held of it through the day, none in a geometric one.
#[derive(Clone, Debug, PartialEq)]
pub struct Day {
    pub bar: Bar,
    pub closes: Vec<f64>,
    pub units: Vec<f64>,
}

/// The basket `name` and its days, from its start to now.
pub fn breakdown(name: &str) -> Result<(Basket, Vec<Day>), String> {
    let basket = Basket::named(name)?;
    let days = basket.tallied(Interval::D1, basket.start, time::now())?;
    Ok((basket, days))
}

/// The baskets there are: the project's, then those Quantika has that it hasn't one of.
pub fn names() -> Vec<String> {
    let files = std::fs::read_dir("baskets").into_iter().flatten().flatten();
    let mut names: Vec<String> = (files.map(|file| file.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .filter_map(|path| Some(path.file_stem()?.to_str()?.to_lowercase()))
        .collect();
    names.sort();
    for (name, _) in BUILT_IN {
        if !names.iter().any(|had| had == name) {
            names.push(name.to_owned());
        }
    }
    names
}

/// What a member did over some of a basket's days.
#[derive(Clone, Debug, PartialEq)]
pub struct Member {
    pub symbol: String,
    pub weight: f64,
    /// Its share of the basket at the last close, which drifts from its weight; NaN in a
    /// geometric basket, which holds its weights.
    pub now: f64,
    /// How much it moved, in the basket's currency: 0.1 is 10%.
    pub moved: f64,
    /// How much of the basket's move it made, of its first level: all of them add up to it.
    pub made: f64,
    /// How much its moves went with the basket's, day by day: none for fewer than 20.
    pub together: Option<f64>,
}

/// What each of `basket`'s members did over `days`, from the first's close.
pub fn members(basket: &Basket, days: &[Day]) -> Vec<Member> {
    let (Some(first), Some(last)) = (days.first(), days.last()) else {
        return Vec::new();
    };
    let level = |day: &Day| day.bar.close.to_f64();
    let mut made = vec![0.0; basket.members.len()];
    let mut moves = vec![Vec::with_capacity(days.len()); basket.members.len()];
    for pair in days.windows(2) {
        let (was, day) = (&pair[0], &pair[1]);
        let (gone, rose) = (level(day) - level(was), level(day) / level(was) - 1.0);
        // Its share of the day's move: in a geometric basket, as its weight times its log move.
        let logs: Vec<f64> = (basket.members.iter().enumerate())
            .map(|(i, (_, weight))| weight * (day.closes[i] / was.closes[i]).ln())
            .collect();
        let all: f64 = logs.iter().sum();
        for (i, made) in made.iter_mut().enumerate() {
            *made += match basket.geometric {
                false => day.units[i] * (day.closes[i] - was.closes[i]),
                true if all != 0.0 => gone * logs[i] / all,
                true => 0.0,
            } / level(first);
            moves[i].push((day.closes[i] / was.closes[i] - 1.0, rose));
        }
    }
    (basket.members.iter().enumerate())
        .map(|(i, (symbol, weight))| Member {
            symbol: symbol.clone(),
            weight: *weight,
            now: match basket.geometric {
                true => f64::NAN,
                false => last.units[i] * last.closes[i] / level(last),
            },
            moved: last.closes[i] / first.closes[i] - 1.0,
            made: made[i],
            together: (moves[i].len() >= 20)
                .then(|| stats::pearson(&moves[i]))
                .flatten(),
        })
        .collect()
}

/// The basket `name`'s `interval` bars from `from` to `to`. Its weeks are its days' from Monday;
/// its bars of less than a day open at its daily level before them, not at 100 again.
pub fn history(name: &str, interval: Interval, from: Ts, to: Ts) -> Result<History, String> {
    let basket = Basket::named(name)?;
    let daily = basket.index(Interval::D1, basket.start, to)?;
    let mut bars = match interval {
        Interval::D1 => daily,
        Interval::W1 => weeks(&daily),
        _ => {
            let mut bars = basket.index(interval, from, to)?;
            let (first, open) = bars
                .first()
                .map_or((Ts::MAX, 100.0), |bar| (bar.ts, bar.open.to_f64()));
            // ponytail: from the close of the day before, so a gap overnight is lost; make them
            // from the daily index's units if that shows.
            let level = (daily.iter().rev().find(|bar| bar.ts + DAY <= first))
                .map_or(open, |bar| bar.close.to_f64());
            let scale = |price: Price| Price::from_f64(price.to_f64() * level / open);
            for bar in &mut bars {
                [bar.open, bar.high, bar.low, bar.close] =
                    [bar.open, bar.high, bar.low, bar.close].map(scale);
            }
            bars
        }
    };
    bars.retain(|bar| (from..=to).contains(&bar.ts));
    Ok(History {
        instrument: basket.instrument(),
        bars,
    })
}

/// The weeks of `days`, from Monday.
fn weeks(days: &[Bar]) -> Vec<Bar> {
    let mut weeks: Vec<(i64, Bar)> = Vec::new();
    for day in days {
        let week = key(Interval::W1, VENUE, day.ts);
        match weeks.last_mut() {
            Some((at, bar)) if *at == week => {
                (bar.high, bar.low) = (bar.high.max(day.high), bar.low.min(day.low));
                bar.close = day.close;
            }
            _ => weeks.push((
                week,
                Bar {
                    ts: when(Interval::W1, week).0,
                    ..*day
                },
            )),
        }
    }
    weeks.into_iter().map(|(_, bar)| bar).collect()
}

/// What lines bars of `interval` up across markets: the day [`time::day`] says, the week from
/// Monday, or the time itself.
fn key(interval: Interval, symbol: &str, ts: Ts) -> i64 {
    match interval {
        Interval::D1 => time::day(symbol, ts),
        // From half a day on, so one that opens on Sunday evening is of the week after.
        Interval::W1 => ((ts + 12 * HOUR).div_euclid(DAY) + 3).div_euclid(7),
        _ => ts,
    }
}

/// When the bar of `key` begins, and the day it's of.
fn when(interval: Interval, key: i64) -> (Ts, i64) {
    match interval {
        Interval::D1 => (key * DAY, key),
        Interval::W1 => ((key * 7 - 3) * DAY, key * 7 - 3),
        _ => (key, key.div_euclid(DAY)),
    }
}

/// `symbol`'s `bars` by [`key`], the last of each, of a price of more than nothing.
fn keyed(interval: Interval, symbol: &str, bars: &[Bar]) -> Vec<(i64, Bar)> {
    let mut keyed: Vec<(i64, Bar)> = Vec::with_capacity(bars.len());
    for bar in bars.iter().filter(|bar| bar.close.0 > 0 && bar.low.0 > 0) {
        let at = (key(interval, symbol, bar.ts), *bar);
        match keyed.last_mut() {
            Some(last) if last.0 == at.0 => *last = at,
            _ => keyed.push(at),
        }
    }
    keyed
}

/// `bars` times the last of `rates` at or before each, from the first of both on; and on the
/// days only the rate has, the last close times it: what's held of it is worth more or less.
fn converted(bars: Vec<(i64, Bar)>, rates: &[(i64, Bar)]) -> Vec<(i64, Bar)> {
    let keys: BTreeSet<i64> = (bars.iter().chain(rates)).map(|(key, _)| *key).collect();
    let (mut bars, mut rates) = (bars.into_iter().peekable(), rates.iter().peekable());
    let (mut last, mut rate): (Option<Bar>, Option<f64>) = (None, None);
    (keys.into_iter())
        .filter_map(|key| {
            while let Some((_, at)) = rates.next_if(|(at, _)| *at <= key) {
                rate = Some(at.close.to_f64());
            }
            let today = match bars.next_if(|(at, _)| *at == key) {
                Some((_, bar)) => bar,
                None => {
                    let last = last?;
                    let close = last.close;
                    Bar {
                        open: close,
                        high: close,
                        low: close,
                        ..last
                    }
                }
            };
            last = Some(today);
            let rate = rate?;
            let times = |price: Price| Price::from_f64(price.to_f64() * rate);
            let [open, high, low, close] =
                [today.open, today.high, today.low, today.close].map(times);
            Some((
                key,
                Bar {
                    open,
                    high,
                    low,
                    close,
                    ..today
                },
            ))
        })
        .collect()
}

/// The index of `members`, each a weight and its bars by [`key`], from `start` on.
fn tally(
    basket: &Basket,
    interval: Interval,
    members: &[(f64, Vec<(i64, Bar)>)],
    start: i64,
) -> Vec<Day> {
    let keys: BTreeSet<i64> = (members.iter())
        .flat_map(|(_, bars)| bars.iter().map(|(key, _)| *key))
        .filter(|key| *key >= start)
        .collect();
    let weights: Vec<f64> = members.iter().map(|(weight, _)| *weight).collect();
    let mut next = vec![0; members.len()];
    let mut before: Vec<Option<f64>> = vec![None; members.len()];
    // Each member's units and the cash, or the level and the closes it moved from.
    let (mut units, mut cash, mut level) = (vec![0.0; members.len()], 0.0, 100.0);
    let mut period = None;
    let mut index = Vec::with_capacity(keys.len());
    for key in keys {
        // Each member's open, high, low and close: of the last it had, flat, if not one now.
        let mut today = Vec::with_capacity(members.len());
        for (at, (_, bars)) in members.iter().enumerate() {
            while next[at] < bars.len() && bars[next[at]].0 < key {
                before[at] = Some(bars[next[at]].1.close.to_f64());
                next[at] += 1;
            }
            let now = (bars.get(next[at]).filter(|(had, _)| *had == key))
                .map(|(_, bar)| [bar.open, bar.high, bar.low, bar.close].map(Price::to_f64));
            today.push(now.or(before[at].map(|close| [close; 4])));
        }
        let Some(today) = today.into_iter().collect::<Option<Vec<[f64; 4]>>>() else {
            continue;
        };
        let (ts, day) = when(interval, key);
        let closes: Vec<f64> = today.iter().map(|prices| prices[3]).collect();
        let Some(from) = period else {
            // The first: 100 at its close.
            if !basket.geometric {
                (units, cash) = held(&weights, &closes, level);
            }
            let [open, high, low, _] = moved(
                basket.geometric,
                &weights,
                &units,
                cash,
                &today,
                &closes,
                level,
            );
            let bar = bar(ts, [open, high, low, level]);
            let units = units.clone();
            index.push(Day {
                bar,
                closes: closes.clone(),
                units,
            });
            period = Some(basket.rebalance.period(day));
            before = closes.into_iter().map(Some).collect();
            continue;
        };
        let was: Vec<f64> = before
            .iter()
            .map(|close| close.unwrap_or(f64::NAN))
            .collect();
        let prices = moved(
            basket.geometric,
            &weights,
            &units,
            cash,
            &today,
            &was,
            level,
        );
        if !prices.iter().all(|price| price.is_finite() && *price > 0.0) {
            continue;
        }
        let (bar, through) = (bar(ts, prices), units.clone());
        index.push(Day {
            bar,
            closes: closes.clone(),
            units: through,
        });
        level = prices[3];
        if !basket.geometric && basket.rebalance.period(day) != from {
            (units, cash) = held(&weights, &closes, level);
            period = Some(basket.rebalance.period(day));
        }
    }
    index
}

/// What's held of each member at `closes`, and the cash, for a level of `level`.
fn held(weights: &[f64], closes: &[f64], level: f64) -> (Vec<f64>, f64) {
    let units = weights
        .iter()
        .zip(closes)
        .map(|(weight, close)| weight * level / close);
    (units.collect(), level * (1.0 - weights.iter().sum::<f64>()))
}

/// The index's open, high, low and close on members' `today`. A high is the most it could have
/// been: each member long at its high and short at its low.
fn moved(
    geometric: bool,
    weights: &[f64],
    units: &[f64],
    cash: f64,
    today: &[[f64; 4]],
    was: &[f64],
    level: f64,
) -> [f64; 4] {
    // Which of a member's prices, for a weight of this sign.
    let at = |pick: fn(f64) -> usize| -> f64 {
        let members = today.iter().zip(weights).zip(units.iter().zip(was));
        match geometric {
            true => {
                members
                    .map(|((prices, w), (_, was))| (prices[pick(*w)] / was).powf(*w))
                    .product::<f64>()
                    * level
            }
            false => {
                members
                    .map(|((prices, w), (units, _))| units * prices[pick(*w)])
                    .sum::<f64>()
                    + cash
            }
        }
    };
    let (open, close) = (at(|_| 0), at(|_| 3));
    let high = at(|sign| if sign > 0.0 { 1 } else { 2 });
    let low = at(|sign| if sign > 0.0 { 2 } else { 1 });
    [
        open,
        high.max(open).max(close),
        low.min(open).min(close),
        close,
    ]
}

fn bar(ts: Ts, [open, high, low, close]: [f64; 4]) -> Bar {
    Bar {
        ts,
        open: Price::from_f64(open),
        high: Price::from_f64(high),
        low: Price::from_f64(low),
        close: Price::from_f64(close),
        volume: Qty::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn basket(rebalance: Rebalance, geometric: bool) -> Basket {
        Basket {
            name: "test".into(),
            title: "test".into(),
            start: 0,
            currency: "USD".into(),
            rebalance,
            geometric,
            members: Vec::new(),
        }
    }

    fn combine(
        basket: &Basket,
        interval: Interval,
        members: &[(f64, Vec<(i64, Bar)>)],
        start: i64,
    ) -> Vec<Bar> {
        let days = tally(basket, interval, members, start);
        days.into_iter().map(|day| day.bar).collect()
    }

    fn days(closes: &[(i64, f64)]) -> Vec<(i64, Bar)> {
        closes
            .iter()
            .map(|&(day, close)| (day, bar(day * DAY, [close; 4])))
            .collect()
    }

    fn closes(bars: &[Bar]) -> Vec<f64> {
        bars.iter()
            .map(|bar| (bar.close.to_f64() * 100.0).round() / 100.0)
            .collect()
    }

    #[test]
    fn an_index_holds_its_weights_from_100_and_sets_them_back_when_due() {
        let a = days(&[(0, 10.0), (1, 20.0), (2, 20.0)]);
        let b = days(&[(0, 100.0), (1, 100.0), (2, 50.0)]);
        let both = [(0.5, a.clone()), (0.5, b.clone())];
        // Units 5 and 0.5: 150, then 125; set back after the second day, 3.75 and 0.75: 112.5.
        let held = combine(&basket(Rebalance::Never, false), Interval::D1, &both, 0);
        assert_eq!(closes(&held), [100.0, 150.0, 125.0]);
        let daily = combine(&basket(Rebalance::Daily, false), Interval::D1, &both, 0);
        assert_eq!(closes(&daily), [100.0, 150.0, 112.5]);
        // What the weights leave is cash: half, 50, and 5 units of a.
        let half = combine(
            &basket(Rebalance::Never, false),
            Interval::D1,
            &[(0.5, a.clone())],
            0,
        );
        assert_eq!(closes(&half), [100.0, 150.0, 150.0]);
        // The geometric one: 100·√2, then back.
        let geometric = combine(&basket(Rebalance::Never, true), Interval::D1, &both, 0);
        assert_eq!(closes(&geometric), [100.0, 141.42, 100.0]);
        // It starts on the first day all have, from its start on; one with no bar that day is as
        // it was.
        let late = [
            (0.5, days(&[(1, 20.0), (2, 40.0)])),
            (0.5, days(&[(0, 100.0), (2, 100.0)])),
        ];
        let held = combine(&basket(Rebalance::Never, false), Interval::D1, &late, 0);
        assert_eq!((held[0].ts, closes(&held)), (DAY, vec![100.0, 150.0]));
        let later = combine(&basket(Rebalance::Never, false), Interval::D1, &both, 1);
        assert_eq!((later[0].ts, closes(&later)), (DAY, vec![100.0, 75.0]));
        // A high is as high as it could have been: a short member at its low.
        let mut wide = b.clone();
        (wide[1].1.high, wide[1].1.low) = (Price::from_f64(110.0), Price::from_f64(80.0));
        let short = combine(
            &basket(Rebalance::Never, false),
            Interval::D1,
            &[(-1.0, wide)],
            0,
        );
        let [high, low] = [short[1].high, short[1].low].map(|price| price.to_f64());
        assert_eq!((high, low), (120.0, 90.0), "cash 200, short 1 unit");
    }

    #[test]
    fn what_each_member_made_adds_up_to_the_basket_s_move() {
        let a = days(&[(0, 10.0), (1, 20.0), (2, 20.0)]);
        let b = days(&[(0, 100.0), (1, 100.0), (2, 50.0)]);
        let both = [(0.5, a), (0.5, b)];
        let mut held = basket(Rebalance::Never, false);
        held.members = vec![("A".into(), 0.5), ("B".into(), 0.5)];
        // 100, 150, then 125: 5 units of a made 50 and half a unit of b lost 25.
        let read = |members: Vec<Member>| {
            let round = |value: f64| (value * 1e4).round() / 1e4;
            (members.into_iter())
                .map(|it| [it.now, it.moved, it.made].map(round))
                .collect::<Vec<_>>()
        };
        let days = tally(&held, Interval::D1, &both, 0);
        assert_eq!(
            read(members(&held, &days)),
            [[0.8, 1.0, 0.5], [0.2, -0.5, -0.25]]
        );
        // From the second day: 150 to 125.
        let since = read(members(&held, &days[1..]));
        assert_eq!(since, [[0.8, 0.0, 0.0], [0.2, -0.5, -0.1667]]);
        // A geometric one's moves are split by weight times log move: a's doubling, then b's
        // halving.
        let mut geometric = held.clone();
        geometric.geometric = true;
        let days = tally(&geometric, Interval::D1, &both, 0);
        let made = read(members(&geometric, &days));
        assert!(made[0][0].is_nan(), "it holds its weights");
        assert_eq!(
            made.iter().map(|it| it[2]).collect::<Vec<_>>(),
            [0.4142, -0.4142]
        );
        // A member alone moves as the basket does; fewer than 20 days say nothing.
        let alone: Vec<(i64, f64)> = (0..30).map(|day| (day, 10.0 + (day % 3) as f64)).collect();
        let mut one = basket(Rebalance::Never, false);
        one.members = vec![("A".into(), 1.0)];
        let days = tally(&one, Interval::D1, &[(1.0, self::days(&alone))], 0);
        let together = |days: &[Day]| members(&one, days)[0].together;
        assert!((together(&days).unwrap() - 1.0).abs() < 1e-9);
        assert_eq!(together(&days[..20]), None);
    }

    #[test]
    fn rebalances_fall_due_as_a_period_turns() {
        let day = |date: &str| parse_date(date).unwrap() / DAY;
        let due = |rebalance: Rebalance, from: &str, to: &str| {
            rebalance.period(day(from)) != rebalance.period(day(to))
        };
        assert!(
            due(Rebalance::Weekly, "2026-12-27", "2026-12-28"),
            "Sunday to Monday"
        );
        assert!(!due(Rebalance::Weekly, "2026-12-28", "2027-01-03"));
        assert!(due(Rebalance::Monthly, "2026-11-30", "2026-12-01"));
        assert!(!due(Rebalance::Quarterly, "2026-11-30", "2026-12-01"));
        assert!(due(Rebalance::Quarterly, "2026-12-31", "2027-01-01"));
        assert!(!due(Rebalance::Never, "2000-01-01", "2026-12-01"));
        // A week's bars of Tokyo's, from Monday's midnight, and of New York's, later on Monday,
        // are of one week; and that week begins on Monday.
        let monday = parse_date("2026-12-28").unwrap();
        let week = key(Interval::W1, "^N225", monday);
        assert_eq!(key(Interval::W1, "SPY", monday + 14 * HOUR), week);
        assert_eq!(key(Interval::W1, "EURUSD=X", monday - HOUR), week);
        assert_eq!(when(Interval::W1, week).0, monday);
        // A basket's weeks are its days'.
        let days: Vec<Bar> = (0..9)
            .map(|at| bar(monday + at * DAY, [10.0 + at as f64; 4]))
            .collect();
        let weeks = weeks(&days);
        let read = |bar: &Bar| [bar.ts, bar.open.0, bar.high.0, bar.low.0, bar.close.0];
        let price = |value: f64| Price::from_f64(value).0;
        assert_eq!(
            weeks.iter().map(read).collect::<Vec<_>>(),
            [
                [monday, price(10.0), price(16.0), price(10.0), price(16.0)],
                [
                    monday + 7 * DAY,
                    price(17.0),
                    price(18.0),
                    price(17.0),
                    price(18.0)
                ],
            ]
        );
    }

    #[test]
    fn a_member_in_another_currency_is_turned_into_the_basket_s() {
        let yen = days(&[(0, 1000.0), (1, 1000.0), (2, 2000.0)]);
        let rates = days(&[(1, 0.01), (2, 0.005), (3, 0.01)]);
        assert_eq!(
            closes(
                &converted(yen, &rates)
                    .into_iter()
                    .map(|(_, bar)| bar)
                    .collect::<Vec<_>>()
            ),
            [10.0, 10.0, 20.0]
        );
    }

    #[test]
    fn baskets_are_checked_as_they_are_read() {
        for (name, _) in BUILT_IN {
            let basket = Basket::named(name).unwrap();
            assert!(!basket.members.is_empty(), "{name}");
        }
        let dollar = Basket::named("dollar").unwrap();
        assert!(
            dollar.geometric
                && dollar
                    .members
                    .iter()
                    .any(|(symbol, weight)| symbol == "EURUSD=X" && *weight < 0.0)
        );
        let mut read =
            Basket::parse("mine", r#"{"members": {"spy": 0.6, "eurusd": 0.4}}"#).unwrap();
        read.members.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(
            read.members,
            [("EURUSD=X".to_owned(), 0.4), ("SPY".to_owned(), 0.6)]
        );
        assert_eq!(
            (read.rebalance, read.currency.as_str(), read.start),
            (Rebalance::Never, "USD", 0)
        );
        let many: String = (0..51)
            .map(|at| format!("\"S{at}\": 1"))
            .collect::<Vec<_>>()
            .join(",");
        let wrong = [
            (r#"{"members": {}}"#, "0 members"),
            (&format!("{{\"members\": {{{many}}}}}"), "51 members"),
            (r#"{"members": {"SPY": 0}}"#, "weight"),
            (r#"{"members": {"SPY": "half"}}"#, "weight"),
            (r#"{"members": {"basket:dollar": 1}}"#, "isn't a member"),
            (r#"{"members": {"SPY;rm": 1}}"#, "isn't a symbol"),
            (
                r#"{"members": {"SPY": 1}, "rebalnce": "monthly"}"#,
                "no \"rebalnce\"",
            ),
            (
                r#"{"members": {"SPY": 1}, "rebalance": "hourly"}"#,
                "isn't never",
            ),
            (r#"{"members": {"SPY": 1}, "start": "2020"}"#, "YYYY-MM-DD"),
            (r#"{"members": {"SPY": 1}, "currency": "usd"}"#, "like USD"),
        ];
        for (text, says) in wrong {
            let error = Basket::parse("mine", text).unwrap_err();
            assert!(error.contains(says), "{text}: {error}");
        }
        assert!(
            Basket::named("../etc")
                .unwrap_err()
                .contains("letters, digits")
        );
        assert_eq!(Basket::named("BIG-TECH").unwrap().name, "big-tech");
        assert!(
            Basket::named("nothing")
                .unwrap_err()
                .contains("dollar, big-tech")
        );
    }
}
