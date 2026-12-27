//! The prices the accounts trade at: what markets are at now, wherever each is from, and what they
//! did while nobody looked.

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use quantika_broker::{
    Broker, CURRENCIES, Event, Kind, Look, Mark, Product, coin_option, offered, option, outcome,
    perpetual,
};
use quantika_core::time::{DAY, HOUR, MINUTE, SECOND, fmt_ts, now, weekday};
use quantika_core::{AssetClass, Bar, Interval, Price, Ts};
use quantika_data::binance::{self, Market as Binance};
use quantika_data::live::{self, Tick};
use quantika_data::odds::{self, Question};
use quantika_data::options::Terms;
use quantika_data::yahoo::{self, Action, Snapshot};
use quantika_data::{binance_options, deribit, dex, economy, hyperliquid, perps, shared_home};
use rayon::prelude::*;

use crate::account::rates_of;
use crate::commands::{history, split_symbol, traded};
use crate::past;

/// How often a market is looked at while it trades.
pub const PACE: Duration = Duration::from_secs(5);
/// How often the prices that come live are taken, while any market does.
const LIVE: Duration = Duration::from_secs(1);
/// And while it's shut, or if its prices don't come more often.
const SLOW: Ts = MINUTE;
/// How long one that couldn't be asked about waits for the next try.
const AGAIN: Ts = 30 * SECOND;
/// A market nobody looked at for this long did things to catch up with.
const UNSEEN: Ts = 3 * MINUTE;
/// The latest that prices come, which a night's interest waits for.
const LATE: Ts = 20 * MINUTE;
/// How long before a contract expires the next one takes its place.
const ROLL: Ts = 5 * DAY;

/// Where the accounts are kept, for the whole computer: the same ones in every project.
pub fn folder() -> PathBuf {
    shared_home().join("accounts")
}

fn text<E: ToString>(err: E) -> String {
    err.to_string()
}

/// A market, for whoever is about to trade it.
#[derive(Clone, Debug)]
pub struct Market {
    /// The ways to hold it, the usual one first.
    pub ways: Vec<Product>,
    pub look: Look,
    /// How far ahead of UTC its exchange's clock is.
    pub zone: Ts,
    /// The most of it there is to hold, by its value: what's in its pool.
    pub most: Option<f64>,
    /// What it closed at the day before.
    pub close: Option<Price>,
    /// When its session now began and ends, or its last one did, if that was asked for.
    pub session: Option<(Ts, Ts)>,
    /// What the longs of a perpetual last paid its shorts, a part of its value, and for how many
    /// hours.
    pub funding: Option<(f64, f64)>,
}

/// The market `given` names, or `had` with its price asked for again, with the prices to trade it
/// at: its own, and what each of `currencies` is worth and the one it's paid in. All as they were
/// by `clock`, if that's given.
pub fn quoted(
    given: &str,
    had: Option<&Market>,
    currencies: &[&str],
    clock: Option<Ts>,
) -> Result<(Market, Vec<(String, Look)>), String> {
    let mut found = had.map_or_else(|| market(given), |had| Ok(had.clone()))?;
    if let Some(clock) = clock {
        found = found.then(clock)?;
    }
    let product = found.ways[0].clone();
    let mut asked = rates_of(&[currencies, &[product.pays_in()]].concat());
    asked.retain(|symbol| *symbol != product.symbol);
    if let Some(clock) = clock {
        let mut seen = vec![(product.symbol.clone(), found.look)];
        for symbol in asked {
            let look = past::look(&symbol, clock)?;
            seen.push((symbol, look));
        }
        return Ok((found, seen));
    }
    asked.extend(product.underlying.clone());
    asked.extend(had.map(|_| product.symbol.clone()));
    let mut seen = looks(&asked)
        .into_iter()
        .collect::<Result<Vec<_>, String>>()?;
    match had.and(seen.last()) {
        Some((_, look)) => found.look = *look,
        None => seen.push((product.symbol.clone(), found.look)),
    }
    let over = found.session.is_some_and(|(_, end)| end <= now());
    if let Some(on) = listed(&product)
        && (had.is_none() || found.look.open && over)
    {
        // Without it, nothing says when it opens, and it trades the same.
        let session = yahoo::hours(on).ok();
        found.session = session.map(|(start, end, _)| (start, end));
    }
    Ok((found, seen))
}

/// The market whose sessions `product` trades in, if it's one of a stock exchange's: its own, or
/// what an option is on.
fn listed(product: &Product) -> Option<&String> {
    let option = product.kind == Kind::Option && !product.on_coin();
    let listed = product.is_share() || product.symbol.starts_with('^') || option;
    listed.then(|| product.underlying.as_ref().unwrap_or(&product.symbol))
}

/// When the market of `symbol`, shut by `now`, opens next: a currency or a future as its hours say,
/// past already if it hasn't traded since, and others at the time that their last `session` began,
/// by a clock so far ahead of UTC, on the next day that isn't their weekend. Holidays aren't known.
pub fn opens(symbol: &str, now: Ts, session: impl FnOnce() -> Option<(Ts, Ts)>) -> Option<Ts> {
    if let Some((start, _)) = yahoo::hours_at(symbol, now) {
        return Some(start);
    }
    let (mut start, zone) = session()?;
    let ends = |list: &[&str]| list.iter().any(|end| symbol.ends_with(end));
    let weekend = match ends(&[".SR", ".QA", ".KW", ".CA"]) {
        true => ["Fri", "Sat"],
        false => ["Sat", "Sun"],
    };
    while start <= now || weekend.contains(&weekday(start + zone)) {
        start += DAY;
    }
    Some(start)
}

impl Market {
    /// It as it was by `clock`, and what it was at then.
    pub fn then(self, clock: Ts) -> Result<Market, String> {
        let ways = past::ways(self.ways)?;
        let look = past::look(&ways[0].symbol, clock)?;
        // The last price of the day before its last bar's.
        let bars = past::chart(&ways[0].symbol, clock, 60)?.bars;
        let day = |bar: &Bar| bar.ts.div_euclid(DAY);
        let today = bars.last().map(day);
        let before = bars.iter().rev().find(|bar| Some(day(bar)) < today);
        Ok(Market {
            look,
            close: before.map(|bar| bar.close),
            session: None,
            ways,
            ..self
        })
    }

    /// When it closes, if it's open, or is expected to open next.
    pub fn turns(&self, now: Ts) -> Option<Ts> {
        let one = &self.ways[0];
        let turns = match (self.look.open, self.session) {
            (true, Some((_, end))) => Some(end),
            (true, None) => yahoo::hours_at(&one.symbol, now).map(|(_, end)| end),
            (false, session) => opens(&one.symbol, now, || Some((session?.0, self.zone))),
        };
        turns.filter(|at| *at > now)
    }
}

