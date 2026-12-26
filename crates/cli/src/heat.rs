//! Heat maps: a grid of cells, each the color of its number. From a neutral middle to green for
//! more and red for less where zero means something, or to the accent for more where it doesn't.
//! A cell's number is always written in it, so its color is never all that says it.

use crossterm::event::MouseEvent;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Span;
use ratatui::widgets::Paragraph;

use crate::theme::{self, FALL, RISE};

/// Nothing much: between a dark theme's background and its text.
const NEUTRAL: [u8; 3] = [0x26, 0x2B, 0x36];

/// How the values of a map become colors.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scale {
    /// Around zero, as far either way as the value farthest from it.
    Around(f64),
    /// From the least to the most, or the other way round when less is better.
    Between(f64, f64),
}

impl Scale {
    /// The scale of `values`: around zero if some are under it, else between the worst and the
    /// best, which is the least if `lower`.
    pub fn of(values: impl Iterator<Item = f64>, lower: bool) -> Scale {
        let (mut least, mut most) = (f64::INFINITY, f64::NEG_INFINITY);
        for value in values.filter(|value| value.is_finite()) {
            (least, most) = (least.min(value), most.max(value));
        }
        match (least < 0.0, lower) {
            _ if least > most => Scale::Between(0.0, 0.0),
            (true, _) => Scale::Around(most.abs().max(least.abs())),
            (false, true) => Scale::Between(most, least),
            (false, false) => Scale::Between(least, most),
        }
    }

    /// Its ends, the worst first.
    pub fn ends(self) -> (f64, f64) {
        match self {
            Scale::Around(most) => (-most, most),
            Scale::Between(worst, best) => (worst, best),
        }
    }

    /// The cell of `value`: its background, and black or white over it, whichever reads best.
    pub fn style(self, value: f64) -> Style {
        if !value.is_finite() {
            return Style::new().fg(theme::MUTED);
        }
        let (pole, share) = match self {
            Scale::Around(most) => match value < 0.0 {
                true => (FALL, -value / most),
                false => (RISE, value / most),
            },
            Scale::Between(worst, best) => (theme::accent(), (value - worst) / (best - worst)),
        };
        // All the same: no share of nothing.
        let share = if share.is_finite() {
            share.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let pole = theme::pixel(pole);
        let mix = |at: usize| {
            let (from, to) = (f64::from(NEUTRAL[at]), f64::from(pole[at]));
            (from + (to - from) * share).round() as u8
        };
        let color = [mix(0), mix(1), mix(2)];
        // Exact black and white, whatever a theme makes of the terminal's own.
        let ink = match luminance(color) > 0.18 {
            true => Color::Rgb(0, 0, 0),
            false => Color::Rgb(255, 255, 255),
        };
        let [r, g, b] = color;
        Style::new().bg(Color::Rgb(r, g, b)).fg(ink)
    }
}

/// `scale`'s colors from the worst to the best, for a legend.
pub fn legend(scale: Scale) -> impl Iterator<Item = Span<'static>> {
    let (worst, best) = scale.ends();
    (0..12).map(move |step| {
        let value = worst + (best - worst) * f64::from(step) / 11.0;
        Span::styled(" ", scale.style(value))
    })
}

/// A map to draw: what its columns and its rows are called, the cell selected, as a column and a
/// row, and what each cell says and how.
pub struct Grid<'a> {
    pub across: &'a [String],
    pub down: &'a [String],
    pub at: (usize, usize),
    pub focused: bool,
    /// The columns the rows' names take, and the fewest a cell does.
    pub names: u16,
    pub least: u16,
    pub cell: &'a dyn Fn((usize, usize)) -> (String, Style),
}

/// Where a map's cells are: the first one's column and row, how many there's room for, and each
/// one's size.
#[derive(Clone, Copy, Default)]
pub struct Placed {
    /// Where its cells are, and how big each is.
    pub area: Rect,
    first: (usize, usize),
    pub shown: (usize, usize),
    pub size: (u16, u16),
}

impl Placed {
    /// The rows it shows.
    pub fn rows(&self) -> std::ops::Range<usize> {
        self.first.1..self.first.1 + self.shown.1
    }

    /// The cell under the mouse.
    pub fn at(&self, mouse: MouseEvent) -> Option<(usize, usize)> {
        let inside = self.area.contains((mouse.column, mouse.row).into());
        inside.then(|| {
            (
                self.first.0 + usize::from((mouse.column - self.area.x) / self.size.0),
                self.first.1 + usize::from((mouse.row - self.area.y) / self.size.1),
            )
        })
    }
}

