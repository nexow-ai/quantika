//! What an account can hold, and what of it a margin account puts up.

use quantika_core::num::SCALE;
use quantika_core::time::{DAY, HOUR};
use quantika_core::{AssetClass, Money, Price, Qty, Ts, notional};
use quantika_data::library::{self, Category};
use quantika_data::odds::Question;
use quantika_data::options::{Listed, Terms};
use quantika_data::perps::Perpetual;
use quantika_data::yahoo;

use crate::prices::is_dollar_coin;
use crate::{CURRENCIES, Position, futures};

named! {
    /// The way a market is held.
    Kind {
        /// A share or a fund, owned: paid in full, or sold short from the broker's.
        Share = "share",
        /// A coin, owned likewise.
        Coin = "coin",
        /// A contract with the broker for what a price changes by, on a share, an index or a
        /// commodity: nothing is paid but that, once it's closed.
        Cfd = "cfd",
        /// The same for one currency in another, on margin.
        Fx = "fx",
        /// An exchange's contract for a day to come: what its price changes by is paid every
        /// night, and the rest once it expires.
        Future = "future",
        /// The right to buy a hundred of something at a price until a day, or to sell them, owned
        /// or owed.
        Option = "option",
        /// An exchange's contract on a coin that never expires: those who hold it pay each other
        /// what keeps it near its coin.
        Perpetual = "perpetual",
        /// A question's answer, which pays a dollar if it's right and nothing if it isn't: owned,
        /// or bet against.
        Outcome = "outcome",
    }
}

impl Kind {
    /// Whether it's paid for in full and belongs to whoever holds it, as a contract doesn't.
    pub fn owned(self) -> bool {
        matches!(
            self,
            Kind::Share | Kind::Coin | Kind::Option | Kind::Outcome
        )
    }
}

/// A market held a certain way: Apple's shares and CFDs on them are two.
#[derive(Clone, Debug, PartialEq)]
pub struct Product {
    pub id: i64,
    /// The market's, as the commands take it: `AAPL`, `EURUSD=X`, `binance:BTCUSDT`. A future's,
    /// or a CFD's on one, is of the month it's for: `ESH27.CME`.
    pub symbol: String,
    pub kind: Kind,
    /// What it's quoted in, which can be a part of what it's paid in: `GBp`.
    pub currency: String,
    /// The part of its value a margin account puts up, in millionths.
    pub margin: i64,
    /// Those its prices are shown with.
    pub decimals: usize,
    pub name: String,
    /// How much of the market one of it is, in millionths: 50 of an index for a future on it.
    pub size: i64,
    /// The day it expires, UTC's midnight, or the contract it follows does.
    pub expires: Option<Ts>,
    /// What an option is on: `^SPX` for `SPXW270205C07430000`.
    pub underlying: Option<String>,
}

/// The names of the options on indices that settle at the prices of the morning of their day: they
/// trade until the day before.
const MORNING: [&str; 7] = ["SPX", "SPXO", "NDX", "RUT", "DJX", "VIX", "VIXW"];

impl Product {
    /// The currency it's paid in: pounds for one quoted in pence.
    pub fn pays_in(&self) -> &str {
        yahoo::unit(&self.currency).0
    }

    /// How many of what it's quoted in make one of what it's paid in.
    pub fn per(&self) -> i64 {
        yahoo::unit(&self.currency).1
    }

    /// What `qty` of it is worth at `price`, in what it's paid in: below zero for a short.
    pub fn value(&self, qty: Qty, price: Price) -> Money {
        let whole = 1_000_000 * i128::from(self.per());
        Money(notional(price, qty, 1).0 * i128::from(self.size) / whole)
    }

    /// What a person calls it: `AAPL`, `AAPL CFD`, `USDJPY`, `ESH27`, or `SOLC / SOL` for a pool.
    pub fn title(&self) -> String {
        let month = || self.symbol.split('.').next().unwrap_or_default();
        match self.kind {
            Kind::Option => match self.symbol.split_once(':') {
                Some((_, name)) => name.to_owned(),
                None => (self.terms()).map_or(self.symbol.clone(), |terms| terms.title()),
            },
            Kind::Future => month().to_owned(),
            Kind::Cfd if self.on_future() => format!("{} CFD", month()),
            Kind::Cfd if self.is_share() => format!("{} CFD", self.symbol),
            Kind::Fx => format!("{}{}", self.base().unwrap_or_default(), self.currency),
            Kind::Coin if self.symbol.starts_with("dex:") => self.name.clone(),
            _ => self.symbol.clone(),
        }
    }

