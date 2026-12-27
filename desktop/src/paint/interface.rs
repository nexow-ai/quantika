//! The interface's own type and shapes. quantika-cli writes text in cells, as in any terminal, and
//! says which areas of them are its interface: their text is drawn in Inter, at the size and the
//! side of its cells it says, and behind it the buttons, fields and bars it says. What it doesn't
//! mark, such as a terminal's pane, stays on the grid in Fira Code.

use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use cosmic_text::{
    Attrs, Buffer, Family, FeatureTag, FontFeatures, FontSystem, Metrics, Shaping, Weight, fontdb,
};
use unicode_width::UnicodeWidthStr;

use super::{Canvas, Glyph, Painter, colors, mix};
use crate::tab::{Look, Rgb};

const FAMILY: &str = "Inter";
const REGULAR: &[u8] = include_bytes!("../../fonts/Inter-Regular.ttf");
const SEMIBOLD: &[u8] = include_bytes!("../../fonts/Inter-SemiBold.ttf");
/// Its size, for the grid's: figures all as wide, its widest, fill their cells and no more.
const BODY: f32 = 0.93;
const SMALL: f32 = 0.82;
/// A big line's, for the height of its area, and how high its capitals are, in ems.
const BIG: f32 = 0.62;
const CAPITALS: f32 = 0.7275;
/// The most runs kept shaped: prices that change are new ones.
const KEPT: usize = 6000;

/// Which side of its cells a run of text keeps to, being narrower than they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// The left, but for a number that stands alone, which keeps to the right: columns of them
    /// line up.
    Auto,
    Left,
    Right,
    Middle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    Body,
    Small,
    /// As high as its area, whose first row has the text.
    Big,
}

/// Cells whose text is the interface's, or with no `text`, a terminal's in the middle of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub text: Option<(Side, Size)>,
    /// Its column, row, width and height.
    pub at: [u16; 4],
}

impl Area {
    /// As quantika-cli says it: 0 for a terminal's, or 1 to 4 for the side, and 8 more for small
    /// text or 16 for big, then where it is.
    pub fn heard([how, at @ ..]: [u16; 5]) -> Area {
        let side = match how % 8 {
            0 => return Area { text: None, at },
            2 => Side::Left,
            3 => Side::Right,
            4 => Side::Middle,
            _ => Side::Auto,
        };
        let size = match how / 8 {
            0 => Size::Body,
            1 => Size::Small,
            _ => Size::Big,
        };
        Area {
            text: Some((side, size)),
            at,
        }
    }

    pub fn is_big(&self) -> bool {
        matches!(self.text, Some((_, Size::Big)))
    }

    pub fn rows(&self) -> Range<usize> {
        let [_, y, _, height] = self.at.map(usize::from);
        y..y + height
    }
}

/// The columns of a row next to each other that are in one area.
pub type Span = (Range<usize>, Area);

/// The areas' spans in `row`, of `columns`: of those over one another, the last has the cell.
pub fn spans(areas: &[Area], row: u16, columns: u16) -> Vec<Span> {
    let mut owners: Vec<Option<&Area>> = vec![None; columns.into()];
    for area in areas
        .iter()
        .filter(|area| area.rows().contains(&row.into()))
    {
        let [x, _, width, _] = area.at;
        let end = x.saturating_add(width).min(columns);
        owners[usize::from(x.min(end))..end.into()].fill(Some(area));
    }
    let mut spans: Vec<Span> = Vec::new();
    for (column, owner) in owners.into_iter().enumerate() {
        let Some(owner) = owner.filter(|area| area.text.is_some()) else {
            continue;
        };
        match spans.last_mut() {
            Some((span, area)) if span.end == column && area == owner => span.end += 1,
            _ => spans.push((column..column + 1, *owner)),
        }
    }
    spans
}

/// What's drawn behind the interface's text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A button, all in its color.
    Solid,
    /// A chip or what the mouse is over: a little of its color.
    Tint,
    /// Where text is typed: its edge in its color.
    Field,
    /// What belongs together.
    Card,
    /// A line along the bottom, under the tab that's open.
    Line,
    /// A thin bar across the middle: how much of something is used.
    Bar,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    pub kind: Kind,
    pub color: Rgb,
    pub at: [u16; 4],
}

