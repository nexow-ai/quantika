//! A globe in 3D, as Google Earth shows the Earth: map tiles wrapped on a sphere seen from over a
//! place, tipped toward the horizon if asked, and over them a widget's places, paths and areas,
//! each at its height. A place with a value stands as a column, as tall as it and in its color.
//! Drawn in pixels with tiny-skia, transparent around it, like `surface`'s pictures.
//!
//! It's seen as from far away, every ray parallel: no perspective, so one zoom of tiles fits the
//! whole picture. Tiles come from [`quantika_data::tiles`] on threads of their own, and it's
//! drawn again as they come; meanwhile a coarser tile of the same place stands in.

use std::collections::{HashMap, HashSet};
use std::f64::consts::TAU;
use std::sync::mpsc::SyncSender;
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, MouseButton, MouseEvent, MouseEventKind};
use image::RgbaImage;
use quantika_data::tiles::{self, Layer};
use resvg::tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Stroke, Transform};

use crate::app::Event;
use crate::heat::Scale;
use crate::media;
use crate::surface::Ticker;
use crate::theme;

/// The Earth's radius in metres: heights over it are shares of it.
const RADIUS: f64 = 6_371_000.0;

/// The most zoom, as web maps count it: a street's houses.
const MOST_ZOOM: f64 = 19.0;

/// The tilts `t` goes through, in degrees from straight down.
const TILTS: [f64; 3] = [0.0, 35.0, 60.0];

/// The tallest column, as a share of half the width seen.
const COLUMN: f64 = 0.3;

/// How fast it spins with the whole Earth in view, in degrees a second: slower zoomed in.
const SPIN: f64 = 10.0;

/// Tiles kept decoded, some 260 KB each, besides the coarsest, which stay.
const KEPT: usize = 300;

/// The zoom of the tiles always asked for first and always kept: the whole Earth in 16 of them.
const BASE: u8 = 2;

/// Threads asking for tiles at once.
const ASKERS: usize = 4;

/// How long a tile that couldn't be had waits to be asked for again.
const RETRY: Duration = Duration::from_secs(30);

/// How often at most it's drawn again as tiles come in.
const REDRAW: Duration = Duration::from_millis(250);

/// The sea where no tile has come yet, and all of the plain map.
const SEA: [u8; 3] = [0x14, 0x24, 0x3A];

/// The air's glow around the Earth, and how far out it goes, in Earth radii.
const GLOW: [u8; 3] = [0x78, 0xB4, 0xFF];
const AIR: f64 = 0.06;

/// A point of the Earth: degrees north and east, and metres up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub lat: f64,
    pub lon: f64,
    pub up: f64,
}

impl Spot {
    /// Where it is, from the Earth's middle, in Earth radii: x toward 0° 0°, y toward 0° 90°E,
    /// z toward the north pole.
    fn point(self) -> [f64; 3] {
        scale(unit(self.lat, self.lon), 1.0 + self.up / RADIUS)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Place(Spot),
    Path(Vec<Spot>),
    /// Its rings: the outer one, then its holes.
    Area(Vec<Vec<Spot>>),
}

/// A place, a path or an area, or several as one: what's said of it, a name, a value and a
/// color.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Feature {
    pub shapes: Vec<Shape>,
    pub name: String,
    pub value: Option<f64>,
    pub color: Option<[u8; 3]>,
    /// What Enter opens when it's selected.
    pub open: Option<crate::widget::Open>,
}

impl Feature {
    /// Where to look at it: a place's spot, or the middle of its longest path or ring.
    fn middle(&self) -> Option<(f64, f64)> {
        let spots = (self.shapes.iter())
            .flat_map(|shape| match shape {
                Shape::Place(spot) => vec![std::slice::from_ref(spot)],
                Shape::Path(spots) => vec![&spots[..]],
                Shape::Area(rings) => rings.iter().take(1).map(|ring| &ring[..]).collect(),
            })
            .max_by_key(|spots| spots.len())?;
        let sum = (spots.iter()).fold([0.0; 3], |sum, spot| add(sum, unit(spot.lat, spot.lon)));
        let length = dot(sum, sum).sqrt();
        (length > 1e-9).then(|| latlon(scale(sum, 1.0 / length)))
    }
}

/// The maps it can show.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Map {
    #[default]
    Satellite,
    Streets,
    Terrain,
    Night,
    /// No tiles: the sea and lines of latitude and longitude, for data that's all it needs.
    Plain,
}

impl Map {
    const ALL: [Map; 5] = [
        Map::Satellite,
        Map::Streets,
        Map::Terrain,
        Map::Night,
        Map::Plain,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Map::Satellite => "satellite",
            Map::Streets => "streets",
            Map::Terrain => "terrain",
            Map::Night => "night",
            Map::Plain => "plain",
        }
    }

    pub fn named(name: &str) -> Option<Map> {
        Map::ALL.into_iter().find(|map| map.name() == name)
    }

    /// Its layers, the bottom one first.
    fn layers(self) -> &'static [Layer] {
        match self {
            Map::Satellite => &[Layer::Satellite, Layer::Labels],
            Map::Streets => &[Layer::Streets],
            Map::Terrain => &[Layer::Terrain],
            Map::Night => &[Layer::Night],
            Map::Plain => &[],
        }
    }

    /// Who made it, as they ask to be named where it shows.
    pub fn credit(self) -> &'static str {
        self.layers().first().map_or("", |layer| layer.credit())
    }
}

/// Where it's seen from: over which place, in degrees, how near, as web maps' zoom (0 is the
/// whole world in a tile, 19 a street), the whole Earth if none, and how tipped, in degrees from
/// straight down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub lat: f64,
    pub lon: f64,
    pub zoom: Option<f64>,
    pub tilt: f64,
}

impl Default for View {
    fn default() -> View {
        View {
            lat: 20.0,
            lon: 0.0,
            zoom: None,
            tilt: 0.0,
        }
    }
}

/// A globe to draw: what's on it, on which map, and where it's seen from if it says.
#[derive(Debug, Default, PartialEq)]
pub struct Globe {
    pub features: Vec<Feature>,
    pub map: Map,
    pub view: Option<View>,
}

