//! The order book: a symbol's asks over its bids as they change, beside what traded. It's the
//! Tape pane's other kind, on the same feed.

use quantika_data::yahoo::format_price;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Cell;

use super::feed::Heard;
use super::tape::{split, trades};
use super::{hint, right};
use crate::theme::{FALL, MUTED, RISE};
use crate::ui;

/// How near the middle the sizes weighed against each other rest: 10 basis points.
const NEAR: f64 = 0.001;
/// The columns the trades beside the book take, with their times: as many as the book needs at
/// least, so half a window shows both.
const TRADES: u16 = 33;

/// A level's price, its size, and the sizes up to it from the best.
type Level = (f64, f64, f64);
/// One side's levels, price and size, the best first.
type Side = Vec<(f64, f64)>;

/// The bids and the asks, the best first: the book's, or the quote's alone from a venue that
/// sends no book.
fn levels(heard: &Heard) -> (Side, Side) {
    match heard.quote {
        Some([bid, bid_qty, ask, ask_qty]) if heard.bids.is_empty() && heard.asks.is_empty() => {
            (vec![(bid, bid_qty)], vec![(ask, ask_qty)])
        }
        _ => (heard.bids.clone(), heard.asks.clone()),
    }
}

/// The middle, the spread, and how the sizes near the middle weigh: bought against sold.
pub fn heading(heard: &Heard) -> Vec<Line<'static>> {
    let (bids, asks) = levels(heard);
    let (Some(&(bid, _)), Some(&(ask, _))) = (bids.first(), asks.first()) else {
        return Vec::new();
    };
    let gray = Style::new().fg(MUTED);
    let prices = heard.decimals.0;
    let middle = (bid + ask) / 2.0;
    let spread = ask - bid;
    let mut lines = vec![
        Line::from(vec![
            Span::styled("mid ", gray),
            Span::styled(
                format_price(middle, prices + 1),
                Style::new().add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::styled(
            format!(
                "spread {} ({:.2} bp)",
                format_price(spread, prices),
                spread / middle * 10_000.0
            ),
            gray,
        ),
    ];
    let near = |levels: &[(f64, f64)]| -> f64 {
        (levels.iter())
            .filter(|(price, _)| (price / middle - 1.0).abs() <= NEAR)
            .map(|(_, qty)| qty)
            .sum()
    };
    let (bought, sold) = (near(&bids), near(&asks));
    if bought + sold > 0.0 {
        let mut line = vec![Span::styled("±10 bp  bids ", gray)];
        line.extend(split(bought / (bought + sold)));
        line.push(Span::styled(" asks", gray));
        lines.push(Line::from(line));
    }
    if heard.bids.is_empty() && heard.asks.is_empty() {
        lines.push(Line::styled(
            "only its best bid and ask: no book from its venue",
            gray,
        ));
    }
    lines
}

/// Each of the first `most` levels, with the sizes up to it.
fn summed(levels: &[(f64, f64)], most: usize) -> Vec<Level> {
    let mut total = 0.0;
    (levels.iter().take(most))
        .map(|&(price, qty)| {
            total += qty;
            (price, qty, total)
        })
        .collect()
}

/// The asks over the bids, the best of each next to the other, each with a bar of the sizes up
/// to it; and the trades beside them if it's wide enough.
pub fn draw(frame: &mut Frame, area: Rect, heard: &Heard) {
    let [ladder, tape] = match area.width >= 2 * TRADES + 2 {
        true => Layout::horizontal([Constraint::Fill(1), Constraint::Length(TRADES)])
            .spacing(2)
            .areas(area),
        false => [area, Rect::default()],
    };
    let (bids, asks) = levels(heard);
    if bids.is_empty() && asks.is_empty() {
        return hint(frame, ladder, "The book shows once its venue sends it.");
    }
    let rows = usize::from(ladder.height.saturating_sub(1));
    let asks = summed(&asks, rows / 2);
    let bids = summed(&bids, rows - asks.len());
    let (prices, sizes) = heard.decimals;
    let text = |&(price, qty, total): &Level| {
        [
            format_price(price, prices),
            format_price(qty, sizes),
            format_price(total, sizes),
        ]
    };
    let shown: Vec<(Color, bool, Level)> = (asks.iter().enumerate().rev())
        .map(|(at, level)| (FALL, at == 0, *level))
        .chain(
            bids.iter()
                .enumerate()
                .map(|(at, level)| (RISE, at == 0, *level)),
        )
        .collect();
    let mut widest = [5, 4, 5];
    for (_, _, level) in &shown {
        for (wide, text) in widest.iter_mut().zip(text(level)) {
            *wide = text.len().max(*wide);
        }
    }
    // The bar takes what's left, beside a space after each number.
    let bar = (ladder.width as usize).saturating_sub(widest.iter().sum::<usize>() + 3);
    let deepest = (shown.iter()).fold(0.0, |most: f64, (_, _, level)| most.max(level.2));
    let rows = (shown.iter())
        .map(|&(color, best, level)| {
            let [price, qty, total] = text(&level);
            let style = match best {
                true => Style::new().fg(color).add_modifier(Modifier::BOLD),
                false => Style::new().fg(color),
            };
            let filled = match deepest > 0.0 {
                true => ((level.2 / deepest * bar as f64).round() as usize).clamp(1, bar.max(1)),
                false => 0,
            };
            vec![
                right(Line::styled(price, style)),
                right(qty),
                right(Span::styled(total, Style::new().fg(MUTED))),
                Cell::from(Span::styled("▆".repeat(filled), Style::new().fg(color))),
            ]
        })
        .collect();
    let width = |wide: usize| Constraint::Length(wide as u16);
    let columns = vec![
        (right("price"), width(widest[0]), 0),
        (right("size"), width(widest[1]), 0),
        (right("total"), width(widest[2]), 1),
        (Cell::from(""), width(bar), 2),
    ];
    frame.render_widget(ui::table(ladder.width, columns, rows), ladder);
    if tape.width > 0 {
        trades(frame, tape, heard);
    }
}
