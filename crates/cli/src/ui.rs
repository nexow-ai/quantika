//! Widgets the panes share: kalipso's tab rows and action rows, with where each tab or button
//! landed for mouse clicks.

use std::time::{Duration, Instant};

use ratatui::Frame;
use ratatui::buffer::{Buffer, CellDiffOption};
use ratatui::layout::{Constraint, Flex, Layout, Margin, Position, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Cell, Row, Table, Widget};
use unicode_width::UnicodeWidthStr;

use crate::theme::{self, FALL, MUTED, RISE, Shape, Type};

/// Clickable tab positions from the last draw.
#[derive(Default)]
pub struct TabHits(pub Vec<(usize, Rect)>);

impl TabHits {
    pub fn at(&self, column: u16, row: u16) -> Option<usize> {
        let pos = Position::new(column, row);
        self.0
            .iter()
            .find(|(_, rect)| rect.contains(pos))
            .map(|(index, _)| *index)
    }

    /// Where the `index`th tab or button is.
    pub fn rect(&self, index: usize) -> Option<Rect> {
        self.0
            .iter()
            .find(|(i, _)| *i == index)
            .map(|&(_, rect)| rect)
    }
}

/// `text` cut to `width` columns, with … where it was cut.
pub fn cut(text: &str, width: usize) -> String {
    if text.width() <= width {
        return text.to_owned();
    }
    let mut out = String::new();
    for c in text.chars() {
        if out.width() + c.to_string().width() >= width {
            break;
        }
        out.push(c);
    }
    out.trim_end().to_owned() + "…"
}

/// Tells a double click from two clicks: the same thing clicked again within half a second.
pub struct Clicks<T>(Option<(T, Instant)>);

impl<T> Default for Clicks<T> {
    fn default() -> Self {
        Clicks(None)
    }
}

impl<T: PartialEq> Clicks<T> {
    /// Notes a click on `target`. Returns whether it makes a double click, which a third click
    /// doesn't continue.
    pub fn double(&mut self, target: T) -> bool {
        let double = (self.0.as_ref())
            .is_some_and(|(last, at)| *last == target && at.elapsed() < Duration::from_millis(500));
        self.0 = (!double).then(|| (target, Instant::now()));
        double
    }
}

/// `items` on as few lines of `width` as they need, each unbroken, for a label to keep its number.
pub fn pack<'a>(items: impl IntoIterator<Item = Line<'a>>, width: u16) -> Vec<Line<'a>> {
    const GAP: &str = "    ";
    let mut lines: Vec<Line> = Vec::new();
    for item in items {
        match lines.last_mut() {
            Some(line) if line.width() + GAP.len() + item.width() <= usize::from(width) => {
                line.push_span(GAP);
                line.extend(item);
            }
            _ => lines.push(item),
        }
    }
    lines
}

/// A table's column: its header, its width, and its rank, 0 for one that always shows.
pub type Column<'a> = (Cell<'a>, Constraint, u8);

/// A table for `area`, with the columns that fit in it, those of the lowest ranks first: a pane can
/// be narrow, and a number with its first digits cut off reads as another.
pub fn table<'a>(area: Rect, columns: Vec<Column<'a>>, rows: Vec<Vec<Cell<'a>>>) -> Table<'a> {
    let mut order: Vec<usize> = (0..columns.len()).collect();
    order.sort_by_key(|&at| columns[at].2);
    let mut left = i32::from(area.width) + 1;
    let mut fits = vec![false; columns.len()];
    for at in order {
        let (_, constraint, rank) = &columns[at];
        let least = match constraint {
            Constraint::Length(width) | Constraint::Min(width) => i32::from(*width),
            _ => 16,
        } + 1; // And the space before the next.
        if *rank == 0 || least <= left {
            (fits[at], left) = (true, left - least);
        }
    }
    let shown = |cells: Vec<Cell<'a>>| {
        let cells = cells.into_iter().zip(&fits).filter(|(_, fits)| **fits);
        Row::new(cells.map(|(cell, _)| cell))
    };
    let widths: Vec<Constraint> = (columns.iter().zip(&fits))
        .filter(|(_, fits)| **fits)
        .map(|(column, _)| column.1)
        .collect();
    let sides = columns.iter().zip(&fits).filter(|(_, fits)| **fits);
    let sides: Vec<Type> = sides.map(|(column, _)| side(&column.0)).collect();
    // As the table itself lays them out.
    let places = Layout::horizontal(&widths)
        .flex(Flex::Start)
        .spacing(1)
        .split(area);
    for (side, place) in sides.into_iter().zip(places.iter()) {
        theme::typed(side, *place);
        let small = match side {
            Type::Right => Type::SmallRight,
            _ => Type::SmallLeft,
        };
        theme::typed(
            small,
            Rect {
                height: place.height.min(1),
                ..*place
            },
        );
    }
    let rows: Vec<Row> = rows.into_iter().map(shown).collect();
    let header = shown(columns.into_iter().map(|column| column.0).collect());
    Table::new(rows, widths).header(header.style(Style::new().fg(MUTED)))
}