impl Globe {
    /// The least of its values and the most, if it has any.
    pub fn range(&self) -> Option<(f64, f64)> {
        let values = self.features.iter().filter_map(|feature| feature.value);
        values.fold(None, |ends, value| {
            Some(ends.map_or((value, value), |(low, high): (f64, f64)| {
                (low.min(value), high.max(value))
            }))
        })
    }

    /// The scale its values are colored by, from least to most, or around zero if some are
    /// under it. From least to most, it starts a third of the way in, so that the least is a
    /// color too, not the dark of the map under it.
    pub fn scale(&self) -> Scale {
        match Scale::of(self.features.iter().filter_map(|f| f.value), false) {
            Scale::Between(least, most) => Scale::Between(least - (most - least) / 2.0, most),
            around => around,
        }
    }
}

/// How a globe is seen, and moved by the keys and the mouse.
#[derive(Default)]
pub struct Camera {
    pub view: View,
    pub map: Map,
    /// The feature gone to with `]` and `[`.
    pub selected: Option<usize>,
    /// The view and map the frame last said: a frame that says others moves it there.
    said: Option<(Option<View>, Map)>,
    /// From the last picture: the zoom that fits the whole Earth in it, its pixels to an Earth
    /// radius, and half its width in Earth radii.
    fit: f64,
    pixels: f64,
    span: f64,
    /// Since when it spins, from which longitude, and what keeps the app waking meanwhile.
    spinning: Option<(Instant, f64, Ticker)>,
    /// Where a drag was last.
    dragged: Option<(u16, u16)>,
}

impl Camera {
    /// Goes where a new frame says, if it says somewhere else than the last did: what the user
    /// chose stays as long as the frames say the same.
    pub fn follow(&mut self, globe: &Globe) {
        let (view, map) = self.said.unwrap_or((None, Map::default()));
        if self.said.is_none() || globe.view != view {
            self.view = globe.view.unwrap_or_default();
            self.stop();
        }
        if self.said.is_none() || globe.map != map {
            self.map = globe.map;
        }
        self.said = Some((globe.view, globe.map));
        self.selected = self.selected.filter(|at| *at < globe.features.len());
    }

    /// The zoom it's seen at: the frame's, or the whole Earth, never smaller than half of it.
    pub fn zoom(&self) -> f64 {
        (self.view.zoom.unwrap_or(self.fit)).clamp(self.fit - 1.0, MOST_ZOOM)
    }

    /// Moves it for a key it takes, and says whether it took it: the arrows move over the
    /// Earth, + and - zoom, t tips it, m changes the map, ] and [ go from feature to feature,
    /// 0 goes back to where the frame said, and space spins it or stops it.
    pub fn on_key(&mut self, code: KeyCode, globe: &Globe, tx: &SyncSender<Event>) -> bool {
        let step = (self.span * 0.25).to_degrees().clamp(1e-5, 30.0);
        match code {
            KeyCode::Left => self.pan(0.0, -step),
            KeyCode::Right => self.pan(0.0, step),
            KeyCode::Up => self.pan(step, 0.0),
            KeyCode::Down => self.pan(-step, 0.0),
            KeyCode::Char('+' | '=') => self.zoom_by(1.0),
            KeyCode::Char('-') => self.zoom_by(-1.0),
            KeyCode::Char('t') => {
                let more = TILTS.into_iter().find(|tilt| *tilt > self.view.tilt);
                self.view.tilt = more.unwrap_or(0.0);
            }
            KeyCode::Char('m') => {
                let at = Map::ALL.iter().position(|map| *map == self.map);
                self.map = Map::ALL[at.map_or(0, |at| (at + 1) % Map::ALL.len())];
            }
            KeyCode::Char(']') => self.step(globe, 1, globe.features.len()),
            KeyCode::Char('[') => self.step(globe, -1, globe.features.len()),
            KeyCode::Char('0') => {
                self.stop();
                (self.view, self.selected) = (globe.view.unwrap_or_default(), None);
            }
            KeyCode::Char(' ') => match self.spinning {
                Some(_) => self.stop(),
                None => {
                    let ticker = Ticker::start(tx);
                    self.spinning = Some((Instant::now(), self.view.lon, ticker));
                }
            },
            _ => return false,
        }
        true
    }

    /// A drag moves it as if the Earth were held, and the wheel zooms: whether the mouse did
    /// any of that.
    pub fn on_mouse(&mut self, mouse: MouseEvent) -> bool {
        let at = (mouse.column, mouse.row);
        match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) => self.dragged = Some(at),
            MouseEventKind::Drag(MouseButton::Left) => {
                if let Some((column, row)) = self.dragged.replace(at)
                    && self.pixels > 0.0
                {
                    let (width, height) = media::cell_size();
                    let across = (f64::from(at.0) - f64::from(column)) * f64::from(width);
                    let down = (f64::from(at.1) - f64::from(row)) * f64::from(height);
                    let tilt = self.view.tilt.to_radians().cos().max(0.2);
                    let north = (down / (self.pixels * tilt)).to_degrees();
                    self.pan(north, -(across / self.pixels).to_degrees());
                }
            }
            MouseEventKind::Up(MouseButton::Left) => self.dragged = None,
            MouseEventKind::ScrollUp => self.zoom_by(0.5),
            MouseEventKind::ScrollDown => self.zoom_by(-0.5),
            _ => return false,
        }
        true
    }

    /// Turns it on while it spins: whether it did.
    pub fn tend(&mut self) -> bool {
        let Some((since, from, _)) = &self.spinning else {
            return false;
        };
        let speed = SPIN * (self.fit - self.zoom()).exp2().min(1.0);
        self.view.lon = wrap(from + since.elapsed().as_secs_f64() * speed);
        true
    }

    /// Moves it `north` and `east`, in degrees of the ground at its middle.
    fn pan(&mut self, north: f64, east: f64) {
        self.stop();
        self.view.lat = (self.view.lat + north).clamp(-90.0, 90.0);
        let squeeze = self.view.lat.to_radians().cos().max(0.05);
        self.view.lon = wrap(self.view.lon + east / squeeze);
    }

    fn zoom_by(&mut self, by: f64) {
        self.view.zoom = Some((self.zoom() + by).clamp(self.fit - 1.0, MOST_ZOOM));
    }

    /// Goes `by` features from the one selected, among the first `among` of `globe`'s.
    pub fn step(&mut self, globe: &Globe, by: isize, among: usize) {
        let count = among.min(globe.features.len()) as isize;
        if count == 0 {
            return;
        }
        let next = match self.selected {
            Some(at) => (at as isize + by).rem_euclid(count),
            None if by > 0 => 0,
            None => count - 1,
        } as usize;
        self.select(globe, next);
    }

    /// Selects `globe`'s feature `at` and turns to it.
    pub fn select(&mut self, globe: &Globe, at: usize) {
        self.selected = Some(at);
        self.stop();
        if let Some((lat, lon)) = globe.features.get(at).and_then(Feature::middle) {
            (self.view.lat, self.view.lon) = (lat, lon);
        }
    }

    fn stop(&mut self) {
        self.spinning = None;
    }
}

