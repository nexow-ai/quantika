//! The bars charts show: from Yahoo or a venue, fetched on worker threads, once for all the panes
//! that show them, and again once they are as old as one bar. Until they come, or when the fetch
//! fails, the catalog's series shows.

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::SyncSender;
use std::thread;
use std::time::{Duration, Instant};

use quantika_core::num::SCALE;
use quantika_core::time::now;
use quantika_core::{Bar, Interval, Price, Ts};
use quantika_data::Catalog;

use crate::app::Event;
use crate::commands;

/// A chart's timeframes: the interval its bars are fetched at, and how many of those make one.
pub const TIMEFRAMES: [(&str, Interval, usize); 8] = [
    ("1m", Interval::M1, 1),
    ("5m", Interval::M5, 1),
    ("15m", Interval::M15, 1),
    ("30m", Interval::M30, 1),
    ("1h", Interval::H1, 1),
    ("4h", Interval::H1, 4),
    ("1d", Interval::D1, 1),
    ("1wk", Interval::W1, 1),
];
/// Where a new chart starts.
pub const DAILY: usize = 6;
/// The bars a chart asks for: more than fit across a wide pane.
const BARS: i64 = 600;
/// The soonest a chart is fetched again, however short its bars.
const REFRESH: Duration = Duration::from_secs(60);

/// Bars for one symbol and interval, with how many decimals its prices have, and when they were
/// fetched: `None` for the catalog's, which are worth fetching fresh.
pub struct Bars {
    pub bars: Vec<Bar>,
    pub decimals: usize,
    pub at: Option<Instant>,
}

/// A symbol as the command line names it, `SPY` or `binance:BTCUSDT`, and an interval.
pub type Key = (String, Interval);

#[derive(Default)]
pub struct Cache {
    bars: HashMap<Key, Bars>,
    pending: HashSet<Key>,
    /// Why a fetch failed, and when, to try again after [`REFRESH`] rather than every second.
    failed: HashMap<Key, (String, Instant)>,
}

impl Cache {
    pub fn get(&self, key: &Key) -> Option<&Bars> {
        self.bars.get(key)
    }

    pub fn is_pending(&self, key: &Key) -> bool {
        self.pending.contains(key)
    }

    /// Why the last fetch failed, if it did.
    pub fn error(&self, key: &Key) -> Option<&str> {
        self.failed.get(key).map(|(err, _)| err.as_str())
    }

    /// Has the next [`Cache::tend`] fetch them again.
    pub fn refresh(&mut self, key: &Key) {
        self.failed.remove(key);
        if let Some(bars) = self.bars.get_mut(key) {
            bars.at = None;
        }
    }

    /// Fetches `key`'s bars when it has none or they're a bar old, unless they're on their way
    /// or just failed. Shows the catalog's meanwhile. Returns whether something changed.
    pub fn tend(&mut self, key: Key, catalog: &Catalog, tx: &SyncSender<Event>) -> bool {
        let mut changed = false;
        if !self.bars.contains_key(&key)
            && let Some(stored) = stored(catalog, &key)
        {
            self.bars.insert(key.clone(), stored);
            changed = true;
        }
        let interval = key.1.nanos() as u64;
        let fresh = (self.bars.get(&key))
            .and_then(|bars| bars.at)
            .is_some_and(|at| at.elapsed() < REFRESH.max(Duration::from_nanos(interval)));
        let failed = (self.failed.get(&key)).is_some_and(|(_, at)| at.elapsed() < REFRESH);
        if fresh || failed || self.pending.contains(&key) {
            return changed;
        }
        self.pending.insert(key.clone());
        let (tx, (symbol, interval)) = (tx.clone(), key);
        // Enough for the widest timeframe made of these bars, 4h of 1h.
        let most = TIMEFRAMES.iter().filter(|t| t.1 == interval).map(|t| t.2);
        let span = BARS * most.max().unwrap_or(1) as i64 * interval.nanos();
        thread::spawn(move || {
            let result = commands::history(&symbol, interval, now() - span, now())
                .map(|history| (history.bars, decimals(history.instrument.tick)));
            let _ = tx.send(Event::Bars {
                symbol,
                interval,
                result,
            });
        });
        true
    }

    /// Does so for each of `keys`, but starts no more fetches once `most` are on their way: the
    /// others start as those come. Returns whether something changed.
    pub fn tend_some(
        &mut self,
        keys: Vec<Key>,
        most: usize,
        catalog: &Catalog,
        tx: &SyncSender<Event>,
    ) -> bool {
        let mut changed = false;
        for key in keys {
            if self.pending.len() >= most {
                break;
            }
            changed |= self.tend(key, catalog, tx);
        }
        changed
    }

    pub fn on_bars(&mut self, key: Key, result: Result<(Vec<Bar>, usize), String>) {
        self.pending.remove(&key);
        match result {
            Ok((bars, decimals)) => {
                self.failed.remove(&key);
                let at = Some(Instant::now());
                self.bars.insert(key, Bars { bars, decimals, at });
            }
            Err(err) => drop(self.failed.insert(key, (err, Instant::now()))),
        }
    }
}

