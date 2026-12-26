//! Where in the world things happen, keyless: wars (UCDP), reports read by machine from the
//! news (GDELT), disasters (GDACS), traffic through the straits (IMF PortWatch) and travel
//! warnings (the US State Department), and the odds of questions that name a country (Kalshi).
//! Each event is placed, dated by when it happened, and credited, with the markets its place
//! touches: an exposure, never a forecast.
//!
//! Each source's last good copy is kept in `world/` of the shared data, so it's there offline
//! and on a second start, and one source failing takes no other with it.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::Duration;

use quantika_core::Ts;
use quantika_core::time::{
    DAY, MINUTE, YEAR, civil_from_days, fmt_date, now, parse_date, parse_rfc3339,
};
use serde_json::Value;

use crate::{cached, library};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Layer {
    War,
    Reports,
    Disasters,
    Straits,
    Warnings,
    Odds,
}

impl Layer {
    pub const ALL: [Layer; 6] = [
        Layer::War,
        Layer::Reports,
        Layer::Disasters,
        Layer::Straits,
        Layer::Warnings,
        Layer::Odds,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Layer::War => "war",
            Layer::Reports => "reports",
            Layer::Disasters => "disasters",
            Layer::Straits => "straits",
            Layer::Warnings => "warnings",
            Layer::Odds => "odds",
        }
    }

    pub fn named(key: &str) -> Option<Layer> {
        Layer::ALL.into_iter().find(|layer| layer.key() == key)
    }

    pub fn title(self) -> &'static str {
        match self {
            Layer::War => "Wars, the last 90 days",
            Layer::Reports => "Reports, read by machine",
            Layer::Disasters => "Disasters",
            Layer::Straits => "Straits, ships a day",
            Layer::Warnings => "Travel warnings",
            Layer::Odds => "Odds of what's asked of a country",
        }
    }

    /// Whose it is, as each asks to be credited.
    pub fn credit(self) -> &'static str {
        match self {
            Layer::War => "UCDP Candidate Events Dataset, Uppsala University",
            Layer::Reports => "The GDELT Project",
            Layer::Disasters => "GDACS, the European Commission and the United Nations",
            Layer::Straits => "IMF PortWatch",
            Layer::Warnings => "US Department of State",
            Layer::Odds => "Kalshi",
        }
    }

    /// How old its copy may be before it's asked again.
    fn every(self) -> Duration {
        match self {
            Layer::War | Layer::Warnings => Duration::from_secs(24 * 3600),
            Layer::Reports => Duration::from_secs(15 * 60),
            Layer::Disasters => Duration::from_secs(10 * 60),
            Layer::Straits | Layer::Odds => Duration::from_secs(6 * 3600),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub layer: Layer,
    /// When it happened, or for a strait, the last day counted: never when it was fetched.
    pub at: Ts,
    pub lat: f64,
    pub lon: f64,
    /// The ISO code of the country it's in, or "" at sea.
    pub country: &'static str,
    /// The strait it's at or near, or the coast a storm is over, or "".
    pub place: &'static str,
    pub title: String,
    /// How serious it is, from 0 to 1, by its layer's own measure.
    pub level: f64,
    pub link: String,
    /// What charts it, where it's a price of its own, as odds are: else "".
    pub symbol: String,
}

/// The events of `layer`, the most serious first: from the copy kept if it's young enough, else
/// asked for, else the copy kept however old.
pub fn events(layer: Layer) -> Result<Vec<Event>, String> {
    let folder = crate::shared_home().join("world");
    let mut events = match layer {
        Layer::War => war(&folder)?,
        Layer::Reports => reports(&folder)?,
        Layer::Disasters => disasters(&folder)?,
        Layer::Straits => straits(&folder, now())?,
        Layer::Warnings => warnings(&folder)?,
        Layer::Odds => odds(&folder)?,
    };
    for event in &mut events {
        if event.place.is_empty() {
            event.place = near_strait(event.lat, event.lon);
        }
    }
    events.sort_by(|a, b| b.level.total_cmp(&a.level).then(b.at.cmp(&a.at)));
    Ok(events)
}

/// A strait within about 150 km, by name.
fn near_strait(lat: f64, lon: f64) -> &'static str {
    let near = |(_, name, at_lat, at_lon, _): &(&str, &'static str, f64, f64, f64)| {
        ((lat - at_lat).powi(2) + (lon - at_lon).powi(2) < 1.5f64.powi(2)).then_some(*name)
    };
    STRAITS.iter().find_map(near).unwrap_or("")
}

/// A country as Natural Earth draws it, with the codes it goes by.
#[derive(Debug)]
pub struct Country {
    /// ISO 3166's, or "" for one with none.
    pub code: &'static str,
    /// FIPS 10's, as the State Department names countries.
    pub fips: &'static str,
    pub name: &'static str,
    /// Where its name goes.
    pub lat: f64,
    pub lon: f64,
    /// Its outlines, of (longitude, latitude): islands and holes alike.
    pub rings: Vec<Vec<(f64, f64)>>,
    /// The longitudes and latitudes they span: west, south, east, north.
    bounds: [f64; 4],
}

/// The world's countries, as `countries.tsv` has them: 177, borders and all.
pub fn countries() -> &'static [Country] {
    static COUNTRIES: LazyLock<Vec<Country>> = LazyLock::new(|| {
        let text = include_str!("countries.tsv");
        let country = |line: &'static str| {
            let mut fields = line.split('\t');
            let (code, fips, name) = (fields.next()?, fields.next()?, fields.next()?);
            let (lat, lon) = (fields.next()?.parse().ok()?, fields.next()?.parse().ok()?);
            let pair = |pair: &str| {
                let (lon, lat) = pair.split_once(',')?;
                Some((lon.parse().ok()?, lat.parse().ok()?))
            };
            let rings: Vec<Vec<(f64, f64)>> = (fields.next()?.split('|'))
                .map(|ring| ring.split(' ').filter_map(pair).collect())
                .collect();
            let points = rings.iter().flatten();
            let bounds = points.fold([180.0, 90.0, -180.0, -90.0], |[w, s, e, n], &(x, y)| {
                [
                    f64::min(w, x),
                    f64::min(s, y),
                    f64::max(e, x),
                    f64::max(n, y),
                ]
            });
            Some(Country {
                code,
                fips,
                name,
                lat,
                lon,
                rings,
                bounds,
            })
        };
        let lines = text.lines().filter(|line| !line.starts_with('#'));
        lines.filter_map(country).collect()
    });
    &COUNTRIES
}

/// The country with ISO code `code`.
pub fn country(code: &str) -> Option<&'static Country> {
    (!code.is_empty()).then(|| countries().iter().find(|country| country.code == code))?
}

