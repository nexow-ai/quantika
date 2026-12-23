//! Headlines: Google News's, of the world's business, a country's or a search, and Yahoo's of a
//! symbol. Both are RSS, read here without an XML library.

use quantika_core::Ts;
use quantika_core::time::{DAY, HOUR, MINUTE, SECOND, days_from_civil};

use crate::{escape, library, month_named};

/// A headline.
#[derive(Clone, Debug, PartialEq)]
pub struct Story {
    pub title: String,
    pub link: String,
    /// Who wrote it, or else where it is.
    pub source: String,
    pub at: Ts,
}

/// What the headlines are of.
#[derive(Clone, Debug, PartialEq)]
pub enum About {
    /// The world's business.
    World,
    /// A region of the library's: a country's business, or a venue's or a chain's coins.
    Region(String),
    /// A symbol, as the commands take it.
    Symbol(String),
    /// Anything, in Google News's way of searching.
    Search(String),
}

/// The countries Google News has an English edition of.
const EDITIONS: [&str; 12] = [
    "US", "GB", "IN", "AU", "NZ", "CA", "SG", "ZA", "IE", "PH", "NG", "KE",
];

fn google(path: &str, edition: &str) -> String {
    format!("https://news.google.com/rss/{path}hl=en-{edition}&gl={edition}&ceid={edition}:en")
}

fn search(text: &str) -> String {
    google(&format!("search?q={}&", escape(text)), "US")
}

/// The latest headlines `about` something, the newest first, with no title twice.
pub fn headlines(about: &About) -> Result<Vec<Story>, String> {
    let business = |edition| google("headlines/section/topic/BUSINESS?", edition);
    let url = match about {
        About::World => business("US"),
        About::Region(region) if EDITIONS.contains(&region.as_str()) => business(region),
        About::Region(region) => {
            let (_, name) = library::region(region);
            match library::countries().any(|country| country == region) {
                true if region == "EU" => search("eurozone (economy OR stocks OR markets) when:2d"),
                true => search(&format!(
                    "\"{name}\" (economy OR stocks OR markets) when:3d"
                )),
                false => search(&format!("\"{name}\" crypto when:2d")),
            }
        }
        About::Symbol(symbol) => return of_symbol(symbol),
        // Of the last week, unless it says.
        About::Search(text) if !text.contains("when:") => search(&format!("{text} when:7d")),
        About::Search(text) => search(text),
    };
    Ok(stories(&crate::text(&[&url], "Google News")?))
}

/// Yahoo's of a symbol it knows, or else Google's of its name.
fn of_symbol(symbol: &str) -> Result<Vec<Story>, String> {
    let name = library::find(symbol).map(|market| market.name);
    if !symbol.contains(':') {
        let url = format!(
            "https://feeds.finance.yahoo.com/rss/2.0/headline?s={}&region=US&lang=en-US",
            escape(symbol)
        );
        let found = stories(&crate::text(&[&url], "Yahoo")?);
        if !found.is_empty() || name.is_none() {
            return Ok(found);
        }
    }
    // A venue's symbol, BTCUSDT, says less than the library's name of it.
    let (_, bare) = symbol.split_once(':').unwrap_or(("", symbol));
    let text = format!("\"{}\" when:7d", name.unwrap_or(bare));
    Ok(stories(&crate::text(&[&search(&text)], "Google News")?))
}

/// The stories of an RSS feed's items, the newest first, with no title twice. Items with no
/// title or time are left out.
pub fn stories(rss: &str) -> Vec<Story> {
    let mut all: Vec<Story> = (rss.split("<item>").skip(1))
        .filter_map(|item| {
            let item = item.split("</item>").next()?;
            let mut title = tag(item, "title")?;
            let link = tag(item, "link").unwrap_or_default();
            let source = match tag(item, "source") {
                Some(source) => {
                    // Google's titles end with their source's name.
                    if let Some(cut) = title.strip_suffix(&format!(" - {source}")) {
                        title = cut.to_owned();
                    }
                    source
                }
                None => host(&link).to_owned(),
            };
            let at = rfc2822(&tag(item, "pubDate")?)?;
            Some(Story {
                title,
                link,
                source,
                at,
            })
            .filter(|story| !story.title.is_empty())
        })
        .collect();
    all.sort_by_key(|story| std::cmp::Reverse(story.at));
    let mut seen = std::collections::HashSet::new();
    all.retain(|story| seen.insert(story.title.to_lowercase()));
    all
}

/// The text of `item`'s first `<name>` element, its entities read and any CDATA unwrapped.
fn tag(item: &str, name: &str) -> Option<String> {
    let start = item.find(&format!("<{name}"))?;
    let rest = &item[start + name.len() + 1..];
    // `<source url="…">`, but not `<sourceUrl>`.
    if !rest.starts_with(['>', ' ']) {
        return tag(rest, name);
    }
    let body = &rest[rest.find('>')? + 1..];
    let body = &body[..body.find(&format!("</{name}>"))?];
    let body = body.trim();
    let body = (body
        .strip_prefix("<![CDATA[")
        .and_then(|b| b.strip_suffix("]]>")))
    .unwrap_or(body);
    Some(entities(body).trim().to_owned())
}

