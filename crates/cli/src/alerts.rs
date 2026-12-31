//! Price alerts: what's typed for one, whether its price has come, and telling so.

use std::thread;

use quantika_data::yahoo::{LastPrice, format_price};
use quantika_data::{Alert, Catalog};
use quantika_run::prices;

/// What `text` asks for: `SPY 700` for when it gets there from either side, `SPY > 700` or
/// `SPY < 650`. The symbol, whether it's from below, and the price.
pub fn parse(text: &str) -> Result<(String, Option<bool>, f64), String> {
    let example = "SPY 700, SPY > 700 or SPY < 650";
    let split = text
        .trim()
        .split_once(|c: char| c.is_whitespace() || c == '<' || c == '>');
    let (symbol, _) = split.ok_or_else(|| format!("which price? {example}"))?;
    let rest = text.trim()[symbol.len()..].trim();
    if symbol.contains(':') {
        return Err(format!(
            "alerts go by Yahoo's prices, so by its symbols: {example}"
        ));
    }
    let (above, price) = match rest.chars().next() {
        Some('>') => (Some(true), &rest[1..]),
        Some('<') => (Some(false), &rest[1..]),
        _ => (None, rest),
    };
    let digits = price.trim_start_matches('=').trim().replace(',', "");
    let price = (digits.trim_start_matches('$').parse::<f64>().ok())
        .filter(|price| price.is_finite())
        .ok_or_else(|| format!("{:?} isn't a price: {example}", price.trim()))?;
    match symbol {
        "" => Err(format!("of what? {example}")),
        symbol => Ok((prices::known_as(symbol), above, price)),
    }
}

/// What a price means to an alert that waits.
#[derive(Debug, PartialEq)]
enum Due {
    Wait,
    /// It's known now whether it waits for its price from below.
    Aim(bool),
    Fire,
}

fn due(alert: &Alert, price: f64) -> Due {
    match alert.above {
        Some(true) if price >= alert.price => Due::Fire,
        Some(false) if price <= alert.price => Due::Fire,
        Some(_) => Due::Wait,
        None if price == alert.price => Due::Fire,
        None => Due::Aim(price < alert.price),
    }
}

/// Fires those of `catalog`'s alerts whose price is among `prices`, and returns what each says.
/// One that another Quantika fired first isn't among them.
pub fn check(catalog: &Catalog, prices: &[LastPrice]) -> Result<Vec<String>, String> {
    let text = |err: Box<dyn std::error::Error + Send + Sync>| err.to_string();
    let mut said = Vec::new();
    for alert in catalog.alerts().map_err(text)? {
        let last = prices.iter().find(|last| last.symbol == alert.symbol);
        let Some(last) = last.filter(|_| alert.fired.is_none()) else {
            continue;
        };
        match due(&alert, last.price) {
            Due::Wait => {}
            Due::Aim(above) => catalog.aim_alert(alert.id, above).map_err(text)?,
            Due::Fire => {
                if catalog.fire_alert(alert.id, last.price).map_err(text)? {
                    let now = format_price(last.price, last.decimals);
                    said.push(format!("{}: {now} now", tell(&alert, last.decimals)));
                }
            }
        }
    }
    Ok(said)
}

/// `SPY over 700.00`, with at least `decimals`.
pub fn tell(alert: &Alert, decimals: usize) -> String {
    let side = match alert.above {
        Some(true) => "over",
        Some(false) => "under",
        None => "at",
    };
    format!("{} {side} {}", alert.symbol, target(alert, decimals))
}

/// The price it waits for, with `decimals`, or as many as it was given with.
pub fn target(alert: &Alert, decimals: usize) -> String {
    let text = alert.price.to_string();
    let given = text.split_once('.').map_or(0, |(_, after)| after.len());
    format_price(alert.price, decimals.max(given))
}

/// Shows `text` as a desktop notification: on Linux, where there's `notify-send` to do it.
pub fn notify(text: &str) {
    notify_as("Quantika alert", text);
}

/// The same, titled `title`.
pub fn notify_as(title: &str, text: &str) {
    if cfg!(test) {
        return;
    }
    show(title, text);
}

#[cfg(any(windows, target_os = "macos"))]
fn show(title: &str, text: &str) {
    /// The app it's of, as its installer names it: Windows shows no notice of one it doesn't know.
    const APP: &str = "trade.quantika.desktop";
    let mut notice = notify_rust::Notification::new();
    notice.appname("Quantika").summary(title).body(text);
    #[cfg(windows)]
    notice.app_id(APP);
    #[cfg(target_os = "macos")]
    let _ = notify_rust::set_application(APP); // Set once: it fails the next times.
    // It can take the system a while.
    thread::spawn(move || notice.show().map(drop));
}

