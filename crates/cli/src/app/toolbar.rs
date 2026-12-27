//! The bar on the right: an icon for each section of what a pane can show, which opens the panel
//! with all of it, then one for each menu. The panel opens over the panes, or stays beside them.

use std::collections::HashMap;

use crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
use ratatui::Frame;
use ratatui::layout::{Position, Rect, Size};
use ratatui::style::{Color, Style};
use ratatui::widgets::Paragraph;
use serde_json::{Value, json};

use super::sidebars::ROOM;
use super::{App, Program};
use crate::grid::{self, ASKS, Grid, Outcome, SECTIONS};
use crate::keymap::{self, Action, Command, Popover};
use crate::layout::{PaneId, Side};
use crate::media::{self, Shown};
use crate::modal::Modal;
use crate::panes::Pane;
use crate::{theme, widget};

/// An icon's cells, as wide as the bar is.
const ICON: Size = Size::new(4, 2);
/// The panel's columns, and the least a screen has for it to stay beside the panes.
const PANEL: u16 = 38;
const WIDE: u16 = 150;
/// The setting that has it stay.
const SETTING: &str = "open_tools";
/// How near a side of a pane something is dropped to go there, as a part of the pane: further in,
/// it takes the pane's place.
const EDGE: f32 = 0.25;
/// How thick the outline of where it would go is, in pixels.
const OUTLINE: u32 = 3;

pub(super) struct Tools {
    pub(super) grid: Grid,
    /// Where the icons were drawn, and the panel: nowhere when there's none.
    area: Rect,
    panel: Rect,
    /// Whether the panel stays beside the panes.
    stays: bool,
    /// The icons drawn so far, by their shapes and color.
    icons: HashMap<(&'static str, Color), Option<Shown>>,
    carried: Option<Carried>,
}

/// What's dragged out of the panel, as a pane, and where it would go: on a side of another, or
/// in its place, and the part of the screen that is.
struct Carried {
    pane: Value,
    to: Option<(PaneId, Option<Side>, Rect)>,
}

impl Tools {
    pub(super) fn new() -> Tools {
        Tools {
            grid: Grid::new(Vec::new()),
            area: Rect::default(),
            panel: Rect::default(),
            stays: false,
            icons: HashMap::new(),
            carried: None,
        }
    }

    /// The columns the bar takes of a screen of `width`: none of a narrow one.
    pub(super) fn width(&self, width: u16) -> u16 {
        match self.stays && width >= WIDE {
            _ if width < ROOM => 0,
            true => PANEL + ICON.width,
            false => ICON.width,
        }
    }

    /// Whether the panel stays beside the panes, on the screen as it was last drawn.
    fn is_beside(&self) -> bool {
        self.stays && self.area.right() >= WIDE
    }

    /// Whether there's a bar, with the menus that are the footer's on a narrow screen.
    pub(super) fn drawn(&self) -> bool {
        !self.area.is_empty()
    }
}

/// An icon's shapes, and its glyph where the terminal draws no pictures.
fn look(command: &Command) -> (&'static str, &'static str) {
    let kind = |key| crate::panes::kind(key).map_or(("", ""), |kind| (kind.icon, kind.glyph));
    match command.action {
        Action::Section(at) => (SECTIONS[at].icon, SECTIONS[at].glyph),
        Action::Popover(Popover::Runs) => kind("runs"),
        Action::Popover(Popover::Agent) => kind("agent"),
        Action::Popover(Popover::Keys) => (
            r#"<rect x="2" y="5" width="20" height="14" rx="2"/><path d="M6 9h.01M10 9h.01M14 9h.01M18 9h.01M8 12h.01M12 12h.01M16 12h.01M8 15.500h8"/>"#,
            "?",
        ),
        Action::Popover(Popover::Skills) => (
            r#"<path d="M2 9.500L12 5l10 4.500L12 14z"/><path d="M6 11.500V16c3 3 9 3 12 0v-4.500M22 9.500V15"/>"#,
            "★",
        ),
        Action::Popover(Popover::Layout) => (
            r#"<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M3 9.500h18M10 20V9.500"/>"#,
            "◫",
        ),
        Action::Popover(Popover::Theme) => (
            r#"<circle cx="12" cy="12" r="9"/><path d="M12 3a9 9 0 0 1 0 18z" fill="currentColor"/>"#,
            "◐",
        ),
        Action::Popover(Popover::Stats) => (
            r#"<rect x="5" y="5" width="14" height="14" rx="2"/><rect x="9.500" y="9.500" width="5" height="5"/><path d="M9.500 2v3M14.500 2v3M9.500 19v3M14.500 19v3M19 9.500h3M19 14.500h3M2 9.500h3M2 14.500h3"/>"#,
            "▣",
        ),
        _ => ("", ""),
    }
}

impl App {
    /// Reads the bar's setting again, which another project may have changed.
    pub(super) fn read_tools(&mut self) {
        self.tools.stays = self.config[SETTING] == true;
        self.read_widgets();
    }

