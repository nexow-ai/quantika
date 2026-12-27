//! The grid that asks what a pane shows: a card for each of [`KINDS`], for each of Quantika's
//! tools and for each of the project's widgets, with its icon, its name and what it's for, in
//! sections by what they're for.

use std::collections::HashMap;
use std::ops::Range;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::Frame;
use ratatui::layout::{Rect, Size};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Paragraph, Wrap};

use crate::layout::PaneId;
use crate::media::{self, Shown};
use crate::modal::{draw_frame, popup_block, rank};
use crate::panes::{KINDS, Kind};
use crate::theme::{self, MUTED};
use crate::tools::{TOOLS, Tool};
use crate::ui::TabHits;

/// The narrowest and widest a card gets, with its border: five fit in 174 columns.
const CARD_WIDTH: (u16, u16) = (34, 40);
/// A card's rows: its name on its top border, its icon and what it's for, its bottom border.
const CARD_HEIGHT: u16 = 4;
/// The most cards in a row.
const COLUMNS: u16 = 5;
/// An icon's cells, about square, and the column after it.
const ICON: Size = Size::new(4, 2);
/// A section's icon, at the start of its title.
const SECTION_ICON: Size = Size::new(2, 1);

/// A section of the grid: its name, its icon, drawn as the kinds' are, a glyph in its place where
/// the terminal draws no pictures, and its kinds, in order.
struct Section {
    name: &'static str,
    glyph: &'static str,
    icon: &'static str,
    kinds: &'static [&'static str],
}

const SECTIONS: [Section; 7] = [
    Section {
        name: "Markets",
        glyph: "↗",
        icon: r#"<path d="M22 7l-8.5 8.5-5-5L2 17"/><path d="M16 7h6v6"/>"#,
        kinds: &[
            "chart",
            "watchlist",
            "markets",
            "surface",
            "options",
            "tape",
            "book",
            "liquidity",
            "footprint",
            "correlation",
            "basket",
            "charts",
            "signals",
        ],
    },
    Section {
        name: "Crypto",
        glyph: "₿",
        icon: r#"<circle cx="12" cy="12" r="9"/><path d="M9.5 7.5h3.8a2 2 0 0 1 0 4H9.5zM9.5 11.5h4.3a2 2 0 0 1 0 4H9.5zM9.5 7.5v8M11 6v1.5M11 15.5V17"/>"#,
        kinds: &[],
    },
    Section {
        name: "Macro",
        glyph: "⌂",
        icon: r#"<path d="M3 21h18"/><path d="M6 17v-6M10 17v-6M14 17v-6M18 17v-6"/><path d="M12 3l9 5H3z"/>"#,
        kinds: &["economy", "calendar", "news", "globe", "country"],
    },
    Section {
        name: "Research",
        glyph: "∿",
        icon: r#"<path d="M9 3h6"/><path d="M10 3v6l-5.4 9.5A2 2 0 0 0 6.3 21.5h11.4a2 2 0 0 0 1.7-3L14 9V3"/><path d="M7.5 15h9"/>"#,
        kinds: &[
            "strategies",
            "backtest",
            "sweep",
            "monte-carlo",
            "runs",
            "replay",
            "data",
        ],
    },
    Section {
        name: "Trading",
        glyph: "ϟ",
        icon: r#"<path d="M13 2L4 14h7l-1 8 9-12h-7z"/>"#,
        kinds: &["ticket", "account", "live", "portfolio", "alerts"],
    },
    Section {
        name: "Agents",
        glyph: "✦",
        icon: r#"<path d="M12 3l1.9 5.1L19 10l-5.1 1.9L12 17l-1.9-5.1L5 10l5.1-1.9z"/><path d="M19 15l.8 2.2L22 18l-2.2.8L19 21l-.8-2.2L16 18l2.2-.8z"/>"#,
        kinds: &["agent", "kwami", "terminal"],
    },
    Section {
        name: "Apps & widgets",
        glyph: "▦",
        icon: r#"<rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/><rect x="14" y="14" width="7" height="7" rx="1.5"/>"#,
        kinds: &["whatsapp", "browser", "vpn", "projects", "system", "widget"],
    },
];

