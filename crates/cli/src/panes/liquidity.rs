//! The order surface: where a symbol's book rested, second by second, as a heat map of its sizes
//! by price and time with the middle over it, or in 3D. It's the Tape pane's third kind, on the
//! same feed, and starts with it: no source gives a book's past.

use std::collections::VecDeque;
use std::sync::Arc;

use image::{Rgba, RgbaImage};
use quantika_core::time::SECOND;
use quantika_data::yahoo::format_price;
use quantika_run::tape::clock;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::widgets::Paragraph;

use super::feed::{Heard, SECONDS, Second};
use super::hint;
use super::pictures::Pictures;
use super::surface::{self, Shape};
use crate::heat::Scale;
use crate::surface::{Angle, Mesh};
use crate::theme::{self, FALL, MUTED, NOTE, RISE};

/// The columns and rows of the surface in 3D: a mesh of more is all lines, and slow to turn.
const MESH: (usize, usize) = (90, 40);
/// How far from the middle's path it shows, at least: 10 basis points, where what rests near the
/// price is. The levels past it show in the Order Book.
const NEAR: f64 = 0.001;
/// The share of the sizes its colors spread over, the rest the brightest: else a wall of orders
/// would leave all else dark.
const BRIGHTEST: f64 = 0.95;

/// What a map shows: its first second and its last, and its prices: [`NEAR`] either side of the
/// middles of those seconds' books, and their best bids and asks wherever they were.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Bounds {
    from: i64,
    to: i64,
    low: f64,
    high: f64,
}

impl Bounds {
    /// The seconds up to `to`, the last [`SECONDS`] of them since the first heard.
    fn of(seconds: &VecDeque<Arc<Second>>, to: i64) -> Option<Bounds> {
        let from = seconds.front()?.at.max(to - SECONDS + 1);
        let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
        let first = seconds.partition_point(|second| second.at <= from);
        let shown = seconds.range(first.saturating_sub(1)..);
        for second in shown.take_while(|second| second.at <= to) {
            // The middle of a book with one side is its best.
            let best: Vec<f64> = (second.bids.first().into_iter())
                .chain(second.asks.first())
                .map(|(price, _)| *price)
                .collect();
            let middle = best.iter().sum::<f64>() / best.len() as f64;
            let near = [middle * (1.0 - NEAR), middle * (1.0 + NEAR)];
            for price in best
                .iter()
                .copied()
                .chain(near.into_iter().filter(|_| !best.is_empty()))
            {
                (low, high) = (low.min(price), high.max(price));
            }
        }
        (low < high).then_some(Bounds {
            from,
            to,
            low,
            high,
        })
    }

    fn seconds(self) -> f64 {
        (self.to - self.from + 1) as f64
    }
}

/// The book that rested in the second `at`: that of the last second it changed in.
fn rested(seconds: &VecDeque<Arc<Second>>, at: i64) -> Option<&Second> {
    let after = seconds.partition_point(|second| second.at <= at);
    Some(&seconds[after.checked_sub(1)?])
}

/// Sizes by time and price: `columns` spans of the seconds by `rows` of the prices, the lowest
/// first, the bids' and the asks' apart, column by column; and the middle of each column's book.
struct Map {
    rows: usize,
    bids: Vec<f64>,
    asks: Vec<f64>,
    middles: Vec<Option<f64>>,
}

impl Map {
    fn of(seconds: &VecDeque<Arc<Second>>, bounds: Bounds, columns: usize, rows: usize) -> Map {
        let rows = rows.max(1);
        let mut map = Map {
            rows,
            bids: vec![0.0; columns * rows],
            asks: vec![0.0; columns * rows],
            middles: vec![None; columns],
        };
        for column in 0..columns {
            // The second at its middle.
            let at =
                bounds.from + ((column as f64 + 0.5) / columns as f64 * bounds.seconds()) as i64;
            let Some(second) = rested(seconds, at) else {
                continue;
            };
            for (levels, sizes) in [(&second.bids, &mut map.bids), (&second.asks, &mut map.asks)] {
                for &(price, qty) in levels {
                    let share = (price - bounds.low) / (bounds.high - bounds.low);
                    if (0.0..=1.0).contains(&share) {
                        let row = ((share * rows as f64) as usize).min(rows - 1);
                        sizes[column * rows + row] += qty;
                    }
                }
            }
            map.middles[column] = (second.bids.first())
                .zip(second.asks.first())
                .map(|((bid, _), (ask, _))| (bid + ask) / 2.0);
        }
        map
    }

