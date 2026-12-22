//! Quantika's data: bar storage, the catalog, and the connectors that bring data in.

pub mod alpaca;
pub mod binance;
pub mod binance_options;
pub mod catalog;
pub mod deribit;
pub mod dex;
pub mod hyperliquid;
pub mod ibkr;
pub mod library;
pub mod oanda;
pub mod options;
pub mod store;
pub mod ticks;
pub mod ws;
pub mod yahoo;

use std::process::{Command, Stdio};
use std::sync::OnceLock;

use quantika_core::time::now;
use quantika_core::{Bar, Event, Instrument, InstrumentId, Interval, Ts, resample};
use serde_json::Value;

pub use catalog::{
    Alert, Catalog, FillRow, NewRun, PROJECT_HOME, Result, RunInfo, SeriesInfo, Watch, adopt,
    default_home, project_home, shared_home,
};
pub use store::Series;

type Notes = Box<dyn Fn(String) + Send + Sync>;
static NOTES: OnceLock<Notes> = OnceLock::new();

/// Says what a connector's thread ran into, like a dropped connection: on stderr, unless
/// [`send_notes`] has pointed notes elsewhere.
pub fn note(text: String) {
    match NOTES.get() {
        Some(send) => send(text),
        None => eprintln!("{text}"),
    }
}

/// Sends notes to `to` from now on, as a full-screen app must. The first call wins.
pub fn send_notes(to: impl Fn(String) + Send + Sync + 'static) {
    let _ = NOTES.set(Box::new(to));
}

/// An instrument as its source describes it, and its finished bars.
#[derive(Debug)]
pub struct History {
    pub instrument: Instrument,
    pub bars: Vec<Bar>,
}

/// `interval`'s finished bars from `from`, where a source has none that long: put together from
/// the shorter ones `history` gets it from a time on.
fn made_of(
    interval: Interval,
    from: Ts,
    history: impl FnOnce(Ts) -> std::result::Result<History, String>,
) -> std::result::Result<History, String> {
    let span = interval.nanos();
    // From before the first one starts, or it'd be missing its first bars.
    let mut made = history(from.max(span) - span)?;
    made.bars = resample(&made.bars, span);
    let now = now();
    (made.bars).retain(|bar| bar.ts >= from && bar.ts + span <= now);
    Ok(made)
}

/// A market's last 24 hours, as its venue sums up all it has in one answer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ticker {
    /// With the venue's prefix, as the commands take it.
    pub symbol: String,
    pub price: f64,
    /// In percent.
    pub change: f64,
    /// What changed hands, in dollars, or in a coin worth one.
    pub turnover: f64,
    /// What a perpetual's longs pay its shorts at the rate now, in percent a year.
    pub funding: Option<f64>,
    /// What's open, in the same.
    pub open_interest: Option<f64>,
    /// What it's called, where its symbol doesn't say: a DEX's pool.
    pub name: String,
}

impl Ticker {
    /// How many decimals show its price: two of a high one, four digits of a low one.
    pub fn decimals(&self) -> usize {
        match self.price.abs() {
            high if high >= 1000.0 => 2,
            unit if unit >= 1.0 => 4,
            0.0 => 2,
            // At -3 for thousandths: 0.001846.
            low => (3.0 - low.log10().floor()).min(12.0) as usize,
        }
    }
}

/// A funding rate paid every so many `hours`, a fraction, as percent a year.
fn yearly(rate: f64, hours: f64) -> f64 {
    rate * 100.0 * 365.0 * 24.0 / hours
}

/// `json`'s rows, or none if it isn't a list.
fn rows(json: &Value) -> &[Value] {
    json.as_array().map_or(&[], Vec::as_slice)
}

/// `url`'s JSON, fetched with curl, as kalipso does, so plain requests need no TLS stack here.
fn get(url: &str, from: &str) -> std::result::Result<Value, String> {
    curl(&[url], from)
}