/// Longitude from -180 to 180.
fn wrap(lon: f64) -> f64 {
    (lon + 180.0).rem_euclid(360.0) - 180.0
}

/// A tile: of which layer, its zoom, its column and its row.
type Key = (Layer, u8, u32, u32);

/// What the threads asking for tiles share with the globe: those to ask for, the last the next
/// one, and what came.
#[derive(Default)]
struct Asking {
    queue: Mutex<(Vec<Key>, bool)>,
    more: Condvar,
    came: Mutex<Vec<(Key, Result<RgbaImage, String>)>>,
}

/// How a tile is had, as its bytes: from disk or EOX, but anything in tests.
type Fetch = fn(Layer, (u8, u32, u32)) -> Result<Vec<u8>, String>;

/// The tiles a globe has, and those it waits for.
pub struct Tiles {
    kept: HashMap<Key, RgbaImage>,
    /// Asked for and not come yet, and those that couldn't be had, since when.
    pending: HashSet<Key>,
    failed: HashMap<Key, Instant>,
    /// The tiles the last picture wanted: the others go first when too many are kept.
    wanted: HashSet<Key>,
    asking: Arc<Asking>,
    tx: SyncSender<Event>,
    fetch: Fetch,
    started: bool,
    /// Counts the times it was worth drawing again, and since when tiles came but weren't
    /// shown.
    pub version: u64,
    shown: Instant,
    unshown: bool,
}

impl Tiles {
    pub fn new(tx: SyncSender<Event>) -> Tiles {
        Tiles::fetched_by(tx, tiles::tile)
    }

    fn fetched_by(tx: SyncSender<Event>, fetch: Fetch) -> Tiles {
        Tiles {
            kept: HashMap::new(),
            pending: HashSet::new(),
            failed: HashMap::new(),
            wanted: HashSet::new(),
            asking: Arc::default(),
            tx,
            fetch,
            started: false,
            version: 0,
            shown: Instant::now(),
            unshown: false,
        }
    }

    /// Takes the tiles that came, and says whether it's worth drawing again: at most every
    /// [`REDRAW`], and when the last of those asked for came.
    pub fn take(&mut self) -> bool {
        let came = std::mem::take(&mut *lock(&self.asking.came));
        for (key, tile) in came {
            self.pending.remove(&key);
            match tile {
                Ok(tile) => drop(self.kept.insert(key, tile)),
                Err(_) => drop(self.failed.insert(key, Instant::now())),
            }
            self.unshown = true;
        }
        if self.kept.len() > KEPT {
            let spare = (self.kept.keys())
                .filter(|key| key.1 > BASE && !self.wanted.contains(*key))
                .take(self.kept.len() - KEPT)
                .copied()
                .collect::<Vec<_>>();
            for key in spare {
                self.kept.remove(&key);
            }
        }
        let due = self.pending.is_empty() || self.shown.elapsed() >= REDRAW;
        if !(self.unshown && due) {
            return false;
        }
        (self.unshown, self.shown) = (false, Instant::now());
        self.version += 1;
        true
    }

    /// Asks for the tiles in `needed` it hasn't got, the first first, in place of any it
    /// asked for before and hasn't started on.
    fn ask(&mut self, needed: Vec<Key>) {
        self.wanted = needed.iter().copied().collect();
        let mut queue = lock(&self.asking.queue);
        for key in queue.0.drain(..) {
            self.pending.remove(&key);
        }
        let recent = |key: &Key| self.failed.get(key).is_some_and(|at| at.elapsed() < RETRY);
        for key in needed.into_iter().rev() {
            if !self.kept.contains_key(&key) && !self.pending.contains(&key) && !recent(&key) {
                self.pending.insert(key);
                queue.0.push(key);
            }
        }
        if queue.0.is_empty() {
            return;
        }
        drop(queue);
        if !self.started {
            self.started = true;
            for _ in 0..ASKERS {
                let (asking, tx, fetch) = (Arc::clone(&self.asking), self.tx.clone(), self.fetch);
                thread::spawn(move || ask_for_tiles(&asking, &tx, fetch));
            }
        }
        self.asking.more.notify_all();
    }

    /// The tile of `layer` at zoom `zoom`, column and row `at`, or the nearest coarser one that
    /// came, with how many zooms coarser it is.
    fn found(&self, layer: Layer, zoom: u8, (x, y): (u32, u32)) -> Found<'_> {
        (0..=zoom).find_map(|up| {
            let key = (layer, zoom - up, x >> up, y >> up);
            self.kept.get(&key).map(|tile| (tile, up))
        })
    }
}

