//! Yahoo Finance: bar history for storage, and the last prices for the Markets tab.
//!
//! Requests go through curl, as kalipso's do.

use quantika_core::time::{self, DAY, SECOND, now};
use quantika_core::{AssetClass, Bar, Instrument, InstrumentId, Interval, Price, Qty, Ts};
use serde_json::Value;

use std::sync::{Mutex, PoisonError};
use std::thread;

use crate::catalog::Watch;
use crate::library::{self, Category};
use crate::options::{Chain, Contract};
use crate::{History, escape};

/// The watchlist's groups, in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    Indices,
    Volatility,
    Rates,
    Fx,
    Metals,
    Energy,
    Agriculture,
    /// Futures not of the defaults, whose market their symbol doesn't say.
    Futures,
    Crypto,
    Stocks,
}

impl Group {
    /// Its icon and its name. The icons are one cell wide in any font that has them.
    pub fn title(self) -> (&'static str, &'static str) {
        match self {
            Group::Indices => ("∑", "Indices"),
            Group::Volatility => ("≋", "Volatility"),
            Group::Rates => ("%", "Bonds & rates"),
            Group::Fx => ("↔", "Currencies"),
            Group::Metals => ("◆", "Metals"),
            Group::Energy => ("ϟ", "Energy"),
            Group::Agriculture => ("♣", "Agriculture"),
            Group::Futures => ("◎", "Futures"),
            Group::Crypto => ("₿", "Crypto"),
            Group::Stocks => ("⌂", "Stocks & ETFs"),
        }
    }
}

type Market = (&'static str, &'static str, &'static str);

/// The watchlist a new catalog starts with, group by group: label, Yahoo's symbol and what it is.
/// Indices go Americas, Europe, Asia-Pacific; rates from the shortest; FX from the dollar index
/// through the majors and crosses; crypto and stocks by market value.
pub const DEFAULTS: [(Group, &[Market]); 9] = [
    (
        Group::Indices,
        &[
            ("SP500", "^GSPC", "S&P 500"),
            ("DOW", "^DJI", "Dow Jones Industrial Average"),
            ("NASDAQ", "^IXIC", "Nasdaq Composite"),
            ("NDX100", "^NDX", "Nasdaq 100"),
            ("RUSSELL", "^RUT", "Russell 2000"),
            ("TSX", "^GSPTSE", "S&P/TSX Composite"),
            ("BOVESPA", "^BVSP", "Bovespa"),
            ("IPC", "^MXX", "S&P/BMV IPC"),
            ("STOXX50", "^STOXX50E", "Euro Stoxx 50"),
            ("DAX", "^GDAXI", "DAX"),
            ("FTSE100", "^FTSE", "FTSE 100"),
            ("CAC40", "^FCHI", "CAC 40"),
            ("IBEX35", "^IBEX", "IBEX 35"),
            ("FTSEMIB", "FTSEMIB.MI", "FTSE MIB"),
            ("SMI", "^SSMI", "Swiss Market Index"),
            ("AEX", "^AEX", "AEX"),
            ("NIKKEI", "^N225", "Nikkei 225"),
            ("HANGSENG", "^HSI", "Hang Seng"),
            ("SHANGHAI", "000001.SS", "SSE Composite"),
            ("KOSPI", "^KS11", "KOSPI"),
            ("NIFTY50", "^NSEI", "Nifty 50"),
            ("ASX200", "^AXJO", "S&P/ASX 200"),
        ],
    ),
    (
        Group::Volatility,
        &[
            ("VIX", "^VIX", "CBOE volatility index"),
            ("VXN", "^VXN", "CBOE Nasdaq 100 volatility index"),
            ("VVIX", "^VVIX", "CBOE VIX volatility index"),
            ("OVX", "^OVX", "CBOE crude oil volatility index"),
            ("GVZ", "^GVZ", "CBOE gold volatility index"),
        ],
    ),
    (
        Group::Rates,
        &[
            ("US3M", "^IRX", "US 13-week Treasury bill yield"),
            ("US2Y", "2YY=F", "US 2-year Treasury yield futures"),
            ("US5Y", "^FVX", "US 5-year Treasury yield"),
            ("US10Y", "^TNX", "US 10-year Treasury yield"),
            ("US30Y", "^TYX", "US 30-year Treasury yield"),
        ],
    ),
    (
        Group::Fx,
        &[
            ("DXY", "DX-Y.NYB", "US dollar index"),
            ("EURUSD", "EURUSD=X", "EUR/USD"),
            ("GBPUSD", "GBPUSD=X", "GBP/USD"),
            ("USDJPY", "JPY=X", "USD/JPY"),
            ("USDCHF", "CHF=X", "USD/CHF"),
            ("AUDUSD", "AUDUSD=X", "AUD/USD"),
            ("NZDUSD", "NZDUSD=X", "NZD/USD"),
            ("USDCAD", "CAD=X", "USD/CAD"),
            ("EURGBP", "EURGBP=X", "EUR/GBP"),
            ("EURJPY", "EURJPY=X", "EUR/JPY"),
            ("EURCHF", "EURCHF=X", "EUR/CHF"),
            ("GBPJPY", "GBPJPY=X", "GBP/JPY"),
            ("USDCNH", "CNH=X", "USD/CNH"),
            ("USDMXN", "MXN=X", "USD/MXN"),
        ],
    ),
    (
        Group::Metals,
        &[
            ("GOLD", "GC=F", "Gold futures"),
            ("SILVER", "SI=F", "Silver futures"),
            ("PLATINUM", "PL=F", "Platinum futures"),
            ("PALLADIUM", "PA=F", "Palladium futures"),
            ("COPPER", "HG=F", "Copper futures"),
        ],
    ),
    (
        Group::Energy,
        &[
            ("WTI", "CL=F", "WTI crude oil futures"),
            ("BRENT", "BZ=F", "Brent crude oil futures"),
            ("NATGAS", "NG=F", "Natural gas futures"),
            ("GASOLINE", "RB=F", "RBOB gasoline futures"),
            ("HEATOIL", "HO=F", "Heating oil futures"),
        ],
    ),
    (
        Group::Agriculture,
        &[
            ("CORN", "ZC=F", "Corn futures"),
            ("WHEAT", "ZW=F", "Chicago wheat futures"),
            ("SOYBEANS", "ZS=F", "Soybean futures"),
            ("COFFEE", "KC=F", "Coffee futures"),
            ("COCOA", "CC=F", "Cocoa futures"),
            ("SUGAR", "SB=F", "Sugar No. 11 futures"),
            ("COTTON", "CT=F", "Cotton futures"),
            ("CATTLE", "LE=F", "Live cattle futures"),
        ],
    ),
    (
        Group::Crypto,
        &[
            ("BTC", "BTC-USD", "Bitcoin in US dollars"),
            ("ETH", "ETH-USD", "Ether in US dollars"),
            ("XRP", "XRP-USD", "XRP in US dollars"),
            ("BNB", "BNB-USD", "BNB in US dollars"),
            ("SOL", "SOL-USD", "Solana in US dollars"),
            ("DOGE", "DOGE-USD", "Dogecoin in US dollars"),
            ("TRX", "TRX-USD", "TRON in US dollars"),
            ("ADA", "ADA-USD", "Cardano in US dollars"),
            ("LINK", "LINK-USD", "Chainlink in US dollars"),
            ("AVAX", "AVAX-USD", "Avalanche in US dollars"),
            ("LTC", "LTC-USD", "Litecoin in US dollars"),
        ],
    ),
    (
        Group::Stocks,
        &[
            ("NVDA", "NVDA", "NVIDIA"),
            ("MSFT", "MSFT", "Microsoft"),
            ("AAPL", "AAPL", "Apple"),
            ("GOOGL", "GOOGL", "Alphabet"),
            ("AMZN", "AMZN", "Amazon"),
            ("META", "META", "Meta Platforms"),
            ("AVGO", "AVGO", "Broadcom"),
            ("TSLA", "TSLA", "Tesla"),
            ("BRK-B", "BRK-B", "Berkshire Hathaway"),
            ("JPM", "JPM", "JPMorgan Chase"),
        ],
    ),
];

/// The defaults in the watchlist's order.
pub fn defaults() -> impl Iterator<Item = &'static Market> {
    DEFAULTS.iter().flat_map(|(_, markets)| markets.iter())
}

/// `symbol`'s group: a default's own, or its category's in the library, or else what Yahoo's symbol
/// says. `EURUSD=X` is a currency, `BTC-USD` a crypto (but `BRK-B` a stock), `GC=F` a future and
/// `^GSPC` an index.
pub fn group(symbol: &str) -> Group {
    let default = DEFAULTS
        .iter()
        .find(|(_, markets)| markets.iter().any(|m| m.1 == symbol));
    if let Some((group, _)) = default {
        return *group;
    }
    if let Some(market) = library::find(symbol) {
        return match (market.category, market.region) {
            (Category::Indices, _) => Group::Indices,
            (Category::Volatility, _) => Group::Volatility,
            (Category::Bonds, _) => Group::Rates,
            (Category::Forex, _) => Group::Fx,
            (Category::Commodities, "metals") => Group::Metals,
            (Category::Commodities, "energy") => Group::Energy,
            (Category::Commodities, _) => Group::Agriculture,
            (Category::Futures, _) => Group::Futures,
            (Category::Options, _) if symbol.starts_with('^') => Group::Indices,
            (Category::Options, _) => Group::Stocks,
            (Category::Economy, _) => Group::Rates,
            (Category::Crypto | Category::CryptoFutures, _) => Group::Crypto,
            (Category::CryptoOptions | Category::Memes, _) => Group::Crypto,
            (Category::Stocks | Category::Etfs, _) => Group::Stocks,
        };
    }
    let quoted_in = symbol.rsplit_once('-').map_or(0, |(_, quote)| quote.len());
    if symbol.ends_with("=X") {
        Group::Fx
    } else if symbol.ends_with("=F") {
        Group::Futures
    } else if symbol.starts_with('^') {
        Group::Indices
    } else if quoted_in >= 3 {
        Group::Crypto
    } else {
        Group::Stocks
    }
}

/// Where instruments from here say they come from.
pub const VENUE: &str = "yahoo";

/// The symbol of the rate that turns `from` into `to`: `EURUSD=X`, dollars per euro. Yahoo
/// quotes stablecoins as crypto: `USDT-USD`.
pub fn fx_symbol(from: &str, to: &str) -> String {
    match from {
        "USDT" | "USDC" => format!("{from}-{to}"),
        _ => format!("{from}{to}=X"),
    }
}

