//! Each country's economy: its central bank's rate, inflation, unemployment, house prices and
//! long-term yield, from the BIS and the OECD, and its growth, debt and current account from the
//! IMF's World Economic Outlook. Its symbols are a country's code and what: `econ:US.CPI`.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;
use std::{fs, thread};

use quantika_core::time::{DAY, now};
use quantika_core::{AssetClass, Instrument, InstrumentId, Interval, Price, Qty, Ts};
use serde_json::Value;

use crate::curves::flat;
use crate::{History, PLAIN, Ticker, csv, library, made_of, note, observations, period};

pub const VENUE: &str = "econ";

/// Where an indicator comes from.
#[derive(Clone, Copy, Debug)]
enum Source {
    /// The BIS's dataflow and its series' key, with `{}` where the country goes.
    Bis(&'static str, &'static str),
    /// The OECD's dataflow and key, likewise, and what it calls the euro area.
    Oecd(&'static str, &'static str, &'static str),
    /// The IMF's code of it: a value a year, and its forecasts of the years to come.
    Imf(&'static str),
}

/// What's known of each country.
#[derive(Debug)]
pub struct Indicator {
    /// As its symbols name it: `CPI`.
    pub key: &'static str,
    /// For a column of it.
    pub label: &'static str,
    /// As it reads after a country's name.
    pub name: &'static str,
    /// What its values are.
    pub unit: &'static str,
    source: Source,
}

pub const INDICATORS: [Indicator; 8] = [
    Indicator {
        key: "RATE",
        label: "Rate",
        name: "policy rate",
        unit: "%",
        source: Source::Bis("WS_CBPOL", "M.{}"),
    },
    Indicator {
        key: "CPI",
        label: "Inflation",
        name: "inflation",
        unit: "% in a year",
        source: Source::Bis("WS_LONG_CPI", "M.{}.771"),
    },
    Indicator {
        key: "JOBLESS",
        label: "Jobless",
        name: "unemployment",
        unit: "% of the labour force",
        source: Source::Oecd(
            "OECD.SDD.TPS,DSD_LFS@DF_IALFS_UNE_M,1.0",
            "{}..._Z.Y._T.Y_GE15..M",
            "EA",
        ),
    },
    Indicator {
        key: "10Y",
        label: "10Y",
        name: "10-year government bond yield",
        unit: "%",
        source: Source::Oecd(
            "OECD.SDD.STES,DSD_STES@DF_FINMARK,4.0",
            "{}.M.IRLT.PA.....",
            "EA20",
        ),
    },
    Indicator {
        key: "HOMES",
        label: "Homes",
        name: "house prices",
        unit: "% in a year, less inflation",
        source: Source::Bis("WS_SPP", "Q.{}.R.771"),
    },
    Indicator {
        key: "GDP",
        label: "GDP",
        name: "GDP growth",
        unit: "% in a year, less inflation",
        source: Source::Imf("NGDP_RPCH"),
    },
    Indicator {
        key: "DEBT",
        label: "Debt",
        name: "government debt",
        unit: "% of GDP",
        source: Source::Imf("GGXWDG_NGDP"),
    },
    Indicator {
        key: "ACCOUNT",
        label: "Account",
        name: "current account",
        unit: "% of GDP",
        source: Source::Imf("BCA_NGDPD"),
    },
];

/// The countries, by their codes as the library has them and as the OECD and the IMF do.
const COUNTRIES: [(&str, &str); 80] = [
    ("US", "USA"),
    ("GB", "GBR"),
    ("EU", "EURO"),
    ("DE", "DEU"),
    ("FR", "FRA"),
    ("JP", "JPN"),
    ("CN", "CHN"),
    ("HK", "HKG"),
    ("IN", "IND"),
    ("TW", "TWN"),
    ("KR", "KOR"),
    ("AU", "AUS"),
    ("NZ", "NZL"),
    ("CA", "CAN"),
    ("BR", "BRA"),
    ("MX", "MEX"),
    ("CH", "CHE"),
    ("IT", "ITA"),
    ("ES", "ESP"),
    ("NL", "NLD"),
    ("BE", "BEL"),
    ("AT", "AUT"),
    ("PT", "PRT"),
    ("IE", "IRL"),
    ("SE", "SWE"),
    ("NO", "NOR"),
    ("DK", "DNK"),
    ("FI", "FIN"),
    ("IS", "ISL"),
    ("PL", "POL"),
    ("CZ", "CZE"),
    ("HU", "HUN"),
    ("RO", "ROU"),
    ("GR", "GRC"),
    ("TR", "TUR"),
    ("EE", "EST"),
    ("LV", "LVA"),
    ("LT", "LTU"),
    ("BG", "BGR"),
    ("HR", "HRV"),
    ("SI", "SVN"),
    ("SK", "SVK"),
    ("RS", "SRB"),
    ("MK", "MKD"),
    ("LU", "LUX"),
    ("CY", "CYP"),
    ("MT", "MLT"),
    ("UA", "UKR"),
    ("RU", "RUS"),
    ("KZ", "KAZ"),
    ("SG", "SGP"),
    ("MY", "MYS"),
    ("TH", "THA"),
    ("ID", "IDN"),
    ("PH", "PHL"),
    ("VN", "VNM"),
    ("PK", "PAK"),
    ("BD", "BGD"),
    ("LK", "LKA"),
    ("IL", "ISR"),
    ("SA", "SAU"),
    ("AE", "ARE"),
    ("QA", "QAT"),
    ("KW", "KWT"),
    ("BH", "BHR"),
    ("OM", "OMN"),
    ("JO", "JOR"),
    ("ZA", "ZAF"),
    ("EG", "EGY"),
    ("NG", "NGA"),
    ("KE", "KEN"),
    ("MA", "MAR"),
    ("DZ", "DZA"),
    ("GH", "GHA"),
    ("AR", "ARG"),
    ("CL", "CHL"),
    ("CO", "COL"),
    ("PE", "PER"),
    ("UY", "URY"),
    ("CR", "CRI"),
];

/// A source's code of an area as the library has it: a country's two letters or three, or the
/// euro area's many names. None for the world's regions and the countries not in the library.
fn ours(code: &str) -> Option<&'static str> {
    match code {
        "XM" | "EA" | "EA20" | "EURO" => Some("EU"),
        _ => (COUNTRIES.iter())
            .find(|(two, three)| *two == code || *three == code)
            .map(|(two, _)| *two),
    }
}

/// How long a bulk file of the BIS's is as good as new.
const KEPT: Duration = Duration::from_secs(12 * 3600);

/// Where the BIS's bulk file of `flow` is kept.
fn bulk_path(flow: &str) -> PathBuf {
    crate::shared_home().join("bis").join(format!("{flow}.csv"))
}

/// The BIS's bulk file of `flow`, a row a series, as it was within 12 hours.
fn bulk(flow: &str) -> Result<String, String> {
    let path = bulk_path(flow);
    let url = format!("https://data.bis.org/static/bulk/{flow}_csv_col.zip");
    let fetch = || {
        let zip = crate::download(&url)?.ok_or_else(|| format!("the BIS has no {flow}"))?;
        Ok(String::from_utf8_lossy(&crate::unzip(&zip)?).into_owned())
    };
    let readable = |text: &str| match text.starts_with("FREQ,") {
        true => Ok(()),
        false => Err(format!("the BIS's {flow} isn't its table of series")),
    };
    crate::cached(&path, KEPT, fetch, readable)
}

/// The observations in a bulk file's `table` of the series `key` names, as the BIS's API takes
/// it, an empty part of it matching any: by area, the last `last` of each, or all.
fn series<'a>(table: &'a [Vec<String>], key: &str, last: Option<usize>) -> Vec<(&'a str, Ts, f64)> {
    let Some((header, rows)) = table.split_first() else {
        return Vec::new();
    };
    let column = |name: &str| header.iter().position(|field| field == name);
    let (Some(area), Some(named)) = (column("REF_AREA"), column("Series")) else {
        return Vec::new();
    };
    let wanted: Vec<&str> = key.split('.').collect();
    let mut found = Vec::new();
    for row in rows {
        let parts: Vec<&str> = row
            .get(named)
            .map_or("", String::as_str)
            .split(':')
            .collect();
        let other = |(part, want): (&&str, &&str)| !want.is_empty() && part != want;
        if parts.len() != wanted.len() || parts.iter().zip(&wanted).any(other) {
            continue;
        }
        let Some(area) = row.get(area) else { continue };
        let values: Vec<_> = (header.iter().zip(row).skip(named + 1))
            .filter_map(|(at, value)| {
                let value = value
                    .parse::<f64>()
                    .ok()
                    .filter(|value| value.is_finite())?;
                Some((area.as_str(), period(at)?, value))
            })
            .collect();
        let old = last.map_or(0, |n| values.len().saturating_sub(n));
        found.extend(values.into_iter().skip(old));
    }
    found
}

