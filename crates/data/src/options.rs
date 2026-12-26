//! Options chains, in the shape every venue's are given here: Deribit's, Binance's and
//! Yahoo's, and greeks by Black-Scholes for those a venue gives none of.

use std::f64::consts::{PI, SQRT_2};

use quantika_core::Ts;
use quantika_core::time::{DAY, HOUR, YEAR, days_from_civil, fmt_date, parse_date};

use crate::{binance_options, deribit};

/// How an option's value moves, per unit of the underlying.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Greeks {
    pub delta: f64,
    pub gamma: f64,
    /// For a change of one percentage point of volatility.
    pub vega: f64,
    /// For one day.
    pub theta: f64,
}

impl Greeks {
    /// An option's greeks by Black-Scholes: valued off `underlying`, `years` from its expiry, at
    /// `vol` a year (0.6 for 60%) and `rate` a year, continuously, with no dividends. Off a
    /// future's price at a rate of 0, they're Black's. None for a price, time or volatility
    /// that isn't over 0.
    pub fn black_scholes(
        call: bool,
        underlying: f64,
        strike: f64,
        years: f64,
        vol: f64,
        rate: f64,
    ) -> Option<Greeks> {
        if !(underlying > 0.0 && strike > 0.0 && years > 0.0 && vol > 0.0) {
            return None;
        }
        let root = vol * years.sqrt();
        let d1 = ((underlying / strike).ln() + (rate + vol * vol / 2.0) * years) / root;
        let d2 = d1 - root;
        let density = (-d1 * d1 / 2.0).exp() / (2.0 * PI).sqrt();
        let owed = rate * strike * (-rate * years).exp();
        let decay = -underlying * density * vol / (2.0 * years.sqrt());
        let (delta, theta) = match call {
            true => (normal(d1), decay - owed * normal(d2)),
            false => (normal(d1) - 1.0, decay + owed * normal(-d2)),
        };
        Some(Greeks {
            delta,
            gamma: density / (underlying * root),
            vega: underlying * density * years.sqrt() / 100.0,
            theta: theta / 365.0,
        })
    }
}

/// What an option is worth by Black-Scholes, valued as for [`Greeks::black_scholes`].
pub fn value(call: bool, underlying: f64, strike: f64, years: f64, vol: f64, rate: f64) -> f64 {
    let root = vol * years.sqrt();
    let d1 = ((underlying / strike).ln() + (rate + vol * vol / 2.0) * years) / root;
    let owed = strike * (-rate * years).exp();
    match call {
        true => underlying * normal(d1) - owed * normal(d1 - root),
        false => owed * normal(root - d1) - underlying * normal(-d1),
    }
}

/// The volatility a year at which an option is worth `price` by [`value`], between 0.1% and
/// 500%: none for a price out of what those give, or a price, time or strike not over 0.
pub fn implied(
    call: bool,
    underlying: f64,
    strike: f64,
    years: f64,
    rate: f64,
    price: f64,
) -> Option<f64> {
    if !(underlying > 0.0 && strike > 0.0 && years > 0.0) {
        return None;
    }
    let worth = |vol: f64| value(call, underlying, strike, years, vol, rate);
    let (mut low, mut high) = (0.001, 5.0);
    if !(worth(low) < price && price < worth(high)) {
        return None;
    }
    // It's worth more the more volatile: halve the gap till it's a hundredth of a point.
    while high - low > 1e-4 {
        let mid = (low + high) / 2.0;
        if worth(mid) < price {
            low = mid;
        } else {
            high = mid;
        }
    }
    Some((low + high) / 2.0)
}

/// An option on a coin as its venue lists it.
#[derive(Clone, Debug, PartialEq)]
pub struct Listed {
    /// The perpetual that moves as it does, by its symbol: `deribit:BTC-PERPETUAL`.
    pub underlying: String,
    pub currency: String,
    /// How many of the coin one is on.
    pub size: f64,
    /// What it's marked at, for one coin.
    pub price: f64,
}

/// What the symbol of an option at a US exchange says, as `AAPL270219C00345000` does, or of one on
/// a coin: `deribit:BTC-26MAR27-50000-C`, `binance-options:BTC-270326-50000-C`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Terms<'a> {
    /// What it's on, but for indices, which can have several: `SPXW`'s are on ^SPX.
    pub root: &'a str,
    /// The day it expires, UTC's midnight.
    pub day: Ts,
    pub call: bool,
    pub strike: f64,
}

