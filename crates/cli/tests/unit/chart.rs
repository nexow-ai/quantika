//! Unit tests for `src/chart.rs`. Compiled as its `tests` module through the `#[path]` there, so
//! they reach private items.

use quantika_core::{Price, Qty};

use super::*;

fn bar(open: f64, close: f64) -> Bar {
    Bar {
        ts: 0,
        open: Price::from_f64(open),
        high: Price::from_f64(open.max(close)),
        low: Price::from_f64(open.min(close)),
        close: Price::from_f64(close),
        volume: Qty::from_f64(1.0),
    }
}

/// The pixel at `(x, y)`, without its alpha.
fn at(image: &RgbaImage, x: u32, y: u32) -> [u8; 3] {
    let [r, g, b, _] = image.get_pixel(x, y).0;
    [r, g, b]
}

#[test]
fn candles_rise_and_fall_where_their_prices_are() {
    // Up from 10 to 20, then down from 20 to 10: two candles, each half the width.
    let bars = [bar(10.0, 20.0), bar(20.0, 10.0)];
    let plot = Plot {
        bars: &bars,
        shape: Shape::Candles,
        lines: &[],
        panel: None,
        profile: None,
        cursor: None,
        marks: &[],
        levels: &[],
        segments: &[],
        room: 0,
        axis: Axis::new((10.0, 20.0), false),
    };
    let image = render(&plot, 100, 100).unwrap();
    assert_eq!((image.width(), image.height()), (100, 100));
    // Mid-body, at 15: the left candle rises, the right one falls.
    let middle = (prices_height(100) / 2.0) as u32;
    assert_eq!(at(&image, 25, middle), theme::pixel(RISE));
    assert_eq!(at(&image, 75, middle), theme::pixel(FALL));
    // Clear beside the bodies, between the two candles, over the volume.
    assert_eq!(image.get_pixel(50, middle).0[3], 0, "transparent there");
    assert!(image.get_pixel(25, 99).0[3] > 0, "volume at the bottom");
}

#[test]
fn a_line_drawn_goes_through_its_points_and_stops_where_the_volume_starts() {
    assert_eq!(
        between(((0.0, -10.0), (10.0, 10.0)), 0.0, 5.0),
        Some(((5.0, 0.0), (7.5, 5.0)))
    );
    let inside = ((0.0, 1.0), (10.0, 2.0));
    assert_eq!(between(inside, 0.0, 5.0), Some(inside));
    assert_eq!(between(((0.0, 7.0), (10.0, 7.0)), 0.0, 5.0), None);

    // Ten bars at 11 on prices from 10 to 20, and a line from the first bar at 15 down past the
    // prices' bottom to 0 at the last.
    let bars = vec![bar(11.0, 11.0); 10];
    let orange = Color::Rgb(255, 150, 50);
    let segments = [([0.0, 15.0], [9.0, 0.0], orange)];
    let plot = Plot {
        bars: &bars,
        shape: Shape::Candles,
        lines: &[],
        panel: None,
        profile: None,
        cursor: None,
        marks: &[],
        levels: &[],
        segments: &segments,
        room: 0,
        axis: Axis::new((10.0, 20.0), false),
    };
    let image = render(&plot, 100, 100).unwrap();
    // At the second bar, x 15, it's at 13.33: 6.67/10 of the way down the prices.
    let y = (prices_height(100) * 6.67 / 10.0) as u32;
    let [r, g, b] = at(&image, 15, y);
    assert!(
        r > 245 && (145..156).contains(&g) && b < 56,
        "{:?}",
        [r, g, b]
    );
    // At bar 3.5, x 40, between two bars' volume, it would be under the prices: it isn't drawn.
    let y = (prices_height(100) * (20.0 - 9.17) / 10.0) as u32;
    assert!(y > prices_height(100) as u32);
    assert_eq!(image.get_pixel(40, y).0[3], 0);
}

#[test]
fn a_chart_has_room_over_and_under_its_prices() {
    let (low, high) = range(&[bar(100.0, 110.0)]);
    assert!(low < 100.0 && high > 110.0, "{low} {high}");
    assert_eq!(range(&[]), (0.0, 1.0));
}

