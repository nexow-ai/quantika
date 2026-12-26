//! Charts in pixels, drawn with tiny-skia for `media` to show: prices as candles, bars or a line,
//! on a linear or a log scale, with the volume under them, the last price dashed across and a cursor's line; and lines over
//! time, like a run's equity, with its fills marked. Transparent behind, so the theme shows
//! through. The labels around them are the caller's, as terminal text.

use image::RgbaImage;
use quantika_core::{Bar, Price};
use ratatui::style::Color;
use resvg::tiny_skia::{
    FillRule, Paint, PathBuilder, Pixmap, Rect as Area, Stroke, StrokeDash, Transform,
};

use crate::theme::{self, FALL, MUTED, RISE};

/// An indicator's line over the prices: yellow, apart from the candles' green and red.
pub const OVERLAY: Color = Color::Yellow;

/// The share of the height the volume takes, at the bottom.
const VOLUME: f32 = 0.18;

/// How a chart draws its bars.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Shape {
    #[default]
    Candles,
    /// Candles hollow where they rose, green or red by the close before.
    Hollow,
    /// Candles of [`heikin_ashi`] bars, the trend smoothed.
    HeikinAshi,
    /// A line from the low to the high, the open a tick on its left and the close on its right.
    Bars,
    /// The closes.
    Line,
    /// The closes with the area under them, faint.
    Area,
}

impl Shape {
    const ALL: [Shape; 6] = [
        Shape::Candles,
        Shape::Hollow,
        Shape::HeikinAshi,
        Shape::Bars,
        Shape::Line,
        Shape::Area,
    ];

    /// As a layout saves it.
    pub fn name(self) -> &'static str {
        match self {
            Shape::Candles => "candles",
            Shape::Hollow => "hollow",
            Shape::HeikinAshi => "heikin-ashi",
            Shape::Bars => "bars",
            Shape::Line => "line",
            Shape::Area => "area",
        }
    }

    /// As a chart's heading says it.
    pub fn title(self) -> &'static str {
        match self {
            Shape::Hollow => "hollow candles",
            Shape::HeikinAshi => "Heikin-Ashi",
            shape => shape.name(),
        }
    }

    pub fn named(name: &str) -> Option<Shape> {
        Shape::ALL.into_iter().find(|shape| shape.name() == name)
    }

    /// The one after it, and after the last, the first.
    pub fn next(self) -> Shape {
        let at = Shape::ALL
            .iter()
            .position(|&shape| shape == self)
            .unwrap_or(0);
        Shape::ALL[(at + 1) % Shape::ALL.len()]
    }
}

/// Where prices are up a chart: from `low` at the bottom of its prices to `high` at the top,
/// evenly, or on a log scale by how many times one is another. The picture, the prices beside it,
/// and the crosshair all go by it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Axis {
    pub low: f64,
    pub high: f64,
    log: bool,
}

impl Axis {
    /// On a log scale if `log`, and every price is over zero.
    pub fn new((low, high): (f64, f64), log: bool) -> Axis {
        let log = log && low > 0.0;
        Axis { low, high, log }
    }

    fn scaled(&self, price: f64) -> f64 {
        if self.log { price.ln() } else { price }
    }

    /// How far down the prices `price` is: 0 at the top, 1 at the bottom.
    pub fn down(&self, price: f64) -> f64 {
        let (low, high) = (self.scaled(self.low), self.scaled(self.high));
        (high - self.scaled(price)) / (high - low)
    }

    /// The price `down` of the way down.
    pub fn price(&self, down: f64) -> f64 {
        let (low, high) = (self.scaled(self.low), self.scaled(self.high));
        let scaled = high - down * (high - low);
        if self.log { scaled.exp() } else { scaled }
    }
}

/// `bars` as Heikin-Ashi's: each closes at its bar's average price and opens halfway through the
/// one before, so a trend shows in a run of one color.
pub fn heikin_ashi(bars: &[Bar]) -> Vec<Bar> {
    let mut was: Option<(f64, f64)> = None;
    (bars.iter())
        .map(|bar| {
            let [open, high, low, close] =
                [bar.open, bar.high, bar.low, bar.close].map(Price::to_f64);
            let close = (open + high + low + close) / 4.0;
            let open = was.map_or((open + bar.close.to_f64()) / 2.0, |(o, c)| (o + c) / 2.0);
            was = Some((open, close));
            Bar {
                open: Price::from_f64(open),
                high: Price::from_f64(high.max(open).max(close)),
                low: Price::from_f64(low.min(open).min(close)),
                close: Price::from_f64(close),
                ..*bar
            }
        })
        .collect()
}