fn three_letters(country: &str) -> Result<&'static str, String> {
    (COUNTRIES.iter())
        .find(|(two, _)| *two == country)
        .map(|(_, three)| *three)
        .ok_or_else(|| format!("no country {country}: the library's are those with flags"))
}

/// What `source` has of `country`, or with none of all of them: their last `last` values, or all,
/// by the library's code of each.
fn fetch(
    source: Source,
    country: Option<&str>,
    last: Option<usize>,
) -> Result<Vec<(&'static str, Ts, f64)>, String> {
    let count = last;
    let last = last.map_or(String::new(), |n| format!("&lastNObservations={n}"));
    let ours = |found: Vec<(&str, Ts, f64)>| -> Vec<(&'static str, Ts, f64)> {
        (found.into_iter())
            .filter_map(|(area, at, value)| Some((ours(area)?, at, value)))
            .collect()
    };
    match source {
        Source::Bis(flow, key) => {
            let code = country.map_or("", |c| if c == "EU" { "XM" } else { c });
            let key = key.replace("{}", code);
            let url = format!(
                "https://stats.bis.org/api/v2/data/dataflow/BIS/{flow}/1.0/{key}?format=csv{last}"
            );
            // Its API answers 503 for days at a time, after seconds of trying: its bulk files have
            // the same series, and one that's here answers at once.
            let age = fs::metadata(bulk_path(flow)).and_then(|file| file.modified());
            let here = age.is_ok_and(|at| at.elapsed().is_ok_and(|age| age < KEPT));
            let asked = (!here).then(|| crate::text(&[&url], "the BIS").ok());
            match asked.flatten() {
                Some(text) => Ok(ours(observations(&csv(&text, ','), "REF_AREA"))),
                None => Ok(ours(series(&csv(&bulk(flow)?, ','), &key, count))),
            }
        }
        Source::Oecd(flow, key, euro) => {
            let code = match country {
                Some("EU") => euro,
                Some(country) => three_letters(country)?,
                None => "",
            };
            let url = format!(
                "https://sdmx.oecd.org/public/rest/data/{flow}/{}\
                 ?dimensionAtObservation=AllDimensions&format=csvfile{last}",
                key.replace("{}", code)
            );
            let table = csv(&crate::text(&[&url], "the OECD")?, ',');
            Ok(ours(observations(&table, "REF_AREA")))
        }
        Source::Imf(code) => {
            let one = match country {
                Some(country) => format!("/{}", three_letters(country)?),
                None => String::new(),
            };
            let url = format!("https://www.imf.org/external/datamapper/api/v1/{code}{one}");
            Ok(parse_imf(
                &crate::curl(&[PLAIN[0], PLAIN[1], &url], "the IMF")?,
                code,
            ))
        }
    }
}