impl Terms<'_> {
    pub fn of(symbol: &str) -> Option<Terms<'_>> {
        if let Some((venue, name)) = symbol.split_once(':') {
            let [root, date, strike, kind] = name.split('-').collect::<Vec<_>>()[..] else {
                return None;
            };
            let ends = match venue {
                deribit::VENUE => deribit::parse_date(date)?,
                binance_options::VENUE => binance_options::parse_date(date)?,
                _ => return None,
            };
            return Some(Terms {
                root,
                day: ends - ends.rem_euclid(DAY),
                call: kind == "C",
                // A point in one of Deribit's is a d: 2d5.
                strike: strike.replace('d', ".").parse().ok()?,
            });
        }
        let (root, rest) = symbol.split_at_checked(symbol.len().checked_sub(15)?)?;
        let number = |from: usize, to: usize| {
            let digits = rest.get(from..to)?;
            let all = digits.bytes().all(|digit| digit.is_ascii_digit());
            all.then(|| digits.parse::<u32>().ok())?
        };
        let day = format!(
            "20{:02}-{:02}-{:02}",
            number(0, 2)?,
            number(2, 4)?,
            number(4, 6)?
        );
        Some(Terms {
            root: Some(root).filter(|root| !root.is_empty())?,
            day: parse_date(&day)?,
            call: match rest.get(6..7)? {
                "C" => true,
                "P" => false,
                _ => return None,
            },
            strike: f64::from(number(7, 15)?) / 1000.0,
        })
    }

    /// The symbol of the option that [`Terms::title`] names.
    pub fn named(title: &str) -> Option<String> {
        let mut words = title.split_whitespace();
        let (root, what, day) = (words.next()?, words.next()?, words.next()?);
        let (strike, side) = what.split_at_checked(what.len().checked_sub(1)?)?;
        let (strike, day) = (strike.parse::<f64>().ok()?, fmt_date(parse_date(day)?));
        let side = side.to_uppercase();
        let symbol = format!(
            "{}{}{side}{:08.0}",
            root.to_uppercase(),
            day[2..].replace('-', ""),
            strike * 1000.0
        );
        (words.next().is_none() && Terms::of(&symbol).is_some()).then_some(symbol)
    }

    /// `AAPL 345C 2027-02-19`.
    pub fn title(&self) -> String {
        let side = if self.call { "C" } else { "P" };
        format!("{} {}{side} {}", self.root, self.strike, fmt_date(self.day))
    }

    /// What it's worth to exercise it with what it's on at `price`.
    pub fn intrinsic(&self, price: f64) -> f64 {
        let over = price - self.strike;
        if self.call { over } else { -over }.max(0.0)
    }
}

/// The chance a standard normal is under `x`.
fn normal(x: f64) -> f64 {
    // Abramowitz and Stegun's 7.1.26 for erf: within 1.5e-7.
    let z = x.abs() / SQRT_2;
    let t = 1.0 / (1.0 + 0.327_591_1 * z);
    let poly = t
        * (0.254_829_592
            + t * (-0.284_496_736
                + t * (1.421_413_741 + t * (-1.453_152_027 + t * 1.061_405_429))));
    let erf = 1.0 - poly * (-z * z).exp();
    0.5 * (1.0 + erf.copysign(x))
}

/// An option, its prices in the chain's currency.
#[derive(Clone, Debug, PartialEq)]
pub struct Contract {
    /// As the commands take it, for its own bars.
    pub symbol: String,
    pub expiry: Ts,
    pub strike: f64,
    pub call: bool,
    pub bid: Option<f64>,
    pub ask: Option<f64>,
    pub last: Option<f64>,
    /// What the venue says it's worth.
    pub mark: Option<f64>,
    /// The volatility its price implies, over a year: 0.6 for 60%.
    pub iv: Option<f64>,
    /// What traded in the last 24 hours, or today, and what's open, in units of the underlying.
    pub volume: Option<f64>,
    pub open_interest: Option<f64>,
    /// The price it's valued from: on Deribit its expiry's future's, not the spot's.
    pub underlying: f64,
    pub greeks: Option<Greeks>,
}

