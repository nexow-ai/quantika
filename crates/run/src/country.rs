//! `quantika-cli country CODE`: all that's known of a country on one page, for people, agents and
//! the app's Country pane. Each part is asked for on its own, so one source failing, or slow,
//! takes no other with it.

use std::thread;

use quantika_core::time::{DAY, fmt_date, fmt_ts, now};
use quantika_data::calendar;
use quantika_data::curves;
use quantika_data::economy::{self, INDICATORS};
use quantika_data::geo::{self, Layer};
use quantika_data::library::{self, Category};
use quantika_data::news::{self, About};
use quantika_data::yahoo;
use serde_json::{Value, json};

use crate::{json_or_text, say};

pub const USAGE: &str = "country CODE [--json]
         All that's known of a country, each part asked on its own: its travel warning, the
         deaths of the last 90 days, its stock market and currency today, its central bank's
         rate, inflation and other figures, its government bond yields, this week's releases,
         Kalshi's odds of what's asked of it, its headlines and what it ships, grows or digs.
         CODE is ISO's two letters, UA or JP, or EU for the euro area.";

/// A part of a country's page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Warning,
    Deaths,
    Markets,
    Figures,
    Yields,
    Releases,
    Odds,
    Headlines,
    Trade,
}

impl Part {
    /// In a page's order.
    pub const ALL: [Part; 9] = [
        Part::Warning,
        Part::Deaths,
        Part::Markets,
        Part::Figures,
        Part::Yields,
        Part::Releases,
        Part::Odds,
        Part::Headlines,
        Part::Trade,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Part::Warning => "warning",
            Part::Deaths => "deaths",
            Part::Markets => "markets",
            Part::Figures => "figures",
            Part::Yields => "yields",
            Part::Releases => "releases",
            Part::Odds => "odds",
            Part::Headlines => "headlines",
            Part::Trade => "trade",
        }
    }

    pub fn named(key: &str) -> Option<Part> {
        Part::ALL.into_iter().find(|part| part.key() == key)
    }

    pub fn title(self) -> &'static str {
        match self {
            Part::Warning => "Travel warning, the US State Department's",
            Part::Deaths => "Deaths of the last 90 days, UCDP's",
            Part::Markets => "Its markets today",
            Part::Figures => "Its figures, the BIS's, the OECD's and the IMF's",
            Part::Yields => "Government bond yields",
            Part::Releases => "This week's releases, ForexFactory's",
            Part::Odds => "Odds of what's asked of it, Kalshi's",
            Part::Headlines => "Headlines, Google News's",
            Part::Trade => "What it ships, grows or digs",
        }
    }

    /// What it says where it has nothing.
    pub fn none(self) -> &'static str {
        match self {
            Part::Warning => "No travel warning.",
            Part::Deaths => "None counted.",
            Part::Markets => "The library has no stock market or currency of it.",
            Part::Figures => "The BIS, the OECD and the IMF have none of its figures.",
            Part::Yields => {
                "Curves are the US's, the euro area's, GB's, DE's, JP's, CN's, CA's, AU's and NO's: \
                 its 10-year yield, if the OECD has it, is in its figures."
            }
            Part::Releases => {
                "None this week: ForexFactory's are the US's, the euro area's, GB's, JP's, CN's, \
                 AU's, NZ's, CA's and CH's."
            }
            Part::Odds => "None of the questions on Kalshi's map names it.",
            Part::Headlines => "No headlines now.",
            Part::Trade => "Nothing beyond its stock market and currency.",
        }
    }
}

/// The countries a page can be of, by code: the library's, the most important first, then the
/// world's others by name.
pub fn codes() -> Vec<&'static str> {
    let mut codes: Vec<&'static str> = library::countries().collect();
    let mut others: Vec<&geo::Country> = (geo::countries().iter())
        .filter(|country| !country.code.is_empty() && !codes.contains(&country.code))
        .collect();
    others.sort_by_key(|country| country.name);
    codes.extend(others.into_iter().map(|country| country.code));
    codes
}

/// A country's flag and name, the library's or else Natural Earth's: none for a code it isn't.
pub fn name(code: &str) -> Option<String> {
    if library::countries().any(|known| known == code) {
        let (flag, name) = library::region(code);
        return Some(format!("{flag} {name}"));
    }
    let country = geo::country(code)?;
    Some(format!("{} {}", library::flag(code), country.name))
}