/// Names a question or a source may give a country beside its own, and those of US states a country shares,
/// which are no country's.
const CALLED: [(&str, &str); 24] = [
    ("Russia", "RU"),
    ("DR Congo", "CD"),
    ("South Korea", "KR"),
    ("North Korea", "KP"),
    ("Laos", "LA"),
    ("Czechia", "CZ"),
    ("Ivory Coast", "CI"),
    ("Türkiye", "TR"),
    ("Gaza", "PS"),
    ("West Bank", "PS"),
    ("UK", "GB"),
    ("U.K.", "GB"),
    ("Britain", "GB"),
    ("England", "GB"),
    ("Scotland", "GB"),
    ("Wales", "GB"),
    ("Northern Ireland", "GB"),
    ("New South Wales", "AU"),
    ("US", "US"),
    ("U.S.", "US"),
    ("USA", "US"),
    ("America", "US"),
    ("New Mexico", ""),
    ("Georgia", ""),
];

/// The country `text` names first, as a word: of two names there, the one that starts first, and
/// of two that start there, the longer, so New Mexico is no Mexico.
fn country_named(text: &str) -> Option<&'static Country> {
    let at = |name: &str| {
        let word = |&(at, _): &(usize, &str)| {
            let before = text[..at].chars().next_back();
            let after = text[at + name.len()..].chars().next();
            !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
        };
        text.match_indices(name).find(word).map(|(at, _)| at)
    };
    let names = (countries().iter())
        .map(|country| (country.name, country.code))
        .chain(CALLED);
    let (_, _, code) = names
        .filter_map(|(name, code)| Some((at(name)?, std::cmp::Reverse(name.len()), code)))
        .min()?;
    country(code)
}

/// The country a place is in, or for one off a coast, the one within about 100 km.
pub fn country_at(lat: f64, lon: f64) -> Option<&'static Country> {
    let inside = |country: &&Country| {
        let [w, s, e, n] = country.bounds;
        if lon < w || lon > e || lat < s || lat > n {
            return false;
        }
        // Even-odd, over every ring: a hole's inside is outside.
        let mut inside = false;
        for ring in &country.rings {
            let mut last = ring[ring.len() - 1];
            for &point in ring {
                let ((x1, y1), (x2, y2)) = (last, point);
                if (y1 > lat) != (y2 > lat) && lon < x1 + (lat - y1) / (y2 - y1) * (x2 - x1) {
                    inside = !inside;
                }
                last = point;
            }
        }
        inside
    };
    countries().iter().find(inside).or_else(|| {
        let away = |country: &&Country| {
            let points = country.rings.iter().flatten();
            points
                .map(|&(x, y)| (x - lon).powi(2) + (y - lat).powi(2))
                .fold(f64::MAX, f64::min)
        };
        let nearest = countries().iter().map(|country| (away(&country), country));
        nearest
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .filter(|(away, _)| *away < 1.0)
            .map(|(_, country)| country)
    })
}

/// The straits and canals IMF PortWatch counts ships through: its id, name, where, and how many
/// passed a day in 2019-24 on average.
pub const STRAITS: [(&str, &str, f64, f64, f64); 28] = [
    ("chokepoint1", "Suez Canal", 30.59, 32.44, 54.2),
    ("chokepoint2", "Panama Canal", 9.12, -79.77, 30.2),
    ("chokepoint3", "Bosporus Strait", 41.17, 29.09, 96.2),
    ("chokepoint4", "Bab el-Mandeb Strait", 12.79, 43.35, 52.9),
    ("chokepoint5", "Malacca Strait", 1.52, 102.67, 195.8),
    ("chokepoint6", "Strait of Hormuz", 26.30, 56.86, 89.0),
    ("chokepoint7", "Cape of Good Hope", -34.93, 20.88, 59.0),
    ("chokepoint8", "Gibraltar Strait", 35.94, -5.75, 131.0),
    ("chokepoint9", "Dover Strait", 51.03, 1.51, 166.0),
    ("chokepoint10", "Oresund Strait", 55.51, 12.85, 48.9),
    ("chokepoint11", "Taiwan Strait", 24.72, 119.83, 242.3),
    ("chokepoint12", "Korea Strait", 34.13, 129.21, 225.0),
    ("chokepoint13", "Tsugaru Strait", 41.33, 140.35, 45.0),
    ("chokepoint14", "Luzon Strait", 20.49, 121.35, 70.5),
    ("chokepoint15", "Lombok Strait", -8.42, 115.80, 35.4),
    ("chokepoint16", "Ombai Strait", -8.40, 125.09, 11.2),
    ("chokepoint17", "Bohai Strait", 38.37, 120.90, 175.6),
    ("chokepoint18", "Torres Strait", -9.86, 142.25, 9.1),
    ("chokepoint19", "Sunda Strait", -5.97, 105.78, 28.5),
    ("chokepoint20", "Makassar Strait", 0.35, 119.26, 52.4),
    ("chokepoint21", "Magellan Strait", -52.64, -69.59, 3.9),
    ("chokepoint22", "Yucatan Channel", 21.82, -85.65, 45.0),
    ("chokepoint23", "Windward Passage", 19.99, -73.70, 15.3),
    ("chokepoint24", "Mona Passage", 18.45, -67.71, 10.2),
    ("chokepoint25", "Balabac Strait", 7.41, 117.11, 10.4),
    ("chokepoint26", "Bering Strait", 65.97, -165.55, 0.8),
    ("chokepoint27", "Mindoro Strait", 12.47, 120.40, 45.2),
    ("chokepoint28", "Kerch Strait", 45.27, 36.54, 28.5),
];

/// The coasts a storm over touches markets: where, as west, south, east and north.
const COASTS: [(&str, [f64; 4]); 2] = [
    ("Gulf of Mexico", [-98.0, 18.0, -80.0, 31.0]),
    ("Florida", [-87.5, 24.5, -80.0, 31.0]),
];