/// `text` with its character references read: `&amp;`, `&#39;`, `&#x2019;`.
fn entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let Some(end) = rest[..rest.len().min(12)].find(';') else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let name = &rest[1..end];
        let read = match name {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some(' '),
            _ => (name.strip_prefix("#x").or(name.strip_prefix("#X")))
                .map(|hex| u32::from_str_radix(hex, 16))
                .or(name.strip_prefix('#').map(str::parse))
                .and_then(Result::ok)
                .and_then(char::from_u32),
        };
        match read {
            Some(c) => {
                out.push(c);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// The host of a link, less its `www.`.
fn host(link: &str) -> &str {
    let rest = link.split_once("://").map_or(link, |(_, rest)| rest);
    let host = rest.split(['/', '?']).next().unwrap_or(rest);
    host.strip_prefix("www.").unwrap_or(host)
}

/// A time as RSS writes it: `Tue, 22 Dec 2026 23:02:00 GMT`, or with `+0000` or `-0500`.
fn rfc2822(text: &str) -> Option<Ts> {
    let text = text.split_once(',').map_or(text, |(_, rest)| rest);
    let parts: Vec<&str> = text.split_whitespace().collect();
    let [day, month, year, time, zone] = parts[..] else {
        return None;
    };
    let mut hms = time.split(':').map(|part| part.parse::<i64>().ok());
    let (hours, minutes) = (hms.next()??, hms.next()??);
    let seconds = hms.next().unwrap_or(Some(0))?;
    let offset = match zone {
        "GMT" | "UTC" | "UT" | "Z" => 0,
        _ => {
            let sign = match zone.as_bytes().first()? {
                b'+' => 1,
                b'-' => -1,
                _ => return None,
            };
            let digits: i64 = zone.get(1..5)?.parse().ok()?;
            sign * ((digits / 100) * HOUR + (digits % 100) * MINUTE)
        }
    };
    let days = days_from_civil(year.parse().ok()?, month_named(month)?, day.parse().ok()?);
    Some(days * DAY + hours * HOUR + minutes * MINUTE + seconds * SECOND - offset)
}

#[cfg(test)]
mod tests {
    use quantika_core::time::fmt_ts;

    use super::*;

    #[test]
    fn times_are_read_in_any_zone() {
        let at = |text| rfc2822(text).map(fmt_ts);
        assert_eq!(
            at("Tue, 22 Dec 2026 23:02:00 GMT").unwrap(),
            "2026-12-22 23:02"
        );
        assert_eq!(
            at("Tue, 22 Dec 2026 18:02:00 -0500").unwrap(),
            "2026-12-22 23:02"
        );
        assert_eq!(at("23 Dec 2026 01:02 +0200").unwrap(), "2026-12-22 23:02");
        assert_eq!(at("yesterday"), None);
    }

    #[test]
    fn character_references_are_read() {
        assert_eq!(
            entities("S&amp;P 500 &#8212; it&#x2019;s &quot;up&quot; & away &bogus;"),
            "S&P 500 — it’s \"up\" & away &bogus;"
        );
    }

    // Google's items and Yahoo's, as they came.
    const RSS: &str = r#"<?xml version="1.0"?><rss><channel><title>Business</title>
        <item><title>Stocks rise as Fed signals cuts - Reuters</title>
        <link>https://news.google.com/rss/articles/CBMi?oc=5</link><guid>1</guid>
        <pubDate>Tue, 22 Dec 2026 23:02:00 GMT</pubDate><description>&lt;a href=&quot;…&quot;&gt;</description>
        <source url="https://www.reuters.com">Reuters</source></item>
        <item><title><![CDATA[Apple &amp; the AI race]]></title>
        <link>https://www.fool.com/investing/2026/12/22/apple/</link>
        <pubDate>Wed, 23 Dec 2026 01:00:00 +0000</pubDate></item>
        <item><title>STOCKS RISE AS FED SIGNALS CUTS - CNBC</title><source url="https://cnbc.com">CNBC</source>
        <pubDate>Tue, 22 Dec 2026 20:00:00 GMT</pubDate></item>
        <item><title>No time</title></item>
        </channel></rss>"#;

    #[test]
    fn items_are_the_newest_first_and_once_each() {
        let got = stories(RSS);
        let titles: Vec<_> = got.iter().map(|story| story.title.as_str()).collect();
        assert_eq!(
            titles,
            ["Apple & the AI race", "Stocks rise as Fed signals cuts"]
        );
        assert_eq!(got[0].source, "fool.com");
        assert_eq!(got[1].source, "Reuters");
        assert_eq!(
            got[1].link,
            "https://news.google.com/rss/articles/CBMi?oc=5"
        );
        assert!(stories("<rss></rss>").is_empty());
    }
}