/// The section, and the place in it, of `card`: the project's widgets are where the widget kind
/// is, a tool after the kinds of its desk's section, and a kind no section lists goes last, in
/// the last.
fn place(card: &Card) -> (usize, usize) {
    let key = match card {
        Card::Kind(kind) => kind.key,
        Card::Widget { .. } => "widget",
        Card::Tool(tool) => {
            let at = SECTIONS
                .iter()
                .position(|section| section.name == tool.desk);
            let nth = TOOLS
                .iter()
                .position(|one| one.name == tool.name)
                .unwrap_or(0);
            return at.map_or((SECTIONS.len() - 1, usize::MAX), |at| {
                (at, SECTIONS[at].kinds.len() + nth)
            });
        }
    };
    (SECTIONS.iter().enumerate())
        .find_map(|(at, section)| Some((at, section.kinds.iter().position(|&k| k == key)?)))
        .unwrap_or((SECTIONS.len() - 1, usize::MAX))
}

/// `items` in their sections, by their places in them.
fn sectioned(items: &[Card]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by_key(|&at| place(&items[at]));
    order
}

/// A row of the grid: a section's title, or cards, by their positions in what's shown.
enum Row {
    Title(usize),
    Cards(Range<usize>),
}

impl Row {
    fn height(&self) -> u16 {
        match self {
            Row::Title(_) => 1,
            Row::Cards(_) => CARD_HEIGHT,
        }
    }
}

/// The rows of `shown`'s cards, `columns` to a row: under their sections' titles when
/// `in_sections`, each section's starting a row of its own.
fn rows(items: &[Card], shown: &[usize], in_sections: bool, columns: usize) -> Vec<Row> {
    let mut rows = Vec::new();
    let mut at = 0;
    while at < shown.len() {
        let end = match in_sections {
            true => {
                let section = place(&items[shown[at]]).0;
                rows.push(Row::Title(section));
                let same = shown[at..]
                    .iter()
                    .take_while(|&&item| place(&items[item]).0 == section);
                at + same.count()
            }
            false => shown.len(),
        };
        while at < end {
            let next = (at + columns.max(1)).min(end);
            rows.push(Row::Cards(at..next));
            at = next;
        }
    }
    rows
}