/// The JSON `url` answers to `body`, posted as JSON.
fn post(url: &str, body: &str, from: &str) -> std::result::Result<Value, String> {
    let json = "Content-Type: application/json";
    curl(&["-H", json, "--data-binary", body, url], from)
}

fn curl(args: &[&str], from: &str) -> std::result::Result<Value, String> {
    // Yahoo answers 429 to curl's own user agent, and now and then 500 to a request that works
    // a second later: curl tries twice more. No -f, so JSON errors come through.
    let out = Command::new("curl")
        .args(["-sS", "-m", "30", "--retry", "2", "-A", "Mozilla/5.0"])
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|err| format!("couldn't run curl: {err}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_owned());
    }
    serde_json::from_slice(&out.stdout).map_err(|_| {
        let body = String::from_utf8_lossy(&out.stdout);
        format!(
            "{from} answered: {}",
            body.chars().take(120).collect::<String>().trim()
        )
    })
}

/// `url`'s body, or None if it answers 404, fetched with curl. Busy answers are tried again:
/// Dukascopy's 503s when asked too fast, among them.
fn download(url: &str) -> std::result::Result<Option<Vec<u8>>, String> {
    // -f: an error's body is never written, so what curl writes is the file, then the code.
    let out = Command::new("curl")
        .args(["-fsS", "-m", "600", "--retry", "4", "-A", "Mozilla/5.0"])
        .args(["-w", "%{http_code}", url])
        .stdin(Stdio::null())
        .output()
        .map_err(|err| format!("couldn't run curl: {err}"))?;
    let mut body = out.stdout;
    let code = body.split_off(body.len().saturating_sub(3));
    match (out.status.code(), &code[..]) {
        (Some(0), b"200") => Ok(Some(body)),
        (Some(22), b"404") => Ok(None),
        (Some(22), code) => Err(format!("{url} answered {}", String::from_utf8_lossy(code))),
        _ => Err(String::from_utf8_lossy(&out.stderr).trim().to_owned()),
    }
}

/// The first file in `zip`, deflated, as Binance's archives hold one.
fn unzip(zip: &[u8]) -> std::result::Result<Vec<u8>, String> {
    let at = |i: usize| {
        zip.get(i..i + 2)
            .map_or(0, |b| u16::from_le_bytes([b[0], b[1]]))
    };
    if !zip.starts_with(b"PK\x03\x04") || at(8) != 8 {
        return Err("not a zip of a deflated file".into());
    }
    let data = (zip.get(30 + usize::from(at(26)) + usize::from(at(28))..)).ok_or("a cut zip")?;
    // Its sizes needn't be read: inflating stops where the file ends. Up to 4 GiB, many times
    // a busy day's trades, so a bad file can't take all the memory.
    miniz_oxide::inflate::decompress_to_vec_with_limit(data, u32::MAX as usize)
        .map_err(|err| format!("a zip that doesn't inflate: {:?}", err.status))
}

/// The events for bars `found` from REST by a live feed, each with its symbol's index, in
/// time order, less any already had, with each symbol's next bar moved past them.
pub(crate) fn caught_up(
    mut found: Vec<(usize, InstrumentId, Bar)>,
    next: &mut [Ts],
    step: Ts,
) -> Vec<Event> {
    found.sort_by_key(|(_, _, bar)| bar.ts);
    (found.into_iter())
        .filter_map(|(k, id, bar)| {
            if bar.ts < next[k] {
                return None;
            }
            next[k] = bar.ts + step;
            Some(Event::Bar {
                id,
                ts: bar.ts + step,
                bar,
            })
        })
        .collect()
}