impl Shape {
    pub fn heard(kind: u16, color: Rgb, at: [u16; 4]) -> Option<Shape> {
        use Kind::*;
        let kind = *[Solid, Tint, Field, Card, Line, Bar].get(usize::from(kind))?;
        Some(Shape { kind, color, at })
    }
}

/// How far `(x, y)` is out of a rectangle with round corners, or in it, below zero.
fn distance((x, y): (f32, f32), [left, top, right, bottom]: [f32; 4], radius: f32) -> f32 {
    let (middle, half) = (
        ((left + right) / 2.0, (top + bottom) / 2.0),
        ((right - left) / 2.0, (bottom - top) / 2.0),
    );
    let radius = radius.min(half.0).min(half.1);
    let dx = (x - middle.0).abs() - half.0 + radius;
    let dy = (y - middle.1).abs() - half.1 + radius;
    dx.max(dy).min(0.0) + dx.max(0.0).hypot(dy.max(0.0)) - radius
}

/// Draws the part of `shape` in the rows of pixels `rows`, the grid's first cell at `grid`, but
/// for what's in `holes`: the popups over it.
pub fn shape(
    canvas: &mut Canvas,
    (grid, cell): ((u32, u32), (u32, u32)),
    rows: Range<usize>,
    shape: &Shape,
    look: &Look,
    holes: &[[u16; 4]],
) {
    let pixels = |[x, y, width, height]: [u16; 4]| {
        let at = |from: u32, cell: u32, cells: u16| (from + cell * u32::from(cells)) as f32;
        [
            at(grid.0, cell.0, x),
            at(grid.1, cell.1, y),
            at(grid.0, cell.0, x.saturating_add(width)),
            at(grid.1, cell.1, y.saturating_add(height)),
        ]
    };
    let mut at = pixels(shape.at);
    let unit = (cell.1 as f32 / 23.0).max(0.5);
    let ground = |part| mix(look.background, look.foreground, part);
    let mut edge: Option<(Rgb, f32)> = None;
    let mut radius = 4.0 * unit;
    let (fill, cover) = match shape.kind {
        Kind::Solid => (shape.color, 1.0),
        Kind::Tint => (shape.color, 0.16),
        Kind::Field => {
            edge = Some((shape.color, 0.6));
            (ground(0.05), 1.0)
        }
        Kind::Card => {
            edge = Some((ground(0.16), 1.0));
            radius = 6.0 * unit;
            (ground(0.055), 1.0)
        }
        Kind::Line => {
            at[1] = at[3] - (2.0 * unit).round().max(1.0);
            radius = 0.0;
            (shape.color, 1.0)
        }
        Kind::Bar => {
            let half = (2.5 * unit).round().max(1.0);
            let middle = ((at[1] + at[3]) / 2.0).round();
            (at[1], at[3]) = (middle - half, middle + half);
            radius = half;
            (shape.color, 1.0)
        }
    };
    if !matches!(shape.kind, Kind::Line | Kind::Bar) {
        let inset = unit.round().max(1.0);
        (at[1], at[3]) = (at[1] + inset, at[3] - inset);
    }
    let holes: Vec<[f32; 4]> = holes.iter().map(|&hole| pixels(hole)).collect();
    let line = unit.round().max(1.0);
    let ys = (at[1].max(0.0) as usize).max(rows.start)..(at[3].ceil() as usize).min(rows.end);
    let xs = at[0].max(0.0) as usize..(at[2].ceil() as usize).min(canvas.width);
    for y in ys {
        for x in xs.clone() {
            let point = (x as f32 + 0.5, y as f32 + 0.5);
            let is_in = |hole: &[f32; 4]| distance(point, *hole, 0.0) < 0.0;
            if holes.iter().any(is_in) {
                continue;
            }
            let out = distance(point, at, radius);
            let inside = (0.5 - out).clamp(0.0, 1.0);
            canvas.blend(x as i32, y as i32, fill, (inside * cover * 255.0) as u8);
            if let Some((color, part)) = edge {
                let rim = inside - (0.5 - out - line).clamp(0.0, 1.0);
                canvas.blend(x as i32, y as i32, color, (rim * part * 255.0) as u8);
            }
        }
    }
}