/// What a chart shows: its bars, in a [`Shape`], an indicator's line over them, a value a bar or
/// none, the bar the cursor is on, if any, its prices' [`Axis`], the fills to mark, each at its
/// bar's index, and how many bars it has room for: with fewer, the rest of it, on the right, is
/// empty.
pub struct Plot<'a> {
    pub bars: &'a [Bar],
    pub shape: Shape,
    pub overlay: &'a [f64],
    pub cursor: Option<usize>,
    pub axis: Axis,
    pub marks: &'a [Mark],
    /// Prices with a dashed line all across, each in its color.
    pub levels: &'a [(f64, Color)],
    pub room: usize,
}

/// The prices `bars` span, low and high, with a little room over and under them.
pub fn range(bars: &[Bar]) -> (f64, f64) {
    let lows = bars.iter().map(|bar| bar.low.to_f64());
    let highs = bars.iter().map(|bar| bar.high.to_f64());
    let (low, high) = (
        lows.fold(f64::INFINITY, f64::min),
        highs.fold(f64::NEG_INFINITY, f64::max),
    );
    padded(low, high)
}

/// `range`, or as much more as shows those of `levels` that are no further from it than half of
/// what it spans.
pub fn reach((low, high): (f64, f64), levels: &[(f64, Color)]) -> (f64, f64) {
    let far = (high - low) / 2.0;
    let near = |price: &f64| (low - far..=high + far).contains(price);
    let prices = || levels.iter().map(|(price, _)| *price).filter(near);
    let (least, most) = (prices().fold(low, f64::min), prices().fold(high, f64::max));
    let room = (most - least) * 0.03;
    (
        if least < low { least - room } else { low },
        if most > high { most + room } else { high },
    )
}

/// `low` to `high`, with a little room over and under.
fn padded(low: f64, high: f64) -> (f64, f64) {
    if !low.is_finite() || !high.is_finite() {
        return (0.0, 1.0);
    }
    let room = ((high - low) * 0.05).max(high.abs() * 1e-4).max(1e-9);
    (low - room, high + room)
}

/// A line through `points`, x then y.
pub struct Series {
    pub points: Vec<(f64, f64)>,
    pub color: Color,
    pub fill: Fill,
}

/// What of a [`Series`] is filled, faintly.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fill {
    None,
    /// The area between it and zero, or the bottom when zero is off the chart.
    Under,
    /// The shape its points go around, with no line.
    Shape,
}

/// A fill, at `x` and its price `y`: ▲ under a buy, ▼ over a sell.
pub struct Mark {
    pub x: f64,
    pub y: f64,
    pub buy: bool,
}

/// The x that `series` span, and the y, with a little room over and under.
pub fn bounds(series: &[Series]) -> ((f64, f64), (f64, f64)) {
    let points = || series.iter().flat_map(|series| series.points.iter());
    let low = |values: &mut dyn Iterator<Item = f64>| values.fold(f64::INFINITY, f64::min);
    let high = |values: &mut dyn Iterator<Item = f64>| values.fold(f64::NEG_INFINITY, f64::max);
    let (x0, x1) = (
        low(&mut points().map(|p| p.0)),
        high(&mut points().map(|p| p.0)),
    );
    let x = match (x0.is_finite(), x1 > x0) {
        (false, _) => (0.0, 1.0),
        (true, true) => (x0, x1),
        (true, false) => (x0, x0 + 1.0),
    };
    (
        x,
        padded(
            low(&mut points().map(|p| p.1)),
            high(&mut points().map(|p| p.1)),
        ),
    )
}

/// `series` and `marks` drawn `width` by `height` pixels over `bounds`, x then y.
pub fn lines(
    series: &[Series],
    marks: &[Mark],
    ((x0, x1), (low, high)): ((f64, f64), (f64, f64)),
    width: u32,
    height: u32,
) -> Option<RgbaImage> {
    let mut pixmap = Pixmap::new(width.max(1), height.max(1))?;
    let (w, h) = (width as f32, height as f32);
    let x = |x: f64| ((x - x0) / (x1 - x0)) as f32 * w;
    let y = |y: f64| ((high - y) / (high - low)) as f32 * h;
    let base = if (low..=high).contains(&0.0) {
        y(0.0)
    } else {
        h
    };
    for line in series {
        let mut path = PathBuilder::new();
        for (index, &(px, py)) in line.points.iter().enumerate() {
            match index {
                0 => path.move_to(x(px), y(py)),
                _ => path.line_to(x(px), y(py)),
            }
        }
        if line.fill != Fill::Shape
            && let Some(stroked) = path.clone().finish()
        {
            let stroke = Stroke {
                width: 1.5,
                ..Stroke::default()
            };
            let paint = solid(line.color, 255);
            pixmap.stroke_path(&stroked, &paint, &stroke, Transform::identity(), None);
        }
        if let (Some(first), Some(last)) = (line.points.first(), line.points.last())
            && line.fill != Fill::None
        {
            if line.fill == Fill::Under {
                path.line_to(x(last.0), base);
                path.line_to(x(first.0), base);
            }
            path.close();
            if let Some(area) = path.finish() {
                let paint = solid(line.color, 40);
                pixmap.fill_path(
                    &area,
                    &paint,
                    FillRule::Winding,
                    Transform::identity(),
                    None,
                );
            }
        }
    }
    let size = (w / 120.0).clamp(6.0, 10.0);
    for mark in marks {
        let color = if mark.buy { RISE } else { FALL };
        triangle(&mut pixmap, (x(mark.x), y(mark.y)), size, mark.buy, color);
    }
    RgbaImage::from_raw(pixmap.width(), pixmap.height(), pixmap.take_demultiplied())
}

