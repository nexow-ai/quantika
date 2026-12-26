//! What an account can hold, and what of it a margin account puts up.

use quantika_core::num::SCALE;
use quantika_core::{AssetClass, Money, Price, Qty, notional};
use quantika_data::library::{self, Category};
use quantika_data::yahoo;

use crate::prices::is_dollar_coin;
use crate::{CURRENCIES, Position};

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
    }
}

impl Kind {
    /// Whether it's paid for in full and belongs to whoever holds it, as a contract doesn't.
    pub fn owned(self) -> bool {
        matches!(self, Kind::Share | Kind::Coin)
    }
}

/// A market held a certain way: Apple's shares and CFDs on them are two.
#[derive(Clone, Debug, PartialEq)]
pub struct Product {
    pub id: i64,
    /// The market's, as the commands take it: `AAPL`, `EURUSD=X`, `binance:BTCUSDT`.
    pub symbol: String,
    pub kind: Kind,
    /// What it's quoted in, which can be a part of what it's paid in: `GBp`.
    pub currency: String,
    /// The part of its value a margin account puts up, in millionths.
    pub margin: i64,
    /// Those its prices are shown with.
    pub decimals: usize,
    pub name: String,
}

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
        Money(notional(price, qty, 1).0 / i128::from(self.per()))
    }

    /// What a person calls it: `AAPL`, `AAPL CFD`, `USDJPY`, or `SOLC / SOL` for a pool.
    pub fn title(&self) -> String {
        match self.kind {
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
            qty => Price((held.cost.0 * i128::from(self.per()) * i128::from(SCALE) / qty) as i64),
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
        let whole = qty >= 1.0 && self.kind != Kind::Coin;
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
        self.symbol.ends_with("=F")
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

/// The ways an account can hold the market `symbol`, which is of `class` and quoted in
/// `currency` with so many `decimals`: the first is the usual one. An error says why there's none.
pub fn offered(
    symbol: &str,
    class: AssetClass,
    (currency, decimals): (&str, usize),
    name: &str,
) -> Result<Vec<Product>, String> {
    let region = library::find(symbol).map_or("", |market| market.region);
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
    if ["econ:", "curve:", "odds:"]
        .iter()
        .any(|venue| symbol.starts_with(venue))
    {
        return Err(format!(
            "{symbol} is a figure, not a market: nobody can buy it"
        ));
    }
    let gold = ["GC=F", "MGC=F", "QO=F"].contains(&symbol);
    let ways = match class {
        AssetClass::Equity | AssetClass::Etf => {
            vec![(Kind::Share, 500_000), (Kind::Cfd, 200_000)]
        }
        AssetClass::Crypto if CURRENCIES.contains(&currency) || is_dollar_coin(currency) => {
            vec![(Kind::Coin, 500_000)]
        }
        AssetClass::Crypto => {
            return Err(format!(
                "{symbol} is paid in {currency}, which an account can't hold"
            ));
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
        AssetClass::Future => vec![(
            Kind::Cfd,
            match region {
                "rates" => THIRTIETH,
                "currency" | "index" => 50_000,
                "crypto" => 500_000,
                _ if gold => 50_000,
                _ => 100_000,
            },
        )],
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
            ("GC=F", Future, (Kind::Cfd, 50_000)),
            ("CL=F", Future, (Kind::Cfd, 100_000)),
            ("ZN=F", Future, (Kind::Cfd, 33_333)),
        ] {
            assert_eq!(ways(symbol, class).unwrap()[0], first, "{symbol}");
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
}