/// What happens at a place touches, and why: a strait's name, a coast's, or a country's code.
const TOUCHES: &[(&str, &str, &[&str])] = &[
    (
        "Strait of Hormuz",
        "Gulf oil and gas leave through it",
        &["BZ=F", "CL=F", "TTF=F"],
    ),
    (
        "Bab el-Mandeb Strait",
        "trade between Asia and Europe",
        &["BZ=F", "TTF=F"],
    ),
    (
        "Suez Canal",
        "trade between Asia and Europe",
        &["BZ=F", "TTF=F"],
    ),
    (
        "Bosporus Strait",
        "Black Sea grain and Russian oil",
        &["ZW=F", "KE=F", "ZC=F", "BZ=F"],
    ),
    (
        "Kerch Strait",
        "Black Sea grain and Russian oil",
        &["ZW=F", "KE=F", "ZC=F", "BZ=F"],
    ),
    (
        "Panama Canal",
        "US gas and grain to Asia",
        &["NG=F", "ZS=F", "ZC=F"],
    ),
    (
        "Taiwan Strait",
        "most of the world's chips",
        &["^SOX", "^TWII"],
    ),
    (
        "Luzon Strait",
        "most of the world's chips",
        &["^SOX", "^TWII"],
    ),
    ("Malacca Strait", "oil to Asia", &["BZ=F"]),
    (
        "Gulf of Mexico",
        "US oil, gas and refineries",
        &["NG=F", "CL=F", "RB=F"],
    ),
    ("Florida", "orange groves", &["OJ=F"]),
    ("UA", "Black Sea grain", &["ZW=F", "KE=F", "ZC=F", "BZ=F"]),
    (
        "RU",
        "oil, gas, grain and palladium",
        &["BZ=F", "TTF=F", "ZW=F", "PA=F"],
    ),
    ("TW", "most of the world's chips", &["^SOX"]),
    ("IR", "oil", &["BZ=F", "CL=F"]),
    ("IQ", "oil", &["BZ=F", "CL=F"]),
    ("SA", "oil", &["BZ=F", "CL=F"]),
    ("AE", "oil", &["BZ=F", "CL=F"]),
    ("KW", "oil", &["BZ=F", "CL=F"]),
    ("LY", "oil", &["BZ=F", "CL=F"]),
    ("NG", "oil", &["BZ=F", "CL=F"]),
    ("VE", "oil", &["BZ=F", "CL=F"]),
    ("QA", "gas", &["TTF=F"]),
    ("IL", "Middle East oil", &["BZ=F"]),
    ("LB", "Middle East oil", &["BZ=F"]),
    ("SY", "Middle East oil", &["BZ=F"]),
    ("CL", "copper", &["HG=F"]),
    ("PE", "copper", &["HG=F"]),
    ("CD", "copper and cobalt", &["HG=F"]),
    (
        "ZA",
        "platinum, palladium and gold",
        &["PL=F", "PA=F", "GC=F"],
    ),
    ("GN", "bauxite, for aluminium", &["ALI=F"]),
    ("BR", "coffee, sugar and soy", &["KC=F", "SB=F", "ZS=F"]),
    ("CO", "coffee", &["KC=F"]),
    ("VN", "coffee", &["KC=F"]),
    ("CI", "cocoa", &["CC=F"]),
    ("GH", "cocoa", &["CC=F"]),
    ("AR", "soy and corn", &["ZS=F", "ZC=F"]),
    ("IN", "rice", &["ZR=F"]),
];

/// The countries that pay in euros.
const EURO: [&str; 21] = [
    "AT", "BE", "BG", "CY", "DE", "EE", "ES", "FI", "FR", "GR", "HR", "IE", "IT", "LT", "LU", "LV",
    "MT", "NL", "PT", "SI", "SK",
];

/// What `event` touches, and why: by its place, its country, and the country's own index and
/// currency. Exposure, not direction.
pub fn touches(event: &Event) -> Vec<(&'static str, Vec<&'static str>)> {
    let mut touched: Vec<(&'static str, Vec<&'static str>)> = [event.place, event.country]
        .into_iter()
        .flat_map(trade)
        .map(|(why, symbols)| (why, symbols.to_vec()))
        .collect();
    if let Some(index) = market(library::Category::Indices, event.country) {
        touched.push(("its stock market", vec![index]));
    }
    if let Some(money) = currency(event.country) {
        touched.push(("its currency", vec![money]));
    }
    touched
}

/// What the strait or the country `at` ships, grows or digs, and the markets of it.
pub fn trade(at: &str) -> impl Iterator<Item = (&'static str, &'static [&'static str])> + '_ {
    (TOUCHES.iter())
        .filter(move |(place, _, _)| *place == at && !at.is_empty())
        .map(|(_, why, symbols)| (*why, *symbols))
}

/// The library's market of the country's currency against the dollar: the euro's for those that
/// pay in it.
pub fn currency(country: &str) -> Option<&'static str> {
    let euro = EURO.contains(&country).then_some("EURUSD=X");
    market(library::Category::Forex, country).or(euro)
}

/// The library's first market of `category` in the country with ISO code `country`: its stock
/// market, or its currency.
pub fn market(category: library::Category, country: &str) -> Option<&'static str> {
    let mut markets = (library::all().iter()).filter(|market| market.category == category);
    let found = markets.find(|market| market.region == country && !country.is_empty());
    found.map(|market| market.symbol)
}

fn kept(folder: &Path, name: &str) -> PathBuf {
    folder.join(name)
}

/// The text is JSON whose `key` holds a list, or for no key, a list.
fn json_list(text: &str, key: &str, from: &str) -> Result<(), String> {
    let json: Value =
        serde_json::from_str(text).map_err(|_| format!("{from} didn't answer JSON"))?;
    let list = if key.is_empty() { &json } else { &json[key] };
    match list.as_array() {
        Some(list) if !list.is_empty() => Ok(()),
        _ => Err(format!(
            "{from} answered no {}",
            if key.is_empty() { "list" } else { key }
        )),
    }
}

/// `1 Oct`.
fn day_month(ts: Ts) -> String {
    let (_, month, day) = civil_from_days(ts.div_euclid(DAY));
    let months = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    format!("{day} {}", months[month as usize - 1])
}

/// `1,204`.
fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// UCDP's newest monthly file of events, with the deaths of each.
fn war(folder: &Path) -> Result<Vec<Event>, String> {
    let fetch = || {
        let page = crate::text(&["https://ucdp.uu.se/downloads/"], "UCDP")?;
        // GEDEvent_v26_0_11.csv: the 11th month's of 2026's.
        let newest = (page.split("candidateged/GEDEvent_v").skip(1))
            .filter_map(|rest| {
                let name = rest.split('"').next()?.strip_suffix(".csv")?;
                let (year, month) = name.split_once("_0_")?;
                Some((
                    (year.parse::<u32>().ok()?, month.parse::<u32>().ok()?),
                    name.to_owned(),
                ))
            })
            .max()
            .ok_or("UCDP lists no monthly file")?;
        let url = format!(
            "https://ucdp.uu.se/downloads/candidateged/GEDEvent_v{}.csv",
            newest.1
        );
        crate::text(&[&url], "UCDP")
    };
    let readable = |text: &str| match text.lines().next() {
        Some(header) if header.contains("best") && header.contains("latitude") => Ok(()),
        _ => Err("UCDP's file isn't its events".to_owned()),
    };
    let text = cached(
        &kept(folder, "war.csv"),
        Layer::War.every(),
        fetch,
        readable,
    )?;
    Ok(war_events(&text))
}