    /// Lists what a pane can show again, for the project's widgets of now.
    fn read_widgets(&mut self) {
        let widgets = (widget::specs(&self.shared.root).into_iter())
            .filter_map(|(name, spec)| Some((name, spec.ok()?)))
            .map(|(name, spec)| (name, spec.title, spec.about))
            .collect();
        self.tools.grid.set_widgets(widgets);
    }

    /// Has the panel stay beside the panes, or open over them when an icon is clicked.
    pub(super) fn fold_tools(&mut self) {
        self.tools.stays = !self.tools.stays;
        self.save_setting(SETTING, json!(self.tools.stays));
        if self.tools.stays && !self.tools.is_beside() {
            self.message = Some(format!(
                "It opens beside the panes once the window is {WIDE} columns wide"
            ));
        }
    }

    /// Asks what the focused pane shows. Esc closes it if it's `fresh`.
    pub(super) fn ask_kind(&mut self, fresh: bool) {
        self.read_widgets();
        self.tools.grid.restart();
        self.modal = Some(Modal::Grid(Some((self.focus, fresh))));
    }

    /// Opens the panel at section `at` of what a pane can show. What's picked opens beside the
    /// focused pane, or in it if it's empty.
    pub(super) fn open_section(&mut self, at: usize) {
        self.read_widgets();
        self.tools.grid.go_to(at);
        if !self.tools.is_beside() {
            let empty = self.pane().view.key().is_empty();
            self.modal = Some(Modal::Grid(empty.then_some((self.focus, false))));
        }
    }

    /// Where what's picked goes.
    pub(super) fn grid_title(&self) -> String {
        match self.modal {
            Some(Modal::Grid(Some(_))) => ASKS.to_owned(),
            _ if self.pane().view.key().is_empty() => ASKS.to_owned(),
            _ => format!("Opens beside {}", self.title_of(self.focus).trim()),
        }
    }

    /// Opens what was picked: in the pane that asked, or beside the focused one. With nothing
    /// picked, a pane split off to ask closes.
    pub(super) fn answer_grid(&mut self, picked: Option<Value>) {
        let asked = match self.modal {
            Some(Modal::Grid(asked)) => {
                self.modal = None;
                asked
            }
            _ => None,
        };
        self.tools.grid.restart();
        match (picked, asked) {
            // The program it ran may have ended meanwhile, and its pane with it.
            (Some(pane), Some((id, _))) if self.panes.contains_key(&id) => {
                self.fill(id, &pane, true);
                self.run_picked();
            }
            (Some(pane), _) => self.open_beside(&pane),
            (None, Some((id, true))) => self.remove(id),
            (None, _) => {}
        }
    }