/// A part of `code`'s page: its rows, each with `text` to show, `symbol` where something charts
/// it and `link` where it's from, and what it's of as values of their own.
pub fn part(code: &str, part: Part) -> Result<Vec<Value>, String> {
    match part {
        Part::Warning => placed(Layer::Warnings, code),
        Part::Deaths => placed(Layer::War, code),
        Part::Odds => placed(Layer::Odds, code),
        Part::Markets => markets(code),
        Part::Figures => figures(code),
        Part::Yields => yields(code),
        Part::Releases => releases(code),
        Part::Headlines => headlines(code),
        Part::Trade => Ok(geo::trade(code)
            .flat_map(|(why, symbols)| {
                (symbols.iter()).map(move |symbol| {
                    json!({"text": format!("{symbol:<8} {why}"), "symbol": symbol, "why": why})
                })
            })
            .collect()),
    }
}

/// Every part of `code`'s page, all asked for at once.
pub fn page(code: &str) -> Vec<(Part, Result<Vec<Value>, String>)> {
    thread::scope(|scope| {
        let asking: Vec<_> = (Part::ALL.iter())
            .map(|&each| (each, scope.spawn(move || part(code, each))))
            .collect();
        (asking.into_iter())
            .map(|(each, asked)| {
                let rows = asked.join().unwrap_or_else(|_| Err("it failed".into()));
                (each, rows)
            })
            .collect()
    })
}

/// The events of `layer` in the country, the most serious first.
fn placed(layer: Layer, code: &str) -> Result<Vec<Value>, String> {
    let events = geo::events(layer)?
        .into_iter()
        .filter(|e| e.country == code);
    Ok(events
        .map(|event| {
            let mut row = json!({"text": event.title, "date": fmt_date(event.at),
                "link": event.link});
            if !event.symbol.is_empty() {
                row["symbol"] = json!(event.symbol);
            }
            row
        })
        .collect())
}

/// Its stock market and its currency, now.
fn markets(code: &str) -> Result<Vec<Value>, String> {
    let index = geo::market(Category::Indices, code);
    let symbols: Vec<&str> = [index, geo::currency(code)].into_iter().flatten().collect();
    if symbols.is_empty() {
        return Ok(Vec::new());
    }
    Ok((yahoo::quote(&symbols)?.iter())
        .map(|quote| {
            let text = format!(
                "{:<10} {:>12.*}  {:+6.2}%  {}",
                quote.symbol, quote.decimals, quote.price, quote.change, quote.name
            );
            json!({"text": text, "symbol": quote.symbol, "name": quote.name,
                "price": quote.price, "change": quote.change})
        })
        .collect())
}

/// The latest of each of its figures, with what it was a year before. None of them, where a
/// source failed, is that failure: it may have had them.
fn figures(code: &str) -> Result<Vec<Value>, String> {
    let (readings, failed) = economy::readings_and_failures();
    let rows: Vec<Value> = (INDICATORS.iter())
        .filter_map(|indicator| {
            let reading =
                (readings.iter()).find(|r| r.country == code && r.indicator == indicator.key)?;
            let month = &fmt_date(reading.at)[..7];
            let mut text = format!(
                "{:<10}{:>8.2}  {}, {month}",
                indicator.label, reading.value, indicator.unit
            );
            if let Some(then) = reading.year_ago {
                text += &format!(", {then:.2} a year before");
            }
            Some(
                json!({"text": text, "indicator": indicator.key, "value": reading.value,
                "date": fmt_date(reading.at), "year_ago": reading.year_ago,
                "symbol": format!("{}:{code}.{}", economy::VENUE, indicator.key)}),
            )
        })
        .collect();
    match (rows.is_empty(), failed.is_empty()) {
        (true, false) => Err(failed.join("; ")),
        _ => Ok(rows),
    }
}

/// Each maturity's last yield, with how much it moved in a month.
fn yields(code: &str) -> Result<Vec<Value>, String> {
    if !curves::COUNTRIES
        .iter()
        .any(|(country, _)| *country == code)
    {
        return Ok(Vec::new());
    }
    let tenors = curves::yields(code, now() - 40 * DAY, None)?;
    Ok((tenors.iter())
        .filter_map(|tenor| {
            let &(at, value) = tenor.yields.last()?;
            // Its noise of floating point taken off: 0.13999999999999968 is 0.14.
            let moved = (tenor.on(at - 30 * DAY)).map(|then| ((value - then) * 1e4).round() / 1e4);
            let mut text = format!("{:<4} {value:>7.3}%", tenor.name);
            if let Some(moved) = moved {
                text += &format!("  {moved:+.2} in a month");
            }
            Some(
                json!({"text": text, "tenor": tenor.name, "yield": value, "date": fmt_date(at),
                "month_change": moved,
                "symbol": format!("{}:{code}{}", curves::VENUE, tenor.name)}),
            )
        })
        .collect())
}

