//! Quantika's data: bar storage, the catalog, and the connectors that bring data in.

pub mod alpaca;
pub mod binance;
pub mod binance_options;
pub mod book;
pub mod calendar;
pub mod catalog;
pub mod curves;
pub mod deribit;
pub mod dex;
pub mod economy;
pub mod geo;
pub mod hyperliquid;
pub mod ibkr;
pub mod library;
pub mod live;
pub mod news;
pub mod oanda;
pub mod odds;
pub mod options;
pub mod os;
pub mod perps;
pub mod store;
pub mod ticks;
pub mod tiles;
pub mod ws;
pub mod yahoo;

use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;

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
    /// How many decimals show its price: [`decimals`].
    pub fn decimals(&self) -> usize {
        decimals(self.price)
    }
}

/// How many decimals show `price`: two of a high one, four digits of a low one.
pub fn decimals(price: f64) -> usize {
    match price.abs() {
        high if high >= 1000.0 => 2,
        unit if unit >= 1.0 => 4,
        0.0 => 2,
        // At -3 for thousandths: 0.001846.
        low if low.is_finite() => (3.0 - low.log10().floor()).min(12.0) as usize,
        _ => 2,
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
    let out = curl_out(&[&["--compressed"], args].concat())?;
    serde_json::from_slice(&out).map_err(|_| {
        let body = String::from_utf8_lossy(&out);
        format!(
            "{from} answered: {}",
            body.chars().take(120).collect::<String>().trim()
        )
    })
}

/// What curl writes for `args`, run as every request here is.
fn curl_out(args: &[&str]) -> std::result::Result<Vec<u8>, String> {
    // Yahoo answers 429 to curl's own user agent, and now and then 500 to a request that works
    // a second later: curl tries twice more. No -f, so JSON errors come through.
    let out = Command::new("curl")
        .args(["-sS", "-m", "30", "--retry", "2", "-A", "Mozilla/5.0"])
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|err| format!("couldn't run curl: {err}"))?;
    match out.status.success() {
        true => Ok(out.stdout),
        // Its last try's.
        false => Err((String::from_utf8_lossy(&out.stderr).lines().rev())
            .find(|line| !line.trim().is_empty())
            .unwrap_or("curl failed")
            .trim()
            .to_owned()),
    }
}

/// How much `to` is up from `from`, in percent of how far `from` is from zero: what's below
/// zero rises as it nears it. 0 from 0.
fn percent(from: f64, to: f64) -> f64 {
    let change = (to - from) / from.abs() * 100.0;
    if change.is_finite() { change } else { 0.0 }
}

/// A user agent for those that turn away a browser's that has none of their cookies: the RBA's
/// and the IMF's. Put before a URL, it takes the place of the usual one.
const PLAIN: [&str; 2] = ["-A", "curl/8"];

/// The text of the URL `args` end with, after any redirects: an error for any answer but 200.
fn text(args: &[&str], from: &str) -> std::result::Result<String, String> {
    let out = curl_out(&[&["-fL", "--compressed"], args].concat())
        .map_err(|err| format!("{from}: {err}"))?;
    Ok(String::from_utf8_lossy(&out).into_owned())
}

/// The text at `path`, if it's younger than `fresh`; else `fetch`'s, kept there. If `fetch`
/// fails, an older copy will do. Only what `readable` takes is kept, so an error page a source
/// sends now and then never takes the place of the last good copy.
pub(crate) fn cached(
    path: &Path,
    fresh: std::time::Duration,
    fetch: impl FnOnce() -> std::result::Result<String, String>,
    readable: impl Fn(&str) -> std::result::Result<(), String>,
) -> std::result::Result<String, String> {
    let age = std::fs::metadata(path)
        .and_then(|meta| meta.modified())
        .map(|at| {
            std::time::SystemTime::now()
                .duration_since(at)
                .unwrap_or_default()
        });
    let kept = || (std::fs::read_to_string(path).ok()).filter(|text| readable(text).is_ok());
    if age.as_ref().is_ok_and(|age| *age < fresh)
        && let Some(text) = kept()
    {
        return Ok(text);
    }
    let fetched = fetch().and_then(|text| readable(&text).map(|()| text));
    match fetched {
        Ok(text) => {
            // Kept for next time, if it can be: if not, it's asked for again. Written whole
            // beside it, then put in its place, so a reader never finds half of it.
            if let (Some(dir), Some(name)) = (path.parent(), path.file_name()) {
                // Its own: another thread may be keeping the same.
                static NEXT: std::sync::atomic::AtomicUsize =
                    std::sync::atomic::AtomicUsize::new(0);
                let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let part = dir.join(format!(
                    ".{}.{}-{n}.part",
                    name.display(),
                    std::process::id()
                ));
                let kept = std::fs::create_dir_all(dir)
                    .and_then(|()| std::fs::write(&part, &text))
                    .and_then(|()| std::fs::rename(&part, path));
                if kept.is_err() {
                    let _ = std::fs::remove_file(&part);
                }
            }
            Ok(text)
        }
        Err(err) => kept().ok_or(err),
    }
}