/// The IMF's values of `code`: of each area a year each.
fn parse_imf(json: &Value, code: &str) -> Vec<(&'static str, Ts, f64)> {
    let areas = json["values"][code].as_object().into_iter().flatten();
    (areas.filter_map(|(area, years)| Some((ours(area)?, years.as_object()?))))
        .flat_map(|(area, years)| {
            (years.iter())
                .filter_map(move |(year, value)| Some((area, period(year)?, value.as_f64()?)))
        })
        .collect()
}

/// A country's latest value of an indicator.
#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
    pub country: &'static str,
    pub indicator: &'static str,
    pub value: f64,
    /// When the period it's of starts: a month, a quarter or a year.
    pub at: Ts,
    /// Its value a year before that.
    pub year_ago: Option<f64>,
}

/// How much is asked for of each country, at most, to know its last and its year-old values.
fn how_many(source: Source) -> Option<usize> {
    match source {
        Source::Bis(_, key) if key.starts_with('Q') => Some(6),
        Source::Bis(..) | Source::Oecd(..) => Some(14),
        // A year a value, all of them at once.
        Source::Imf(_) => None,
    }
}

/// Of `points`, a country's, the last that isn't of the future, if it's of the last two years;
/// with what it was a year before.
fn latest(points: &mut [(Ts, f64)], now: Ts) -> Option<(Ts, f64, Option<f64>)> {
    points.sort_by_key(|(at, _)| *at);
    let &(at, value) = points.iter().rev().find(|(at, _)| *at <= now)?;
    if at < now - 2 * 365 * DAY {
        return None;
    }
    // The months and quarters a year before are 365 or 366 days, and the one after 334 or more.
    let year_ago = (points.iter().rev())
        .find(|(then, _)| *then <= at - 360 * DAY)
        .filter(|(then, _)| *then >= at - 400 * DAY)
        .map(|(_, value)| *value);
    Some((at, value, year_ago))
}