/// How many of `height`'s pixels, from the top, the prices take: the volume is under them.
pub fn prices_height(height: u32) -> f32 {
    height as f32 * (1.0 - VOLUME)
}

/// `plot` drawn `width` by `height` pixels.
pub fn render(plot: &Plot, width: u32, height: u32) -> Option<RgbaImage> {
    let mut pixmap = Pixmap::new(width.max(1), height.max(1))?;
    let bars = plot.bars;
    if let (Some(first), Some(last)) = (bars.first(), bars.last()) {
        let (w, h) = (width as f32, height as f32);
        let prices = prices_height(height);
        let step = w / bars.len().max(plot.room) as f32;
        let x = |index: usize| (index as f32 + 0.5) * step;
        let y = |price: f64| plot.axis.down(price) as f32 * prices;
        let color = |bar: &Bar| if bar.close >= bar.open { RISE } else { FALL };
        let body = (step * 0.7).max(1.0);

        let most = (bars.iter())
            .map(|bar| bar.volume.to_f64())
            .fold(0.0, f64::max);
        if most > 0.0 {
            let room = (h - prices) * 0.9;
            for (index, bar) in bars.iter().enumerate() {
                let tall = (bar.volume.to_f64() / most) as f32 * room;
                fill(
                    &mut pixmap,
                    x(index) - body / 2.0,
                    h - tall,
                    body,
                    tall,
                    color(bar),
                    90,
                );
            }
        }

        let wick = (step * 0.12).clamp(1.0, 2.0);
        match plot.shape {
            Shape::Candles | Shape::HeikinAshi | Shape::Hollow => {
                let hollow = plot.shape == Shape::Hollow;
                for (index, bar) in bars.iter().enumerate() {
                    let (open, close) = (y(bar.open.to_f64()), y(bar.close.to_f64()));
                    let (top, bottom) = (y(bar.high.to_f64()), y(bar.low.to_f64()));
                    // Hollow ones are green or red by the close before.
                    let before = index.checked_sub(1).map_or(bar.open, |at| bars[at].close);
                    let paint = match hollow {
                        true if bar.close >= before => RISE,
                        true => FALL,
                        false => color(bar),
                    };
                    let (from, to) = (open.min(close), open.max(close));
                    let left = x(index) - wick / 2.0;
                    // The wick over the body and under it, not through it.
                    fill(&mut pixmap, left, top, wick, from - top, paint, 255);
                    fill(&mut pixmap, left, to, wick, bottom - to, paint, 255);
                    let corner = (x(index) - body / 2.0, from);
                    if hollow && bar.close > bar.open && body > 2.0 {
                        outline(&mut pixmap, corner, (body, to - from), paint);
                    } else {
                        fill(&mut pixmap, corner.0, from, body, to - from, paint, 255);
                    }
                }
            }
            Shape::Bars => {
                for (index, bar) in bars.iter().enumerate() {
                    let (top, bottom) = (y(bar.high.to_f64()), y(bar.low.to_f64()));
                    let (left, paint) = (x(index) - wick / 2.0, color(bar));
                    fill(&mut pixmap, left, top, wick, bottom - top, paint, 255);
                    let tick = (body / 2.0).max(1.0);
                    let (open, close) = (y(bar.open.to_f64()), y(bar.close.to_f64()));
                    fill(&mut pixmap, left - tick, open, tick, wick, paint, 255);
                    fill(&mut pixmap, left + wick, close, tick, wick, paint, 255);
                }
            }
            Shape::Line | Shape::Area => {
                let mut path = PathBuilder::new();
                for (index, bar) in bars.iter().enumerate() {
                    let point = (x(index), y(bar.close.to_f64()));
                    match index {
                        0 => path.move_to(point.0, point.1),
                        _ => path.line_to(point.0, point.1),
                    }
                }
                let paint = if last.close >= first.open { RISE } else { FALL };
                if let Some(line) = path.clone().finish() {
                    let stroke = Stroke {
                        width: 1.5,
                        ..Stroke::default()
                    };
                    pixmap.stroke_path(
                        &line,
                        &solid(paint, 255),
                        &stroke,
                        Transform::identity(),
                        None,
                    );
                }
                if plot.shape == Shape::Area {
                    path.line_to(x(bars.len() - 1), prices);
                    path.line_to(x(0), prices);
                    path.close();
                    if let Some(area) = path.finish() {
                        let fill = solid(paint, 40);
                        let (rule, at) = (FillRule::Winding, Transform::identity());
                        pixmap.fill_path(&area, &fill, rule, at, None);
                    }
                }
            }
        }

        let mut path = PathBuilder::new();
        for (index, &value) in plot.overlay.iter().enumerate() {
            match index {
                0 => path.move_to(x(index), y(value)),
                _ => path.line_to(x(index), y(value)),
            }
        }
        if let Some(overlay) = path.finish() {
            let stroke = Stroke {
                width: 1.5,
                ..Stroke::default()
            };
            let paint = solid(OVERLAY, 255);
            pixmap.stroke_path(&overlay, &paint, &stroke, Transform::identity(), None);
        }

        // White, as the candles are already green and red: which it is, its direction says.
        let size = step.clamp(8.0, 14.0);
        for mark in plot.marks.iter().filter(|mark| mark.x < bars.len() as f64) {
            let at = (x(mark.x as usize), y(mark.y));
            triangle(&mut pixmap, at, size, mark.buy, Color::White);
        }

        for &(price, color) in plot.levels {
            let at = y(price);
            if (0.0..=prices).contains(&at) {
                line(&mut pixmap, (0.0, at), (w, at), color, 220, true);
            }
        }
        let last_y = y(last.close.to_f64());
        line(&mut pixmap, (0.0, last_y), (w, last_y), MUTED, 170, true);
        if let Some(cursor) = plot.cursor.filter(|&cursor| cursor < bars.len()) {
            line(
                &mut pixmap,
                (x(cursor), 0.0),
                (x(cursor), h),
                MUTED,
                200,
                false,
            );
        }
    }
    RgbaImage::from_raw(pixmap.width(), pixmap.height(), pixmap.take_demultiplied())
}