/// What the markets that Yahoo names no currency for are priced in.
const CURRENCIES: [(&str, &str); 8] = [
    ("^STOXX50E", "EUR"),
    ("^990100-USD-STRD", "USD"),
    ("^892400-USD-STRD", "USD"),
    ("^891800-USD-STRD", "USD"),
    ("^KS200", "KRW"),
    ("^NKVI.OS", "JPY"),
    ("HSTECH.HK", "HKD"),
    ("EURRON=X", "RON"),
];

/// What `symbol` is priced in: what Yahoo `said`, or what's known where it says nothing.
fn currency<'a>(symbol: &str, said: &'a Value) -> Option<&'a str> {
    let known = || Some(CURRENCIES.iter().find(|(known, _)| *known == symbol)?.1);
    said.as_str().filter(|said| !said.is_empty()).or_else(known)
}

fn get(url: &str) -> Result<Value, String> {
    crate::get(url, "Yahoo")
}

// --- History ---

/// The latest that Yahoo's prices come.
const LATE: Ts = 20 * 60 * SECOND;

/// How far back Yahoo keeps bars of `interval`, and how much one request may ask for.
fn limits(interval: Interval) -> (Option<Ts>, Ts) {
    match interval {
        Interval::M1 => (Some(29 * DAY), 7 * DAY),
        Interval::M5 | Interval::M15 | Interval::M30 => (Some(59 * DAY), 59 * DAY),
        Interval::H1 => (Some(729 * DAY), 729 * DAY),
        Interval::D1 | Interval::W1 => (None, Ts::MAX),
    }
}

/// `symbol`'s bars of `interval` that opened in `from..to` and have closed by now, split- and
/// dividend-adjusted. `from` is moved up to as far back as Yahoo keeps that interval.
pub fn history(symbol: &str, interval: Interval, from: Ts, to: Ts) -> Result<History, String> {
    chart(symbol, interval, from, to, true)
}

/// What a company or a fund did for those who held it when its market opened.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    /// Paid on each share, in what its prices are in.
    Dividend(f64),
    /// So many shares in place of so many: `(10, 1)`, or `(1, 8)` for one of eight. A part of it
    /// given away as another company is one too, by what its price fell: `(1281, 1000)`.
    Split(i64, i64),
}

/// The currency that what a market quotes is part of, and how many make one of it: London quotes
/// in pence, Johannesburg in cents, Tel Aviv in agorot, Kuwait in fils and Chicago's grains in US
/// cents. Any other currency is itself.
pub fn unit(quoted: &str) -> (&str, i64) {
    match quoted {
        "GBp" => ("GBP", 100),
        "ZAc" => ("ZAR", 100),
        "ILA" => ("ILS", 100),
        "USX" => ("USD", 100),
        "KWF" => ("KWD", 1000),
        currency => (currency, 1),
    }
}

/// `symbol`'s bars as [`history`]'s, but at the prices they traded at then, in what its market
/// quotes, pence or cents: with the dividends and splits they aren't adjusted for, since `from`
/// and, as one can be told of late, the week before it.
pub fn traded(
    symbol: &str,
    interval: Interval,
    from: Ts,
    to: Ts,
) -> Result<(History, Vec<(Ts, Action)>), String> {
    let actions = actions(symbol, from - 7 * DAY)?;
    let mut history = chart(symbol, interval, from, to, false)?;
    unsplit(&mut history.bars, &actions);
    Ok((history, actions))
}

/// `symbol`'s dividends, as they were paid, and splits, from `from` to now, in time order.
pub fn actions(symbol: &str, from: Ts) -> Result<Vec<(Ts, Action)>, String> {
    // They all come with bars of any length, so the longest: there are few.
    let url = format!(
        "https://query1.finance.yahoo.com/v8/finance/chart/{}?period1={}&period2={}&interval=3mo&events=div%2Csplit",
        escape(symbol),
        from.max(0) / SECOND,
        now() / SECOND
    );
    parse_actions(&get(&url)?, symbol, from)
}

/// When the regular session of `symbol`'s market began and ends: today's, or while there's none
/// the last or the next, and how far ahead of UTC its clock is.
pub fn hours(symbol: &str) -> Result<(Ts, Ts, Ts), String> {
    let url = format!(
        "https://query1.finance.yahoo.com/v8/finance/chart/{}?range=1d&interval=1d",
        escape(symbol)
    );
    parse_hours(&get(&url)?, symbol)
}

fn parse_hours(json: &Value, symbol: &str) -> Result<(Ts, Ts, Ts), String> {
    regular(&charted(json, symbol)?["meta"])
        .filter(|(start, end, _)| start < end)
        .ok_or_else(|| format!("{symbol}: Yahoo doesn't say when it trades"))
}

/// The session that a chart's `meta` has, as [`hours`].
fn regular(meta: &Value) -> Option<(Ts, Ts, Ts)> {
    let session = &meta["currentTradingPeriod"]["regular"];
    let at = |key: &str| session[key].as_i64().map(|ts| ts * SECOND);
    Some((at("start")?, at("end")?, at("gmtoffset").unwrap_or(0)))
}

fn parse_actions(json: &Value, symbol: &str, from: Ts) -> Result<Vec<(Ts, Action)>, String> {
    let events = &charted(json, symbol)?["events"];
    let of = |kind: &str| {
        events[kind]
            .as_object()
            .into_iter()
            .flat_map(|all| all.values())
    };
    let at = |event: &Value| Some(event["date"].as_i64()? * SECOND);
    let splits = of("splits").filter_map(|event| {
        // Whole numbers nearly always: the few that aren't, `1.05:1`, are kept to a millionth.
        let (new, old) = (event["numerator"].as_f64()?, event["denominator"].as_f64()?);
        let whole = new.fract() == 0.0 && old.fract() == 0.0;
        let [new, old] = [new, old].map(|n| if whole { n } else { n * 1e6 }.round() as i64);
        (new > 0 && old > 0).then_some((at(event)?, Action::Split(new, old)))
    });
    let dividends = (of("dividends")).filter_map(|event| {
        Some((
            at(event)?,
            Action::Dividend(given(event["amount"].as_f64()?)),
        ))
    });
    // Of the same day, the split first: a dividend is of the shares there are after it.
    let mut all: Vec<(Ts, Action)> = splits.chain(dividends).collect();
    all.retain(|(ts, _)| *ts >= from);
    all.sort_by_key(|(ts, _)| *ts);
    // Yahoo divides a dividend by the splits after it, as it does prices.
    let mut ratio = 1.0;
    for (_, action) in all.iter_mut().rev() {
        match action {
            Action::Split(new, old) => ratio *= *new as f64 / *old as f64,
            Action::Dividend(paid) => *paid *= ratio,
        }
    }
    Ok(all)
}

/// Puts `bars` back to what they were before the splits among `actions`.
fn unsplit(bars: &mut [Bar], actions: &[(Ts, Action)]) {
    for (ts, action) in actions {
        let Action::Split(new, old) = action else {
            continue;
        };
        let ratio = *new as f64 / *old as f64;
        let before = bars.partition_point(|bar| bar.ts < *ts);
        for bar in &mut bars[..before] {
            for price in [&mut bar.open, &mut bar.high, &mut bar.low, &mut bar.close] {
                *price = Price::from_f64(shortest((price.to_f64() * ratio) as f32));
            }
            bar.volume = Qty::from_f64((bar.volume.to_f64() / ratio).round());
        }
    }
}

/// `x` as its market gave it: Yahoo's charts hold 32-bit numbers, which make 345.67 345.6700134.
fn given(x: f64) -> f64 {
    match f64::from(x as f32) == x {
        true => shortest(x as f32),
        false => x,
    }
}

/// The number of fewest digits that `x` stands for.
fn shortest(x: f32) -> f64 {
    x.to_string().parse().unwrap_or(x.into())
}

/// [`history`], or with no `adjusted`, bars as they were quoted but for the splits since.
fn chart(
    symbol: &str,
    interval: Interval,
    from: Ts,
    to: Ts,
    adjusted: bool,
) -> Result<History, String> {
    let now = quantika_core::time::now();
    let (back, chunk) = limits(interval);
    let from = match back {
        Some(back) => from.max(now - back),
        None => from,
    };
    let to = to.min(now);
    let mut all: Option<History> = None;
    let mut start = from;
    loop {
        let end = start.saturating_add(chunk).min(to);
        let url = format!(
            "https://query1.finance.yahoo.com/v8/finance/chart/{}?period1={}&period2={}&interval={}&includeAdjustedClose=true&events=div%2Csplit",
            escape(symbol),
            start.max(0) / SECOND,
            end.max(0) / SECOND,
            interval.name()
        );
        let part = parse_chart(&get(&url)?, symbol, interval, now, adjusted)?;
        match &mut all {
            None => all = Some(part),
            Some(all) => all.bars.extend(part.bars),
        }
        if end >= to {
            break;
        }
        start = end;
    }
    let mut history = all.expect("one request at least");
    history.bars.retain(|bar| bar.ts >= from && bar.ts < to);
    dedup(&mut history.bars);
    Ok(history)
}

/// Sorted by time, and of bars at the same time only the last one Yahoo gave.
fn dedup(bars: &mut Vec<Bar>) {
    bars.sort_by_key(|bar| bar.ts); // Stable: the later of two equal stays later.
    let mut kept: Vec<Bar> = Vec::with_capacity(bars.len());
    for bar in bars.drain(..) {
        match kept.last_mut() {
            Some(last) if last.ts == bar.ts => *last = bar,
            _ => kept.push(bar),
        }
    }
    *bars = kept;
}

fn asset_class(kind: &str) -> AssetClass {
    match kind {
        "EQUITY" => AssetClass::Equity,
        "ETF" | "MUTUALFUND" => AssetClass::Etf,
        "INDEX" => AssetClass::Index,
        "FUTURE" => AssetClass::Future,
        "CURRENCY" => AssetClass::Fx,
        "CRYPTOCURRENCY" => AssetClass::Crypto,
        _ => AssetClass::Other,
    }
}

/// What Yahoo's chart answer has of `symbol`, or why it has nothing.
fn charted<'a>(json: &'a Value, symbol: &str) -> Result<&'a Value, String> {
    let result = &json["chart"]["result"][0];
    if !result.is_object() {
        let why = json["chart"]["error"]["description"].as_str();
        return Err(format!(
            "{symbol}: {}",
            why.unwrap_or("Yahoo has no data for it")
        ));
    }
    Ok(result)
}

