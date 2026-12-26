//! The trade surface: what traded at each price, sold and bought, bar by bar (its footprint),
//! beside how much at each price in all (its volume profile), over how much more was bought than
//! sold since its first second (its cumulative delta). The Tape pane's fourth kind, on the same
//! feed, and full at once with what traded before it.

use std::collections::VecDeque;
use std::sync::Arc;

use quantika_core::time::SECOND;
use quantika_data::yahoo::format_price;
use quantika_run::tape::clock;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use super::feed::{Heard, SECONDS, Traded};
use super::hint;
use super::pictures::{Lines, Pictures};
use crate::chart::{Fill, Series};
use crate::heat::{Grid, Scale};
use crate::theme::{self, FALL, MUTED, RISE};

/// How long a bar may last, in seconds: the shortest that lets them all fit.
const STEPS: [i64; 8] = [1, 5, 10, 15, 30, 60, 120, 300];
/// The columns the profile takes, with the space before it.
const PROFILE: u16 = 14;
/// The fewest columns a cell takes: room for `1.5×0.25`.
const CELL: u16 = 10;

/// What traded, by bar and price.
#[derive(Debug, PartialEq)]
struct Footprint {
    /// Its first second, and how many each bar lasts.
    from: i64,
    step: i64,
    columns: usize,
    /// How much of the price a row spans, and the row of the highest, counted in those from 0:
    /// the first row is the highest.
    size: f64,
    top: i64,
    rows: usize,
    /// Bought and sold in each cell, column by column.
    cells: Vec<(f64, f64)>,
    /// The cell of the last trade.
    last: (usize, usize),
    /// The seconds in which something traded, and how much more was bought than sold then.
    deltas: Vec<(i64, f64)>,
}

impl Footprint {
    /// What traded up to the second `to`, in its last [`SECONDS`], as `fit` columns and rows, or
    /// about as many: the shortest bars and the narrowest rows that fit, and rows no narrower than
    /// the prices traded are apart. `last` is the last trade's price.
    fn of(
        traded: &VecDeque<Arc<Traded>>,
        to: i64,
        fit: (usize, usize),
        last: Option<f64>,
    ) -> Option<Footprint> {
        let from = traded.front()?.at.max(to - SECONDS + 1);
        let first = traded.partition_point(|traded| traded.at < from);
        let shown: Vec<&Traded> = (traded.range(first..))
            .take_while(|traded| traded.at <= to)
            .map(|traded| &**traded)
            .collect();
        let mut prices: Vec<f64> = (shown.iter())
            .flat_map(|traded| traded.prices.iter().map(|(price, ..)| *price))
            .collect();
        prices.sort_by(f64::total_cmp);
        prices.dedup();
        let (&low, &high) = (prices.first()?, prices.last()?);
        let span = to - from + 1;
        let step = (STEPS.into_iter())
            .find(|&step| ((span + step - 1) / step) as usize <= fit.0.max(1))
            .unwrap_or(STEPS[STEPS.len() - 1]);
        let apart =
            (prices.windows(2)).fold(f64::INFINITY, |least, two| least.min(two[1] - two[0]));
        let size = nice((high - low) / fit.1.max(1) as f64).max(apart.min(high - low));
        let size = if size > 0.0 { size } else { 1.0 };
        let row_of = |price: f64| (price / size + 1e-9).floor() as i64;
        let (top, bottom) = (row_of(high), row_of(low));
        let (columns, rows) = (
            ((span + step - 1) / step) as usize,
            (top - bottom + 1) as usize,
        );
        let mut cells = vec![(0.0, 0.0); columns * rows];
        let mut deltas = Vec::new();
        for second in &shown {
            let column = ((second.at - from) / step) as usize;
            let mut delta = 0.0;
            for &(price, bought, sold) in &second.prices {
                let cell = &mut cells[column * rows + (top - row_of(price)) as usize];
                (cell.0, cell.1) = (cell.0 + bought, cell.1 + sold);
                delta += bought - sold;
            }
            deltas.push((second.at, delta));
        }
        let last_row = last.map_or(0, |price| (top - row_of(price)).clamp(0, rows as i64 - 1));
        Some(Footprint {
            from,
            step,
            columns,
            size,
            top,
            rows,
            cells,
            last: (columns - 1, last_row as usize),
            deltas,
        })
    }

    fn cell(&self, (column, row): (usize, usize)) -> (f64, f64) {
        self.cells[column * self.rows + row]
    }

    /// Bought and sold at each row's prices, in all its bars.
    fn profile(&self) -> Vec<(f64, f64)> {
        (0..self.rows)
            .map(|row| {
                (0..self.columns).fold((0.0, 0.0), |(bought, sold), column| {
                    let (more, less) = self.cell((column, row));
                    (bought + more, sold + less)
                })
            })
            .collect()
    }
}

