//! `quantika-cli economy`, `curves`, `news` and `calendar`: how the world's economies, bond
//! markets and headlines are, for people, agents and the app.

use quantika_core::Ts;
use quantika_core::time::{DAY, fmt_date, fmt_ts, now};
use quantika_data::calendar::{self, Event, Impact};
use quantika_data::curves::{self, Tenor};
use quantika_data::economy::{self, INDICATORS, Reading};
use quantika_data::geo::{self, Layer};
use quantika_data::library;
use quantika_data::news::{self, About, Story};
use serde_json::{Value, json};

use crate::{json_or_text, say};

pub const ECONOMY_USAGE: &str = "economy [COUNTRY…] [--json]
         Every country's latest figures, or those of the countries named (US, EU, JP…): its
         central bank's rate, inflation, unemployment, 10-year yield, house prices, growth, debt
         and current account. econ:US.CPI is one's history, for fetch, bars and charts.";
pub const CURVES_USAGE: &str = "curves [COUNTRY] [--json]
         Each country's government bond yields by maturity, or one's now, a month ago and a year
         ago. curve:US10Y is one's history.";
pub const NEWS_USAGE: &str = "news [SYMBOL] [--region R] [--find TEXT] [--json]
         The latest business headlines: the world's, a country's, a symbol's or a search's.";
pub const CALENDAR_USAGE: &str = "calendar [--impact low|medium|high] [--region R] [--json]
         This week's economic releases and holidays, times in UTC, with their forecasts.";
pub const WORLD_USAGE: &str = "world [war|reports|disasters|straits|warnings|odds] [--json]
         What's happening where, keyless: wars, reports read by machine from the news,
         disasters, ships through the straits, travel warnings and Kalshi's odds of what's
         asked of a country, each dated, credited, and with the markets its place touches:
         an exposure, never a forecast. Odds chart as odds:TICKER.";

/// The words of `args` that aren't the options in `named`, and those options' values.
pub(crate) fn options<'a, const N: usize>(
    args: &'a [String],
    named: [&str; N],
    command: &str,
) -> Result<(Vec<&'a str>, [Option<&'a str>; N]), String> {
    let (mut words, mut values) = (Vec::new(), [None; N]);
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match named.iter().position(|name| name == arg) {
            Some(at) => values[at] = Some(args.next().ok_or(format!("{arg} what?"))?.as_str()),
            None if arg.starts_with("--") => {
                return Err(format!("{command} has no option {arg}"));
            }
            None => words.push(arg.as_str()),
        }
    }
    Ok((words, values))
}

pub fn run_economy(args: &[String]) -> Result<(), String> {
    let (as_json, rest) = json_or_text(args);
    let (countries, []) = options(&rest, [], "economy")?;
    let countries: Vec<String> = countries.iter().map(|c| c.to_uppercase()).collect();
    for country in &countries {
        if !library::countries().any(|c| c == country) {
            return Err(format!(
                "no country {country}: the library's are those with flags"
            ));
        }
    }
    let mut readings = economy::readings();
    if !countries.is_empty() {
        readings.retain(|r| countries.iter().any(|c| c == r.country));
    }
    if readings.is_empty() {
        return Err("no economy's figures could be had".into());
    }
    match as_json {
        true => say(Value::from_iter(readings.iter().map(|r| {
            json!({"country": r.country, "indicator": r.indicator, "value": r.value,
                "date": fmt_date(r.at), "year_ago": r.year_ago,
                "symbol": format!("{}:{}.{}", economy::VENUE, r.country, r.indicator)})
        }))),
        false => say(economy_text(&readings)),
    }
}