/// `text`'s rows of fields, split at `sep`: a quoted field may hold it, a line break, or `""` for
/// a quote.
fn csv(text: &str, sep: char) -> Vec<Vec<String>> {
    let (mut rows, mut row, mut field) = (Vec::new(), Vec::new(), String::new());
    let mut quoted = false;
    let mut chars = text.trim_start_matches('\u{feff}').chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                field.push('"');
                chars.next();
            }
            '"' => quoted = !quoted,
            '\r' if !quoted => {}
            '\n' if !quoted => {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
            }
            c if c == sep && !quoted => row.push(std::mem::take(&mut field)),
            c => field.push(c),
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    rows
}

/// The observations of a table of SDMX's, a row each, as central banks and the BIS and the OECD
/// give them: its `key` column's, when its period starts, and its value. Those with none are left
/// out.
fn observations<'a>(table: &'a [Vec<String>], key: &str) -> Vec<(&'a str, Ts, f64)> {
    let Some((header, rows)) = table.split_first() else {
        return Vec::new();
    };
    let column = |name: &str| header.iter().position(|field| field == name);
    let (Some(k), Some(t), Some(v)) = (column(key), column("TIME_PERIOD"), column("OBS_VALUE"))
    else {
        return Vec::new();
    };
    (rows.iter())
        .filter_map(|row| {
            let value: f64 = row.get(v)?.parse().ok()?;
            let when = period(row.get(t)?)?;
            value
                .is_finite()
                .then_some((row.get(k)?.as_str(), when, value))
        })
        .collect()
}

/// When the day or the period that `text` names starts, as the sources write them: `2026-12-22`,
/// `2026/12/2`, `12/22/2026`, `22 Dec 2026`, `22-Dec-2026`, `2026-12-22 00:00:00`, or a month
/// `2026-12`, a quarter `2026-Q4` or a year `2026`.
fn period(text: &str) -> Option<Ts> {
    let text = text.trim();
    let text = match text.split_once(' ') {
        Some((day, _)) if day.len() == 10 => day,
        _ => text,
    };
    let number = |text: &str| text.parse::<u32>().ok();
    let parts: Vec<&str> = text.split(['-', '/', ' ']).collect();
    let (year, month, day) = match parts[..] {
        [year] => (number(year)?, 1, 1),
        [year, quarter] if quarter.starts_with('Q') => (
            number(year)?,
            number(&quarter[1..])?.checked_sub(1)? * 3 + 1,
            1,
        ),
        [year, month] => (number(year)?, number(month)?, 1),
        [year, month, day] if year.len() == 4 => (number(year)?, number(month)?, number(day)?),
        [first, second, year] if year.len() == 4 => match number(second) {
            Some(day) => (number(year)?, number(first)?, day),
            None => (number(year)?, month_named(second)?, number(first)?),
        },
        _ => return None,
    };
    // A number that isn't a year, and one that would be out of a Ts's range.
    if !(1900..=2200).contains(&year) {
        return None;
    }
    quantika_core::time::parse_date(&format!("{year:04}-{month:02}-{day:02}"))
}

/// The month a name starts with, in any case: 12 for `Dec` or `DECEMBER`.
fn month_named(name: &str) -> Option<u32> {
    const MONTHS: [&str; 12] = [
        "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
    ];
    let start = name.get(..3)?.to_lowercase();
    MONTHS
        .iter()
        .position(|month| *month == start)
        .map(|at| at as u32 + 1)
}