impl Drop for Tiles {
    fn drop(&mut self) {
        lock(&self.asking.queue).1 = true;
        self.asking.more.notify_all();
    }
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What each thread asking for tiles does until the globe is gone: takes the next, has it and
/// decodes it, and wakes the app.
fn ask_for_tiles(asking: &Asking, tx: &SyncSender<Event>, fetch: Fetch) {
    loop {
        let key = {
            let mut queue = lock(&asking.queue);
            loop {
                match (queue.1, queue.0.pop()) {
                    (true, _) => return,
                    (false, Some(key)) => break key,
                    (false, None) => {
                        queue = (asking.more.wait(queue)).unwrap_or_else(PoisonError::into_inner);
                    }
                }
            }
        };
        let (layer, zoom, x, y) = key;
        let tile = fetch(layer, (zoom, x, y)).and_then(|bytes| {
            let image = image::load_from_memory(&bytes).map_err(|err| err.to_string())?;
            match (image.width(), image.height()) {
                (256, 256) => Ok(image.into_rgba8()),
                (width, height) => Err(format!("a tile {width} by {height}")),
            }
        });
        lock(&asking.came).push((key, tile));
        if tx.send(Event::Wake).is_err() {
            return;
        }
    }
}

/// How a view sees the Earth in a picture: the place in its middle, which ways east, up the
/// picture and toward the eye run, all in Earth radii from the Earth's middle, and how many
/// pixels an Earth radius takes.
struct Lens {
    middle: [f64; 3],
    east: [f64; 3],
    up: [f64; 3],
    back: [f64; 3],
    pixels: f64,
    half: (f64, f64),
    /// The tilt's sine and cosine.
    tilt: (f64, f64),
}

impl Lens {
    fn new(view: View, zoom: f64, width: u32, height: u32) -> Lens {
        let (lat, lon) = (view.lat.to_radians(), view.lon.to_radians());
        let middle = unit(view.lat, view.lon);
        let north = [-lat.sin() * lon.cos(), -lat.sin() * lon.sin(), lat.cos()];
        let east = [-lon.sin(), lon.cos(), 0.0];
        let (sin, cos) = view.tilt.to_radians().sin_cos();
        Lens {
            middle,
            east,
            // Tipped: the eye moves south of the middle and looks north, over it.
            up: add(scale(north, cos), scale(middle, sin)),
            back: add(scale(middle, cos), scale(north, -sin)),
            pixels: pixels(zoom),
            half: (f64::from(width) / 2.0, f64::from(height) / 2.0),
            tilt: (sin, cos),
        }
    }

    /// The point of the Earth's surface seen at pixel `x`, `y`, or how far out past its edge
    /// that pixel is, in Earth radii.
    fn ray(&self, x: f64, y: f64) -> Result<[f64; 3], f64> {
        let (across, up) = (
            (x - self.half.0) / self.pixels,
            (self.half.1 - y) / self.pixels,
        );
        let (sin, cos) = self.tilt;
        // Along the ray through that pixel toward the eye, where it's 1 from the Earth's middle.
        let room = cos * cos - across * across - up * up - 2.0 * up * sin;
        if room < 0.0 {
            return Err((across * across + (up + sin).powi(2)).sqrt() - 1.0);
        }
        let toward = room.sqrt() - cos;
        Ok(std::array::from_fn(|at| {
            self.middle[at] + across * self.east[at] + up * self.up[at] + toward * self.back[at]
        }))
    }

    /// Where `point` shows, in pixels, and whether it does: on the near side of the Earth, or
    /// out past its edge.
    fn place(&self, point: [f64; 3]) -> (f32, f32, bool) {
        let (across, up) = self.screen(point);
        let near = dot(point, self.back) > 0.0;
        let out = across * across + (up + self.tilt.0).powi(2) > 1.0;
        let (x, y) = self.pixel(across, up);
        (x, y, near || out)
    }

    /// Where `point` shows, or for one behind the Earth, the edge of the Earth it's behind: an
    /// area's outline goes around the edge where it goes out of sight.
    fn rim(&self, point: [f64; 3]) -> (f32, f32) {
        let (across, up) = self.screen(point);
        if dot(point, self.back) > 0.0 {
            return self.pixel(across, up);
        }
        let (dx, dy) = (across, up + self.tilt.0);
        let length = dx.hypot(dy).max(1e-9);
        self.pixel(dx / length, dy / length - self.tilt.0)
    }

    /// Where a column from `ground`, behind the Earth, to `top`, past its edge, comes out from
    /// behind it.
    fn horizon(&self, ground: [f64; 3], top: [f64; 3]) -> (f32, f32) {
        // From the middle of the Earth's disk, where the column crosses its edge, 1 away.
        let lift = self.tilt.0;
        let ((ga, gu), (ta, tu)) = (self.screen(ground), self.screen(top));
        let (from, along) = ((ga, gu + lift), (ta - ga, tu - gu));
        let a = along.0 * along.0 + along.1 * along.1;
        let b = from.0 * along.0 + from.1 * along.1;
        let c = from.0 * from.0 + from.1 * from.1 - 1.0;
        let share = match a > 0.0 {
            true => ((-b + (b * b - a * c).max(0.0).sqrt()) / a).clamp(0.0, 1.0),
            false => 1.0,
        };
        self.pixel(ga + share * along.0, gu + share * along.1)
    }

    fn screen(&self, point: [f64; 3]) -> (f64, f64) {
        let from = minus(point, self.middle);
        (dot(from, self.east), dot(from, self.up))
    }

    fn pixel(&self, across: f64, up: f64) -> (f32, f32) {
        (
            (self.half.0 + across * self.pixels) as f32,
            (self.half.1 - up * self.pixels) as f32,
        )
    }
}

/// Pixels to an Earth radius at web maps' `zoom`, where the equator is 256 times 2^zoom pixels.
fn pixels(zoom: f64) -> f64 {
    256.0 * zoom.exp2() / TAU
}

/// The zoom that fits the whole Earth in a picture `width` by `height`.
pub fn fit(width: u32, height: u32) -> f64 {
    let radius = f64::from(width.min(height).max(8)) / 2.0 * 0.92;
    (radius * TAU / 256.0).log2()
}

/// The zoom of `layer`'s tiles to draw at `pixels` to an Earth radius over latitude `lat`: as
/// coarse as can be with a tile's pixel no bigger than the picture's.
fn tile_zoom(layer: Layer, pixels: f64, lat: f64) -> u8 {
    let squeeze = lat.to_radians().cos().max(0.05);
    let zoom = (TAU * pixels * squeeze / 256.0).log2().ceil();
    zoom.clamp(0.0, f64::from(layer.most_zoom())) as u8
}

/// Where on the Mercator plane `point` of the surface is: from 0 at 180° west to 1 across,
/// and from 0 at the top, about 85° north, to 1 down.
fn mercator(point: [f64; 3]) -> (f64, f64) {
    let x = point[1].atan2(point[0]) / TAU + 0.5;
    let y = 0.5 - point[2].clamp(-0.999_999, 0.999_999).atanh() / TAU;
    (x.clamp(0.0, 1.0 - 1e-12), y.clamp(0.0, 1.0 - 1e-12))
}

/// A tile, or a coarser one of the same place with how many zooms coarser it is.
type Found<'a> = Option<(&'a RgbaImage, u8)>;

