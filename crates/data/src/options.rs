//! Options chains, in the shape every venue's are given here: Deribit's and Binance's.

use quantika_core::Ts;
use quantika_core::time::{DAY, HOUR, days_from_civil};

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
        (self.contracts)
            .chunk_by(|a, b| (a.expiry, a.strike) == (b.expiry, b.strike))
            .map(|pair| {
                let side = |call: bool| pair.iter().find(|c| c.call == call);
                (pair[0].strike, side(true), side(false))
            })
            .collect()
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

/// When the options of a date expire: 8:00 UTC, on Deribit and Binance.
pub(crate) fn eight_utc(year: i64, month: u32, day: u32) -> Ts {
    days_from_civil(year, month, day) * DAY + 8 * HOUR
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