fn readings_of(indicator: &'static Indicator) -> Result<Vec<Reading>, String> {
    let points = fetch(indicator.source, None, how_many(indicator.source))?;
    let mut by_country: BTreeMap<&str, Vec<(Ts, f64)>> = BTreeMap::new();
    for (country, at, value) in points {
        by_country.entry(country).or_default().push((at, value));
    }
    let now = now();
    Ok((by_country.into_iter())
        .filter_map(|(country, mut points)| {
            let (at, value, year_ago) = latest(&mut points, now)?;
            Some(Reading {
                country,
                indicator: indicator.key,
                value,
                at,
                year_ago,
            })
        })
        .collect())
}

/// Every country's latest of the indicator `key` names.
pub fn readings_by(key: &str) -> Result<Vec<Reading>, String> {
    let indicator = INDICATORS.iter().find(|indicator| indicator.key == key);
    readings_of(indicator.ok_or_else(|| format!("no indicator {key}"))?)
}

/// Every country's latest of every indicator, each asked for on a thread of its own. One whose
/// source fails is noted and left out.
pub fn readings() -> Vec<Reading> {
    let (all, failed) = readings_and_failures();
    failed.into_iter().for_each(note);
    all
}

/// [`readings`], and what each source that failed said, so that what's missing for having
/// failed isn't taken for what's missing for being unknown.
pub fn readings_and_failures() -> (Vec<Reading>, Vec<String>) {
    let (mut all, mut failed) = (Vec::new(), Vec::new());
    thread::scope(|scope| {
        let asked: Vec<_> = (INDICATORS.iter())
            .map(|indicator| (indicator.key, scope.spawn(move || readings_of(indicator))))
            .collect();
        for (key, asked) in asked {
            match asked.join() {
                Ok(Ok(found)) => all.extend(found),
                Ok(Err(err)) => failed.push(err),
                Err(_) => failed.push(format!("{key}: its thread failed")),
            }
        }
    });
    (all, failed)
}

/// Every country's latest of each, with its change in a year, in percent.
pub fn tickers() -> Result<Vec<Ticker>, String> {
    let readings = readings();
    if readings.is_empty() {
        return Err("no economy's figures could be had".into());
    }
    Ok((readings.into_iter())
        .map(|reading| Ticker {
            symbol: format!("{VENUE}:{}.{}", reading.country, reading.indicator),
            price: reading.value,
            change: reading
                .year_ago
                .map_or(0.0, |then| crate::percent(then, reading.value)),
            ..Ticker::default()
        })
        .collect())
}

/// `name`'s values from `from` to `to`, as `US.CPI` names them: a bar a value, at the start of
/// the month, the quarter or the year it's of, or a week.
pub fn history(name: &str, interval: Interval, from: Ts, to: Ts) -> Result<History, String> {
    let (country, key) = name
        .split_once('.')
        .ok_or("an economy's figures are like econ:US.CPI: a country's code and what")?;
    let indicator = INDICATORS.iter().find(|i| i.key == key).ok_or_else(|| {
        let keys: Vec<_> = INDICATORS.iter().map(|i| i.key).collect();
        format!("no {key}: there are {}", keys.join(", "))
    })?;
    if country != "EU" {
        three_letters(country)?;
    }
    match interval {
        Interval::D1 => {}
        Interval::W1 => {
            return made_of(interval, from, |from| history(name, Interval::D1, from, to));
        }
        _ => {
            return Err(
                "an economy's figures are of months, quarters or years: --interval 1d".into(),
            );
        }
    }
    let now = now();
    let mut points = fetch(indicator.source, Some(country), None)?;
    // The IMF's answer of one country can have the world's regions' too.
    points.retain(|(of, _, _)| *of == country);
    points.sort_by_key(|(_, at, _)| *at);
    points.dedup_by_key(|(_, at, _)| *at);
    let bars = (points.into_iter())
        .filter(|(_, at, _)| (from..to).contains(at) && *at <= now)
        .map(|(_, at, value)| flat(at, value))
        .collect();
    let region = library::region(country).1;
    Ok(History {
        instrument: Instrument {
            id: InstrumentId(0),
            symbol: name.to_owned(),
            venue: VENUE.to_owned(),
            asset_class: AssetClass::Index,
            // Not money: there's no currency to turn it into another.
            currency: "USD".into(),
            tick: Price::from_f64(0.01),
            lot: Qty::from_f64(1.0),
            multiplier: 1,
            name: format!("{region} {}", indicator.name),
        },
        bars,
    })
}

#[cfg(test)]
mod tests {
    use quantika_core::time::parse_date;
    use serde_json::json;