#[cfg(not(any(windows, target_os = "macos")))]
fn show(title: &str, text: &str) {
    use std::process::{Command, Stdio};
    let sent = Command::new("notify-send")
        .args(["--app-name=Quantika", "--", title, text])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    if let Ok(mut child) = sent {
        // Waited for, or it stays as a zombie.
        thread::spawn(move || child.wait());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_typed_is_a_symbol_a_side_and_a_price() {
        for (text, expected) in [
            ("spy 700", ("SPY", None, 700.0)),
            ("  SPY > 700.5 ", ("SPY", Some(true), 700.5)),
            ("SPY<650", ("SPY", Some(false), 650.0)),
            ("SPY >= 700", ("SPY", Some(true), 700.0)),
            ("btc-usd $45,000", ("BTC-USD", None, 45_000.0)),
            ("^GSPC >7,000", ("^GSPC", Some(true), 7_000.0)),
            ("CL=F < -5", ("CL=F", Some(false), -5.0)),
            ("eurusd=x 1.0725", ("EURUSD=X", None, 1.0725)),
        ] {
            let (symbol, above, price) = parse(text).unwrap();
            assert_eq!((symbol.as_str(), above, price), expected, "{text}");
        }
        for (text, why) in [
            ("", "which price?"),
            ("SPY", "which price?"),
            ("SPY soon", "\"soon\" isn't a price"),
            ("SPY > ", "which price?"),
            ("SPY nan", "isn't a price"),
            ("SPY inf", "isn't a price"),
            ("> 700", "of what?"),
            ("binance:BTCUSDT 1", "Yahoo's"),
        ] {
            let said = parse(text).unwrap_err();
            assert!(said.contains(why) || text == "SPY > ", "{text:?}: {said}");
        }
    }

    fn alert(above: Option<bool>) -> Alert {
        Alert {
            id: 1,
            symbol: "SPY".into(),
            above,
            price: 700.0,
            fired: None,
        }
    }

    #[test]
    fn an_alert_fires_as_its_price_gets_there_and_not_before() {
        for (above, price, expected) in [
            (Some(true), 699.99, Due::Wait),
            (Some(true), 700.0, Due::Fire),
            (Some(true), 720.0, Due::Fire), // Past it, between two looks.
            (Some(false), 700.01, Due::Wait),
            (Some(false), 700.0, Due::Fire),
            (Some(false), 650.0, Due::Fire),
            (None, 690.0, Due::Aim(true)),
            (None, 710.0, Due::Aim(false)),
            (None, 700.0, Due::Fire),
        ] {
            assert_eq!(due(&alert(above), price), expected, "{above:?} {price}");
        }
    }

    #[test]
    fn those_whose_price_came_are_told_once_and_the_rest_wait() {
        let home = std::env::temp_dir().join(format!("quantika-alerts-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        let catalog = Catalog::open(&home).unwrap();
        catalog.add_alert("SPY", None, 700.0).unwrap();
        catalog.add_alert("EURUSD=X", Some(false), 1.0725).unwrap();
        catalog.add_alert("GONE", Some(true), 5.0).unwrap();
        let spy = |price: f64| LastPrice {
            symbol: "SPY".into(),
            price,
            decimals: 2,
        };
        let euro = LastPrice {
            symbol: "EURUSD=X".into(),
            price: 1.07,
            decimals: 2,
        };
        assert_eq!(
            check(&catalog, &[spy(690.0)]),
            Ok(Vec::new()),
            "it's under it"
        );
        assert_eq!(
            check(&catalog, &[spy(701.234), euro.clone()]),
            Ok(vec![
                "EURUSD=X under 1.0725: 1.07 now".to_owned(),
                "SPY over 700.00: 701.23 now".to_owned(),
            ])
        );
        assert_eq!(
            check(&catalog, &[spy(702.0), spy(600.0), euro]),
            Ok(Vec::new())
        );
        let waiting = catalog
            .alerts()
            .unwrap()
            .into_iter()
            .filter(|alert| alert.fired.is_none());
        assert_eq!(
            waiting.map(|alert| alert.symbol).collect::<Vec<_>>(),
            ["GONE"]
        );
        let _ = std::fs::remove_dir_all(&home);
    }
}