/// `given` as its market is known by: Yahoo's symbols in capitals, a pair of currencies' however
/// it's written, as `EUR/USD`, `eur usd` or without its `=X`, a coin's as `BTC/USD` too, and the
/// dollar's by one of the two names they have. `AAPL 345C 2027-02-19` is an option.
pub fn known_as(given: &str) -> String {
    if let Some(symbol) = Terms::named(given) {
        return symbol;
    }
    if given.contains(':') {
        return given.to_owned();
    }
    let known = |currency: &str| CURRENCIES.contains(&currency);
    // Yahoo's have a dash where others have a slash.
    let mut symbol = given.trim().to_uppercase().replace('/', "-");
    if let Some((coin, currency)) = symbol.split_once(' ')
        && known(currency)
    {
        symbol = format!("{coin}-{currency}");
    }
    let pair = symbol
        .strip_suffix("=X")
        .unwrap_or(&symbol)
        .replace('-', "");
    match pair.split_at_checked(3) {
        Some(("USD", other)) if other.len() == 3 => format!("{other}=X"),
        Some((one, other)) if known(one) && known(other) => format!("{pair}=X"),
        _ => symbol,
    }
}

/// The month of `contract`'s future that trades the most, of those that expire after `by`.
fn next(contract: &str, by: Ts) -> Result<Snapshot, String> {
    let months = yahoo::contracts(contract)?.into_iter().rev();
    let volume = |one: &Snapshot| one.volume.unwrap_or(0.0);
    (months.filter(|one| one.expires.is_some_and(|day| day > by)))
        .max_by(|one, other| volume(one).total_cmp(&volume(other)))
        .ok_or_else(|| format!("no month of it is traded after {contract}"))
}

/// The month that `GC=F`, as `future` is, stands for now.
fn named(future: &Snapshot) -> Result<Snapshot, String> {
    let unknown = || format!("Yahoo doesn't say which month {} is", future.symbol);
    let month = future.underlying.as_deref().ok_or_else(unknown)?;
    yahoo::quote(&[month])?.pop().ok_or_else(unknown)
}

/// The contract to trade where `future` is asked for: the month that's named, or else the one
/// that its chart is of, if that trades for a while still, or the most traded one after it.
fn contract(future: Snapshot) -> Result<Snapshot, String> {
    if !future.symbol.ends_with("=F") {
        return Ok(future);
    }
    let named = named(&future)?;
    let by = now() + ROLL;
    // It can name one month while its price is still another's.
    let same = named.price == future.price && named.expires.is_some_and(|day| day > by);
    match same {
        true => Ok(named),
        false => Ok(next(&named.symbol, by).unwrap_or(named)),
    }
}

/// What the ways to hold what Yahoo `found` are.
fn ways(found: &Snapshot, class: AssetClass) -> Result<Vec<Product>, String> {
    if let ("OPTION", Some(on)) = (found.kind.as_str(), &found.underlying) {
        return Ok(vec![option(&found.symbol, on, &found.currency)?]);
    }
    let decimals = match class {
        AssetClass::Fx => pips(found.price),
        _ => found.decimals,
    };
    let quoted = (found.currency.as_str(), decimals);
    let mut ways = offered(&found.symbol, class, quoted, &found.name)?;
    for way in &mut ways {
        way.expires = found.expires.filter(|_| way.on_future());
    }
    Ok(ways)
}

/// The market `given` names, as it is now, or why it can't be traded.
pub fn market(given: &str) -> Result<Market, String> {
    let given = known_as(given);
    let (venue, symbol) = split_symbol(&given)?;
    let coin = |currency: &str, name: &str, look: Look, decimals| {
        offered(&given, AssetClass::Crypto, (currency, decimals), name).map(|ways| Market {
            ways,
            look,
            zone: 0,
            most: None,
            close: None,
            session: None,
            funding: None,
        })
    };
    match (venue, Binance::from_venue(venue), symbol.split_once(':')) {
        (yahoo::VENUE, ..) => {
            let found = yahoo::quote(&[symbol])?.pop();
            let mut found = found.ok_or_else(|| format!("Yahoo has no quote of {symbol}"))?;
            if found.class() == AssetClass::Future {
                found = contract(found)?;
            }
            let class = match found.kind.as_str() {
                // Priced once a day, for whoever ordered before.
                "MUTUALFUND" => AssetClass::Other,
                _ => found.class(),
            };
            Ok(Market {
                ways: ways(&found, class)?,
                look: look(&found),
                zone: found.zone,
                most: None,
                close: Some(found.price / (1.0 + found.change / 100.0))
                    .filter(|close| close.is_finite())
                    .map(Price::from_f64),
                session: None,
                funding: None,
            })
        }
        (_, Some(Binance::Spot), _) => {
            let at = now();
            let found = binance::instrument(Binance::Spot, symbol)?;
            let price = binance::mids(&[symbol])?.pop();
            let (_, price) = price.ok_or_else(|| format!("{given} doesn't trade now"))?;
            let decimals = (-found.tick.to_f64().log10()).ceil().max(0.0) as usize;
            coin(&found.currency, &found.name, live(price, at), decimals)
        }
        (deribit::VENUE | binance_options::VENUE, ..) if Terms::of(&given).is_some() => {
            let at = now();
            let found = match venue {
                deribit::VENUE => deribit::option(symbol)?,
                _ => binance_options::find(symbol)?,
            };
            let found = found.ok_or_else(|| format!("{given} doesn't trade now"))?;
            let way = coin_option(&given, &found)?;
            Ok(Market {
                ways: vec![way],
                look: marked(found.price, at),
                zone: 0,
                most: None,
                close: None,
                session: None,
                funding: None,
            })
        }
        (odds::VENUE, ..) => {
            let at = now();
            let found = odds::questions_now(&[symbol])?.pop();
            let found = found.ok_or_else(|| format!("there's no question {symbol}"))?;
            if found.pays.is_some() {
                return Err(format!("{symbol} is decided already"));
            }
            Ok(Market {
                ways: vec![outcome(&given, &found)],
                look: answer(&found, at),
                zone: 0,
                most: None,
                close: None,
                session: None,
                funding: None,
            })
        }
        (_, Some(Binance::UsdM), _) | (hyperliquid::VENUE | deribit::VENUE, ..) => {
            let at = now();
            let found = perps::find(venue, symbol)?;
            Ok(Market {
                ways: vec![perpetual(&given, &found)?],
                look: marked(found.price, at),
                zone: 0,
                most: None,
                close: None,
                session: None,
                funding: Some((found.funding, found.every)),
            })
        }
        (dex::VENUE, _, Some((chain, address))) => {
            let at = now() - MINUTE;
            let pool = dex::pools(chain, &[address])?.pop();
            let pool = pool.ok_or_else(|| format!("there's no pool {address} on {chain}"))?;
            let decimals = quantika_data::decimals(pool.price);
            let found = coin("USD", &pool.name, live(pool.price, at), decimals)?;
            Ok(Market {
                // Half of it is what the coin is paid with.
                most: Some(pool.size / 2.0),
                ..found
            })
        }
        _ => Err(offered(&given, AssetClass::Other, ("USD", 2), "")
            .map_or_else(|why| why, |_| format!("{given} can't be traded yet"))),
    }
}