    /// What one of those `held` cost on average, as it's quoted.
    pub fn average(&self, held: Position) -> Price {
        match held.qty.0 {
            0 => Price::ZERO,
            qty => {
                let per = i128::from(self.per()) * i128::from(SCALE);
                Price((held.cost.0 * per / qty * 1_000_000 / i128::from(self.size)) as i64)
            }
        }
    }

    /// The first currency of a pair, the one that's bought: `EUR` of `EURUSD=X`, and `USD` of
    /// `JPY=X`, Yahoo's name for USDJPY.
    pub fn base(&self) -> Option<&str> {
        let pair = self
            .symbol
            .strip_suffix("=X")
            .filter(|_| self.kind == Kind::Fx)?;
        Some(match pair.len() {
            6 => &pair[..3],
            _ => "USD",
        })
    }

    /// `qty` of it as it's traded, and no more: whole ones, or ten-thousandths of a coin and of
    /// less than one.
    pub fn round(&self, qty: f64) -> Qty {
        let parts = matches!(self.kind, Kind::Coin | Kind::Perpetual);
        let whole = self.is_whole() || qty >= 1.0 && !parts;
        Qty::from_f64(if whole {
            qty.floor()
        } else {
            (qty * 1e4).floor() / 1e4
        })
    }

    /// Whether it's a share or a fund, or a contract on one: they pay dividends and are split.
    pub fn is_share(&self) -> bool {
        let share = !self.symbol.starts_with('^') && !self.on_future();
        share && matches!(self.kind, Kind::Share | Kind::Cfd)
    }

    /// Whether its price is a future's, which has the interest to its expiry in it already.
    pub fn on_future(&self) -> bool {
        yahoo::front(&self.symbol).is_some()
    }

    /// Whether it's an exchange's contract, which there's no part of.
    pub fn is_whole(&self) -> bool {
        self.kind == Kind::Future || self.kind == Kind::Option && !self.on_coin()
    }

    /// Whether it's an option on a coin, that its venue marks at every hour and settles.
    pub fn on_coin(&self) -> bool {
        self.kind == Kind::Option && self.symbol.contains(':')
    }

    /// What an option is.
    pub fn terms(&self) -> Option<Terms<'_>> {
        Terms::of(&self.symbol).filter(|_| self.kind == Kind::Option)
    }

    /// The last day it trades, UTC's midnight: the one it expires, for most.
    pub fn last_day(&self) -> Option<Ts> {
        let morning = self
            .terms()
            .is_some_and(|terms| MORNING.contains(&terms.root));
        self.expires
            .map(|day| if morning { day - DAY } else { day })
    }

    /// When an option ends: those on coins at 8:00 UTC, and the others as New York's exchanges
    /// close, in winter.
    pub fn ends(&self) -> Option<Ts> {
        let hour = if self.on_coin() { 8 } else { 21 };
        self.last_day().map(|day| day + hour * HOUR)
    }

    /// Whether it's over by `ts`.
    pub fn is_over(&self, ts: Ts) -> bool {
        match self.on_coin() {
            true => self.ends().is_some_and(|end| end <= ts),
            false => self.last_day().is_some_and(|day| day + DAY <= ts),
        }
    }

    /// The market it's in, as charts and lists know it: `ES=F` for a contract of any month.
    pub fn market(&self) -> String {
        yahoo::front(&self.symbol).unwrap_or_else(|| self.symbol.clone())
    }
}

/// A thirtieth, the least the EU lets a retail account put up.
const THIRTIETH: i64 = 33_333;
/// The currencies whose pairs need only that.
const MAJORS: [&str; 6] = ["USD", "EUR", "JPY", "GBP", "CAD", "CHF"];
/// The indices that need 5%, as the EU's regulator names them.
const MAJOR_INDICES: [&str; 10] = [
    "^GSPC",
    "^NDX",
    "^IXIC",
    "^DJI",
    "^STOXX50E",
    "^GDAXI",
    "^FCHI",
    "^FTSE",
    "^N225",
    "^AXJO",
];