/// `text` as a URL takes it: `^GSPC`, `GC=F` and `M&M.NS` have characters that mean something
/// there.
fn escape(text: &str) -> String {
    (text.bytes())
        .map(|byte| match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'.' | b'-' | b'_' => {
                char::from(byte).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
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

/// Asks `ask` for the bars of each of `symbols` that opened since its next one, at once and then
/// each of `after` past the start of every `period`, and sends those that closed, `step` long,
/// until nobody listens.
pub fn poll_bars(
    symbols: &[(String, InstrumentId)],
    mut next: Vec<Ts>,
    (step, period, after): (Ts, Ts, [Ts; 2]),
    events: &Sender<Event>,
    ask: impl Fn(&str, Ts) -> std::result::Result<Vec<Bar>, String>,
) {
    loop {
        let mut found = Vec::new();
        for (k, (symbol, id)) in symbols.iter().enumerate() {
            match ask(symbol, next[k]) {
                Ok(bars) => found.extend(bars.into_iter().map(|bar| (k, *id, bar))),
                Err(err) => note(format!("{symbol}'s bars: {err}")),
            }
        }
        let caught = caught_up(found, &mut next, step);
        if !caught.into_iter().all(|event| events.send(event).is_ok()) {
            return; // Nobody is listening any more.
        }
        let wait = next_poll(now(), period, after) - now();
        thread::sleep(Duration::from_nanos(wait.max(0) as u64));
    }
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

/// `text` as a quoted value in a curl config, a line break included: one left raw would end
/// the line, and what follows it would be read as another option.
pub fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '\\' => out += "\\\\",
            '"' => out += "\\\"",
            '\n' => out += "\\n",
            '\r' => out += "\\r",
            '\t' => out += "\\t",
            c => out.push(c),
        }
    }
    out + "\""
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fresh_copy_is_used_and_a_stale_one_when_nothing_else_is() {
        let dir = std::env::temp_dir().join(format!("quantika-cached-{}", std::process::id()));
        let path = dir.join("calendar.json");
        let _ = std::fs::remove_dir_all(&dir);
        let hour = std::time::Duration::from_secs(3600);
        let failed = || Err("offline".to_owned());
        let any = |_: &str| Ok(());
        assert_eq!(cached(&path, hour, failed, any), Err("offline".into()));
        assert_eq!(
            cached(&path, hour, || Ok("one".into()), any),
            Ok("one".into())
        );
        assert_eq!(
            cached(&path, hour, || Ok("two".into()), any),
            Ok("one".into())
        );
        assert_eq!(
            cached(&path, std::time::Duration::ZERO, || Ok("two".into()), any),
            Ok("two".into())
        );
        assert_eq!(
            cached(&path, std::time::Duration::ZERO, failed, any),
            Ok("two".into())
        );
        // An error page in place of the answer: never kept, and the last good copy serves.
        let words = |text: &str| match text.chars().all(char::is_alphabetic) {
            true => Ok(()),
            false => Err("not words".to_owned()),
        };
        let page = || Ok("<html>503</html>".to_owned());
        assert_eq!(
            cached(&path, std::time::Duration::ZERO, page, words),
            Ok("two".into())
        );
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "two");
        std::fs::write(&path, "<html>").unwrap();
        assert_eq!(cached(&path, hour, page, words), Err("not words".into()));
        let names: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .map(|f| f.file_name())
            .collect();
        assert_eq!(names.len(), 1, "no part file left: {names:?}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
    #[test]
    fn every_source_s_dates_are_read() {
        use quantika_core::time::parse_date;
        let day = |text: &str| parse_date(text).unwrap();
        let dates = [
            "2026-12-22",
            "2026/12/22",
            "12/22/2026",
            "22 Dec 2026",
            "22-DEC-2026",
            "2026-12-22 00:00:00",
        ];
        assert!(
            dates
                .iter()
                .all(|text| period(text) == Some(day("2026-12-22")))
        );
        assert_eq!(period("2026-12"), Some(day("2026-12-01")));
        assert_eq!(period("2026-Q4"), Some(day("2026-10-01")));
        assert_eq!(period("2026"), Some(day("2026-01-01")));
        for not in [
            "Date",
            "3.28",
            "1",
            "",
            "2026-Q0",
            "31/12/2026",
            "Interest Rate (2026)",
        ] {
            assert_eq!(period(not), None, "{not}");
        }
    }

    #[test]
    fn a_change_is_up_or_down_whichever_side_of_zero() {
        assert_eq!(
            [percent(4.0, 5.0), percent(-4.0, -3.0), percent(-4.0, -5.0)],
            [25.0, 25.0, -25.0]
        );
        assert_eq!(percent(0.0, 1.0), 0.0);
    }

    #[test]
    fn a_curl_config_value_stays_on_its_line() {
        // A key or a body with a line break would otherwise add an option of its own.
        let value = quoted("k\"e\\y\noutput = \"/tmp/x\"\r\tend");
        assert_eq!(value, r#""k\"e\\y\noutput = \"/tmp/x\"\r\tend""#);
        assert!(!value.contains(['\n', '\r']));
    }

    #[test]
    fn csv_fields_may_be_quoted() {
        let text = "\u{feff}A,\"B, b\",C\r\n1,\"say \"\"hi\"\"\",\n2;x";
        let rows = csv(text, ',');
        assert_eq!(rows[0], ["A", "B, b", "C"]);
        assert_eq!(rows[1], ["1", "say \"hi\"", ""]);
        assert_eq!(rows[2], ["2;x"]);
        assert_eq!(csv("2;x", ';'), [["2", "x"]]);
    }

    #[test]
    fn observations_are_read_by_their_columns_names() {
        let table = csv(
            "KEY,TIME_PERIOD,OBS_VALUE\nUS,2026-10,3.5\nUS,2026-11,NaN\nGB,2026-Q3,\nJP,2026,1\n",
            ',',
        );
        let got: Vec<_> = (observations(&table, "KEY").into_iter())
            .map(|(key, at, value)| (key, quantika_core::time::fmt_date(at), value))
            .collect();
        assert_eq!(
            got,
            [
                ("US", "2026-10-01".into(), 3.5),
                ("JP", "2026-01-01".into(), 1.0)
            ]
        );
        assert!(observations(&table, "REF_AREA").is_empty());
    }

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
