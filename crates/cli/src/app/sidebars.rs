//! The bar on the left: the projects, the open ones first. Thin, each is a tile with its number,
//! its initials and what its agents are doing. Wide, each is a row with its name.

use std::path::{Path, PathBuf};

use crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
use ratatui::Frame;
use ratatui::layout::{Position, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use serde_json::json;

use super::{App, agents_mark, home, name_of};
use crate::keymap::Popover;
use crate::modal::{Modal, Then};
use crate::session::WindowTab;
use crate::theme::{self, Shape, Type};
use crate::ui::cut;
use crate::{session, welcome};

/// How many columns it takes, and the least a screen has with it.
const THIN: u16 = 4;
const WIDE: u16 = 26;
pub(super) const ROOM: u16 = 110;
/// The setting that has it wide.
const SETTING: &str = "wide_projects";
/// The rows under the projects: whether there are more, the + and what makes it wide or thin.
const BELOW: u16 = 3;
/// The lines after the projects in Alt+E's list.
const NEW: &str = "+ A new project";
const WIDER: &str = "» Show their names in the bar";
const THINNER: &str = "« Make the bar thin";

/// What a click in the bar is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Spot {
    /// An open project, by its place among them.
    Open(usize),
    /// Another project, by its place in [`Bar::others`].
    Other(usize),
    New,
    Fold,
}

/// The bar, and where the last draw put what's in it.
#[derive(Default)]
pub(super) struct Bar {
    area: Rect,
    spots: Vec<(Spot, Rect)>,
    hover: Option<Spot>,
    /// How many rows are scrolled out over its top.
    scroll: usize,
    wide: bool,
    /// The projects that aren't open: those worked in last first, then the projects' folder's.
    others: Vec<PathBuf>,
}

impl Bar {
    pub(super) fn at(&self, column: u16, row: u16) -> Option<Spot> {
        let at = Position::new(column, row);
        let found = self.spots.iter().find(|(_, rect)| rect.contains(at));
        found.map(|&(spot, _)| spot)
    }

    pub(super) fn hovered(&self) -> bool {
        self.hover.is_some()
    }

    /// Whether it was last drawn with the projects' whole names.
    pub(super) fn names(&self) -> bool {
        self.area.width > THIN
    }

    /// The columns it takes of a screen of `width`: none of a narrow one.
    pub(super) fn width(&self, width: u16) -> u16 {
        match self.wide {
            _ if width < ROOM => 0,
            true => WIDE,
            false => THIN,
        }
    }
}

/// A project's initials, two at most: its first two words', or a single word's first two letters.
fn initials(name: &str) -> String {
    let words: Vec<&str> = (name.split(|c: char| !c.is_alphanumeric()))
        .filter(|word| !word.is_empty())
        .collect();
    let letters: String = match words[..] {
        [] => name.chars().take(1).collect(),
        [word] => word.chars().take(2).collect(),
        _ => (words.iter().take(2))
            .filter_map(|word| word.chars().next())
            .collect(),
    };
    letters.to_uppercase()
}

impl App {
    /// Whether `tab` is this project's.
    fn is_this(&self, tab: &WindowTab) -> bool {
        !self.in_window || Some(tab.pane) == self.window_pane
    }

    /// Lists the projects that aren't open.
    pub(super) fn find_others(&mut self) {
        let folder = self.config["projects"].as_str().map(PathBuf::from);
        let found = welcome::find_projects(&home(), &self.config_path, folder.as_deref(), false);
        let open =
            |root: &PathBuf| (self.window_tabs.iter()).any(|tab| tab.root.as_ref() == Some(root));
        self.bar.others = (found.into_iter())
            .filter(|(root, tag)| ["recent", "project"].contains(tag) && !open(root))
            .map(|(root, _)| root)
            .collect();
    }

    /// Reads the bars' state again, which another project may have changed.
    pub(super) fn read_bars(&mut self) {
        self.config = session::load_config(&self.config_path);
        self.bar.wide = self.config[SETTING] == true;
        self.bar.hover = None; // The mouse went elsewhere while that one was in front.
        self.read_tools();
        self.find_others();
    }

    /// Makes the bar wide, or thin again.
    pub(super) fn fold_projects(&mut self) {
        self.bar.wide = !self.bar.wide;
        self.save_setting(SETTING, json!(self.bar.wide));
    }