/// The least of 1, 2, 2.5 and 5 times a power of ten that's at least `at_least`.
fn nice(at_least: f64) -> f64 {
    if at_least.is_nan() || at_least <= 0.0 {
        return 0.0;
    }
    let power = 10f64.powf(at_least.log10().floor());
    ([1.0, 2.0, 2.5, 5.0, 10.0].into_iter())
        .map(|times| times * power)
        .find(|step| *step >= at_least * (1.0 - 1e-9))
        .unwrap_or(10.0 * power)
}

/// A size in a few characters: `0.25`, `3.5`, `120`, `4.5k`, `12k`, `1.2M`.
fn compact(size: f64) -> String {
    let size = size.abs();
    match size {
        _ if size >= 1e6 => format!("{:.1}M", size / 1e6),
        _ if size >= 1e4 => format!("{:.0}k", size / 1e3),
        _ if size >= 1e3 => format!("{:.1}k", size / 1e3),
        _ if size >= 100.0 => format!("{size:.0}"),
        _ if size >= 10.0 || size == 0.0 => format!("{size:.0}"),
        _ if size >= 1.0 => format!("{size:.1}"),
        _ if size >= 0.1 => format!("{size:.2}"),
        _ => format!("{size:.3}"),
    }
}

/// The decimals that write `size` whole.
fn decimals(size: f64) -> usize {
    (0..8)
        .find(|&places| {
            let scaled = size * 10f64.powi(places as i32);
            (scaled - scaled.round()).abs() < 1e-6
        })
        .unwrap_or(8)
}

/// The time of day of the second `at`, UTC: `14:30:05`.
fn time(at: i64) -> String {
    clock(at * SECOND)[..8].to_owned()
}

/// What `heard` says traded up to the second `to`: its footprint, the profile beside it, and the
/// cumulative delta under them.
pub fn draw(frame: &mut Frame, area: Rect, heard: &Heard, to: i64, pictures: &mut Pictures) {
    let muted = Style::new().fg(MUTED);
    let below = (area.height / 4).clamp(4, 10);
    let [caption, map, delta] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(below),
    ])
    .areas(area);
    let last = heard.trades.front().map(|trade| trade.price);
    // About as wide as the prices down its left will be.
    let names = (format_price(last.unwrap_or(0.0), heard.decimals.0).len() + 2) as u16;
    let fit = (
        usize::from(map.width.saturating_sub(names + PROFILE) / CELL),
        usize::from(map.height.saturating_sub(1)),
    );
    let Some(footprint) = Footprint::of(&heard.traded, to, fit, last) else {
        return hint(
            frame,
            area,
            "It fills as trades come, and at once with what traded lately on Binance, \
             Hyperliquid and Deribit.",
        );
    };
    let Footprint {
        from, step, size, ..
    } = footprint;
    let places = decimals(size);
    let price = |row: usize| format_price((footprint.top - row as i64) as f64 * size, places);
    let lasting = match step {
        60.. => format!("{} min", step / 60),
        _ => format!("{step} s"),
    };
    let text = format!(
        "traded since {}: bars of {lasting}, rows of {}",
        time(from),
        format_price(size, places)
    );
    frame.render_widget(Paragraph::new(text).style(muted), caption);

    // The footprint: sold × bought in each cell, its color how much more was bought.
    let across: Vec<String> = (0..footprint.columns)
        .map(|column| time(from + column as i64 * step))
        .collect();
    let down: Vec<String> = (0..footprint.rows).map(price).collect();
    let most = (footprint.cells.iter()).fold(0.0, |most: f64, (bought, sold)| {
        most.max((bought - sold).abs())
    });
    let scale = Scale::Around(most);
    let cell = |at: (usize, usize)| match footprint.cell(at) {
        (bought, sold) if bought + sold > 0.0 => (
            format!("{}×{}", compact(sold), compact(bought)),
            scale.style(bought - sold),
        ),
        _ => (String::new(), Style::new()),
    };
    let widest = (footprint.cells.iter())
        .map(|&(bought, sold)| compact(sold).len() + compact(bought).len() + 1)
        .max()
        .unwrap_or(0) as u16;
    let names = (down.iter().map(String::len).max().unwrap_or(0) + 1) as u16;
    let grid = Grid {
        across: &across,
        down: &down,
        at: footprint.last,
        focused: false,
        names,
        least: (widest + 1).max(4),
        cell: &cell,
    };
    let room = Rect {
        width: map.width.saturating_sub(PROFILE),
        ..map
    };
    if let Some(placed) = grid.place(room) {
        grid.draw(frame, placed);
        profile(frame, &footprint, &placed);
    }

    // How much more was bought than sold, from the first second on.
    let mut sum = 0.0;
    let points: Vec<(f64, f64)> = (footprint.deltas.iter())
        .map(|&(at, delta)| {
            sum += delta;
            ((at * SECOND) as f64, sum)
        })
        .collect();
    let color = if sum >= 0.0 { RISE } else { FALL };
    let sign = if sum >= 0.0 { "+" } else { "-" };
    let title = Line::from(vec![
        Span::styled("cumulative delta ", muted),
        Span::styled(
            format!("{sign}{}", compact(sum)),
            Style::new().fg(color).add_modifier(Modifier::BOLD),
        ),
        Span::styled("  bought less sold since the first second", muted),
    ]);
    let label = |value: f64| match value < 0.0 {
        true => format!("-{}", compact(value)),
        false => compact(value),
    };
    let along = |ts: f64| time(ts as i64 / SECOND);
    let lines = Lines {
        title: Some(title),
        series: vec![Series {
            points,
            color: theme::accent(),
            fill: Fill::Under,
        }],
        marks: Vec::new(),
        label: &label,
        along: Some(&along),
        slot: 0,
        key: format!("delta {from} {to}"),
    };
    pictures.lines(frame, delta, lines);
}