/// A run of text in Inter: its glyphs, each with where its character starts, in bytes, and placed
/// from the run's left and its baseline, where each character starts, in pixels, and its width.
pub struct Run {
    glyphs: Vec<(usize, Glyph)>,
    stops: Vec<(usize, f32)>,
    width: f32,
}

/// What a run is of: its text, its size in bits, and whether it's bold.
pub type RunKey = (String, u32, bool);

fn fonts() -> FontSystem {
    let mut db = fontdb::Database::new();
    for font in [REGULAR, SEMIBOLD] {
        db.load_font_source(fontdb::Source::Binary(Arc::new(font)));
    }
    FontSystem::new_with_locale_and_db("en-US".into(), db)
}

fn is_blank(cell: &vt100::Cell) -> bool {
    matches!(cell.contents(), "" | " ")
}

/// Whether what `cells` have is a number: a price, a change, a time, `12.9M`.
fn is_number(cells: &[vt100::Cell]) -> bool {
    let mut digits = false;
    cells.iter().enumerate().all(|(at, cell)| {
        let last = at + 1 == cells.len();
        (cell.contents().chars()).all(|c| match c {
            '0'..='9' => {
                digits = true;
                true
            }
            '+' | '-' | '−' | '.' | ',' | ':' | '%' | '$' | '€' | '£' | '¥' | '×' => true,
            'K' | 'M' | 'B' | 'T' => last,
            _ => false,
        })
    }) && digits
}

/// A part of a run in one weight: where each of its cells' text starts, as a byte of it and the
/// cell's column, and how far from the run's left it is.
struct Part {
    shaped: Rc<Run>,
    starts: Vec<(usize, usize)>,
    pen: f32,
}

impl Painter {
    /// Whether `text`, a cell's, is drawn in Inter: not lines, blocks, pictures, emoji, flags, what
    /// Inter hasn't got, nor the arrows and dots it draws wider than a cell.
    fn flows(&mut self, text: &str) -> bool {
        let Some(c) = text.chars().next() else {
            return false;
        };
        if c.is_ascii() {
            return true;
        }
        if text.width() > 1 || matches!(c, '\u{2500}'..='\u{25FF}' | '\u{E000}'..='\u{F8FF}') {
            return false;
        }
        if let Some(&has) = self.has.get(&c) {
            return has;
        }
        let fonts = self.interface.get_or_insert_with(fonts);
        let id = fonts.db().faces().next().map(|face| face.id);
        let font = id.and_then(|id| fonts.get_font(id, Weight::NORMAL));
        let has = font.is_some_and(|font| font.as_swash().charmap().map(c) != 0);
        self.has.insert(c, has);
        has
    }

    fn run(&mut self, text: &str, size: f32, bold: bool) -> Rc<Run> {
        let key = (text.to_owned(), size.to_bits(), bold);
        if let Some(run) = self.runs.get(&key) {
            return run.clone();
        }
        let fonts = self.interface.get_or_insert_with(fonts);
        let mut features = FontFeatures::new();
        features.enable(FeatureTag::new(b"tnum"));
        let weight = if bold {
            Weight::SEMIBOLD
        } else {
            Weight::NORMAL
        };
        let attrs = Attrs::new()
            .family(Family::Name(FAMILY))
            .weight(weight)
            .font_features(features);
        let mut buffer = Buffer::new(fonts, Metrics::new(size, size));
        buffer.set_text(text, &attrs, Shaping::Advanced, None);
        buffer.shape_until_scroll(fonts, false);
        let laid: Vec<_> = (buffer.layout_runs())
            .flat_map(|run| run.glyphs.iter().cloned())
            .collect();
        let mut run = Run {
            glyphs: Vec::new(),
            stops: laid.iter().map(|glyph| (glyph.start, glyph.x)).collect(),
            width: laid.iter().map(|glyph| glyph.w).sum(),
        };
        for glyph in laid {
            let placed = glyph.physical((0.0, 0.0), 1.0);
            if let Some(image) = self.swash.get_image_uncached(fonts, placed.cache_key) {
                let at = (placed.x, placed.y);
                run.glyphs.push((glyph.start, Glyph::of(image, at)));
            }
        }
        let run = Rc::new(run);
        if self.runs.len() >= KEPT {
            self.runs.clear();
        }
        self.runs.insert(key, run.clone());
        run
    }

