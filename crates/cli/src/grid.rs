//! The grid that asks what a pane shows: a card for each of [`KINDS`], and for each of the
//! project's widgets, with its icon, its name and what it's for.

use std::collections::HashMap;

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
use crate::ui::TabHits;

/// The narrowest and widest a card gets, and its rows, with its border: five fit in 160 columns.
const CARD_WIDTH: (u16, u16) = (31, 40);
const CARD_HEIGHT: u16 = 5;
/// The most cards in a row.
const COLUMNS: u16 = 5;
/// An icon's cells, about square, and the column after it.
const ICON: Size = Size::new(4, 2);

/// What a key or click did to the grid.
pub enum Outcome {
    None,
    Cancel,
    Pick(&'static Kind),
    /// One of the project's widgets, by name.
    Widget(String),
}

/// A card: a kind of pane, or one of the project's widgets, which draws as the widget kind.
enum Card {
    Kind(&'static Kind),
    Widget {
        name: String,
        title: String,
        about: String,
    },
}

impl Card {
    fn name(&self) -> &str {
        match self {
            Card::Kind(kind) => kind.name,
            Card::Widget { title, .. } => title,
        }
    }

    fn about(&self) -> &str {
        match self {
            Card::Kind(kind) => kind.about,
            Card::Widget { about, .. } => about,
        }
    }

    /// The kind whose icon it has.
    fn kind(&self) -> &'static Kind {
        match self {
            Card::Kind(kind) => kind,
            Card::Widget { .. } => KINDS
                .iter()
                .find(|kind| kind.key == "widget")
                .unwrap_or(&KINDS[0]),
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
    icons: HashMap<usize, Option<Shown>>,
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
        let items: Vec<Card> = kinds.chain(widgets).collect();
        Grid {
            pane,
            fresh,
            filter: String::new(),
            shown: (0..items.len()).collect(),
            items,
            selected: 0,
            columns: 1,
            cards: TabHits::default(),
            icons: HashMap::new(),
        }
    }

    fn pick(&self) -> Outcome {
        match self.shown.get(self.selected).map(|&at| &self.items[at]) {
            None => Outcome::None,
            Some(Card::Kind(kind)) => Outcome::Pick(kind),
            Some(Card::Widget { name, .. }) => Outcome::Widget(name.clone()),
        }
    }