    /// The bar's icons, and its panel when that stays.
    pub(super) fn draw_tools(&mut self, frame: &mut Frame, area: Rect) {
        let wide = ICON.width.min(area.width);
        let icons = Rect {
            x: area.right() - wide,
            width: wide,
            ..area
        };
        let panel = Rect {
            width: area.width - wide,
            ..area
        };
        (self.tools.area, self.tools.panel) = (icons, panel);
        if icons.is_empty() {
            return;
        }
        if !panel.is_empty() {
            let typing = matches!(self.modal, Some(Modal::Grid(_)));
            let title = self.grid_title();
            self.tools.grid.draw_beside(frame, panel, &title, typing);
        }
        let sections: Vec<&'static Command> = (keymap::COMMANDS.iter())
            .filter(|command| matches!(command.action, Action::Section(_)))
            .collect();
        // The projects have a bar of their own, on the left.
        let menus: Vec<&'static Command> = (keymap::FOOTER.iter())
            .filter_map(|(_, name)| keymap::named(name))
            .filter(|command| !matches!(command.action, Action::Popover(Popover::Project)))
            .collect();
        let count = (sections.len() + menus.len()) as u16;
        let tall = if icons.height > 2 * count { 2 } else { 1 };
        let last = icons.bottom() - 1;
        // From the bottom up, but not over the sections'.
        let under = last.saturating_sub(menus.len() as u16 * tall);
        let under = under.max(icons.y + sections.len() as u16 * tall);
        let tops = (icons.y..).step_by(tall.into());
        let places = (sections.into_iter().zip(tops))
            .chain(menus.into_iter().zip((under..).step_by(tall.into())));
        for (command, y) in places {
            let rect = Rect {
                y,
                height: tall,
                ..icons
            };
            if rect.bottom() <= last {
                self.draw_tool(frame, command, rect);
                self.footer.push((command, rect));
            }
        }
        let fold =
            (keymap::COMMANDS.iter()).find(|command| matches!(command.action, Action::FoldTools));
        if let Some(fold) = fold {
            let rect = Rect {
                y: last,
                height: 1,
                ..icons
            };
            let glyph = if self.tools.stays { " »" } else { " «" };
            let style = Style::new().fg(self.tool_color(fold, rect));
            frame.render_widget(Paragraph::new(glyph).style(style), rect);
            self.footer.push((fold, rect));
        }
    }

    /// The color of the bar's icon for `command` in `rect`: the accent under the mouse, or with
    /// what it opens open.
    fn tool_color(&self, command: &Command, rect: Rect) -> Color {
        let asking = matches!(self.modal, Some(Modal::Grid(_)));
        let open = match command.action {
            Action::Section(at) => {
                (asking || !self.tools.panel.is_empty())
                    && self.tools.grid.section_shown() == Some(at)
            }
            Action::Popover(kind) => self.popover() == Some(kind),
            _ => false,
        };
        if self.hovers(rect) || open {
            theme::accent()
        } else {
            Color::Gray
        }
    }

    fn draw_tool(&mut self, frame: &mut Frame, command: &Command, rect: Rect) {
        let color = self.tool_color(command, rect);
        let (shapes, glyph) = look(command);
        let size = match rect.height {
            1 => Size::new(2, 1),
            _ => ICON,
        };
        let icon = (self.tools.icons.entry((shapes, color)))
            .or_insert_with(|| grid::icon(shapes, color, size, 4));
        match icon {
            Some(icon) => {
                let x = rect.x + (rect.width - size.width) / 2;
                let at = Rect::new(x, rect.y, size.width, size.height);
                media::draw(frame, at, icon);
            }
            None => {
                let glyph = Paragraph::new(format!(" {glyph}"));
                frame.render_widget(glyph.style(Style::new().fg(color)), rect);
            }
        }
    }

    /// Draws the panel over the panes, or on a narrow screen all of it in the middle, while it
    /// asks. Returns what it covers.
    pub(super) fn draw_grid(&mut self, frame: &mut Frame, asked: Option<(PaneId, bool)>) -> Rect {
        let fresh = asked.is_some_and(|(_, fresh)| fresh);
        if !self.tools.drawn() {
            return self.tools.grid.draw(frame, fresh);
        }
        if self.tools.panel.is_empty() {
            let icons = self.tools.area;
            let width = PANEL.min(icons.x);
            self.tools.panel = Rect {
                x: icons.x - width,
                width,
                ..icons
            };
            let title = self.grid_title();
            (self.tools.grid).draw_over(frame, self.tools.panel, &title, fresh);
            return self.tools.panel;
        }
        Rect::default() // It's beside the panes already.
    }