/// The instrument and finished bars in Yahoo's chart answer, at unix time `now` in nanoseconds:
/// `adjusted` for dividends and in pounds rather than pence, or as they are.
fn parse_chart(
    json: &Value,
    symbol: &str,
    interval: Interval,
    now: Ts,
    adjusted: bool,
) -> Result<History, String> {
    let result = charted(json, symbol)?;
    let meta = &result["meta"];
    let currency = currency(symbol, &meta["currency"])
        .ok_or_else(|| format!("{symbol}: Yahoo gives no currency for it"))?;
    let (currency, per) = match adjusted {
        true => unit(currency),
        false => (currency, 1),
    };
    let scale = 1.0 / per as f64;
    let hint = meta["priceHint"].as_u64().unwrap_or(2).min(9) as i32;
    let class = asset_class(meta["instrumentType"].as_str().unwrap_or(""));
    let name = (meta["longName"].as_str())
        .or(meta["shortName"].as_str())
        .unwrap_or(symbol);
    let instrument = Instrument {
        id: InstrumentId::default(),
        symbol: symbol.to_owned(),
        venue: VENUE.to_owned(),
        asset_class: class,
        currency: currency.to_owned(),
        tick: Price::from_f64(10f64.powi(-hint) * scale).max(Price(1)),
        lot: match class {
            AssetClass::Crypto => Qty::from_f64(1e-8),
            _ => Qty::from_f64(1.0),
        },
        // ponytail: Yahoo doesn't say a future's contract size, so one unit is one point.
        multiplier: 1,
        name: name.to_owned(),
    };

    fn column(value: &Value) -> &[Value] {
        value.as_array().map_or(&[][..], |values| values)
    }
    let times = column(&result["timestamp"]);
    let quote = &result["indicators"]["quote"][0];
    let (opens, highs, lows, closes, volumes) = (
        column(&quote["open"]),
        column(&quote["high"]),
        column(&quote["low"]),
        column(&quote["close"]),
        column(&quote["volume"]),
    );
    let adjusted = match adjusted {
        true => column(&result["indicators"]["adjclose"][0]["adjclose"]),
        false => &[],
    };
    let length = interval.nanos();
    // Many exchanges' prices come late, and then so does the end of a bar.
    let heard = meta["regularMarketTime"].as_i64().map(|ts| ts * SECOND);
    let forming = |end: Ts| end > now || heard.is_some_and(|at| at < end) && now < end + LATE;
    let mut bars = Vec::with_capacity(times.len());
    for (i, time) in times.iter().enumerate() {
        let number = |column: &[Value]| column.get(i)?.as_f64().filter(|x| x.is_finite());
        let (Some(time), Some(open), Some(high), Some(low), Some(close)) = (
            time.as_i64(),
            number(opens),
            number(highs),
            number(lows),
            number(closes),
        ) else {
            continue; // A holiday, or a gap in Yahoo's data.
        };
        // The last day of some indices has only its close, and zeros for the rest.
        let [open, high, low] = [open, high, low].map(|x| if x == 0.0 { close } else { x });
        let ts = time * SECOND;
        if forming(ts + length) {
            continue;
        }
        // The adjusted close's ratio to the close carries splits and dividends to the bar.
        let factor = match number(adjusted) {
            Some(adjusted) if close != 0.0 => adjusted / close,
            _ => 1.0,
        } * scale;
        // What Yahoo calls the close of a currency's daily bar has been its price as the day
        // starts since about 2010: 0.01% from the bar's own open, where the next one's is 0.3%
        // away. A currency trades around the clock, so it closes where the next day opens, as
        // Yahoo's own closes did until then. The day going on now has its last price.
        let close = match class == AssetClass::Fx && interval == Interval::D1 {
            false => close,
            true => {
                // Not a second row of the same day, as Yahoo gives now and then.
                let mut next = (times.iter().zip(opens).skip(i + 1))
                    .filter(|(at, _)| at.as_i64() > Some(time))
                    .filter_map(|(_, open)| open.as_f64());
                match next.find(|open| *open > 0.0) {
                    Some(open) => open,
                    None if meta["regularMarketTime"].as_i64() == Some(time) => close,
                    None => continue, // Its close isn't known yet.
                }
            }
        };
        let price = |x: f64| Price::from_f64(given(x) * factor);
        let (open, high, low, close) = (price(open), price(high), price(low), price(close));
        bars.push(Bar {
            ts,
            open,
            // Yahoo now and then has a close above the high: the bar is what it says it spans.
            high: high.max(open).max(close).max(low),
            low: low.min(open).min(close).min(high),
            close,
            volume: Qty::from_f64(number(volumes).unwrap_or(0.0)),
        });
    }
    dedup(&mut bars);
    Ok(History { instrument, bars })
}

// --- Quotes, from kalipso's footer ---

const HOUR: u64 = 3600;
const DAY_SECS: u64 = 24 * HOUR;

/// The Markets tab's timeframes: how many seconds back each one's change goes, and Yahoo's range
/// and interval of the prices that reach that far. D1's, with none, is Yahoo's change since the
/// last close.
pub const TIMEFRAMES: [(&str, u64, &str); 11] = [
    ("H1", HOUR, "range=2d&interval=5m"),
    ("H4", 4 * HOUR, "range=2d&interval=5m"),
    ("D1", 0, "range=1d&interval=5m"),
    ("WK", 7 * DAY_SECS, "range=1mo&interval=1d"),
    ("MN", 30 * DAY_SECS, "range=3mo&interval=1d"),
    ("QT", 90 * DAY_SECS, "range=6mo&interval=1d"),
    ("ST", 180 * DAY_SECS, "range=1y&interval=1d"),
    ("YR", 365 * DAY_SECS, "range=2y&interval=1d"),
    ("Y3", 3 * 365 * DAY_SECS, "range=4y&interval=1wk"),
    ("Y5", 5 * 365 * DAY_SECS, "range=6y&interval=1wk"),
    ("Y10", 10 * 365 * DAY_SECS, "range=11y&interval=1wk"),
];
pub const D1: usize = 2;

#[derive(Clone, Debug, PartialEq)]
pub struct Quote {
    pub label: String,
    pub symbol: String,
    pub name: String,
    /// The last price, as Yahoo shows it with `decimals`.
    pub price: f64,
    pub decimals: usize,
    /// The change over the timeframe, in percent.
    pub change: f64,
    /// Whether its market is in its regular session.
    pub open: bool,
    /// That session, or the last one or the next: what [`hours`] says of it.
    pub hours: Option<(Ts, Ts, Ts)>,
    /// Its prices over the timeframe, as (unix time, price), from the one the change is from to
    /// now's.
    pub chart: Vec<(f64, f64)>,
}

impl Quote {
    /// The price with thousands separators: `48,111.61`.
    pub fn price_text(&self) -> String {
        self.format(self.price)
    }

    /// A price of this one's as Yahoo shows them: with its decimals, and thousands separators.
    pub fn format(&self, price: f64) -> String {
        format_price(price, self.decimals)
    }

    /// The change with an arrow, as a minus is easy to miss in thin fonts: `▲0.15%`.
    /// Under half a hundredth of a percent is flat, with no arrow.
    pub fn change_text(&self) -> String {
        match self.direction() {
            0 => "0.00%".to_owned(),
            1 => format!("▲{:.2}%", self.change),
            _ => format!("▼{:.2}%", -self.change),
        }
    }

    /// Moves to `price`, which came live: its change is from the same price as before, and its
    /// chart ends at it.
    pub fn heard(&mut self, price: f64) {
        if self.price != 0.0 {
            self.change = ((1.0 + self.change / 100.0) * price / self.price - 1.0) * 100.0;
        }
        self.price = price;
        if let Some(last) = self.chart.last_mut() {
            last.1 = price;
        }
    }

    /// 1 for up, -1 for down, 0 for flat.
    pub fn direction(&self) -> i8 {
        if self.change >= 0.005 {
            1
        } else if self.change <= -0.005 {
            -1
        } else {
            0
        }
    }
}

/// `price` with `decimals` and thousands separators: `48,111.61`.
pub fn format_price(price: f64, decimals: usize) -> String {
    let text = format!("{:.*}", decimals, price.abs());
    let (whole, fraction) = text.split_once('.').unwrap_or((&text, ""));
    let mut grouped = String::new();
    for (i, digit) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    // What's nothing at these decimals isn't below it.
    let nothing = text.bytes().all(|byte| matches!(byte, b'0' | b'.'));
    let sign = if price < 0.0 && !nothing { "-" } else { "" };
    match fraction {
        "" => format!("{sign}{grouped}"),
        _ => format!("{sign}{grouped}.{fraction}"),
    }
}

/// A symbol's last price, and the decimals Yahoo shows it with.
#[derive(Clone, Debug, PartialEq)]
pub struct LastPrice {
    pub symbol: String,
    pub price: f64,
    pub decimals: usize,
}

/// The last prices of `watch` and their change over `timeframe`, an index into [`TIMEFRAMES`], and
/// the last price of each it has one for, even if it lacks one that far back. `None` when no
/// request worked.
pub fn quotes(watch: &[Watch], timeframe: usize) -> Option<(Vec<Quote>, Vec<LastPrice>)> {
    let now = (quantika_core::time::now() / SECOND) as u64;
    let mut all = Vec::with_capacity(watch.len());
    let mut prices = Vec::with_capacity(watch.len());
    let mut any = false;
    // Yahoo's spark takes 20 symbols a request.
    for chunk in watch.chunks(20) {
        let symbols: Vec<_> = chunk.iter().map(|w| escape(&w.symbol)).collect();
        let url = format!(
            "https://query1.finance.yahoo.com/v7/finance/spark?{}&symbols={}",
            TIMEFRAMES[timeframe].2,
            symbols.join(",")
        );
        match get(&url) {
            Ok(json) => {
                any = true;
                all.extend(parse_spark(&json, chunk, now, timeframe));
                prices.extend(parse_prices(&json));
            }
            // Offline, or Yahoo down: said after one request's tries, not after every chunk's.
            Err(_) if !any => break,
            Err(_) => {}
        }
    }
    any.then_some((all, prices))
}