    /// Shows the options `text` matches: by name, or if none does, by what they're for.
    fn set_filter(&mut self, text: String) {
        let by = |item: &dyn Fn(&Card) -> &str| {
            let items: Vec<String> = self
                .items
                .iter()
                .map(|card| item(card).to_owned())
                .collect();
            rank(&items, &text)
        };
        self.shown = by(&|card| card.name());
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
        let row = self.columns as isize;
        match key.code {
            KeyCode::Esc => return Outcome::Cancel,
            KeyCode::Enter => return self.pick(),
            KeyCode::Left => self.step(-1),
            KeyCode::Right => self.step(1),
            // Up from the first row stays in it.
            KeyCode::Up if self.selected >= self.columns => self.step(-row),
            KeyCode::Down if self.selected + self.columns < self.shown.len() => self.step(row),
            // Onto a last row that's shorter.
            KeyCode::Down
                if self.selected / self.columns < (self.shown.len().max(1) - 1) / self.columns =>
            {
                self.step(isize::MAX);
            }
            KeyCode::Home => self.selected = 0,
            KeyCode::End => self.step(isize::MAX),
            // Before any filter, as kalipso's Alt+T 1, 2 and 3: a terminal, Claude Code, an agent.
            KeyCode::Char(digit @ '1'..='3') if self.filter.is_empty() => {
                let key = ["terminal", "claude", "agent"][digit as usize - '1' as usize];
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
        // As tall as every option needs, so it doesn't jump as the filter narrows them, but two
        // rows short of the screen's top and bottom: the tabs, the pane's title and the footer
        // stay in sight, and the cards scroll.
        let rows = (self.items.len() as u16).div_ceil(columns) * CARD_HEIGHT;
        let most = screen.height.saturating_sub(4).max(CARD_HEIGHT + 2);
        let (width, height) = (
            (columns * card + 4).min(screen.width),
            (rows + 2).min(most).min(screen.height),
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
        for (key, what) in [("type", "filter"), ("Enter", "choose"), ("Esc", cancel)] {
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
        let visible = usize::from(inner.height / CARD_HEIGHT).max(1);
        let top = (self.selected / self.columns + 1).saturating_sub(visible);
        let on_screen = (self.shown.iter().enumerate())
            .skip(top * self.columns)
            .take(visible * self.columns);
        for (at, &item) in on_screen {
            let (row, column) = (at / self.columns - top, at % self.columns);
            let rect = Rect::new(
                inner.x + 1 + column as u16 * card,
                inner.y + row as u16 * CARD_HEIGHT,
                card,
                CARD_HEIGHT,
            )
            .intersection(inner);
            let card = &self.items[item];
            let icon = self.icons.entry(item).or_insert_with(|| icon(card.kind()));
            draw_card(frame, rect, card, icon, at == self.selected);
            self.cards.0.push((at, rect));
        }
        area
    }
}

fn draw_card(frame: &mut Frame, area: Rect, card: &Card, icon: &mut Option<Shown>, selected: bool) {
    let accent = Style::new().fg(theme::accent());
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(if selected {
            accent
        } else {
            Style::new().fg(Color::DarkGray)
        });
    let inner = block.inner(area);
    frame.render_widget(block, area);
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
            Paragraph::new(format!(" {}", card.kind().glyph)).style(accent),
            picture,
        ),
    }
    let text = Rect {
        x: inner.x + ICON.width + 2,
        width: inner.width.saturating_sub(ICON.width + 2),
        ..inner
    };
    let name = match selected {
        true => accent.add_modifier(Modifier::BOLD),
        false => Style::new().add_modifier(Modifier::BOLD),
    };
    frame.render_widget(Line::styled(card.name(), name), text);
    let about = Rect {
        y: text.y + 1,
        height: text.height.saturating_sub(1),
        ..text
    };
    let muted = Style::new().fg(MUTED);
    frame.render_widget(
        Paragraph::new(card.about())
            .style(muted)
            .wrap(Wrap { trim: true }),
        about,
    );
}

/// `kind`'s icon in the accent color, where the terminal draws pictures.
fn icon(kind: &Kind) -> Option<Shown> {
    let [red, green, blue] = theme::pixel(theme::accent());
    let color = format!("#{red:02x}{green:02x}{blue:02x}");
    (media::pixels())
        .then(|| media::svg(&svg(kind, &color), ICON).ok())
        .flatten()
}

fn svg(kind: &Kind, color: &str) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" color="{color}" stroke="{color}" fill="none" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">{}</svg>"#,
        kind.icon
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(grid: &mut Grid, code: KeyCode) -> Option<String> {
        match grid.on_key(code.into()) {
            Outcome::Pick(kind) => Some(kind.key.to_owned()),
            Outcome::Widget(name) => Some(format!("widget {name}")),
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
            let picture = media::svg(&svg(kind, "#aee2ff"), Size::new(8, 8));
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
    fn one_two_and_three_pick_a_terminal_claude_and_an_agent_until_a_filter_is_typed() {
        for (digit, kind) in [('1', "terminal"), ('2', "claude"), ('3', "agent")] {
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
        assert_eq!(grid.items.len(), KINDS.len() + 1, "both, and not the kind");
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
        press(&mut grid, KeyCode::End);
        assert_eq!(grid.selected, KINDS.len() - 1);
        press(&mut grid, KeyCode::Down);
        assert_eq!(grid.selected, KINDS.len() - 1);
        grid.paste("watch");
        assert_eq!(
            press(&mut grid, KeyCode::Enter).as_deref(),
            Some("watchlist")
        );
        for _ in 0..5 {
            press(&mut grid, KeyCode::Backspace);
        }
        assert_eq!(grid.shown.len(), KINDS.len());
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
        assert!(matches!(picked, Outcome::Pick(kind) if kind.key == KINDS[4].key));
    }
}
