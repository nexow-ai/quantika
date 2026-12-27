//! A window: its tabs, the one in front, and where everything in it is.

use std::error::Error;
use std::num::NonZeroU16;
use std::time::Instant;

use unicode_width::UnicodeWidthStr;
use winit::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
use winit::event::{MouseButton, MouseScrollDelta};
use winit::event_loop::{ActiveEventLoop, EventLoopProxy};
use winit::keyboard::ModifiersState;
use winit::platform::{wayland::WindowAttributesExtWayland, x11::WindowAttributesExtX11};
use winit::window::{CursorIcon, Fullscreen, ResizeDirection, Window, WindowAttributes};

use crate::backdrop::{self, Wallpaper};
use crate::gl::{self, Gl};
use crate::intro::Intro;
use crate::keys::{self, Mouse};
use crate::paint::interface::{self, Area, Shape, Side, Size as Type, Span};
use crate::paint::{Canvas, Cursor, Painter};
use crate::tab::{Boxes, Look, Size, Tab};

/// The text's size in points, and the sizes Ctrl++ and Ctrl+- stop at.
const POINTS: f32 = 11.0;
const SMALLEST: f32 = 6.0;
const LARGEST: f32 = 40.0;
/// The window's opacity until quantika-cli says another: its `DEFAULT_OPACITY`.
const OPACITY: f32 = 1.0;
/// The least room around the cells, in pixels: the window is resized by it.
const MARGIN: u32 = 4;

/// What was last drawn, to draw again only what changed.
#[derive(Default, PartialEq)]
struct Scene {
    pane: u64,
    size: (u32, u32),
    cell: (u32, u32),
    bar: String,
    look: Look,
    opacity: f32,
    glass: Boxes,
    panes: Boxes,
}

/// A row as it was last drawn: its cells, which of them are in the interface's type, and the shapes
/// behind them, each with whether it's under the popups.
#[derive(PartialEq)]
struct Row {
    cells: Vec<vt100::Cell>,
    spans: Vec<Span>,
    shapes: Vec<(Shape, bool)>,
}

/// What a backdrop's base was drawn for: the window's size, the look, the opacity and the
/// wallpaper shown, which may still be the one before the look's.
type BaseKey = ((u32, u32), Look, f32, Option<String>);

pub struct Win {
    pub tabs: Vec<Tab>,
    pub active: usize,
    /// When the desktop last asked to close it.
    pub closing: Option<Instant>,
    points: f32,
    painter: Painter,
    canvas: Canvas,
    scene: Scene,
    wallpaper: Wallpaper,
    /// Told when a wallpaper has been read.
    wake: EventLoopProxy<crate::Event>,
    /// The welcome when the app opens, while it plays.
    pub intro: Option<Intro>,
    /// The backdrop's base, what it was drawn for, and whether it has a wallpaper, which glass
    /// blurs.
    base: Option<(BaseKey, Vec<[u8; 4]>, bool)>,
    rows: Vec<Row>,
    cursor: Option<(u16, Cursor)>,
    focused: bool,
    /// The mouse: the cell it's on, its pixel from the first cell's corner, the button held,
    /// and the wheel's part of a step.
    at: (u16, u16),
    pixel: (u32, u32),
    edge: Option<ResizeDirection>,
    held: Option<MouseButton>,
    wheel: f64,
    gl: Gl,
    /// Last, as the surface in `gl` is on it.
    pub window: Window,
}

/// How many rows and columns fit in `size` pixels, and where the first is: what's left over is
/// split evenly between the top and the bottom, and between the sides, which get as many columns as
/// leave them closest to that.
fn fit(size: (u32, u32), cell: (u32, u32)) -> ((u16, u16), (u32, u32)) {
    let rows = (size.1.saturating_sub(2 * MARGIN) / cell.1).max(1);
    let top = size.1.saturating_sub(rows * cell.1) / 2;
    let room = size.0.saturating_sub(2 * top);
    let mut columns = ((room + cell.0 / 2) / cell.0).max(1);
    if size.0.saturating_sub(columns * cell.0) < 2 * MARGIN && columns > 1 {
        columns -= 1;
    }
    let left = size.0.saturating_sub(columns * cell.0) / 2;
    ((rows as u16, columns as u16), (left, top))
}