/// The last prices in Yahoo's answer.
fn parse_prices(json: &Value) -> Vec<LastPrice> {
    let results = json["spark"]["result"].as_array().map_or(&[][..], |r| r);
    (results.iter())
        .filter_map(|result| {
            let meta = &result["response"][0]["meta"];
            let price = meta["regularMarketPrice"].as_f64();
            Some(LastPrice {
                symbol: result["symbol"].as_str()?.to_owned(),
                price: price.filter(|price| price.is_finite())?,
                decimals: meta["priceHint"].as_u64().unwrap_or(2).min(6) as usize,
            })
        })
        .collect()
}

/// The quotes in Yahoo's answer, in `watch`'s order, open or not at unix time `now`, with their
/// change over the `timeframe`. Those it lacks, or has no number for, are left out, as are those
/// with no price that far back.
fn parse_spark(json: &Value, watch: &[Watch], now: u64, timeframe: usize) -> Vec<Quote> {
    let results = json["spark"]["result"].as_array().map_or(&[][..], |r| r);
    let back = TIMEFRAMES[timeframe].1;
    (watch.iter())
        .filter_map(|watch| {
            let result = results
                .iter()
                .find(|result| result["symbol"] == *watch.symbol)?;
            let response = &result["response"][0];
            let meta = &response["meta"];
            let price = meta["regularMarketPrice"]
                .as_f64()
                .filter(|p| p.is_finite())?;
            let times = response["timestamp"].as_array().map_or(&[][..], |t| t);
            let closes =
                (response["indicators"]["quote"][0]["close"].as_array()).map_or(&[][..], |c| c);
            let bars: Vec<(u64, f64)> = (times.iter().zip(closes))
                .filter_map(|(time, close)| Some((time.as_u64()?, close.as_f64()?)))
                .collect();
            let (change, start) = match back {
                0 => (meta["regularMarketChangePercent"].as_f64(), 0),
                // From the last close at or before then: then to within one bar.
                _ => {
                    let then = now.saturating_sub(back);
                    let start = bars.iter().rposition(|&(time, _)| time <= then)?;
                    (Some((price / bars[start].1 - 1.0) * 100.0), start)
                }
            };
            let change = change.filter(|c| c.is_finite())?;
            let chart = (bars[start..].iter())
                .map(|&(time, close)| (time as f64, close))
                .chain([(now as f64, price)])
                .collect();
            let hours = regular(meta);
            let ts = now as Ts * SECOND;
            // Nothing says it's closed, without them.
            let open = hours.is_none_or(|(start, end, _)| (start..end).contains(&ts));
            let at = meta["regularMarketTime"].as_i64().unwrap_or(0) * SECOND;
            let open = open && !shut(&watch.symbol, at, ts);
            Some(Quote {
                label: watch.label.clone(),
                symbol: watch.symbol.clone(),
                name: watch.name.clone(),
                price,
                decimals: meta["priceHint"].as_u64().unwrap_or(2).min(6) as usize,
                change,
                open,
                hours,
                chart,
            })
        })
        .collect()
}

// --- With a crumb: quotes, options, search ---

/// Yahoo's cookies and the crumb that goes with them, for what it answers only with both.
static SESSION: Mutex<Option<(String, String)>> = Mutex::new(None);

fn session() -> Result<(String, String), String> {
    // Held while one is asked for, so threads wanting one at once ask once.
    let mut held = SESSION.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(session) = held.as_ref() {
        return Ok(session.clone());
    }
    let jar = crate::curl_out(&["-c", "-", "-o", crate::os::NOWHERE, "https://fc.yahoo.com/"])
        .map_err(|err| format!("Yahoo: {err}"))?;
    let cookie = cookies(&String::from_utf8_lossy(&jar)).ok_or("Yahoo gave no cookie")?;
    let header = format!("Cookie: {cookie}");
    let crumb = crate::curl_out(&[
        "-H",
        &header,
        "https://query1.finance.yahoo.com/v1/test/getcrumb",
    ])
    .map_err(|err| format!("Yahoo: {err}"))?;
    let crumb = String::from_utf8_lossy(&crumb).trim().to_owned();
    if crumb.is_empty() || crumb.len() > 64 || crumb.contains(['<', '{', ' ']) {
        let said: String = crumb.chars().take(80).collect();
        return Err(format!("Yahoo gave no crumb: {said}"));
    }
    *held = Some((cookie, crumb));
    Ok(held.clone().unwrap_or_default())
}

/// The cookies of a jar as curl writes it, as a request sends them: `A3=…; B=…`.
fn cookies(jar: &str) -> Option<String> {
    let all: Vec<String> = (jar.lines())
        .filter_map(|line| {
            // HttpOnly cookies' lines start like comments.
            let line = line.strip_prefix("#HttpOnly_").unwrap_or(line);
            let fields: Vec<&str> = line.split('\t').collect();
            match fields[..] {
                [_, _, _, _, _, name, value] if !line.starts_with('#') => {
                    Some(format!("{name}={value}"))
                }
                _ => None,
            }
        })
        .collect();
    (!all.is_empty()).then(|| all.join("; "))
}

/// Whether Yahoo turned the crumb away, under whichever of its answers' names.
fn unauthorized(json: &Value) -> bool {
    let objects = json
        .as_object()
        .into_iter()
        .flat_map(|object| object.values());
    objects
        .into_iter()
        .any(|answer| answer["error"]["code"] == "Unauthorized")
}

/// `url`'s answer, asked with a crumb: a new one if Yahoo turns the one it has away.
fn crumbed(url: &str) -> Result<Value, String> {
    for _ in 0..2 {
        let (cookie, crumb) = session()?;
        let joined = if url.contains('?') { '&' } else { '?' };
        let url = format!("{url}{joined}crumb={}", escape(&crumb));
        let json = crate::curl(&["-H", &format!("Cookie: {cookie}"), &url], "Yahoo")?;
        if !unauthorized(&json) {
            return Ok(json);
        }
        *SESSION.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }
    Err("Yahoo turned away a new crumb too".into())
}

/// Where a symbol is now, as Yahoo's quotes have it. An option, which can go without a trade for
/// days, is at the middle of its bid and ask.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapshot {
    pub symbol: String,
    pub name: String,
    /// Its prices': `GBp` is pence.
    pub currency: String,
    pub price: f64,
    /// When it last traded, at that price: most exchanges' come 10 to 20 minutes late.
    pub at: Ts,
    /// How many minutes late, by what Yahoo says.
    pub delay: u64,
    /// Whether its market is in its regular session.
    pub open: bool,
    /// Since the last close, in percent.
    pub change: f64,
    pub decimals: usize,
    /// Where today started, or the last day it traded, and how far it went.
    pub day_open: Option<f64>,
    pub day_high: Option<f64>,
    pub day_low: Option<f64>,
    /// Today's, in units.
    pub volume: Option<f64>,
    /// What all its shares are worth, in its currency's units.
    pub market_cap: Option<f64>,
    pub year_low: Option<f64>,
    pub year_high: Option<f64>,
    /// Its price over its last year's earnings.
    pub pe: Option<f64>,
    /// What an option is on, or the contract a future's symbol stands for now: `GCG27.CMX` for
    /// `GC=F`.
    pub underlying: Option<String>,
    /// The day it expires, UTC's midnight: ask of the contract itself, as `=F`'s can be the last's.
    pub expires: Option<Ts>,
    /// `EQUITY`, `ETF`, `INDEX`, `CURRENCY`, `FUTURE`, `CRYPTOCURRENCY`…
    pub kind: String,
    pub exchange: String,
    /// How far ahead of UTC its exchange's clock is.
    pub zone: Ts,
}

impl Snapshot {
    pub fn class(&self) -> AssetClass {
        asset_class(&self.kind)
    }
}

/// The months a future's contracts are named after, from January.
const MONTHS: &str = "FGHJKMNQUVXZ";

/// A dated contract's name without its month, and its exchange: `ES` and `CME` of `ESH27.CME`.
fn dated(symbol: &str) -> Option<(&str, &str)> {
    let (name, exchange) = symbol.rsplit_once('.')?;
    let (root, month) = name.split_at_checked(name.len().checked_sub(3)?)?;
    let month = month.as_bytes();
    let known = MONTHS.as_bytes().contains(&month[0]) && month[1..].iter().all(u8::is_ascii_digit);
    let listed = ["CME", "CBT", "CMX", "NYM", "NYB"].contains(&exchange);
    (known && listed && !root.is_empty()).then_some((root, exchange))
}

/// The future that `symbol` is, whichever its month: `ES=F` for that and for `ESH27.CME`. None if
/// it's not a future.
pub fn front(symbol: &str) -> Option<String> {
    match symbol.ends_with("=F") {
        true => Some(symbol.to_owned()),
        false => dated(symbol).map(|(root, _)| format!("{root}=F")),
    }
}

/// Every contract that trades of the future that `contract` is one of, as they are now, the first
/// to expire first.
pub fn contracts(contract: &str) -> Result<Vec<Snapshot>, String> {
    let (root, exchange) = dated(contract).ok_or_else(|| format!("{contract} has no month"))?;
    let year = time::fmt_date(now())[2..4]
        .parse::<u32>()
        .unwrap_or_default();
    // Nobody trades those further than that.
    let all: Vec<String> = (year..year + 3)
        .flat_map(|year| (MONTHS.chars()).map(move |month| format!("{month}{year:02}")))
        .map(|month| format!("{root}{month}.{exchange}"))
        .collect();
    let all: Vec<&str> = all.iter().map(String::as_str).collect();
    let mut found = quote(&all)?;
    found.retain(|one| one.expires.is_some());
    found.sort_by_key(|one| one.expires);
    Ok(found)
}

/// What's asked of each symbol: Yahoo sends twice as much unasked.
const FIELDS: &str = "longName,shortName,currency,regularMarketPrice,regularMarketTime,\
    exchangeDataDelayedBy,marketState,regularMarketChangePercent,priceHint,regularMarketOpen,\
    regularMarketDayHigh,regularMarketDayLow,regularMarketVolume,marketCap,fiftyTwoWeekLow,\
    fiftyTwoWeekHigh,trailingPE,quoteType,fullExchangeName,underlyingSymbol,expireDate,\
    gmtOffSetMilliseconds,bid,ask";

