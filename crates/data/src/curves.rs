//! Government bond yields by maturity: each country's curve from its treasury or central bank,
//! daily and with no key. Its symbols are a country's code and a maturity: `curve:US10Y`.

use std::collections::BTreeMap;
use std::thread;

use quantika_core::time::{DAY, civil_from_days, fmt_date, now};
use quantika_core::{AssetClass, Bar, Instrument, InstrumentId, Interval, Price, Qty, Ts};
use serde_json::Value;

use crate::{History, PLAIN, Ticker, csv, library, made_of, note, observations, period, rows};

pub const VENUE: &str = "curve";

/// The countries with a curve here, and whose it is.
pub const COUNTRIES: [(&str, &str); 9] = [
    ("US", "the US Treasury"),
    ("EU", "the ECB, of AAA-rated euro area governments"),
    ("GB", "the Bank of England"),
    ("DE", "the Bundesbank"),
    ("JP", "Japan's Ministry of Finance"),
    ("CN", "Eastmoney, of China's government bonds"),
    ("CA", "the Bank of Canada"),
    ("AU", "the Reserve Bank of Australia"),
    ("NO", "Norges Bank"),
];

/// A maturity's yields in percent, a day each, the oldest first.
#[derive(Clone, Debug, PartialEq)]
pub struct Tenor {
    /// As symbols name it: `3M`, `10Y`.
    pub name: String,
    pub yields: Vec<(Ts, f64)>,
}

impl Tenor {
    /// Its yield on `day`, or on the last day before it that it has one.
    pub fn on(&self, day: Ts) -> Option<f64> {
        let after = self.yields.partition_point(|(at, _)| *at <= day);
        after.checked_sub(1).map(|at| self.yields[at].1)
    }
}

/// How many months a maturity is: 3 for `3M`, 120 for `10Y`.
pub fn months(tenor: &str) -> Option<u32> {
    let (number, unit) = tenor.split_at(tenor.len().checked_sub(1)?);
    let number: u32 = number.parse().ok().filter(|&n| n > 0)?;
    match unit {
        "M" => Some(number),
        "Y" => Some(number * 12),
        _ => None,
    }
}

/// A maturity of `months`, as symbols name it: `12M` is `1Y`.
fn named(months: u32) -> String {
    match months % 12 {
        0 => format!("{}Y", months / 12),
        _ => format!("{months}M"),
    }
}

/// Yields gathered by maturity, in months.
#[derive(Default)]
struct Yields(BTreeMap<u32, Vec<(Ts, f64)>>);

impl Yields {
    fn add(&mut self, months: u32, day: Ts, value: f64) {
        if value.is_finite() {
            self.0.entry(months).or_default().push((day, value));
        }
    }

    /// The first day any maturity has.
    fn first(&self) -> Option<Ts> {
        self.0.values().flatten().map(|(day, _)| *day).min()
    }

    fn tenors(self, from: Ts) -> Vec<Tenor> {
        (self.0.into_iter())
            .map(|(months, mut yields)| {
                yields.retain(|(day, _)| *day >= from);
                yields.sort_by_key(|(day, _)| *day);
                yields.dedup_by_key(|(day, _)| *day);
                Tenor {
                    name: named(months),
                    yields,
                }
            })
            .filter(|tenor| !tenor.yields.is_empty())
            .collect()
    }
}

/// The yields of a table with a column a maturity and a row a day, from the first row with
/// maturities in it: those `months` makes of its columns' names.
fn wide(table: &[Vec<String>], months: impl Fn(&str) -> Option<u32>, into: &mut Yields) {
    let named = |row: &&Vec<String>| row.iter().filter(|name| months(name).is_some()).count();
    let Some(at) = table.iter().position(|row| named(&row) >= 2) else {
        return;
    };
    let columns: Vec<(usize, u32)> = (table[at].iter().enumerate())
        .filter_map(|(i, name)| Some((i, months(name)?)))
        .collect();
    for row in &table[at + 1..] {
        let Some(day) = row.first().and_then(|day| period(day)) else {
            continue;
        };
        for &(i, months) in &columns {
            // A dash or a dot where there's none.
            if let Some(value) = row.get(i).and_then(|value| value.trim().parse().ok()) {
                into.add(months, day, value);
            }
        }
    }
}

