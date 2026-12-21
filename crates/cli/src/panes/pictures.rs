//! The pictures a pane shows, each drawn again only when what it shows changed, and how numbers
//! read beside them.

use quantika_core::time::{fmt_date, fmt_ts};
use quantika_core::{Interval, Ts};
use quantika_data::yahoo::format_price;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use crate::chart::{self, Mark, Series};
use crate::media::{self, Shown};
use crate::theme::MUTED;

/// A picture of lines with its labels, for [`Pictures::lines`].
pub struct Lines<'a> {
    /// The row over it, if it has one.
    pub title: Option<Line<'static>>,
    pub series: Vec<Series>,
    pub marks: Vec<Mark>,
    /// How a value down its right reads.
    pub label: &'a dyn Fn(f64) -> String,
    /// How a value along its bottom reads, where it isn't a time.
    pub along: Option<&'a dyn Fn(f64) -> String>,
    /// Which of the pictures it is, and what it shows, to draw it again only when that changes.
    pub slot: usize,
    pub key: String,
}

/// Up to three pictures, each with what it was drawn from, to draw it again only when that
/// changes.
#[derive(Default)]
pub struct Pictures([Option<(String, Shown)>; 3]);

impl Pictures {
    /// Shows in `area` the picture in `slot`, which `render` draws given its size in pixels,
    /// only when `key`, what it shows, or that size changed. Returns the size.
    pub fn picture(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        (slot, key): (usize, String),
        render: impl FnOnce(u32, u32) -> Option<image::RgbaImage>,
    ) -> (u32, u32) {
        let (width, height) = media::cell_size();
        let pixels = (
            u32::from(area.width) * u32::from(width),
            u32::from(area.height) * u32::from(height),
        );
        let key = format!("{key} {pixels:?}");
        if self.0[slot].as_ref().is_none_or(|(was, _)| *was != key) {
            self.0[slot] = render(pixels.0, pixels.1)
                .map(|image| (key, Shown::new(image::DynamicImage::ImageRgba8(image))));
        }
        if let Some((_, shown)) = &mut self.0[slot] {
            media::draw(frame, area, shown);
        }
        pixels
    }

    /// `lines` in `area`: its title, then its picture, with values down its right and times
    /// along its bottom.
    pub fn lines(&mut self, frame: &mut Frame, area: Rect, lines: Lines) {
        let muted = Style::new().fg(MUTED);
        let [heading, plot, times] = Layout::vertical([
            Constraint::Length(u16::from(lines.title.is_some())),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .areas(area);
        if let Some(title) = lines.title {
            frame.render_widget(Paragraph::new(title), heading);
        }
        if plot.height == 0 || lines.series.iter().all(|series| series.points.is_empty()) {
            return frame.render_widget(Paragraph::new("no data").style(muted), plot);
        }
        let bounds = chart::bounds(&lines.series);
        let ((first, last), (low, high)) = bounds;
        let label = lines.label;
        let axis = (label(low).len().max(label(high).len()) + 1) as u16;
        let picture = Rect {
            width: plot.width.saturating_sub(axis),
            ..plot
        };
        let (series, marks) = (&lines.series, &lines.marks);
        self.picture(frame, picture, (lines.slot, lines.key), |width, height| {
            chart::lines(series, marks, bounds, width, height)
        });

        // Values down the right, on every few rows.
        let gap = (plot.height / 4).max(2);
        for row in (0..plot.height).step_by(usize::from(gap)) {
            let value = high - (f64::from(row) + 0.5) / f64::from(plot.height) * (high - low);
            let text = Paragraph::new(label(value)).style(muted).right_aligned();
            frame.render_widget(text, Rect::new(picture.right(), plot.y + row, axis, 1));
        }
        // Times along the bottom, as far apart as they are wide: dates, or times within days.
        let within_days = last - first < 2.0 * Interval::D1.nanos() as f64;
        let when = |ts: f64| match (lines.along, within_days) {
            (Some(along), _) => along(ts),
            (None, true) => fmt_ts(ts as Ts),
            (None, false) => fmt_date(ts as Ts),
        };
        let spacing = (when(first).len().max(when(last).len()) + 3) as u16;
        let mut column = 0;
        while column + spacing <= picture.width {
            let ts = first + f64::from(column) / f64::from(picture.width) * (last - first);
            let text = Paragraph::new(when(ts)).style(muted);
            frame.render_widget(text, Rect::new(times.x + column, times.y, spacing, 1));
            column += spacing;
        }
    }
}

/// A price or quantity in a narrow column: whole numbers as they are, others with 2 decimals
/// from 100 up and 4 under it, grouped by thousands.
pub fn short(x: f64) -> String {
    let decimals = match () {
        _ if (x - x.round()).abs() < 1e-9 => 0,
        _ if x.abs() >= 100.0 => 2,
        _ => 4,
    };
    format_price(x, decimals)
}

/// A count in a few columns: `950`, `12.3K`, `4.5M`, `9.2B`.
pub fn compact(x: f64) -> String {
    let units = [(1e12, "T"), (1e9, "B"), (1e6, "M"), (1e3, "K")];
    match units.into_iter().find(|(size, _)| x.abs() >= *size) {
        Some((size, unit)) => format!("{:.1}{unit}", x / size),
        None => format!("{x:.0}"),
    }
}

/// Money in a column: 2 decimals, grouped by thousands, and `-` while unknown.
pub fn money(x: f64) -> String {
    match x.is_finite() {
        true => format_price(x, 2),
        false => "-".into(),
    }
}

/// How long `secs` seconds is, roughly: `45 min`, `4 h`, `30 d`, `10 y`.
pub fn ago(secs: f64) -> String {
    let secs = secs as u64;
    match secs / 3600 {
        0 => format!("{} min", secs / 60),
        hours @ 1..24 => format!("{hours} h"),
        hours if hours < 365 * 24 => format!("{} d", hours / 24),
        hours => format!("{} y", hours / (365 * 24)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_stay_short() {
        assert_eq!(
            [950.0, 12_345.0, 4.5e6, 9.2e9].map(compact),
            ["950", "12.3K", "4.5M", "9.2B"]
        );
        assert_eq!(short(1_465.780_805), "1,465.78");
        assert_eq!(short(152.0), "152");
        assert_eq!(short(5.548_685_953), "5.5487");
        assert_eq!(
            (money(1234.5), money(f64::NAN)),
            ("1,234.50".into(), "-".into())
        );
    }
}