/// What Yahoo has now of each of `symbols` it knows, in their order.
pub fn quote(symbols: &[&str]) -> Result<Vec<Snapshot>, String> {
    let mut all = Vec::with_capacity(symbols.len());
    for chunk in symbols.chunks(500) {
        let escaped: Vec<String> = chunk.iter().map(|symbol| escape(symbol)).collect();
        let url = format!(
            "https://query1.finance.yahoo.com/v7/finance/quote?symbols={}&fields={FIELDS}",
            escaped.join(",")
        );
        let found = parse_quote(&crumbed(&url)?, now());
        all.extend(
            chunk
                .iter()
                .filter_map(|s| found.iter().find(|f| f.symbol == *s).cloned()),
        );
    }
    Ok(all)
}

/// When the currency or the future `symbol` trades: from which times of New York's day, and for how
/// long. None for other markets, and those that trade at all hours or by other clocks.
///
/// They're the ones that its bars of 2026 start and end at.
fn sessions(symbol: &str) -> Option<&'static [(Ts, Ts)]> {
    const H: Ts = time::HOUR;
    const M: Ts = time::MINUTE;
    if symbol.ends_with("=X") {
        // From midnight on Monday in London to Friday evening.
        return Some(&[(19 * H, 118 * H)]);
    }
    if symbol == "DX-Y.NYB" {
        // The dollar's index, by its futures.
        return Some(&[(19 * H + 45 * M, 22 * H + 15 * M)]);
    }
    Some(match front(symbol)?.trim_end_matches("=F") {
        "BTC" | "ETH" | "MBT" | "MET" | "TTF" => return None,
        "ZC" | "ZW" | "KE" | "ZS" | "ZM" | "ZL" | "ZO" => {
            &[(9 * H + 30 * M, 4 * H + 50 * M), (20 * H, 12 * H + 45 * M)]
        }
        "ZR" => &[(9 * H + 30 * M, 4 * H + 50 * M), (20 * H, 2 * H)],
        "LE" | "GF" | "HE" => &[(9 * H + 30 * M, 4 * H + 35 * M)],
        "LBR" => &[(10 * H, 6 * H + 5 * M)],
        "SB" => &[(3 * H + 30 * M, 9 * H + 30 * M)],
        "KC" => &[(4 * H + 15 * M, 9 * H + 15 * M)],
        "CC" => &[(4 * H + 45 * M, 8 * H + 45 * M)],
        "OJ" => &[(8 * H, 6 * H)],
        "CT" => &[(21 * H, 17 * H + 20 * M)],
        // An hour's break a day.
        _ => &[(18 * H, 23 * H)],
    })
}

/// Whether `symbol`, a currency or a future last traded `at`, is shut at `now`: out of its hours,
/// or until its first price in them. Yahoo has them always open, on a Sunday too.
fn shut(symbol: &str, at: Ts, now: Ts) -> bool {
    hours_at(symbol, now).is_some_and(|(start, _)| at < start)
}

/// From when to when `symbol`, a currency or a future, trades at `now`, or will next if it doesn't.
/// None for those whose hours aren't known. Holidays aren't.
pub fn hours_at(symbol: &str, now: Ts) -> Option<(Ts, Ts)> {
    let sessions = sessions(symbol)?;
    let zone = time::new_york(now);
    let today = (now + zone).div_euclid(DAY);
    let there = (today - 6..today + 7)
        .flat_map(|day| (sessions.iter()).map(move |(from, long)| (day * DAY + from, *long)));
    // An evening's is the next day's. A currency's is the whole week's.
    let starts = |at: Ts| match symbol.ends_with("=X") {
        true => time::weekday(at) == "Sun",
        false => !["Sat", "Sun"].contains(&time::weekday(at + 7 * time::HOUR)),
    };
    (there.filter(|(start, _)| starts(*start)))
        .map(|(start, long)| (start - time::new_york(start - zone), long))
        .map(|(start, long)| (start, start + long))
        .find(|(_, end)| *end > now)
}

/// The quotes in Yahoo's answer, at unix time `now` in nanoseconds.
fn parse_quote(json: &Value, now: Ts) -> Vec<Snapshot> {
    let number = |row: &Value, key: &str| row[key].as_f64().filter(|n| n.is_finite());
    // Some indices' ranges are zeros.
    let some = |row: &Value, key: &str| number(row, key).filter(|n| *n != 0.0);
    let text = |row: &Value, key: &str| row[key].as_str().unwrap_or("").to_owned();
    (crate::rows(&json["quoteResponse"]["result"]).iter())
        .filter_map(|row| {
            let symbol = row["symbol"].as_str()?;
            let at = row["regularMarketTime"].as_i64().unwrap_or(0) * SECOND;
            let delay = row["exchangeDataDelayedBy"].as_u64().unwrap_or(0);
            let zone = row["gmtOffSetMilliseconds"].as_i64().unwrap_or(0) * SECOND / 1000;
            let open = row["marketState"] == "REGULAR" && !shut(symbol, at, now);
            let last = number(row, "regularMarketPrice");
            let day = |key| some(row, key).filter(|_| row["quoteType"] != "OPTION");
            let (price, at, open) = match (row["quoteType"] == "OPTION", some(row, "ask")) {
                (false, _) => (last?, at, open),
                // With nobody quoting it, all there is is its last trade.
                (true, None) => (last?, at, open),
                (true, Some(ask)) => {
                    let price = match (some(row, "bid"), last) {
                        (Some(bid), _) => (bid + ask) / 2.0,
                        // Nobody wants it: half of what's asked can be a lot more than it's worth.
                        (None, last) => last.unwrap_or(ask).min(ask / 2.0),
                    };
                    // Its quotes are as late as its trades: what they say of a session comes later.
                    let quoted = now - delay as Ts * time::MINUTE;
                    let began = (quoted + zone).rem_euclid(DAY) >= OPENS;
                    let at = if open && began { quoted } else { at };
                    (price.max(0.01), at, open && began)
                }
            };
            Some(Snapshot {
                symbol: symbol.to_owned(),
                name: (row["longName"].as_str().or(row["shortName"].as_str()))
                    .unwrap_or("")
                    .to_owned(),
                currency: currency(symbol, &row["currency"]).unwrap_or("").to_owned(),
                price,
                at,
                delay,
                open,
                change: number(row, "regularMarketChangePercent").unwrap_or(0.0),
                decimals: row["priceHint"].as_u64().unwrap_or(2).min(6) as usize,
                day_open: day("regularMarketOpen"),
                day_high: day("regularMarketDayHigh"),
                day_low: day("regularMarketDayLow"),
                volume: number(row, "regularMarketVolume"),
                market_cap: number(row, "marketCap"),
                year_low: some(row, "fiftyTwoWeekLow"),
                year_high: some(row, "fiftyTwoWeekHigh"),
                pe: number(row, "trailingPE"),
                underlying: row["underlyingSymbol"].as_str().map(str::to_owned),
                expires: row["expireDate"].as_i64().map(|at| at * SECOND),
                kind: text(row, "quoteType"),
                exchange: text(row, "fullExchangeName"),
                zone,
            })
        })
        .collect()
}

/// When the US exchanges open, on their own clock.
const OPENS: Ts = 9 * time::HOUR + 30 * time::MINUTE;

/// When the options of a day Yahoo names by its midnight expire.
// ponytail: 4pm in New York in winter, an hour late in summer; a time zone table if it matters.
const CLOSE: Ts = 21 * 3600 * SECOND;

/// The days `symbol`'s options expire, the soonest first: none if it has none.
pub fn expiries(symbol: &str) -> Result<Vec<Ts>, String> {
    Ok(page(symbol, None)?.1)
}

/// The options on `symbol`: of `expiry` only, or of every expiry, asked for four at a time.
pub fn chain(symbol: &str, expiry: Option<Ts>) -> Result<Chain, String> {
    let (first, expiries) = match expiry {
        Some(expiry) => page(symbol, Some(expiry))?,
        None => page(symbol, None)?,
    };
    let mut contracts = first.contracts;
    if expiry.is_none() {
        let rest: Vec<Ts> = (expiries.iter().copied())
            .filter(|at| !contracts.iter().any(|c| c.expiry == *at))
            .collect();
        for four in rest.chunks(4) {
            let pages = thread::scope(|scope| {
                let asked: Vec<_> = (four.iter())
                    .map(|&at| scope.spawn(move || page(symbol, Some(at))))
                    .collect();
                (asked.into_iter())
                    .map(|asked| {
                        asked
                            .join()
                            .unwrap_or_else(|_| Err("its thread failed".into()))
                    })
                    .collect::<Vec<_>>()
            });
            for page in pages {
                contracts.extend(page?.0.contracts);
            }
        }
    }
    if contracts.is_empty() && expiries.is_empty() {
        return Err(format!("Yahoo has no options on {symbol}"));
    }
    let mut chain = Chain::new(first.price, &first.currency, contracts);
    // Every expiry, not only those asked for.
    chain.expiries = expiries;
    let mut chain = chain.only(expiry);
    // With the market shut it has no bids or asks, and its volatility is noise.
    if (chain.contracts.iter()).any(|c| c.bid.is_none() && c.ask.is_none()) {
        chain.imply(rate().unwrap_or(0.0), now());
    }
    Ok(chain)
}

/// The 13-week Treasury bill's yield, ^IRX's, a year: the rate options here are valued at.
pub fn rate() -> Result<f64, String> {
    let bill = quote(&["^IRX"])?;
    (bill.first())
        .map(|bill| bill.price / 100.0)
        .ok_or_else(|| "Yahoo has no ^IRX".into())
}

/// The options of one of `symbol`'s expiries, the soonest's with none, and when they all are.
fn page(symbol: &str, expiry: Option<Ts>) -> Result<(Chain, Vec<Ts>), String> {
    let date = expiry.map_or(String::new(), |at| {
        format!("?date={}", at.div_euclid(DAY) * DAY / SECOND)
    });
    let url = format!(
        "https://query2.finance.yahoo.com/v7/finance/options/{}{date}",
        escape(symbol)
    );
    let json = crumbed(&url)?;
    let result = &json["optionChain"]["result"][0];
    if result.is_null() {
        let said = json["optionChain"]["error"]["description"].as_str();
        return Err(format!("Yahoo: {}", said.unwrap_or("no such symbol")));
    }
    Ok(parse_page(result))
}