/// What a margin account puts up against owing the first of two currencies to hold the second.
pub(crate) fn fx_margin(one: &str, other: &str) -> i64 {
    let has = |list: &[&str], currency: &str| list.contains(&currency);
    match (one, other) {
        _ if has(&MAJORS, one) && has(&MAJORS, other) => THIRTIETH,
        _ if [one, other].iter().all(|c| has(&CURRENCIES, c)) => 50_000,
        // With no official rate to lend it at, borrowing it would be free.
        _ => 1_000_000,
    }
}

/// The perpetual `symbol`, as its venue has `found` it, for an account to hold.
pub fn perpetual(symbol: &str, found: &Perpetual) -> Result<Product, String> {
    if !CURRENCIES.contains(&found.currency.as_str()) && !is_dollar_coin(&found.currency) {
        return Err(cant_pay(symbol, &found.currency));
    }
    Ok(Product {
        id: 0,
        symbol: symbol.to_owned(),
        kind: Kind::Perpetual,
        currency: found.currency.clone(),
        margin: (1e6 / found.leverage.max(1.0)).ceil() as i64,
        decimals: quantika_data::decimals(found.price),
        name: found.name.clone(),
        size: 1_000_000,
        expires: None,
        underlying: None,
    })
}

/// The option `symbol` on a coin, as its venue has `found` it.
pub fn coin_option(symbol: &str, found: &Listed) -> Result<Product, String> {
    let terms = Terms::of(symbol).ok_or_else(|| format!("{symbol} isn't an option"))?;
    if !is_dollar_coin(&found.currency) && found.currency != "USD" {
        return Err(cant_pay(symbol, &found.currency));
    }
    let kind = if terms.call { "call" } else { "put" };
    Ok(Product {
        id: 0,
        symbol: symbol.to_owned(),
        kind: Kind::Option,
        currency: found.currency.clone(),
        margin: 1_000_000,
        decimals: quantika_data::decimals(found.price),
        name: format!(
            "{} {kind}",
            terms.root.split('_').next().unwrap_or_default()
        ),
        size: (found.size * 1e6) as i64,
        expires: Some(terms.day),
        underlying: Some(found.underlying.clone()),
    })
}

/// The first answer of the question `found`, by its `symbol`.
pub fn outcome(symbol: &str, found: &Question) -> Product {
    Product {
        id: 0,
        symbol: symbol.to_owned(),
        kind: Kind::Outcome,
        currency: "USD".to_owned(),
        margin: 1_000_000,
        decimals: 2,
        name: found.title.clone(),
        // Its price is in cents of the dollar it can pay.
        size: 10_000,
        expires: None,
        underlying: None,
    }
}

fn cant_pay(symbol: &str, currency: &str) -> String {
    format!("{symbol} is paid in {currency}, which an account can't hold")
}

/// The option `symbol` on `underlying`, as an account holds it.
pub fn option(symbol: &str, underlying: &str, currency: &str) -> Result<Product, String> {
    let terms = Terms::of(symbol).ok_or_else(|| format!("{symbol} isn't a US option"))?;
    if terms.root.ends_with(|last: char| last.is_ascii_digit()) {
        return Err(format!(
            "{symbol} was changed by a split or a merger: it's not on 100 shares any more"
        ));
    }
    let known = library::find(underlying).map(|market| market.name);
    Ok(Product {
        id: 0,
        symbol: symbol.to_owned(),
        kind: Kind::Option,
        currency: currency.to_owned(),
        // What's sold is on a margin of its own.
        margin: 1_000_000,
        decimals: 2,
        name: known.unwrap_or(underlying).to_owned(),
        size: 100_000_000,
        expires: Some(terms.day),
        underlying: Some(underlying.to_owned()),
    })
}

