//! Surfaces in 3D: a value over a grid of two others, drawn in pixels with tiny-skia as a mesh
//! seen from an angle the user turns, each patch the color of its value and shaded by a light,
//! the farthest first. Transparent behind, like `chart`'s pictures. Its labels are the caller's,
//! in cells, with [`arrows`] to say which way each axis runs on the screen.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::SyncSender;
use std::thread;
use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, MouseButton, MouseEvent, MouseEventKind};
use image::RgbaImage;
use resvg::tiny_skia::{FillRule, Paint, Path, PathBuilder, Pixmap, Stroke, Transform};

use crate::app::Event;
use crate::theme::{self, MUTED};

/// How tall the box it's drawn in is, its floor's sides being 1.
const HEIGHT: f64 = 0.6;

/// Where the light comes from: above, and from a side, so a patch's shade changes as it turns.
const LIGHT: [f64; 3] = [-0.36, -0.48, 0.8];

/// The most lines of the mesh drawn each way: a dense one would be all lines.
const LINES: usize = 24;

/// How fast it spins, in degrees a second, and how often it's drawn meanwhile: 8 times a second,
/// as each time is a whole picture to draw, send and paint again.
const SPIN: f64 = 24.0;
const SPIN_FRAME: Duration = Duration::from_millis(125);

/// A value over a grid: `zs` row by row, a value for each of `xs` in a row for each of `ys`, NaN
/// where there's none. Where each column and row is needn't be even, but is in order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub xs: Vec<f64>,
    pub ys: Vec<f64>,
    pub zs: Vec<f64>,
}

impl Mesh {
    /// Its least value and its most, if it has any.
    pub fn range(&self) -> Option<(f64, f64)> {
        ends(&self.zs)
    }

    fn at(&self, column: usize, row: usize) -> f64 {
        self.zs[row * self.xs.len() + column]
    }
}

fn ends(values: &[f64]) -> Option<(f64, f64)> {
    let finite = values.iter().copied().filter(|value| value.is_finite());
    finite.fold(None, |ends, value| {
        Some(ends.map_or((value, value), |(low, high): (f64, f64)| {
            (low.min(value), high.max(value))
        }))
    })
}

/// How it's seen: turned around the upright and tipped toward the viewer, in degrees, and how
/// big.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Angle {
    pub turn: f64,
    pub tip: f64,
    pub zoom: f64,
}

impl Default for Angle {
    fn default() -> Angle {
        Angle {
            turn: -30.0,
            tip: 28.0,
            zoom: 1.0,
        }
    }
}

impl Angle {
    /// Where a point of the box shows, its x and y from -0.5 to 0.5 and its height from
    /// -HEIGHT/2 to HEIGHT/2: how far right, up and away, in its floor's sides.
    fn view(self, [x, y, z]: [f64; 3]) -> [f64; 3] {
        let (turn, tip) = (self.turn.to_radians(), self.tip.to_radians());
        let across = x * turn.cos() - y * turn.sin();
        let depth = x * turn.sin() + y * turn.cos();
        [
            across,
            depth * tip.sin() + z * tip.cos(),
            depth * tip.cos() - z * tip.sin(),
        ]
    }

    /// The pixels a side of the floor takes in a picture `width` by `height`: as many as fit
    /// however it's turned, so it doesn't grow and shrink as it spins.
    fn side(self, width: f64, height: f64) -> f64 {
        let tip = self.tip.to_radians();
        let tall = 2f64.sqrt() * tip.sin() + HEIGHT * tip.cos();
        (width / 2f64.sqrt()).min(height / tall) * 0.92 * self.zoom
    }
}

/// Which way x, then y, runs on the screen at `angle`: an arrow each.
pub fn arrows(angle: Angle) -> [char; 2] {
    const ARROWS: [char; 8] = ['→', '↗', '↑', '↖', '←', '↙', '↓', '↘'];
    let arrow = |[right, up, _]: [f64; 3]| {
        let eighth = (up.atan2(right) / std::f64::consts::FRAC_PI_4).round() as i64;
        ARROWS[eighth.rem_euclid(8) as usize]
    };
    [
        arrow(angle.view([1.0, 0.0, 0.0])),
        arrow(angle.view([0.0, 1.0, 0.0])),
    ]
}