/// What a key or click did to the grid.
pub enum Outcome {
    None,
    Cancel,
    Pick(&'static Kind),
    /// One of the project's widgets, by name.
    Widget(String),
    /// One of Quantika's tools, by name.
    Tool(&'static str),
}

/// A card: a kind of pane, one of the project's widgets, which draws as the widget kind, or one
/// of Quantika's tools, which draws as its section.
enum Card {
    Kind(&'static Kind),
    Widget {
        name: String,
        title: String,
        about: String,
    },
    Tool(&'static Tool),
}

impl Card {
    fn name(&self) -> &str {
        match self {
            Card::Kind(kind) => kind.name,
            Card::Widget { title, .. } => title,
            Card::Tool(tool) => tool.title,
        }
    }

    fn about(&self) -> &str {
        match self {
            Card::Kind(kind) => kind.about,
            Card::Widget { about, .. } => about,
            Card::Tool(tool) => tool.about,
        }
    }

    /// Its icon, and its glyph where the terminal draws no pictures.
    fn look(&self) -> (&'static str, &'static str) {
        let widget = || KINDS.iter().find(|kind| kind.key == "widget");
        match self {
            Card::Kind(kind) => (kind.icon, kind.glyph),
            Card::Widget { .. } => widget().map_or(("", "▦"), |kind| (kind.icon, kind.glyph)),
            Card::Tool(_) => {
                let section = &SECTIONS[place(self).0];
                (section.icon, section.glyph)
            }
        }
    }
}

pub struct Grid {
    /// The pane it's for, and whether that was split off just now, to close if nothing's picked.
    pub pane: PaneId,
    pub fresh: bool,
    filter: String,
    items: Vec<Card>,
    /// Indexes into `items` that match the filter, best first, and the one selected of them.
    shown: Vec<usize>,
    selected: usize,
    /// How many cards a row had, and where each was, from the last draw.
    columns: usize,
    cards: TabHits,
    /// The first of the rows' lines in sight.
    scroll: u16,
    icons: HashMap<usize, Option<Shown>>,
    section_icons: HashMap<usize, Option<Shown>>,
}

impl Grid {
    /// The grid for pane `pane`, with the project's `widgets` by name, title and what each is
    /// about after the kinds. The widget kind is one only while the project has none.
    pub fn new(pane: PaneId, fresh: bool, widgets: Vec<(String, String, String)>) -> Grid {
        let none = widgets.is_empty();
        let kinds = (KINDS.iter())
            .filter(|kind| kind.key != "widget" || none)
            .map(Card::Kind);
        let widgets =
            (widgets.into_iter()).map(|(name, title, about)| Card::Widget { name, title, about });
        let tools = TOOLS.iter().map(Card::Tool);
        let items: Vec<Card> = kinds.chain(tools).chain(widgets).collect();
        Grid {
            pane,
            fresh,
            filter: String::new(),
            shown: sectioned(&items),
            items,
            selected: 0,
            columns: 1,
            cards: TabHits::default(),
            scroll: 0,
            icons: HashMap::new(),
            section_icons: HashMap::new(),
        }
    }

    fn rows(&self) -> Vec<Row> {
        rows(
            &self.items,
            &self.shown,
            self.filter.is_empty(),
            self.columns,
        )
    }

    /// To the row of cards above or below, `by` rows, as near the same column as it has.
    fn vertical(&mut self, by: isize) {
        let rows: Vec<Range<usize>> = (self.rows().into_iter())
            .filter_map(|row| match row {
                Row::Cards(cards) => Some(cards),
                Row::Title(_) => None,
            })
            .collect();
        let Some(now) = rows.iter().position(|cards| cards.contains(&self.selected)) else {
            return;
        };
        if let Some(next) = now.checked_add_signed(by).and_then(|at| rows.get(at)) {
            let column = self.selected - rows[now].start;
            self.selected = (next.start + column).min(next.end - 1);
        }
    }

    fn pick(&self) -> Outcome {
        match self.shown.get(self.selected).map(|&at| &self.items[at]) {
            None => Outcome::None,
            Some(Card::Kind(kind)) => Outcome::Pick(kind),
            Some(Card::Widget { name, .. }) => Outcome::Widget(name.clone()),
            Some(Card::Tool(tool)) => Outcome::Tool(tool.name),
        }
    }

    /// To the first card of the next section, or of the one before, of those shown in their
    /// sections.
    fn section(&mut self, next: bool) {
        let section = |at: usize| place(&self.items[self.shown[at]]).0;
        if self.selected >= self.shown.len() {
            return;
        }
        let now = section(self.selected);
        let first = match next {
            true => (0..self.shown.len()).find(|&at| section(at) > now),
            false => (0..self.selected)
                .rev()
                .find(|&at| section(at) < now)
                .map(|last| {
                    let before = section(last);
                    (0..=last).find(|&at| section(at) == before).unwrap_or(last)
                }),
        };
        if let Some(first) = first {
            self.selected = first;
        }
    }

    /// Shows the options `text` matches, best first: by name, or if none does, by what they're
    /// for. With no text, all of them, in their sections.
    fn set_filter(&mut self, text: String) {
        if text.is_empty() {
            (self.shown, self.filter, self.selected) = (sectioned(&self.items), text, 0);
            return;
        }
        let by = |item: &dyn Fn(&Card) -> &str| {
            let items: Vec<String> = self
                .items
                .iter()
                .map(|card| item(card).to_owned())
                .collect();
            rank(&items, &text)
        };
        self.shown = by(&|card| card.name());
        // A section's name that no card's matches: its cards.
        let named = SECTIONS
            .iter()
            .position(|s| s.name.eq_ignore_ascii_case(text.trim()));
        if let Some(named) = named.filter(|_| self.shown.is_empty()) {
            self.shown = sectioned(&self.items);
            self.shown.retain(|&at| place(&self.items[at]).0 == named);
        }
        if self.shown.is_empty() {
            self.shown = by(&|card| card.about());
        }
        (self.filter, self.selected) = (text, 0);
    }

    pub fn paste(&mut self, text: &str) {
        let text = text.replace(['\r', '\n'], " ");
        self.set_filter(format!("{}{text}", self.filter));
    }

    fn step(&mut self, by: isize) {
        let last = self.shown.len().saturating_sub(1);
        self.selected = self.selected.saturating_add_signed(by).min(last);
    }

    pub fn on_key(&mut self, key: KeyEvent) -> Outcome {
        match key.code {
            KeyCode::Esc => return Outcome::Cancel,
            KeyCode::Enter => return self.pick(),
            KeyCode::Left => self.step(-1),
            KeyCode::Right => self.step(1),
            KeyCode::Up => self.vertical(-1),
            KeyCode::Down => self.vertical(1),
            KeyCode::Home => self.selected = 0,
            KeyCode::End => self.step(isize::MAX),
            KeyCode::PageUp => self.vertical(-4),
            KeyCode::PageDown => self.vertical(4),
            KeyCode::Tab if self.filter.is_empty() => self.section(true),
            KeyCode::BackTab if self.filter.is_empty() => self.section(false),
            // Before any filter, as kalipso's Alt+T 1, 2 and 3: a terminal, an agent, a VPN.
            KeyCode::Char(digit @ '1'..='3') if self.filter.is_empty() => {
                let key = ["terminal", "agent", "vpn"][digit as usize - '1' as usize];
                if let Some(kind) = crate::panes::kind(key) {
                    return Outcome::Pick(kind);
                }
            }
            KeyCode::Backspace => {
                let mut text = std::mem::take(&mut self.filter);
                text.pop();
                self.set_filter(text);
            }
            KeyCode::Char(c)
                if !(key.modifiers).intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                self.set_filter(format!("{}{c}", self.filter));
            }
            _ => {}
        }
        Outcome::None
    }

    /// The mouse selects the card it's over, and a click picks it.
    pub fn on_mouse(&mut self, mouse: MouseEvent) -> Outcome {
        let card = self.cards.at(mouse.column, mouse.row);
        match mouse.kind {
            MouseEventKind::ScrollUp => return self.on_key(KeyCode::Up.into()),
            MouseEventKind::ScrollDown => return self.on_key(KeyCode::Down.into()),
            MouseEventKind::Moved => self.selected = card.unwrap_or(self.selected),
            MouseEventKind::Down(MouseButton::Left) if card.is_some() => {
                self.selected = card.unwrap_or(self.selected);
                return self.pick();
            }
            _ => {}
        }
        Outcome::None
    }

    /// Draws it in the middle of the screen. Returns where it is.
    pub fn draw(&mut self, frame: &mut Frame) -> Rect {
        let screen = frame.area();
        (frame.buffer_mut()).set_style(screen, Style::new().add_modifier(Modifier::DIM));
        // Inside the border, and a column more on each side.
        let room = screen.width.saturating_sub(4);
        let columns = (room / CARD_WIDTH.0).clamp(1, COLUMNS);
        let card = (room / columns).min(CARD_WIDTH.1);
        // As tall as every option needs in their sections, so it doesn't jump as the filter narrows
        // them, but two rows short of the screen's top and bottom: the tabs, the pane's title and
        // the footer stay in sight, and the cards scroll.
        let all = rows(
            &self.items,
            &sectioned(&self.items),
            true,
            usize::from(columns),
        );
        let lines: u16 = all.iter().map(Row::height).sum();
        let most = screen.height.saturating_sub(4).max(CARD_HEIGHT + 2);
        let (width, height) = (
            (columns * card + 4).min(screen.width),
            (lines + 2).min(most).min(screen.height),
        );
        let area = Rect::new(
            screen.x + (screen.width - width) / 2,
            screen.y + (screen.height - height) / 2,
            width,
            height,
        );
        let title = match self.filter.as_str() {
            "" => "What should this pane show?".to_owned(),
            typed => format!("What should this pane show? {typed}"),
        };
        let mut hints = vec![Span::raw(" ")];
        let cancel = if self.fresh {
            "undo the split"
        } else {
            "close"
        };
        let keys = [
            ("type", "filter"),
            ("Tab", "section"),
            ("Enter", "choose"),
            ("Esc", cancel),
        ];
        // Sections are steps only while they show.
        let keys = keys
            .into_iter()
            .filter(|&(key, _)| key != "Tab" || self.filter.is_empty());
        for (key, what) in keys {
            let style = Style::new()
                .fg(theme::accent())
                .add_modifier(Modifier::BOLD);
            hints.push(Span::styled(key, style));
            hints.push(Span::raw(format!(" {what}  ")));
        }
        let block = popup_block(&title).title_bottom(Line::from(hints).right_aligned());
        let inner = block.inner(area);
        draw_frame(frame, block, area);
        (self.columns, self.cards) = (usize::from(columns), TabHits::default());
        if self.shown.is_empty() {
            let none = Paragraph::new(" Nothing matches").style(Style::new().fg(MUTED));
            frame.render_widget(none, inner);
        }
        let rows = self.rows();
        let starts: Vec<u16> = (rows.iter())
            .scan(0, |line, row| {
                let start = *line;
                *line += row.height();
                Some(start)
            })
            .collect();
        // The selected card's row in sight, with its section's title when it's under it, the
        // rows' tops at the top.
        let selected = rows
            .iter()
            .position(|row| matches!(row, Row::Cards(cards) if cards.contains(&self.selected)));
        if let Some(at) = selected {
            let titled = at > 0 && matches!(rows[at - 1], Row::Title(_));
            let from = starts[at - usize::from(titled)];
            let to = starts[at] + CARD_HEIGHT;
            if from < self.scroll {
                self.scroll = from;
            } else if to > self.scroll + inner.height {
                let first = starts.iter().find(|&&start| start + inner.height >= to);
                self.scroll = first.copied().unwrap_or(starts[at]);
            }
        }
        if starts.last().is_none_or(|&last| last < self.scroll) {
            self.scroll = 0;
        }
        for (row, &start) in rows.iter().zip(&starts) {
            let Some(y) = start.checked_sub(self.scroll) else {
                continue;
            };
            if y >= inner.height {
                break;
            }
            match row {
                Row::Title(section) => {
                    let line =
                        Rect::new(inner.x + 1, inner.y + y, inner.width.saturating_sub(2), 1);
                    self.draw_title(frame, line.intersection(inner), *section);
                }
                Row::Cards(cards) => {
                    for at in cards.clone() {
                        let column = (at - cards.start) as u16;
                        let rect =
                            Rect::new(inner.x + 1 + column * card, inner.y + y, card, CARD_HEIGHT)
                                .intersection(inner);
                        let item = self.shown[at];
                        let icon = (self.icons.entry(item))
                            .or_insert_with(|| icon(self.items[item].look().0));
                        draw_card(frame, rect, &self.items[item], icon, at == self.selected);
                        self.cards.0.push((at, rect));
                    }
                }
            }
        }
        area
    }

    /// A section's title: its icon, its name, how many of its cards are shown, and a rule.
    fn draw_title(&mut self, frame: &mut Frame, area: Rect, at: usize) {
        let section = &SECTIONS[at];
        let accent = Style::new().fg(theme::accent());
        let picture = Rect {
            width: SECTION_ICON.width.min(area.width),
            ..area
        };
        let icon = (self.section_icons.entry(at)).or_insert_with(|| {
            (media::pixels())
                .then(|| media::svg(&svg(section.icon, &accent_hex()), SECTION_ICON).ok())
                .flatten()
        });
        match icon {
            Some(icon) => media::draw(frame, picture, icon),
            None => frame.render_widget(Line::styled(section.glyph, accent), picture),
        }
        let count = (self.shown.iter())
            .filter(|&&item| place(&self.items[item]).0 == at)
            .count();
        let name = section.name.to_uppercase();
        let used = name.chars().count() + count.to_string().len() + 2;
        let rule =
            usize::from(area.width).saturating_sub(usize::from(SECTION_ICON.width) + 2 + used);
        let text = Rect {
            x: area.x + SECTION_ICON.width + 1,
            width: area.width.saturating_sub(SECTION_ICON.width + 1),
            ..area
        };
        let line = Line::from(vec![
            Span::styled(name, accent.add_modifier(Modifier::BOLD)),
            Span::styled(format!(" {count} "), Style::new().fg(MUTED)),
            Span::styled("─".repeat(rule), Style::new().fg(Color::DarkGray)),
        ]);
        frame.render_widget(line, text);
    }
}

/// A card: its name on its top border, its icon and what it's for inside. The selected one is
/// glass in Quantika's window, its edge glowing.
fn draw_card(frame: &mut Frame, area: Rect, card: &Card, icon: &mut Option<Shown>, selected: bool) {
    let accent = Style::new().fg(theme::accent());
    let (edge, name) = match selected {
        true => (accent, accent.add_modifier(Modifier::BOLD)),
        // The text's own color: the title would take the edge's gray.
        false => (
            Style::new().fg(Color::DarkGray),
            Style::new().fg(Color::Reset).add_modifier(Modifier::BOLD),
        ),
    };
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(edge)
        .title(Span::styled(format!(" {} ", card.name()), name));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if selected && area.width > 1 && area.height > 1 {
        theme::panel(area);
    }
    let picture = Rect {
        x: inner.x + 1,
        width: ICON.width,
        height: ICON.height,
        ..inner
    }
    .intersection(inner);
    if picture.is_empty() {
        return;
    }
    match icon {
        Some(icon) => media::draw(frame, picture, icon),
        None => frame.render_widget(
            Paragraph::new(format!(" {}", card.look().1)).style(accent),
            picture,
        ),
    }
    let about = Rect {
        x: inner.x + ICON.width + 2,
        width: inner.width.saturating_sub(ICON.width + 2),
        ..inner
    };
    frame.render_widget(
        Paragraph::new(card.about())
            .style(Style::new().fg(MUTED))
            .wrap(Wrap { trim: true }),
        about,
    );
}

/// The accent, as SVG takes a color.
fn accent_hex() -> String {
    let [red, green, blue] = theme::pixel(theme::accent());
    format!("#{red:02x}{green:02x}{blue:02x}")
}

/// A card's icon, of SVG `shapes`, in the accent color, where the terminal draws pictures.
fn icon(shapes: &str) -> Option<Shown> {
    (media::pixels())
        .then(|| media::svg(&svg(shapes, &accent_hex()), ICON).ok())
        .flatten()
}

fn svg(shapes: &str, color: &str) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" color="{color}" stroke="{color}" fill="none" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">{shapes}</svg>"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(grid: &mut Grid, code: KeyCode) -> Option<String> {
        match grid.on_key(code.into()) {
            Outcome::Pick(kind) => Some(kind.key.to_owned()),
            Outcome::Widget(name) => Some(format!("widget {name}")),
            Outcome::Tool(name) => Some(format!("tool {name}")),
            _ => None,
        }
    }

    fn drawn(grid: &mut Grid, width: u16, height: u16) -> String {
        let backend = ratatui::backend::TestBackend::new(width, height);
        let mut terminal = ratatui::Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                grid.draw(frame);
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        (0..height)
            .map(|y| {
                (0..width)
                    .map(|x| buffer[(x, y)].symbol())
                    .collect::<String>()
                    + "\n"
            })
            .collect()
    }

    #[test]
    fn every_option_s_icon_draws_and_its_words_fit_the_narrowest_card() {
        for kind in KINDS {
            let picture = media::svg(&svg(kind.icon, "#aee2ff"), Size::new(8, 8));
            assert!(picture.is_ok(), "{}: {:?}", kind.key, picture.err());
            assert_eq!(kind.glyph.chars().count(), 1, "{}", kind.key);
            let mut grid = Grid::new(1, true, Vec::new());
            grid.set_filter(kind.name.to_owned());
            // One column of the narrowest cards.
            let screen = drawn(&mut grid, CARD_WIDTH.0 + 4, CARD_HEIGHT + 2);
            let last = kind.about.split_whitespace().last().unwrap();
            assert!(screen.contains(kind.name), "{screen}");
            assert!(screen.contains(last), "{} is cut:\n{screen}", kind.about);
        }
    }

    #[test]
    fn one_two_and_three_pick_a_terminal_an_agent_and_a_vpn_until_a_filter_is_typed() {
        for (digit, kind) in [('1', "terminal"), ('2', "agent"), ('3', "vpn")] {
            let mut grid = Grid::new(1, true, Vec::new());
            assert_eq!(
                press(&mut grid, KeyCode::Char(digit)).as_deref(),
                Some(kind)
            );
        }
        let mut grid = Grid::new(1, true, Vec::new());
        assert_eq!(press(&mut grid, KeyCode::Char('c')), None);
        assert_eq!(
            press(&mut grid, KeyCode::Char('1')),
            None,
            "a filter's digit"
        );
    }

    #[test]
    fn the_project_s_widgets_are_cards_after_the_kinds_in_place_of_the_widget_kind() {
        let widget =
            |name: &str, title: &str| (name.into(), title.into(), "The top 20 by volume".into());
        let widgets = vec![
            widget("crypto-heat", "Crypto returns"),
            widget("fx", "FX baskets"),
        ];
        let mut grid = Grid::new(1, true, widgets);
        assert_eq!(
            grid.items.len(),
            KINDS.len() + TOOLS.len() + 1,
            "both, and not the kind"
        );
        assert!(grid.items.iter().all(|card| card.name() != "Widget"));
        assert_eq!(grid.items.last().map(Card::name), Some("FX baskets"));
        grid.paste("crypto");
        let screen = drawn(&mut grid, 120, 40);
        assert!(screen.contains("Crypto returns"), "{screen}");
        assert!(screen.contains("The top 20 by volume"), "{screen}");
        assert_eq!(
            press(&mut grid, KeyCode::Enter).as_deref(),
            Some("widget crypto-heat")
        );
        // With none yet, the kind says what widgets are.
        let none = Grid::new(1, true, Vec::new());
        assert!(none.items.iter().any(|card| card.name() == "Widget"));
    }

    #[test]
    fn arrows_move_over_the_cards_and_typing_filters_them() {
        let mut grid = Grid::new(1, true, Vec::new());
        drawn(&mut grid, 120, 40);
        assert_eq!(grid.columns, 3);
        press(&mut grid, KeyCode::Right);
        press(&mut grid, KeyCode::Down);
        assert_eq!(grid.selected, 4);
        press(&mut grid, KeyCode::Up);
        press(&mut grid, KeyCode::Up);
        assert_eq!(grid.selected, 1, "the first row has none above");
        // Markets' fourteen cards fill four rows of three and one of two, and Crypto's one
        // starts another.
        press(&mut grid, KeyCode::Down);
        press(&mut grid, KeyCode::Down);
        assert_eq!(grid.selected, 7);
        press(&mut grid, KeyCode::Down);
        let name = |grid: &Grid| grid.items[grid.shown[grid.selected]].name().to_owned();
        assert_eq!(name(&grid), "Basket");
        press(&mut grid, KeyCode::Down);
        assert_eq!(grid.selected, 13);
        press(&mut grid, KeyCode::Down);
        assert_eq!(
            name(&grid),
            "Movers",
            "onto the shorter row, as near as it has"
        );
        press(&mut grid, KeyCode::Down);
        assert_eq!(name(&grid), "Economy");
        press(&mut grid, KeyCode::End);
        assert_eq!(grid.selected, grid.items.len() - 1);
        press(&mut grid, KeyCode::Down);
        assert_eq!(grid.selected, grid.items.len() - 1);
        grid.paste("watch");
        assert_eq!(
            press(&mut grid, KeyCode::Enter).as_deref(),
            Some("watchlist")
        );
        for _ in 0..5 {
            press(&mut grid, KeyCode::Backspace);
        }
        assert_eq!(grid.shown.len(), grid.items.len());
        grid.paste("zzz");
        assert_eq!(press(&mut grid, KeyCode::Enter), None, "nothing to pick");
        assert!(drawn(&mut grid, 120, 40).contains("Nothing matches"));
        assert!(matches!(grid.on_key(KeyCode::Esc.into()), Outcome::Cancel));
    }

    #[test]
    fn it_draws_at_any_size_with_the_selected_card_on_screen() {
        for (width, height) in [(1, 1), (20, 6), (40, 9), (80, 24), (200, 60)] {
            let mut grid = Grid::new(1, false, Vec::new());
            for _ in 0..KINDS.len() {
                drawn(&mut grid, width, height);
                if (width, height) != (1, 1) {
                    let selected = grid.cards.rect(grid.selected);
                    assert!(
                        selected.is_some_and(|rect| !rect.is_empty()),
                        "{width}×{height}"
                    );
                }
                press(&mut grid, KeyCode::Right);
            }
        }
    }

    #[test]
    fn a_click_picks_the_card_under_the_mouse() {
        let mut grid = Grid::new(1, true, Vec::new());
        drawn(&mut grid, 120, 40);
        let card = grid.cards.rect(4).unwrap();
        let mouse = |kind| MouseEvent {
            kind,
            column: card.x + 3,
            row: card.y + 1,
            modifiers: KeyModifiers::NONE,
        };
        grid.on_mouse(mouse(MouseEventKind::Moved));
        assert_eq!(grid.selected, 4);
        let picked = grid.on_mouse(mouse(MouseEventKind::Down(MouseButton::Left)));
        let Card::Kind(fifth) = &grid.items[grid.shown[4]] else {
            panic!("the fifth card is a kind's");
        };
        assert!(matches!(picked, Outcome::Pick(kind) if kind.key == fifth.key));
    }

    #[test]
    fn the_cards_are_in_sections_under_their_titles_until_a_filter_is_typed() {
        for kind in KINDS {
            let listed = SECTIONS
                .iter()
                .filter(|section| section.kinds.contains(&kind.key));
            assert_eq!(listed.count(), 1, "{} is in one section", kind.key);
        }
        for section in &SECTIONS {
            let picture = media::svg(&svg(section.icon, "#aee2ff"), Size::new(8, 8));
            assert!(picture.is_ok(), "{}: {:?}", section.name, picture.err());
            assert_eq!(section.glyph.chars().count(), 1, "{}", section.name);
        }
        let mut grid = Grid::new(1, true, Vec::new());
        let screen = drawn(&mut grid, 200, 60);
        for title in [
            "MARKETS 14",
            "CRYPTO 1",
            "MACRO 6",
            "RESEARCH 7",
            "TRADING 5",
            "AGENTS 3",
        ] {
            assert!(screen.contains(title), "{title}:\n{screen}");
        }
        let at = |text: &str| screen.find(text).unwrap();
        assert!(at("MARKETS") < at("Watchlist") && at("Watchlist") < at("MACRO"));
        assert!(at("MACRO") < at("Calendar") && at("Calendar") < at("RESEARCH"));
        grid.paste("cal");
        let screen = drawn(&mut grid, 200, 60);
        assert!(
            screen.contains("Calendar") && !screen.contains("MACRO"),
            "{screen}"
        );
        // A project's widgets are in the last section, where the widget kind would be.
        let widgets = vec![("fx".into(), "FX baskets".into(), "Majors".into())];
        let mut grid = Grid::new(1, true, widgets);
        let screen = drawn(&mut grid, 200, 60);
        assert!(
            at_of(&screen, "APPS & WIDGETS") < at_of(&screen, "FX baskets"),
            "{screen}"
        );
    }

    #[test]
    fn tools_are_cards_in_their_desks_and_tab_goes_from_section_to_section() {
        for tool in TOOLS {
            let named = SECTIONS.iter().filter(|section| section.name == tool.desk);
            assert_eq!(named.count(), 1, "{}'s desk is a section", tool.name);
        }
        let mut grid = Grid::new(1, true, Vec::new());
        let screen = drawn(&mut grid, 200, 60);
        assert!(
            at_of(&screen, "CRYPTO") < at_of(&screen, "Movers"),
            "{screen}"
        );
        assert!(
            at_of(&screen, "Movers") < at_of(&screen, "MACRO"),
            "{screen}"
        );
        let name = |grid: &Grid| grid.items[grid.shown[grid.selected]].name().to_owned();
        assert_eq!(name(&grid), "Chart");
        grid.on_key(KeyCode::Tab.into());
        assert_eq!(name(&grid), "Movers", "the Crypto section's first");
        grid.on_key(KeyCode::Tab.into());
        assert_eq!(name(&grid), "Economy");
        grid.on_key(KeyCode::BackTab.into());
        assert_eq!(name(&grid), "Movers");
        grid.on_key(KeyCode::BackTab.into());
        grid.on_key(KeyCode::BackTab.into());
        assert_eq!(name(&grid), "Chart", "no section before the first");
        grid.on_key(KeyCode::Tab.into());
        assert_eq!(press(&mut grid, KeyCode::Enter), Some("tool movers".into()));
        // A section's name shows its cards alone.
        grid.paste("crypto");
        assert_eq!(grid.shown.len(), 1);
        assert_eq!(name(&grid), "Movers");
    }

    fn at_of(screen: &str, text: &str) -> usize {
        screen
            .find(text)
            .unwrap_or_else(|| panic!("no {text} in:\n{screen}"))
    }
}