/// The ways an account can hold the market `symbol`, which is of `class` and quoted in
/// `currency` with so many `decimals`: the first is the usual one. An error says why there's none.
pub fn offered(
    symbol: &str,
    class: AssetClass,
    (currency, decimals): (&str, usize),
    name: &str,
) -> Result<Vec<Product>, String> {
    let front = yahoo::front(symbol);
    let known = front.as_deref().unwrap_or(symbol);
    let region = library::find(known).map_or("", |market| market.region);
    let listed = |category| {
        (library::all().iter()).any(|one| one.symbol == symbol && one.category == category)
    };
    let indian = [".NS", ".BO"].iter().any(|end| symbol.ends_with(end));
    if class != AssetClass::Fx && (indian || region == "IN") {
        return Err(format!(
            "{symbol} can't be traded: India's exchanges forbid trading on their prices, even with \
             virtual money"
        ));
    }
    if ["econ:", "curve:"]
        .iter()
        .any(|venue| symbol.starts_with(venue))
    {
        return Err(format!(
            "{symbol} is a figure, not a market: nobody can buy it"
        ));
    }
    let gold = ["GC=F", "MGC=F", "QO=F"].contains(&known);
    let root = known.trim_end_matches("=F");
    let mut size = 1_000_000;
    let ways = match class {
        AssetClass::Equity | AssetClass::Etf => {
            vec![(Kind::Share, 500_000), (Kind::Cfd, 200_000)]
        }
        AssetClass::Crypto if CURRENCIES.contains(&currency) || is_dollar_coin(currency) => {
            vec![(Kind::Coin, 500_000)]
        }
        AssetClass::Crypto => {
            return Err(cant_pay(symbol, currency));
        }
        AssetClass::Fx => match symbol.strip_suffix("=X") {
            Some(pair) if pair.len() == 6 && pair.is_ascii() => {
                vec![(Kind::Fx, fx_margin(&pair[..3], &pair[3..]))]
            }
            Some(quote) => vec![(Kind::Fx, fx_margin("USD", quote))],
            None => vec![(Kind::Cfd, 100_000)],
        },
        AssetClass::Index if listed(Category::Volatility) => {
            return Err(format!(
                "{symbol} can't be bought: it's worked out of options' prices. VXX and UVXY follow \
                 its futures"
            ));
        }
        AssetClass::Index if MAJOR_INDICES.contains(&symbol) => vec![(Kind::Cfd, 50_000)],
        AssetClass::Index if listed(Category::Indices) || listed(Category::Forex) => {
            vec![(Kind::Cfd, 100_000)]
        }
        AssetClass::Index => {
            return Err(format!(
                "{symbol} is an index Quantika doesn't know: it could be a figure nobody can buy"
            ));
        }
        AssetClass::Future => {
            let part = match region {
                "rates" => THIRTIETH,
                "currency" | "index" => 50_000,
                "crypto" => 500_000,
                _ if gold => 50_000,
                _ => 100_000,
            };
            let future = futures::terms(root).map(|(units, margin)| {
                size = units;
                (Kind::Future, margin)
            });
            future.into_iter().chain([(Kind::Cfd, part)]).collect()
        }
        AssetClass::Other => {
            return Err(format!("{symbol} can't be traded yet"));
        }
    };
    let product = |(kind, margin)| Product {
        id: 0,
        symbol: symbol.to_owned(),
        kind,
        currency: currency.to_owned(),
        margin,
        decimals,
        name: name.to_owned(),
        size: if kind == Kind::Future {
            size
        } else {
            1_000_000
        },
        expires: None,
        underlying: None,
    };
    Ok(ways.into_iter().map(product).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_market_is_offered_as_a_broker_would_or_refused_with_the_reason() {
        let ways = |symbol: &str, class| -> Result<Vec<(Kind, i64)>, String> {
            let offered = offered(symbol, class, ("USD", 2), "")?;
            Ok(offered.iter().map(|one| (one.kind, one.margin)).collect())
        };
        use AssetClass::{Crypto, Equity, Etf, Future, Fx, Index, Other};
        for (symbol, class, first) in [
            ("AAPL", Equity, (Kind::Share, 500_000)),
            ("SPY", Etf, (Kind::Share, 500_000)),
            ("BTC-USD", Crypto, (Kind::Coin, 500_000)),
            ("EURUSD=X", Fx, (Kind::Fx, 33_333)),
            ("JPY=X", Fx, (Kind::Fx, 33_333)),
            ("EURSEK=X", Fx, (Kind::Fx, 50_000)),
            ("EGP=X", Fx, (Kind::Fx, 1_000_000)),
            ("INR=X", Fx, (Kind::Fx, 50_000)),
            ("^GSPC", Index, (Kind::Cfd, 50_000)),
            ("^SOX", Index, (Kind::Cfd, 100_000)),
            ("GCG27.CMX", Future, (Kind::Future, 67_000)),
            ("CL=F", Future, (Kind::Future, 109_000)),
            ("TTFG27.NYM", Future, (Kind::Cfd, 100_000)),
        ] {
            assert_eq!(ways(symbol, class).unwrap()[0], first, "{symbol}");
        }
        for (symbol, margin) in [
            ("GCG27.CMX", 50_000),
            ("CL=F", 100_000),
            ("ZNH27.CBT", 33_333),
            ("BTCF27.CME", 500_000),
        ] {
            assert_eq!(ways(symbol, Future).unwrap()[1], (Kind::Cfd, margin));
        }
        for (symbol, class, why) in [
            ("^VIX", Index, "worked out of options"),
            ("^NSEI", Index, "India's exchanges"),
            ("TCS.NS", Equity, "India's exchanges"),
            ("^NOPE", Index, "doesn't know"),
            ("curve:US10Y", Other, "a figure"),
            ("deribit:BTC-PERPETUAL", Other, "yet"),
        ] {
            let said = ways(symbol, class).unwrap_err();
            assert!(said.contains(why), "{symbol}: {said}");
        }
        for index in MAJOR_INDICES {
            let known = library::find(index).unwrap();
            assert_eq!(known.category, Category::Indices);
        }
    }

    #[test]
    fn a_pair_says_what_it_buys_and_pence_are_paid_in_pounds() {
        let one = |symbol: &str, class, currency: &str| {
            offered(symbol, class, (currency, 2), "").unwrap().remove(0)
        };
        let [euro, yen, shell] = [
            one("EURGBP=X", AssetClass::Fx, "GBP"),
            one("JPY=X", AssetClass::Fx, "JPY"),
            one("SHEL.L", AssetClass::Equity, "GBp"),
        ];
        assert_eq!((euro.base(), yen.base()), (Some("EUR"), Some("USD")));
        assert_eq!((shell.base(), shell.pays_in()), (None, "GBP"));
        let worth = shell.value(Qty::from_f64(-10.0), Price::from_f64(2741.5));
        assert_eq!(worth, Money::from_f64(-274.15));
    }

    #[test]
    fn a_future_is_worth_its_size_and_is_whole() {
        let ways = |symbol: &str, currency: &str| {
            offered(symbol, AssetClass::Future, (currency, 2), "").unwrap()
        };
        // 5,000 bushels at 445.75 US cents.
        let [corn, on_corn] = &ways("ZCH27.CBT", "USX")[..] else {
            panic!("a future and a CFD");
        };
        let (two, price) = (Qty::from_f64(2.0), Price::from_f64(445.75));
        assert_eq!(corn.value(two, price), Money::from_f64(44_575.0));
        assert_eq!(on_corn.value(two, price), Money::from_f64(8.915));
        let held = Position {
            qty: two,
            cost: Money::from_f64(44_575.0),
            ..Position::default()
        };
        assert_eq!(corn.average(held), price);
        assert_eq!([corn.title(), on_corn.title()], ["ZCH27", "ZCH27 CFD"]);
        assert_eq!((corn.market(), corn.is_share()), ("ZC=F".to_owned(), false));
        assert_eq!(corn.round(0.9), Qty::ZERO);
        // Half a dollar a point, and 27.5 for a price of a thousand board feet.
        let worth = |symbol: &str, price| {
            ways(symbol, "USD")[0].value(Qty::from_f64(1.0), Price::from_f64(price))
        };
        assert_eq!(worth("MYMH27.CBT", 50_881.0), Money::from_f64(25_440.5));
        assert_eq!(worth("LBRH27.CME", 526.0), Money::from_f64(14_465.0));
        // As much as there can be of the largest there is.
        let won = ways("KRWF27.CME", "USD")[0].value(Qty::from_f64(1e6), Price::from_f64(9.0));
        assert_eq!(won, Money::from_f64(1.125e15));
    }
}