/// The decimals a currency at `price` trades with, to a tenth of a pip.
fn pips(price: f64) -> usize {
    match price {
        high if high >= 20.0 => 3,
        unit if unit >= 1.0 => 5,
        low => quantika_data::decimals(low) + 1,
    }
}

/// `price` as `symbol` trades: Yahoo works a currency's out to more.
pub(crate) fn tick(symbol: &str, price: Price) -> Price {
    match symbol.ends_with("=X") {
        true => price.round_to(Price(10_i64.pow(9 - pips(price.to_f64()).min(9) as u32))),
        false => price,
    }
}

/// A question as it was at `at`.
fn answer(found: &Question, at: Ts) -> Look {
    Look {
        open: found.open,
        ..live(found.price, at)
    }
}

/// One that its venue marks at `price`, which it works out to more digits than it trades with:
/// seven are plenty.
fn marked(price: f64, at: Ts) -> Look {
    let digits = 6 - price.abs().log10().floor().clamp(-9.0, 6.0) as i32;
    let unit = 10_f64.powi(digits);
    live((price * unit).round() / unit, at)
}

/// One that's always open, and `price` at `at`.
fn live(price: f64, at: Ts) -> Look {
    Look {
        price: Price::from_f64(price),
        at,
        delay: 0,
        open: true,
        day: None,
    }
}

fn look(found: &Snapshot) -> Look {
    let price = |price| tick(&found.symbol, Price::from_f64(price));
    let day = [found.day_open, found.day_high, found.day_low];
    Look {
        price: price(found.price),
        at: found.at,
        delay: found.delay as Ts * MINUTE,
        open: found.open,
        day: match day {
            [Some(open), Some(high), Some(low)] => Some([open, high, low].map(price)),
            _ => None,
        },
    }
}

/// `ask`s about each of `items`, four at a time: the answers, in their order.
pub(crate) fn each<T: Sync, R: Send>(items: &[T], ask: impl Fn(&T) -> R + Sync + Send) -> Vec<R> {
    if items.len() < 2 {
        return items.iter().map(ask).collect();
    }
    match rayon::ThreadPoolBuilder::new().num_threads(4).build() {
        Ok(four) => four.install(|| items.par_iter().map(&ask).collect()),
        Err(_) => items.iter().map(ask).collect(),
    }
}

/// What each of `symbols` is at now, or why that isn't known, in their order: every source is
/// asked once for all of its own.
fn looks(symbols: &[String]) -> Vec<Result<(String, Look), String>> {
    let source = |given: &str| match given.strip_prefix("dex:") {
        Some(pool) => format!("dex:{}", pool.split(':').next().unwrap_or_default()),
        None => split_symbol(given)
            .map_or(yahoo::VENUE, |(venue, _)| venue)
            .into(),
    };
    let mut sources: Vec<(String, Vec<&str>)> = Vec::new();
    for given in symbols {
        let source = source(given);
        let bare = given.strip_prefix(&format!("{source}:")).unwrap_or(given);
        match sources.iter_mut().find(|(one, _)| *one == source) {
            Some((_, all)) => all.push(bare),
            None => sources.push((source, vec![bare])),
        }
    }
    let answers = each(
        &sources,
        |(source, bare)| -> Result<HashMap<_, _>, String> {
            let at = now();
            let name = |bare: String| format!("{source}:{bare}");
            Ok(
                match (Binance::from_venue(source), source.split_once(':')) {
                    (Some(Binance::Spot), _) => (binance::mids(bare)?.into_iter())
                        .map(|(symbol, price)| (name(symbol), live(price, at)))
                        .collect(),
                    _ if source == binance_options::VENUE => (binance_options::marks(bare)?
                        .into_iter())
                    .map(|(symbol, price)| (name(symbol), marked(price, at)))
                    .collect(),
                    _ if source == odds::VENUE => (odds::questions_now(bare)?.into_iter())
                        .map(|found| (name(found.symbol.clone()), answer(&found, at)))
                        .collect(),
                    _ if PERPETUALS.contains(&source.as_str()) => (perps::marks(source, bare)?
                        .into_iter())
                    .map(|(symbol, price)| (name(symbol), marked(price, at)))
                    .collect(),
                    // Asked for within a minute, it says the same again.
                    (_, Some((_, chain))) => (dex::pools(chain, bare)?.into_iter())
                        .map(|pool| (name(pool.address), live(pool.price, at - MINUTE)))
                        .collect(),
                    _ => (yahoo::quote(bare)?.into_iter())
                        .map(|found| (found.symbol.clone(), look(&found)))
                        .collect(),
                },
            )
        },
    );
    let answered: HashMap<&str, _> = (sources.iter())
        .map(|(source, _)| source.as_str())
        .zip(&answers)
        .collect();
    let found = |given: &String| match answered.get(source(given).as_str()) {
        Some(Ok(found)) => match found.get(given) {
            Some(look) => Ok((given.clone(), *look)),
            None => Err(format!("there's no price of {given}")),
        },
        Some(Err(why)) => Err(why.clone()),
        None => Err(format!("nobody was asked about {given}")),
    };
    symbols.iter().map(found).collect()
}

/// The shortest bars that are kept of a market from `ago`.
fn shortest(ago: Ts) -> Interval {
    match ago / DAY {
        ..=28 => Interval::M1,
        29..=58 => Interval::M5,
        59..=728 => Interval::H1,
        _ => Interval::D1,
    }
}

/// What the market `symbol` was at by `at`, if it traded in the days before.
fn price_then(symbol: &str, at: Ts) -> Result<Option<Price>, String> {
    let from = at - 5 * DAY;
    let interval = shortest(now() - from);
    let bars = history(symbol, interval, from, at)?.bars;
    let by = |bar: &&Bar| bar.ts + interval.nanos() <= at;
    Ok(bars.iter().rev().find(by).map(|bar| bar.close))
}