/// When a feed that polls for bars asks next, after `now`: each of `after` past the start of
/// the `period` it's in, or the first of them past the next one's. The later one is for bars
/// that came late.
pub(crate) fn next_poll(now: Ts, period: Ts, after: [Ts; 2]) -> Ts {
    let start = now.div_euclid(period) * period;
    [
        start + after[0],
        start + after[1],
        start + period + after[0],
    ]
    .into_iter()
    .find(|&at| at > now)
    .unwrap_or(start + period + after[0])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_price_shows_digits_that_say_something() {
        let decimals = |price| {
            Ticker {
                price,
                ..Ticker::default()
            }
            .decimals()
        };
        let prices = [48_925.5, 61.8, 0.5, 0.001_845_9, 0.000_001_234, 0.0];
        assert_eq!(prices.map(decimals), [2, 4, 4, 6, 9, 2]);
    }

    #[test]
    fn bars_made_of_shorter_ones_are_whole() {
        use quantika_core::time::{DAY, parse_date};
        use quantika_core::{AssetClass, Price, Qty};
        let from = parse_date("2026-12-09").unwrap(); // A Wednesday.
        let days = |since: Ts| {
            let mut days = Vec::new();
            let mut day = since;
            while day < now() {
                days.push(Bar {
                    ts: day,
                    volume: Qty::from_f64(1.0),
                    ..Bar::default()
                });
                day += DAY;
            }
            let instrument = Instrument {
                id: InstrumentId(0),
                symbol: "X".into(),
                venue: "x".into(),
                asset_class: AssetClass::Other,
                currency: "USD".into(),
                tick: Price::from_f64(0.01),
                lot: Qty::from_f64(1.0),
                multiplier: 1,
                name: "X".into(),
            };
            let bars = days;
            Ok(History { instrument, bars })
        };
        let weeks = made_of(Interval::W1, from, days).unwrap().bars;
        assert_eq!(weeks[0].ts, parse_date("2026-12-14").unwrap());
        assert!(weeks.iter().all(|week| week.volume == Qty::from_f64(7.0)));
        assert!(weeks.last().unwrap().ts + 7 * DAY <= now(), "not this week");
    }

    #[test]
    fn polls_follow_each_period_twice() {
        use quantika_core::time::{HOUR, MINUTE, SECOND, parse_date};
        let (settle, late) = (2 * SECOND, 15 * SECOND);
        let hour = parse_date("2026-12-15").unwrap() + 14 * HOUR;
        assert_eq!(next_poll(hour, MINUTE, [settle, late]), hour + settle);
        assert_eq!(
            next_poll(hour + settle, MINUTE, [settle, late]),
            hour + late
        );
        assert_eq!(
            next_poll(hour + late, MINUTE, [settle, late]),
            hour + MINUTE + settle
        );
        assert_eq!(
            next_poll(hour + 30 * SECOND, MINUTE, [settle, late]),
            hour + MINUTE + settle
        );
        assert_eq!(
            next_poll(hour + 5 * SECOND, HOUR, [settle, late]),
            hour + late
        );
        assert_eq!(
            next_poll(hour + 10 * MINUTE, HOUR, [settle, late]),
            hour + HOUR + settle
        );
    }

    /// Nanoseconds in a millisecond.
    const MS: Ts = 1_000_000;

    #[test]
    fn missed_bars_go_out_in_time_order_once() {
        let (a, b) = (InstrumentId(0), InstrumentId(5));
        let bar = |minute: i64| Bar {
            ts: minute * 60_000 * MS,
            ..Bar::default()
        };
        // A had bars to minute 9, B to minute 10, when the stream dropped at minute 12.
        let mut next = [bar(10).ts, bar(11).ts];
        let found = vec![
            (0, a, bar(10)),
            (0, a, bar(11)),
            (1, b, bar(10)), // Had already.
            (1, b, bar(11)),
        ];
        let sent: Vec<_> = caught_up(found, &mut next, 60_000 * MS)
            .into_iter()
            .map(|event| match event {
                Event::Bar { id, ts, bar } => (id, bar.ts / (60_000 * MS), ts - bar.ts),
                other => panic!("{other:?}"),
            })
            .collect();
        let minute = 60_000 * MS;
        assert_eq!(sent, [(a, 10, minute), (a, 11, minute), (b, 11, minute)]);
        assert_eq!(next, [bar(12).ts, bar(12).ts]);
    }
}