/// The options on something.
#[derive(Clone, Debug, PartialEq)]
pub struct Chain {
    /// The underlying's price now.
    pub price: f64,
    pub currency: String,
    /// Every expiry there is, the soonest first.
    pub expiries: Vec<Ts>,
    /// By expiry, then strike, then the call before the put.
    pub contracts: Vec<Contract>,
}

/// A strike, its call and its put.
pub type Strike<'a> = (f64, Option<&'a Contract>, Option<&'a Contract>);

impl Chain {
    pub fn new(price: f64, currency: &str, mut contracts: Vec<Contract>) -> Chain {
        contracts.sort_by(|a, b| {
            (a.expiry.cmp(&b.expiry))
                .then(a.strike.total_cmp(&b.strike))
                .then(b.call.cmp(&a.call))
        });
        let mut expiries: Vec<Ts> = contracts.iter().map(|contract| contract.expiry).collect();
        expiries.dedup();
        Chain {
            price,
            currency: currency.to_owned(),
            expiries,
            contracts,
        }
    }

    /// The contracts that end at `expiry`.
    pub fn expiring(&self, expiry: Ts) -> &[Contract] {
        let from = self.contracts.partition_point(|c| c.expiry < expiry);
        let to = self.contracts.partition_point(|c| c.expiry <= expiry);
        &self.contracts[from..to]
    }

    /// The strikes of the contracts, in their order: an expiry's from the lowest up.
    pub fn strikes(&self) -> Vec<Strike<'_>> {
        strikes(&self.contracts)
    }

    /// The strikes of the contracts that end at `expiry`, from the lowest up.
    pub fn strikes_at(&self, expiry: Ts) -> Vec<Strike<'_>> {
        strikes(self.expiring(expiry))
    }

    /// Gives the contracts with no bid or ask the volatility of their last price, by
    /// [`implied`] at `rate` as of `now`, or none: a venue's, with no market, is noise.
    pub fn imply(&mut self, rate: f64, now: Ts) {
        let shut = |c: &&mut Contract| c.bid.is_none() && c.ask.is_none();
        for c in self.contracts.iter_mut().filter(shut) {
            let years = (c.expiry - now) as f64 / YEAR as f64;
            c.iv = (c.last)
                .and_then(|last| implied(c.call, c.underlying, c.strike, years, rate, last));
        }
    }

    /// Gives the contracts the venue said no greeks of the greeks of their volatility, by
    /// [`Greeks::black_scholes`] at `rate` as of `now`. Returns whether the venue gave any.
    pub fn fill_greeks(&mut self, rate: f64, now: Ts) -> bool {
        let given = self.contracts.iter().any(|c| c.greeks.is_some());
        for c in self.contracts.iter_mut().filter(|c| c.greeks.is_none()) {
            let years = (c.expiry - now) as f64 / YEAR as f64;
            c.greeks = (c.iv).and_then(|iv| {
                Greeks::black_scholes(c.call, c.underlying, c.strike, years, iv, rate)
            });
        }
        given
    }

    /// The volatility at `expiry` of the strike nearest the price it's valued from: its call's and
    /// its put's, averaged.
    pub fn at_the_money(&self, expiry: Ts) -> Option<f64> {
        let known = || self.expiring(expiry).iter().filter(|c| c.iv.is_some());
        let away = |c: &Contract| (c.strike - c.underlying).abs();
        let nearest = known().map(away).min_by(f64::total_cmp)?;
        let at: Vec<f64> = known()
            .filter(|c| away(c) <= nearest)
            .filter_map(|c| c.iv)
            .collect();
        Some(at.iter().sum::<f64>() / at.len() as f64)
    }

    /// Keeps `expiry`'s contracts only. The other expiries are still listed.
    pub(crate) fn only(mut self, expiry: Option<Ts>) -> Chain {
        if let Some(expiry) = expiry {
            (self.contracts).retain(|contract| contract.expiry == expiry);
        }
        self
    }
}

fn strikes(contracts: &[Contract]) -> Vec<Strike<'_>> {
    contracts
        .chunk_by(|a, b| (a.expiry, a.strike) == (b.expiry, b.strike))
        .map(|pair| {
            let side = |call: bool| pair.iter().find(|c| c.call == call);
            (pair[0].strike, side(true), side(false))
        })
        .collect()
}