/// `bars` of the market `symbol`, each news a `span` after it began, and its dividends and splits.
pub(crate) fn events(
    symbol: &str,
    span: Ts,
    bars: Vec<Bar>,
    actions: Vec<(Ts, Action)>,
) -> Vec<(Ts, Event)> {
    let price = |price| tick(symbol, price);
    let bars = (bars.into_iter())
        .map(|bar| Bar {
            open: price(bar.open),
            high: price(bar.high),
            low: price(bar.low),
            close: price(bar.close),
            ..bar
        })
        .map(|bar| (bar.ts + span, Event::Bar(symbol.to_owned(), bar)));
    let actions =
        (actions.into_iter()).map(|(ts, action)| (ts, Event::Action(symbol.to_owned(), action)));
    bars.chain(actions).collect()
}

/// What the market `symbol` did since `mark`, of what's known by `to`: the shortest bars that are
/// kept from that long ago, with the dividends and splits of a share and the funding of a perpetual.
fn since(
    symbol: &str,
    mark: &Mark,
    (share, perpetual): (bool, bool),
    to: Ts,
) -> Result<Vec<(Ts, Event)>, String> {
    let from = mark.look.at;
    let interval = shortest(to - from);
    let span = interval.nanos();
    // The bar it was in the middle of too.
    let from = from - span;
    let (history, actions) = match share {
        true => traded(symbol, interval, from, to)?,
        false => (history(symbol, interval, from, to)?, Vec::new()),
    };
    let funding = match perpetual {
        true => funding(symbol, mark.look.at - LAST_FUNDED)?,
        false => Vec::new(),
    };
    let mut bars = history.bars;
    bars.retain(|bar| bar.ts + span <= to - mark.look.delay);
    let mut events = events(symbol, span, bars, actions);
    events.extend(funding);
    Ok(events)
}

/// `events` as they came: at one moment, a bar that ends before the dividend or the split of a
/// market that opens, and before the night.
fn in_order(events: &mut [(Ts, Event)]) {
    events.sort_by_key(|(ts, event)| {
        let turn = match event {
            Event::Bar(..) => 0,
            Event::Action(..) | Event::Funding(..) | Event::End(..) => 1,
            Event::Night => 2,
        };
        (*ts, turn)
    });
}

/// Where perpetuals trade.
const PERPETUALS: [&str; 3] = ["binance-usdm", hyperliquid::VENUE, deribit::VENUE];

/// How long before now the funding of perpetuals is asked for: no venue's is further apart.
const LAST_FUNDED: Ts = 9 * HOUR;

/// The funding of the perpetual `symbol` since `from`.
fn funding(symbol: &str, from: Ts) -> Result<Vec<(Ts, Event)>, String> {
    let (venue, name) = split_symbol(symbol)?;
    let paid = perps::funding(venue, name, from)?.into_iter();
    Ok((paid.map(|(ts, rate)| (ts, Event::Funding(symbol.to_owned(), rate)))).collect())
}

/// What one of `product`, an option on a coin or an answer, pays now that it's over, and since
/// when, if its venue says so already.
fn paid(product: &Product) -> Result<Option<(Ts, Price)>, String> {
    let (venue, name) = split_symbol(&product.symbol)?;
    if product.kind == Kind::Outcome {
        let found = odds::questions_now(&[name])?.pop();
        let pays = found.and_then(|found| found.pays);
        return Ok(pays.map(|(pays, at)| (at, Price::from_f64(pays))));
    }
    let coin = match venue {
        deribit::VENUE => deribit::delivered(name)?,
        _ => binance_options::delivered(name)?,
    };
    let (Some(terms), Some(end)) = (product.terms(), product.ends()) else {
        return Ok(None);
    };
    Ok(coin.map(|coin| (end, Price::from_f64(terms.intrinsic(coin)))))
}

/// Each central bank's rate, in percent a year, by its currency.
fn rates() -> Result<HashMap<String, f64>, String> {
    let readings = economy::readings_by("RATE")?;
    let of = |currency: &&str| {
        let reading = readings
            .iter()
            .find(|one| currency.starts_with(one.country))?;
        Some((currency.to_string(), reading.value))
    };
    Ok(CURRENCIES.iter().filter_map(of).collect())
}

/// The accounts, kept up with their markets.
pub struct Desk {
    pub broker: Broker,
    /// When to ask again about the markets that couldn't be asked about, and the rates, by "".
    again: HashMap<String, Ts>,
    /// The newest price that came live of each market since they were last taken.
    pub came: HashMap<String, Tick>,
}

impl Desk {
    /// The accounts kept in `dir`.
    pub fn open(dir: &Path) -> Result<Desk, String> {
        let broker = Broker::open(dir).map_err(|err| format!("{}: {err}", dir.display()))?;
        Ok(Desk {
            broker,
            again: HashMap::new(),
            came: HashMap::new(),
        })
    }

    /// How `symbol` was last seen.
    pub fn mark(&self, symbol: &str) -> Option<Mark> {
        self.broker.world().marks.0.get(symbol).copied()
    }

    fn waits(&self, what: &str, now: Ts) -> bool {
        self.again.get(what).is_some_and(|at| *at > now)
    }

    /// Notes why `what` couldn't be asked about, among what's `said`, and to ask later.
    fn put_off(&mut self, what: &str, why: String, said: &mut Vec<String>) {
        self.again.insert(what.to_owned(), now() + AGAIN);
        if !said.contains(&why) {
            said.push(why);
        }
    }