/// This week's releases of its currency, or of the euro.
fn releases(code: &str) -> Result<Vec<Value>, String> {
    let euro = geo::currency(code) == Some("EURUSD=X");
    let mine = |region: &str| region == code || (euro && region == "EU");
    Ok((calendar::week()?.iter())
        .filter(|event| mine(event.region))
        .map(|event| {
            let time = fmt_ts(event.at);
            let mut text = format!(
                "{} {}  {:<7}  {}",
                crate::world::weekday(event.at),
                &time[11..],
                event.impact.name(),
                event.title
            );
            if !event.forecast.is_empty() {
                text += &format!(", forecast {}", event.forecast);
            }
            if !event.previous.is_empty() {
                text += &format!(", previous {}", event.previous);
            }
            json!({"text": text, "time": time, "currency": event.currency,
                "title": event.title, "impact": event.impact.name(),
                "forecast": event.forecast, "previous": event.previous})
        })
        .collect())
}

/// Its latest headlines: its business's, where the library knows it, else of its name.
fn headlines(code: &str) -> Result<Vec<Value>, String> {
    let about = match (
        library::countries().any(|known| known == code),
        geo::country(code),
    ) {
        (false, Some(country)) => About::Search(format!("\"{}\" when:3d", country.name)),
        _ => About::Region(code.to_owned()),
    };
    Ok((news::headlines(&about)?.iter().take(12))
        .map(|story| {
            json!({"text": format!("{} · {}", story.source, story.title), "title": story.title,
                "source": story.source, "time": fmt_ts(story.at), "link": story.link})
        })
        .collect())
}

pub fn run(args: &[String]) -> Result<(), String> {
    let (as_json, rest) = json_or_text(args);
    let [code] = &rest[..] else {
        return Err(format!("usage: quantika-cli {USAGE}"));
    };
    let code = code.to_uppercase();
    let name = name(&code).ok_or(format!("no country {code}: ISO's two letters, as UA or JP"))?;
    let parts = page(&code);
    match as_json {
        true => say(
            json!({"code": code, "name": name, "parts": parts.iter().map(|(each, rows)| {
            let (rows, error) = match rows {
                Ok(rows) => (rows.clone(), None),
                Err(err) => (Vec::new(), Some(err)),
            };
            json!({"part": each.key(), "title": each.title(), "rows": rows, "error": error})
        }).collect::<Vec<_>>()}),
        ),
        false => say(text(&name, &parts)),
    }
}

/// The page: each part's title, and under it its rows, or why it has none.
fn text(name: &str, parts: &[(Part, Result<Vec<Value>, String>)]) -> String {
    let mut text = format!("{name}\n");
    for (each, rows) in parts {
        text += &format!("\n{}\n", each.title());
        match rows {
            Err(err) => text += &format!("  couldn't be had: {err}\n"),
            Ok(rows) if rows.is_empty() => text += &format!("  {}\n", each.none()),
            Ok(rows) => {
                for row in rows {
                    text += &format!("  {}\n", row["text"].as_str().unwrap_or_default());
                }
            }
        }
    }
    text + "\nWhat it trades is an exposure, not a forecast. --json gives each line's symbol and link."
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_country_has_a_page_and_its_name() {
        let codes = codes();
        assert_eq!(codes[0], "US", "the library's first");
        assert!(codes.contains(&"UA") && codes.contains(&"EU"));
        assert_eq!(codes.len(), {
            let mut unique = codes.clone();
            unique.sort_unstable();
            unique.dedup();
            unique.len()
        });
        assert_eq!(name("JP").as_deref(), Some("🇯🇵 Japan"));
        assert!(
            name("TD").is_some_and(|name| name.ends_with("Chad")),
            "not in the library"
        );
        assert_eq!(name("XX"), None);
    }

    #[test]
    fn what_a_country_trades_charts_and_a_page_reads_without_a_part() {
        let rows = part("BR", Part::Trade).unwrap();
        let symbols: Vec<_> = rows
            .iter()
            .map(|row| row["symbol"].as_str().unwrap())
            .collect();
        assert_eq!(symbols, ["KC=F", "SB=F", "ZS=F"]);
        let parts = [
            (Part::Warning, Ok(Vec::new())),
            (Part::Trade, Ok(rows)),
            (Part::Headlines, Err("offline".to_owned())),
        ];
        let page = text("🇧🇷 Brazil", &parts);
        assert!(page.contains("No travel warning."));
        assert!(page.contains("KC=F     coffee, sugar and soy"));
        assert!(page.contains("Headlines, Google News's\n  couldn't be had: offline"));
    }
}