/// Reads a layer's pixels at a zoom, keeping the tile it read last: neighbours read the same.
struct Sampler<'a> {
    tiles: &'a Tiles,
    layer: Layer,
    zoom: u8,
    last: Option<((u32, u32), Found<'a>)>,
}

impl Sampler<'_> {
    fn at(&mut self, (x, y): (f64, f64)) -> Option<[u8; 4]> {
        let side = f64::from(1u32 << self.zoom) * 256.0;
        let (x, y) = (x * side, y * side);
        let tile = ((x / 256.0) as u32, (y / 256.0) as u32);
        let found = match self.last {
            Some((at, found)) if at == tile => found,
            _ => {
                let found = self.tiles.found(self.layer, self.zoom, tile);
                self.last = Some((tile, found));
                found
            }
        };
        let (image, up) = found?;
        let scale = f64::from(1u32 << up);
        let (column, row) = ((x / scale) as u32 % 256, (y / scale) as u32 % 256);
        Some(image.get_pixel(column, row).0)
    }
}

/// The tiles of `layers`, each at its zoom, to ask for, the first first: the whole Earth's
/// coarsest, then those seen, the nearest the middle first.
fn needed(lens: &Lens, layers: &[(Layer, u8)], width: u32, height: u32) -> Vec<Key> {
    let mut keys: Vec<Key> = Vec::new();
    for &(layer, zoom) in layers {
        let base = zoom.min(BASE);
        for x in 0..1u32 << base {
            keys.extend((0..1u32 << base).map(|y| (layer, base, x, y)));
        }
    }
    let mut seen: Vec<(f64, Key)> = Vec::new();
    let step = 12;
    for y in (0..height).step_by(step).chain([height.saturating_sub(1)]) {
        for x in (0..width).step_by(step).chain([width.saturating_sub(1)]) {
            let (x, y) = (f64::from(x) + 0.5, f64::from(y) + 0.5);
            let Ok(point) = lens.ray(x, y) else {
                continue;
            };
            let far = (x - lens.half.0).hypot(y - lens.half.1);
            let (mx, my) = mercator(point);
            for &(layer, zoom) in layers {
                let side = f64::from(1u32 << zoom);
                seen.push((far, (layer, zoom, (mx * side) as u32, (my * side) as u32)));
            }
        }
    }
    seen.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut had: HashSet<Key> = keys.iter().copied().collect();
    keys.extend(
        seen.into_iter()
            .map(|(_, key)| key)
            .filter(|key| had.insert(*key)),
    );
    keys
}

/// `globe` as `camera` sees it, `width` by `height` pixels, from the tiles come so far; it asks
/// for those it lacks.
pub fn render(
    globe: &Globe,
    camera: &mut Camera,
    tiles: &mut Tiles,
    width: u32,
    height: u32,
) -> Option<RgbaImage> {
    let mut pixmap = Pixmap::new(width.max(1), height.max(1))?;
    let (width, height) = (pixmap.width(), pixmap.height());
    camera.fit = fit(width, height);
    let lens = Lens::new(camera.view, camera.zoom(), width, height);
    (camera.pixels, camera.span) = (lens.pixels, (lens.half.0 / lens.pixels).min(1.0));
    let layers: Vec<(Layer, u8)> = (camera.map.layers().iter())
        .map(|&layer| (layer, tile_zoom(layer, lens.pixels, camera.view.lat)))
        .collect();
    tiles.ask(needed(&lens, &layers, width, height));

    // The Earth, in bands of rows on threads of their own.
    let tiles = &*tiles;
    let threads = thread::available_parallelism().map_or(4, |n| n.get().min(8));
    let band = (height as usize).div_ceil(threads).max(1);
    let row = width as usize * 4;
    thread::scope(|scope| {
        for (at, pixels) in pixmap.data_mut().chunks_mut(band * row).enumerate() {
            let (lens, layers) = (&lens, &layers);
            scope.spawn(move || {
                let mut samplers: Vec<Sampler> = (layers.iter())
                    .map(|&(layer, zoom)| Sampler {
                        tiles,
                        layer,
                        zoom,
                        last: None,
                    })
                    .collect();
                for (down, line) in pixels.chunks_mut(row).enumerate() {
                    let y = (at * band + down) as f64 + 0.5;
                    for (across, pixel) in line.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                        *pixel = earth(lens, &mut samplers, across as f64 + 0.5, y);
                    }
                }
            });
        }
    });

    let unit = (width.min(height) as f32 / 400.0).clamp(0.4, 2.5);
    if camera.map == Map::Plain {
        graticule(&mut pixmap, &lens, unit);
    }
    features(&mut pixmap, &lens, globe, camera.selected, unit);
    RgbaImage::from_raw(width, height, pixmap.take_demultiplied())
}

/// The pixel at `x`, `y`, premultiplied: the Earth's, shaded toward its edge, its air's glow, or
/// nothing.
fn earth(lens: &Lens, samplers: &mut [Sampler], x: f64, y: f64) -> [u8; 4] {
    let point = match lens.ray(x, y) {
        Ok(point) => point,
        Err(out) if out < AIR => {
            let alpha = (1.0 - out / AIR).powi(3) * 0.45;
            let [r, g, b] = GLOW.map(|channel| (f64::from(channel) * alpha) as u8);
            return [r, g, b, (alpha * 255.0) as u8];
        }
        Err(_) => return [0; 4],
    };
    let at = mercator(point);
    let mut color = SEA.map(f64::from);
    for (layer, sampler) in samplers.iter_mut().enumerate() {
        if let Some([r, g, b, a]) = sampler.at(at) {
            // The first layer is the ground, the others over it.
            let a = if layer == 0 {
                1.0
            } else {
                f64::from(a) / 255.0
            };
            for (channel, over) in color.iter_mut().zip([r, g, b]) {
                *channel += (f64::from(over) - *channel) * a;
            }
        }
    }
    let light = 0.72 + 0.28 * dot(point, lens.back).max(0.0);
    let [r, g, b] = color.map(|channel| (channel * light).round() as u8);
    [r, g, b, 255]
}