/// A row a country, in the library's order, and a column an indicator.
fn economy_text(readings: &[Reading]) -> String {
    let mut text = format!("{:<24}", "");
    for indicator in &INDICATORS {
        text += &format!(" {:>8}", indicator.label);
    }
    for country in library::countries() {
        let mine: Vec<_> = readings.iter().filter(|r| r.country == country).collect();
        if mine.is_empty() {
            continue;
        }
        let (flag, name) = library::region(country);
        let name: String = name.chars().take(18).collect();
        text += &format!("\n{flag} {country} {name:<18}");
        for indicator in &INDICATORS {
            match mine.iter().find(|r| r.indicator == indicator.key) {
                Some(r) => text += &format!(" {:>8.2}", r.value),
                None => text += &format!(" {:>8}", "-"),
            }
        }
    }
    text += "\n\nin percent: ";
    let units: Vec<_> = INDICATORS
        .iter()
        .map(|i| format!("{} {}", i.label, i.unit))
        .collect();
    text + &units.join(", ")
}

/// The maturities of the curves' matrix.
pub const MATRIX: [&str; 7] = ["3M", "6M", "1Y", "2Y", "5Y", "10Y", "30Y"];

pub fn run_curves(args: &[String]) -> Result<(), String> {
    let (as_json, rest) = json_or_text(args);
    let (countries, []) = options(&rest, [], "curves")?;
    match countries[..] {
        [] => {
            let recent = curves::recent();
            if recent.is_empty() {
                return Err("no curve could be had".into());
            }
            match as_json {
                true => say(Value::from_iter(recent.iter().map(|(country, tenors)| {
                    let last = |t: &Tenor| t.yields.last().map(|&(at, y)| (fmt_date(at), y));
                    let tenors: Vec<_> = (tenors.iter())
                        .filter_map(|t| {
                            let (date, value) = last(t)?;
                            Some(json!({"tenor": t.name, "yield": value, "date": date}))
                        })
                        .collect();
                    json!({"country": country, "tenors": tenors})
                }))),
                false => say(matrix(&recent)),
            }
        }
        [country] => {
            let country = country.to_uppercase();
            let now = now();
            let tenors = curves::yields(&country, now - 380 * DAY, None)?;
            let (month, year) = (now - 30 * DAY, now - 365 * DAY);
            match as_json {
                true => say(Value::from_iter(tenors.iter().map(|t| {
                    json!({"tenor": t.name, "now": t.on(now), "month_ago": t.on(month),
                        "year_ago": t.on(year)})
                }))),
                false => {
                    let (flag, name) = library::region(&country);
                    let mut text = format!(
                        "{flag} {name}, government bond yields in percent\n{:>5} {:>8} {:>10} {:>10}",
                        "", "now", "month ago", "year ago"
                    );
                    let cell = |y: Option<f64>| y.map_or("-".to_owned(), |y| format!("{y:.3}"));
                    for t in &tenors {
                        let now = cell(t.on(now));
                        let (month, year) = (cell(t.on(month)), cell(t.on(year)));
                        text += &format!("\n{:>5} {now:>8} {month:>10} {year:>10}", t.name);
                    }
                    say(text)
                }
            }
        }
        _ => Err(format!("usage: quantika-cli {CURVES_USAGE}")),
    }
}

/// A row a country and a column a maturity, of the last yields.
fn matrix(recent: &[(&str, Vec<Tenor>)]) -> String {
    let mut text = format!("{:<20}", "");
    for tenor in MATRIX {
        text += &format!(" {tenor:>6}");
    }
    for (country, tenors) in recent {
        let (flag, name) = library::region(country);
        let name: String = name.chars().take(14).collect();
        text += &format!("\n{flag} {country} {name:<14}");
        for tenor in MATRIX {
            let last = (tenors.iter().find(|t| t.name == tenor)).and_then(|t| t.yields.last());
            match last {
                Some((_, y)) => text += &format!(" {y:>6.2}"),
                None => text += &format!(" {:>6}", "-"),
            }
        }
    }
    text + "\n\nin percent; curves COUNTRY for every maturity"
}