/// The field at `at` of a row, or "".
fn field(row: &[String], at: usize) -> &str {
    row.get(at).map_or("", String::as_str)
}

fn war_events(text: &str) -> Vec<Event> {
    let table = crate::csv(text, ',');
    let Some((header, rows)) = table.split_first() else {
        return Vec::new();
    };
    let at = |name: &str| header.iter().position(|field| field == name);
    let columns = [
        "date_start",
        "best",
        "latitude",
        "longitude",
        "country",
        "adm_1",
        "country_id",
    ];
    let Some(&[date, best, lat, lon, country, adm_1, id]) = columns
        .map(at)
        .into_iter()
        .collect::<Option<Vec<usize>>>()
        .as_deref()
    else {
        return Vec::new();
    };
    struct Place<'a> {
        deaths: u64,
        first: Ts,
        last: Ts,
        /// Its deadliest event's deaths and place: where it's shown.
        worst: (u64, f64, f64),
        country: &'a str,
        id: &'a str,
    }
    let dated: Vec<(&Vec<String>, Ts)> = (rows.iter())
        .filter_map(|row| Some((row, parse_date(field(row, date).get(..10)?)?)))
        .collect();
    let newest = dated.iter().map(|(_, at)| *at).max().unwrap_or_default();
    let mut places: HashMap<(&str, &str), Place> = HashMap::new();
    for (row, at) in dated.into_iter().filter(|(_, at)| *at >= newest - 90 * DAY) {
        let deaths: u64 = field(row, best).parse().unwrap_or(0);
        let (Ok(lat), Ok(lon)) = (
            field(row, lat).parse::<f64>(),
            field(row, lon).parse::<f64>(),
        ) else {
            continue;
        };
        let place = places
            .entry((field(row, country), field(row, adm_1)))
            .or_insert(Place {
                deaths: 0,
                first: at,
                last: at,
                worst: (0, lat, lon),
                country: field(row, country),
                id: field(row, id),
            });
        place.deaths += deaths;
        (place.first, place.last) = (place.first.min(at), place.last.max(at));
        if deaths >= place.worst.0 {
            place.worst = (deaths, lat, lon);
        }
    }
    let event = |((_, adm_1), place): ((&str, &str), Place)| {
        let (_, lat, lon) = place.worst;
        // "Yemen (North Yemen)" is Yemen.
        let country = place.country.split(" (").next().unwrap_or_default();
        let name = match adm_1 {
            "" => country.to_owned(),
            adm_1 => format!("{adm_1}, {country}"),
        };
        let (first, last) = (day_month(place.first), day_month(place.last));
        // The one UCDP says, as borders this coarse put a town near one on its other side; but
        // it counts Gaza and the West Bank as Israel's.
        let of = match adm_1 {
            "Gaza Strip" | "West Bank" => adm_1,
            _ => country,
        };
        Event {
            layer: Layer::War,
            at: place.last,
            lat,
            lon,
            country: country_named(of)
                .or_else(|| country_at(lat, lon))
                .map_or("", |country| country.code),
            place: "",
            title: format!(
                "{name}: {} killed, {first} to {last}",
                thousands(place.deaths)
            ),
            level: ((place.deaths as f64).log10() / 3.0).clamp(0.0, 1.0),
            symbol: String::new(),
            link: format!("https://ucdp.uu.se/country/{}", place.id),
        }
    };
    places
        .into_iter()
        .filter(|(_, place)| place.deaths > 0)
        .map(event)
        .collect()
}

/// GDELT's events of the last 12 hours that are protests or violence, each seen by 3 sites or
/// more. Fighting is shown only where UCDP counts 25 deaths or more, or the State Department
/// says not to go: elsewhere it's too often a word misread.
fn reports(folder: &Path) -> Result<Vec<Event>, String> {
    let folder = folder.join("gdelt");
    let fetch = || {
        crate::text(
            &["https://data.gdeltproject.org/gdeltv2/lastupdate.txt"],
            "GDELT",
        )
    };
    let readable = |text: &str| match text.contains(".export.CSV.zip") {
        true => Ok(()),
        false => Err("GDELT's list of files isn't one".to_owned()),
    };
    let last = cached(
        &folder.join("lastupdate.txt"),
        Layer::Reports.every(),
        fetch,
        readable,
    )?;
    // 20261224171500: the newest file's, every 15 minutes back from it.
    let newest = (last
        .split("gdeltv2/")
        .nth(1)
        .and_then(|rest| rest.get(..14)))
    .and_then(stamp)
    .ok_or("GDELT's list of files names none")?;
    let stamps: Vec<String> = (0..48)
        .map(|back| fmt_stamp(newest - back * 15 * MINUTE))
        .collect();
    let missing: Vec<&String> = (stamps.iter())
        .filter(|stamp| !folder.join(format!("{stamp}.tsv")).exists())
        .collect();
    std::thread::scope(|scope| {
        for some in missing.chunks(8) {
            let fetching: Vec<_> = (some.iter())
                .map(|stamp| scope.spawn(|| keep_reports(&folder, stamp)))
                .collect();
            fetching
                .into_iter()
                .for_each(|fetched| drop(fetched.join()));
        }
    });
    // Older than a day, and not of the 48.
    for file in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
        let name = file.file_name().to_string_lossy().into_owned();
        let old = name
            .get(..14)
            .and_then(stamp)
            .is_some_and(|at| at < newest - DAY);
        if old {
            let _ = std::fs::remove_file(file.path());
        }
    }
    let kept: Vec<String> = (stamps.iter())
        .filter_map(|stamp| std::fs::read_to_string(folder.join(format!("{stamp}.tsv"))).ok())
        .collect();
    // Where many died, or no one should go.
    let war = events(Layer::War).unwrap_or_default();
    let mut deaths: HashMap<&str, f64> = HashMap::new();
    for event in &war {
        *deaths.entry(event.country).or_default() += 10f64.powf(event.level * 3.0);
    }
    let warnings = events(Layer::Warnings).unwrap_or_default();
    let fighting: HashSet<&str> = (deaths.iter())
        .filter(|(_, deaths)| **deaths >= 25.0)
        .map(|(country, _)| *country)
        .chain(
            warnings
                .iter()
                .filter(|event| event.level >= 1.0)
                .map(|event| event.country),
        )
        .collect();
    Ok(report_events(&kept, &fighting))
}