/// Lines of latitude and longitude every 30°, for the plain map.
fn graticule(pixmap: &mut Pixmap, lens: &Lens, unit: f32) {
    let ink = paint([0xFF; 3], 46);
    let spots = |lat: f64, lon: f64| Spot { lat, lon, up: 0.0 };
    let mut lines: Vec<Vec<Spot>> = (-2..=2)
        .map(|at| {
            (-180..=180)
                .step_by(5)
                .map(move |lon| spots(f64::from(at * 30), f64::from(lon)))
        })
        .map(Iterator::collect)
        .collect();
    lines.extend((-6..6).map(|at| {
        (-90..=90)
            .step_by(5)
            .map(move |lat| spots(f64::from(lat), f64::from(at * 30)))
            .collect()
    }));
    for line in &lines {
        stroke_path(pixmap, lens, line, &ink, 0.8 * unit);
    }
}

/// `globe`'s areas, then its paths, then its places, the farthest first, each the color of its
/// value or its own, and the one selected outlined.
fn features(pixmap: &mut Pixmap, lens: &Lens, globe: &Globe, selected: Option<usize>, unit: f32) {
    let colors = globe.scale();
    let most = (globe.range()).map_or(0.0, |(low, high)| low.abs().max(high.abs()));
    let color = |feature: &Feature| {
        let by_value = feature
            .value
            .and_then(|value| match colors.style(value).bg {
                Some(ratatui::style::Color::Rgb(r, g, b)) => Some([r, g, b]),
                _ => None,
            });
        (feature.color.or(by_value)).unwrap_or_else(|| theme::pixel(theme::accent()))
    };
    let white = paint([0xFF; 3], 255);
    let shapes = |area: bool| {
        (globe.features.iter().enumerate()).flat_map(move |(at, feature)| {
            (feature.shapes.iter())
                .filter(move |shape| matches!(shape, Shape::Area(_)) == area)
                .map(move |shape| (at, feature, shape))
        })
    };
    for (at, feature, shape) in shapes(true) {
        let Shape::Area(rings) = shape else { continue };
        let mut path = PathBuilder::new();
        for ring in rings {
            let points = along(ring);
            if !points.iter().any(|point| dot(*point, lens.back) > 0.0) {
                continue;
            }
            for (index, point) in points.iter().enumerate() {
                let (x, y) = lens.rim(*point);
                match index {
                    0 => path.move_to(x, y),
                    _ => path.line_to(x, y),
                }
            }
            path.close();
        }
        let Some(path) = path.finish() else { continue };
        let rgb = color(feature);
        let fill = paint(rgb, 110);
        pixmap.fill_path(&path, &fill, FillRule::EvenOdd, Transform::identity(), None);
        let edge = paint(rgb, 230);
        let (ink, width) = match selected == Some(at) {
            true => (&white, 2.5 * unit),
            false => (&edge, unit),
        };
        pixmap.stroke_path(&path, ink, &stroke(width), Transform::identity(), None);
    }
    for (at, feature, shape) in shapes(false) {
        if let Shape::Path(spots) = shape {
            if selected == Some(at) {
                stroke_path(pixmap, lens, spots, &white, 4.0 * unit);
            }
            stroke_path(pixmap, lens, spots, &paint(color(feature), 240), 2.0 * unit);
        }
    }
    // A column is as tall as its value, out of the tallest's share of the view.
    let tallest = COLUMN * (lens.half.0 / lens.pixels).min(1.0);
    let mut places: Vec<(f64, usize, &Feature, Spot)> = (globe.features.iter().enumerate())
        .flat_map(|(at, feature)| {
            feature.shapes.iter().filter_map(move |shape| match shape {
                Shape::Place(spot) => Some((dot(spot.point(), lens.back), at, feature, *spot)),
                _ => None,
            })
        })
        .collect();
    places.sort_by(|a, b| a.0.total_cmp(&b.0));
    let dark = paint([0, 0, 0], 150);
    for (_, at, feature, spot) in places {
        let ground = unit_of(spot);
        let column = (feature.value)
            .filter(|_| most > 0.0)
            .map_or(0.0, |value| value.abs() / most * tallest);
        let top = scale(ground, 1.0 + spot.up / RADIUS + column);
        let ((gx, gy, ground_seen), (tx, ty, top_seen)) = (lens.place(ground), lens.place(top));
        if !top_seen {
            continue;
        }
        // From its foot, or from where it comes out from behind the Earth.
        let (gx, gy) = match ground_seen {
            true => (gx, gy),
            false => lens.horizon(ground, top),
        };
        let rgb = color(feature);
        let (thick, cap) = match feature.value {
            Some(_) => (5.0 * unit, 3.5 * unit),
            None => (1.5 * unit, 3.5 * unit),
        };
        let stands = (gx - tx).hypot(gy - ty) > 1.0;
        if stands && let Some(stem) = line((gx, gy), (tx, ty)) {
            pixmap.stroke_path(
                &stem,
                &dark,
                &stroke(thick + 2.0 * unit),
                Transform::identity(),
                None,
            );
            pixmap.stroke_path(
                &stem,
                &paint(rgb, 255),
                &stroke(thick),
                Transform::identity(),
                None,
            );
        }
        if let Some(top) = PathBuilder::from_circle(tx, ty, cap) {
            let light = rgb.map(|channel| channel.saturating_add(40));
            pixmap.fill_path(
                &top,
                &paint(light, 255),
                FillRule::Winding,
                Transform::identity(),
                None,
            );
            pixmap.stroke_path(&top, &dark, &stroke(unit), Transform::identity(), None);
        }
        if selected == Some(at)
            && let Some(ring) = PathBuilder::from_circle(tx, ty, cap + 3.0 * unit)
        {
            pixmap.stroke_path(
                &ring,
                &white,
                &stroke(1.5 * unit),
                Transform::identity(),
                None,
            );
        }
    }
}