/// `symbol`'s bars of `interval` in the catalog, the last that a chart shows, if it has them.
fn stored(catalog: &Catalog, (symbol, interval): &Key) -> Option<Bars> {
    let (venue, name) = commands::split_symbol(symbol).ok()?;
    let (id, instrument) = catalog.instrument(name, venue).ok()??;
    let series = catalog.open_series(id, *interval).ok()?;
    let bars = series.bars();
    let keep = (BARS * 4) as usize; // Enough for 4h of 1h.
    Some(Bars {
        bars: bars[bars.len().saturating_sub(keep)..].to_vec(),
        decimals: decimals(instrument.tick),
        at: None,
    })
}

/// `bars` merged into bars `span` long, each starting on a multiple of it since 1970 (UTC):
/// the first's open, the highest high, the lowest low, the last's close and all the volume.
pub fn resample(bars: &[Bar], span: Ts) -> Vec<Bar> {
    let mut out: Vec<Bar> = Vec::with_capacity(bars.len() / 2 + 1);
    for bar in bars {
        let ts = bar.ts - bar.ts.rem_euclid(span);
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

/// How many decimals a tick has: 2 for 0.01.
pub fn decimals(tick: Price) -> usize {
    let (mut step, mut decimals) = (tick.0.max(1), 0);
    while step < SCALE && decimals < 9 {
        step *= 10;
        decimals += 1;
    }
    decimals
}

#[cfg(test)]
mod tests {
    use super::*;
    use quantika_core::Qty;
    use quantika_core::time::HOUR;

    fn bar(hour: i64, open: f64, high: f64, low: f64, close: f64) -> Bar {
        Bar {
            ts: hour * HOUR,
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
            bar(3, 9.0, 9.5, 8.0, 9.2), // The end of the 0:00 bar.
            bar(4, 10.0, 11.0, 9.0, 10.5),
            bar(5, 10.5, 12.0, 10.0, 11.0),
            bar(7, 11.0, 11.5, 8.5, 9.0), // 6:00 is missing, as when a market is shut.
            bar(8, 9.0, 9.0, 9.0, 9.0),
        ];
        let four = resample(&hourly, 4 * HOUR);
        assert_eq!(four.len(), 3);
        assert_eq!(four[0], Bar { ts: 0, ..hourly[0] });
        let middle = four[1];
        assert_eq!(middle.ts, 4 * HOUR);
        assert_eq!(middle.open, Price::from_f64(10.0));
        assert_eq!(middle.high, Price::from_f64(12.0));
        assert_eq!(middle.low, Price::from_f64(8.5));
        assert_eq!(middle.close, Price::from_f64(9.0));
        assert_eq!(middle.volume, Qty::from_f64(3.0));
        assert_eq!(four[2].ts, 8 * HOUR);
    }

    #[test]
    fn a_tick_gives_its_decimals() {
        assert_eq!(decimals(Price::from_f64(0.01)), 2);
        assert_eq!(decimals(Price::from_f64(1.0)), 0);
        assert_eq!(decimals(Price::from_f64(0.00001)), 5);
        assert_eq!(decimals(Price(1)), 9);
    }

    #[test]
    fn some_are_fetched_at_a_time_and_the_rest_as_those_come() {
        let home = std::env::temp_dir().join(format!("quantika-some-{}", std::process::id()));
        let catalog = Catalog::open(&home).unwrap();
        let (tx, rx) = std::sync::mpsc::sync_channel(64);
        let mut cache = Cache::default();
        // Of a venue there isn't, so each fails without asking the network.
        let keys: Vec<Key> = (0..10)
            .map(|n| (format!("nowhere:{n}"), Interval::D1))
            .collect();
        let mut most = 0;
        let mut asked = 0;
        while asked < 10 {
            cache.tend_some(keys.clone(), 4, &catalog, &tx);
            most = most.max(cache.pending.len());
            let Ok(Event::Bars {
                symbol,
                interval,
                result,
            }) = rx.recv()
            else {
                panic!("an answer");
            };
            cache.on_bars((symbol, interval), result);
            asked += 1;
        }
        assert_eq!(most, 4);
        assert!(
            !cache.tend_some(keys.clone(), 4, &catalog, &tx),
            "all failed just now"
        );
        assert!(keys.iter().all(|key| cache.error(key).is_some()));
        std::fs::remove_dir_all(&home).unwrap();
    }

    #[test]
    fn bars_are_fetched_once_and_a_failure_waits_until_asked_again() {
        let home = std::env::temp_dir().join(format!("quantika-bars-{}", std::process::id()));
        let catalog = Catalog::open(&home).unwrap();
        let (tx, _rx) = std::sync::mpsc::sync_channel(4);
        let mut cache = Cache::default();
        // Marked as on its way by hand, so the test asks no one for anything.
        let key: Key = ("SPY".into(), Interval::D1);
        cache.pending.insert(key.clone());
        assert!(
            !cache.tend(key.clone(), &catalog, &tx),
            "already on its way"
        );
        cache.on_bars(key.clone(), Err("offline".into()));
        assert_eq!(
            (cache.error(&key), cache.is_pending(&key)),
            (Some("offline"), false)
        );
        assert!(!cache.tend(key.clone(), &catalog, &tx), "it just failed");
        cache.on_bars(key.clone(), Ok((vec![bar(1, 1.0, 1.0, 1.0, 1.0)], 2)));
        assert_eq!(cache.error(&key), None);
        assert!(!cache.tend(key.clone(), &catalog, &tx), "they're fresh");
        cache.refresh(&key);
        assert!(cache.get(&key).unwrap().at.is_none(), "due again");
        std::fs::remove_dir_all(&home).unwrap();
    }
}