/// `country`'s yields from `from` on, every maturity's, the shortest first: of `only` that many
/// months, if a source can be asked for one.
pub fn yields(country: &str, from: Ts, only: Option<u32>) -> Result<Vec<Tenor>, String> {
    let from = from.max(0);
    let mut all = Yields::default();
    match country {
        "US" => us(from, &mut all)?,
        "EU" => ecb(from, only, &mut all)?,
        "GB" => boe(from, &mut all)?,
        "DE" => bundesbank(from, &mut all)?,
        "JP" => japan(from, &mut all)?,
        "CN" => china(from, &mut all)?,
        "CA" => canada(from, &mut all)?,
        "AU" => australia(&mut all)?,
        "NO" => norway(from, &mut all)?,
        _ => {
            let codes: Vec<_> = COUNTRIES.iter().map(|(code, _)| *code).collect();
            return Err(format!(
                "no curve of {country}: there are {}",
                codes.join(", ")
            ));
        }
    }
    let mut tenors = all.tenors(from);
    if let Some(only) = only {
        tenors.retain(|tenor| months(&tenor.name) == Some(only));
    }
    match tenors.is_empty() {
        true => Err(format!(
            "{country}'s curve has no yields since {}",
            fmt_date(from)
        )),
        false => Ok(tenors),
    }
}

fn year(ts: Ts) -> i64 {
    civil_from_days(ts.div_euclid(DAY)).0
}

fn us(from: Ts, into: &mut Yields) -> Result<(), String> {
    let base = "https://home.treasury.gov/resource-center/data-chart-center/interest-rates/\
                daily-treasury-rates.csv";
    let kind = "type=daily_treasury_yield_curve";
    let (first, last) = (year(from), year(now()));
    // A year's file is small, and all of them together a large one.
    let urls: Vec<String> = match last - first < 2 {
        true => (first..=last)
            .map(|y| format!("{base}/{y}/all?{kind}&field_tdr_date_value={y}&page&_format=csv"))
            .collect(),
        false => vec![format!("{base}/all/all?{kind}&page&_format=csv")],
    };
    for url in urls {
        parse_us(&crate::text(&[&url], "the US Treasury")?, into);
    }
    Ok(())
}

/// Columns of `1 Mo` and `30 Yr`. Its 1.5 months' is left out.
fn parse_us(text: &str, into: &mut Yields) {
    let months = |name: &str| {
        let (number, unit) = name.split_once(' ')?;
        let number: u32 = number.parse().ok()?;
        match unit {
            "Mo" => Some(number),
            "Yr" => Some(number * 12),
            _ => None,
        }
    };
    wide(&csv(text, ','), months, into);
}

fn ecb(from: Ts, only: Option<u32>, into: &mut Yields) -> Result<(), String> {
    const TENORS: [u32; 11] = [3, 6, 12, 24, 36, 60, 84, 120, 180, 240, 360];
    let keys: Vec<String> = (TENORS.into_iter())
        .filter(|months| only.is_none_or(|only| only == *months))
        .map(|months| format!("SR_{}", named(months)))
        .collect();
    if keys.is_empty() {
        return Ok(());
    }
    let url = format!(
        "https://data-api.ecb.europa.eu/service/data/YC/B.U2.EUR.4F.G_N_A.SV_C_YM.{}\
         ?format=csvdata&detail=dataonly&startPeriod={}",
        keys.join("+"),
        fmt_date(from)
    );
    // It takes 10 to 25 seconds at times: one long try, not three short ones.
    let patient = ["-m", "45", "--retry", "0"];
    parse_ecb(
        &crate::text(&[&patient[..], &[&url]].concat(), "the ECB")?,
        into,
    );
    Ok(())
}

