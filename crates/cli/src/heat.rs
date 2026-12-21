//! The colors of a heat map's cells: from a neutral middle to green for more and red for less
//! where zero means something, or to the accent for more where it doesn't. A cell's number is
//! always written in it, so its color is never all that says it.

use ratatui::style::{Color, Style};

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
