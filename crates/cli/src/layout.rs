//! How the screen is divided: a tree of splits, each side by side or one over the other, whose
//! leaves are panes. Only where panes are, not what they show nor how they're drawn.

use ratatui::layout::{Position, Rect};
use serde_json::{Value, json};

/// A pane's id, which stays its own while panes open and close around it.
pub type PaneId = u64;

/// The columns and rows a pane keeps, its header included, when there's room.
pub const LEAST: (u16, u16) = (20, 6);

/// What a pane at `area` has for what it shows: under its header, a column free at each side.
pub fn inside(area: Rect) -> Rect {
    Rect {
        x: area.x + 1,
        y: area.y + 1,
        width: area.width.saturating_sub(2),
        height: area.height.saturating_sub(1),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Left,
    Right,
    Up,
    Down,
}

impl Side {
    #[cfg(test)]
    pub const ALL: [Side; 4] = [Side::Left, Side::Right, Side::Up, Side::Down];

    /// Whether it's along a row, not a column.
    fn across(self) -> bool {
        matches!(self, Side::Left | Side::Right)
    }

    /// Whether it's towards the end of the row or column.
    fn onward(self) -> bool {
        matches!(self, Side::Right | Side::Down)
    }
}

/// A border between two parts, by the way to its split from the root: `true` for each second
/// part.
pub type Border = Vec<bool>;

#[derive(Clone, Debug, PartialEq)]
pub enum Tree {
    Pane(PaneId),
    Split {
        /// Whether the parts are side by side, not one over the other.
        across: bool,
        /// The first part's share of the room, from 0 to 1.
        share: f32,
        parts: Box<[Tree; 2]>,
    },
}

impl Tree {
    /// `first` and `second` side by side, or one over the other.
    pub fn split_of(across: bool, share: f32, first: Tree, second: Tree) -> Tree {
        Tree::Split {
            across,
            share,
            parts: Box::new([first, second]),
        }
    }

    /// The panes, left to right and top to bottom as the splits go.
    pub fn panes(&self) -> Vec<PaneId> {
        match self {
            Tree::Pane(id) => vec![*id],
            Tree::Split { parts, .. } => parts.iter().flat_map(Tree::panes).collect(),
        }
    }

    /// The least columns, or rows, that leave every pane its [`LEAST`].
    fn least(&self, across: bool) -> u16 {
        match self {
            Tree::Pane(_) if across => LEAST.0,
            Tree::Pane(_) => LEAST.1,
            Tree::Split {
                across: along,
                parts,
                ..
            } => {
                let [first, second] = [&parts[0], &parts[1]].map(|part| part.least(across));
                match *along == across {
                    true => first.saturating_add(second),
                    false => first.max(second),
                }
            }
        }
    }

    /// Where each pane is when they share `area`, which they cover with no gap.
    pub fn areas(&self, area: Rect) -> Vec<(PaneId, Rect)> {
        match self {
            Tree::Pane(id) => vec![(*id, area)],
            Tree::Split {
                across,
                share,
                parts,
            } => {
                let [first, second] = cut(area, *across, *share, parts);
                let mut areas = parts[0].areas(first);
                areas.extend(parts[1].areas(second));
                areas
            }
        }
    }

    /// Splits pane `at`, `new` going to its `side`. Returns whether there was room, or else
    /// changes nothing.
    pub fn split(&mut self, area: Rect, at: PaneId, side: Side, new: PaneId) -> bool {
        let room = (self.areas(area).into_iter())
            .find(|(id, _)| *id == at)
            .is_some_and(|(_, rect)| match side.across() {
                true => rect.width / 2 >= LEAST.0,
                false => rect.height / 2 >= LEAST.1,
            });
        if room && let Some(leaf) = self.leaf(at) {
            let (first, second) = match side.onward() {
                true => (at, new),
                false => (new, at),
            };
            *leaf = Tree::split_of(side.across(), 0.5, Tree::Pane(first), Tree::Pane(second));
        }
        room
    }

    fn leaf(&mut self, id: PaneId) -> Option<&mut Tree> {
        match self {
            Tree::Pane(pane) => (*pane == id).then_some(self),
            Tree::Split { parts, .. } => parts.iter_mut().find_map(|part| part.leaf(id)),
        }
    }

    /// Takes pane `id` out, its neighbour taking its room. Returns the pane now nearest to where
    /// it was, or `None` when it's the only one, which stays.
    pub fn close(&mut self, id: PaneId) -> Option<PaneId> {
        let Tree::Split { parts, .. } = self else {
            return None;
        };
        for (at, other) in [(0, 1), (1, 0)] {
            if parts[at] == Tree::Pane(id) {
                let left = std::mem::replace(&mut parts[other], Tree::Pane(id));
                let panes = left.panes();
                *self = left;
                return if at == 0 { panes.first() } else { panes.last() }.copied();
            }
        }
        parts.iter_mut().find_map(|part| part.close(id))
    }

    /// The border at `column`, `row`: the free columns between panes side by side, or the header of
    /// the lower of two one over the other.
    pub fn border_at(&self, area: Rect, column: u16, row: u16) -> Option<Border> {
        let Tree::Split {
            across,
            share,
            parts,
        } = self
        else {
            return None;
        };
        let at = Position::new(column, row);
        let [first, second] = cut(area, *across, *share, parts);
        let (edge, along) = match across {
            true => (second.x, column),
            false => (second.y, row),
        };
        if area.contains(at) && !first.is_empty() && !second.is_empty() && {
            along == edge || (*across && along + 1 == edge)
        } {
            return Some(Vec::new());
        }
        [first, second]
            .into_iter()
            .enumerate()
            .find_map(|(part, rect)| {
                let mut way = parts[part].border_at(rect, column, row)?;
                way.insert(0, part == 1);
                Some(way)
            })
    }

    /// Where `border`'s second part starts: its column, or its row.
    pub fn edge(&self, area: Rect, border: &[bool]) -> Option<u16> {
        let Tree::Split {
            across,
            share,
            parts,
        } = self
        else {
            return None;
        };
        let rects = cut(area, *across, *share, parts);
        match border.split_first() {
            None if *across => Some(rects[1].x),
            None => Some(rects[1].y),
            Some((&part, rest)) => parts[usize::from(part)].edge(rects[usize::from(part)], rest),
        }
    }

    /// Whether `border` is between parts side by side, so it moves along a row.
    pub fn is_across(&self, border: &[bool]) -> bool {
        match (self, border.split_first()) {
            (Tree::Split { across, .. }, None) => *across,
            (Tree::Split { parts, .. }, Some((&part, rest))) => {
                parts[usize::from(part)].is_across(rest)
            }
            (Tree::Pane(_), _) => false,
        }
    }

    /// Moves `border` for its second part to start at `edge`, a column or a row, as near as
    /// leaves every pane its [`LEAST`].
    pub fn drag(&mut self, area: Rect, border: &[bool], edge: u16) {
        let Tree::Split {
            across,
            share,
            parts,
        } = self
        else {
            return;
        };
        if let Some((&part, rest)) = border.split_first() {
            let rect = cut(area, *across, *share, parts)[usize::from(part)];
            return parts[usize::from(part)].drag(rect, rest, edge);
        }
        let (start, total) = match across {
            true => (area.x, area.width),
            false => (area.y, area.height),
        };
        if total > 0 {
            let asked = f32::from(edge.saturating_sub(start)) / f32::from(total);
            // As it's drawn, so a border pushed past its end comes back at once.
            let [first, _] = cut(area, *across, asked, parts);
            let drawn = if *across { first.width } else { first.height };
            *share = f32::from(drawn) / f32::from(total);
        }
    }

    /// Moves a border of pane `id` by `step` cells towards `side`: the one on that side, or if
    /// that's the screen's edge, the one opposite. Returns whether it has one.
    pub fn resize(&mut self, area: Rect, id: PaneId, side: Side, step: u16) -> bool {
        let Some(border) = self.border_of(id, side) else {
            return false;
        };
        if let Some(edge) = self.edge(area, &border) {
            let edge = match side.onward() {
                true => edge.saturating_add(step),
                false => edge.saturating_sub(step),
            };
            self.drag(area, &border, edge);
        }
        true
    }

    /// The nearest border of pane `id` on `side`, or else opposite.
    fn border_of(&self, id: PaneId, side: Side) -> Option<Border> {
        let mut way = Vec::new();
        let (mut on_side, mut opposite) = (None, None);
        let mut node = self;
        while let Tree::Split { across, parts, .. } = node {
            let second = parts[1].panes().contains(&id);
            if *across == side.across() {
                // In the first part, the border is after it.
                let nearest = if second == side.onward() {
                    &mut opposite
                } else {
                    &mut on_side
                };
                *nearest = Some(way.clone());
            }
            way.push(second);
            node = &parts[usize::from(second)];
        }
        (*node == Tree::Pane(id)).then(|| on_side.or(opposite))?
    }

    /// The pane on `side` of pane `from`, across from its middle.
    pub fn beside(&self, area: Rect, from: PaneId, side: Side) -> Option<PaneId> {
        let areas = self.areas(area);
        let (_, rect) = *areas.iter().find(|(id, _)| *id == from)?;
        let middle = (rect.x + rect.width / 2, rect.y + rect.height / 2);
        let (x, y) = match side {
            Side::Left => (rect.x.checked_sub(1)?, middle.1),
            Side::Right => (rect.right(), middle.1),
            Side::Up => (middle.0, rect.y.checked_sub(1)?),
            Side::Down => (middle.0, rect.bottom()),
        };
        (areas.iter())
            .find(|(_, rect)| rect.contains(Position::new(x, y)))
            .map(|&(id, _)| id)
    }

    /// Puts panes `a` and `b` in each other's place. Their sizes stay where they were.
    pub fn swap(&mut self, a: PaneId, b: PaneId) {
        match self {
            Tree::Pane(id) if *id == a => *id = b,
            Tree::Pane(id) if *id == b => *id = a,
            Tree::Pane(_) => {}
            Tree::Split { parts, .. } => parts.iter_mut().for_each(|part| part.swap(a, b)),
        }
    }

    /// Turns the split that holds pane `id` between side by side and one over the other, unless
    /// that would leave a pane in `area` less than its [`LEAST`]. Returns whether it did.
    pub fn turn(&mut self, area: Rect, id: PaneId) -> bool {
        let mut turned = self.clone();
        let Some(across) = turned.holding(id) else {
            return false;
        };
        *across = !*across;
        let fits = turned.least(true) <= area.width && turned.least(false) <= area.height;
        if fits {
            *self = turned;
        }
        fits
    }

    /// Whether the split right above pane `id` is side by side, to change.
    fn holding(&mut self, id: PaneId) -> Option<&mut bool> {
        let Tree::Split { across, parts, .. } = self else {
            return None;
        };
        if parts.contains(&Tree::Pane(id)) {
            return Some(across);
        }
        parts.iter_mut().find_map(|part| part.holding(id))
    }

    /// Gives the panes of each row the same width, and of each column the same height.
    pub fn even(&mut self) {
        if let Tree::Split {
            across,
            share,
            parts,
        } = self
        {
            let [first, second] = [0, 1].map(|part| parts[part].run(*across));
            *share = first as f32 / (first + second) as f32;
            parts.iter_mut().for_each(Tree::even);
        }
    }

    /// How many panes long it is along a row, or a column.
    fn run(&self, along: bool) -> usize {
        match self {
            Tree::Pane(_) => 1,
            Tree::Split { across, parts, .. } => {
                let [first, second] = [0, 1].map(|part| parts[part].run(along));
                match *across == along {
                    true => first + second,
                    false => first.max(second),
                }
            }
        }
    }

    /// As a session saves it, with what `pane` says of each pane.
    pub fn save(&self, pane: &mut dyn FnMut(PaneId) -> Value) -> Value {
        match self {
            Tree::Pane(id) => pane(*id),
            Tree::Split {
                across,
                share,
                parts,
            } => json!({
                "split": if *across { "across" } else { "down" },
                "share": f64::from(*share),
                "parts": [parts[0].save(pane), parts[1].save(pane)],
            }),
        }
    }

    /// The layout `saved` gave, each pane opened by `pane`. The neighbour of one it can't open
    /// takes its room.
    pub fn restore(saved: &Value, pane: &mut dyn FnMut(&Value) -> Option<PaneId>) -> Option<Tree> {
        let Some(split) = saved["split"].as_str() else {
            return pane(saved).map(Tree::Pane);
        };
        let first = Tree::restore(&saved["parts"][0], pane);
        let second = Tree::restore(&saved["parts"][1], pane);
        let (first, second) = match (first, second) {
            (Some(first), Some(second)) => (first, second),
            (one, other) => return one.or(other),
        };
        let share = (saved["share"].as_f64())
            .filter(|share| (0.0..=1.0).contains(share))
            .unwrap_or(0.5);
        Some(Tree::split_of(
            split == "across",
            share as f32,
            first,
            second,
        ))
    }
}

/// `area` cut in two by a split: the first part gets `share` of it, or as near as leaves every
/// pane its [`LEAST`]. When they don't all fit, each part gets room by what it needs.
fn cut(area: Rect, across: bool, share: f32, parts: &[Tree; 2]) -> [Rect; 2] {
    let total = if across { area.width } else { area.height };
    let [least, rest] = [0, 1].map(|part| parts[part].least(across));
    let first = match least.checked_add(rest) {
        Some(needed) if needed <= total => {
            ((f32::from(total) * share).round() as u16).clamp(least, total - rest)
        }
        _ => {
            let needed = u32::from(least) + u32::from(rest);
            (u32::from(total) * u32::from(least) / needed) as u16
        }
    };
    match across {
        true => [
            Rect {
                width: first,
                ..area
            },
            Rect {
                x: area.x + first,
                width: total - first,
                ..area
            },
        ],
        false => [
            Rect {
                height: first,
                ..area
            },
            Rect {
                y: area.y + first,
                height: total - first,
                ..area
            },
        ],
    }
}

#[cfg(test)]
#[path = "../tests/unit/layout.rs"]
mod tests;
