//! What an account holds, read once, for the Portfolio pane: all its balances and positions, not
//! only a run's instruments. Read only: nothing here places, changes or cancels an order.

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};

/// A balance, or a position.
#[derive(Clone, Debug, PartialEq)]
pub struct Holding {
    /// The asset, or the instrument held.
    pub name: String,
    /// Negative for a short position.
    pub qty: f64,
    /// What it's worth in `currency`, where the venue says.
    pub value: Option<f64>,
    /// A position's unrealized gain, in `currency`.
    pub gain: Option<f64>,
    pub currency: String,
}

/// What one venue's account holds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Holdings {
    pub rows: Vec<Holding>,
    /// What the account is worth in each currency it's kept in, as the venue counts it: a stock
    /// position by its value, a future by its gain.
    pub totals: Vec<(String, f64)>,
    /// What couldn't be read when the rest was: a market the keys don't reach.
    pub note: Option<String>,
}

impl Holdings {
    pub fn json(&self) -> Value {
        let rows: Vec<Value> = (self.rows.iter())
            .map(|row| {
                json!({"name": row.name, "qty": row.qty, "value": row.value, "gain": row.gain,
                       "currency": row.currency})
            })
            .collect();
        let totals: Vec<Value> = (self.totals.iter())
            .map(|(currency, total)| json!([currency, total]))
            .collect();
        json!({"rows": rows, "totals": totals, "note": self.note})
    }

    /// Adds `amount` to its total in `currency`.
    pub(crate) fn add(&mut self, currency: &str, amount: f64) {
        match self.totals.iter_mut().find(|(known, _)| known == currency) {
            Some((_, total)) => *total += amount,
            None => self.totals.push((currency.to_owned(), amount)),
        }
    }
}

/// The venues whose accounts can be read.
pub const VENUES: [&str; 5] = ["binance", "alpaca", "hyperliquid", "oanda", "ibkr"];

/// What `venue`'s account holds: its live account's where `live`, else its test one's.
pub fn read(venue: &str, live: bool) -> Result<Holdings, String> {
    match venue {
        "binance" => crate::binance::holdings(live),
        "alpaca" => crate::alpaca::holdings(live),
        "hyperliquid" => crate::hyperliquid::holdings(live),
        "oanda" => crate::oanda::holdings(live),
        "ibkr" => crate::ibkr::holdings(live),
        other => Err(format!("no venue {other}: {}", VENUES.join(", "))),
    }
}

/// A number the venue sends as text, as most do, or as a number; nothing is 0.
pub(crate) fn number(value: &Value) -> f64 {
    (value.as_str().and_then(|text| text.parse().ok()))
        .or_else(|| value.as_f64())
        .unwrap_or(0.0)
}