    /// What the mouse is over in the bar, for the footer.
    pub(super) fn tool_says(&self) -> Option<&'static str> {
        let (column, row) = self.hover?;
        let over = self.tools.area.contains(Position::new(column, row));
        let (command, _) = self.footer_at(column, row).filter(|_| over)?;
        Some(command.name)
    }

    /// Lights up what the mouse is over in the panel that stays.
    pub(super) fn hover_tools(&mut self, column: u16, row: u16) {
        let at = Position::new(column, row);
        let over = self.tools.panel.contains(at);
        self.needs_draw |= self.tools.grid.hover(over.then_some(at));
    }

    /// The mouse, if it's for the panel: a click picks a card, and a drag takes one out, to drop
    /// on a pane. Returns whether it was.
    pub(super) fn on_panel(&mut self, mouse: MouseEvent) -> bool {
        if self.modal.is_none() && !self.tools.is_beside() {
            return false; // It closed since it was drawn.
        }
        let at = Position::new(mouse.column, mouse.row);
        let inside = self.tools.panel.contains(at);
        if !inside && mouse.kind == MouseEventKind::Drag(MouseButton::Left) {
            let Some(pane) = self.tools.grid.drag() else {
                return false;
            };
            self.modal = None; // Out of the way of the panes.
            self.tools.grid.hover(None);
            self.tools.carried = Some(Carried {
                pane,
                to: self.drop_at(at),
            });
            return true;
        }
        if !inside {
            return false;
        }
        match self.tools.grid.on_mouse(mouse) {
            Outcome::Pick(pane) => self.answer_grid(Some(pane)),
            // Not on a card, but on the field to type in.
            Outcome::None
                if mouse.kind == MouseEventKind::Down(MouseButton::Left)
                    && self.modal.is_none()
                    && !self.tools.grid.is_pressed() =>
            {
                self.modal = Some(Modal::Grid(None));
            }
            _ => {}
        }
        true
    }

    /// The mouse, while the grid or the panel asks: a click elsewhere closes the panel, and one
    /// on another of the bar's icons does that too.
    pub(super) fn on_grid_mouse(&mut self, mouse: MouseEvent) {
        self.needs_draw = true;
        if !self.tools.drawn() {
            // A narrow screen's, in the middle, which only Esc closes.
            if let Outcome::Pick(pane) = self.tools.grid.on_mouse(mouse) {
                self.answer_grid(Some(pane));
            }
            return;
        }
        if self.on_panel(mouse) || !matches!(mouse.kind, MouseEventKind::Down(_)) {
            return;
        }
        let shown = self.tools.grid.section_shown();
        self.modal = None;
        self.tools.grid.list_all();
        if self.tools.is_beside() {
            return self.on_mouse(mouse); // As it is without keys going to the panel.
        }
        // The icon of the section shown only closes it.
        if let Some((command, rect)) = self.footer_at(mouse.column, mouse.row)
            && !matches!(command.action, Action::Section(at) if Some(at) == shown)
        {
            self.anchor = Some(rect);
            self.run_command(command);
        }
    }

    /// The mouse, while something's dragged out of the panel: let go over a pane, it goes there.
    /// Returns whether it was.
    pub(super) fn on_carry(&mut self, mouse: MouseEvent) -> bool {
        let Some(carried) = self.tools.carried.take() else {
            return false;
        };
        self.needs_draw = true;
        let to = self.drop_at(Position::new(mouse.column, mouse.row));
        match mouse.kind {
            MouseEventKind::Drag(_) => self.tools.carried = Some(Carried { to, ..carried }),
            MouseEventKind::Up(_) => {
                self.tools.grid.list_all();
                if let Some((id, side, _)) = to {
                    self.drop_on(id, side, &carried.pane);
                }
            }
            _ => return false, // Let go out of the window.
        }
        true
    }