/// The edge or corner of a window of `size` that `at` is on, to resize it by: it has no frame.
fn edge(at: PhysicalPosition<f64>, size: (u32, u32)) -> Option<ResizeDirection> {
    use ResizeDirection::*;
    let near = f64::from(MARGIN);
    let (west, north) = (at.x < near, at.y < near);
    let (east, south) = (
        at.x >= f64::from(size.0) - near,
        at.y >= f64::from(size.1) - near,
    );
    Some(match (west, east, north, south) {
        (true, _, true, _) => NorthWest,
        (_, true, true, _) => NorthEast,
        (true, _, _, true) => SouthWest,
        (_, true, _, true) => SouthEast,
        (true, ..) => West,
        (_, true, ..) => East,
        (_, _, true, _) => North,
        (_, _, _, true) => South,
        _ => return None,
    })
}

/// How many agents of a tab wait on an answer, from its `QUANTIKA_AGENTS`.
fn waiting(agents: &str) -> &str {
    let count = agents.split(' ').next().unwrap_or_default();
    if count == "0" { "" } else { count }
}

/// What a click on the tabs' row does.
#[derive(Debug, PartialEq)]
pub enum OnBar {
    Tab(usize),
    New,
}

impl Win {
    /// Opens over the `whole` screen, or else up to the desktop's bars.
    pub fn new(
        event_loop: &ActiveEventLoop,
        wake: EventLoopProxy<crate::Event>,
        whole: bool,
    ) -> Result<Win, Box<dyn Error>> {
        // No frame, as the app fills it: the desktop's own keys move it. It opens filling the
        // screen, and Alt+Enter brings it down to its size.
        let attributes = WindowAttributes::default()
            .with_title("Quantika")
            .with_decorations(false)
            .with_transparent(true)
            .with_inner_size(LogicalSize::new(1280, 800))
            .with_fullscreen(whole.then_some(Fullscreen::Borderless(None)))
            .with_maximized(!whole);
        // By this name the desktop finds its menu entry, and so its icon.
        let attributes = WindowAttributesExtX11::with_name(attributes, "quantika", "quantika");
        let attributes = WindowAttributesExtWayland::with_name(attributes, "quantika", "quantika");
        let (window, gl) = gl::window(event_loop, attributes)?;
        window.set_ime_allowed(true); // Accents and other alphabets.
        let painter = Painter::new(pixels(POINTS, &window));
        Ok(Win {
            tabs: Vec::new(),
            active: 0,
            closing: None,
            points: POINTS,
            painter,
            canvas: Canvas::new(0, 0),
            scene: Scene::default(),
            wallpaper: Wallpaper::default(),
            wake,
            intro: None,
            base: None,
            rows: Vec::new(),
            cursor: None,
            focused: true,
            at: (0, 0),
            pixel: (0, 0),
            edge: None,
            held: None,
            wheel: 0.0,
            gl,
            window,
        })
    }

    /// Whether it fills the screen, all of it or up to the desktop's bars.
    fn filled(&self) -> bool {
        self.window.fullscreen().is_some() || self.window.is_maximized()
    }

    /// Fills the `whole` screen, or else up to the desktop's bars, or with `None` comes down to
    /// its own size.
    pub fn fill(&self, whole: Option<bool>) {
        let full = whole == Some(true);
        self.window
            .set_fullscreen(full.then_some(Fullscreen::Borderless(None)));
        self.window.set_maximized(whole == Some(false));
    }

    /// Alt+Enter: down to its own size, or back to filling the screen, the `whole` of it or not.
    pub fn toggle_fill(&self, whole: bool) {
        self.fill((!self.filled()).then_some(whole));
    }

    pub fn front(&self) -> Option<&Tab> {
        self.tabs.get(self.active)
    }

    /// Whether this draws the tabs, on a row of its own: a project's quantika-cli draws them
    /// itself, with a menu, but the welcome doesn't.
    fn bar(&self) -> bool {
        self.tabs.len() > 1 && self.front().is_some_and(|tab| tab.said().welcome)
    }