/// `mesh` drawn `width` by `height` pixels as seen from `angle`, each patch in the color `color`
/// gives its value, over a floor and the box's back walls.
pub fn render(
    mesh: &Mesh,
    angle: Angle,
    color: &dyn Fn(f64) -> [u8; 3],
    width: u32,
    height: u32,
) -> Option<RgbaImage> {
    let mut pixmap = Pixmap::new(width.max(1), height.max(1))?;
    let (w, h) = (f64::from(pixmap.width()), f64::from(pixmap.height()));
    let side = angle.side(w, h);
    let place = |point: [f64; 3]| {
        let [right, up, away] = angle.view(point);
        (
            (w / 2.0 + right * side) as f32,
            (h / 2.0 - up * side) as f32,
            away,
        )
    };
    walls(&mut pixmap, &place);
    for (_, points, value, edges) in patches(mesh, &place) {
        let corners = points.map(&place);
        let Some(shape) = outline(&corners, &[0, 1, 2, 3], true) else {
            continue;
        };
        let [a, b, c, d] = points;
        let normal = cross(minus(c, a), minus(d, b));
        let length = dot(normal, normal).sqrt();
        let light = if length > 0.0 {
            dot(normal, LIGHT).abs() / length
        } else {
            1.0
        };
        let shade = 0.7 + 0.3 * light;
        let [r, g, b] = color(value).map(|channel| (f64::from(channel) * shade).round() as u8);
        let fill = paint([r, g, b], 245);
        pixmap.fill_path(
            &shape,
            &fill,
            FillRule::Winding,
            Transform::identity(),
            None,
        );
        // Its own color over its edges, or the patches' anti-aliased edges would show the
        // background between them.
        pixmap.stroke_path(&shape, &fill, &stroke(1.0), Transform::identity(), None);
        for edge in edges
            .iter()
            .filter_map(|&(from, to)| line(corners[from], corners[to]))
        {
            let ink = paint([0, 0, 0], 70);
            pixmap.stroke_path(&edge, &ink, &stroke(0.8), Transform::identity(), None);
        }
    }
    RgbaImage::from_raw(pixmap.width(), pixmap.height(), pixmap.take_demultiplied())
}

type Placed = (f32, f32, f64);

/// A patch to draw: how far away it is, its corners in the box, its value and which of its
/// edges are lines of the mesh, as pairs of corners.
type Patch = (f64, [[f64; 3]; 4], f64, Vec<(usize, usize)>);

/// `mesh`'s patches with a value at each corner, the farthest first.
fn patches(mesh: &Mesh, place: &dyn Fn([f64; 3]) -> Placed) -> Vec<Patch> {
    let (columns, rows) = (mesh.xs.len(), mesh.ys.len());
    let (Some(x), Some(y), Some(z)) = (ends(&mesh.xs), ends(&mesh.ys), mesh.range()) else {
        return Vec::new();
    };
    if columns < 2 || rows < 2 || mesh.zs.len() != columns * rows {
        return Vec::new();
    }
    let unit = |value: f64, (low, high): (f64, f64)| match high > low {
        true => (value - low) / (high - low) - 0.5,
        false => 0.0,
    };
    let point = |column: usize, row: usize| {
        let value = mesh.at(column, row);
        (value.is_finite()).then(|| {
            let (across, down) = (unit(mesh.xs[column], x), unit(mesh.ys[row], y));
            [across, down, unit(value, z) * HEIGHT]
        })
    };
    let (every_column, every_row) = ((columns - 1).div_ceil(LINES), (rows - 1).div_ceil(LINES));
    let mut patches = Vec::new();
    for row in 0..rows - 1 {
        for column in 0..columns - 1 {
            let corners = [
                (column, row),
                (column + 1, row),
                (column + 1, row + 1),
                (column, row + 1),
            ];
            let Some(points) = corners
                .map(|(column, row)| point(column, row))
                .into_iter()
                .collect::<Option<Vec<_>>>()
            else {
                continue;
            };
            let points: [[f64; 3]; 4] = [points[0], points[1], points[2], points[3]];
            let value = corners.iter().map(|&(c, r)| mesh.at(c, r)).sum::<f64>() / 4.0;
            let away = points.iter().map(|&point| place(point).2).sum::<f64>();
            let mut edges = Vec::new();
            if row.is_multiple_of(every_row) {
                edges.push((0, 1));
            }
            if row + 2 == rows {
                edges.push((3, 2));
            }
            if column.is_multiple_of(every_column) {
                edges.push((0, 3));
            }
            if column + 2 == columns {
                edges.push((1, 2));
            }
            patches.push((away, points, value, edges));
        }
    }
    patches.sort_by(|a, b| b.0.total_cmp(&a.0));
    patches
}

