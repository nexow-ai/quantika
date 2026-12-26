//! Decentralized exchanges, by GeckoTerminal: the pools trending on each chain, where new coins
//! trade first, and their bars.

use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

use quantika_core::time::now;
use quantika_core::{AssetClass, Bar, Instrument, InstrumentId, Interval, Price, Qty, Ts};
use serde_json::Value;

use crate::{History, Ticker, made_of, rows};

/// Its symbols are a chain and a pool's address: `dex:solana:3EEzx…`.
pub const VENUE: &str = "dex";

/// The chains asked about, as GeckoTerminal calls them, and their names.
pub const CHAINS: [(&str, &str); 5] = [
    ("solana", "Solana"),
    ("base", "Base"),
    ("eth", "Ethereum"),
    ("bsc", "BNB Chain"),
    ("arbitrum", "Arbitrum"),
];

/// Without a key it takes 30 requests a minute.
const PACE: Duration = Duration::from_millis(2_100);
/// The most bars an answer brings.
const PAGE: usize = 1000;

/// Waits for a request's turn: they're [`PACE`] apart, whichever thread asks.
fn wait_turn() {
    static NEXT: Mutex<Option<Instant>> = Mutex::new(None);
    let turn = {
        // Poisoned by a panic elsewhere, it still says when.
        let mut next = NEXT.lock().unwrap_or_else(|err| err.into_inner());
        let turn = next.map_or_else(Instant::now, |next| next.max(Instant::now()));
        *next = Some(turn + PACE);
        turn
    };
    thread::sleep(turn.saturating_duration_since(Instant::now()));
}

fn get(path: &str) -> Result<Value, String> {
    wait_turn();
    let url = format!("https://api.geckoterminal.com/api/v2/networks/{path}");
    let json = crate::get(&url, "GeckoTerminal")?;
    match json["errors"][0]["title"].as_str() {
        Some(title) => Err(format!("GeckoTerminal: {title}")),
        None => Ok(json),
    }
}

/// The pools trending on `chain`, the first the most.
pub fn tickers(chain: &str) -> Result<Vec<Ticker>, String> {
    let json = get(&format!("{chain}/trending_pools"))?;
    Ok(parse_tickers(&json, chain))
}

fn number(value: &Value) -> Option<f64> {
    value.as_str()?.parse().ok()
}

fn parse_tickers(json: &Value, chain: &str) -> Vec<Ticker> {
    (rows(&json["data"]).iter())
        .filter_map(|pool| {
            let pool = &pool["attributes"];
            Some(Ticker {
                symbol: format!("{VENUE}:{chain}:{}", pool["address"].as_str()?),
                price: number(&pool["base_token_price_usd"])?,
                change: number(&pool["price_change_percentage"]["h24"])?,
                turnover: number(&pool["volume_usd"]["h24"])?,
                funding: None,
                open_interest: None,
                name: pool["name"].as_str()?.to_owned(),
            })
        })
        .collect()
}

/// A pool as it is now.
#[derive(Clone, Debug, PartialEq)]
pub struct Pool {
    /// As it was asked for.
    pub address: String,
    pub name: String,
    /// Its first coin's, in dollars.
    pub price: f64,
    /// What it holds of both its coins, in dollars.
    pub size: f64,
}

/// The pools at `addresses` on `chain`, as they were within the last minute.
pub fn pools(chain: &str, addresses: &[&str]) -> Result<Vec<Pool>, String> {
    let mut all = Vec::new();
    // The most it answers at once.
    for some in addresses.chunks(30) {
        let json = get(&format!("{chain}/pools/multi/{}", some.join(",")))?;
        all.extend(parse_pools(&json, some));
    }
    Ok(all)
}

fn parse_pools(json: &Value, asked: &[&str]) -> Vec<Pool> {
    (rows(&json["data"]).iter())
        .filter_map(|pool| {
            let pool = &pool["attributes"];
            // Ethereum's can be written in capitals, which say nothing.
            let address = pool["address"].as_str()?;
            let as_asked = asked.iter().find(|one| one.eq_ignore_ascii_case(address))?;
            Some(Pool {
                address: (*as_asked).to_owned(),
                name: pool["name"].as_str()?.to_owned(),
                price: number(&pool["base_token_price_usd"])?,
                size: number(&pool["reserve_in_usd"])?,
            })
        })
        .collect()
}

