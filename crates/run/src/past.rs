//! Trading the past: the markets as they were by a time that isn't now, for an account whose clock
//! stands there. What came after it is never said.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use quantika_broker::{Event, Look, Product, Status};
use quantika_core::time::{DAY, HOUR, fmt_date, now};
use quantika_core::{Bar, Interval, Price, Qty, Ts};
use quantika_data::yahoo::Action;
use quantika_data::{binance, yahoo};

use crate::commands::{history, split_symbol, traded};
use crate::prices::{Desk, events, tick};

/// Where the accounts in the past are kept, by those of now, in `dir`.
pub fn folder(dir: &Path) -> PathBuf {
    dir.join("past")
}

/// A market's bars at the prices they traded at, with its dividends and splits: from before the
/// time they were asked for until when that was.
struct Told {
    from: Ts,
    until: Ts,
    /// The least that its price moves.
    tick: Price,
    bars: Vec<Bar>,
    actions: Vec<(Ts, Action)>,
}

/// A market up to a time, as a chart had it then.
pub struct Charted {
    /// At the prices since the last split.
    pub bars: Vec<Bar>,
    /// Each split: when it was, and how many shares it made of one.
    pub splits: Vec<(Ts, f64)>,
    /// The least that its price moves.
    pub tick: Price,
}

type Known = HashMap<(String, Interval), Arc<Told>>;

/// What was asked for already, as each bar that's played needs it again.
static TOLD: Mutex<Option<Known>> = Mutex::new(None);

/// The bars that `clock` goes by: of an hour in the last two years, as Yahoo keeps those for no
/// longer, and before of a day.
pub fn step(clock: Ts) -> Interval {
    match now() - clock < 728 * DAY {
        true => Interval::H1,
        false => Interval::D1,
    }
}

/// What's known by `key` already, if it `fits`, or else what `ask` says.
fn known(
    key: (String, Interval),
    fits: impl Fn(&Told) -> bool,
    ask: impl FnOnce() -> Result<Told, String>,
) -> Result<Arc<Told>, String> {
    let all = || TOLD.lock().unwrap_or_else(PoisonError::into_inner);
    let had = all().as_ref().and_then(|all| all.get(&key).cloned());
    if let Some(had) = had.filter(|had| fits(had)) {
        return Ok(had);
    }
    let told = Arc::new(ask()?);
    all().get_or_insert_default().insert(key, Arc::clone(&told));
    Ok(told)
}

fn told(symbol: &str, clock: Ts) -> Result<Arc<Told>, String> {
    let (interval, until) = (step(clock), now());
    // As much of what came before as a chart shows.
    let from = match interval {
        Interval::H1 => (clock - 120 * DAY).max(until - 729 * DAY),
        _ => clock - 800 * DAY,
    };
    known(
        (symbol.to_owned(), interval),
        |had| had.from <= from && clock <= had.until,
        || {
            let (history, actions) = traded(symbol, interval, from, until)?;
            Ok(Told {
                from,
                until,
                tick: history.instrument.tick,
                bars: history.bars,
                actions,
            })
        },
    )
}

/// How long after it began a day's bar of the market `symbol` is over: that of one session, which
/// no exchange has longer than this, but for what trades day and night.
fn session(symbol: &str) -> Ts {
    let nonstop = symbol.contains(':') || symbol.ends_with("=X") || symbol.contains("-USD");
    if nonstop { DAY } else { 9 * HOUR }
}

/// The same of the bars that `clock` goes by.
fn span(symbol: &str, clock: Ts) -> Ts {
    match step(clock) {
        Interval::D1 => session(symbol),
        interval => interval.nanos(),
    }
}

/// Those of the daily `bars` of the market `symbol` that are over by `clock`, if it's in the past.
pub fn over<'a>(symbol: &str, bars: &'a [Bar], clock: Option<Ts>) -> &'a [Bar] {
    let end = |bar: &Bar| bar.ts + session(symbol);
    match clock {
        Some(clock) => &bars[..bars.partition_point(|bar| end(bar) <= clock)],
        None => bars,
    }
}

impl Told {
    /// How many of its bars, each of a `span`, were over by `clock`.
    fn by(&self, clock: Ts, span: Ts) -> usize {
        self.bars.partition_point(|bar| bar.ts + span <= clock)
    }