/// The floor, with lines across it, and the box's walls at the back: its uprights and their tops.
fn walls(pixmap: &mut Pixmap, place: &dyn Fn([f64; 3]) -> Placed) {
    let ink = theme::pixel(MUTED);
    let (low, high) = (-HEIGHT / 2.0, HEIGHT / 2.0);
    let at = |x: f64, y: f64, z: f64| place([x, y, z]);
    let corners = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)];
    let floor = corners.map(|(x, y)| at(x, y, low));
    if let Some(shape) = outline(&floor, &[0, 1, 2, 3], true) {
        let fill = paint(ink, 22);
        pixmap.fill_path(
            &shape,
            &fill,
            FillRule::Winding,
            Transform::identity(),
            None,
        );
    }
    let thin = |pixmap: &mut Pixmap, from: Placed, to: Placed, alpha: u8| {
        if let Some(shape) = line(from, to) {
            let stroke = stroke(1.0);
            pixmap.stroke_path(
                &shape,
                &paint(ink, alpha),
                &stroke,
                Transform::identity(),
                None,
            );
        }
    };
    for step in 0..=4 {
        let along = -0.5 + f64::from(step) / 4.0;
        thin(pixmap, at(along, -0.5, low), at(along, 0.5, low), 80);
        thin(pixmap, at(-0.5, along, low), at(0.5, along, low), 80);
    }
    // The three corners farthest away, the middle one the farthest: the walls behind.
    let mut back: Vec<usize> = (0..4).collect();
    back.sort_by(|a, b| floor[*b].2.total_cmp(&floor[*a].2));
    let farthest = back[0];
    for corner in [(farthest + 3) % 4, farthest, (farthest + 1) % 4] {
        let (x, y) = corners[corner];
        thin(pixmap, at(x, y, low), at(x, y, high), 110);
    }
    for next in [(farthest + 3) % 4, (farthest + 1) % 4] {
        let ((x0, y0), (x1, y1)) = (corners[farthest], corners[next]);
        thin(pixmap, at(x0, y0, high), at(x1, y1, high), 110);
    }
}

fn outline(corners: &[Placed], order: &[usize], close: bool) -> Option<Path> {
    let mut path = PathBuilder::new();
    for (index, &at) in order.iter().enumerate() {
        let (x, y, _) = corners[at];
        match index {
            0 => path.move_to(x, y),
            _ => path.line_to(x, y),
        }
    }
    if close {
        path.close();
    }
    path.finish()
}

fn line(from: Placed, to: Placed) -> Option<Path> {
    outline(&[from, to], &[0, 1], false)
}

fn paint([r, g, b]: [u8; 3], alpha: u8) -> Paint<'static> {
    let mut paint = Paint::default();
    paint.set_color_rgba8(r, g, b, alpha);
    paint.anti_alias = true;
    paint
}

fn stroke(width: f32) -> Stroke {
    Stroke {
        width,
        ..Stroke::default()
    }
}

fn minus(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Wakes the app every [`SPIN_FRAME`] while it lives, for what moves to be drawn again.
pub struct Ticker(Arc<AtomicBool>);

impl Ticker {
    pub fn start(tx: &SyncSender<Event>) -> Ticker {
        Ticker::every(tx, SPIN_FRAME)
    }

    /// Wakes the app every `period` instead.
    pub fn every(tx: &SyncSender<Event>, period: Duration) -> Ticker {
        let on = Arc::new(AtomicBool::new(true));
        let (going, tx) = (on.clone(), tx.clone());
        thread::spawn(move || {
            while going.load(Ordering::Relaxed) && tx.send(Event::Wake).is_ok() {
                thread::sleep(period);
            }
        });
        Ticker(on)
    }
}

impl Drop for Ticker {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Relaxed);
    }
}

/// What turns a surface: the arrows, a drag and the wheel, and spinning.
#[derive(Default)]
pub struct Turning {
    pub angle: Angle,
    /// Since when it spins, from which turn, and what keeps the app waking meanwhile to draw it.
    spinning: Option<(Instant, f64, Ticker)>,
    /// Where a drag was last.
    dragged: Option<(u16, u16)>,
}

impl Turning {
    /// Turns it for a key it takes, and says whether it took it: the arrows turn and tip it,
    /// + and - zoom, and space spins it or stops it.
    pub fn on_key(&mut self, code: KeyCode, tx: &SyncSender<Event>) -> bool {
        match code {
            KeyCode::Left => self.turn(-15.0, 0.0),
            KeyCode::Right => self.turn(15.0, 0.0),
            KeyCode::Up => self.turn(0.0, 5.0),
            KeyCode::Down => self.turn(0.0, -5.0),
            KeyCode::Char('+' | '=') => self.zoom(1.2),
            KeyCode::Char('-') => self.zoom(1.0 / 1.2),
            KeyCode::Char(' ') => self.spin(tx),
            _ => return false,
        }
        true
    }

