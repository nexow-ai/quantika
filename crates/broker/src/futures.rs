//! What a futures contract is of, and what a broker asks to hold one.

/// A contract's name without its month, how many units of what it's quoted in the price of it is
/// for, and the part of its value that's put up, in percent.
///
/// The sizes are the exchanges'. The margins are what TradeStation asked overnight on 2026-12-26,
/// which is what the exchange asks, long or short, whichever is more. LBR, CSC, GNF, Z3N, GD, XAZ,
/// SIR and KRW are Interactive Brokers' of that day, and MJY is as 6J.
///
/// ponytail: a part of the value, from one day. The exchanges set an amount for each contract and
/// change it as markets move: look again when they've moved far.
#[rustfmt::skip]
const CONTRACTS: [(&str, f64, f64); 88] = [
    // Metals, and the two-year yield.
    ("2YY", 1_000.0, 7.6),
    ("GC", 100.0, 6.7),
    ("SI", 5_000.0, 10.1),
    ("PL", 50.0, 9.0),
    ("PA", 100.0, 10.0),
    ("HG", 25_000.0, 9.2),
    ("ALI", 25.0, 8.4),
    ("HRC", 20.0, 3.4),
    ("MGC", 10.0, 7.0),
    ("SIL", 1_000.0, 10.2),
    ("QO", 50.0, 6.7),
    // Energy.
    ("CL", 1_000.0, 10.9),
    ("BZ", 1_000.0, 12.9),
    ("NG", 10_000.0, 14.7),
    ("RB", 42_000.0, 8.0),
    ("HO", 42_000.0, 8.4),
    ("QM", 500.0, 10.9),
    ("QG", 2_500.0, 14.8),
    // Grains.
    ("ZC", 5_000.0, 5.5),
    ("ZW", 5_000.0, 8.2),
    ("KE", 5_000.0, 7.5),
    ("ZS", 5_000.0, 4.0),
    ("ZM", 100.0, 5.0),
    ("ZL", 60_000.0, 6.6),
    ("ZO", 5_000.0, 7.7),
    ("ZR", 2_000.0, 3.5),
    // Softs, and lumber.
    ("KC", 37_500.0, 11.6),
    ("CC", 10.0, 10.3),
    ("SB", 112_000.0, 6.7),
    ("CT", 50_000.0, 5.1),
    ("OJ", 15_000.0, 12.4),
    ("LBR", 27.5, 20.5),
    // Livestock and dairy.
    ("LE", 40_000.0, 3.4),
    ("GF", 50_000.0, 3.7),
    ("HE", 40_000.0, 7.0),
    ("DC", 2_000.0, 4.9),
    ("CB", 20_000.0, 7.6),
    ("CSC", 20_000.0, 24.4),
    ("GNF", 44_000.0, 11.5),
    ("DY", 44_000.0, 5.7),
    // Bonds, and the Fed's rate.
    ("ZT", 2_000.0, 0.7),
    ("Z3N", 3_000.0, 0.9),
    ("ZF", 1_000.0, 1.4),
    ("ZN", 1_000.0, 2.0),
    ("TN", 1_000.0, 2.7),
    ("ZB", 1_000.0, 3.9),
    ("UB", 1_000.0, 5.3),
    ("ZQ", 4_167.0, 0.4),
    // Indices.
    ("ES", 50.0, 7.6),
    ("NQ", 20.0, 8.6),
    ("YM", 5.0, 6.5),
    ("RTY", 50.0, 8.7),
    ("MES", 5.0, 7.6),
    ("MNQ", 2.0, 8.6),
    ("MYM", 0.5, 6.6),
    ("M2K", 5.0, 8.7),
    ("NKD", 5.0, 9.4),
    ("NIY", 500.0, 9.6),
    ("GD", 250.0, 12.0),
    // Sectors of the S&P 500.
    ("XAF", 250.0, 5.9),
    ("XAE", 100.0, 8.2),
    ("XAV", 100.0, 6.0),
    ("XAI", 100.0, 5.7),
    ("XAP", 100.0, 5.3),
    ("XAU", 100.0, 7.7),
    ("XAB", 100.0, 8.2),
    ("XAZ", 250.0, 6.9),
    // Currencies.
    ("6E", 125_000.0, 1.6),
    ("6B", 62_500.0, 2.4),
    ("6J", 12_500_000.0, 4.0),
    ("6A", 100_000.0, 3.0),
    ("6C", 100_000.0, 1.3),
    ("6S", 125_000.0, 2.8),
    ("6N", 100_000.0, 2.5),
    ("6M", 500_000.0, 4.9),
    ("6L", 100_000.0, 8.4),
    ("6Z", 500_000.0, 5.5),
    ("SIR", 500.0, 12.2),
    ("KRW", 125_000_000.0, 18.8),
    // Their micros, and the euro's pairs.
    ("M6E", 12_500.0, 1.6),
    ("M6B", 6_250.0, 2.4),
    ("M6A", 10_000.0, 3.0),
    ("MJY", 1_250_000.0, 4.0),
    ("RP", 125_000.0, 1.4),
    ("RY", 125_000.0, 3.1),
    ("RF", 125_000.0, 1.9),
    // Coins.
    ("BTC", 5.0, 22.2),
    ("ETH", 50.0, 30.9),
];

/// How many units the contract called `root` is of and the part of its value it takes to hold
/// one, both in millionths. None for one that isn't known.
pub(crate) fn terms(root: &str) -> Option<(i64, i64)> {
    let (_, size, margin) = CONTRACTS.iter().find(|(one, ..)| *one == root)?;
    Some(((size * 1e6) as i64, (margin * 1e4).round() as i64))
}

#[cfg(test)]
mod tests {
    use quantika_data::library;

    use super::*;

    #[test]
    fn every_future_of_the_library_has_its_terms_but_two() {
        let futures = (library::all().iter()).filter_map(|one| one.symbol.strip_suffix("=F"));
        let unknown: Vec<&str> = futures.filter(|root| terms(root).is_none()).collect();
        // The aluminum premium, and Dutch gas, whose size is the hours of its month.
        assert_eq!(unknown, ["AUP", "TTF"]);
        assert_eq!(terms("MYM"), Some((500_000, 66_000)));
        assert_eq!(terms("KRW"), Some((125_000_000_000_000, 188_000)));
    }
}