    fn size(&self) -> (u32, u32) {
        let PhysicalSize { width, height } = self.window.inner_size();
        (width, height)
    }

    /// The size a tab has here.
    pub fn tab_size(&self) -> Size {
        let (width, height) = self.painter.cell;
        let ((rows, columns), _) = fit(self.size(), self.painter.cell);
        let rows = rows.saturating_sub(self.bar() as u16).max(1);
        (rows, columns, width, height)
    }

    /// Gives the tab in front the size it has now. The others get theirs as they come there.
    pub fn arrange(&mut self) {
        let size = self.tab_size();
        if let Some(tab) = self.tabs.get_mut(self.active) {
            tab.resize(size);
            let title = match tab.title() {
                "Quantika" => "Quantika".to_owned(),
                title => format!("{title} - Quantika"),
            };
            self.window.set_title(&title);
        }
        self.window.request_redraw();
    }

    pub fn activate(&mut self, tab: usize) {
        self.active = tab.min(self.tabs.len().saturating_sub(1));
        // A project rests while another is in front. One that's only starting doesn't.
        if let Some(tab) = self.front().filter(|tab| tab.root().is_some()) {
            tab.send(keys::SHOWN);
        }
        self.arrange();
    }

    /// Goes `by` tabs on, and round.
    pub fn cycle(&mut self, by: isize) {
        let count = self.tabs.len().max(1) as isize;
        self.activate((self.active as isize + by).rem_euclid(count) as usize);
    }

    /// Moves tab `from` to place `to`, in front.
    pub fn move_tab(&mut self, from: usize, to: usize) {
        let tab = self.tabs.remove(from);
        let to = to.min(self.tabs.len());
        self.tabs.insert(to, tab);
        self.activate(to);
    }

    /// Adds `tab` after the one in front, or at `at`, and goes to it.
    pub fn add(&mut self, tab: Tab) {
        let at = (self.active + 1).min(self.tabs.len());
        self.tabs.insert(at, tab);
        self.activate(at);
    }

    pub fn remove(&mut self, at: usize) -> Tab {
        let tab = self.tabs.remove(at);
        let front = if at < self.active {
            self.active - 1
        } else {
            self.active
        };
        self.activate(front);
        tab
    }

    /// Makes the text `by` points larger, or with none its own size again.
    pub fn zoom(&mut self, by: Option<f32>) {
        self.points = by.map_or(POINTS, |by| (self.points + by).clamp(SMALLEST, LARGEST));
        self.rescale();
    }

    /// After the text's size or the screen's scale changed.
    pub fn rescale(&mut self) {
        self.painter.resize(pixels(self.points, &self.window));
        self.arrange();
    }

    pub fn focus(&mut self, focused: bool) {
        self.focused = focused;
        self.window.request_redraw();
    }

    /// The tabs' row as text, and each tab's columns on it, then the +'s.
    fn bar_text(&self) -> (String, Vec<std::ops::Range<u16>>) {
        let (mut text, mut places, mut at) = (String::new(), Vec::new(), 0);
        let titles = (self.tabs.iter().enumerate()).map(|(index, tab)| {
            let waiting = waiting(&tab.said().agents);
            let mark = if waiting.is_empty() {
                String::new()
            } else {
                format!(" ?{waiting}")
            };
            let style = if index == self.active {
                "1;7"
            } else {
                "38;2;138;144;162"
            };
            (style, format!(" {}: {}{mark} ", index + 1, tab.title()))
        });
        for (style, title) in titles.chain([("37", " + ".to_owned())]) {
            let width = title.width() as u16;
            places.push(at..at + width);
            at += width;
            text += &format!("\x1b[{style}m{title}\x1b[m");
        }
        (text, places)
    }

    /// Draws it all again: a wallpaper it waited for has been read.
    pub fn redraw(&mut self) {
        self.scene = Scene::default();
        self.window.request_redraw();
    }