    /// A drag turns it and tips it, and the wheel zooms: whether the mouse did any of that.
    pub fn on_mouse(&mut self, mouse: MouseEvent) -> bool {
        let at = (mouse.column, mouse.row);
        match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) => self.dragged = Some(at),
            MouseEventKind::Drag(MouseButton::Left) => {
                if let Some((column, row)) = self.dragged.replace(at) {
                    let across = f64::from(at.0) - f64::from(column);
                    let down = f64::from(at.1) - f64::from(row);
                    self.turn(across * 3.0, down * 6.0);
                }
            }
            MouseEventKind::Up(MouseButton::Left) => self.dragged = None,
            MouseEventKind::ScrollUp => self.zoom(1.1),
            MouseEventKind::ScrollDown => self.zoom(1.0 / 1.1),
            _ => return false,
        }
        true
    }

    /// Turns it on while it spins: whether it did.
    pub fn tend(&mut self) -> bool {
        let Some((since, from, _)) = &self.spinning else {
            return false;
        };
        self.angle.turn = (from + since.elapsed().as_secs_f64() * SPIN).rem_euclid(360.0);
        true
    }

    fn turn(&mut self, turn: f64, tip: f64) {
        self.stop();
        self.angle.turn = (self.angle.turn + turn).rem_euclid(360.0);
        self.angle.tip = (self.angle.tip + tip).clamp(5.0, 90.0);
    }

    fn zoom(&mut self, by: f64) {
        self.angle.zoom = (self.angle.zoom * by).clamp(0.5, 4.0);
    }

    fn spin(&mut self, tx: &SyncSender<Event>) {
        if self.spinning.is_some() {
            return self.stop();
        }
        self.spinning = Some((Instant::now(), self.angle.turn, Ticker::start(tx)));
    }

    fn stop(&mut self) {
        self.spinning = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_seen_from_the_front_and_above_and_turns_around_the_upright() {
        let level = Angle {
            turn: 0.0,
            tip: 0.0,
            zoom: 1.0,
        };
        // From the front: x runs right, the height up, and y away.
        assert_eq!(level.view([0.5, 0.0, 0.0]), [0.5, 0.0, 0.0]);
        assert_eq!(level.view([0.0, 0.0, 0.3]), [0.0, 0.3, 0.0]);
        assert_eq!(level.view([0.0, 0.5, 0.0]), [0.0, 0.0, 0.5]);
        // From right above, y runs up the screen, and the top is nearest.
        let above = Angle { tip: 90.0, ..level };
        let [right, up, away] = above.view([0.0, 0.5, 0.3]);
        assert!(right.abs() < 1e-9 && (up - 0.5).abs() < 1e-9 && (away + 0.3).abs() < 1e-9);
        // A quarter turn takes x to where y was.
        let turned = Angle {
            turn: 90.0,
            ..level
        };
        let [right, _, away] = turned.view([0.5, 0.0, 0.0]);
        assert!(right.abs() < 1e-9 && (away - 0.5).abs() < 1e-9);
        assert_eq!(arrows(Angle::default()), ['→', '↗']);
        let quarter = Angle {
            turn: 90.0,
            ..Angle::default()
        };
        assert_eq!(arrows(quarter), ['↑', '←']);
    }

    #[test]
    fn the_farthest_patch_is_drawn_first_and_one_with_a_gap_not_at_all() {
        // Two patches side by side along y, the far one higher; a third column with a gap.
        let mesh = Mesh {
            xs: vec![0.0, 1.0, 2.0],
            ys: vec![0.0, 1.0, 2.0],
            zs: vec![
                0.0,
                0.0,
                f64::NAN, //
                1.0,
                1.0,
                1.0, //
                2.0,
                2.0,
                2.0,
            ],
        };
        let angle = Angle::default();
        let place = |point: [f64; 3]| {
            let [right, up, away] = angle.view(point);
            (right as f32, up as f32, away)
        };
        let drawn = patches(&mesh, &place);
        // The patch whose corner is missing isn't drawn: three of four.
        assert_eq!(drawn.len(), 3);
        assert!(drawn.windows(2).all(|pair| pair[0].0 >= pair[1].0));
        // Seen from the front, the patch of the far rows comes first.
        assert_eq!(drawn[0].2, 1.5);
        let flat = Mesh {
            zs: vec![1.0; 9],
            ..mesh
        };
        assert_eq!(
            patches(&flat, &place).len(),
            4,
            "all the same value is a level floor"
        );
        let image = render(&flat, angle, &|_| [200, 100, 50], 120, 80).unwrap();
        let painted = image.pixels().filter(|pixel| pixel[3] > 200).count();
        assert!(painted > 1000, "{painted} pixels painted");
        assert!(render(&Mesh::default(), angle, &|_| [0; 3], 10, 10).is_some());
    }
}
