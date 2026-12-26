//! The bars charts show: from Yahoo or a venue, fetched on worker threads, once for all the panes
//! that show them, and again once they are as old as one bar. Until they come, or when the fetch
//! fails, the catalog's series shows.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::SyncSender;
use std::thread;
use std::time::{Duration, Instant};

use quantika_core::num::SCALE;
use quantika_core::time::{fmt_date, now};
use quantika_core::{Bar, Interval, Price, Ts};
use quantika_data::{Catalog, History};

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
    /// Those it looked for among the bars kept.
    looked: HashSet<Key>,
    /// How far back those that must go further than most do.
    reach: HashMap<Key, Ts>,
}

impl Cache {
    pub fn get(&self, key: &Key) -> Option<&Bars> {
        self.bars.get(key)
    }

    /// What a pane reading `keys`' bars says of how old they are while offline: the day of the
    /// newest.
    pub fn offline(&self, keys: impl IntoIterator<Item = Key>) -> Option<String> {
        let newest = keys
            .into_iter()
            .filter_map(|key| self.get(&key)?.bars.last().map(|bar| bar.ts));
        Some(format!("offline, bars to {}", fmt_date(newest.max()?)))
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

    /// Has `key`'s bars go back to `from`, where they'd start later.
    pub fn reach(&mut self, key: &Key, from: Ts) {
        let far = self.reach.entry(key.clone()).or_insert(Ts::MAX);
        if from >= *far {
            return;
        }
        *far = from;
        if let Some(had) = self.bars.get_mut(key)
            && had.bars.first().is_none_or(|bar| bar.ts > from)
        {
            had.at = None;
        }
    }

    /// Has `key`'s bars go back as many more as a chart asks for, of a timeframe `factor` of
    /// them a bar, from the oldest it has: for a chart whose view nears it.
    // ponytail: each fetch after gets all of them again, from the oldest; fetch only the newest
    // and add them to those it has if charts that far back get slow.
    pub fn older(&mut self, key: &Key, factor: usize) {
        if let Some(first) = self.bars.get(key).and_then(|bars| bars.bars.first()) {
            let from = first.ts - BARS * factor as i64 * key.1.nanos();
            self.reach(key, from);
        }
    }

    /// Fetches `key`'s bars when it has none or they're a bar old, unless they're on their way
    /// or just failed. Shows the catalog's meanwhile. Returns whether something changed.
    pub fn tend(&mut self, key: Key, catalog: &Catalog, tx: &SyncSender<Event>) -> bool {
        let mut changed = false;
        if !self.bars.contains_key(&key)
            && let Some(stored) = (stored(catalog, &key).filter(|had| !had.bars.is_empty()))
                .or_else(|| {
                    let first = self.looked.insert(key.clone());
                    first.then(|| stored(&Catalog::open(&kept(catalog)).ok()?, &key))?
                })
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
        let reach = self.reach.get(&key).copied();
        let (tx, (symbol, interval), kept) = (tx.clone(), key, kept(catalog));
        // Enough for the widest timeframe made of these bars, 4h of 1h.
        let most = TIMEFRAMES.iter().filter(|t| t.1 == interval).map(|t| t.2);
        let span = BARS * most.max().unwrap_or(1) as i64 * interval.nanos();
        let from = reach.unwrap_or(Ts::MAX).min(now() - span);
        thread::spawn(move || {
            let result = commands::history(&symbol, interval, from, now());
            if let Ok(history) = &result {
                keep(&kept, history, interval);
            }
            let result = result.map(|history| (history.bars, decimals(history.instrument.tick)));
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
            Err(err) => {
                // Not as far back next time: some have no more, and the view would stop there.
                self.reach.remove(&key);
                self.failed.insert(key, (err, Instant::now()));
            }
        }
    }
}

/// Where the bars last fetched of each market are kept: a catalog of their own in the project's
/// data, never its own catalog, which they'd leave holes in, as they're only the latest.
fn kept(catalog: &Catalog) -> PathBuf {
    catalog.home().join("kept")
}

/// Keeps `history`'s bars of `interval` in the catalog at `kept`, in place of those kept before.
fn keep(kept: &Path, history: &History, interval: Interval) {
    if let Ok(catalog) = Catalog::open(kept)
        && let Ok(id) = catalog.put_instrument(&history.instrument)
        && !history.bars.is_empty()
    {
        let venue = &history.instrument.venue;
        let _ = catalog.save_bars(id, interval, &history.bars, venue, true);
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

    #[test]
    fn bars_fetched_are_kept_apart_and_shown_where_the_catalog_has_none() {
        use quantika_core::{AssetClass, Instrument, InstrumentId, Qty};
        let home = std::env::temp_dir().join(format!("quantika-kept-{}", std::process::id()));
        let catalog = Catalog::open(&home).unwrap();
        let instrument = Instrument {
            id: InstrumentId::default(),
            symbol: "SPY".into(),
            venue: "yahoo".into(),
            asset_class: AssetClass::Etf,
            currency: "USD".into(),
            tick: Price::from_f64(0.01),
            lot: Qty::from_f64(1.0),
            multiplier: 1,
            name: "SPDR S&P 500".into(),
        };
        let close = Price::from_f64(690.0);
        let bars = vec![Bar {
            ts: 20_000 * quantika_core::time::DAY,
            close,
            ..Bar::default()
        }];
        keep(
            &kept(&catalog),
            &History {
                instrument,
                bars: bars.clone(),
            },
            Interval::D1,
        );
        assert!(
            catalog.instrument("SPY", "yahoo").unwrap().is_none(),
            "never in its catalog"
        );
        let (tx, _rx) = std::sync::mpsc::sync_channel(4);
        let (mut cache, key): (Cache, Key) = (Cache::default(), ("SPY".into(), Interval::D1));
        cache.pending.insert(key.clone()); // Asks no one.
        assert!(cache.tend(key.clone(), &catalog, &tx));
        let shown = cache.get(&key).unwrap();
        assert_eq!(
            (&shown.bars, shown.decimals, shown.at),
            (&bars, 2, None),
            "due again"
        );
        // A view near the oldest asks for 600 days more; a failed fetch asks no more.
        cache.older(&key, 1);
        assert_eq!(
            cache.reach[&key],
            20_000 * quantika_core::time::DAY - 600 * Interval::D1.nanos()
        );
        cache.on_bars(key.clone(), Err("no more".into()));
        assert!(!cache.reach.contains_key(&key));
        let offline = cache.offline([key.clone(), ("QQQ".into(), Interval::D1)]);
        assert_eq!(offline.as_deref(), Some("offline, bars to 2024-10-04"));
        std::fs::remove_dir_all(&home).unwrap();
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
        cache.on_bars(key.clone(), Ok((vec![Bar::default()], 2)));
        assert_eq!(cache.error(&key), None);
        assert!(!cache.tend(key.clone(), &catalog, &tx), "they're fresh");
        cache.refresh(&key);
        assert!(cache.get(&key).unwrap().at.is_none(), "due again");
        std::fs::remove_dir_all(&home).unwrap();
    }
}