/// A rectangle's edge, a pixel wide, from its top-left `corner` and its `size`.
fn outline(pixmap: &mut Pixmap, corner: (f32, f32), size: (f32, f32), color: Color) {
    let (x, y) = (corner.0 + 0.5, corner.1 + 0.5);
    if let Some(edge) = Area::from_xywh(x, y, size.0 - 1.0, (size.1 - 1.0).max(1.0)) {
        let path = PathBuilder::from_rect(edge);
        let stroke = Stroke::default();
        pixmap.stroke_path(
            &path,
            &solid(color, 255),
            &stroke,
            Transform::identity(),
            None,
        );
    }
}

/// A fill's ▲, under its price if it's a buy, else its ▼, over it.
fn triangle(pixmap: &mut Pixmap, tip: (f32, f32), size: f32, up: bool, color: Color) {
    let base = if up { tip.1 + size } else { tip.1 - size };
    let mut path = PathBuilder::new();
    path.move_to(tip.0, tip.1);
    path.line_to(tip.0 - size / 2.0, base);
    path.line_to(tip.0 + size / 2.0, base);
    path.close();
    if let Some(path) = path.finish() {
        pixmap.fill_path(
            &path,
            &solid(color, 255),
            FillRule::Winding,
            Transform::identity(),
            None,
        );
    }
}

fn solid(color: Color, alpha: u8) -> Paint<'static> {
    let [r, g, b] = theme::pixel(color);
    let mut paint = Paint::default();
    paint.set_color_rgba8(r, g, b, alpha);
    paint.anti_alias = true;
    paint
}

/// A rectangle, at least a pixel each way, so the flattest candle still shows.
fn fill(pixmap: &mut Pixmap, x: f32, y: f32, width: f32, height: f32, color: Color, alpha: u8) {
    if let Some(area) = Area::from_xywh(x, y, width.max(1.0), height.max(1.0)) {
        pixmap.fill_rect(area, &solid(color, alpha), Transform::identity(), None);
    }
}

fn line(
    pixmap: &mut Pixmap,
    from: (f32, f32),
    to: (f32, f32),
    color: Color,
    alpha: u8,
    dashed: bool,
) {
    let mut path = PathBuilder::new();
    path.move_to(from.0, from.1);
    path.line_to(to.0, to.1);
    let Some(path) = path.finish() else {
        return;
    };
    let stroke = Stroke {
        width: 1.0,
        dash: dashed
            .then(|| StrokeDash::new(vec![4.0, 4.0], 0.0))
            .flatten(),
        ..Stroke::default()
    };
    pixmap.stroke_path(
        &path,
        &solid(color, alpha),
        &stroke,
        Transform::identity(),
        None,
    );
}

#[cfg(test)]
#[path = "../tests/unit/chart.rs"]
mod tests;
