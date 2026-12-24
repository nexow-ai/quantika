//! This week's economic calendar, ForexFactory's: each release and its forecast. Kept on disk
//! for an hour, as it turns away those that ask more often.

use std::time::Duration;

use quantika_core::Ts;
use quantika_core::time::parse_rfc3339;
use serde_json::Value;

use crate::{cached, rows};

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
    let readable = |text: &str| match serde_json::from_str::<Value>(text) {
        Ok(_) => Ok(()),
        Err(_) => Err("ForexFactory's calendar isn't JSON".to_owned()),
    };
    let fetch = || crate::text(&[url], "ForexFactory");
    let text = cached(&path, Duration::from_secs(3600), fetch, readable)?;
    Ok(events(&serde_json::from_str(&text).unwrap_or_default()))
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
}