impl Grid<'_> {
    /// Where it goes in `area`, whose first row the columns' names take. None if not a cell fits.
    pub fn place(&self, area: Rect) -> Option<Placed> {
        let names = self.names.min(area.width);
        let room = Rect {
            x: area.x + names,
            y: area.y + 1,
            width: area.width - names,
            height: area.height.saturating_sub(1),
        };
        let (columns, rows) = (self.across.len(), self.down.len());
        if room.width < self.least || room.height == 0 || columns == 0 || rows == 0 {
            return None;
        }
        // Bigger cells where there's room, for the map to read as one.
        let size = (
            (room.width / columns as u16).clamp(self.least, self.least + 6),
            (room.height / rows as u16).clamp(1, 3),
        );
        let shown = (
            usize::from(room.width / size.0).min(columns),
            usize::from(room.height / size.1).min(rows),
        );
        // The cell selected in the middle, unless that leaves room at an edge.
        let first =
            |at: usize, shown: usize, all: usize| at.saturating_sub(shown / 2).min(all - shown);
        Some(Placed {
            area: Rect {
                width: shown.0 as u16 * size.0,
                height: shown.1 as u16 * size.1,
                ..room
            },
            first: (
                first(self.at.0, shown.0, columns),
                first(self.at.1, shown.1, rows),
            ),
            shown,
            size,
        })
    }

    pub fn draw(&self, frame: &mut Frame, placed: Placed) {
        let Placed {
            area,
            first,
            shown,
            size,
        } = placed;
        let bold = Style::new().add_modifier(Modifier::BOLD);
        let name = |on: bool| match on {
            true => bold,
            false => Style::new().fg(theme::MUTED),
        };
        for column in 0..shown.0 {
            let at = first.0 + column;
            let place = Rect::new(area.x + column as u16 * size.0, area.y - 1, size.0, 1);
            // Room between two names, and as much of a long one as there is.
            let text: String = (self.across[at].chars())
                .take(usize::from(size.0.max(2) - 1))
                .collect();
            let text = Paragraph::new(text).centered();
            frame.render_widget(text.style(name(at == self.at.0)), place);
        }
        for row in 0..shown.1 {
            let at = first.1 + row;
            let y = area.y + row as u16 * size.1;
            let middle = y + (size.1 - 1) / 2;
            let width = self.names.max(1) - 1;
            let place = Rect::new(area.x - self.names, middle, width, 1);
            let text = Paragraph::new(self.down[at].as_str()).right_aligned();
            frame.render_widget(text.style(name(at == self.at.1)), place);
            for column in 0..shown.0 {
                let cell = (first.0 + column, at);
                let place = Rect::new(area.x + column as u16 * size.0, y, size.0, size.1);
                let (mut text, mut style) = (self.cell)(cell);
                if cell == self.at {
                    // By its marks too, where the colors don't show it.
                    text = format!("›{text}‹");
                    style = match self.focused {
                        true => Style::new().bg(Color::White).fg(Color::Black),
                        false => style,
                    }
                    .patch(bold);
                }
                frame.buffer_mut().set_style(place, style);
                let line = Rect {
                    y: middle,
                    height: 1,
                    ..place
                };
                frame.render_widget(Paragraph::new(text).centered().style(style), line);
            }
        }
    }
}

/// WCAG's relative luminance. Over 0.18, black contrasts more than white.
fn luminance(color: [u8; 3]) -> f64 {
    let [r, g, b] = color.map(|part| {
        let part = f64::from(part) / 255.0;
        match part <= 0.04045 {
            true => part / 12.92,
            false => ((part + 0.055) / 1.055).powf(2.4),
        }
    });
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parts(style: Style) -> ([u8; 3], [u8; 3]) {
        let rgb = |color| match color {
            Some(Color::Rgb(r, g, b)) => [r, g, b],
            other => panic!("{other:?}"),
        };
        (rgb(style.bg), rgb(style.fg))
    }

    #[test]
    fn zero_is_neutral_and_the_ends_are_the_poles() {
        let scale = Scale::of([-0.5, 1.0, f64::NAN, 0.2].into_iter(), false);
        assert_eq!(scale, Scale::Around(1.0));
        assert_eq!(parts(scale.style(0.0)).0, NEUTRAL);
        assert_eq!(parts(scale.style(1.0)).0, theme::pixel(RISE));
        assert_eq!(parts(scale.style(-1.0)).0, theme::pixel(FALL));
        assert_eq!(scale.style(f64::NAN).bg, None, "no number, no color");
        // Less drawdown is better, so the least is the brightest.
        let scale = Scale::of([0.1, 0.4].into_iter(), true);
        assert_eq!(scale.ends(), (0.4, 0.1));
        assert_eq!(parts(scale.style(0.4)).0, NEUTRAL);
        assert_eq!(parts(scale.style(0.1)).0, theme::pixel(theme::accent()));
        // One value, or none, is no scale.
        for values in [vec![2.0, 2.0], vec![]] {
            let scale = Scale::of(values.into_iter(), false);
            assert_eq!(parts(scale.style(2.0)).0, NEUTRAL);
        }
    }

    #[test]
    fn a_number_reads_on_every_color() {
        for scale in [Scale::Around(1.0), Scale::Between(0.0, 1.0)] {
            for step in -100..=100 {
                let (ground, ink) = parts(scale.style(f64::from(step) / 100.0));
                let (a, b) = (luminance(ground), luminance(ink));
                let contrast = (a.max(b) + 0.05) / (a.min(b) + 0.05);
                assert!(contrast >= 4.5, "{step}: {contrast:.1} on {ground:?}");
            }
        }
    }
}