    /// The size its colors are brightest from.
    fn brightest(&self) -> f64 {
        let mut sizes: Vec<f64> = (self.bids.iter().chain(&self.asks))
            .copied()
            .filter(|size| *size > 0.0)
            .collect();
        if sizes.is_empty() {
            return 0.0;
        }
        let at = ((sizes.len() - 1) as f64 * BRIGHTEST) as usize;
        *sizes.select_nth_unstable_by(at, f64::total_cmp).1
    }

    /// As a picture, a pixel a cell, the highest prices at the top: bids green and asks red,
    /// the brighter the more rests there, and the middle a yellow line over them.
    fn picture(&self, bounds: Bounds) -> RgbaImage {
        let (columns, rows) = (self.middles.len(), self.rows);
        let mut image = RgbaImage::new(columns.max(1) as u32, rows as u32);
        let brightest = self.brightest();
        let [rise, fall] = [RISE, FALL].map(theme::pixel);
        for column in 0..columns {
            for row in 0..rows {
                let at = column * rows + row;
                let (color, size) = match self.bids[at] >= self.asks[at] {
                    true => (rise, self.bids[at]),
                    false => (fall, self.asks[at]),
                };
                if size > 0.0 {
                    // Bright fast: a tenth of the brightest still shows.
                    let alpha = (size / brightest).min(1.0).sqrt();
                    let [r, g, b] = color;
                    let pixel = Rgba([r, g, b, (alpha * 255.0) as u8]);
                    image.put_pixel(column as u32, (rows - 1 - row) as u32, pixel);
                }
            }
            if let Some(middle) = self.middles[column] {
                let [r, g, b] = theme::pixel(NOTE);
                let share = (bounds.high - middle) / (bounds.high - bounds.low);
                let y = (share * rows as f64) as i64;
                for y in (y - 1..=y + 1).filter(|y| (0..rows as i64).contains(y)) {
                    image.put_pixel(column as u32, y as u32, Rgba([r, g, b, 255]));
                }
            }
        }
        image
    }
}

/// The time of day of the second `at`, UTC: `14:30:05`.
fn time(at: i64) -> String {
    clock(at * SECOND)[..8].to_owned()
}