/// A row an observation, its maturity in `DATA_TYPE_FM`: `SR_10Y`.
fn parse_ecb(text: &str, into: &mut Yields) {
    for (key, day, value) in observations(&csv(text, ','), "DATA_TYPE_FM") {
        if let Some(months) = key.strip_prefix("SR_").and_then(months) {
            into.add(months, day, value);
        }
    }
}

fn boe(from: Ts, into: &mut Yields) -> Result<(), String> {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let (year, month, day) = civil_from_days(from.div_euclid(DAY));
    let url = format!(
        "https://www.bankofengland.co.uk/boeapps/database/_iadb-fromshowcolumns.asp?csv.x=yes\
         &Datefrom={day:02}/{}/{year}&Dateto=now&SeriesCodes=IUDSNPY,IUDMNPY,IUDLNPY\
         &CSVF=TN&UsingCodes=Y&VPD=Y&VFD=N",
        MONTHS[month as usize - 1]
    );
    parse_boe(&crate::text(&[&url], "the Bank of England")?, into);
    Ok(())
}

/// Its nominal par yields of 5, 10 and 20 years, by their codes.
fn parse_boe(text: &str, into: &mut Yields) {
    let months = |code: &str| match code {
        "IUDSNPY" => Some(60),
        "IUDMNPY" => Some(120),
        "IUDLNPY" => Some(240),
        _ => None,
    };
    wide(&csv(text, ','), months, into);
}

fn bundesbank(from: Ts, into: &mut Yields) -> Result<(), String> {
    let years = ["01", "02", "03", "05", "07", "10", "15", "20", "30"].map(|y| format!("R{y}XX"));
    let url = format!(
        "https://api.statistiken.bundesbank.de/rest/data/BBSIS/D.I.ZST.ZI.EUR.S1311.B.A604.{}\
         .R.A.A._Z._Z.A?format=csv&lang=en&startPeriod={}",
        years.join("+"),
        fmt_date(from)
    );
    parse_bundesbank(&crate::text(&[&url], "the Bundesbank")?, into);
    Ok(())
}

/// Columns named by their series' keys, whose tenth part is the maturity: `R10XX`. Each has
/// one of flags after it.
fn parse_bundesbank(text: &str, into: &mut Yields) {
    let months = |key: &str| {
        let part = key.split('.').nth(9).filter(|_| !key.ends_with("_FLAGS"))?;
        let years: u32 = part.strip_prefix('R')?.strip_suffix("XX")?.parse().ok()?;
        Some(years * 12)
    };
    wide(&csv(text, ','), months, into);
}

fn japan(from: Ts, into: &mut Yields) -> Result<(), String> {
    let base = "https://www.mof.go.jp/english/policy/jgbs/reference/interest_rate";
    let from_ministry = "Japan's Ministry of Finance";
    // This month's, and when that isn't enough, every month's before it.
    wide(
        &csv(
            &crate::text(&[&format!("{base}/jgbcme.csv")], from_ministry)?,
            ',',
        ),
        months,
        into,
    );
    if into.first().is_none_or(|first| first > from) {
        let all = crate::text(
            &[&format!("{base}/historical/jgbcme_all.csv")],
            from_ministry,
        )?;
        wide(&csv(&all, ','), months, into);
    }
    Ok(())
}

fn china(from: Ts, into: &mut Yields) -> Result<(), String> {
    for page in 1.. {
        let json = crate::get(&china_url(page), "Eastmoney")?;
        let oldest = parse_china(&json, into);
        let pages = json["result"]["pages"].as_i64().unwrap_or(0);
        if oldest.is_none_or(|oldest| oldest <= from) || page >= pages {
            break;
        }
    }
    Ok(())
}

/// Eastmoney's columns of China's 2, 5, 10 and 30 years.
const CHINA: [(&str, u32); 4] = [
    ("EMM00588704", 24),
    ("EMM00166462", 60),
    ("EMM00166466", 120),
    ("EMM00166469", 360),
];

fn china_url(page: i64) -> String {
    let columns: Vec<_> = CHINA.iter().map(|(column, _)| *column).collect();
    format!(
        "https://datacenter-web.eastmoney.com/api/data/v1/get?reportName=RPTA_WEB_TREASURYYIELD\
         &columns=SOLAR_DATE,{}&sortColumns=SOLAR_DATE&sortTypes=-1&pageSize=500&pageNumber={page}",
        columns.join(",")
    )
}

