//! What the end-to-end tests share.

use std::path::Path;

use quantika_core::time::DAY;
use quantika_core::{AssetClass, Bar, Instrument, InstrumentId, Interval, Price, Qty};
use quantika_data::Catalog;

/// Puts 300 daily bars of a sine wave under `SPY`, which crosses its averages again and again.
pub fn seed(home: &Path) {
    let catalog = Catalog::open(home).unwrap();
    let id = catalog
        .put_instrument(&Instrument {
            id: InstrumentId::default(),
            symbol: "SPY".into(),
            venue: "yahoo".into(),
            asset_class: AssetClass::Etf,
            currency: "USD".into(),
            tick: Price::from_f64(0.01),
            lot: Qty::from_f64(1.0),
            multiplier: 1,
            name: "SPDR S&P 500".into(),
        })
        .unwrap();
    let start = 19_000 * DAY; // 2022-01-08
    let bars: Vec<Bar> = (0..300)
        .map(|day| {
            let price = Price::from_f64(100.0 + (day as f64 / 20.0).sin() * 20.0);
            Bar {
                ts: start + day * DAY,
                open: price,
                high: price,
                low: price,
                close: price,
                volume: Qty::from_f64(1000.0),
            }
        })
        .collect();
    catalog
        .save_bars(id, Interval::D1, &bars, "test", true)
        .unwrap();
}