    pub(super) fn draw_projects(&mut self, frame: &mut Frame, area: Rect) {
        self.bar.area = area;
        self.bar.spots.clear();
        if area.height <= BELOW || area.width == 0 {
            return;
        }
        let wide = self.bar.names();
        let width = usize::from(area.width);
        let hover = self.bar.hover;
        let style = |spot: Spot, color: Color| {
            let lit = if hover == Some(spot) {
                theme::accent()
            } else {
                color
            };
            Style::new().fg(lit)
        };
        // A row with `mark` at its end, all of it in `style`.
        let row = |text: String, mark: Span<'static>, style: Style| {
            let mark_style = style.patch(mark.style);
            let room = width.saturating_sub(mark.width() + 1);
            Line::from(vec![
                Span::styled(format!("{text:<room$}"), style),
                Span::styled(mark.content, mark_style),
                Span::styled(" ", style),
            ])
        };
        let mut rows: Vec<(Option<Spot>, Line<'static>)> = Vec::new();
        if wide {
            rows.push((None, Line::styled(" PROJECTS", theme::MUTED)));
        }
        for (at, tab) in self.window_tabs.iter().enumerate() {
            let (spot, number) = (Spot::Open(at), at + 1);
            let this = self.is_this(tab);
            let mark = agents_mark(match this {
                true => self.shared.terms.statuses(|_| true),
                false => tab.agents,
            });
            let style = match this {
                true if theme::glassy() => Style::new().bold(),
                true => (theme::selected().fg(theme::accent())).bold(),
                false => style(spot, Color::Gray),
            };
            if wide {
                let name = cut(&tab.title, width.saturating_sub(mark.width() + 6));
                rows.push((Some(spot), row(format!(" {number:<2} {name}"), mark, style)));
            } else {
                rows.push((Some(spot), row(format!("{number:>2}"), mark, style)));
                let letters = format!("{:^width$}", initials(&tab.title));
                rows.push((Some(spot), Line::styled(letters, style)));
            }
        }
        if !self.bar.others.is_empty() {
            rows.push((None, Line::default()));
        }
        for (at, root) in self.bar.others.iter().enumerate() {
            let spot = Spot::Other(at);
            let name = name_of(root);
            let text = match wide {
                true => format!("    {}", cut(&name, width - 5)),
                false => format!("{:^width$}", initials(&name)),
            };
            rows.push((Some(spot), Line::styled(text, style(spot, theme::MUTED))));
        }
        let room = usize::from(area.height - BELOW);
        let most = rows.len().saturating_sub(room);
        self.bar.scroll = self.bar.scroll.min(most);
        let more = match self.bar.scroll < most {
            true => Line::styled(format!("{:^width$}", "⋮"), theme::MUTED),
            false => Line::default(),
        };
        let (new, fold) = match wide {
            true => (" + New project", " « Thin"),
            false => (" +", " »"),
        };
        let mut shown: Vec<_> = rows.into_iter().skip(self.bar.scroll).take(room).collect();
        shown.resize(room, (None, Line::default()));
        shown.push((None, more));
        for (spot, text) in [(Spot::New, new), (Spot::Fold, fold)] {
            shown.push((Some(spot), Line::styled(text, style(spot, Color::Gray))));
        }
        for (y, (spot, line)) in (area.y..).zip(shown) {
            let rect = Rect {
                y,
                height: 1,
                ..area
            };
            frame.render_widget(Paragraph::new(line), rect);
            self.bar.spots.extend(spot.map(|spot| (spot, rect)));
        }
        // An open project's two rows are one.
        let of = |wanted: Spot| {
            let rows = self
                .bar
                .spots
                .iter()
                .filter(move |(spot, _)| *spot == wanted);
            rows.map(|(_, rect)| *rect).reduce(Rect::union)
        };
        let this = self.window_tabs.iter().position(|tab| self.is_this(tab));
        if let Some(area) = this.and_then(|at| of(Spot::Open(at))) {
            theme::shape(Shape::Tint, theme::accent(), area);
        }
        if let Some(area) = hover.and_then(of) {
            theme::shape(Shape::Tint, Color::White, area);
        }
        if !wide {
            theme::typed(Type::Middle, area);
        }
    }

    /// Lights up what the mouse is over in the bar.
    pub(super) fn hover_bar(&mut self, column: u16, row: u16) {
        let hover = self.bar.at(column, row);
        self.needs_draw |= hover != self.bar.hover;
        self.bar.hover = hover;
    }

    /// What the mouse is over in the bar, for the footer: a thin bar's initials don't say.
    pub(super) fn bar_says(&self) -> Option<String> {
        let at = |name: &str, root: &Path| format!("{name}  {}", welcome::tilde(root, &home()));
        Some(match self.bar.hover? {
            Spot::Open(place) => {
                let tab = self.window_tabs.get(place)?;
                (tab.root.as_ref()).map_or(tab.title.clone(), |root| at(&tab.title, root))
            }
            Spot::Other(place) => {
                let root = self.bar.others.get(place)?;
                format!("Open {}", at(&name_of(root), root))
            }
            Spot::New => "A new project, or any folder".to_owned(),
            Spot::Fold if self.bar.wide => "Only the projects' initials".to_owned(),
            Spot::Fold => "The projects' names".to_owned(),
        })
    }