    /// Draws what changed since the last time.
    pub fn draw(&mut self) -> Result<(), Box<dyn Error>> {
        let size = self.size();
        let Some(tab) = self
            .tabs
            .get(self.active)
            .filter(|_| size.0 > 0 && size.1 > 0)
        else {
            return Ok(());
        };
        let cell = self.painter.cell;
        let ((_, columns), (left, top)) = fit(size, cell);
        let (screen, said) = (tab.screen(), tab.said());
        let bar = if self.bar() {
            self.bar_text().0
        } else {
            String::new()
        };
        let scene = Scene {
            pane: tab.pane,
            size,
            cell,
            look: said.look.clone(),
            opacity: said.opacity.unwrap_or(OPACITY),
            glass: said.glass.clone(),
            panes: said.panes.clone(),
            bar,
        };
        let all = scene != self.scene;
        let shift = u16::from(!scene.bar.is_empty());
        if all {
            let pixels = (size.0 as usize, size.1 as usize);
            if (self.canvas.width, self.canvas.height) != pixels {
                self.canvas = Canvas::new(pixels.0, pixels.1);
            }
            let wallpaper = (self.wallpaper).get(&scene.look.wallpaper, size, &self.wake);
            let shown = wallpaper.map(|(name, _)| name.to_owned());
            let key = (size, scene.look.clone(), scene.opacity, shown);
            if self.base.as_ref().is_none_or(|(drawn, ..)| *drawn != key) {
                let picture = wallpaper.map(|(_, pixels)| pixels);
                let base = backdrop::base(pixels, &scene.look, scene.opacity, picture);
                self.base = Some((key, base, picture.is_some()));
            }
            if let Some((_, base, blur)) = &self.base {
                self.canvas.backdrop.clone_from(base);
                let grid = ((left, top + u32::from(shift) * cell.1), cell);
                let (pixels, width) = (&mut self.canvas.backdrop, size.0 as usize);
                let (look, opacity) = (&scene.look, scene.opacity);
                backdrop::panes(pixels, width, &scene.panes, look, opacity, grid, *blur);
                backdrop::glass(pixels, width, &scene.glass, look, grid, *blur);
            }
            self.canvas.background(0..size.1 as usize);
            self.rows.clear();
        }

        let cells = |screen: &vt100::Screen, row: u16| -> Vec<vt100::Cell> {
            (0..columns)
                .filter_map(|column| screen.cell(row, column).cloned())
                .collect()
        };
        let cursor = (!screen.hide_cursor()).then(|| {
            let (row, column) = screen.cursor_position();
            (row, (column, screen.cursor_style(), self.focused))
        });
        let mut changed: Option<(usize, usize)> = all.then_some((0, size.1 as usize));
        if all && shift == 1 {
            let one = NonZeroU16::MIN;
            let width = NonZeroU16::new(columns).unwrap_or(one);
            let mut bar = vt100::Parser::new(one, width, 0);
            bar.process(format!("\x1b[?7l{}", scene.bar).as_bytes());
            let row = cells(bar.screen(), 0);
            let area = Area {
                text: Some((Side::Auto, Type::Body)),
                at: [0, 0, columns, 1],
            };
            let spans = [(0..row.len(), area)];
            let (at, line) = ((left, top), (&row[..], &spans[..]));
            (self.painter).row(
                &mut self.canvas,
                at,
                0,
                line,
                &scene.look,
                &said.pictures,
                None,
            );
        }
        let on = |cursor: Option<(u16, Cursor)>, row: usize| {
            cursor.filter(|&(at, _)| usize::from(at) == row)
        };
        let rows: Vec<Row> = (0..screen.size().0.get())
            .map(|row| {
                let shapes = said.shapes.iter().enumerate();
                let here = |shape: &Shape| {
                    let [_, y, _, height] = shape.at;
                    (y..y.saturating_add(height)).contains(&row)
                };
                let cells = cells(screen, row);
                Row {
                    spans: interface::spans(&said.areas, row, cells.len() as u16),
                    cells,
                    shapes: (shapes.filter(|(_, shape)| here(shape)))
                        .map(|(at, shape)| (*shape, at < said.under))
                        .collect(),
                }
            })
            .collect();
        let mut stale: Vec<bool> = (rows.iter().enumerate())
            .map(|(at, row)| {
                self.rows.get(at) != Some(row) || on(cursor, at) != on(self.cursor, at)
            })
            .collect();
        // A big line is on each of its rows, as much of it as no popup covers.
        let big: Vec<Span> = (said.areas.iter())
            .filter(|area| area.is_big() && area.rows().end <= rows.len())
            .filter_map(|area| {
                let mut on = rows[area.rows()].iter();
                let first = on.next()?.spans.iter().find(|(_, of)| of == area)?;
                on.all(|row| row.spans.contains(first))
                    .then(|| first.clone())
            })
            .collect();
        for (_, area) in &big {
            if stale[area.rows()].contains(&true) {
                stale[area.rows()].fill(true);
            }
        }
        let grid = (left, top + u32::from(shift) * cell.1);
        for (at, row) in rows.iter().enumerate().filter(|(at, _)| stale[*at]) {
            let y = grid.1 + at as u32 * cell.1;
            let (from, to) = (y as usize, (y + cell.1).min(size.1) as usize);
            if from >= to {
                break; // Not resized yet.
            }
            if !all {
                self.canvas.background(from..to);
            }
            for (shape, under) in &row.shapes {
                let holes: &[_] = if *under { &scene.glass.all } else { &[] };
                let canvas = &mut self.canvas;
                interface::shape(canvas, (grid, cell), from..to, shape, &scene.look, holes);
            }
            let cursor = on(cursor, at).map(|(_, cursor)| cursor);
            let line = (&row.cells[..], &row.spans[..]);
            let (look, pictures) = (&scene.look, &said.pictures);
            (self.painter).row(
                &mut self.canvas,
                (left, y),
                at as u16,
                line,
                look,
                pictures,
                cursor,
            );
            changed = Some(changed.map_or((from, to), |(a, b)| (a.min(from), b.max(to))));
        }
        for span in big.iter().filter(|(_, area)| stale[area.rows().start]) {
            let area = &span.1;
            let first = area.rows().start;
            let y = grid.1 + first as u32 * cell.1;
            self.painter.big(
                &mut self.canvas,
                (left, y),
                &rows[first].cells,
                span,
                &scene.look,
            );
        }
        self.rows = rows;
        // From the tab's first cell to the window's corner.
        let down = i32::from(shift) * cell.1 as i32 + top as i32;
        let lines: Vec<_> = (said.lines.iter())
            .map(|&(color, line)| {
                let [x, y, wide, tall] = line.map(i32::from);
                (color, [x + left as i32, y + down, wide, tall])
            })
            .collect();
        (self.scene, self.cursor) = (scene, cursor);
        let (from, to) = changed.unwrap_or((0, 0));
        if let Some(intro) = &mut self.intro {
            let whole = 0..self.canvas.height;
            match intro.draw(&self.canvas, &mut self.painter) {
                Some(frame) => return self.gl.show(&self.window, frame, whole, &[]),
                // What it covered, back.
                None => {
                    self.intro = None;
                    return self.gl.show(&self.window, &self.canvas, whole, &lines);
                }
            }
        }
        self.gl.show(&self.window, &self.canvas, from..to, &lines)
    }