#[test]
fn a_drawdown_fills_up_to_zero_and_fills_are_marked_at_their_prices() {
    // From 0 down to -10 and back: the area between it and zero, at the top, is filled.
    let drawdown = Series {
        points: vec![(0.0, 0.0), (1.0, -10.0), (2.0, 0.0)],
        color: FALL,
        fill: Fill::Under,
    };
    let over = ((0.0, 2.0), (-10.0, 0.0));
    let buy = Mark {
        x: 0.5,
        y: -2.0,
        buy: true,
    };
    let image = lines(&[drawdown], &[buy], over, 200, 100).unwrap();
    let [r, g, b, alpha] = image.get_pixel(100, 30).0;
    assert!((1..255).contains(&alpha), "faint under the line, {alpha}");
    let near = |a: u8, b: u8| a.abs_diff(b) <= 4;
    let fall = theme::pixel(FALL);
    assert!(
        near(r, fall[0]) && near(g, fall[1]) && near(b, fall[2]),
        "{r} {g} {b}"
    );
    assert_eq!(image.get_pixel(20, 95).0[3], 0, "nothing under the line");
    // The ▲ points up at -2, at a quarter of the way across.
    assert_eq!(at(&image, 50, 24), theme::pixel(RISE));
    assert_eq!(bounds(&[]), ((0.0, 1.0), (0.0, 1.0)));
}

#[test]
fn an_indicator_s_line_is_drawn_at_its_values() {
    // Flat at 12, under both candles' bodies' middles, which are at 15.
    let bars = [bar(10.0, 20.0), bar(20.0, 10.0)];
    let plot = Plot {
        bars: &bars,
        shape: Shape::Candles,
        lines: &[(vec![12.0, 12.0], OVERLAY)],
        panel: None,
        profile: None,
        cursor: None,
        marks: &[],
        levels: &[],
        segments: &[],
        room: 0,
        axis: Axis::new((10.0, 20.0), false),
    };
    let image = render(&plot, 100, 100).unwrap();
    let row = (prices_height(100) * 0.8) as u32;
    assert_eq!(at(&image, 50, row), theme::pixel(OVERLAY));
}

#[test]
fn a_shape_is_filled_inside_and_has_no_line() {
    // A band across the middle: from 4 to 6 of 0 to 10.
    let band = Series {
        points: vec![(0.0, 6.0), (10.0, 6.0), (10.0, 4.0), (0.0, 4.0)],
        color: RISE,
        fill: Fill::Shape,
    };
    let image = lines(&[band], &[], ((0.0, 10.0), (0.0, 10.0)), 100, 100).unwrap();
    let alpha = |y: u32| image.get_pixel(50, y).0[3];
    assert_eq!((alpha(20), alpha(80)), (0, 0), "nothing over or under it");
    let inside = alpha(50);
    assert!((1..100).contains(&inside), "faint: {inside}");
    assert!((38..=62).all(|y| alpha(y) <= inside), "no line around it");
}

#[test]
fn bars_still_to_come_leave_their_room_empty_and_fills_are_marked_on_theirs() {
    // Two bars where four fit: the right half is empty. A buy at 15 on the second.
    let buy = Mark {
        x: 1.0,
        y: 15.0,
        buy: true,
    };
    let plot = Plot {
        bars: &[bar(10.0, 20.0), bar(20.0, 10.0)],
        shape: Shape::Candles,
        lines: &[],
        panel: None,
        profile: None,
        cursor: None,
        axis: Axis::new((10.0, 20.0), false),
        marks: &[buy],
        levels: &[],
        segments: &[],
        room: 4,
    };
    let image = render(&plot, 200, 100).unwrap();
    let middle = (prices_height(100) / 2.0) as u32;
    assert_eq!(at(&image, 25, middle), theme::pixel(RISE), "the first bar");
    let right = (110..200).flat_map(|x| (0..middle - 2).map(move |y| (x, y)));
    assert!(
        right
            .into_iter()
            .all(|(x, y)| image.get_pixel(x, y).0[3] == 0)
    );
    assert_eq!(
        at(&image, 75, middle + 6),
        theme::pixel(Color::White),
        "the ▲ under 15"
    );
}

#[test]
fn a_chart_reaches_the_prices_that_are_near_it() {
    use ratatui::style::Color;
    let reach = |levels: &[f64]| {
        let levels: Vec<_> = levels.iter().map(|&price| (price, Color::Red)).collect();
        super::reach((100.0, 200.0), &levels)
    };
    assert_eq!(reach(&[]), (100.0, 200.0));
    assert_eq!(
        reach(&[150.0, 20.0, 260.0]),
        (100.0, 200.0),
        "inside, or far"
    );
    let (low, high) = reach(&[60.0]);
    assert!(low < 60.0 && low > 50.0 && high == 200.0, "{low} {high}");
}