/// When the options of a date expire: 8:00 UTC, on Deribit and Binance.
pub(crate) fn eight_utc(year: i64, month: u32, day: u32) -> Ts {
    days_from_civil(year, month, day) * DAY + 8 * HOUR
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_us_option_s_symbol_says_what_it_is() {
        for (symbol, title) in [
            ("AAPL270219C00345000", "AAPL 345C 2027-02-19"),
            ("SPXW270205P07430000", "SPXW 7430P 2027-02-05"),
            ("F270115C00012500", "F 12.5C 2027-01-15"),
        ] {
            let terms = Terms::of(symbol).unwrap();
            assert_eq!(terms.title(), title);
            assert_eq!(Terms::named(title).as_deref(), Some(symbol));
        }
        assert_eq!(
            Terms::named("aapl 345c 2027-02-19").as_deref(),
            Some("AAPL270219C00345000")
        );
        for (symbol, root, strike) in [
            ("deribit:BTC-26MAR27-50000-C", "BTC", 50_000.0),
            ("deribit:XRP_USDC-26MAR27-2d5-C", "XRP_USDC", 2.5),
            ("binance-options:ETH-270326-5500-C", "ETH", 5_500.0),
        ] {
            let day = parse_date("2027-03-26").unwrap();
            let call = true;
            let terms = Terms {
                root,
                day,
                call,
                strike,
            };
            assert_eq!(Terms::of(symbol), Some(terms));
        }
        for not in [
            "AAPL",
            "deribit:BTC-PERPETUAL",
            "deribit:BTC-26MAR27",
            "binance-usdm:BTCUSDT_270326",
            "ESH27.CME",
            "270219C00345000",
            "AAPL271319C00345000",
            "AAPL270219X00345000",
            "AAPL270219C0034500x",
            "dex:solana:HeLp6NuQkmYB4pYWo2zYs22mESHXPQYzXbB8n4V98jwC",
            "ééééééééé",
        ] {
            assert_eq!(Terms::of(not), None, "{not}");
        }
        for not in [
            "AAPL 345C",
            "AAPL 345 2027-02-19",
            "AAPL C 2027-02-19",
            "buy 345C 2027-13-01",
        ] {
            assert_eq!(Terms::named(not), None, "{not}");
        }
        let (call, put) = ("AAPL270219C00345000", "AAPL270219P00345000");
        let worth = |symbol: &str, price| Terms::of(symbol).unwrap().intrinsic(price);
        assert_eq!([worth(call, 350.0), worth(put, 350.0)], [5.0, 0.0]);
        assert_eq!([worth(call, 340.0), worth(put, 340.0)], [0.0, 5.0]);
    }

    fn contract(expiry: Ts, strike: f64, call: bool) -> Contract {
        Contract {
            symbol: format!("{expiry}-{strike}-{call}"),
            expiry,
            strike,
            call,
            bid: None,
            ask: None,
            last: None,
            mark: None,
            iv: None,
            volume: None,
            open_interest: None,
            underlying: 100.0,
            greeks: None,
        }
    }

    #[test]
    fn a_chain_goes_by_expiry_then_strike_the_calls_first() {
        let contracts = vec![
            contract(2, 90.0, true),
            contract(1, 110.0, false),
            contract(1, 110.0, true),
            contract(1, 9.5, false),
        ];
        let chain = Chain::new(100.0, "USD", contracts);
        assert_eq!(chain.expiries, [1, 2]);
        let order: Vec<_> = (chain.contracts.iter())
            .map(|c| (c.expiry, c.strike, c.call))
            .collect();
        assert_eq!(
            order,
            [
                (1, 9.5, false),
                (1, 110.0, true),
                (1, 110.0, false),
                (2, 90.0, true)
            ]
        );
        assert_eq!(chain.expiring(1).len(), 3);
        assert!(chain.expiring(3).is_empty());
        let strikes: Vec<_> = (chain.strikes().iter())
            .map(|(strike, call, put)| (*strike, call.is_some(), put.is_some()))
            .collect();
        assert_eq!(
            strikes,
            [(9.5, false, true), (110.0, true, true), (90.0, true, false)]
        );
        let chain = chain.only(Some(2));
        assert_eq!((chain.expiries.len(), chain.contracts.len()), (2, 1));
    }

    #[test]
    fn the_volatility_at_the_money_is_of_the_nearest_strike_with_one() {
        let with = |strike, call, iv| Contract {
            iv,
            ..contract(1, strike, call)
        };
        let contracts = vec![
            with(80.0, true, Some(0.9)),
            with(99.0, true, None),
            with(104.0, true, Some(0.5)),
            with(104.0, false, Some(0.75)),
        ];
        let chain = Chain::new(100.0, "USD", contracts);
        assert_eq!(chain.at_the_money(1), Some(0.625));
        assert_eq!(chain.at_the_money(2), None);
    }

    #[test]
    fn greeks_by_black_scholes_are_hull_s_and_fill_only_what_a_venue_left_out() {
        // A year at the money, 20% volatility, 5% a year.
        let near = |a: f64, b: f64| (a - b).abs() < 2e-5;
        let call = Greeks::black_scholes(true, 100.0, 100.0, 1.0, 0.2, 0.05).unwrap();
        assert!(near(call.delta, 0.636_831), "{call:?}");
        assert!(near(call.gamma, 0.018_762) && near(call.vega, 0.375_240));
        assert!(near(call.theta, -6.414_028 / 365.0), "{call:?}");
        let put = Greeks::black_scholes(false, 100.0, 100.0, 1.0, 0.2, 0.05).unwrap();
        assert!(near(put.delta, -0.363_169) && near(put.gamma, call.gamma));
        assert!(near(put.theta, -1.657_880 / 365.0), "{put:?}");
        assert_eq!(
            Greeks::black_scholes(true, 100.0, 100.0, 0.0, 0.2, 0.0),
            None
        );
        assert!(near(normal(0.0), 0.5) && near(normal(-1.96), 0.024_998));

        let given = Greeks {
            delta: 0.1,
            gamma: 0.0,
            vega: 0.0,
            theta: 0.0,
        };
        let year = YEAR;
        let contracts = vec![
            Contract {
                iv: Some(0.2),
                ..contract(year, 100.0, true)
            },
            Contract {
                greeks: Some(given),
                ..contract(year, 110.0, true)
            },
            contract(year, 120.0, true),
        ];
        let mut chain = Chain::new(100.0, "USD", contracts);
        assert!(chain.fill_greeks(0.0, 0));
        let filled: Vec<_> = chain.contracts.iter().map(|c| c.greeks).collect();
        assert!(near(filled[0].unwrap().delta, normal(0.1)), "{filled:?}");
        assert_eq!((filled[1], filled[2]), (Some(given), None));
        assert_eq!(chain.strikes_at(year).len(), 3);
        assert!(chain.strikes_at(1).is_empty());
    }

    #[test]
    fn the_volatility_a_price_implies_is_the_one_that_values_it_so() {
        // Hull's: a year at the money, 20% volatility, 5% a year.
        assert!((value(true, 100.0, 100.0, 1.0, 0.2, 0.05) - 10.450_584).abs() < 2e-5);
        assert!((value(false, 100.0, 100.0, 1.0, 0.2, 0.05) - 5.573_526).abs() < 2e-5);
        for (call, strike, vol) in [(true, 120.0, 0.35), (false, 80.0, 0.6), (true, 95.0, 0.12)] {
            let price = value(call, 100.0, strike, 0.25, vol, 0.04);
            let found = implied(call, 100.0, strike, 0.25, 0.04, price).unwrap();
            assert!((found - vol).abs() < 1e-4, "{found} for {vol}");
        }
        // Worth less than nothing, or more than the underlying.
        assert_eq!(implied(true, 100.0, 100.0, 1.0, 0.0, 0.0), None);
        assert_eq!(implied(true, 100.0, 100.0, 1.0, 0.0, 101.0), None);

        // With no market, a contract's volatility is its last price's.
        let shut = Contract {
            last: Some(value(true, 100.0, 100.0, 1.0, 0.3, 0.0)),
            iv: Some(0.00001),
            ..contract(YEAR, 100.0, true)
        };
        let open = Contract {
            bid: Some(1.0),
            iv: Some(0.5),
            ..contract(YEAR, 100.0, false)
        };
        let mut chain = Chain::new(100.0, "USD", vec![shut, open, contract(YEAR, 90.0, true)]);
        chain.imply(0.0, 0);
        let ivs: Vec<_> = chain.contracts.iter().map(|c| c.iv).collect();
        assert_eq!((ivs[0], ivs[2]), (None, Some(0.5)));
        assert!((ivs[1].unwrap() - 0.3).abs() < 1e-4, "{ivs:?}");
    }
}