    /// Sends the tab in front what the mouse did, when it listens: where, in cells, or in
    /// pixels when it asked.
    fn report(&self, what: Mouse, mods: ModifiersState) {
        let Some(tab) = self.front() else {
            return;
        };
        if tab.screen().mouse_protocol_mode() == vt100::MouseProtocolMode::None {
            return;
        }
        let bar = self.bar() as u16;
        let at = match tab.said().pixel_mouse {
            true => {
                let top = u32::from(bar) * self.painter.cell.1;
                let short = |pixels: u32| pixels.min(u16::MAX.into()) as u16;
                (self.pixel.1.checked_sub(top)).map(|y| (short(self.pixel.0), short(y)))
            }
            false => self.at.1.checked_sub(bar).map(|row| (self.at.0, row)),
        };
        if let Some(at) = at {
            tab.send(keys::mouse(what, at, mods));
        }
    }

    pub fn mouse_moved(&mut self, to: PhysicalPosition<f64>, mods: ModifiersState) {
        let edge = edge(to, self.size()).filter(|_| !self.filled());
        if edge != self.edge {
            self.edge = edge;
            let icon = edge.map_or(CursorIcon::Default, CursorIcon::from);
            self.window.set_cursor(icon);
        }
        let ((rows, columns), (left, top)) = fit(self.size(), self.painter.cell);
        let cell = |at: f64, from: u32, size: u32, count: u16| {
            let at = (at - f64::from(from)) / f64::from(size);
            at.clamp(0.0, f64::from(count - 1)) as u16
        };
        let at = (
            cell(to.x, left, self.painter.cell.0, columns),
            cell(to.y, top, self.painter.cell.1, rows),
        );
        let pixel = |at: f64, from: u32, size: u32, count: u16| {
            let last = f64::from(size) * f64::from(count) - 1.0;
            (at - f64::from(from)).clamp(0.0, last.max(0.0)) as u32
        };
        let pixel = (
            pixel(to.x, left, self.painter.cell.0, columns),
            pixel(to.y, top, self.painter.cell.1, rows),
        );
        let in_pixels = self.front().is_some_and(|tab| tab.said().pixel_mouse);
        if at != self.at || (in_pixels && pixel != self.pixel) {
            (self.at, self.pixel) = (at, pixel);
            self.report(Mouse::Move(self.held), mods);
        }
        self.pixel = pixel;
    }