/// Which side of its column a table's `header` is at, as what's under it is.
fn side(header: &Cell) -> Type {
    let area = Rect::new(0, 0, 80, 1);
    let mut buffer = Buffer::empty(area);
    let row = Row::new([header.clone()]);
    Widget::render(
        Table::new([row], [Constraint::Length(80)]),
        area,
        &mut buffer,
    );
    match (buffer[(0, 0)].symbol(), buffer[(79, 0)].symbol()) {
        (_, end) if end != " " => Type::Right,
        (start, _) if start != " " => Type::Left,
        _ => Type::Text,
    }
}

/// A row of tab titles, scrolled so the active one is always visible. A … stands for the tabs
/// cut off on either side, and a click on it goes to the nearest of them. A tab with a mark in
/// `marks` shows it after its title, in the mark's colors.
pub fn tab_line(
    titles: &[String],
    marks: &[Span<'static>],
    active: usize,
    area: Rect,
) -> (Line<'static>, TabHits) {
    let mark = |index: usize| marks.get(index).filter(|mark| !mark.content.is_empty());
    let width_of =
        |index: usize| titles[index].width() + 2 + mark(index).map_or(0, |m| m.width() + 1);
    let room = area.width as usize;
    // The tabs shown from `first`: as many as fit, leaving a column for each … needed.
    let shown = |first: usize| {
        let mut used = usize::from(first > 0);
        let mut end = first;
        while end < titles.len() {
            let more = usize::from(end + 1 < titles.len());
            if used + width_of(end) + more > room {
                break;
            }
            used += width_of(end);
            end += 1;
        }
        end
    };
    let mut first = 0;
    while first < active && shown(first) <= active {
        first += 1;
    }
    let end = shown(first).max(first);
    let more = Style::new().fg(Color::Gray);
    let mut spans = Vec::new();
    let mut hits = Vec::new();
    let mut x = area.x;
    if first > 0 && room > 0 {
        spans.push(Span::styled(MORE, more));
        hits.push((first - 1, Rect::new(x, area.y, 1, 1)));
        x += 1;
    }
    for (index, title) in titles.iter().enumerate().take(end).skip(first) {
        let width = width_of(index) as u16;
        let hit = Rect::new(x, area.y, width, 1);
        let style = match theme::glassy() {
            // The window draws the line, under the whole of the tab.
            true if index == active => {
                theme::shape(Shape::Line, theme::accent(), hit);
                Style::new().add_modifier(Modifier::BOLD)
            }
            true if theme::hovers(hit) => Style::new(),
            true => Style::new().fg(MUTED),
            false if index == active => (Style::new().fg(theme::accent()))
                .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
            false => Style::new().fg(Color::Gray),
        };
        spans.push(Span::styled(format!(" {title} "), style));
        if let Some(mark) = mark(index) {
            spans.push(Span::styled(mark.content.clone(), style.patch(mark.style)));
            spans.push(Span::styled(" ", style));
        }
        hits.push((index, hit));
        x += width;
    }
    if end < titles.len() && x < area.right() {
        spans.push(Span::styled(MORE, more));
        hits.push((end, Rect::new(x, area.y, 1, 1)));
    }
    (Line::from(spans), TabHits(hits))
}

const MORE: &str = "…";

/// Draws a pane's actions at the right of one row, `area`, each its key in the accent color and
/// then its name, as many as fit. When some don't, a … ends the row and stands for them: its hit
/// is `titles.len()`, and the hits before it are the first actions, in order. In the window
/// they're buttons, whose keys the footer has while the mouse is over one.
pub fn draw_actions(frame: &mut Frame, titles: &[&str], area: Rect) -> TabHits {
    let buttons: Vec<String> = (titles.iter())
        .map(|title| {
            format!(
                " {} ",
                title.split_once(' ').map_or(*title, |(_, label)| label)
            )
        })
        .collect();
    let buttons: Vec<&str> = buttons.iter().map(String::as_str).collect();
    let glassy = theme::glassy();
    let (line, mut hits) = match glassy {
        true => action_row(&buttons, area, true),
        false => action_row(titles, area, false),
    };
    let aside = area.width.saturating_sub(line.width() as u16);
    hits.0.iter_mut().for_each(|(_, rect)| rect.x += aside);
    frame.render_widget(line.right_aligned(), area);
    for &(_, rect) in hits.0.iter().filter(|_| glassy) {
        theme::typed(Type::Middle, rect);
        if theme::hovers(rect) {
            theme::shape(Shape::Tint, Color::White, rect);
            frame
                .buffer_mut()
                .set_style(rect, Style::new().fg(Color::White));
        }
    }
    hits
}

/// The line of `titles` for [`draw_actions`] and where each is from the left of `area`: all of
/// each its name if they're `named` only.
fn action_row(titles: &[&str], area: Rect, named: bool) -> (Line<'static>, TabHits) {
    // A name alone has blanks around it.
    let gap: u16 = if named { 0 } else { 2 };
    let key_style = Style::new()
        .fg(theme::accent())
        .add_modifier(Modifier::BOLD);
    let label_style = Style::new().fg(Color::Gray);
    let widths: Vec<u16> = titles.iter().map(|title| title.width() as u16).collect();
    let all = widths.iter().sum::<u16>() + gap * (widths.len() as u16).saturating_sub(1);
    let room = if all <= area.width {
        area.width
    } else {
        area.width.saturating_sub(gap + MORE.width() as u16)
    };
    let (mut line, mut hits, mut end) = (Line::default(), Vec::new(), 0);
    for (index, (title, width)) in titles.iter().zip(widths).enumerate() {
        let x = if index == 0 { 0 } else { end + gap };
        if x + width > room {
            break;
        }
        if index > 0 {
            line.spans.push(Span::raw(" ".repeat(gap as usize)));
        }
        hits.push((index, Rect::new(area.x + x, area.y, width, 1)));
        if named {
            line.spans.push(Span::styled((*title).to_owned(), MUTED));
        } else {
            let (key, label) = title.split_once(' ').unwrap_or((title, ""));
            line.spans.push(Span::styled(key.to_owned(), key_style));
            line.spans
                .push(Span::styled(format!(" {label}"), label_style));
        }
        end = x + width;
    }
    if hits.len() < titles.len() {
        let x = if hits.is_empty() { 0 } else { end + gap };
        line.spans.push(Span::raw(" ".repeat((x - end) as usize)));
        let more = if named {
            Style::new().fg(MUTED)
        } else {
            key_style
        };
        line.spans.push(Span::styled(MORE, more));
        // The space before it takes clicks too, so it isn't a one-cell target.
        let left = x.saturating_sub(1).max(end);
        hits.push((
            titles.len(),
            Rect::new(area.x + left, area.y, x + 1 - left, 1),
        ));
    }
    (line, TabHits(hits))
}

/// Draws a button with `label` in its middle: all in `color`, or without one a quiet one.
pub fn button(frame: &mut Frame, area: Rect, label: Line, color: Option<Color>) {
    let glassy = theme::glassy();
    let style = match color {
        Some(color) if glassy => {
            theme::shape(Shape::Solid, color, area);
            // Not `Black`, which is a gray in bold.
            Style::new().fg(Color::Rgb(11, 13, 17)).bold()
        }
        Some(color) => Style::new().fg(Color::Black).bg(color).bold(),
        None if glassy => {
            theme::shape(Shape::Tint, MUTED, area);
            Style::new()
        }
        None => Style::new().bg(theme::ground(None, FIELD)),
    };
    if theme::hovers(area) {
        theme::shape(Shape::Tint, Color::White, area);
    }
    frame.buffer_mut().set_style(area, style);
    let middle = Rect {
        y: area.y + area.height.saturating_sub(1) / 2,
        height: area.height.min(1),
        ..area
    };
    theme::typed(Type::Middle, middle);
    frame.render_widget(label.centered(), middle);
}

/// How far a field's and a quiet button's ground is from the theme's background to its text.
const FIELD: f32 = 0.12;

/// Draws the box of a field at `area`, its edge lit if it's typed in. Returns where its text goes.
pub fn field(frame: &mut Frame, area: Rect, typed: bool) -> Rect {
    let edge = if typed {
        theme::accent()
    } else {
        Color::DarkGray
    };
    match theme::glassy() {
        true => theme::shape(Shape::Field, edge, area),
        false => {
            let ground = Style::new().bg(theme::ground(None, FIELD));
            frame.buffer_mut().set_style(area, ground);
        }
    }
    let inside = area.inner(Margin::new(1, 0));
    theme::typed(Type::Left, inside);
    inside
}

/// Draws choices side by side from the left of `area`, the `chosen` one lit, on as many rows as
/// it has. Returns where each is.
pub fn chips(frame: &mut Frame, area: Rect, titles: &[&str], chosen: Option<usize>) -> TabHits {
    let mut hits = Vec::new();
    let (mut x, mut y) = (area.x, area.y);
    for (at, title) in titles.iter().enumerate() {
        let width = title.width() as u16 + 2;
        if x + width > area.right() && x > area.x {
            (x, y) = (area.x, y + 1);
        }
        let chip = Rect::new(x, y, width, 1).intersection(area);
        x += width + 1;
        if chip.is_empty() {
            continue;
        }
        let on = chosen == Some(at);
        let color = if on { theme::accent() } else { MUTED };
        let style = match (theme::glassy(), on) {
            (true, _) => {
                theme::shape(Shape::Tint, color, chip);
                Style::new().fg(if on { color } else { Color::Reset })
            }
            (false, true) => theme::selected().fg(color).bold(),
            (false, false) => Style::new().fg(Color::Gray),
        };
        if theme::hovers(chip) {
            theme::shape(Shape::Tint, Color::White, chip);
        }
        theme::typed(Type::Middle, chip);
        frame.render_widget(Line::styled(format!(" {title} "), style), chip);
        hits.push((at, chip));
    }
    TabHits(hits)
}

/// How many rows of `width` [`chips`] of `titles` take.
pub fn chip_rows(titles: &[&str], width: u16) -> u16 {
    let (mut x, mut rows) = (0, 1);
    for title in titles {
        let wide = title.width() as u16 + 2;
        if x + wide > width && x > 0 {
            (x, rows) = (0, rows + 1);
        }
        x += wide + 1;
    }
    rows
}

/// Draws `line` as large as `area` is high in the window, from its left, and on its first row
/// elsewhere.
pub fn big(frame: &mut Frame, area: Rect, line: Line) {
    if area.height > 1 {
        theme::typed(Type::Big, area);
    }
    frame.render_widget(
        line,
        Rect {
            height: area.height.min(1),
            ..area
        },
    );
}

/// Marks the row `down` rows into `area` as a pane's selected one: on a lighter ground, and after
/// a line in the accent if the keys go to it and there's room for one.
pub fn select(buffer: &mut Buffer, area: Rect, down: usize, focused: bool) {
    let Some(y) = mark_row(buffer, area, down, theme::selected()) else {
        return;
    };
    let before = (area.x.checked_sub(1)).and_then(|x| buffer.cell_mut((x, y)));
    if let Some(cell) = before.filter(|cell| focused && cell.symbol() == " ") {
        cell.set_symbol("▐").set_fg(theme::accent());
    }
}

/// Puts the row `down` rows into `area` in `style`, but for what's on a ground of its own. Returns
/// which row of the screen that is.
pub fn mark_row(buffer: &mut Buffer, area: Rect, down: usize, style: Style) -> Option<u16> {
    let down = u16::try_from(down).ok().filter(|at| *at < area.height)?;
    let y = area.y + down;
    for x in area.left()..area.right() {
        // A popup's own is black, but in the Quantika window.
        if let Some(cell) = buffer.cell_mut((x, y))
            && matches!(cell.bg, Color::Reset | Color::Black)
        {
            cell.set_style(style);
        }
    }
    Some(y)
}

pub fn block(title: impl Into<Line<'static>>) -> Block<'static> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(MUTED))
        .title(title)
}