    /// Brings the accounts up to now: all their markets did since they were last looked at, the
    /// interest of the nights since, and the prices now of those it's time to look at, and of
    /// `also`. Returns why anything is missing.
    ///
    /// Any number of windows and commands can do this at once: each looks at what no other just
    /// did, and nothing happens twice.
    pub fn refresh(&mut self, also: &[String]) -> Result<Vec<String>, String> {
        self.broker.read().map_err(text)?;
        let mut said = Vec::new();
        if let Some(clock) = self.broker.world().clock {
            return self.refresh_past(clock, also);
        }
        self.take_live()?;
        self.roll(&mut said)?;
        let behind = self.catch_up(&mut said)?;

        let start = now();
        let due = |symbol: &String| {
            let Some(mark) = self.mark(symbol) else {
                return !self.waits(symbol, start);
            };
            let since = start - mark.looked;
            // As it opens, what waited for that fills at once.
            let opens = self.broker.world().opens.get(symbol);
            let opening = opens.is_some_and(|at| (*at..*at + LATE).contains(&start));
            let pace = match (mark.look.open || opening) && !symbol.starts_with("dex:") {
                // A little before it's due rather than a whole beat after.
                true => PACE.as_nanos() as Ts - SECOND / 2,
                false => SLOW,
            };
            since >= pace && !self.waits(symbol, start)
        };
        let mut asked = self.broker.watched();
        asked.retain(due);
        // One that's over has no price but the last, which `ended` asks for.
        let over = |one: &&Product| one.on_coin() && one.is_over(start);
        let over: Vec<&str> = (self.broker.in_use().filter(over))
            .map(|one| one.symbol.as_str())
            .collect();
        asked.retain(|symbol| !over.contains(&symbol.as_str()));
        for symbol in also {
            if !asked.contains(symbol) {
                asked.push(symbol.clone());
            }
        }
        // What a market is at now would hide what it did before.
        asked.retain(|symbol| !behind.contains(symbol));
        if !asked.is_empty() {
            let mut seen = Vec::new();
            for (symbol, look) in asked.iter().zip(looks(&asked)) {
                match look {
                    Ok(look) => seen.push(look),
                    Err(why) => self.put_off(symbol, why, &mut said),
                }
            }
            self.fund(&mut said)?;
            self.open_sessions(&mut seen, &mut said)?;
            self.broker.look(&seen, now()).map_err(text)?;
        }
        self.foresee();
        Ok(said)
    }

    /// Takes the prices that [`Desk::came`] live of the markets that trade now and come live: those
    /// newer than what's known. None of the rest: whether a market is open or late is what asking
    /// says, which it is again once its prices stop.
    fn take_live(&mut self) -> Result<(), String> {
        let now = now();
        let came = std::mem::take(&mut self.came).into_values();
        let seen: Vec<(String, Look)> = came
            .filter_map(|came| {
                let mark = self.mark(&came.symbol)?;
                let at = came.at.min(now);
                let live = mark.look.open && mark.look.delay == 0 && came.regular;
                (live && at > mark.look.at).then_some(())?;
                let price = match came.symbol.starts_with("binance:") {
                    true => Price::from_f64(came.price),
                    // Yahoo's come with seven digits, as floats.
                    false => tick(&came.symbol, marked(came.price, at).price),
                };
                let day = (mark.look.day)
                    .map(|[open, high, low]| [open, high.max(price), low.min(price)]);
                let look = Look {
                    price,
                    at,
                    day,
                    ..mark.look
                };
                Some((came.symbol, look))
            })
            .collect();
        match seen.is_empty() {
            true => Ok(()),
            false => self.broker.look(&seen, now).map_err(text),
        }
    }

    /// What of the accounts' markets could come live, and whether any does now, as it trades.
    fn live(&self) -> (Vec<String>, bool) {
        let mut watched = self.broker.watched();
        watched.retain(|symbol| live::covers(symbol));
        let trades = |symbol: &String| {
            (self.mark(symbol)).is_some_and(|mark| mark.look.open && mark.look.delay == 0)
        };
        let any = watched.iter().any(trades);
        (watched, any)
    }

    /// Finds out when the shut markets that orders wait for open next, for what's said of those.
    pub fn foresee(&mut self) {
        let (now, world) = (now(), self.broker.world());
        if world.clock.is_some() {
            return;
        }
        let ordered = (self.broker.dealers()).flat_map(|one| &one.orders);
        let ordered: BTreeSet<i64> = ordered.map(|order| order.product).collect();
        let key = |one: &Product| format!("opens:{}", one.symbol);
        let shut = |one: &&Product| {
            let shut = |mark: Mark| !mark.look.open;
            // Once it's past, the market takes a while to be seen open. If it isn't, it's a holiday.
            let known = |at: &Ts| *at + LATE > now;
            self.mark(&one.symbol).is_some_and(shut)
                && !world.opens.get(&one.symbol).is_some_and(known)
                && !self.waits(&key(one), now)
        };
        let products = ordered.iter().filter_map(|id| world.products.get(id));
        let shut: Vec<Product> = products.filter(shut).cloned().collect();
        let found = each(&shut, |one| {
            opens(&one.symbol, now, || {
                let (start, _, zone) = yahoo::hours(listed(one)?).ok()?;
                Some((start, zone))
            })
        });
        for (one, at) in shut.iter().zip(found) {
            match at {
                Some(at) => self.broker.set_opens(&one.symbol, at),
                // The order waits all the same.
                None => drop(self.again.insert(key(one), now + HOUR)),
            }
        }
    }

    /// The time it is for the accounts: now, or when that is for those in the past.
    pub fn now(&self) -> Ts {
        self.broker.world().now()
    }

    /// [`Desk::refresh`] of accounts in the past, where it's `clock`: only what nobody looked at
    /// is looked at, as the rest is as it was until they [`Desk::play`] on.
    fn refresh_past(&mut self, clock: Ts, also: &[String]) -> Result<Vec<String>, String> {
        let watched = self.broker.watched();
        let new = |symbol: &&String| match watched.contains(symbol) {
            true => self.mark(symbol).is_none(),
            false => true,
        };
        let mut asked: Vec<String> = watched.iter().chain(also).filter(new).cloned().collect();
        asked.dedup();
        let (mut seen, mut said) = (Vec::new(), Vec::new());
        for (symbol, look) in asked.iter().zip(each(&asked, |one| past::look(one, clock))) {
            match look {
                Ok(look) => seen.push((symbol.clone(), look)),
                Err(why) => said.push(why),
            }
        }
        if !seen.is_empty() {
            self.broker.look(&seen, clock).map_err(text)?;
        }
        Ok(said)
    }

    /// Goes on to `to`, for accounts in the past: with all their markets did until then, the
    /// interest of each night at the rates of its day, and nothing from after it.
    pub fn play(&mut self, to: Ts) -> Result<(), String> {
        self.broker.read().map_err(text)?;
        let clock = self.broker.world().clock;
        let clock = clock.ok_or("only an account in the past can go on")?;
        let to = to.min(now());
        if to <= clock {
            return Err(format!("it's {} there already", fmt_ts(clock)));
        }
        let mut events: Vec<(Ts, Event)> = (self.broker.nights(to).into_iter())
            .map(|night| (night, Event::Night))
            .collect();
        let watched = self.broker.watched();
        let since = |symbol: String| {
            let last = self.mark(&symbol).map_or(clock, |mark| mark.look.at);
            (symbol, last)
        };
        let watched: Vec<(String, Ts)> = watched.into_iter().map(since).collect();
        for did in each(&watched, |(symbol, last)| past::did(symbol, *last, to)) {
            events.extend(did?);
        }
        in_order(&mut events);
        let products = self.broker.in_use();
        let mut currencies: BTreeSet<String> = (products)
            .flat_map(|one| [Some(one.pays_in()), one.base()])
            .flatten()
            .map(str::to_owned)
            .collect();
        for dealer in self.broker.dealers() {
            currencies.insert(dealer.account.currency.clone());
            currencies.extend(dealer.book.currencies().map(str::to_owned));
        }
        for until_night in events.chunk_by(|(_, one), _| !matches!(one, Event::Night)) {
            if let Some((night, Event::Night)) = until_night.last() {
                let rate = |one: &String| Ok((one.clone(), past::rate(one, *night)?));
                let rates = currencies.iter().map(rate);
                self.broker.set_rates(rates.collect::<Result<_, String>>()?);
            }
            self.broker.advance(until_night).map_err(text)?;
        }
        self.broker.set_clock(to).map_err(text)
    }