/// A page of days, the newest first. Returns the oldest.
fn parse_china(json: &Value, into: &mut Yields) -> Option<Ts> {
    let mut oldest = None;
    for row in rows(&json["result"]["data"]) {
        let Some(day) = row["SOLAR_DATE"].as_str().and_then(period) else {
            continue;
        };
        oldest = Some(oldest.map_or(day, |oldest: Ts| oldest.min(day)));
        for (column, months) in CHINA {
            if let Some(value) = row[column].as_f64() {
                into.add(months, day, value);
            }
        }
    }
    oldest
}

fn canada(from: Ts, into: &mut Yields) -> Result<(), String> {
    let url = format!(
        "https://www.bankofcanada.ca/valet/observations/group/bond_yields_benchmark/json\
         ?start_date={}",
        fmt_date(from)
    );
    parse_canada(&crate::get(&url, "the Bank of Canada")?, into);
    Ok(())
}

/// Its benchmark bonds' yields, the long one's taken as 30 years'.
fn parse_canada(json: &Value, into: &mut Yields) {
    const SERIES: [(&str, u32); 6] = [
        ("BD.CDN.2YR.DQ.YLD", 24),
        ("BD.CDN.3YR.DQ.YLD", 36),
        ("BD.CDN.5YR.DQ.YLD", 60),
        ("BD.CDN.7YR.DQ.YLD", 84),
        ("BD.CDN.10YR.DQ.YLD", 120),
        ("BD.CDN.LONG.DQ.YLD", 360),
    ];
    for row in rows(&json["observations"]) {
        let Some(day) = row["d"].as_str().and_then(period) else {
            continue;
        };
        for (series, months) in SERIES {
            if let Some(value) = row[series]["v"].as_str().and_then(|v| v.parse().ok()) {
                into.add(months, day, value);
            }
        }
    }
}

/// Every day since 2013, in one file.
fn australia(into: &mut Yields) -> Result<(), String> {
    let url = "https://www.rba.gov.au/statistics/tables/csv/f2-data.csv";
    parse_australia(&crate::text(&[PLAIN[0], PLAIN[1], url], "the RBA")?, into);
    Ok(())
}

/// Columns of `FCMYGBAG10D`, under a row of series ids. Its indexed bond's is left out.
fn parse_australia(text: &str, into: &mut Yields) {
    let months = |id: &str| {
        let years: u32 = id
            .strip_prefix("FCMYGBAG")?
            .strip_suffix('D')?
            .parse()
            .ok()?;
        Some(years * 12)
    };
    wide(&csv(text, ','), months, into);
}

fn norway(from: Ts, into: &mut Yields) -> Result<(), String> {
    let url = format!(
        "https://data.norges-bank.no/api/data/GOVT_GENERIC_RATES/B..GBON+TBIL?format=csv\
         &startPeriod={}&locale=en",
        fmt_date(from)
    );
    parse_norway(&crate::text(&[&url], "Norges Bank")?, into);
    Ok(())
}

/// Its bills' and bonds' generic yields, a row an observation, the maturity in `TENOR`.
fn parse_norway(text: &str, into: &mut Yields) {
    for (tenor, day, value) in observations(&csv(text, ';'), "TENOR") {
        if let Some(months) = months(tenor) {
            into.add(months, day, value);
        }
    }
}