pub fn run_news(args: &[String]) -> Result<(), String> {
    let (as_json, rest) = json_or_text(args);
    let (words, [region, find]) = options(&rest, ["--region", "--find"], "news")?;
    let about = match (&words[..], region, find) {
        ([], None, None) => About::World,
        ([], Some(region), None) => About::Region(region.to_uppercase()),
        ([symbol], None, None) => About::Symbol((*symbol).to_owned()),
        ([], None, Some(text)) => About::Search(text.to_owned()),
        _ => return Err(format!("usage: quantika-cli {NEWS_USAGE}")),
    };
    // Every region the library knows has a flag or an icon.
    if let About::Region(region) = &about
        && library::region(region).0.is_empty()
    {
        return Err(format!("no region {region}: library lists them"));
    }
    let stories = news::headlines(&about)?;
    if stories.is_empty() {
        return Err("no headlines now".into());
    }
    match as_json {
        true => say(Value::from_iter(stories.iter().map(
            |s| json!({"title": s.title, "source": s.source, "link": s.link, "time": fmt_ts(s.at)}),
        ))),
        false => say(news_text(&stories)),
    }
}

fn news_text(stories: &[Story]) -> String {
    let lines: Vec<String> = (stories.iter())
        .map(|s| {
            let source: String = s.source.chars().take(18).collect();
            format!("{}  {source:<18}  {}", fmt_ts(s.at), s.title)
        })
        .collect();
    lines.join("\n")
}

pub fn run_calendar(args: &[String]) -> Result<(), String> {
    let (as_json, rest) = json_or_text(args);
    let (words, [impact, region]) = options(&rest, ["--impact", "--region"], "calendar")?;
    if !words.is_empty() {
        return Err(format!("usage: quantika-cli {CALENDAR_USAGE}"));
    }
    let least = match impact {
        Some(name) => {
            Some(Impact::parse(name).ok_or(format!("no impact {name}: low, medium or high"))?)
        }
        None => None,
    };
    let region = region.map(str::to_uppercase);
    let mut events = calendar::week()?;
    events.retain(|e| {
        least.is_none_or(|least| e.impact >= least)
            && region
                .as_ref()
                .is_none_or(|r| e.region.eq_ignore_ascii_case(r))
    });
    if events.is_empty() {
        return Err("nothing like that this week".into());
    }
    match as_json {
        true => say(Value::from_iter(events.iter().map(|e| {
            json!({"time": fmt_ts(e.at), "region": e.region, "currency": e.currency,
                "title": e.title, "impact": e.impact.name(), "forecast": e.forecast,
                "previous": e.previous})
        }))),
        false => say(calendar_text(&events, now())),
    }
}

pub fn run_world(args: &[String]) -> Result<(), String> {
    let (as_json, rest) = json_or_text(args);
    let (words, []) = options(&rest, [], "world")?;
    let layers: Vec<Layer> = match words[..] {
        [] => Layer::ALL.to_vec(),
        [name] => vec![Layer::named(name).ok_or(format!("usage: quantika-cli {WORLD_USAGE}"))?],
        _ => return Err(format!("usage: quantika-cli {WORLD_USAGE}")),
    };
    // Each on its own, all at once: one that fails takes no other with it.
    let asked: Vec<(Layer, Result<Vec<geo::Event>, String>)> = std::thread::scope(|scope| {
        let asking: Vec<_> = (layers.iter())
            .map(|&layer| (layer, scope.spawn(move || geo::events(layer))))
            .collect();
        (asking.into_iter())
            .map(|(layer, asked)| {
                (
                    layer,
                    asked.join().unwrap_or_else(|_| Err("it failed".into())),
                )
            })
            .collect()
    });
    match as_json {
        true => say(Value::from_iter(asked.iter().map(|(layer, events)| {
            let event = |event: &geo::Event| {
                let touches = geo::touches(event).into_iter();
                let touches = touches.map(|(why, symbols)| json!({"why": why, "symbols": symbols}));
                json!({"at": fmt_ts(event.at), "lat": event.lat, "lon": event.lon,
                    "country": event.country, "place": event.place, "title": event.title,
                    "level": (event.level * 100.0).round() / 100.0, "link": event.link,
                    "symbol": (!event.symbol.is_empty()).then_some(&event.symbol),
                    "touches": touches.collect::<Vec<_>>()})
            };
            let (events, error) = match events {
                Ok(events) => (events.iter().map(event).collect(), None),
                Err(err) => (Vec::new(), Some(err)),
            };
            json!({"layer": layer.key(), "title": layer.title(), "credit": layer.credit(),
                "events": events, "error": error})
        }))),
        false => say(world_text(&asked, layers.len() == 1, now())),
    }
}

