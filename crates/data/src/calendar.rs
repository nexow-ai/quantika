//! This week's economic calendar, ForexFactory's: each release and its forecast. Kept on disk
//! for an hour, as it turns away those that ask more often.

use std::path::Path;
use std::time::{Duration, SystemTime};

use quantika_core::Ts;
use quantika_core::time::parse_rfc3339;
use serde_json::Value;

use crate::rows;

/// How much a release moves markets, as ForexFactory rates it, or a holiday.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Impact {
    Holiday,
    Low,
    Medium,
    High,
}

impl Impact {
    pub fn name(self) -> &'static str {
        match self {
            Impact::Holiday => "holiday",
            Impact::Low => "low",
            Impact::Medium => "medium",
            Impact::High => "high",
        }
    }

    /// One of [`Impact::name`]'s.
    pub fn parse(text: &str) -> Option<Impact> {
        [Impact::Holiday, Impact::Low, Impact::Medium, Impact::High]
            .into_iter()
            .find(|impact| impact.name().eq_ignore_ascii_case(text))
    }
}

/// A release, or a holiday.
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub at: Ts,
    /// The library's region of its currency: `US` for USD, `EU` for EUR.
    pub region: &'static str,
    pub currency: String,
    pub title: String,
    pub impact: Impact,
    /// What's expected, and what it was last time, as written: `0.3%`, `215K`.
    pub forecast: String,
    pub previous: String,
}

/// A currency's country, or the euro area's; the world's for one not here.
fn region(currency: &str) -> &'static str {
    match currency {
        "USD" => "US",
        "EUR" => "EU",
        "GBP" => "GB",
        "JPY" => "JP",
        "CNY" => "CN",
        "AUD" => "AU",
        "NZD" => "NZ",
        "CAD" => "CA",
        "CHF" => "CH",
        _ => "world",
    }
}

/// This week's events, the soonest first: from ForexFactory if the copy on disk is an hour old,
/// or from that copy if it can't be had.
pub fn week() -> Result<Vec<Event>, String> {
    let path = crate::shared_home().join("calendar.json");
    let url = "https://nfs.faireconomy.media/ff_calendar_thisweek.json";
    let text = cached(&path, Duration::from_secs(3600), || {
        crate::text(&[url], "ForexFactory")
    })?;
    let json: Value = serde_json::from_str(&text).map_err(|_| {
        format!(
            "ForexFactory's calendar isn't JSON; {} has it",
            path.display()
        )
    })?;
    Ok(events(&json))
}

/// The text at `path`, if it's younger than `fresh`; else `fetch`'s, kept there. If `fetch`
/// fails, an older copy will do.
fn cached(
    path: &Path,
    fresh: Duration,
    fetch: impl FnOnce() -> Result<String, String>,
) -> Result<String, String> {
    let age = std::fs::metadata(path)
        .and_then(|meta| meta.modified())
        .map(|at| SystemTime::now().duration_since(at).unwrap_or_default());
    let kept = || std::fs::read_to_string(path).ok();
    if age.as_ref().is_ok_and(|age| *age < fresh)
        && let Some(text) = kept()
    {
        return Ok(text);
    }
    match fetch() {
        Ok(text) => {
            // Kept for next time, if it can be: if not, it's asked for again.
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir).and_then(|()| std::fs::write(path, &text));
            }
            Ok(text)
        }
        Err(err) => kept().ok_or(err),
    }
}

fn events(json: &Value) -> Vec<Event> {
    let text = |row: &Value, key: &str| row[key].as_str().unwrap_or("").trim().to_owned();
    let mut all: Vec<Event> = (rows(json).iter())
        .filter_map(|row| {
            let currency = text(row, "country");
            Some(Event {
                at: parse_rfc3339(row["date"].as_str()?)?,
                region: region(&currency),
                currency,
                title: text(row, "title"),
                impact: Impact::parse(row["impact"].as_str()?)?,
                forecast: text(row, "forecast"),
                previous: text(row, "previous"),
            })
        })
        .collect();
    all.sort_by_key(|event| event.at);
    all
}

#[cfg(test)]
mod tests {
    use quantika_core::time::fmt_ts;
    use serde_json::json;

    use super::*;

    #[test]
    fn events_are_the_soonest_first_by_their_currency_s_region() {
        let json = json!([
            {"title": "CPI m/m", "country": "USD", "date": "2026-12-23T08:30:00-05:00",
                "impact": "High", "forecast": "0.3%", "previous": "0.2%"},
            {"title": "Bank Holiday", "country": "NZD", "date": "2026-12-22T19:00:00-05:00",
                "impact": "Holiday", "forecast": "", "previous": ""},
            {"title": "Odd", "country": "XAU", "date": "2026-12-24T00:00:00Z", "impact": "Low"},
            {"title": "No impact", "country": "EUR", "date": "2026-12-24T00:00:00Z"},
            {"title": "No date", "country": "EUR", "impact": "High"}
        ]);
        let got = events(&json);
        let seen: Vec<_> = got
            .iter()
            .map(|e| (fmt_ts(e.at), e.region, e.impact))
            .collect();
        assert_eq!(
            seen,
            [
                ("2026-12-23 00:00".into(), "NZ", Impact::Holiday),
                ("2026-12-23 13:30".into(), "US", Impact::High),
                ("2026-12-24 00:00".into(), "world", Impact::Low)
            ]
        );
        assert_eq!(
            (got[1].forecast.as_str(), got[1].previous.as_str()),
            ("0.3%", "0.2%")
        );
        assert_eq!(Impact::parse("MEDIUM"), Some(Impact::Medium));
    }

    #[test]
    fn a_fresh_copy_is_used_and_a_stale_one_when_nothing_else_is() {
        let dir = std::env::temp_dir().join(format!("quantika-calendar-{}", std::process::id()));
        let path = dir.join("calendar.json");
        let _ = std::fs::remove_dir_all(&dir);
        let hour = Duration::from_secs(3600);
        let failed = || Err("offline".to_owned());
        assert_eq!(cached(&path, hour, failed), Err("offline".into()));
        assert_eq!(cached(&path, hour, || Ok("one".into())), Ok("one".into()));
        assert_eq!(cached(&path, hour, || Ok("two".into())), Ok("one".into()));
        assert_eq!(
            cached(&path, Duration::ZERO, || Ok("two".into())),
            Ok("two".into())
        );
        assert_eq!(cached(&path, Duration::ZERO, failed), Ok("two".into()));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