#[test]
fn a_log_scale_puts_each_doubling_as_far_up_and_needs_prices_over_zero() {
    let log = Axis::new((1.0, 100.0), true);
    assert!(
        (log.down(10.0) - 0.5).abs() < 1e-12,
        "10 halfway from 1 to 100"
    );
    assert!((log.price(0.5) - 10.0).abs() < 1e-9);
    let linear = Axis::new((1.0, 100.0), false);
    assert!((linear.down(50.5) - 0.5).abs() < 1e-12);
    assert_eq!(Axis::new((-1.0, 1.0), true), Axis::new((-1.0, 1.0), false));
}

#[test]
fn heikin_ashi_bars_close_at_the_average_and_open_halfway_through_the_one_before() {
    let price = Price::from_f64;
    let bars = [
        Bar {
            open: price(10.0),
            high: price(14.0),
            low: price(8.0),
            close: price(12.0),
            ..bar(0.0, 0.0)
        },
        bar(12.0, 16.0),
    ];
    let smooth = heikin_ashi(&bars);
    let [first, second] = [&smooth[0], &smooth[1]];
    assert_eq!((first.open, first.close), (price(11.0), price(11.0)));
    assert_eq!((second.open, second.close), (price(11.0), price(14.0)));
    // Its low reaches its open, under the bar's.
    assert_eq!((second.low, second.high), (price(11.0), price(16.0)));
}

#[test]
fn each_shape_draws_its_own_way() {
    // Up from 10 to 20, then down: the first candle's middle, at 15, at a quarter across.
    let bars = [bar(10.0, 20.0), bar(20.0, 10.0)];
    let draw = |shape| {
        let plot = Plot {
            bars: &bars,
            shape,
            lines: &[],
            panel: None,
            profile: None,
            cursor: None,
            marks: &[],
            levels: &[],
            segments: &[],
            room: 0,
            axis: Axis::new((10.0, 20.0), false),
        };
        render(&plot, 100, 100).unwrap()
    };
    let middle = (prices_height(100) / 2.0) as u32;
    let alpha = |image: &RgbaImage, x, y| image.get_pixel(x, y).0[3];
    assert_eq!(at(&draw(Shape::Candles), 25, middle), theme::pixel(RISE));
    let hollow = draw(Shape::Hollow);
    assert_eq!(alpha(&hollow, 25, middle), 0, "a rise is hollow");
    assert_eq!(
        at(&hollow, 75, middle),
        theme::pixel(FALL),
        "a fall is filled"
    );
    // Bars: the line from low to high, and nothing where a body would be.
    let ohlc = draw(Shape::Bars);
    assert_eq!(at(&ohlc, 25, middle), theme::pixel(RISE));
    assert_eq!(alpha(&ohlc, 20, middle), 0);
    // Under the line, an area only has its faint fill.
    let under = (prices_height(100) * 0.9) as u32;
    assert_eq!(alpha(&draw(Shape::Line), 50, under), 0);
    assert!((1..100).contains(&alpha(&draw(Shape::Area), 50, under)));
    for shape in Shape::ALL {
        assert_eq!(Shape::named(shape.name()), Some(shape));
    }
    assert_eq!(Shape::Area.next(), Shape::Candles);
}

#[test]
fn an_oscillator_goes_under_the_prices_and_a_profile_along_their_right() {
    let bars = [bar(10.0, 20.0), bar(20.0, 10.0)];
    let profile = Profile {
        low: 10.0,
        high: 20.0,
        rows: vec![1.0, 4.0],
        control: 1,
        area: (1, 1),
    };
    let lines = [(vec![50.0, 50.0], Color::Cyan)];
    let plot = Plot {
        bars: &bars,
        shape: Shape::Line,
        lines: &[],
        panel: Some(Panel {
            lines: &lines,
            bars: &[],
            guides: &[],
            range: (0.0, 100.0),
        }),
        profile: Some(&profile),
        cursor: None,
        marks: &[],
        levels: &[],
        segments: &[],
        room: 0,
        axis: Axis::new((10.0, 20.0), false),
    };
    let image = render(&plot, 100, 100).unwrap();
    let (prices, under) = heights(100, true);
    assert!(prices < prices_height(100) && under > 0.0);
    // Its line, halfway down the panel, a quarter across.
    assert_eq!(
        at(&image, 25, (prices + under / 2.0) as u32),
        theme::pixel(Color::Cyan)
    );
    // The most traded row, at the top, reaches a quarter of the way in from the right.
    let row = (prices / 4.0) as u32;
    assert!(image.get_pixel(90, row).0[3] > 0 && image.get_pixel(60, row).0[3] == 0);
}