/// `name`'s yields from `from` to `to`, a bar a day, as `US10Y` names them, or a week.
pub fn history(name: &str, interval: Interval, from: Ts, to: Ts) -> Result<History, String> {
    let (country, tenor) = name.split_at_checked(2).unwrap_or((name, ""));
    let want = months(tenor)
        .ok_or("a curve's yield is like curve:US10Y: a country's code and a maturity")?;
    match interval {
        Interval::D1 => {}
        Interval::W1 => {
            return made_of(interval, from, |from| history(name, Interval::D1, from, to));
        }
        _ => return Err("yields are a day's: --interval 1d, or 1wk".into()),
    }
    let tenors = yields(country, from, Some(want)).map_err(|err| {
        // Which it has, when it isn't one of those.
        match yields(country, now() - 7 * DAY, None) {
            Ok(tenors) if !err.contains("no curve") => {
                let names: Vec<_> = tenors.iter().map(|tenor| tenor.name.as_str()).collect();
                format!("{country}'s curve has {}, not {tenor}", names.join(", "))
            }
            _ => err,
        }
    })?;
    let now = now();
    let bars = (tenors.into_iter().flat_map(|tenor| tenor.yields))
        .filter(|(day, _)| *day < to && day + DAY <= now)
        .map(|(day, value)| flat(day, value))
        .collect();
    Ok(History {
        instrument: instrument(name, country, want),
        bars,
    })
}

/// A bar of one value all through it.
pub(crate) fn flat(ts: Ts, value: f64) -> Bar {
    let price = Price::from_f64(value);
    Bar {
        ts,
        open: price,
        high: price,
        low: price,
        close: price,
        volume: Qty::from_f64(0.0),
    }
}

fn instrument(name: &str, country: &str, months: u32) -> Instrument {
    let long = match months % 12 {
        0 => format!("{}-year", months / 12),
        _ => format!("{months}-month"),
    };
    Instrument {
        id: InstrumentId(0),
        symbol: name.to_owned(),
        venue: VENUE.to_owned(),
        asset_class: AssetClass::Index,
        // Not money: there's no currency to turn it into another.
        currency: "USD".into(),
        tick: Price::from_f64(0.001),
        lot: Qty::from_f64(1.0),
        multiplier: 1,
        name: format!(
            "{} {long} government bond yield",
            library::region(country).1
        ),
    }
}

/// Every country's yields of the last two weeks, each by the thread that asked for them. A
/// country whose source fails is noted and left out.
pub fn recent() -> Vec<(&'static str, Vec<Tenor>)> {
    let from = now() - 14 * DAY;
    let mut all = Vec::new();
    thread::scope(|scope| {
        let asked: Vec<_> = (COUNTRIES.iter())
            .map(|(country, _)| (*country, scope.spawn(move || yields(country, from, None))))
            .collect();
        for (country, asked) in asked {
            match asked.join() {
                Ok(Ok(tenors)) => all.push((country, tenors)),
                Ok(Err(err)) => note(err),
                Err(_) => note(format!("{country}'s curve: its thread failed")),
            }
        }
    });
    all
}