    /// The options on coins and the questions, held or ordered, that are over by `now`, with what
    /// their venues say that they pay.
    fn ended(&mut self, now: Ts, said: &mut Vec<String>) -> Vec<(Ts, Event)> {
        let over = |one: &&Product| match one.kind {
            Kind::Option => one.on_coin() && one.is_over(now),
            // It may not have been seen since it was decided.
            Kind::Outcome => (self.mark(&one.symbol))
                .is_none_or(|mark| !mark.look.open || now - mark.looked > UNSEEN),
            _ => false,
        };
        let over: Vec<Product> = (self.broker.in_use().filter(over))
            .filter(|one| !self.waits(&format!("end:{}", one.symbol), now))
            .cloned()
            .collect();
        let told = each(&over, paid);
        let mut events = Vec::new();
        for (product, paid) in over.iter().zip(told) {
            let key = format!("end:{}", product.symbol);
            match paid {
                Ok(Some((ts, price))) => {
                    events.push((ts, Event::End(product.symbol.clone(), price)));
                }
                // It takes them some minutes, or days for what's disputed.
                Ok(None) => {
                    self.again.insert(key, now + MINUTE);
                }
                Err(why) => self.put_off(&key, format!("{}: {why}", product.title()), said),
            }
        }
        events
    }

    /// Pays the funding of the perpetuals that are held, which their venues say of every hour, or
    /// every few. What was paid already isn't again.
    fn fund(&mut self, said: &mut Vec<String>) -> Result<(), String> {
        let now = now();
        let held = self.broker.in_use();
        let perpetuals = held.filter(|one| one.kind == Kind::Perpetual);
        let due: BTreeSet<String> = (perpetuals.map(|one| one.symbol.clone()))
            .filter(|symbol| !self.waits(&format!("funding:{symbol}"), now))
            .collect();
        let due: Vec<String> = due.into_iter().collect();
        let told = each(&due, |symbol| funding(symbol, now - LAST_FUNDED));
        let mut events = Vec::new();
        for (symbol, paid) in due.into_iter().zip(told) {
            let key = format!("funding:{symbol}");
            match paid {
                Ok(paid) => {
                    events.extend(paid);
                    // A little after the hour, for the venue to know.
                    let next = now - now.rem_euclid(HOUR) + HOUR + MINUTE;
                    self.again.insert(key, next);
                }
                Err(why) => self.put_off(&key, format!("{symbol}'s funding: {why}"), said),
            }
        }
        match events.is_empty() {
            true => Ok(()),
            false => {
                in_order(&mut events);
                self.broker.advance(&events).map_err(text)
            }
        }
    }

    /// Moves the CFDs on contracts that are about to expire to the next month's: at what both were
    /// at the last time that the old one was looked at, however long ago that is.
    fn roll(&mut self, said: &mut Vec<String>) -> Result<(), String> {
        let now = now();
        for old in self.broker.expiring(now + ROLL) {
            let (Some(mark), key) = (self.mark(&old.symbol), format!("roll:{}", old.id)) else {
                continue;
            };
            if self.waits(&key, now) {
                continue;
            }
            let moved = || -> Result<(Product, Look), String> {
                // One from before contracts had months is on whichever `GC=F` stood for.
                let to = match old.expires {
                    Some(day) => next(&old.symbol, day.max(now + ROLL))?,
                    None => {
                        let future = yahoo::quote(&[&old.symbol])?.pop();
                        contract(future.ok_or("Yahoo has no quote of it")?)?
                    }
                };
                let mut ways = ways(&to, AssetClass::Future)?.into_iter();
                let cfd = ways.find(|way| way.kind == old.kind);
                let then = |symbol: &str| price_then(symbol, mark.look.at);
                let price = match (then(&old.symbol).unwrap_or(None), then(&to.symbol)?) {
                    // As far apart as their bars: a quote after hours can be the settlement's,
                    // and the last bar the last trade's.
                    (Some(was), Some(is)) => Price(mark.look.price.0 + is.0 - was.0),
                    (_, Some(is)) => is,
                    _ => Price::from_f64(to.price),
                };
                let look = Look {
                    price,
                    at: mark.look.at,
                    ..look(&to)
                };
                Ok((cfd.ok_or("there's no CFD on it")?, look))
            };
            match moved() {
                Ok((to, look)) => self.broker.roll(old.id, &to, look).map_err(text)?,
                Err(why) => {
                    // It has days for it.
                    self.again.insert(key, now + HOUR);
                    said.push(format!("{}: {why}", old.title()));
                }
            }
        }
        Ok(())
    }

    fn is_share(&self, symbol: &str) -> bool {
        let mut products = self.broker.world().products.values();
        products.any(|one| one.symbol == symbol && one.is_share())
    }