    /// The mouse left the window: a tab that listens in pixels hears of it as a move far past its
    /// last cell, so nothing goes on following it. A button held goes on being followed outside.
    pub fn mouse_left(&mut self, mods: ModifiersState) {
        if self.held.is_none() && self.front().is_some_and(|tab| tab.said().pixel_mouse) {
            let far = u32::from(u16::MAX) - 1; // Reports count from 1.
            self.pixel = (far, far);
            self.report(Mouse::Move(None), mods);
        }
    }

    /// A button went down or up. Returns what it was on, if that's the tabs' row.
    pub fn mouse_button(
        &mut self,
        button: MouseButton,
        down: bool,
        mods: ModifiersState,
    ) -> Option<OnBar> {
        if let (Some(edge), true, MouseButton::Left) = (self.edge, down, button) {
            let _ = self.window.drag_resize_window(edge);
            return None;
        }
        self.held = down.then_some(button);
        if self.bar() && self.at.1 == 0 {
            let (_, places) = self.bar_text();
            let place = places.iter().position(|place| place.contains(&self.at.0));
            return place
                .filter(|_| down)
                .map(|place| match place == self.tabs.len() {
                    true => OnBar::New,
                    false => OnBar::Tab(place),
                });
        }
        let what = if down {
            Mouse::Down(button)
        } else {
            Mouse::Up(button)
        };
        self.report(what, mods);
        None
    }

    pub fn mouse_wheel(&mut self, by: MouseScrollDelta, mods: ModifiersState) {
        self.wheel += match by {
            MouseScrollDelta::LineDelta(_, lines) => f64::from(lines),
            MouseScrollDelta::PixelDelta(by) => by.y / f64::from(self.painter.cell.1),
        };
        while self.wheel.abs() >= 1.0 {
            let way = if self.wheel > 0.0 {
                Mouse::Up1
            } else {
                Mouse::Down1
            };
            self.report(way, mods);
            self.wheel -= self.wheel.signum();
        }
    }
}

/// `points` as pixels on `window`'s screen.
fn pixels(points: f32, window: &Window) -> f32 {
    points * 96.0 / 72.0 * window.scale_factor() as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_fill_the_window_with_even_margins() {
        // 34 rows of 23 leave 18 for both margins, and the sides get about as much.
        assert_eq!(fit((1280, 800), (9, 23)), ((34, 140), (10, 9)));
        assert_eq!(
            fit((10, 10), (9, 23)),
            ((1, 1), (0, 0)),
            "a window too small"
        );
    }

    #[test]
    fn its_edges_resize_it() {
        let at = |x: f64, y: f64| edge(PhysicalPosition::new(x, y), (100, 50));
        assert_eq!(at(0.0, 0.0), Some(ResizeDirection::NorthWest));
        assert_eq!(at(99.0, 25.0), Some(ResizeDirection::East));
        assert_eq!(at(50.0, 49.0), Some(ResizeDirection::South));
        assert_eq!(at(50.0, 25.0), None);
    }
}