fn parse_page(result: &Value) -> (Chain, Vec<Ts>) {
    let quote = &result["quote"];
    let price = quote["regularMarketPrice"].as_f64().unwrap_or(0.0);
    let currency = quote["currency"].as_str().unwrap_or("USD");
    let expiries: Vec<Ts> = (crate::rows(&result["expirationDates"]).iter())
        .filter_map(|at| Some(at.as_i64()? * SECOND + CLOSE))
        .collect();
    let options = &result["options"][0];
    let number = |row: &Value, key: &str| row[key].as_f64().filter(|n| n.is_finite());
    let contracts = [("calls", true), ("puts", false)]
        .into_iter()
        .flat_map(|(side, call)| {
            (crate::rows(&options[side]).iter()).filter_map(move |row| {
                let at = row["expiration"].as_i64()?;
                Some(Contract {
                    symbol: row["contractSymbol"].as_str()?.to_owned(),
                    expiry: at.div_euclid(86_400) * DAY + CLOSE,
                    strike: number(row, "strike")?,
                    call,
                    // None bid is 0.
                    bid: number(row, "bid").filter(|bid| *bid > 0.0),
                    ask: number(row, "ask").filter(|ask| *ask > 0.0),
                    last: number(row, "lastPrice").filter(|last| *last > 0.0),
                    mark: None,
                    iv: number(row, "impliedVolatility").filter(|iv| *iv > 0.0),
                    volume: number(row, "volume"),
                    open_interest: number(row, "openInterest"),
                    underlying: price,
                    greeks: None,
                })
            })
        });
    let chain = Chain::new(price, currency, contracts.collect());
    (chain, expiries)
}

/// A symbol Yahoo found.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub symbol: String,
    pub name: String,
    /// `EQUITY`, `ETF`, `INDEX`…
    pub kind: String,
    pub exchange: String,
    pub sector: String,
}

/// What Yahoo finds for `text`: symbols and names.
pub fn search(text: &str) -> Result<Vec<Found>, String> {
    let url = format!(
        "https://query1.finance.yahoo.com/v1/finance/search?q={}&quotesCount=20&newsCount=0",
        escape(text)
    );
    Ok(parse_search(&get(&url)?))
}

fn parse_search(json: &Value) -> Vec<Found> {
    let text = |row: &Value, key: &str| row[key].as_str().unwrap_or("").to_owned();
    (crate::rows(&json["quotes"]).iter())
        .filter_map(|row| {
            Some(Found {
                symbol: row["symbol"].as_str()?.to_owned(),
                name: (row["longname"].as_str().or(row["shortname"].as_str()))
                    .unwrap_or("")
                    .to_owned(),
                kind: text(row, "quoteType"),
                exchange: text(row, "exchDisp"),
                sector: text(row, "sector"),
            })
        })
        .collect()
}