/// The JSON answer to `method` on `url`, with curl's `config` given on its stdin, so a key in
/// it is in no process's arguments; an error with the venue's reason when it says no.
pub(crate) fn http(
    method: &str,
    url: &str,
    config: &str,
    body: Option<&str>,
) -> Result<Value, String> {
    let mut args = vec![
        "-sS",
        "-m",
        "30",
        "-X",
        method,
        "-K",
        "-",
        "-w",
        "\n%{http_code}",
    ];
    if let Some(body) = body {
        args.extend([
            "-H",
            "Content-Type: application/json",
            "--data-binary",
            body,
        ]);
    }
    args.push(url);
    let mut curl = Command::new("curl")
        .args(&args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| format!("couldn't run curl: {err}"))?;
    if let Some(mut stdin) = curl.stdin.take() {
        stdin
            .write_all(config.as_bytes())
            .map_err(|err| err.to_string())?;
    }
    let out = curl.wait_with_output().map_err(|err| err.to_string())?;
    let text = String::from_utf8_lossy(&out.stdout);
    let (body, status) = text.rsplit_once('\n').unwrap_or(("", &text));
    if !out.status.success() {
        let said = String::from_utf8_lossy(&out.stderr);
        return Err(said.lines().last().unwrap_or("curl failed").to_owned());
    }
    let json: Value = serde_json::from_str(body).unwrap_or(Value::Null);
    match status.trim().parse::<u16>() {
        Ok(200..=299) => Ok(json),
        Ok(status) => {
            let why = ["msg", "message", "errorMessage", "error"]
                .iter()
                .find_map(|key| json[key].as_str())
                .unwrap_or(body.trim());
            Err(format!("{status}: {why}"))
        }
        Err(_) => Err(format!("no answer from {url}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_come_as_text_or_numbers_and_totals_add_up_by_currency() {
        assert_eq!(number(&json!("1.25")), 1.25);
        assert_eq!(number(&json!(2)), 2.0);
        assert_eq!(number(&Value::Null), 0.0);
        let mut holdings = Holdings::default();
        holdings.add("USDT", 10.0);
        holdings.add("BTC", 0.5);
        holdings.add("USDT", 5.0);
        assert_eq!(
            holdings.totals,
            [("USDT".into(), 15.0), ("BTC".into(), 0.5)]
        );
        let json = holdings.json();
        assert_eq!(json["totals"], json!([["USDT", 15.0], ["BTC", 0.5]]));
    }

    fn row(name: &str, qty: f64, value: Option<f64>, gain: Option<f64>, currency: &str) -> Holding {
        let (name, currency) = (name.to_owned(), currency.to_owned());
        Holding {
            name,
            qty,
            value,
            gain,
            currency,
        }
    }

    #[test]
    fn binance_s_spot_and_futures_accounts_read_as_its_docs_show_them() {
        let spot = json!({"canTrade": true, "balances": [
            {"asset": "BTC", "free": "0.5", "locked": "0.25"},
            {"asset": "USDT", "free": "1000.00", "locked": "0.00"},
            {"asset": "ETH", "free": "0.00000000", "locked": "0.00000000"},
        ]});
        let mut holdings = crate::binance::spot_holdings(&spot);
        let futures = json!({"totalMarginBalance": "520.5",
            "assets": [{"asset": "USDT", "walletBalance": "500.0", "unrealizedProfit": "20.5",
                        "marginBalance": "520.5"},
                       {"asset": "BNB", "walletBalance": "0", "marginBalance": "0"}],
            "positions": [{"symbol": "BTCUSDT", "positionSide": "BOTH", "positionAmt": "-0.010",
                           "unrealizedProfit": "20.5", "notional": "-650.0"},
                          {"symbol": "ETHUSDC", "positionAmt": "0.000"}]});
        crate::binance::usdm_holdings(&futures, &mut holdings);
        assert_eq!(
            holdings.rows,
            [
                row("BTC", 0.75, Some(0.75), None, "BTC"),
                row("USDT", 1000.0, Some(1000.0), None, "USDT"),
                row(
                    "USDT futures wallet",
                    500.0,
                    Some(520.5),
                    Some(20.5),
                    "USDT"
                ),
                row("BTCUSDT", -0.01, Some(-650.0), Some(20.5), "USDT"),
            ]
        );
        // The futures wallet counts with its gain; a position's value isn't counted again.
        assert_eq!(
            holdings.totals,
            [("BTC".into(), 0.75), ("USDT".into(), 1520.5)]
        );
    }

    #[test]
    fn alpaca_counts_its_equity_and_hyperliquid_its_account_value_and_spot() {
        let account = json!({"currency": "USD", "cash": "1000.5", "equity": "2500.5"});
        let positions = json!([{"symbol": "SPY", "qty": "2", "market_value": "1500",
                                "unrealized_pl": "-12.5"}]);
        let holdings = crate::alpaca::alpaca_holdings(&account, &positions);
        assert_eq!(
            holdings.rows,
            [
                row("USD", 1000.5, Some(1000.5), None, "USD"),
                row("SPY", 2.0, Some(1500.0), Some(-12.5), "USD"),
            ]
        );
        assert_eq!(holdings.totals, [("USD".into(), 2500.5)]);

        let perps = json!({"marginSummary": {"accountValue": "105.25", "totalNtlPos": "60"},
            "assetPositions": [{"type": "oneWay", "position": {"coin": "ETH", "szi": "-0.02",
                "positionValue": "60.0", "unrealizedPnl": "1.5", "entryPx": "3075"}}]});
        let spot = json!({"balances": [{"coin": "USDC", "total": "10.0", "hold": "0.0"},
                                       {"coin": "HYPE", "total": "0.0", "hold": "0.0"}]});
        let holdings = crate::hyperliquid::hyperliquid_holdings(&perps, &spot);
        assert_eq!(
            holdings.rows,
            [
                row("USDC", 10.0, Some(10.0), None, "USDC"),
                row("ETH perp", -0.02, Some(60.0), Some(1.5), "USDC"),
                row("USDC perp account", 105.25, Some(105.25), None, "USDC"),
            ]
        );
        assert_eq!(holdings.totals, [("USDC".into(), 115.25)]);
    }

    #[test]
    fn oanda_counts_its_nav_and_a_position_long_less_short() {
        let summary = json!({"account": {"currency": "EUR", "balance": "1000.0", "NAV": "1012.5",
                                         "unrealizedPL": "12.5"}});
        let positions = json!({"positions": [
            {"instrument": "EUR_USD", "long": {"units": "1000"}, "short": {"units": "-250"},
             "unrealizedPL": "12.5"},
            {"instrument": "USD_JPY", "long": {"units": "0"}, "short": {"units": "0"}}]});
        let holdings = crate::oanda::oanda_holdings(&summary, &positions);
        assert_eq!(
            holdings.rows,
            [
                row("EUR", 1000.0, Some(1000.0), None, "EUR"),
                row("EUR_USD", 750.0, None, Some(12.5), "EUR"),
            ]
        );
        assert_eq!(holdings.totals, [("EUR".into(), 1012.5)]);
    }
}