/// The points of a path or ring of `spots`, along great circles between them, every 2° at
/// most, the height going evenly from one to the next.
fn along(spots: &[Spot]) -> Vec<[f64; 3]> {
    let mut points = Vec::with_capacity(spots.len());
    for pair in spots.windows(2) {
        let (from, to) = (unit_of(pair[0]), unit_of(pair[1]));
        let angle = dot(from, to).clamp(-1.0, 1.0).acos();
        let steps = (angle / 2f64.to_radians()).ceil().max(1.0) as usize;
        let sin = angle.sin();
        for step in 0..steps {
            let share = step as f64 / steps as f64;
            let (a, b) = match sin > 1e-9 {
                true => (
                    ((1.0 - share) * angle).sin() / sin,
                    (share * angle).sin() / sin,
                ),
                false => (1.0 - share, share),
            };
            let up = pair[0].up + (pair[1].up - pair[0].up) * share;
            points.push(scale(add(scale(from, a), scale(to, b)), 1.0 + up / RADIUS));
        }
    }
    points.extend(spots.last().map(|spot| spot.point()));
    points
}

/// A path of `spots` drawn where it shows, in pieces where it goes behind the Earth.
fn stroke_path(pixmap: &mut Pixmap, lens: &Lens, spots: &[Spot], ink: &Paint, width: f32) {
    let mut path = PathBuilder::new();
    let mut going = false;
    for point in along(spots) {
        let (x, y, seen) = lens.place(point);
        match (seen, going) {
            (true, true) => path.line_to(x, y),
            (true, false) => path.move_to(x, y),
            (false, _) => {}
        }
        going = seen;
    }
    if let Some(path) = path.finish() {
        pixmap.stroke_path(&path, ink, &stroke(width), Transform::identity(), None);
    }
}

fn line(from: (f32, f32), to: (f32, f32)) -> Option<resvg::tiny_skia::Path> {
    let mut path = PathBuilder::new();
    path.move_to(from.0, from.1);
    path.line_to(to.0, to.1);
    path.finish()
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
        line_cap: resvg::tiny_skia::LineCap::Round,
        line_join: resvg::tiny_skia::LineJoin::Round,
        ..Stroke::default()
    }
}

fn unit(lat: f64, lon: f64) -> [f64; 3] {
    let (lat, lon) = (lat.to_radians(), lon.to_radians());
    [lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin()]
}

fn unit_of(spot: Spot) -> [f64; 3] {
    unit(spot.lat, spot.lon)
}