    /// Its splits by `clock`: when, and how many new shares for how many old.
    fn splits(&self, clock: Ts) -> impl Iterator<Item = (Ts, f64, f64)> {
        let by = self.actions.iter().take_while(move |(ts, _)| *ts <= clock);
        by.filter_map(|(ts, action)| match action {
            Action::Split(new, old) => Some((*ts, *new as f64, *old as f64)),
            Action::Dividend(_) => None,
        })
    }
}

/// What the market `symbol` did after `from` and by `to`.
pub fn did(symbol: &str, from: Ts, to: Ts) -> Result<Vec<(Ts, Event)>, String> {
    let told = told(symbol, to)?;
    let span = span(symbol, to);
    let bars = &told.bars[told.by(from, span)..told.by(to, span)];
    let actions = (told.actions.iter()).filter(|(ts, _)| from < *ts && *ts <= to);
    let (bars, actions) = (bars.to_vec(), actions.copied().collect());
    Ok(events(symbol, span, bars, actions))
}

/// What the market `symbol` was at by `clock`. It isn't open: an order fills at the next price.
pub fn look(symbol: &str, clock: Ts) -> Result<Look, String> {
    let told = told(symbol, clock)?;
    let span = span(symbol, clock);
    let last = told.bars[..told.by(clock, span)].last();
    let last = last.ok_or_else(|| format!("{symbol} has no price by {}", fmt_date(clock)))?;
    let end = last.ts + span;
    // One that was split since is at that price already.
    let (mut price, mut at) = (tick(symbol, last.close), end);
    for (ts, new, old) in told.splits(clock).filter(|(ts, ..)| *ts > end) {
        (price, at) = (Price::from_f64(price.to_f64() * old / new), ts);
    }
    Ok(Look {
        price,
        at,
        ..Look::default()
    })
}

/// Plays the accounts kept in `dir`, which are in the past, on `bars` bars of the market `symbol`,
/// or as many as there are by now. It stops at one where an order was filled or is over otherwise,
/// for whoever plays to see.
pub fn play(dir: &Path, symbol: &str, bars: usize) -> Result<(), String> {
    let mut desk = Desk::open(&folder(dir))?;
    let clock = desk.now();
    let (told, span) = (told(symbol, clock)?, span(symbol, clock));
    let next = told.bars[told.by(clock, span)..].iter().take(bars);
    let ends = next.map(|bar| bar.ts + span);
    let mut ends = ends.take_while(|end| *end <= now()).peekable();
    ends.peek().ok_or("That's all there is until now")?;
    if let Some(why) = desk.refresh(&[])?.first() {
        return Err(why.clone());
    }
    let had = over_by_now(&desk)?;
    for end in ends {
        desk.play(end)?;
        if over_by_now(&desk)? != had {
            break;
        }
    }
    Ok(())
}

/// How many orders of the open accounts are over, or none once an account is.
fn over_by_now(desk: &Desk) -> Result<Option<usize>, String> {
    let mut count = None;
    for dealer in desk.broker.dealers() {
        let orders = desk.broker.store().orders(dealer.account.id, true);
        let orders = orders.map_err(|err| err.to_string())?;
        let over = orders.iter().filter(|one| one.status != Status::Working);
        count = Some(count.unwrap_or(0) + over.count());
    }
    Ok(count)
}

/// The bars of the market `symbol` that were over by `clock`, at most `most` of them.
pub fn chart(symbol: &str, clock: Ts, most: usize) -> Result<Charted, String> {
    let told = told(symbol, clock)?;
    let count = told.by(clock, span(symbol, clock));
    let mut bars = told.bars[count.saturating_sub(most)..count].to_vec();
    for (ts, new, old) in told.splits(clock) {
        for bar in bars.iter_mut().take_while(|bar| bar.ts < ts) {
            for price in [&mut bar.open, &mut bar.high, &mut bar.low, &mut bar.close] {
                *price = Price::from_f64(price.to_f64() * old / new);
            }
            bar.volume = Qty::from_f64(bar.volume.to_f64() * new / old);
        }
    }
    let splits = told.splits(clock).map(|(ts, new, old)| (ts, new / old));
    Ok(Charted {
        bars,
        splits: splits.collect(),
        tick: told.tick,
    })
}

/// The rate of `currency`'s central bank on the day of `ts`, in percent a year: none before the
/// first that's known.
pub fn rate(currency: &str, ts: Ts) -> Result<f64, String> {
    let country = currency.get(..2).unwrap_or_default();
    let symbol = format!("econ:{country}.RATE");
    let told = known(
        (symbol.clone(), Interval::D1),
        |_| true,
        || {
            let history = history(&symbol, Interval::D1, 0, now())?;
            Ok(Told {
                from: 0,
                until: now(),
                tick: history.instrument.tick,
                bars: history.bars,
                actions: Vec::new(),
            })
        },
    )?;
    let by = told.bars.partition_point(|bar| bar.ts <= ts);
    Ok(told.bars[..by].last().map_or(0.0, |bar| bar.close.to_f64()))
}