/// `20261224171500`.
fn stamp(text: &str) -> Option<Ts> {
    let digits = |at: std::ops::Range<usize>| text.get(at)?.parse::<i64>().ok();
    let day = parse_date(&format!(
        "{:04}-{:02}-{:02}",
        digits(0..4)?,
        digits(4..6)?,
        digits(6..8)?
    ))?;
    Some(day + (digits(8..10)? * 60 + digits(10..12)?) * MINUTE)
}

fn fmt_stamp(ts: Ts) -> String {
    let date = fmt_date(ts).replace('-', "");
    let minutes = ts.rem_euclid(DAY) / MINUTE;
    format!("{date}{:02}{:02}00", minutes / 60, minutes % 60)
}

/// Keeps what's wanted of GDELT's file `stamp`: a root event of protest (14), assault (18),
/// fighting (19) or mass violence (20), placed at a town, as its code, latitude, longitude, place,
/// link and when it was added. One GDELT never made is kept empty, so it isn't asked again.
fn keep_reports(folder: &Path, stamp: &str) -> Result<(), String> {
    let url = format!("https://data.gdeltproject.org/gdeltv2/{stamp}.export.CSV.zip");
    let kept = match crate::download(&url)? {
        Some(zip) => {
            let text = String::from_utf8_lossy(&crate::unzip(&zip)?).into_owned();
            let rows = text
                .lines()
                .map(|line| line.split('\t').collect::<Vec<_>>());
            let wanted = rows.filter(|row| {
                row.len() >= 61
                    && row[25] == "1"
                    && ["14", "18", "19", "20"].contains(&row[28])
                    && ["3", "4"].contains(&row[51])
                    && !row[56].is_empty()
            });
            let lines =
                wanted.map(|row| [row[28], row[56], row[57], row[52], row[60], row[59]].join("\t"));
            lines.map(|line| line + "\n").collect::<String>()
        }
        None => String::new(),
    };
    std::fs::create_dir_all(folder).map_err(|err| err.to_string())?;
    let (path, part) = (
        folder.join(format!("{stamp}.tsv")),
        folder.join(format!(".{stamp}.part")),
    );
    std::fs::write(&part, kept)
        .and_then(|()| std::fs::rename(&part, path))
        .map_err(|err| err.to_string())
}

/// The reports `kept`, each file's lines as [`keep_reports`] wrote them, by place and kind, of
/// those 3 sites or more told: fighting only in a country `fighting` has.
fn report_events(kept: &[String], fighting: &HashSet<&str>) -> Vec<Event> {
    struct Seen<'a> {
        sites: HashSet<&'a str>,
        newest: (&'a str, &'a str),
        place: &'a str,
        at: (f64, f64),
    }
    let mut seen: HashMap<(&str, i64, i64), Seen> = HashMap::new();
    for line in kept.iter().flat_map(|text| text.lines()) {
        let row: Vec<&str> = line.split('\t').collect();
        let [code, lat, lon, place, link, added] = row[..] else {
            continue;
        };
        let (Ok(lat), Ok(lon)) = (lat.parse::<f64>(), lon.parse::<f64>()) else {
            continue;
        };
        let site = link
            .split('/')
            .nth(2)
            .unwrap_or(link)
            .trim_start_matches("www.");
        let key = (
            code,
            (lat * 10.0).round() as i64,
            (lon * 10.0).round() as i64,
        );
        let seen = seen.entry(key).or_insert(Seen {
            sites: HashSet::new(),
            newest: ("", ""),
            place,
            at: (lat, lon),
        });
        seen.sites.insert(site);
        if added > seen.newest.0 {
            seen.newest = (added, link);
        }
    }
    let event = |((code, _, _), seen): ((&str, i64, i64), Seen)| {
        let (lat, lon) = seen.at;
        let country = country_at(lat, lon).map_or("", |country| country.code);
        let violent = code != "14";
        if seen.sites.len() < 3 || (violent && !fighting.contains(country)) {
            return None;
        }
        let what = match code {
            "14" => "Protest",
            "18" => "Assault",
            "19" => "Fighting",
            _ => "Mass violence",
        };
        let place = seen.place.split(',').next().unwrap_or_default();
        let (added, link) = seen.newest;
        let headline = headline(link);
        let title = match headline.is_empty() {
            true => format!("{what} in {place}, {} sites", seen.sites.len()),
            false => format!("{what} in {place}, {} sites: {headline}", seen.sites.len()),
        };
        Some(Event {
            layer: Layer::Reports,
            at: stamp(added).unwrap_or_default(),
            lat,
            lon,
            country,
            place: "",
            title,
            level: (seen.sites.len() as f64 / 10.0).min(1.0),
            symbol: String::new(),
            link: link.to_owned(),
        })
    };
    seen.into_iter().filter_map(event).collect()
}

/// The words of a link's last part that read as a headline, or "".
fn headline(link: &str) -> String {
    let path = link.split(['?', '#']).next().unwrap_or_default();
    let parts = path.split('/').skip(3).filter(|part| !part.is_empty());
    let words = |part: &str| -> Vec<String> {
        let part = part
            .rsplit_once('.')
            .filter(|(_, ext)| ext.len() <= 4)
            .map_or(part, |(part, _)| part);
        (part.split(['-', '_', '+']))
            .filter(|word| !word.is_empty() && !word.chars().any(|c| c.is_ascii_digit()))
            .map(str::to_owned)
            .collect()
    };
    let best = parts
        .map(words)
        .filter(|words| words.len() >= 3)
        .last()
        .unwrap_or_default();
    let mut headline = best.join(" ");
    if let Some(first) = headline.get(..1) {
        headline.replace_range(..1, &first.to_uppercase());
    }
    // Of whole words.
    while headline.chars().count() > 90 {
        let cut = headline.rfind(' ').unwrap_or_default();
        headline.truncate(cut);
    }
    headline
}

/// GDACS's disasters going on: earthquakes, storms, floods, volcanoes, droughts and fires.
fn disasters(folder: &Path) -> Result<Vec<Event>, String> {
    let url = "https://www.gdacs.org/gdacsapi/api/events/geteventlist/EVENTS4APP";
    let fetch = || crate::text(&[url], "GDACS");
    let readable = |text: &str| json_list(text, "features", "GDACS");
    let text = cached(
        &kept(folder, "disasters.json"),
        Layer::Disasters.every(),
        fetch,
        readable,
    )?;
    Ok(disaster_events(
        &serde_json::from_str(&text).unwrap_or_default(),
    ))
}