    /// What the markets did while nobody looked, and the nights since, all in its order. Returns
    /// those that it couldn't be had of.
    fn catch_up(&mut self, said: &mut Vec<String>) -> Result<Vec<String>, String> {
        let now = now();
        // Nobody keeps what options did, nor Polymarket gives its questions' past to every country:
        // they go on from what they're at now.
        let watched = self.broker.watched().into_iter();
        let kept =
            watched.filter(|symbol| Terms::of(symbol).is_none() && !symbol.starts_with("odds:"));
        let unseen = kept.filter_map(|symbol| {
            let is = |what: fn(&Product) -> bool| {
                (self.broker.in_use()).any(|one| one.symbol == symbol && what(one))
            };
            let pays = (is(Product::is_share), is(|one| one.kind == Kind::Perpetual));
            let mark = self.mark(&symbol)?;
            (now - mark.looked > UNSEEN).then_some((symbol, mark, pays))
        });
        let (waiting, unseen): (Vec<_>, Vec<_>) =
            unseen.partition(|(symbol, ..)| self.waits(symbol, now));
        let mut behind: Vec<String> = waiting.into_iter().map(|(symbol, ..)| symbol).collect();
        let pasts = each(&unseen, |(symbol, mark, pays)| {
            since(symbol, mark, *pays, now)
        });
        let mut events = Vec::new();
        for ((symbol, ..), past) in unseen.iter().zip(pasts) {
            match past {
                Ok(past) => events.extend(past),
                Err(why) => {
                    self.put_off(symbol, format!("{symbol}: {why}"), said);
                    behind.push(symbol.clone());
                }
            }
        }
        events.extend(self.ended(now, said));
        let nights = self.broker.nights(now - LATE);
        if !nights.is_empty() && !self.waits("", now) {
            match rates() {
                Ok(rates) => {
                    self.broker.set_rates(rates);
                    events.extend(nights.into_iter().map(|night| (night, Event::Night)));
                }
                Err(why) => self.put_off("", why, said),
            }
        }
        in_order(&mut events);
        // Not all at once, for no other window to wait long for its turn to write.
        for some in events.chunks(10_000) {
            self.broker.advance(some).map_err(text)?;
        }
        Ok(behind)
    }

    /// Pays the dividends and does the splits of the shares that `seen` finds in a new session,
    /// or too far from where they were, before those prices count. One that they can't be had of
    /// isn't seen this time.
    fn open_sessions(
        &mut self,
        seen: &mut Vec<(String, Look)>,
        said: &mut Vec<String>,
    ) -> Result<(), String> {
        let new: Vec<(String, Ts)> = (seen.iter())
            .filter(|(symbol, _)| self.is_share(symbol))
            .filter_map(|(symbol, look)| {
                let mark = self.mark(symbol)?;
                let session = look.at - mark.look.at > 3 * HOUR;
                (session || mark.far(look.price)).then(|| (symbol.clone(), mark.look.at))
            })
            .collect();
        let told = each(&new, |(symbol, last)| {
            yahoo::actions(symbol, last - 7 * DAY)
        });
        let mut events = Vec::new();
        for ((symbol, _), actions) in new.iter().zip(told) {
            match actions {
                Ok(actions) => events.extend(
                    (actions.into_iter())
                        .map(|(ts, action)| (ts, Event::Action(symbol.clone(), action))),
                ),
                Err(why) => {
                    seen.retain(|(one, _)| one != symbol);
                    self.put_off(symbol, format!("{symbol}: {why}"), said);
                }
            }
        }
        if events.is_empty() {
            return Ok(());
        }
        in_order(&mut events);
        self.broker.advance(&events).map_err(text)
    }
}

/// What's missing of accounts that [`tend`] shows as they were left.
pub const CATCHING: &str = "catching up with the markets";