/// The finished `interval` bars from `from` to `to` of `pool`, a chain and an address, in dollars:
/// the last six months at most.
///
/// ponytail: prices keep nine decimals, so a coin under a millionth of a dollar has three digits.
pub fn history(pool: &str, interval: Interval, from: Ts, to: Ts) -> Result<History, String> {
    let (chain, address) = pool
        .split_once(':')
        .ok_or("a pool is dex:CHAIN:ADDRESS: quantika-cli tickers dex lists those trending")?;
    let (timeframe, aggregate) = match interval {
        Interval::M1 => ("minute", 1),
        Interval::M5 => ("minute", 5),
        Interval::M15 => ("minute", 15),
        Interval::H1 => ("hour", 1),
        Interval::D1 => ("day", 1),
        Interval::M30 | Interval::W1 => {
            let part = match interval {
                Interval::W1 => Interval::D1,
                _ => Interval::M15,
            };
            return made_of(interval, from, |from| history(pool, part, from, to));
        }
    };
    let mut bars: Vec<Bar> = Vec::new();
    let mut before = to.min(now()) / 1_000_000_000;
    let mut name = None;
    loop {
        let json = get(&format!(
            "{chain}/pools/{address}/ohlcv/{timeframe}?aggregate={aggregate}\
             &limit={PAGE}&before_timestamp={before}"
        ))?;
        let page = parse_bars(&json);
        name = name.or_else(|| coin(&json));
        let full = page.len() >= PAGE;
        // The newest first.
        let Some(last) = page.last().map(|bar| bar.ts) else {
            break;
        };
        bars.extend(page);
        if !full || last <= from {
            break;
        }
        before = last / 1_000_000_000;
    }
    bars.reverse();
    bars.dedup_by_key(|bar| bar.ts);
    let now = now();
    bars.retain(|bar| (from..to).contains(&bar.ts) && bar.ts + interval.nanos() <= now);
    let chain = CHAINS.iter().find(|c| c.0 == chain).map_or(chain, |c| c.1);
    Ok(History {
        instrument: Instrument {
            id: InstrumentId(0),
            symbol: pool.to_owned(),
            venue: VENUE.to_owned(),
            asset_class: AssetClass::Crypto,
            currency: "USD".into(),
            tick: Price::from_f64(1e-9),
            lot: Qty::from_f64(1e-6),
            multiplier: 1,
            name: format!("{} on {chain}", name.unwrap_or_else(|| address.to_owned())),
        },
        bars,
    })
}

/// The name of what the pool of a bars' answer trades.
fn coin(json: &Value) -> Option<String> {
    let base = &json["meta"]["base"];
    Some(format!(
        "{} ({})",
        base["name"].as_str()?,
        base["symbol"].as_str()?
    ))
}

/// `[seconds, open, high, low, close, dollars traded]` each, the newest first.
fn parse_bars(json: &Value) -> Vec<Bar> {
    (rows(&json["data"]["attributes"]["ohlcv_list"]).iter())
        .filter_map(|row| {
            let at = |i: usize| row[i].as_f64();
            let close = at(4)?;
            Some(Bar {
                ts: row[0].as_i64()? * 1_000_000_000,
                open: Price::from_f64(at(1)?),
                high: Price::from_f64(at(2)?),
                low: Price::from_f64(at(3)?),
                close: Price::from_f64(close),
                // In coins, as everywhere else.
                volume: Qty::from_f64(if close > 0.0 { at(5)? / close } else { 0.0 }),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn trending_pools_are_tickers_with_names() {
        let json = json!({"data": [{"id": "solana_3EEz", "attributes": {
            "base_token_price_usd": "0.0018459386362391715", "address": "3EEz",
            "name": "SOLC / SOL", "price_change_percentage": {"h1": "-0.739", "h24": "-40.594"},
            "volume_usd": {"h1": "236330.6", "h24": "5732400.25"}}},
            {"id": "solana_new", "attributes": {"address": "new", "name": "NEW / SOL",
                "base_token_price_usd": null}}]});
        let ticker = Ticker {
            symbol: "dex:solana:3EEz".into(),
            price: 0.0018459386362391715,
            change: -40.594,
            turnover: 5_732_400.25,
            funding: None,
            open_interest: None,
            name: "SOLC / SOL".into(),
        };
        assert_eq!(parse_tickers(&json, "solana"), [ticker]);
    }

    #[test]
    fn a_pool_is_named_as_it_was_asked_for() {
        let json = json!({"data": [{"attributes": {"address": "0xab12", "name": "PEPE / WETH",
            "base_token_price_usd": "0.0000071", "reserve_in_usd": "44574.0171"}},
            {"attributes": {"address": "0xcd34", "name": "GONE", "base_token_price_usd": null}}]});
        let pool = Pool {
            address: "0xAB12".into(),
            name: "PEPE / WETH".into(),
            price: 0.0000071,
            size: 44574.0171,
        };
        assert_eq!(parse_pools(&json, &["0xAB12", "0xcd34"]), [pool]);
    }

    #[test]
    fn a_pool_s_volume_is_in_coins() {
        let json = json!({"data": {"attributes": {"ohlcv_list": [
            [1797976800, 0.0018, 0.0022, 0.0016, 0.002, 200.0],
            [1797973200, 0.0018, 0.0021, 0.0015, 0.0018, 90.0]]}},
            "meta": {"base": {"name": "Solana Classic", "symbol": "SOLC"}}});
        let bars = parse_bars(&json);
        assert_eq!(bars[0].ts, 1_797_976_800 * 1_000_000_000);
        assert_eq!(bars[0].volume, Qty::from_f64(100_000.0));
        assert_eq!(bars[1].low, Price::from_f64(0.0015));
        assert_eq!(coin(&json).as_deref(), Some("Solana Classic (SOLC)"));
    }

    #[test]
    fn what_is_not_a_pool_is_refused_unasked() {
        let said = history("solana", Interval::D1, 0, 1).unwrap_err();
        assert!(said.contains("dex:CHAIN:ADDRESS"), "{said}");
    }
}