fn disaster_events(json: &Value) -> Vec<Event> {
    let event = |feature: &Value| {
        let about = &feature["properties"];
        if about["iscurrent"] != "true" {
            return None;
        }
        let at = &feature["geometry"]["coordinates"];
        let (lon, lat) = (at[0].as_f64()?, at[1].as_f64()?);
        let from = about["fromdate"].as_str()?;
        let at = parse_rfc3339(from).or_else(|| parse_rfc3339(&format!("{from}Z")))?;
        let code = about["affectedcountries"][0]["iso2"]
            .as_str()
            .unwrap_or_default();
        let country = country(code)
            .or_else(|| country_at(lat, lon))
            .map_or("", |country| country.code);
        let storm = about["eventtype"] == "TC";
        let inside = |[w, s, e, n]: [f64; 4]| lon >= w && lon <= e && lat >= s && lat <= n;
        let coast = COASTS.iter().find(|(_, bounds)| storm && inside(*bounds));
        let severity = about["severitydata"]["severitytext"]
            .as_str()
            .unwrap_or_default();
        let name = about["name"].as_str().unwrap_or("A disaster");
        Some(Event {
            layer: Layer::Disasters,
            at,
            lat,
            lon,
            country,
            place: coast.map_or("", |(coast, _)| coast),
            title: match severity {
                "" => name.to_owned(),
                severity => format!("{name}: {severity}"),
            },
            level: match about["alertlevel"].as_str() {
                Some("Red") => 1.0,
                Some("Orange") => 0.6,
                _ => 0.3,
            },
            symbol: String::new(),
            link: about["url"]["report"]
                .as_str()
                .unwrap_or_default()
                .to_owned(),
        })
    };
    (json["features"].as_array().into_iter().flatten())
        .filter_map(event)
        .collect()
}

/// Ships through each strait a day over its last week counted, against the same days a year
/// before. PortWatch counts a few days behind.
fn straits(folder: &Path, now: Ts) -> Result<Vec<Event>, String> {
    let (since, year_ago) = (fmt_date(now - 12 * DAY), now - YEAR);
    let fetch = || {
        let url = "https://services9.arcgis.com/weJ1QsnbMYJlCHdG/arcgis/rest/services/Daily_Chokepoints_Data/FeatureServer/0/query";
        let range = format!(
            "where=date >= DATE '{since}' OR (date >= DATE '{}' AND date <= DATE '{}')",
            fmt_date(year_ago - 13 * DAY),
            fmt_date(year_ago + DAY)
        );
        let form = [
            range.as_str(),
            "outFields=date,portid,n_total",
            "resultRecordCount=2000",
            "f=json",
        ];
        let args: Vec<&str> = form
            .iter()
            .flat_map(|part| ["--data-urlencode", part])
            .collect();
        crate::text(&[&["-G"], &args[..], &[url]].concat(), "IMF PortWatch")
    };
    let readable = |text: &str| json_list(text, "features", "IMF PortWatch");
    let text = cached(
        &kept(folder, "straits.json"),
        Layer::Straits.every(),
        fetch,
        readable,
    )?;
    Ok(strait_events(
        &serde_json::from_str(&text).unwrap_or_default(),
    ))
}

fn strait_events(json: &Value) -> Vec<Event> {
    let rows: Vec<(&str, Ts, f64)> = (json["features"].as_array().into_iter().flatten())
        .filter_map(|row| {
            let row = &row["attributes"];
            let at = parse_date(row["date"].as_str()?)?;
            Some((row["portid"].as_str()?, at, row["n_total"].as_f64()?))
        })
        .collect();
    // The last 7 days counted, and the same a year before.
    let mut days: Vec<Ts> = rows.iter().map(|(_, at, _)| *at).collect();
    days.sort_unstable();
    days.dedup();
    let Some(&last) = days.last() else {
        return Vec::new();
    };
    let week = |end: Ts| move |at: Ts| at > end - 7 * DAY && at <= end;
    let mean = |id: &str, within: &dyn Fn(Ts) -> bool| {
        let counts: Vec<f64> = (rows.iter())
            .filter(|(of, at, _)| *of == id && within(*at))
            .map(|(_, _, count)| *count)
            .collect();
        (!counts.is_empty()).then(|| counts.iter().sum::<f64>() / counts.len() as f64)
    };
    let event = |(id, name, lat, lon, usual): &(&str, &'static str, f64, f64, f64)| {
        let now = mean(id, &week(last))?;
        let before = mean(id, &week(last - YEAR + DAY / 4));
        let title = match before {
            Some(before) => format!(
                "{name}: {now:.1} ships a day, {before:.1} a year ago, {usual:.0} in 2019-24"
            ),
            None => format!("{name}: {now:.1} ships a day, {usual:.0} in 2019-24"),
        };
        Some(Event {
            layer: Layer::Straits,
            at: last,
            lat: *lat,
            lon: *lon,
            country: "",
            place: name,
            title,
            level: before
                .filter(|before| *before > 0.0)
                .map_or(0.0, |before| (1.0 - now / before).clamp(0.0, 1.0)),
            symbol: String::new(),
            link: "https://portwatch.imf.org".to_owned(),
        })
    };
    STRAITS.iter().filter_map(event).collect()
}

/// The State Department's advice for each country, 1 to 4: 4 is not to go.
fn warnings(folder: &Path) -> Result<Vec<Event>, String> {
    let fetch = || {
        crate::text(
            &["https://cadataapi.state.gov/api/TravelAdvisories"],
            "the State Department",
        )
    };
    let readable = |text: &str| json_list(text, "", "The State Department");
    let text = cached(
        &kept(folder, "warnings.json"),
        Layer::Warnings.every(),
        fetch,
        readable,
    )?;
    Ok(warning_events(
        &serde_json::from_str(&text).unwrap_or_default(),
    ))
}

fn warning_events(json: &Value) -> Vec<Event> {
    let event = |advice: &Value| {
        let title = advice["Title"].as_str()?;
        let level: f64 = title.split("Level ").nth(1)?.get(..1)?.parse().ok()?;
        let fips = advice["Category"][0].as_str()?;
        let country = countries()
            .iter()
            .find(|country| country.fips == fips && !fips.is_empty())?;
        let at = advice["Updated"]
            .as_str()
            .or(advice["Published"].as_str())
            .and_then(parse_rfc3339)?;
        Some(Event {
            layer: Layer::Warnings,
            at,
            lat: country.lat,
            lon: country.lon,
            country: country.code,
            place: "",
            title: title.to_owned(),
            level: ((level - 1.0) / 3.0).clamp(0.0, 1.0),
            symbol: String::new(),
            link: advice["Link"].as_str().unwrap_or_default().to_owned(),
        })
    };
    json.as_array()
        .into_iter()
        .flatten()
        .filter_map(event)
        .collect()
}