    use super::*;

    #[test]
    fn a_bis_bulk_file_has_the_series_its_api_would_give() {
        // As the BIS's bulk files lay them out: a row a series, a column a period.
        let text = "FREQ,Frequency,REF_AREA,Reference area,UNIT_MEASURE,Unit,Series,2026-09,2026-10,2026-11\n\
                    M,Monthly,US,United States,771,\"Year-on-year, %\",M:US:771,2.9,3.0,\n\
                    M,Monthly,US,United States,628,Index,M:US:628,320,321,322\n\
                    M,Monthly,XM,Euro area,771,\"Year-on-year, %\",M:XM:771,2.1,NaN,2.2\n\
                    Q,Quarterly,US,United States,771,\"Year-on-year, %\",Q:US:771,3.1,,\n";
        let table = csv(text, ',');
        let month = |text: &str| period(text).unwrap();
        assert_eq!(
            series(&table, "M.US.771", None),
            [("US", month("2026-09"), 2.9), ("US", month("2026-10"), 3.0)]
        );
        // Every area's, the last of each.
        assert_eq!(
            series(&table, "M..771", Some(1)),
            [("US", month("2026-10"), 3.0), ("XM", month("2026-11"), 2.2)]
        );
        assert!(
            series(&table, "M.US", None).is_empty(),
            "a key of another shape"
        );
        assert!(series(&[], "M.US.771", None).is_empty());
    }

    #[test]
    fn every_country_of_the_library_has_its_codes() {
        for country in library::countries() {
            assert_eq!(ours(country), Some(country), "{country}");
            if country != "EU" {
                assert_eq!(ours(three_letters(country).unwrap()), Some(country));
            }
        }
        assert_eq!(
            [ours("XM"), ours("EA20"), ours("DEU"), ours("5R")],
            [Some("EU"), Some("EU"), Some("DE"), None]
        );
        assert!(three_letters("XX").unwrap_err().contains("no country XX"));
    }

    #[test]
    fn the_imf_s_years_are_values_of_their_first_day() {
        let json = json!({"values": {"NGDP_RPCH": {"USA": {"2025": 2.7, "2026": 3.6},
            "EURO": {"2026": 1.1}, "WEOWORLD": {"2026": 3.0}, "TWN": {"2026": null}}}});
        let mut got = parse_imf(&json, "NGDP_RPCH");
        got.sort_by(|a, b| a.0.cmp(b.0).then(a.1.cmp(&b.1)));
        let day = |date| parse_date(date).unwrap();
        assert_eq!(
            got,
            [
                ("EU", day("2026-01-01"), 1.1),
                ("US", day("2025-01-01"), 2.7),
                ("US", day("2026-01-01"), 3.6)
            ]
        );
    }

    #[test]
    fn a_reading_is_the_last_known_and_a_year_before_it() {
        let day = |date| parse_date(date).unwrap();
        let now = day("2026-12-23");
        // Monthly, the last missing: October's is the last, and a year before it is 2025's.
        let mut months: Vec<(Ts, f64)> = ["2025-09", "2025-10", "2025-11", "2026-09", "2026-10"]
            .iter()
            .enumerate()
            .map(|(i, month)| (period(month).unwrap(), i as f64))
            .collect();
        assert_eq!(
            latest(&mut months, now),
            Some((day("2026-10-01"), 4.0, Some(1.0)))
        );
        // Yearly, with forecasts: this year's, and last year's.
        let mut years = vec![
            (day("2027-01-01"), 9.0),
            (day("2026-01-01"), 3.6),
            (day("2025-01-01"), 2.7),
        ];
        assert_eq!(
            latest(&mut years, now),
            Some((day("2026-01-01"), 3.6, Some(2.7)))
        );
        // Stopped long ago, or with nothing a year before.
        assert_eq!(latest(&mut [(day("1998-12-01"), 3.0)], now), None);
        assert_eq!(
            latest(&mut [(day("2026-11-01"), 3.0)], now),
            Some((day("2026-11-01"), 3.0, None))
        );
    }

    #[test]
    fn a_figure_is_named_by_a_country_and_an_indicator() {
        let said = |name: &str| history(name, Interval::D1, 0, 1).unwrap_err();
        assert!(said("US").contains("econ:US.CPI"));
        assert!(said("US.GOLD").contains("there are RATE, CPI"));
        assert!(said("XX.CPI").contains("no country XX"));
        assert!(
            history("US.CPI", Interval::H1, 0, 1)
                .unwrap_err()
                .contains("1d")
        );
    }
}