/// Each layer's most serious events, with how long ago, what they touch and where they're from.
fn world_text(asked: &[(Layer, Result<Vec<geo::Event>, String>)], all: bool, now: Ts) -> String {
    const SHOWN: usize = 8;
    let mut text = String::new();
    for (layer, events) in asked {
        text += &format!("{} · {}\n", layer.title(), layer.credit());
        let events = match events {
            Ok(events) => events,
            Err(err) => {
                text += &format!("  couldn't be had: {err}\n\n");
                continue;
            }
        };
        for event in events.iter().take(if all { usize::MAX } else { SHOWN }) {
            let days = (now - event.at).max(0) / DAY;
            let age = match days {
                0 => "today".to_owned(),
                days => format!("{days} d ago"),
            };
            let symbols: Vec<&str> = geo::touches(event)
                .into_iter()
                .flat_map(|(_, symbols)| symbols)
                .collect();
            text += &format!("  {age:>9}  {}\n", event.title);
            if !event.symbol.is_empty() {
                text += &format!("             charts {}\n", event.symbol);
            }
            if !symbols.is_empty() {
                text += &format!("             touches {}\n", symbols.join(" "));
            }
        }
        if !all && events.len() > SHOWN {
            text += &format!(
                "  and {} more: quantika-cli world {}\n",
                events.len() - SHOWN,
                layer.key()
            );
        }
        text.push('\n');
    }
    text += "What an event touches is an exposure, not a forecast. --json gives each one's link.";
    text
}

/// The day of the week `ts` is in, by its name's first three letters.
pub(crate) fn weekday(ts: Ts) -> &'static str {
    // 1970-01-01 was a Thursday.
    ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"][ts.div_euclid(DAY).rem_euclid(7) as usize]
}

/// Under each day, a line an event; the next high-impact one is marked.
fn calendar_text(events: &[Event], now: Ts) -> String {
    let next = (events.iter()).position(|e| e.at >= now && e.impact == Impact::High);
    let mut text = String::new();
    let mut day = None;
    for (i, e) in events.iter().enumerate() {
        if day.replace(e.at.div_euclid(DAY)) != Some(e.at.div_euclid(DAY)) {
            text += &format!(
                "{}{} {}\n",
                ["", "\n"][usize::from(!text.is_empty())],
                weekday(e.at),
                fmt_date(e.at)
            );
        }
        let flag = library::region(e.region).0;
        let time = &fmt_ts(e.at)[11..];
        let mark = if Some(i) == next { "▶" } else { " " };
        let mut line = format!(
            "{mark} {time}  {flag:<2} {:<3}  {:<7}  {}",
            e.currency,
            e.impact.name(),
            e.title
        );
        if !e.forecast.is_empty() {
            line += &format!("  forecast {}", e.forecast);
        }
        if !e.previous.is_empty() {
            line += &format!("  previous {}", e.previous);
        }
        text += &line;
        text.push('\n');
    }
    if let Some(next) = next {
        let left = (events[next].at - now) / (60 * quantika_core::time::SECOND);
        text += &format!("\n▶ next high impact in {}h {:02}m", left / 60, left % 60);
    }
    text.trim_end().to_owned()
}