/// Whether `cell` starts with one of the letters flags are spelled with, two each.
fn flag_letter(cell: &ratatui::buffer::Cell) -> bool {
    (cell.symbol()).starts_with(|c: char| ('\u{1F1E6}'..='\u{1F1FF}').contains(&c))
}

/// Marks each flag's second cell, which ratatui otherwise takes for a blank one: a terminal that
/// keeps one of a flag's two letters in each of its cells, as Quantika's window does, is then sent
/// that cell again once the flag is gone, or it would go on drawing a lone letter.
pub fn mark_flags(buffer: &mut Buffer) {
    for at in 1..buffer.content.len() {
        if flag_letter(&buffer.content[at - 1]) {
            buffer.content[at].set_diff_option(CellDiffOption::Skip);
        }
    }
}

/// Puts the flags in `area` in their first cell whole, where a program's terminal keeps a letter in
/// each: that's how ratatui draws one, and what [`mark_flags`] counts on.
pub fn join_flags(buffer: &mut Buffer, area: Rect) {
    let area = area.intersection(buffer.area);
    for y in area.top()..area.bottom() {
        let mut x = area.left();
        while x + 1 < area.right() {
            if flag_letter(&buffer[(x, y)]) && flag_letter(&buffer[(x + 1, y)]) {
                let flag = [buffer[(x, y)].symbol(), buffer[(x + 1, y)].symbol()].concat();
                buffer[(x, y)].set_symbol(&flag);
                buffer[(x + 1, y)].set_symbol(" ");
                x += 1;
            }
            x += 1;
        }
    }
}