/// The latitude and longitude of a point of the surface.
fn latlon(point: [f64; 3]) -> (f64, f64) {
    (
        point[2].clamp(-1.0, 1.0).asin().to_degrees(),
        point[1].atan2(point[0]).to_degrees(),
    )
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn minus(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale(a: [f64; 3], by: f64) -> [f64; 3] {
    a.map(|x| x * by)
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::sync_channel;

    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    #[test]
    fn the_view_s_middle_shows_its_place_and_every_pixel_on_the_earth_goes_back_to_where_it_was() {
        for view in [
            View::default(),
            View {
                lat: 41.39,
                lon: 2.17,
                zoom: Some(12.0),
                tilt: 60.0,
            },
            View {
                lat: -89.0,
                lon: 179.0,
                zoom: Some(3.0),
                tilt: 35.0,
            },
        ] {
            let zoom = view.zoom.unwrap_or(fit(400, 300));
            let lens = Lens::new(view, zoom, 400, 300);
            let (lat, lon) = latlon(lens.ray(200.0, 150.0).unwrap());
            assert!(
                close(lat, view.lat) && close(wrap(lon - view.lon), 0.0),
                "{lat} {lon}"
            );
            for (x, y) in [(10.0, 20.0), (390.0, 290.0), (200.0, 5.0), (123.4, 210.9)] {
                let Ok(point) = lens.ray(x, y) else { continue };
                assert!(close(dot(point, point), 1.0));
                let (px, py, seen) = lens.place(point);
                assert!(
                    seen && (f64::from(px) - x).abs() < 1e-3 && (f64::from(py) - y).abs() < 1e-3
                );
            }
        }
        // The whole Earth: its corners are sky, and the far side of it is out of sight.
        let lens = Lens::new(View::default(), fit(400, 300), 400, 300);
        assert!(lens.ray(1.0, 1.0).is_err());
        assert!(!lens.place(unit(-20.0, 180.0)).2);
        // A column behind the Earth whose top shows comes out from behind its edge.
        let lens = Lens::new(View::default(), fit(400, 300), 400, 300);
        let (ground, top) = (unit(20.0, 100.0), scale(unit(20.0, 100.0), 1.3));
        assert!(!lens.place(ground).2 && lens.place(top).2);
        let (x, y) = lens.horizon(ground, top);
        let (across, up) = (
            (f64::from(x) - 200.0) / lens.pixels,
            (150.0 - f64::from(y)) / lens.pixels,
        );
        assert!((across.hypot(up) - 1.0).abs() < 1e-3, "{across} {up}");
        // Tipped toward the horizon, up the picture is north: a place north of the middle shows
        // above it.
        let tipped = View {
            lat: 41.39,
            lon: 2.17,
            zoom: Some(10.0),
            tilt: 60.0,
        };
        let lens = Lens::new(tipped, 10.0, 400, 300);
        let (_, north, _) = lens.place(unit(41.45, 2.17));
        assert!(north < 150.0, "{north}");
    }

    #[test]
    fn places_fall_in_the_tiles_web_maps_put_them_in() {
        // Barcelona, by web maps' own formula: zoom 13's column 4145 and row 3059.
        let (lat, lon) = (41.385_f64, 2.17);
        let row = (1.0 - lat.to_radians().tan().asinh() / std::f64::consts::PI) / 2.0;
        let (x, y) = mercator(unit(lat, lon));
        assert_eq!(
            ((x * 8192.0) as u32, (y * 8192.0) as u32),
            (4145, (row * 8192.0) as u32)
        );
        assert_eq!((row * 8192.0) as u32, 3059);
        // The tiles' zoom: a tile's pixel no bigger than the picture's, up to the layer's most.
        assert_eq!(tile_zoom(Layer::Satellite, pixels(3.4), 0.0), 4);
        assert_eq!(tile_zoom(Layer::Satellite, pixels(18.0), 0.0), 14);
        assert_eq!(tile_zoom(Layer::Satellite, pixels(5.2), 0.0), 6);
        assert_eq!(tile_zoom(Layer::Satellite, pixels(5.2), 60.0), 5);
        assert_eq!((wrap(190.0), wrap(-180.0)), (-170.0, -180.0));
    }

    /// A tile of one color, as a PNG, of the coarsest zooms only.
    fn solid(_: Layer, (zoom, ..): (u8, u32, u32)) -> Result<Vec<u8>, String> {
        if zoom > BASE {
            return Err("only the coarsest".into());
        }
        let mut png = std::io::Cursor::new(Vec::new());
        let tile = RgbaImage::from_pixel(256, 256, image::Rgba([200, 30, 40, 255]));
        tile.write_to(&mut png, image::ImageFormat::Png)
            .map_err(|err| err.to_string())?;
        Ok(png.into_inner())
    }

    #[test]
    fn a_globe_draws_from_coarser_tiles_until_its_own_come_and_stands_places_as_columns() {
        let (tx, rx) = sync_channel(64);
        let mut tiles = Tiles::fetched_by(tx, solid);
        let place = |name: &str, lat: f64, lon: f64, value: f64| Feature {
            shapes: vec![Shape::Place(Spot { lat, lon, up: 0.0 })],
            name: name.into(),
            value: Some(value),
            color: None,
            open: None,
        };
        let path = Feature {
            shapes: vec![Shape::Path(vec![
                Spot {
                    lat: 40.6,
                    lon: -73.8,
                    up: 0.0,
                },
                Spot {
                    lat: 51.5,
                    lon: -0.45,
                    up: 10_000.0,
                },
            ])],
            ..Feature::default()
        };
        let globe = Globe {
            features: vec![
                place("NYSE", 40.7, -74.0, 0.02),
                place("LSE", 51.5, -0.1, -0.01),
                path,
            ],
            map: Map::Satellite,
            view: Some(View {
                lat: 45.0,
                lon: -60.0,
                zoom: Some(3.0),
                tilt: 35.0,
            }),
        };
        let mut camera = Camera::default();
        camera.follow(&globe);
        let image = render(&globe, &mut camera, &mut tiles, 320, 240).unwrap();
        // Nothing came yet: the sea.
        let [r, _, b, a] = image.get_pixel(160, 120).0;
        assert!(b > r && a == 255);
        assert!(!tiles.pending.is_empty());
        // Only the coarsest tiles can be had: they stand in for the finer ones.
        let started = Instant::now();
        while !tiles.pending.is_empty() {
            let _ = rx.recv_timeout(Duration::from_secs(5));
            tiles.take();
            assert!(
                started.elapsed() < Duration::from_secs(20),
                "{:?}",
                tiles.pending
            );
        }
        let image = render(&globe, &mut camera, &mut tiles, 320, 240).unwrap();
        let red = |pixel: &image::Rgba<u8>| pixel.0[0] > 120 && pixel.0[1] < 60;
        assert!(image.pixels().filter(|pixel| red(pixel)).count() > 10_000);
        // NYSE's column, green as it rose, stands over the tiles.
        let green = image
            .pixels()
            .filter(|pixel| pixel.0[1] > pixel.0[0] + 40)
            .count();
        assert!(green > 20, "{green} green pixels");
        // Going from place to place: to NYSE, then LSE, then round to the path.
        let (tx, _rx) = sync_channel(4);
        camera.on_key(KeyCode::Char(']'), &globe, &tx);
        assert!(camera.selected == Some(0) && close(camera.view.lat, 40.7));
        camera.on_key(KeyCode::Char('['), &globe, &tx);
        assert_eq!(camera.selected, Some(2));
        // Zooming, tipping and another map; a frame that says the same leaves them.
        camera.on_key(KeyCode::Char('+'), &globe, &tx);
        camera.on_key(KeyCode::Char('t'), &globe, &tx);
        camera.on_key(KeyCode::Char('m'), &globe, &tx);
        assert_eq!(
            (camera.zoom(), camera.view.tilt, camera.map),
            (4.0, 60.0, Map::Streets)
        );
        camera.follow(&globe);
        assert_eq!((camera.zoom(), camera.map), (4.0, Map::Streets));
        // Tipped as far as it goes, then back to straight down; from between two, the next.
        camera.on_key(KeyCode::Char('t'), &globe, &tx);
        assert_eq!(camera.view.tilt, 0.0);
        camera.view.tilt = 45.0;
        camera.on_key(KeyCode::Char('t'), &globe, &tx);
        assert_eq!(camera.view.tilt, 60.0);
        // One that says another view goes there.
        let moved = Globe {
            view: None,
            ..globe
        };
        camera.follow(&moved);
        assert_eq!((camera.view, camera.map), (View::default(), Map::Streets));
        // The plain map asks for no tiles.
        camera.map = Map::Plain;
        let mut plain = Tiles::fetched_by(tx, solid);
        assert!(render(&moved, &mut camera, &mut plain, 80, 60).is_some());
        assert!(plain.pending.is_empty() && !plain.started);
    }

    #[test]
    fn the_middle_of_an_area_is_its_outer_ring_s() {
        let ring = [
            (0.0, 10.0),
            (0.0, 20.0),
            (10.0, 20.0),
            (10.0, 10.0),
            (0.0, 10.0),
        ]
        .map(|(lat, lon)| Spot { lat, lon, up: 0.0 });
        let area = Feature {
            shapes: vec![Shape::Area(vec![ring.to_vec()])],
            ..Feature::default()
        };
        let (lat, lon) = area.middle().unwrap();
        assert!(
            (lat - 4.0).abs() < 1.5 && (lon - 14.0).abs() < 1.5,
            "{lat} {lon}"
        );
        // Along a great circle: London to New York goes north of both.
        let path = along(&[
            Spot {
                lat: 51.5,
                lon: -0.1,
                up: 0.0,
            },
            Spot {
                lat: 40.7,
                lon: -74.0,
                up: 0.0,
            },
        ]);
        let highest = path
            .iter()
            .map(|point| latlon(*point).0)
            .fold(0.0, f64::max);
        assert!(highest > 52.0 && path.len() > 20, "{highest}");
    }
}