    /// The runs of text in `columns` of `cells`, and whether each keeps to the right of its cells.
    /// Two spaces part them, a column's from the next, and one parts two numbers. What isn't drawn
    /// in Inter is in none.
    fn runs(
        &mut self,
        cells: &[vt100::Cell],
        columns: Range<usize>,
        side: Side,
    ) -> Vec<(Range<usize>, bool)> {
        let mut words: Vec<Range<usize>> = Vec::new();
        let mut open = false;
        for column in columns {
            let text = cells[column].contents();
            let flows = !is_blank(&cells[column]) && self.flows(text);
            match words.last_mut() {
                Some(word) if flows && open => word.end = column + 1,
                _ if flows => words.push(column..column + 1),
                _ => {}
            }
            open = flows;
        }
        let mut runs: Vec<(Range<usize>, bool)> = Vec::new();
        for word in words {
            let number = side == Side::Auto && is_number(&cells[word.clone()]);
            match runs.last_mut() {
                Some((run, was))
                    if word.start == run.end + 1
                        && is_blank(&cells[run.end])
                        && !(number && *was) =>
                {
                    (run.end, *was) = (word.end, false);
                }
                _ => runs.push((word, number)),
            }
        }
        for (_, right) in &mut runs {
            *right |= side == Side::Right;
        }
        runs
    }

    /// Draws the big line of `cells`, a row whose top left is at `x` and `y`, over all of its area
    /// but what's not in its span's columns, which a popup covers.
    pub fn big(
        &mut self,
        canvas: &mut Canvas,
        (x, y): (u32, u32),
        cells: &[vt100::Cell],
        span: &Span,
        look: &Look,
    ) {
        let (columns, area) = span;
        let height = self.cell.1 * u32::from(area.at[3]);
        let pixel = |column: usize| x as usize + column * self.cell.0 as usize;
        canvas.clip = pixel(columns.start)..pixel(columns.end).min(canvas.width);
        let at = (x as i32, y as i32, height as i32);
        self.span(canvas, at, cells, span, look, None);
        canvas.clip = 0..canvas.width;
    }