/// Has every cell in `area` written each frame, as a popup's over a picture, whose marks the
/// Quantika window keeps under it. Not a picture's own cells: their option says how wide their
/// escape is, or that it covers them, and without it ratatui skips as many cells as the escape
/// has characters.
pub fn write_always(buffer: &mut Buffer, area: Rect) {
    for position in area.positions() {
        if let Some(cell) = buffer.cell_mut(position)
            && cell.diff_option == CellDiffOption::None
        {
            cell.set_diff_option(CellDiffOption::AlwaysUpdate);
        }
    }
}

pub fn direction_color(change: f64) -> Color {
    if change > 0.0 {
        RISE
    } else if change < 0.0 {
        FALL
    } else {
        MUTED
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flag_s_second_cell_is_sent_again_once_the_flag_is_gone() {
        let area = Rect::new(0, 0, 6, 1);
        let mut flag = Buffer::empty(area);
        flag.set_string(0, 0, "🇯🇵 JP", Style::new());
        mark_flags(&mut flag);
        let blank = Buffer::empty(area);
        let sent: Vec<u16> = flag.diff(&blank).iter().map(|(x, _, _)| *x).collect();
        assert!(sent.starts_with(&[0, 1]), "{sent:?}");
        // Nor is it sent while the flag stays.
        let mut again = flag.clone();
        mark_flags(&mut again);
        assert!(flag.diff(&again).is_empty());
    }

    #[test]
    fn a_popup_written_each_frame_keeps_its_pictures_one_cell_wide() {
        let area = Rect::new(0, 0, 8, 2);
        let mut popup = Buffer::empty(area);
        // A picture at the top left, as ratatui-image leaves one, and a word after it.
        let width = CellDiffOption::ForcedWidth(std::num::NonZeroU16::MIN);
        popup[(0, 0)]
            .set_symbol("\x1b]1337;File=:AAAA\x07")
            .set_diff_option(width);
        popup[(1, 0)].set_diff_option(CellDiffOption::Skip);
        popup.set_string(2, 0, "Chart", Style::new());
        write_always(&mut popup, area);
        // Sent though nothing changed: every cell but the picture's, which stays as it was.
        let sent: Vec<(u16, u16)> = (popup.diff(&popup.clone()).iter())
            .map(|(x, y, _)| (*x, *y))
            .collect();
        let rest: Vec<(u16, u16)> = (2..8)
            .map(|x| (x, 0))
            .chain((0..8).map(|x| (x, 1)))
            .collect();
        assert_eq!(sent, rest);
    }

    #[test]
    fn a_selected_row_keeps_its_colors_and_has_a_line_while_the_keys_go_to_it() {
        let screen = Rect::new(0, 0, 9, 3);
        let area = Rect::new(1, 0, 8, 3);
        let mut buffer = Buffer::empty(screen);
        buffer.set_string(1, 1, "SPY", Style::new());
        buffer.set_string(5, 1, "▲1%", Style::new().fg(RISE));
        buffer.set_string(8, 1, "■", Style::new().bg(Color::Red));
        let plain = buffer.clone();
        select(&mut buffer, area, 1, false);
        assert_eq!(buffer[(5, 1)].fg, RISE);
        assert_eq!(buffer[(8, 1)].bg, Color::Red, "a ground of its own stays");
        assert_ne!(buffer[(1, 1)], plain[(1, 1)]);
        assert_eq!(buffer[(0, 1)].symbol(), " ");
        select(&mut buffer, area, 1, true);
        assert_eq!(buffer[(0, 1)].symbol(), "▐");
        // Neither another row nor one that isn't on the screen.
        assert_eq!(buffer[(1, 0)], plain[(1, 0)]);
        for down in [3, usize::MAX] {
            let mut none = plain.clone();
            select(&mut none, area, down, true);
            assert_eq!(none, plain, "{down} rows down");
        }
    }

    #[test]
    fn a_narrow_table_drops_columns_and_never_cuts_a_number() {
        let right = |text: &'static str| Cell::from(Line::from(text).right_aligned());
        let screen = |width: u16| {
            let columns = vec![
                (Cell::from("name"), Constraint::Min(6), 0),
                (right("price"), Constraint::Length(9), 2),
                (right("change"), Constraint::Length(7), 1),
                (Cell::from("open"), Constraint::Length(4), 3),
            ];
            let rows = vec![vec![
                "SP500".into(),
                right("61,438.76"),
                right("+12.34%"),
                "yes".into(),
            ]];
            let backend = ratatui::backend::TestBackend::new(width, 2);
            let mut terminal = ratatui::Terminal::new(backend).unwrap();
            let table = table(Rect::new(0, 0, width, 2), columns, rows);
            terminal
                .draw(|frame| frame.render_widget(table, frame.area()))
                .unwrap();
            let buffer = terminal.backend().buffer();
            (0..width)
                .map(|x| buffer[(x, 1)].symbol())
                .collect::<String>()
        };
        assert_eq!(screen(29), "SP500  61,438.76 +12.34% yes ");
        assert_eq!(
            screen(24),
            "SP500  61,438.76 +12.34%",
            "no room for the last"
        );
        assert_eq!(screen(20), "SP500   +12.34% yes ", "the price goes first");
        for width in 1..40 {
            let row = screen(width);
            assert_eq!(
                row.contains("438"),
                row.contains("61,438.76"),
                "{width}: {row}"
            );
            assert_eq!(
                row.contains("34%"),
                row.contains("+12.34%"),
                "{width}: {row}"
            );
        }
    }
}