    /// The mouse, if it's for the bar: the left button goes to a project, or drags an open one to
    /// another place, the middle one closes it, and the right one opens its menu. Returns whether
    /// it was: a drag or a release is for where the button went down.
    pub(super) fn on_bar(&mut self, mouse: MouseEvent) -> bool {
        let at = Position::new(mouse.column, mouse.row);
        if !self.bar.area.contains(at) {
            return false;
        }
        let spot = self.bar.at(mouse.column, mouse.row);
        let button = match mouse.kind {
            MouseEventKind::Down(button) => button,
            MouseEventKind::ScrollDown => {
                self.bar.scroll += 3; // No further than there's more: see the draw.
                return true;
            }
            MouseEventKind::ScrollUp => {
                self.bar.scroll = self.bar.scroll.saturating_sub(3);
                return true;
            }
            _ => return false,
        };
        match (spot, button) {
            // It's gone to when the button comes up, unless that's on another.
            (Some(Spot::Open(at)), MouseButton::Left) => self.window_drag = Some(at),
            (Some(Spot::Open(at)), MouseButton::Middle) => {
                self.window_command("close", self.window_tabs.get(at).map(|tab| tab.pane));
            }
            (Some(Spot::Open(place)), MouseButton::Right) => {
                self.menu_pane = self.window_tabs.get(place).map(|tab| tab.pane);
                self.anchor = Some(Rect::new(at.x, at.y, 1, 1));
                self.open_popover(match self.in_window {
                    true => Popover::ProjectTab,
                    false => Popover::Project,
                });
            }
            (Some(Spot::Other(at)), MouseButton::Left) => {
                if let Some(root) = self.bar.others.get(at) {
                    self.open_project(root.clone());
                }
            }
            (Some(Spot::New), MouseButton::Left) => self.new_project(),
            (Some(Spot::Fold), MouseButton::Left) => self.fold_projects(),
            _ => {}
        }
        true
    }

    /// The left button, down on the open project at `from`, came up on the one at `to`, if on
    /// one: the same is a click, which goes to it, and another moves it there.
    pub(super) fn drop_project(&mut self, from: usize, to: Option<Spot>) {
        let count = self.window_tabs.len();
        let to = match to {
            Some(Spot::Open(to)) if to < count && from < count => to,
            _ => return,
        };
        let pane = self.window_tabs[from].pane;
        if to != from {
            // Moved here at once, for the bar not to wait on the window's record.
            let tab = self.window_tabs.remove(from);
            self.window_tabs.insert(to, tab);
            self.ask_window(&format!("move {pane} {to}"));
        } else if !self.is_this(&self.window_tabs[from]) {
            self.ask_window(&format!("activate {pane}"));
        }
    }

    /// The welcome, to start a project or open any folder: in a tab of its own in the Quantika
    /// window.
    fn new_project(&mut self) {
        match self.in_window {
            true => self.ask_window("tab"),
            false => self.leave(Then::Switch(None)),
        }
    }

    /// Lists the projects, to go to one by typing.
    pub(super) fn ask_project(&mut self) {
        self.find_others();
        let mut items: Vec<String> = (self.window_tabs.iter().enumerate())
            .map(|(at, tab)| format!("{}: {}", at + 1, tab.title))
            .collect();
        let home = home();
        items.extend((self.bar.others.iter()).map(|root| welcome::tilde(root, &home)));
        items.push(NEW.to_owned());
        if !self.bar.area.is_empty() {
            items.push(if self.bar.wide { THINNER } else { WIDER }.to_owned());
        }
        let title = format!("Projects: {} is shown", self.project_name());
        self.modal = Some(Modal::pick(title, items, Then::Project));
    }

    /// Does what the line picked in that list says.
    pub(super) fn picked_project(&mut self, line: &str) {
        let home = home();
        let number = line
            .split_once(": ")
            .and_then(|(number, _)| number.parse().ok());
        let other = (self.bar.others.iter()).find(|root| welcome::tilde(root, &home) == line);
        match (line, number, other) {
            (NEW, ..) => self.new_project(),
            (WIDER | THINNER, ..) => self.fold_projects(),
            (_, _, Some(root)) => self.open_project(root.clone()),
            (_, Some(number), _) => {
                let at = usize::saturating_sub(number, 1);
                self.drop_project(at, Some(Spot::Open(at)));
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initials_tell_projects_apart() {
        for (name, letters) in [
            ("quantika", "QU"),
            ("fx-index", "FI"),
            ("testing-quantika", "TQ"),
            ("my first fund", "MF"),
            ("x", "X"),
            ("2", "2"),
            ("…", "…"),
            ("", ""),
        ] {
            assert_eq!(initials(name), letters, "{name:?}");
        }
    }
}