/// Keeps the accounts in `dir` up with their markets, from when the first is opened, and shows
/// `tell` how they are, with why anything is missing, for as long as it says to go on. It looks
/// again as soon as `changed` says that one of them did.
pub fn tend(dir: &Path, changed: &Receiver<()>, mut tell: impl FnMut(&Broker, &[String]) -> bool) {
    let mut desk: Option<Desk> = None;
    let came: Arc<Mutex<HashMap<String, Tick>>> = Arc::default();
    let into = Arc::clone(&came);
    let following = live::follow(&[], move |tick| {
        let mut came = into.lock().unwrap_or_else(PoisonError::into_inner);
        came.insert(tick.symbol.clone(), tick);
        true
    });
    loop {
        if desk.is_none() && dir.join("accounts.db").exists() {
            desk = Desk::open(dir).ok();
            // As they were left, while all that happened since is asked for.
            let catching = [CATCHING.to_owned()];
            if desk
                .as_ref()
                .is_some_and(|desk| !tell(&desk.broker, &catching))
            {
                return;
            }
        }
        let mut pace = PACE;
        if let Some(desk) = &mut desk {
            desk.came = std::mem::take(&mut *came.lock().unwrap_or_else(PoisonError::into_inner));
            let said = desk.refresh(&[]).unwrap_or_else(|why| vec![why]);
            if !tell(&desk.broker, &said) {
                return;
            }
            let (symbols, any) = desk.live();
            following.set(&symbols);
            if any {
                pace = LIVE;
            }
        }
        if let Err(RecvTimeoutError::Disconnected) = changed.recv_timeout(pace) {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use quantika_broker::{AccountKind, Order, Status};
    use quantika_core::time::{fmt_rfc3339, parse_rfc3339};
    use quantika_core::{Money, Qty, Side};

    use super::*;

    #[test]
    fn a_price_that_comes_live_is_taken_where_the_market_trades_now_and_isnt_late() {
        let dir = std::env::temp_dir().join(format!("quantika-live-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut desk = Desk::open(&dir).unwrap();
        // A minute ago: no price from before an order fills it.
        let start = now() - MINUTE;
        let cash = Money::from_f64(100_000.0);
        let account = (desk
            .broker
            .open_account("Main", "USD", AccountKind::Margin, cash, start))
        .unwrap()
        .id;
        let ways = |symbol| offered(symbol, AssetClass::Equity, ("USD", 2), symbol).unwrap();
        let look = |price, delay| Look {
            price: Price::from_f64(price),
            at: start - 10 * SECOND,
            delay,
            open: true,
            day: Some([Price::from_f64(250.0); 3]),
        };
        let looks = [
            ("AAPL".to_owned(), look(250.0, 0)),
            ("SHEL.L".to_owned(), look(25.0, 15 * MINUTE)),
        ];
        desk.broker.look(&looks, start).unwrap();
        let limit = |price| {
            let mut order = Order::new(Side::Buy, Some(Qty::from_f64(1.0)), "you");
            order.limit = Some(Price::from_f64(price));
            order
        };
        let sent = desk
            .broker
            .place(account, &ways("AAPL")[0], limit(245.0), start);
        let ordered = sent.unwrap().id;
        let sent = desk
            .broker
            .place(account, &ways("SHEL.L")[0], limit(1.0), start);
        assert_eq!(sent.unwrap().status, Status::Working);
        assert_eq!(
            desk.live(),
            (vec!["AAPL".to_owned(), "SHEL.L".to_owned()], true)
        );
        let came = |symbol: &str, price, ago, regular| Tick {
            symbol: symbol.to_owned(),
            price,
            at: now() - ago * SECOND,
            regular,
            change: None,
        };
        let take = |desk: &mut Desk, ticks: Vec<Tick>| {
            desk.came = ticks
                .into_iter()
                .map(|tick| (tick.symbol.clone(), tick))
                .collect();
            desk.take_live().unwrap();
            desk.mark("AAPL").unwrap().look
        };
        // After the session, older than what's known, or of a market that comes late: not taken.
        assert_eq!(
            take(&mut desk, vec![came("AAPL", 240.0, 1, false)])
                .price
                .to_f64(),
            250.0
        );
        assert_eq!(
            take(&mut desk, vec![came("AAPL", 240.0, 80, true)])
                .price
                .to_f64(),
            250.0
        );
        take(&mut desk, vec![came("SHEL.L", 24.0, 1, true)]);
        assert_eq!(desk.mark("SHEL.L").unwrap().look.price.to_f64(), 25.0);
        // Yahoo's 32-bit float of 244.99 is 244.99000549316406: it's taken as 244.99, the limit fills.
        let look = take(
            &mut desk,
            vec![came("AAPL", f64::from(244.99_f32), 1, true)],
        );
        assert_eq!(look.price.to_f64(), 244.99);
        assert_eq!(
            look.day.unwrap().map(|price| price.to_f64()),
            [250.0, 250.0, 244.99]
        );
        let orders = desk.broker.store().orders(account, true).unwrap();
        let filled = orders.iter().find(|one| one.id == ordered).unwrap();
        assert_eq!(filled.status, Status::Filled);
        drop(std::fs::remove_dir_all(&dir));
    }

    #[test]
    fn a_shut_market_opens_when_it_last_did_on_its_next_working_day() {
        let at = |text: &str| parse_rfc3339(&format!("2026-12-{text}:00Z")).unwrap();
        let turns = |symbol: &str, zone: Ts, open: bool, session: [&str; 2], now: &str| {
            let found = Market {
                ways: offered(symbol, AssetClass::Equity, ("USD", 2), symbol).unwrap(),
                look: Look {
                    open,
                    ..Look::default()
                },
                zone,
                most: None,
                close: None,
                session: Some((at(session[0]), at(session[1]))),
                funding: None,
            };
            found
                .turns(at(now))
                .map(|ts| fmt_rfc3339(ts)[8..16].to_owned())
        };
        // New York: open, shut for the night, and for a holiday and the weekend.
        let new_york = |open, now| turns("AAPL", -5 * HOUR, open, ["17T14:30", "17T21:00"], now);
        assert_eq!(new_york(true, "17T15:00").unwrap(), "17T21:00");
        assert_eq!(new_york(true, "17T21:10"), None);
        assert_eq!(new_york(false, "17T22:00").unwrap(), "18T14:30");
        assert_eq!(new_york(false, "18T22:00").unwrap(), "21T14:30");
        // Sydney's Monday starts on Sunday, and Riyadh works on Sundays.
        let sydney = turns(
            "BHP.AX",
            11 * HOUR,
            false,
            ["17T23:00", "18T05:00"],
            "19T12:00",
        );
        assert_eq!(sydney.unwrap(), "20T23:00");
        let riyadh = turns(
            "2222.SR",
            3 * HOUR,
            false,
            ["17T07:00", "17T12:00"],
            "18T12:00",
        );
        assert_eq!(riyadh.unwrap(), "20T07:00");
    }

    #[test]
    fn at_one_moment_a_bar_that_ends_comes_before_what_a_market_opens_with() {
        let bar = Bar {
            ts: 0,
            open: Price(1),
            high: Price(1),
            low: Price(1),
            close: Price(1),
            volume: Qty::ZERO,
        };
        let bar = |symbol: &str| Event::Bar(symbol.into(), bar);
        let dividend = || Event::Action("AAPL".into(), Action::Dividend(0.26));
        let mut events = vec![
            (2, Event::Night),
            (2, dividend()),
            (2, bar("EUR=X")),
            (2, bar("AAPL")),
            (1, bar("MSFT")),
        ];
        in_order(&mut events);
        let order = [
            (1, bar("MSFT")),
            (2, bar("EUR=X")),
            (2, bar("AAPL")),
            (2, dividend()),
            (2, Event::Night),
        ];
        assert_eq!(events, order);
    }

    #[test]
    fn a_market_is_known_by_one_name() {
        let pairs = ["eurusd", "EURUSD=X", "USDJPY=X", "usdsgd", "JPY=X"].map(known_as);
        assert_eq!(pairs, ["EURUSD=X", "EURUSD=X", "JPY=X", "SGD=X", "JPY=X"]);
        let written = [
            "EUR/USD",
            "eur-usd",
            "eur usd",
            " USD/JPY ",
            "BTC/USD",
            "btc eur",
        ];
        let known = [
            "EURUSD=X", "EURUSD=X", "EURUSD=X", "JPY=X", "BTC-USD", "BTC-EUR",
        ];
        assert_eq!(written.map(known_as), known);
        let same = [
            "AAPL",
            "USDT-USD",
            "BTC-USD",
            "BRK-B",
            "GOOGL",
            "^GSPC",
            "S&P 500",
            "dex:solana:ab12",
        ];
        assert_eq!(same.map(known_as), same);
        assert_eq!(known_as("aapl 345c 2027-02-19"), "AAPL270219C00345000");
    }

    #[test]
    fn a_mark_has_seven_digits_and_no_more() {
        let marks = [
            49_459.44234058,
            1_018.285225,
            0.0123456789,
            2_345_678.9,
            0.0,
        ];
        let marks = marks.map(|price| marked(price, 0).price.to_f64());
        assert_eq!(
            marks,
            [49_459.44, 1_018.285, 0.012_345_68, 2_345_679.0, 0.0]
        );
    }

    #[test]
    fn a_currency_trades_to_a_tenth_of_a_pip() {
        let at = |price: f64| tick("EURUSD=X", Price::from_f64(price)).to_f64();
        let traded = [1.0716162, 157.31249, 0.0062, 0.93319].map(at);
        assert_eq!(traded, [1.07162, 157.312, 0.0062, 0.93319]);
        let share = Price::from_f64(343.7650123);
        assert_eq!(tick("AAPL", share), share);
    }

    #[test]
    fn a_look_has_its_session_when_all_of_it_is_known() {
        let found = Snapshot {
            price: 345.67,
            at: 5 * SECOND,
            delay: 15,
            open: true,
            day_open: Some(344.0),
            day_high: Some(346.5),
            ..Snapshot::default()
        };
        let seen = look(&found);
        let when = (seen.at, seen.delay, seen.open, seen.day);
        assert_eq!(when, (5 * SECOND, 15 * MINUTE, true, None));
        let all = Snapshot {
            day_low: Some(343.0),
            ..found
        };
        assert_eq!(
            look(&all).day,
            Some([344.0, 346.5, 343.0].map(Price::from_f64))
        );
    }
}