    /// Where what's dropped at `at` goes. A program keeps its place: it would end.
    fn drop_at(&self, at: Position) -> Option<(PaneId, Option<Side>, Rect)> {
        let id = self.pane_at(at.x, at.y)?;
        let (pane, area) = (&self.panes[&id], self.area_of(id));
        if pane.view.key().is_empty() {
            return Some((id, None, area));
        }
        let along = |at: u16, length: u16| (f32::from(at) + 0.5) / f32::from(length);
        let (x, y) = (
            along(at.x - area.x, area.width),
            along(at.y - area.y, area.height),
        );
        let program = pane.is::<Program>().is_some();
        let room = |side| self.layout.clone().split(self.main, id, side, 0);
        let nearest = [
            (Side::Left, x),
            (Side::Right, 1.0 - x),
            (Side::Up, y),
            (Side::Down, 1.0 - y),
        ]
        .into_iter()
        .filter(|&(side, near)| (near <= EDGE || program) && room(side))
        .min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((side, _)) = nearest else {
            return (!program).then_some((id, None, area));
        };
        let (width, height) = (area.width / 2, area.height / 2);
        let part = match side {
            Side::Left => Rect { width, ..area },
            Side::Up => Rect { height, ..area },
            Side::Right => Rect {
                x: area.right() - width,
                width,
                ..area
            },
            Side::Down => Rect {
                y: area.bottom() - height,
                height,
                ..area
            },
        };
        Some((id, Some(side), part))
    }

    /// Shows `pane`, as a session saves one, on `side` of pane `id`, or else in its place.
    fn drop_on(&mut self, id: PaneId, side: Option<Side>, pane: &Value) {
        let id = match side {
            Some(side) => match self.split_off(id, side, Pane::empty(), true) {
                Some(new) => new,
                None => return,
            },
            None => {
                self.set_focus(id);
                id
            }
        };
        self.fill(id, pane, true);
        if side.is_some() && self.panes[&id].view.key().is_empty() {
            return self.remove(id); // It couldn't open, which it says.
        }
        self.run_picked();
    }

    /// What to say of what's dragged out of the panel.
    pub(super) fn carried_says(&self) -> Option<&'static str> {
        let (_, side, _) = match &self.tools.carried.as_ref()?.to {
            None => return Some("Drop it on a pane"),
            Some(to) => *to,
        };
        Some(match side {
            Some(Side::Left) => "Drop it to open it on the left of this pane",
            Some(Side::Right) => "Drop it to open it on the right of this pane",
            Some(Side::Up) => "Drop it to open it over this pane",
            Some(Side::Down) => "Drop it to open it under this pane",
            None => "Drop it to open it here. Alt+Shift+T brings back what was here",
        })
    }

    /// Outlines where what's dragged out of the panel would go.
    pub(super) fn draw_carried(&self, frame: &mut Frame) {
        let carried = self.tools.carried.as_ref();
        let Some((_, _, at)) = carried.and_then(|carried| carried.to) else {
            return;
        };
        // The Quantika window draws it over the pictures too.
        let (width, height) = media::cell_size();
        let pixels = |cells: u16, cell: u16| u32::from(cells) * u32::from(cell);
        let (x, y) = (pixels(at.x, width), pixels(at.y, height));
        let (wide, tall) = (pixels(at.width, width), pixels(at.height, height));
        for line in [
            [x, y, wide, OUTLINE],
            [x, y + tall.saturating_sub(OUTLINE), wide, OUTLINE],
            [x, y, OUTLINE, tall],
            [x + wide.saturating_sub(OUTLINE), y, OUTLINE, tall],
        ] {
            theme::line(theme::accent(), line);
        }
        if theme::glassy() {
            return;
        }
        let edge = |at: Rect, x: u16, y: u16| {
            x == at.x || y == at.y || x + 1 == at.right() || y + 1 == at.bottom()
        };
        for spot in at.positions().filter(|spot| edge(at, spot.x, spot.y)) {
            if let Some(cell) = frame.buffer_mut().cell_mut(spot) {
                cell.set_bg(theme::accent());
            }
        }
    }
}