/// Every country's every yield now, with its change since the day before, in percent.
pub fn tickers() -> Result<Vec<Ticker>, String> {
    let recent = recent();
    if recent.is_empty() {
        return Err("no curve could be had".into());
    }
    Ok((recent.into_iter())
        .flat_map(|(country, tenors)| {
            tenors.into_iter().filter_map(move |tenor| {
                let [.., before, last] = tenor.yields[..] else {
                    return None;
                };
                Some(Ticker {
                    symbol: format!("{VENUE}:{country}{}", tenor.name),
                    price: last.1,
                    change: crate::percent(before.1, last.1),
                    ..Ticker::default()
                })
            })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use quantika_core::time::parse_date;
    use serde_json::json;

    use super::*;

    /// What `parse` makes of `text`: maturity, then its days and yields.
    fn parsed(parse: impl Fn(&mut Yields)) -> Vec<(String, Vec<(String, f64)>)> {
        let mut yields = Yields::default();
        parse(&mut yields);
        (yields.tenors(0).into_iter())
            .map(|tenor| {
                let days = tenor
                    .yields
                    .iter()
                    .map(|(d, y)| (fmt_date(*d), *y))
                    .collect();
                (tenor.name, days)
            })
            .collect()
    }

    fn day(date: &str, value: f64) -> (String, f64) {
        (date.to_owned(), value)
    }

    #[test]
    fn a_tenor_s_yield_on_a_day_is_its_last_by_then() {
        let day = |date| parse_date(date).unwrap();
        let tenor = Tenor {
            name: "10Y".into(),
            yields: vec![(day("2026-12-18"), 4.1), (day("2026-12-21"), 4.2)],
        };
        let on = |date| tenor.on(day(date));
        assert_eq!(
            [
                on("2026-12-17"),
                on("2026-12-18"),
                on("2026-12-20"),
                on("2026-12-23")
            ],
            [None, Some(4.1), Some(4.1), Some(4.2)]
        );
    }

    #[test]
    fn maturities_are_months_or_years() {
        assert_eq!(
            ["3M", "12M", "10Y", "0Y", "Y", "10D"].map(months),
            [Some(3), Some(12), Some(120), None, None, None]
        );
        assert_eq!([3, 12, 18, 360].map(named), ["3M", "1Y", "18M", "30Y"]);
    }

    // Each source's answer as it came, cut to a few rows.

    #[test]
    fn the_treasury_s_columns_are_months_and_years() {
        let text = "Date,\"1 Mo\",\"1.5 Month\",\"2 Mo\",\"1 Yr\",\"30 Yr\"\n\
                    12/22/2026,4.34,4.41,4.45,4.74,5.41\n\
                    01/02/1990,,,,7.81,8.00\n";
        let got = parsed(|into| parse_us(text, into));
        let names: Vec<_> = got.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["1M", "2M", "1Y", "30Y"]);
        assert_eq!(got[2].1, [day("1990-01-02", 7.81), day("2026-12-22", 4.74)]);
    }

    #[test]
    fn the_ecb_s_rows_are_observations() {
        let text = "KEY,FREQ,REF_AREA,CURRENCY,PROVIDER_FM,INSTRUMENT_FM,PROVIDER_FM_ID,\
                    DATA_TYPE_FM,TIME_PERIOD,OBS_VALUE\n\
                    YC.B.U2.EUR.4F.G_N_A.SV_C_YM.SR_10Y,B,U2,EUR,4F,G_N_A,SV_C_YM,SR_10Y,\
                    2026-12-21,3.2558361778\n\
                    YC.B.U2.EUR.4F.G_N_A.SV_C_YM.SR_3M,B,U2,EUR,4F,G_N_A,SV_C_YM,SR_3M,\
                    2026-12-21,2.1\n";
        let got = parsed(|into| parse_ecb(text, into));
        assert_eq!(got[0], ("3M".into(), vec![day("2026-12-21", 2.1)]));
        assert_eq!(got[1].1, [day("2026-12-21", 3.2558361778)]);
    }

    #[test]
    fn the_bank_of_england_s_columns_are_its_codes() {
        let text = "DATE,IUDSNPY,IUDMNPY,IUDLNPY\n17 Dec 2026,4.6351,5,5.3978\n\
                    18 Dec 2026,,,\n";
        let got = parsed(|into| parse_boe(text, into));
        assert_eq!(got.len(), 3);
        assert_eq!(got[1], ("10Y".into(), vec![day("2026-12-17", 5.0)]));
    }

    #[test]
    fn the_bundesbank_s_columns_are_series_keys_and_their_flags() {
        let key =
            |years: &str| format!("BBSIS.D.I.ZST.ZI.EUR.S1311.B.A604.R{years}XX.R.A.A._Z._Z.A");
        let text = format!(
            "\"\",{},{}_FLAGS,{},{}_FLAGS\n\"\",Term structure …,,…,\nunit,Prozent,,Prozent,\n\
             2026-12-20,.,No value available,.,No value available\n2026-12-21,3.01,,3.28,\n",
            key("01"),
            key("01"),
            key("10"),
            key("10")
        );
        let got = parsed(|into| parse_bundesbank(&text, into));
        assert_eq!(
            got,
            [
                ("1Y".into(), vec![day("2026-12-21", 3.01)]),
                ("10Y".into(), vec![day("2026-12-21", 3.28)])
            ]
        );
    }

    #[test]
    fn japan_s_rows_are_under_a_title_and_dashes_are_none() {
        let text = "Interest Rate (December 2026),,,,(Unit : %)\nDate,1Y,2Y,40Y\n\
                    2026/12/1,1.678,1.81,4.035\n1974/9/24,10.327,9.362,-\n";
        let got = parsed(|into| wide(&csv(text, ','), months, into));
        assert_eq!(
            got[0].1,
            [day("1974-09-24", 10.327), day("2026-12-01", 1.678)]
        );
        assert_eq!(got[2], ("40Y".into(), vec![day("2026-12-01", 4.035)]));
    }

    #[test]
    fn china_s_pages_are_the_newest_first() {
        let json = json!({"result": {"pages": 19, "data": [
            {"SOLAR_DATE": "2026-12-22 00:00:00", "EMM00588704": 1.1031, "EMM00166462": 1.2755,
                "EMM00166466": 1.5207, "EMM00166469": null},
            {"SOLAR_DATE": "2026-12-21 00:00:00", "EMM00588704": 1.0962}]}});
        let mut yields = Yields::default();
        let oldest = parse_china(&json, &mut yields);
        assert_eq!(oldest, parse_date("2026-12-21"));
        let tenors = yields.tenors(0);
        let names: Vec<_> = tenors.iter().map(|tenor| tenor.name.as_str()).collect();
        assert_eq!(names, ["2Y", "5Y", "10Y"]);
        assert_eq!(tenors[0].yields.len(), 2);
        assert_eq!(
            parse_china(&json!({"result": null}), &mut Yields::default()),
            None
        );
    }

    #[test]
    fn canada_s_long_bond_is_taken_as_thirty_years() {
        let json = json!({"observations": [{"d": "2026-12-21", "BD.CDN.2YR.DQ.YLD": {"v": "3.29"},
            "BD.CDN.LONG.DQ.YLD": {"v": "4.17"}, "BD.CDN.RRB.DQ.YLD": {"v": "2.04"}}]});
        let got = parsed(|into| parse_canada(&json, into));
        assert_eq!(
            got,
            [
                ("2Y".into(), vec![day("2026-12-21", 3.29)]),
                ("30Y".into(), vec![day("2026-12-21", 4.17)])
            ]
        );
    }

    #[test]
    fn australia_s_columns_are_under_its_series_ids() {
        let text = "\u{feff}F2 CAPITAL MARKET YIELDS – GOVERNMENT BONDS\n\
                    Title,Australian Government 2 year bond,Australian Government Indexed Bond\n\
                    Series ID,FCMYGBAG2D,FCMYGBAG10D,FCMYGBAGID\n20-May-2013,,3.229,1.1\n";
        let got = parsed(|into| parse_australia(text, into));
        assert_eq!(got, [("10Y".into(), vec![day("2013-05-20", 3.229)])]);
    }

    #[test]
    fn norway_s_bills_and_bonds_are_one_curve() {
        let text = "FREQ;Frequency;TENOR;Tenor;INSTRUMENT_TYPE;Instrument Type;DECIMALS;\
                    Decimals;TIME_PERIOD;OBS_VALUE\n\
                    B;Business;12M;12 months;TBIL;Treasury bills;3;Three;2026-12-21;4.632\n\
                    B;Business;3Y;3 years;GBON;Government bonds;3;Three;2026-12-21;4.536\n";
        let got = parsed(|into| parse_norway(text, into));
        let names: Vec<_> = got.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["1Y", "3Y"]);
    }

    #[test]
    fn a_yield_is_named_by_a_country_and_a_maturity() {
        for wrong in ["US", "USten", "10Y"] {
            let said = history(wrong, Interval::D1, 0, 1).unwrap_err();
            assert!(said.contains("curve:US10Y"), "{wrong}: {said}");
        }
        let said = history("US10Y", Interval::H1, 0, 1).unwrap_err();
        assert!(said.contains("1d"), "{said}");
        assert!(
            yields("XX", 0, None)
                .unwrap_err()
                .starts_with("no curve of XX: there are US")
        );
        let named = instrument("JP40Y", "JP", 480).name;
        assert_eq!(named, "Japan 40-year government bond yield");
        assert_eq!(
            instrument("US3M", "US", 3).name,
            "United States 3-month government bond yield"
        );
    }
}