#[cfg(test)]
mod tests {
    use quantika_core::time::{HOUR, parse_date};

    use super::*;

    fn words(text: &str) -> Vec<String> {
        text.split_whitespace().map(str::to_owned).collect()
    }

    #[test]
    fn options_are_read_and_others_refused() {
        let args = words("US --region gb x");
        let (rest, [region]) = options(&args, ["--region"], "news").unwrap();
        assert_eq!((rest, region), (vec!["US", "x"], Some("gb")));
        assert!(
            options(&words("--region"), ["--region"], "news")
                .unwrap_err()
                .contains("what?")
        );
        let said = run_news(&words("--soon")).unwrap_err();
        assert_eq!(said, "news has no option --soon");
        assert!(
            run_news(&words("SPY --region US"))
                .unwrap_err()
                .starts_with("usage")
        );
        assert!(
            run_news(&words("--region XX"))
                .unwrap_err()
                .contains("no region XX")
        );
        assert!(
            run_economy(&words("XX"))
                .unwrap_err()
                .contains("no country XX")
        );
        assert!(
            run_curves(&words("US JP"))
                .unwrap_err()
                .starts_with("usage")
        );
        assert!(
            run_calendar(&words("--impact huge"))
                .unwrap_err()
                .contains("low, medium")
        );
    }

    #[test]
    fn the_calendar_is_by_day_with_the_next_that_matters_marked() {
        let at = |text| parse_date(text).unwrap();
        let event = |at, impact, title: &str| Event {
            at,
            region: "US",
            currency: "USD".into(),
            title: title.into(),
            impact,
            forecast: "0.3%".into(),
            previous: String::new(),
        };
        let events = [
            event(at("2026-12-22") + 13 * HOUR, Impact::High, "GDP"),
            event(at("2026-12-23") + 13 * HOUR, Impact::Low, "Claims"),
            event(at("2026-12-23") + 15 * HOUR, Impact::High, "CPI"),
        ];
        let text = calendar_text(&events, at("2026-12-23") + 12 * HOUR);
        let lines: Vec<_> = text.lines().collect();
        assert_eq!(lines[0], "Tue 2026-12-22");
        assert_eq!(lines[3], "Wed 2026-12-23");
        assert!(
            lines[5].starts_with("▶ 15:00  🇺🇸 USD  high     CPI  forecast 0.3%"),
            "{text}"
        );
        assert_eq!(*lines.last().unwrap(), "▶ next high impact in 3h 00m");
    }

    #[test]
    fn the_world_says_what_touches_what_and_which_layer_failed() {
        let day = parse_date("2026-12-24").unwrap();
        let hormuz = geo::Event {
            layer: Layer::Straits,
            at: day - 4 * DAY,
            lat: 26.3,
            lon: 56.86,
            country: "",
            place: "Strait of Hormuz",
            title: "Strait of Hormuz: 3.7 ships a day".into(),
            level: 0.9,
            link: String::new(),
            symbol: String::new(),
        };
        let asked = vec![
            (Layer::Straits, Ok(vec![hormuz; 9])),
            (Layer::War, Err("UCDP: offline".to_owned())),
        ];
        let text = world_text(&asked, false, day + HOUR);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines[0], "Straits, ships a day · IMF PortWatch");
        assert_eq!(
            words(lines[1]),
            words("4 d ago Strait of Hormuz: 3.7 ships a day")
        );
        assert_eq!(words(lines[2]), words("touches BZ=F CL=F TTF=F"));
        assert!(
            text.contains("and 1 more: quantika-cli world straits"),
            "{text}"
        );
        assert!(text.contains("couldn't be had: UCDP: offline"), "{text}");
        assert!(
            lines
                .last()
                .unwrap()
                .starts_with("What an event touches is an exposure")
        );
    }
}