/// The surface of `heard`'s book up to the second `to`: a heat map, with prices down its right
/// and times along its bottom, or a surface seen from `angle`.
pub fn draw(
    frame: &mut Frame,
    area: Rect,
    heard: &Heard,
    to: i64,
    pictures: &mut Pictures,
    angle: Option<Angle>,
) {
    let Some(bounds) = Bounds::of(&heard.seconds, to) else {
        let text = match heard.quote.is_some() && heard.bids.is_empty() {
            true => "Its venue sends no book, only its best bid and ask: there's nothing to map.",
            false => "The surface shows once its venue sends a book.",
        };
        return hint(frame, area, text);
    };
    let muted = Style::new().fg(MUTED);
    let [caption, rest] = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(area);
    let caption_text = format!(
        "liquidity since {}: no source gives past depth",
        time(bounds.from)
    );
    frame.render_widget(Paragraph::new(caption_text).style(muted), caption);
    let (prices, sizes) = heard.decimals;
    let price = |price: f64| format_price(price, prices);
    if let Some(angle) = angle {
        let columns = MESH.0.min(bounds.seconds() as usize);
        let map = Map::of(&heard.seconds, bounds, columns, MESH.1);
        let brightest = map.brightest();
        let height = |at: usize| (map.bids[at] + map.asks[at]).min(brightest);
        let rows = map.rows;
        let mesh = Mesh {
            xs: (0..columns).map(|column| column as f64).collect(),
            ys: (0..rows).map(|row| row as f64).collect(),
            zs: (0..rows)
                .flat_map(|row| (0..columns).map(move |column| column * rows + row))
                .map(height)
                .collect(),
        };
        let (first, last) = (time(bounds.from), time(bounds.to));
        let (low, high) = (price(bounds.low), price(bounds.high));
        let read = |size: f64| format_price(size, sizes);
        let shape = Shape {
            mesh: &mesh,
            x: ["time", &first, &last],
            y: ["price", &low, &high],
            z: "resting",
            read: &read,
            scale: Scale::Between(0.0, brightest),
        };
        let key = format!("3d {} {}", bounds.from, bounds.to);
        return surface::draw(frame, rest, pictures, (0, &key), &shape, angle);
    }
    let [plot, times] = Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(rest);
    let axis = (price(bounds.low).len().max(price(bounds.high).len()) + 1) as u16;
    let map_area = Rect {
        width: plot.width.saturating_sub(axis),
        ..plot
    };
    if map_area.width == 0 || map_area.height == 0 {
        return;
    }
    let seconds = &heard.seconds;
    let key = format!("flat {} {}", bounds.from, bounds.to);
    pictures.picture(frame, map_area, (0, key), |width, height| {
        let map = Map::of(seconds, bounds, width as usize, height as usize);
        Some(map.picture(bounds))
    });
    // Prices down the right, every few rows, each at its row's middle.
    let gap = (plot.height / 4).max(2);
    for row in (0..plot.height).step_by(usize::from(gap)) {
        let share = (f64::from(row) + 0.5) / f64::from(plot.height);
        let text = Paragraph::new(price(bounds.high - share * (bounds.high - bounds.low)));
        let at = Rect::new(map_area.right(), plot.y + row, axis, 1);
        frame.render_widget(text.style(muted).right_aligned(), at);
    }
    // Times along the bottom, three spaces apart.
    let mut column = 0;
    while column + 8 <= map_area.width {
        let share = f64::from(column) / f64::from(map_area.width);
        let at = bounds.from + (share * bounds.seconds()) as i64;
        let text = Paragraph::new(time(at)).style(muted);
        frame.render_widget(text, Rect::new(times.x + column, times.y, 8, 1));
        column += 11;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn second(at: i64, bids: &[(f64, f64)], asks: &[(f64, f64)]) -> Arc<Second> {
        Arc::new(Second {
            at,
            bids: bids.to_vec(),
            asks: asks.to_vec(),
        })
    }

    #[test]
    fn each_second_shows_the_book_of_the_last_it_changed_in() {
        let seconds: VecDeque<_> = [
            second(
                100,
                &[(999.5, 1.0), (999.0, 2.0), (900.0, 7.0)],
                &[(1000.5, 3.0)],
            ),
            second(102, &[(999.0, 5.0)], &[(1001.0, 1.0), (1002.0, 4.0)]),
        ]
        .into();
        // 10 basis points either side of 1000, where both books' middles are.
        let bounds = Bounds::of(&seconds, 103).unwrap();
        assert_eq!((bounds.from, bounds.to), (100, 103));
        let near = |price: f64, at: f64| (price - at).abs() < 1e-9;
        assert!(
            near(bounds.low, 999.0) && near(bounds.high, 1001.0),
            "{bounds:?}"
        );
        // A column a second, and four rows of half a dollar from 999: those past them are left
        // out, not piled at the edges.
        let map = Map::of(&seconds, bounds, 4, 4);
        let column = |sizes: &[f64], at: usize| sizes[at * 4..at * 4 + 4].to_vec();
        assert_eq!(column(&map.bids, 0), [2.0, 1.0, 0.0, 0.0]);
        assert_eq!(column(&map.bids, 1), [2.0, 1.0, 0.0, 0.0], "unchanged");
        assert_eq!(column(&map.asks, 1), [0.0, 0.0, 0.0, 3.0]);
        assert_eq!(column(&map.bids, 2), [5.0, 0.0, 0.0, 0.0]);
        assert_eq!(column(&map.asks, 3), [0.0, 0.0, 0.0, 1.0], "1002 is out");
        assert_eq!(map.middles, [Some(1000.0); 4]);
        // Past a quarter of an hour, only the last 900 seconds, and what rested as they began.
        let bounds = Bounds::of(&seconds, 1101).unwrap();
        assert_eq!(bounds.from, 202);
        assert_eq!(Map::of(&seconds, bounds, 2, 3).bids[..3], [5.0, 0.0, 0.0]);
        // A side alone spans around its best; before the first second, nothing.
        let one: VecDeque<_> = [second(5, &[], &[(2000.0, 1.0)])].into();
        let alone = Bounds::of(&one, 5).unwrap();
        assert!(
            near(alone.low, 1998.0) && near(alone.high, 2002.0),
            "{alone:?}"
        );
        assert!(rested(&seconds, 99).is_none());
        let empty: VecDeque<_> = [second(5, &[], &[])].into();
        assert_eq!(Bounds::of(&empty, 5), None);
        assert_eq!(Bounds::of(&VecDeque::new(), 5), None);
    }

    #[test]
    fn the_brightest_leaves_out_the_biggest_walls() {
        let mut sizes = vec![1.0; 99];
        sizes.push(1000.0);
        let map = Map {
            rows: 1,
            bids: sizes,
            asks: vec![0.0; 100],
            middles: vec![None; 100],
        };
        assert_eq!(map.brightest(), 1.0);
        let picture = map.picture(Bounds {
            from: 0,
            to: 99,
            low: 0.0,
            high: 1.0,
        });
        assert_eq!(picture.dimensions(), (100, 1));
        assert_eq!(picture.get_pixel(0, 0)[3], 255);
    }
}