/// Beside the footprint's rows, a bar of how much traded at each in all: bought green from the
/// left, then sold red.
fn profile(frame: &mut Frame, footprint: &Footprint, placed: &crate::heat::Placed) {
    let profile = footprint.profile();
    let most = (profile.iter()).fold(0.0, |most: f64, (bought, sold)| most.max(bought + sold));
    let width = f64::from(PROFILE - 2);
    let x = placed.area.right() + 1;
    for (shown, row) in placed.rows().enumerate() {
        let (bought, sold) = profile[row];
        if most <= 0.0 || bought + sold <= 0.0 {
            continue;
        }
        let long = ((bought + sold) / most * width).round().max(1.0);
        let green = (bought / (bought + sold) * long).round() as usize;
        let red = long as usize - green;
        let line = Line::from(vec![
            Span::styled("▆".repeat(green), Style::new().fg(RISE)),
            Span::styled("▆".repeat(red), Style::new().fg(FALL)),
        ]);
        let y = placed.area.y + shown as u16 * placed.size.1 + (placed.size.1 - 1) / 2;
        frame.render_widget(Paragraph::new(line), Rect::new(x, y, PROFILE - 1, 1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn traded(at: i64, prices: &[(f64, f64, f64)]) -> Arc<Traded> {
        Arc::new(Traded {
            at,
            prices: prices.to_vec(),
        })
    }

    #[test]
    fn what_traded_lands_in_its_bar_and_its_row() {
        let traded: VecDeque<_> = [
            traded(100, &[(10.0, 1.0, 0.0), (10.5, 0.0, 2.0)]),
            traded(105, &[(11.0, 3.0, 1.0)]),
            traded(118, &[(10.0, 0.0, 4.0)]),
        ]
        .into();
        // 20 seconds into 4 columns: bars of 5 seconds. A dollar into 3 rows: rows of half a
        // dollar, the prices' own steps.
        let footprint = Footprint::of(&traded, 119, (4, 3), Some(10.0)).unwrap();
        assert_eq!(
            (footprint.from, footprint.step, footprint.columns),
            (100, 5, 4)
        );
        assert_eq!((footprint.size, footprint.rows), (0.5, 3));
        assert_eq!(footprint.cell((0, 2)), (1.0, 0.0), "10 is the lowest row");
        assert_eq!(footprint.cell((0, 1)), (0.0, 2.0));
        assert_eq!(footprint.cell((1, 0)), (3.0, 1.0), "11 the highest");
        assert_eq!(footprint.cell((3, 2)), (0.0, 4.0));
        assert_eq!(footprint.last, (3, 2));
        assert_eq!(footprint.profile(), [(3.0, 1.0), (0.0, 2.0), (1.0, 4.0)]);
        assert_eq!(footprint.deltas, [(100, -1.0), (105, 2.0), (118, -4.0)]);
        // Narrower: longer bars and wider rows.
        let narrow = Footprint::of(&traded, 119, (1, 1), None).unwrap();
        assert_eq!((narrow.step, narrow.columns, narrow.size), (30, 1, 1.0));
        assert_eq!(
            narrow.profile().iter().map(|(b, s)| b + s).sum::<f64>(),
            11.0
        );
        // Only the last quarter of an hour.
        let late = Footprint::of(&traded, 1004, (100, 10), None).unwrap();
        assert_eq!((late.from, late.deltas.len()), (105, 2));
        assert_eq!(Footprint::of(&VecDeque::new(), 5, (4, 4), None), None);
    }

    #[test]
    fn steps_and_sizes_read_short() {
        assert_eq!(
            [0.03, 0.25, 0.3, 3.0, 7.0, 11.0].map(nice),
            [0.05, 0.25, 0.5, 5.0, 10.0, 20.0]
        );
        assert_eq!(nice(0.0), 0.0);
        assert_eq!(
            [0.0042, 0.25, 3.46, 35.0, 1234.0, 45_600.0, 1_230_000.0].map(compact),
            ["0.004", "0.25", "3.5", "35", "1.2k", "46k", "1.2M"]
        );
        assert_eq!([2.5, 0.05, 10.0].map(decimals), [1, 2, 0]);
    }
}