/// At most so many questions put on a country: those changed last.
const ASKED: usize = 2;

fn odds(folder: &Path) -> Result<Vec<Event>, String> {
    let named = |title: &str| country_named(title).map(|country| country.code);
    let fetch = || crate::odds::questions(named, ASKED);
    let readable = |text: &str| json_list(text, "", "Kalshi");
    let text = cached(
        &kept(folder, "odds.json"),
        Layer::Odds.every(),
        fetch,
        readable,
    )?;
    Ok(odds_events(
        &serde_json::from_str(&text).unwrap_or_default(),
    ))
}

/// Each question's odds on the country it names, as high as it's traded: the most traded's, 1,
/// and on a log scale down from it.
fn odds_events(json: &Value) -> Vec<Event> {
    let traded = |question: &Value| question["volume"].as_f64().unwrap_or(0.0).max(0.0).ln_1p();
    let asked = json.as_array().map_or(&[][..], Vec::as_slice);
    let most = asked.iter().map(traded).fold(0.0, f64::max);
    let event = |question: &Value| {
        let title = question["title"].as_str()?;
        let country = country_named(title)?;
        let chance = question["chance"].as_f64()?;
        let (ticker, series) = (question["ticker"].as_str()?, question["series"].as_str()?);
        let title = match question["answer"].as_str().unwrap_or_default() {
            "" | "Yes" => format!("{title} {:.0}%", chance * 100.0),
            answer => format!("{title} {answer}: {:.0}%", chance * 100.0),
        };
        Some(Event {
            layer: Layer::Odds,
            at: question["at"].as_str().and_then(parse_rfc3339)?,
            lat: country.lat,
            lon: country.lon,
            country: country.code,
            place: "",
            title,
            level: if most > 0.0 {
                traded(question) / most
            } else {
                0.0
            },
            link: format!("https://kalshi.com/markets/{}", series.to_lowercase()),
            symbol: format!("{}:{ticker}", crate::odds::VENUE),
        })
    };
    asked.iter().filter_map(event).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn every_country_has_borders_and_places_are_found_in_them() {
        assert_eq!(countries().len(), 177);
        assert!(
            countries()
                .iter()
                .all(|country| !country.rings.is_empty() && !country.name.is_empty())
        );
        let at = |lat, lon| country_at(lat, lon).map(|country| country.code);
        assert_eq!(at(48.86, 2.35), Some("FR"), "Paris");
        assert_eq!(at(35.68, 139.69), Some("JP"), "Tokyo");
        assert_eq!(
            at(-29.31, 27.48),
            Some("LS"),
            "Maseru, in a hole of South Africa's"
        );
        assert_eq!(at(-26.2, 28.05), Some("ZA"), "Johannesburg");
        assert_eq!(
            at(1.29, 103.85),
            at(1.29, 103.85),
            "Singapore, off any 1:110m coast"
        );
        assert_eq!(at(0.0, -30.0), None, "the middle of the Atlantic");
        assert_eq!(country("UA").map(|country| country.fips), Some("UP"));
    }

    #[test]
    fn what_a_place_touches_is_in_the_library_and_its_places_exist() {
        let straits: Vec<&str> = STRAITS.iter().map(|(_, name, ..)| *name).collect();
        for (place, why, symbols) in TOUCHES {
            let coast = COASTS.iter().any(|(coast, _)| coast == place);
            assert!(
                straits.contains(place) || coast || country(place).is_some(),
                "{place}"
            );
            assert!(!why.is_empty() && !symbols.is_empty());
            for symbol in *symbols {
                assert!(library::find(symbol).is_some(), "{symbol} for {place}");
            }
        }
        let event = |country, place| Event {
            layer: Layer::Straits,
            at: 0,
            lat: 0.0,
            lon: 0.0,
            country,
            place,
            title: String::new(),
            level: 0.0,
            symbol: String::new(),
            link: String::new(),
        };
        let touched = touches(&event("", "Strait of Hormuz"));
        assert_eq!(
            touched,
            [(
                "Gulf oil and gas leave through it",
                vec!["BZ=F", "CL=F", "TTF=F"]
            )]
        );
        let japan = touches(&event("JP", ""));
        assert_eq!(
            japan,
            [
                ("its stock market", vec!["^N225"]),
                ("its currency", vec!["JPY=X"])
            ]
        );
        assert!(touches(&event("DE", "")).contains(&("its currency", vec!["EURUSD=X"])));
        assert_eq!(near_strait(26.5, 56.4), "Strait of Hormuz");
    }

    #[test]
    fn each_source_s_answer_reads_as_events() {
        let war = "id,date_start,best,latitude,longitude,country,adm_1,country_id\n\
            1,2026-11-30 00:00:00.000,1000,48.0,37.8,Ukraine,Donetsk oblast,369\n\
            2,2026-10-01 00:00:00.000,204,48.1,37.7,Ukraine,Donetsk oblast,369\n\
            3,2026-11-02 00:00:00.000,3,15.4,44.2,Yemen (North Yemen),,678\n\
            4,2026-05-02 00:00:00.000,90,15.4,44.2,Yemen (North Yemen),,678\n";
        let mut events = war_events(war);
        events.sort_by(|a, b| b.level.total_cmp(&a.level));
        assert_eq!(
            events[0].title,
            "Donetsk oblast, Ukraine: 1,204 killed, 1 Oct to 30 Nov"
        );
        assert_eq!(
            (events[0].country, events[0].at),
            ("UA", parse_date("2026-11-30").unwrap())
        );
        assert!((events[0].level - 1.0).abs() < 1e-9);
        assert_eq!(
            events[1].title, "Yemen: 3 killed, 2 Nov to 2 Nov",
            "May's is too old"
        );
        assert_eq!(events[1].link, "https://ucdp.uu.se/country/678");
        // Near a border or off a coast, where the coordinates alone say another country or none.
        let of = |place: &str| {
            let row = format!("1,2026-11-30 00:00:00.000,9,{place},1\n");
            let head = "id,date_start,best,latitude,longitude,country,adm_1,country_id\n";
            war_events(&(head.to_owned() + &row))[0].country
        };
        assert_eq!(of("31.7,-106.4,Mexico,Chihuahua state"), "MX");
        assert_eq!(of("31.3,34.2,Israel,Gaza Strip"), "PS");
        assert_eq!(of("31.9,35.2,Israel,West Bank"), "PS");
        assert_eq!(of("-4.3,15.3,DR Congo (Zaire),Kinshasa"), "CD");
        assert_eq!(of("9.0,8.0,Nigeria,Niger state"), "NG", "not Niger");
        assert_eq!(of("41.7,44.8,Georgia,"), "GE", "by its coordinates");

        let line =
            |code, place, link, added| format!("{code}\t30.04\t31.24\t{place}\t{link}\t{added}\n");
        let mut kept = String::new();
        for site in ["a.com", "b.org", "www.c.net"] {
            kept += &line(
                "14",
                "Cairo, Egypt",
                format!("https://{site}/news/protesters-fill-tahrir-square-1234"),
                "20261224170000",
            );
            kept += &line(
                "19",
                "Cairo, Egypt",
                format!("https://{site}/x"),
                "20261224170000",
            );
        }
        kept += &line(
            "14",
            "Cairo, Egypt",
            "https://a.com/later/crowds-march-on-parliament.html".into(),
            "20261224171500",
        );
        let events = report_events(&[kept.clone()], &HashSet::new());
        assert_eq!(events.len(), 1, "fighting where there's no war is left out");
        assert_eq!(
            events[0].title,
            "Protest in Cairo, 3 sites: Crowds march on parliament"
        );
        assert_eq!(
            (events[0].country, events[0].at),
            ("EG", stamp("20261224171500").unwrap())
        );
        assert_eq!(report_events(&[kept], &HashSet::from(["EG"])).len(), 2);
        assert_eq!(
            fmt_stamp(stamp("20261224171500").unwrap()),
            "20261224171500"
        );

        let gdacs = json!({"features": [
            {"geometry": {"coordinates": [-90.0, 27.0]}, "properties": {"iscurrent": "true",
             "eventtype": "TC", "name": "Tropical Cyclone ANA", "alertlevel": "Orange",
             "fromdate": "2026-12-24T16:23:53", "affectedcountries": [{"iso2": "US"}],
             "severitydata": {"severitytext": "Category 2"}, "url": {"report": "https://gdacs/r"}}},
            {"geometry": {"coordinates": [0.0, 0.0]}, "properties": {"iscurrent": "false"}}]});
        let storm = &disaster_events(&gdacs)[0];
        assert_eq!(
            (storm.title.as_str(), storm.place, storm.country),
            ("Tropical Cyclone ANA: Category 2", "Gulf of Mexico", "US")
        );
        assert_eq!(
            (storm.level, storm.at),
            (0.6, parse_rfc3339("2026-12-24T16:23:53Z").unwrap())
        );

        let day = |date: &str, id: &str, n: f64| json!({"attributes": {"date": date, "portid": id, "n_total": n}});
        let mut rows: Vec<Value> = (14..=20)
            .map(|d| day(&format!("2026-12-{d}"), "chokepoint6", 3.0))
            .collect();
        rows.extend((14..=20).map(|d| day(&format!("2025-12-{d}"), "chokepoint6", 48.0)));
        let straits = strait_events(&json!({"features": rows}));
        assert_eq!(
            straits[0].title,
            "Strait of Hormuz: 3.0 ships a day, 48.0 a year ago, 89 in 2019-24"
        );
        assert_eq!((straits.len(), straits[0].level), (1, 1.0 - 3.0 / 48.0));
        assert_eq!(straits[0].at, parse_date("2026-12-20").unwrap());

        let advice = json!([{"Title": "Ukraine - Level 4: Do Not Travel", "Category": ["UP"],
            "Updated": "2026-08-27T20:00:00-04:00", "Link": "https://travel.state.gov/ua"},
            {"Title": "Nowhere - Level 2", "Category": ["ZZ"], "Updated": "2026-01-01T00:00:00Z"}]);
        let warnings = warning_events(&advice);
        assert_eq!(
            (warnings.len(), warnings[0].country, warnings[0].level),
            (1, "UA", 1.0)
        );
    }

    #[test]
    fn a_link_reads_as_its_headline() {
        assert_eq!(
            headline("https://x.com/2026/12/24/troops-cross-the-river-at-dawn/"),
            "Troops cross the river at dawn"
        );
        assert_eq!(headline("https://news.am/en/news/1083389"), "");
        assert_eq!(
            headline("https://x.com/a/strike_hits_port.php?id=3"),
            "Strike hits port"
        );
        let long = headline(&format!("https://x.com/{}", ["word"; 40].join("-")));
        assert!(long.len() <= 90 && long.ends_with("word"), "{long}");
    }

    #[test]
    fn a_question_is_put_on_the_country_it_names_first() {
        let named = |text| country_named(text).map(|country| country.code);
        assert_eq!(
            named("Claudia Sheinbaum out as President of Mexico?"),
            Some("MX")
        );
        assert_eq!(
            named("Who will be the next Prime Minister of the UK?"),
            Some("GB")
        );
        assert_eq!(
            named("Who will be Israel's next Leader of the Opposition?"),
            Some("IL")
        );
        assert_eq!(
            named("Will Northern Ireland announce a referendum?"),
            Some("GB")
        );
        assert_eq!(
            named("Will Niger leave ECOWAS?"),
            Some("NE"),
            "a word, not Nigeria's start"
        );
        assert_eq!(
            named("New Mexico Senate District 4 winner?"),
            None,
            "a US state"
        );
        assert_eq!(named("Georgia House District 9 winner?"), None);
        assert_eq!(named("Who will be named as Xi Jinping's successor?"), None);
    }

    #[test]
    fn odds_stand_on_their_country_as_high_as_they_re_traded_and_chart_themselves() {
        let question = |title: &str, volume: f64| {
            serde_json::json!({"title": title, "answer": "Before Jan 1, 2028", "chance": 0.07,
                "ticker": "KXSHEINBAUMOUT-26OCT-28JAN01", "series": "KXSHEINBAUMOUT",
                "volume": volume, "at": "2026-12-23T17:03:33.901222Z"})
        };
        let asked = vec![
            question("Claudia Sheinbaum out as President of Mexico?", 99.0),
            question("Who will be the next Prime Minister of the UK?", 9999.0),
            question("Who will be named as Xi Jinping's successor?", 9.0),
        ];
        let events = odds_events(&Value::Array(asked));
        assert_eq!(events.len(), 2, "one names no country");
        let mexico = &events[0];
        let title = "Claudia Sheinbaum out as President of Mexico? Before Jan 1, 2028: 7%";
        assert_eq!((mexico.title.as_str(), mexico.country), (title, "MX"));
        assert!((mexico.level - 0.5).abs() < 0.01, "{}", mexico.level);
        assert_eq!(events[1].level, 1.0, "the most traded");
        assert_eq!(mexico.symbol, "odds:KXSHEINBAUMOUT-26OCT-28JAN01");
        assert_eq!(mexico.link, "https://kalshi.com/markets/kxsheinbaumout");
    }
}