/// The symbols trending in a country, as Yahoo has them: `US`, `GB`, `JP`.
pub fn trending(country: &str) -> Result<Vec<String>, String> {
    let url = format!(
        "https://query1.finance.yahoo.com/v1/finance/trending/{}?count=25",
        escape(country)
    );
    let json = get(&url)?;
    let quotes = &json["finance"]["result"][0]["quotes"];
    Ok((crate::rows(quotes).iter())
        .filter_map(|row| Some(row["symbol"].as_str()?.to_owned()))
        .collect())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn parse_chart(
        json: &Value,
        symbol: &str,
        every: Interval,
        now: Ts,
    ) -> Result<History, String> {
        super::parse_chart(json, symbol, every, now, true)
    }

    fn defaults() -> Vec<Watch> {
        (super::defaults())
            .map(|&(label, symbol, name)| Watch {
                symbol: symbol.into(),
                label: label.into(),
                name: name.into(),
            })
            .collect()
    }

    #[test]
    fn a_contract_names_its_future() {
        for (symbol, future) in [
            ("ESH27.CME", Some("ES=F")),
            ("6EZ26.CME", Some("6E=F")),
            ("GC=F", Some("GC=F")),
            // Shares and funds elsewhere, and what only looks like a month.
            ("SAP.DE", None),
            ("ESA27.CME", None),
            ("H27.CME", None),
            ("ñH27.CME", Some("ñ=F")),
            ("éé.CME", None),
            ("AAPL", None),
        ] {
            assert_eq!(front(symbol).as_deref(), future, "{symbol}");
        }
    }

    #[test]
    fn a_jar_s_cookies_are_sent_back_http_only_too() {
        let jar = "# Netscape HTTP Cookie File\n\n#HttpOnly_.yahoo.com\tTRUE\t/\tTRUE\t1798000000\tA3\td=AQAB\n\
                   .yahoo.com\tTRUE\t/\tFALSE\t0\tB\tx1\n";
        assert_eq!(cookies(jar).unwrap(), "A3=d=AQAB; B=x1");
        assert_eq!(cookies("# Netscape HTTP Cookie File\n"), None);
    }

    #[test]
    fn a_crumb_turned_away_is_seen_under_any_answer() {
        let error = json!({"code": "Unauthorized", "description": "Invalid Crumb"});
        assert!(unauthorized(
            &json!({"finance": {"result": null, "error": error}})
        ));
        assert!(unauthorized(
            &json!({"optionChain": {"result": [], "error": error}})
        ));
        assert!(!unauthorized(
            &json!({"quoteResponse": {"result": [], "error": null}})
        ));
    }

    #[test]
    fn quotes_have_their_market_s_size_and_range() {
        let json = json!({"quoteResponse": {"result": [
            {"symbol": "SHEL.L", "currency": "GBp", "regularMarketPrice": 2741.5,
                "regularMarketChangePercent": -0.4, "regularMarketVolume": 9.1e6,
                "marketCap": 1.6e11, "fiftyTwoWeekLow": 2300.0, "fiftyTwoWeekHigh": 2950.0,
                "shortName": "SHELL PLC", "longName": "Shell plc", "priceHint": 2,
                "quoteType": "EQUITY", "fullExchangeName": "LSE", "regularMarketTime": 1798115700,
                "marketState": "REGULAR", "exchangeDataDelayedBy": 15,
                "regularMarketOpen": 2750.0, "regularMarketDayHigh": 2751.5},
            {"symbol": "^STOXX50E", "regularMarketPrice": 6257.19, "marketState": "CLOSED",
                "regularMarketDayHigh": 0.0},
            {"symbol": "GC=F", "regularMarketPrice": 3654.7, "currency": "USD",
                "underlyingSymbol": "GCG27.CMX", "expireDate": 1803427200},
            {"symbol": "NOPRICE"}]}});
        let got = parse_quote(&json, 0);
        assert_eq!(got.len(), 3);
        assert_eq!(got[2].underlying.as_deref(), Some("GCG27.CMX"));
        assert_eq!(got[2].expires, time::parse_date("2027-02-24"));
        assert_eq!((&got[0].underlying, got[0].expires), (&None, None));
        assert_eq!(
            (got[0].at, got[0].delay, got[0].open),
            (1_798_115_700 * SECOND, 15, true)
        );
        assert_eq!((got[0].day_high, got[0].day_low), (Some(2751.5), None));
        // Yahoo doesn't say what it's in, and has no day of it.
        let index = (got[1].currency.as_str(), got[1].open, got[1].day_high);
        assert_eq!(index, ("EUR", false, None));
        assert_eq!(
            (got[0].name.as_str(), got[0].currency.as_str()),
            ("Shell plc", "GBp")
        );
        assert_eq!(
            (got[0].market_cap, got[0].pe, got[0].year_high),
            (Some(1.6e11), None, Some(2950.0))
        );
    }

    #[test]
    fn an_option_is_at_the_middle_of_its_quotes_once_they_are_of_today() {
        let at = |text: &str| time::parse_rfc3339(text).unwrap();
        // It last traded on Wednesday, for 13.20, and it's Thursday the 24th in New York.
        let look = |bid: f64, ask: f64, state: &str, now: &str| {
            let json = json!({"quoteResponse": {"result": [{"symbol": "SPY270219C00740000",
                "quoteType": "OPTION", "marketState": state, "currency": "USD",
                "regularMarketPrice": 13.2, "bid": bid, "ask": ask, "exchangeDataDelayedBy": 20,
                "regularMarketTime": at("2026-12-23T20:59:00Z") / SECOND,
                "regularMarketDayHigh": 13.9, "regularMarketDayLow": 12.8,
                "gmtOffSetMilliseconds": -18_000_000, "underlyingSymbol": "SPY"}]}});
            let one = parse_quote(&json, at(now)).remove(0);
            assert_eq!((one.day_high, one.day_low), (None, None), "of its trades");
            assert_eq!(one.underlying.as_deref(), Some("SPY"));
            (one.price, one.at, one.open)
        };
        let (last, noon) = (at("2026-12-23T20:59:00Z"), "2026-12-24T17:00:00Z");
        let quoted = at("2026-12-24T16:40:00Z");
        assert_eq!(look(13.0, 14.0, "REGULAR", noon), (13.5, quoted, true));
        // Its quotes of ten minutes into the session are still yesterday's.
        let early = look(13.0, 14.0, "REGULAR", "2026-12-24T14:40:00Z");
        assert_eq!(early, (13.5, last, false));
        assert_eq!(look(13.0, 14.0, "CLOSED", noon), (13.5, last, false));
        // Nobody bids, and nobody quotes it at all.
        assert_eq!(look(0.0, 0.1, "REGULAR", noon).0, 0.05);
        assert_eq!(look(0.0, 0.0, "REGULAR", noon), (13.2, last, true));
    }

    #[test]
    fn currencies_and_futures_trade_by_new_york_s_clock() {
        let at = |text: &str| time::parse_rfc3339(&format!("{text}:00Z")).unwrap();
        let trades = |symbol: &str, now: &str| {
            let (start, end) = hours_at(symbol, at(now)).unwrap();
            [start, end].map(|ts| time::fmt_rfc3339(ts)[5..16].to_owned())
        };
        // On a Sunday, 2026-12-27: the futures before currencies, and grains.
        let sunday = "2026-12-27T17:00";
        for (symbol, hours) in [
            ("ES=F", ["12-27T23:00", "12-28T22:00"]),
            ("ESH27.CME", ["12-27T23:00", "12-28T22:00"]),
            ("EURUSD=X", ["12-28T00:00", "01-01T22:00"]),
            ("ZC=F", ["12-28T01:00", "12-28T13:45"]),
            ("CT=F", ["12-28T02:00", "12-28T19:20"]),
            ("KC=F", ["12-28T09:15", "12-28T18:30"]),
            ("LE=F", ["12-28T14:30", "12-28T19:05"]),
            ("DX-Y.NYB", ["12-28T00:45", "12-28T23:00"]),
        ] {
            assert_eq!(trades(symbol, sunday), hours, "{symbol}");
            assert!(shut(symbol, at("2026-12-24T19:00"), at(sunday)), "{symbol}");
        }
        // While they trade, in the day's break and in the one that grains have, and on a Friday.
        let gold = |now: &str| trades("GC=F", now)[0].clone();
        assert_eq!(gold("2026-12-28T21:59"), "12-27T23:00");
        assert_eq!(gold("2026-12-28T22:00"), "12-28T23:00");
        assert_eq!(trades("ZC=F", "2026-12-28T13:50")[0], "12-28T14:30");
        assert_eq!(gold("2027-01-01T22:30"), "01-03T23:00");
        // Summer's time starts in between.
        assert_eq!(gold("2027-03-12T23:00"), "03-14T22:00");
        assert_eq!(trades("EURUSD=X", "2026-07-04T12:00")[0], "07-05T23:00");
        // These do at all hours, and those by their exchange's.
        for symbol in ["BTC=F", "BTC-USD", "AAPL"] {
            assert_eq!(hours_at(symbol, at(sunday)), None, "{symbol}");
        }
    }

    #[test]
    fn a_currency_is_open_from_the_week_s_first_price_to_friday_evening() {
        let at = |text: &str| time::parse_rfc3339(text).unwrap();
        let open = |last: &str, now: &str| {
            let json = json!({"quoteResponse": {"result": [{"symbol": "EURUSD=X",
                "quoteType": "CURRENCY", "marketState": "REGULAR", "currency": "USD",
                "regularMarketPrice": 1.07, "regularMarketTime": at(last) / SECOND}]}});
            parse_quote(&json, at(now))[0].open
        };
        // 2026-12-18 was a Friday.
        assert!(open("2026-12-18T21:59:00Z", "2026-12-18T21:59:30Z"));
        assert!(!open("2026-12-18T22:29:00Z", "2026-12-18T22:30:00Z"));
        assert!(!open("2026-12-18T22:29:00Z", "2026-12-20T12:00:00Z"));
        // Trading again, but Yahoo's last price is from before the weekend.
        assert!(!open("2026-12-18T22:29:00Z", "2026-12-20T23:00:00Z"));
        assert!(open("2026-12-21T00:00:00Z", "2026-12-21T00:00:10Z"));
        assert!(
            open("2026-12-21T00:00:00Z", "2026-12-23T12:00:00Z"),
            "a rare one"
        );
    }

    #[test]
    fn an_options_page_is_its_expiry_s_contracts_and_every_expiry() {
        let json = json!({"underlyingSymbol": "SPY", "expirationDates": [1798070400, 1798243200],
            "quote": {"regularMarketPrice": 719.5, "currency": "USD"},
            "options": [{"expirationDate": 1798070400,
                "calls": [{"contractSymbol": "SPY261224C00719000", "strike": 719.0, "lastPrice": 2.1,
                    "bid": 2.0, "ask": 2.2, "volume": 900, "openInterest": 4000,
                    "impliedVolatility": 0.12, "expiration": 1798070400}],
                "puts": [{"contractSymbol": "SPY261224P00719000", "strike": 719.0, "lastPrice": 0,
                    "bid": 0, "ask": 1.5, "impliedVolatility": 0.00001, "expiration": 1798070400}]}]});
        let (chain, expiries) = parse_page(&json);
        assert_eq!(expiries.len(), 2);
        assert_eq!(quantika_core::time::fmt_ts(expiries[0]), "2026-12-24 21:00");
        assert_eq!(chain.expiries, expiries[..1]);
        let [call, put] = &chain.contracts[..] else {
            panic!("{chain:?}")
        };
        assert!(call.call && !put.call);
        assert_eq!(
            (call.bid, call.iv, call.underlying),
            (Some(2.0), Some(0.12), 719.5)
        );
        assert_eq!((put.bid, put.last, put.ask), (None, None, Some(1.5)));
        // Implied volatility of nothing is none.
        assert!(put.iv.unwrap() > 0.0);
    }

    #[test]
    fn found_symbols_have_their_names_and_kinds() {
        let json = json!({"quotes": [{"symbol": "RHM.DE", "shortname": "RHEINMETALL AG",
            "longname": "Rheinmetall AG", "exchDisp": "XETRA", "quoteType": "EQUITY",
            "sector": "Industrials"}, {"index": "quotes"}]});
        let got = parse_search(&json);
        assert_eq!(
            got,
            [Found {
                symbol: "RHM.DE".into(),
                name: "Rheinmetall AG".into(),
                kind: "EQUITY".into(),
                exchange: "XETRA".into(),
                sector: "Industrials".into(),
            }]
        );
    }

    #[test]
    fn a_symbol_goes_into_a_url_whole() {
        let escaped = ["^GSPC", "GC=F", "M&M.NS", "BRK-B"].map(escape);
        assert_eq!(escaped, ["%5EGSPC", "GC%3DF", "M%26M.NS", "BRK-B"]);
    }

    #[test]
    fn a_symbol_s_group_is_its_default_s_or_what_its_suffix_says() {
        let groups = [
            "^VIX", "2YY=F", "JPY=X", "GC=F", "BRK-B", "EURNOK=X", "ES=F", "^STOXX",
        ]
        .map(group);
        use Group::*;
        assert_eq!(
            groups,
            [Volatility, Rates, Fx, Metals, Stocks, Fx, Futures, Indices]
        );
        let groups = ["PEPE-USD", "ETH-EUR", "RDS-A", "SAN.MC", "SPY"].map(group);
        assert_eq!(groups, [Crypto, Crypto, Stocks, Stocks, Stocks]);
        // Those the library has are where it has them.
        let groups = ["399001.SZ", "TLT", "ZN=F", "HE=F", "binance:BTCUSDT"].map(group);
        assert_eq!(groups, [Indices, Rates, Futures, Agriculture, Crypto]);
        let mut seen = std::collections::HashSet::new();
        for (expected, markets) in DEFAULTS {
            for &(label, symbol, _) in markets {
                assert!(seen.insert(symbol), "{symbol} twice");
                assert_eq!(group(symbol), expected, "{label}");
            }
        }
        assert!(DEFAULTS.is_sorted_by_key(|(group, _)| *group));
    }

    #[test]
    fn quotes_come_in_the_watchlists_order_with_yahoos_decimals_and_sessions() {
        let meta = |price: f64, change: f64, hint: u64| {
            json!([{ "meta": {
                "regularMarketPrice": price,
                "regularMarketChangePercent": change,
                "priceHint": hint,
                "currentTradingPeriod": { "regular": { "start": 100, "end": 200 } },
            }}])
        };
        let json = json!({ "spark": { "result": [
            { "symbol": "EURUSD=X", "response": meta(1.085, -0.4231, 4) },
            { "symbol": "^GSPC", "response": meta(7258.07, 0.014, 2) },
            { "symbol": "BTC-USD", "response": [{ "meta": {} }] },
            { "symbol": "ETH-USD", "response": [{ "meta": { "regularMarketPrice": "1" } }] },
            { "symbol": "NOPE", "response": meta(1.0, 1.0, 2) },
        ]}});
        let watch = defaults();
        let one = json!({ "chart": { "result": [{ "meta": {
            "currentTradingPeriod": { "regular": { "start": 100, "end": 200, "gmtoffset": -50 } },
        }}]}});
        assert_eq!(
            parse_hours(&one, "SPY"),
            Ok((100 * SECOND, 200 * SECOND, -50 * SECOND))
        );
        let quotes = parse_spark(&json, &watch, 150, D1);
        let got: Vec<_> = (quotes.iter())
            .map(|q| (q.label.as_str(), q.price_text(), q.change_text(), q.open))
            .collect();
        assert_eq!(
            got,
            [
                ("SP500", "7,258.07".into(), "▲0.01%".into(), true),
                ("EURUSD", "1.0850".into(), "▼0.42%".into(), true),
            ],
            "BTC and ETH have no price, and NOPE isn't watched"
        );
        assert!(
            parse_spark(&json, &watch, 200, D1).iter().all(|q| !q.open),
            "closed"
        );
        for garbage in [
            json!({ "finance": { "error": {} } }),
            json!(null),
            json!({ "spark": { "result": "no" } }),
        ] {
            assert!(parse_spark(&garbage, &watch, 0, D1).is_empty());
            assert!(parse_prices(&garbage).is_empty());
        }
    }

    #[test]
    fn changes_over_a_timeframe_start_at_the_last_close_before_it() {
        let json = json!({ "spark": { "result": [{ "symbol": "^GSPC", "response": [{
            "meta": { "regularMarketPrice": 110.0 },
            "timestamp": [0, 1000, 2000, 3000],
            "indicators": { "quote": [{ "close": [90.0, 100.0, null, 105.0] }] },
        }]}]}});
        // Its last price is known however short its history is.
        let young = json!({ "spark": { "result": [{ "symbol": "^GSPC", "response": [{
            "meta": { "regularMarketPrice": 110.0 },
            "timestamp": [DAY_SECS, 2 * DAY_SECS],
            "indicators": { "quote": [{ "close": [100.0, 105.0] }] },
        }]}]}});
        let far = TIMEFRAMES.len() - 1;
        assert!(parse_spark(&young, &defaults(), 3 * DAY_SECS, far).is_empty());
        assert_eq!(parse_prices(&young), parse_prices(&json));
        let last = LastPrice {
            symbol: "^GSPC".into(),
            price: 110.0,
            decimals: 2,
        };
        assert_eq!(parse_prices(&json), [last]);
        let week = TIMEFRAMES.iter().position(|t| t.0 == "H1").unwrap();
        let quotes = parse_spark(&json, &defaults(), 1000 + HOUR, week);
        assert_eq!(quotes[0].change_text(), "▲10.00%");
        assert_eq!(
            quotes[0].chart,
            [
                (1000.0, 100.0),
                (3000.0, 105.0),
                ((1000 + HOUR) as f64, 110.0)
            ]
        );
    }

    #[test]
    fn prices_group_thousands() {
        assert_eq!(format_price(48111.61, 2), "48,111.61");
        assert_eq!(format_price(1234567.8, 2), "1,234,567.80");
        assert_eq!(format_price(999.0, 0), "999");
        assert_eq!(format_price(-1234.5, 1), "-1,234.5");
        assert_eq!(format_price(-0.004, 2), "0.00");
    }

    fn chart(adjclose: Value) -> Value {
        json!({ "chart": { "result": [{
            "meta": { "currency": "USD", "instrumentType": "ETF", "priceHint": 2, "longName": "SPDR" },
            "timestamp": [86400, 2 * 86400, 3 * 86400, 3 * 86400, 4 * 86400],
            "indicators": {
                "quote": [{
                    "open":   [10.0, 11.0, null, 12.0, 13.0],
                    "high":   [10.5, 11.5, 12.0, 12.5, 13.5],
                    "low":    [ 9.5, 10.5, 11.0, 11.5, 12.5],
                    "close":  [10.0, 12.0, 11.0, 12.0, 13.0],
                    "volume": [100, null, 0, 300, 400],
                }],
                "adjclose": [adjclose],
            },
        }], "error": null }})
    }

    #[test]
    fn history_adjusts_and_leaves_out_gaps_duplicates_and_the_forming_bar() {
        let now = 5 * DAY - 1; // The bar of day 4 closes at day 5.
        let json = chart(json!({ "adjclose": [5.0, 6.0, 5.5, 6.0, 6.5] }));
        let history = parse_chart(&json, "SPY", Interval::D1, now).unwrap();
        let i = &history.instrument;
        assert_eq!(
            (i.asset_class, i.currency.as_str(), i.tick, i.name.as_str()),
            (AssetClass::Etf, "USD", Price::from_f64(0.01), "SPDR")
        );
        let got: Vec<_> = (history.bars.iter())
            .map(|b| {
                (
                    b.ts / DAY,
                    b.open.to_f64(),
                    b.high.to_f64(),
                    b.close.to_f64(),
                    b.volume.to_f64(),
                )
            })
            .collect();
        // Half the price, from the adjusted closes. Day 3's bar with no open is left out; the
        // forming day 4 too.
        assert_eq!(
            got,
            [
                (1, 5.0, 5.25, 5.0, 100.0),
                (2, 5.5, 6.0, 6.0, 0.0),
                (3, 6.0, 6.25, 6.0, 300.0)
            ]
        );
        let all = parse_chart(&json, "SPY", Interval::D1, 6 * DAY).unwrap();
        assert_eq!(all.bars.len(), 4, "day 4 has closed");
        // Of a market whose prices come late, the end of a bar does too, and 20 minutes at most.
        let mut late = json.clone();
        late["chart"]["result"][0]["meta"]["regularMarketTime"] = json!(5 * 86400 - 600);
        let bars = |now| {
            parse_chart(&late, "SPY", Interval::D1, now)
                .unwrap()
                .bars
                .len()
        };
        assert_eq!([bars(5 * DAY + 1), bars(5 * DAY + LATE)], [3, 4]);
        // Of an index's last day Yahoo may have only the close, and zeros.
        let mut index = json.clone();
        for column in ["open", "high", "low"] {
            index["chart"]["result"][0]["indicators"]["quote"][0][column][4] = json!(0.0);
        }
        let last = parse_chart(&index, "^STOXX", Interval::D1, 6 * DAY)
            .unwrap()
            .bars[3];
        assert_eq!([last.open, last.high, last.low], [last.close; 3]);
    }

    #[test]
    fn bars_as_they_traded_have_no_dividends_nor_splits_in_them() {
        let mut json = chart(json!({ "adjclose": [5.0, 6.0, 5.5, 6.0, 6.5] }));
        let result = &mut json["chart"]["result"][0];
        result["meta"]["currency"] = json!("GBp");
        // Shares were split 4 for 1 on day 2, and again 3 for 2 on day 3, when a dividend was
        // due too.
        let (two, three) = (2 * 86400, 3 * 86400);
        result["events"] = json!({
            "dividends": {
                "86400": {"amount": 0.5, "date": 86400},
                "259200": {"amount": 0.25, "date": three}},
            "splits": {
                "259200": {"date": three, "numerator": 1.5, "denominator": 1.0},
                "172800": {"date": two, "numerator": 4.0, "denominator": 1.0}}});
        let actions = parse_actions(&json, "VOD.L", 0).unwrap();
        assert_eq!(
            actions,
            [
                (DAY, Action::Dividend(3.0)), // On shares each worth six of now's.
                (2 * DAY, Action::Split(4, 1)),
                (3 * DAY, Action::Split(1_500_000, 1_000_000)),
                (3 * DAY, Action::Dividend(0.25)),
            ]
        );
        assert_eq!(
            parse_actions(&json, "VOD.L", 3 * DAY).unwrap(),
            actions[2..]
        );
        let mut raw = super::parse_chart(&json, "VOD.L", Interval::D1, 9 * DAY, false).unwrap();
        assert_eq!(raw.instrument.currency, "GBp");
        assert_eq!(raw.instrument.tick, Price::from_f64(0.01));
        unsplit(&mut raw.bars, &actions);
        let got: Vec<_> = (raw.bars.iter())
            .map(|bar| (bar.ts / DAY, bar.open.to_f64(), bar.volume.to_f64()))
            .collect();
        assert_eq!(
            got,
            [
                (1, 60.0, 17.0),
                (2, 16.5, 0.0),
                (3, 12.0, 300.0),
                (4, 13.0, 400.0)
            ]
        );
        let none = json!({"chart": {"result": null, "error": {"description": "No data found"}}});
        assert_eq!(
            parse_actions(&none, "NOPE", 0).unwrap_err(),
            "NOPE: No data found"
        );
        assert_eq!(parse_actions(&chart(json!({})), "SPY", 0).unwrap(), []);
    }

    #[test]
    fn a_32_bit_number_is_the_price_it_was() {
        assert_eq!(given(345.670_013_427_734_4), 345.67);
        assert_eq!(given(1.070_434_570_312_5), 1.0704346);
        assert_eq!(given(882_000.0), 882_000.0);
        assert_eq!(given(0.1), 0.1, "it was no 32-bit one");
        let split = json!({"chart": {"result": [{"events": {"splits": {"1": {
            "date": 86400, "numerator": 10.0, "denominator": 1.0}}}}]}});
        let mut before = [Bar {
            close: Price::from_f64(115.716_003_418),
            volume: Qty::from_f64(1003.0),
            ..Bar::default()
        }];
        unsplit(&mut before, &parse_actions(&split, "NVDA", 0).unwrap());
        let [Bar { close, volume, .. }] = before;
        assert_eq!((close.to_f64(), volume.to_f64()), (1157.16, 100.0));
    }

    #[test]
    fn a_currency_s_day_closes_where_the_next_opens() {
        // Each closes about where it opened, as Yahoo has them, but for the last, going on now.
        let live = 5 * 86400 + 74_100;
        let json = json!({ "chart": { "result": [{
            "meta": { "currency": "USD", "instrumentType": "CURRENCY", "priceHint": 4,
                "regularMarketTime": live },
            "timestamp": [86400, 2 * 86400, 2 * 86400, 3 * 86400, 4 * 86400, live],
            "indicators": { "quote": [{
                "open":   [1.10, 1.12, 1.13, null, 1.11, 1.15],
                "high":   [1.11, 1.14, 1.14, null, 1.13, 1.17],
                "low":    [1.09, 1.10, 1.10, null, 1.10, 1.14],
                "close":  [1.10, 1.12, 1.13, null, 1.11, 1.16],
            }] },
        }], "error": null }});
        let parse = |interval, now| {
            let history = parse_chart(&json, "EURUSD=X", interval, now).unwrap();
            let bar = |b: &Bar| {
                let prices = [b.open, b.high, b.low, b.close].map(Price::to_f64);
                (b.ts / DAY, prices)
            };
            history.bars.iter().map(bar).collect::<Vec<_>>()
        };
        let mut days = vec![
            (1, [1.10, 1.12, 1.09, 1.12]), // Its high reaches up to its close.
            (2, [1.13, 1.14, 1.10, 1.11]), // Of two rows the last, and past the day without one.
            (4, [1.11, 1.15, 1.10, 1.15]),
        ];
        assert_eq!(parse(Interval::D1, 6 * DAY), days);
        // Long after, with the market closed since, the last one's price is its close.
        days.push((5, [1.15, 1.17, 1.14, 1.16]));
        assert_eq!(parse(Interval::D1, 9 * DAY), days);
        // A last one that isn't going on has no close to go by.
        let mut past = json.clone();
        past["chart"]["result"][0]["meta"]["regularMarketTime"] = json!(live + 9 * 86400);
        let bars = parse_chart(&past, "EURUSD=X", Interval::D1, 9 * DAY)
            .unwrap()
            .bars;
        assert_eq!(bars.len(), 3);
        // Weekly bars close where they say, and so do other instruments' daily ones.
        assert_eq!(parse(Interval::W1, 30 * DAY)[0].1[3], 1.10);
        let mut index = json.clone();
        index["chart"]["result"][0]["meta"]["instrumentType"] = json!("INDEX");
        let bars = parse_chart(&index, "DX-Y.NYB", Interval::D1, 6 * DAY)
            .unwrap()
            .bars;
        assert_eq!(bars[0].close.to_f64(), 1.10);
    }

    #[test]
    fn history_without_adjusted_closes_or_in_pence() {
        let mut json = chart(json!({}));
        for (quoted, currency, per) in [
            ("GBp", "GBP", 100.0),
            ("USX", "USD", 100.0),
            ("KWF", "KWD", 1000.0),
            ("USD", "USD", 1.0),
        ] {
            json["chart"]["result"][0]["meta"]["currency"] = json!(quoted);
            let history = parse_chart(&json, "VOD.L", Interval::D1, 10 * DAY).unwrap();
            assert_eq!(history.instrument.currency, currency);
            assert_eq!(history.instrument.tick, Price::from_f64(0.01 / per));
            assert_eq!(history.bars[0].close.to_f64(), 10.0 / per, "10 {quoted}");
        }
    }

    #[test]
    fn history_errors_say_why() {
        let json = json!({ "chart": { "result": null, "error": { "description": "No data found, symbol may be delisted" } } });
        let err = parse_chart(&json, "NOPE", Interval::D1, 0).unwrap_err();
        assert_eq!(err, "NOPE: No data found, symbol may be delisted");
        let mut no_currency = chart(json!({}));
        for none in [Value::Null, json!("")] {
            no_currency["chart"]["result"][0]["meta"]["currency"] = none;
            assert!(parse_chart(&no_currency, "X", Interval::D1, 0).is_err());
            let known = parse_chart(&no_currency, "EURRON=X", Interval::D1, 0).unwrap();
            assert_eq!(known.instrument.currency, "RON");
        }
    }
}