/// The ways to hold a market that were there in the past, of the `ways` there are now: what
/// expires isn't, nor is what pays funding.
pub fn ways(ways: Vec<Product>) -> Result<Vec<Product>, String> {
    use quantika_broker::Kind::{Cfd, Coin, Fx, Share};
    let symbol = ways[0].symbol.clone();
    let (venue, _) = split_symbol(&symbol)?;
    let kept = venue == yahoo::VENUE || venue == binance::Market::Spot.venue();
    let was = |one: &Product| matches!(one.kind, Share | Cfd | Fx | Coin) && !one.on_future();
    let ways: Vec<Product> = ways.into_iter().filter(|one| kept && was(one)).collect();
    match ways.is_empty() {
        true => Err(format!(
            "{symbol} can't be traded in the past: shares, funds, indices, currencies and coins can"
        )),
        false => Ok(ways),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use quantika_broker::{AccountKind, Order, offered};
    use quantika_core::time::{MINUTE, parse_date};
    use quantika_core::{AssetClass, Money, Side};

    use super::*;

    fn day(date: &str) -> Ts {
        parse_date(date).unwrap()
    }

    /// Has `symbol` be known, by the open, high, low and close of each day.
    fn tell(symbol: &str, days: &[(&str, [f64; 4])], actions: &[(Ts, Action)]) {
        let open = if symbol.starts_with("econ:") {
            0
        } else {
            13 * HOUR + 30 * MINUTE
        };
        let bar = |(date, [open_at, high, low, close]): &(&str, [f64; 4])| Bar {
            ts: day(date) + open,
            open: Price::from_f64(*open_at),
            high: Price::from_f64(*high),
            low: Price::from_f64(*low),
            close: Price::from_f64(*close),
            volume: Qty::from_f64(1_000.0),
        };
        let told = Told {
            from: 0,
            until: now(),
            tick: Price::from_f64(0.01),
            bars: days.iter().map(bar).collect(),
            actions: actions.to_vec(),
        };
        let mut all = TOLD.lock().unwrap();
        let key = (symbol.to_owned(), Interval::D1);
        all.get_or_insert_default().insert(key, Arc::new(told));
    }

    /// Four for one on a Monday, and a dollar a share the day after.
    fn market() {
        let open = |date: &str| day(date) + 13 * HOUR + 30 * MINUTE;
        tell(
            "TST",
            &[
                ("2020-08-25", [396.0, 404.0, 392.0, 400.0]),
                ("2020-08-26", [404.0, 412.0, 400.0, 408.0]),
                ("2020-08-27", [408.0, 416.0, 404.0, 412.0]),
                ("2020-08-28", [412.0, 424.0, 408.0, 420.0]),
                ("2020-08-31", [106.0, 110.0, 104.0, 108.0]),
                ("2020-09-01", [109.0, 112.0, 107.0, 110.0]),
                ("2020-09-02", [110.0, 111.0, 90.0, 95.0]),
            ],
            &[
                (open("2020-08-31"), Action::Split(4, 1)),
                (open("2020-09-01"), Action::Dividend(1.0)),
            ],
        );
        tell("econ:US.RATE", &[("2020-01-01", [0.0; 4])], &[]);
    }

    #[test]
    fn nothing_is_said_of_what_came_after() {
        market();
        let at = |date: &str, hour: i64| day(date) + hour * HOUR;
        let price = |clock: Ts| look("TST", clock).unwrap().price.to_f64();
        // A session is over the same day, and not before.
        assert_eq!(price(at("2020-08-26", 22)), 400.0);
        assert_eq!(price(at("2020-08-26", 23)), 408.0);
        assert!(look("TST", at("2020-08-25", 22)).is_err());

        let closes = |clock: Ts| -> Vec<f64> {
            let charted = chart("TST", clock, 3).unwrap();
            charted.bars.iter().map(|bar| bar.close.to_f64()).collect()
        };
        assert_eq!(closes(at("2020-08-28", 23)), [408.0, 412.0, 420.0]);
        // Split from the moment it is, before a bar of after it is over.
        assert_eq!(closes(at("2020-08-31", 14)), [102.0, 103.0, 105.0]);
        assert_eq!(price(at("2020-08-31", 14)), 105.0);
        assert_eq!(closes(at("2020-08-31", 23)), [103.0, 105.0, 108.0]);
        let charted = chart("TST", at("2020-08-28", 23), 3).unwrap();
        assert!(charted.splits.is_empty(), "nobody knows of it yet");
    }

    #[test]
    fn an_account_plays_the_past_a_bar_at_a_time_or_at_once() {
        market();
        // So many bars at a time, or all at once until a day.
        let played = |name: &str, steps: &[usize], until: Option<&str>| {
            let dir = std::env::temp_dir().join(format!("quantika-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            let mut desk = Desk::open(&folder(&dir)).unwrap();
            let cash = Money::from_f64(100_000.0);
            let from = day("2020-08-26");
            let open = |desk: &mut Desk| {
                (desk.broker).open_past("Then", "USD", AccountKind::Margin, cash, from)
            };
            let account = open(&mut desk).unwrap().id;
            assert!(open(&mut desk).is_err(), "one at a time");
            desk.refresh(&["TST".to_owned()]).unwrap();
            let ways = offered("TST", AssetClass::Equity, ("USD", 2), "Test").unwrap();
            let mut order = Order::new(Side::Buy, Some(Qty::from_f64(10.0)), "you");
            order.stop_loss = Some(Price::from_f64(380.0));
            let sent = desk.broker.place(account, &ways[0], order, desk.now());
            assert_eq!(sent.unwrap().status, Status::Working, "for the next open");
            for bars in steps {
                play(&dir, "TST", *bars).unwrap();
            }
            if let Some(date) = until {
                desk.play(day(date) + 22 * HOUR + 30 * MINUTE).unwrap();
            }
            desk.broker.read().unwrap();
            let store = desk.broker.store();
            let told = (
                store.orders(account, true).unwrap(),
                store.days(account).unwrap(),
            );
            let dealer = desk.broker.dealers().next().unwrap();
            let equity = dealer
                .standing(desk.broker.world())
                .unwrap()
                .equity
                .to_f64();
            let over = (desk.now(), play(&dir, "TST", 1).is_ok());
            fs::remove_dir_all(&dir).unwrap();
            (over, equity, told)
        };
        let slow = played("slow", &[1, 1, 1, 1, 1], None);
        let fast = played("fast", &[], Some("2020-09-01"));
        assert_eq!(slow, fast, "it's the same however it goes on");

        let ((clock, more), equity, (orders, days)) = slow;
        assert_eq!((fmt_date(clock).as_str(), more), ("2020-09-01", true));
        // 10 at 404 are 40 at 110, with a dollar on each of the 40.
        assert_eq!(equity, 100_000.0 + 40.0 * 110.0 - 10.0 * 404.0 + 40.0);
        let bought = &orders[0];
        assert_eq!(bought.price, Some(Price::from_f64(404.0)), "the next open");
        assert_eq!(orders[1].stop, Some(Price::from_f64(95.0)), "split with it");
        assert_eq!(days.len(), 7, "each day it was open, weekends too");

        // It stops at the bar where it's bought, and where it falls through its stop loss.
        let ((clock, _), ..) = played("bought", &[7], None);
        assert_eq!(fmt_date(clock), "2020-08-26");
        let ((clock, more), _, (orders, _)) = played("stopped", &[7, 7], None);
        assert!(!more, "that's all there is");
        let sold = &orders[1];
        assert_eq!(
            (sold.status, sold.price),
            (Status::Filled, Some(Price::from_f64(95.0)))
        );
        let on = sold.done.map(fmt_date);
        assert_eq!(
            (on.as_deref(), fmt_date(clock).as_str()),
            (Some("2020-09-02"), "2020-09-02")
        );
    }

    #[test]
    fn what_expires_has_no_past() {
        let ways = |symbol: &str, class: AssetClass| {
            super::ways(offered(symbol, class, ("USD", 2), "").unwrap())
        };
        assert!(ways("AAPL", AssetClass::Equity).is_ok_and(|ways| ways.len() == 2));
        assert!(ways("^GSPC", AssetClass::Index).is_ok());
        assert!(ways("EURUSD=X", AssetClass::Fx).is_ok());
        assert!(ways("binance:BTCUSDT", AssetClass::Crypto).is_ok());
        assert!(ways("GCG27.CMX", AssetClass::Future).is_err());
        assert!(ways("dex:solana:So11", AssetClass::Crypto).is_err());
    }
}