    /// Draws the text of `cells` in the span, but for what stays on the grid, whose columns it
    /// returns. The row's cells start at `left` and it's `height` high, from `top`. `cursor` is
    /// the column it's in, drawn as a thin line where that character is.
    pub(super) fn span(
        &mut self,
        canvas: &mut Canvas,
        (left, top, height): (i32, i32, i32),
        cells: &[vt100::Cell],
        (columns, area): &Span,
        look: &Look,
        cursor: Option<usize>,
    ) -> Vec<usize> {
        let Some((side, size)) = area.text else {
            return columns.clone().collect();
        };
        let wide = self.cell.0 as f32;
        let mut runs = self.runs(cells, columns.clone(), side);
        let (points, baseline) = match size {
            Size::Body => (self.size * BODY, self.baseline()),
            Size::Small => (self.size * SMALL, self.baseline()),
            Size::Big => {
                // One line, as large text is wider than its cells: all of it fits.
                if let (Some((first, right)), Some((last, _))) = (runs.first(), runs.last()) {
                    runs = vec![(first.start..last.end, *right)];
                }
                let line = runs.first().map_or(0..0, |(run, _)| run.clone());
                let text: String = (cells[line].iter())
                    .map(|cell| if is_blank(cell) { " " } else { cell.contents() })
                    .collect();
                let points = height as f32 * BIG;
                let room = wide * f32::from(area.at[2]);
                let points = points * (room / self.run(&text, points, true).width).min(1.0);
                let down = (height as f32 + points * CAPITALS) / 2.0;
                (points, down.round() as i32)
            }
        };
        let thin = (self.size / 14.0).round().max(1.0) as i32;
        let mut caret = None;
        let mut grid: Vec<usize> = columns.clone().collect();
        for (run, right) in runs {
            // A part for each weight, one after another.
            let mut parts: Vec<Part> = Vec::new();
            let (mut from, mut pen) = (run.start, 0.0);
            while from < run.end {
                let bold = cells[from].bold();
                let end =
                    (from..run.end).find(|&at| !is_blank(&cells[at]) && cells[at].bold() != bold);
                let end = end.unwrap_or(run.end);
                let (mut text, mut starts) = (String::new(), Vec::new());
                for (column, cell) in cells.iter().enumerate().take(end).skip(from) {
                    starts.push((text.len(), column));
                    text += if is_blank(cell) { " " } else { cell.contents() };
                }
                let shaped = self.run(&text, points, bold);
                let width = shaped.width;
                parts.push(Part {
                    shaped,
                    starts,
                    pen,
                });
                (from, pen) = (end, pen + width);
            }
            let room = wide * run.len() as f32;
            let aside = match side {
                Side::Middle => (room - pen) / 2.0,
                _ if right => room - pen,
                _ => 0.0,
            };
            let start = left as f32 + wide * run.start as f32 + aside;
            for Part {
                shaped,
                starts,
                pen,
            } in &parts
            {
                let at = (start + pen).round() as i32;
                let of = |byte: usize| {
                    let next = starts.partition_point(|&(start, _)| start <= byte);
                    starts[next.saturating_sub(1)].1
                };
                for (index, &(byte, x)) in shaped.stops.iter().enumerate() {
                    let column = of(byte);
                    if cells[column].underline() {
                        let to = (shaped.stops.get(index + 1)).map_or(shaped.width, |next| next.1);
                        let y = top + baseline + 2 * thin;
                        let (color, _) = colors(&cells[column], look);
                        let across = at + x.floor() as i32..at + to.ceil() as i32;
                        canvas.fill(across, y..y + thin, color);
                    }
                    if cursor == Some(column) {
                        caret = Some(at + x.round() as i32);
                    }
                }
                for (byte, glyph) in &shaped.glyphs {
                    let (color, _) = colors(&cells[of(*byte)], look);
                    glyph.draw(canvas, (at, top), baseline, height, color);
                }
            }
            if let Some(past) = cursor
                .and_then(|at| at.checked_sub(run.end))
                .filter(|&n| n < 2)
            {
                let space = self.run(" ", points, false).width;
                caret = Some((start + pen + space * past as f32).round() as i32);
            }
            grid.retain(|column| !run.contains(column));
        }
        if let Some(column) = cursor.filter(|column| columns.contains(column)) {
            let at = caret.unwrap_or(left + (wide * column as f32) as i32);
            let down = top + 3 * thin..top + height - 3 * thin;
            canvas.fill(at..at + 2 * thin, down, look.cursor);
        }
        grid
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU16;

    use super::*;

    const GROUND: [u8; 3] = [0x0E, 0x11, 0x16];

    fn cells(text: &str, columns: u16) -> Vec<vt100::Cell> {
        let size = |n| NonZeroU16::new(n).unwrap();
        let mut parser = vt100::Parser::new(size(1), size(columns), 0);
        parser.process(text.as_bytes());
        (0..columns)
            .map(|column| parser.screen().cell(0, column).unwrap().clone())
            .collect()
    }

    fn area(side: Side, size: Size, at: [u16; 4]) -> Area {
        Area {
            text: Some((side, size)),
            at,
        }
    }

    /// `text` drawn in an area as wide as `columns`: the columns of pixels with ink, and what's
    /// left for the grid.
    fn ink(painter: &mut Painter, text: &str, side: Side, size: Size) -> (Vec<usize>, Vec<usize>) {
        let columns = 24;
        let cells = cells(text, columns);
        let (width, tall) = (painter.cell.0 as usize * 24, painter.cell.1 as usize * 2);
        let mut canvas = Canvas::new(width, tall);
        canvas.backdrop.fill([GROUND[0], GROUND[1], GROUND[2], 255]);
        canvas.background(0..tall);
        let rows = if size == Size::Big { 2 } else { 1 };
        let span = (0..24, area(side, size, [0, 0, columns, rows]));
        let height = (painter.cell.1 * u32::from(rows)) as i32;
        let grid = painter.span(
            &mut canvas,
            (0, 0, height),
            &cells,
            &span,
            &Look::default(),
            None,
        );
        let inked = |x: &usize| (0..tall).any(|y| canvas.pixels[y * width + x][..3] != GROUND);
        assert!(
            (height as usize..tall)
                .all(|y| (0..width).all(|x| canvas.pixels[y * width + x][..3] == GROUND)),
            "it stays in its area"
        );
        ((0..width).filter(inked).collect(), grid)
    }

    #[test]
    fn numbers_line_up_at_the_right_of_their_cells_whatever_their_digits() {
        let mut painter = Painter::new(16.0);
        let cell = painter.cell.0 as usize;
        let mut ends = Vec::new();
        for text in ["      1,111.11", "     98,765.40", "         -0.08"] {
            let (ink, _) = ink(&mut painter, text, Side::Auto, Size::Body);
            ends.push(*ink.last().unwrap());
            assert!(*ink.last().unwrap() < 14 * cell, "{text}");
            assert!(ink[0] >= 5 * cell, "{text}: from its first cell on");
        }
        assert!(
            ends.iter().max().unwrap() - ends.iter().min().unwrap() <= 2,
            "{ends:?}"
        );
        // A name starts at the left of its cells.
        let (left, _) = ink(&mut painter, "     Apple", Side::Auto, Size::Body);
        assert!(left[0] < 5 * cell + 3);
        assert!(*left.last().unwrap() < 10 * cell, "narrower than its cells");
    }

    #[test]
    fn text_is_told_apart_as_columns_and_words() {
        let mut painter = Painter::new(16.0);
        let mut runs = |text: &str, side| -> Vec<(Range<usize>, bool)> {
            painter.runs(&cells(text, 24), 0..24, side)
        };
        assert_eq!(
            runs("Apple Inc.  345.67 USD", Side::Auto),
            [(0..10, false), (12..22, false)]
        );
        // A price and its change, one space apart, are two columns.
        assert_eq!(
            runs("7,430.93 0.71%", Side::Auto),
            [(0..8, true), (9..14, true)]
        );
        assert_eq!(runs("on 1 Nov at 14:30", Side::Auto), [(0..17, false)]);
        assert_eq!(runs("  1 day", Side::Right), [(2..7, true)]);
        // Lines, arrows and flags stay where they are, and part what's beside them.
        assert_eq!(
            runs("a│b ▲0.71%", Side::Auto),
            [(0..1, false), (2..3, false), (5..10, true)]
        );
        let (_, grid) = ink(&mut painter, "a│b ▲0.71%", Side::Auto, Size::Body);
        assert!(grid.contains(&1) && grid.contains(&4) && !grid.contains(&0));
    }

    #[test]
    fn a_big_line_fills_its_rows_and_a_small_one_is_smaller() {
        let mut painter = Painter::new(16.0);
        let mut wide = |size| ink(&mut painter, "345.67", Side::Left, size).0.len();
        let (small, body, big) = (wide(Size::Small), wide(Size::Body), wide(Size::Big));
        assert!(small < body && body * 3 / 2 < big, "{small} {body} {big}");
    }

    #[test]
    fn the_last_area_over_a_cell_has_it() {
        let whole = area(Side::Auto, Size::Body, [0, 0, 10, 4]);
        let column = area(Side::Right, Size::Small, [6, 1, 3, 2]);
        let terminal = Area::heard([0, 2, 1, 2, 1]);
        let areas = [whole, column, terminal];
        assert_eq!(spans(&areas, 0, 10), [(0..10, whole)]);
        assert_eq!(
            spans(&areas, 1, 10),
            [(0..2, whole), (4..6, whole), (6..9, column), (9..10, whole)]
        );
        assert_eq!(
            spans(&areas, 2, 8),
            [(0..6, whole), (6..8, column)],
            "a narrower window"
        );
        assert_eq!(spans(&areas, 9, 10), []);
        assert_eq!(Area::heard([11, 6, 1, 3, 2]), column);
        assert!(Area::heard([18, 0, 0, 1, 2]).is_big());
        // One pushed off the window while it's resized.
        assert_eq!(
            spans(&[area(Side::Left, Size::Body, [90, 0, 9, 1])], 0, 10),
            []
        );
    }

    #[test]
    fn the_cursor_is_where_its_character_is_drawn() {
        let mut painter = Painter::new(16.0);
        let mut at = |text: &str, column: usize| {
            let (width, height) = (painter.cell.0 as usize * 24, painter.cell.1 as usize);
            let mut canvas = Canvas::new(width, height);
            canvas.backdrop.fill([GROUND[0], GROUND[1], GROUND[2], 255]);
            canvas.background(0..height);
            let span = (0..24, area(Side::Left, Size::Body, [0, 0, 24, 1]));
            let look = Look::default();
            let at = (0, 0, height as i32);
            painter.span(
                &mut canvas,
                at,
                &cells(text, 24),
                &span,
                &look,
                Some(column),
            );
            let whole = |x: &usize| {
                (4..height - 4).all(|y| canvas.pixels[y * width + x][..3] == look.cursor)
            };
            (0..width).find(whole).unwrap()
        };
        let cell = Painter::new(16.0).cell.0 as usize;
        assert_eq!(at("", 0), 0);
        assert!(at("illi", 4) < 3 * cell, "right after narrow letters");
        assert!(at("illi ", 5) > at("illi", 4));
        assert_eq!(at("illi", 0), 0);
        assert_eq!(at("illi", 9), 9 * cell, "in a cell of its own");
    }

    #[test]
    fn a_shape_is_round_and_leaves_the_popups_over_it_be() {
        let look = Look::default();
        let mut canvas = Canvas::new(200, 60);
        canvas.backdrop.fill([0, 0, 0, 255]);
        canvas.background(0..60);
        let button = Shape::heard(0, [200, 0, 0], [1, 0, 10, 2]).unwrap();
        let grid = ((0, 0), (10, 20));
        shape(&mut canvas, grid, 0..20, &button, &look, &[[8, 0, 9, 9]]);
        let at = |canvas: &Canvas, x: usize, y: usize| canvas.pixels[y * 200 + x][0];
        assert_eq!(at(&canvas, 40, 10), 200);
        assert_eq!(at(&canvas, 10, 1), 0, "its corner is round");
        assert_eq!(at(&canvas, 90, 10), 0, "a popup is there");
        assert_eq!(at(&canvas, 40, 25), 0, "only the rows asked for");
        shape(&mut canvas, grid, 20..60, &button, &look, &[]);
        assert_eq!(at(&canvas, 40, 25), 200);
        assert_eq!(at(&canvas, 40, 45), 0);
        // A bar is thin, and one off the window draws nothing.
        let bar = Shape::heard(5, [0, 0, 200], [0, 2, 20, 1]).unwrap();
        shape(&mut canvas, grid, 0..60, &bar, &look, &[]);
        assert_eq!(canvas.pixels[50 * 200 + 100][2], 200);
        assert_eq!(canvas.pixels[42 * 200 + 100][2], 0);
        let off = Shape::heard(3, [9; 3], [90, 90, 9, 9]).unwrap();
        shape(&mut canvas, grid, 0..60, &off, &look, &[]);
        assert_eq!(Shape::heard(99, [0; 3], [0; 4]), None);
    }
}
