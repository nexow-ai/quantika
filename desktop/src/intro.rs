//! The welcome when the app opens: a HUD frames the window, the cube's facets fly in and lock,
//! its cyan edge flashes with a shockwave and sparks, the wordmark is written in and glitches, a
//! scan passes over it and the tagline is typed, over the window darkened, to a sound made here.
//! Then it all fades away to what's behind.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg;
use winit::event_loop::EventLoopProxy;

use crate::Event;
use crate::backdrop::by_rows;
use crate::paint::{Canvas, Painter};
use crate::tab::Look;

/// The logo, a layer a line: the facets, the cyan edge's glow, then the wordmark.
const LOGO: &str = include_str!("../../assets/brand/logo-dark.svg");
/// How long it lasts.
const LENGTH: f32 = 3.0;
/// How often it's drawn.
const FRAME: Duration = Duration::from_millis(16);
/// What the window is darkened to.
const DARK: [f32; 4] = [4.0, 6.0, 9.0, 255.0];
const CYAN: [f32; 3] = [91.0, 233.0, 245.0];
/// The facets' lines in `LOGO`, as they come in: the top, the left, the right, the bottom left and
/// the cyan edge, each with where it comes from, in the logo's heights.
const FACETS: [(usize, (f32, f32)); 5] = [
    (5, (0.0, -1.2)),
    (6, (-1.4, -0.2)),
    (3, (1.4, 0.4)),
    (2, (-0.8, 1.2)),
    (4, (0.0, 0.0)),
];
const GLOW: usize = 7;
const WORDMARK: usize = 8;
/// When the cyan edge flashes, the wordmark is written, it glitches, the scan passes and the
/// tagline is typed, in seconds.
const FLASH: f32 = 0.98;
const WRITE: (f32, f32) = (1.05, 1.6);
const GLITCHES: [(f32, f32); 3] = [(1.62, 1.68), (1.74, 1.77), (1.83, 1.87)];
const SCAN: (f32, f32) = (1.7, 2.1);
const TYPE: (f32, f32) = (1.65, 2.0);
const TAGLINE: &str = "A L G O R I T H M I C   ·   A G E N T I C   ·   T R A D I N G";
const STATUS: &str = concat!(
    "QUANTIKA v",
    env!("CARGO_PKG_VERSION"),
    "  //  SYSTEMS ONLINE"
);
const SPARKS: u32 = 110;

/// The logo's layers, drawn for a window's width, and the size they were drawn for.
struct Layers {
    width: usize,
    facets: Vec<Pixmap>,
    glow: Pixmap,
    wordmark: Pixmap,
    /// The cyan edge's middle in the layers, which the flash comes from.
    middle: (f32, f32),
}

pub struct Intro {
    /// When its first frame was drawn.
    started: Option<Instant>,
    layers: Option<Layers>,
    frame: Canvas,
    wake: EventLoopProxy<Event>,
}

/// Whether the settings let it play: `"intro": false` keeps it, and its sound, away.
pub fn wanted(config: &std::path::Path) -> bool {
    let settings = fs::read_to_string(config.join("config.json")).unwrap_or_default();
    let settings: serde_json::Value = serde_json::from_str(&settings).unwrap_or_default();
    settings["intro"].as_bool() != Some(false)
}

impl Intro {
    pub fn new(wake: EventLoopProxy<Event>) -> Intro {
        Intro {
            started: None,
            layers: None,
            frame: Canvas::new(0, 0),
            wake,
        }
    }

    /// The window's `canvas` with this moment of it over it, its text drawn by `painter`, or
    /// `None` once it's over.
    pub fn draw(&mut self, canvas: &Canvas, painter: &mut Painter) -> Option<&Canvas> {
        let started = *self.started.get_or_insert_with(|| {
            play();
            tick(self.wake.clone());
            Instant::now()
        });
        let t = started.elapsed().as_secs_f32();
        if t >= LENGTH {
            return None;
        }
        let (width, height) = (canvas.width, canvas.height);
        if self
            .layers
            .as_ref()
            .is_none_or(|layers| layers.width != width)
        {
            self.layers = layers(width);
        }
        if (self.frame.width, self.frame.height) != (width, height) {
            self.frame = Canvas::new(width, height);
        }
        self.frame.pixels.copy_from_slice(&canvas.pixels);
        // In, then out at the end: the logo and the HUD first, then the dark.
        let shown = ease(t / 0.12).min(1.0 - ease((t - (LENGTH - 0.45)) / 0.45));
        let logo = 1.0 - ease((t - (LENGTH - 0.7)) / 0.35);
        let pixels = &mut self.frame.pixels;
        by_rows(pixels, width, |_, row| {
            for pixel in row.iter_mut() {
                *pixel = byte(lerp(float(*pixel), DARK, 0.99 * shown));
            }
        });
        hud(pixels, width, t, logo * shown);
        let Some(layers) = &self.layers else {
            return Some(&self.frame);
        };
        let (logo_w, logo_h) = (layers.glow.width() as f32, layers.glow.height() as f32);
        let at = (
            (width as f32 - logo_w) / 2.0,
            (height as f32 - logo_h) / 2.0,
        );
        let middle = (at.0 + layers.middle.0, at.1 + layers.middle.1);
        let alpha = logo * shown;

        // A line across, as if switched on.
        let scan = ease((t - 0.05) / 0.4);
        if scan > 0.0 && t < 0.8 {
            let fade = 1.0 - ease((t - 0.45) / 0.35);
            let half = scan * width as f32 / 2.0;
            let across = (width as f32 / 2.0 - half, width as f32 / 2.0 + half);
            line(pixels, width, middle.1, across, fade * alpha);
        }
        // A bloom, a ring and sparks out from the cyan edge when it flashes.
        let flash = (-((t - FLASH) / 0.12).powi(2)).exp();
        bloom(pixels, width, middle, 1.8 * logo_h, 0.55 * flash * alpha);
        let wave = (t - FLASH) / 0.8;
        if (0.0..1.0).contains(&wave) {
            let radius = ease(wave) * 0.6 * width as f32;
            ring(
                pixels,
                width,
                middle,
                radius,
                (1.0 - wave).powf(1.5) * alpha,
            );
        }
        sparks(pixels, width, middle, t - FLASH, logo_h, alpha);
        for (index, (facet, (_, from))) in layers.facets.iter().zip(FACETS).enumerate() {
            let p = ease((t - 0.2 - 0.08 * index as f32) / 0.42);
            let off = (1.0 - p) * (1.0 - p);
            let place = (at.0 + from.0 * logo_h * off, at.1 + from.1 * logo_h * off);
            put(pixels, width, facet, place, p * alpha, None, None);
        }
        let glow = 0.55 * ease((t - 0.85) / 0.15) + flash;
        put(
            pixels,
            width,
            &layers.glow,
            at,
            glow.min(1.0) * alpha,
            None,
            None,
        );
        let written = ease((t - WRITE.0) / (WRITE.1 - WRITE.0));
        if written > 0.0 {
            let edge = at.0 + written * logo_w;
            let glitch = GLITCHES
                .iter()
                .position(|&(from, to)| (from..to).contains(&t));
            match glitch {
                // Torn into red and cyan, a little apart, a different way each time.
                Some(which) => {
                    let apart = [7.0, -5.0, 4.0][which];
                    let red = (at.0 + apart, at.1 - apart / 3.0);
                    let cyan = (at.0 - apart, at.1 + apart / 3.0);
                    put(
                        pixels,
                        width,
                        &layers.wordmark,
                        red,
                        0.8 * alpha,
                        None,
                        Some([255.0, 40.0, 90.0]),
                    );
                    put(
                        pixels,
                        width,
                        &layers.wordmark,
                        cyan,
                        0.8 * alpha,
                        None,
                        Some(CYAN),
                    );
                    put(
                        pixels,
                        width,
                        &layers.wordmark,
                        at,
                        0.6 * alpha,
                        Some(edge),
                        None,
                    );
                }
                None => put(pixels, width, &layers.wordmark, at, alpha, Some(edge), None),
            }
            if written < 1.0 {
                let column = (edge - 2.0, edge + 2.0);
                for y in (at.1 + 0.25 * logo_h) as usize..(at.1 + 0.75 * logo_h) as usize {
                    glint(&mut pixels[y * width..(y + 1) * width], column, alpha);
                }
            }
        }
        // A scan down over the logo, as a hologram's.
        let scanned = (t - SCAN.0) / (SCAN.1 - SCAN.0);
        if (0.0..1.0).contains(&scanned) {
            let y = at.1 + ease(scanned) * logo_h;
            let across = (at.0 - 0.05 * logo_w, at.0 + 1.05 * logo_w);
            line(pixels, width, y, across, 0.7 * (1.0 - scanned) * alpha);
        }
        // The tagline typed under it, and the status in the corner.
        let cell = painter.cell;
        let typed = ((t - TYPE.0) / (TYPE.1 - TYPE.0)).clamp(0.0, 1.0);
        let below = (at.1 + logo_h) as u32 + cell.1;
        let shown_text = |text: &str, part: f32| {
            text.chars()
                .take((part * text.chars().count() as f32).ceil() as usize)
                .collect::<String>()
        };
        if typed > 0.0 {
            let x = (width as u32).saturating_sub(TAGLINE.chars().count() as u32 * cell.0) / 2;
            let cursor = typed < 1.0 || ((t * 4.0) as u32).is_multiple_of(2);
            let text = shown_text(TAGLINE, typed) + if cursor { "█" } else { "" };
            write(
                &mut self.frame,
                painter,
                (x, below),
                &text,
                [150.0, 236.0, 245.0],
                alpha,
            );
        }
        let status = ((t - 0.45) / 0.5).clamp(0.0, 1.0);
        if status > 0.0 {
            let inset = hud_inset(width, height);
            let text = shown_text(STATUS, status);
            let x = (width as f32 - inset) as u32 - STATUS.chars().count() as u32 * cell.0;
            let y = (height as f32 - inset) as u32 - 2 * cell.1;
            write(
                &mut self.frame,
                painter,
                (x, y),
                &text,
                [120.0, 130.0, 150.0],
                alpha,
            );
        }
        Some(&self.frame)
    }
}

/// How far in from the window's edges the HUD is.
fn hud_inset(width: usize, height: usize) -> f32 {
    0.045 * width.min(height) as f32
}

/// Brackets in the window's corners, drawn out as it starts.
fn hud(pixels: &mut [[u8; 4]], width: usize, t: f32, alpha: f32) {
    let height = pixels.len() / width;
    let inset = hud_inset(width, height);
    let arm = ease((t - 0.1) / 0.5) * 0.09 * width.min(height) as f32;
    if arm < 1.0 {
        return;
    }
    let (left, right) = (inset, width as f32 - inset);
    let (top, bottom) = (inset, height as f32 - inset);
    let corners = [
        (left, top, 1.0, 1.0),
        (right, top, -1.0, 1.0),
        (left, bottom, 1.0, -1.0),
    ];
    for (x, y, sx, sy) in corners.into_iter().chain([(right, bottom, -1.0, -1.0)]) {
        // Two pixels thick, along and down from the corner.
        for (step, thick) in (0..arm as i32).flat_map(|step| [(step, 0), (step, 1)]) {
            let (step, thick) = (step as f32, thick as f32);
            for (px, py) in [
                (x + sx * step, y + sy * thick),
                (x + sx * thick, y + sy * step),
            ] {
                let (px, py) = (px as usize, py as usize);
                if px < width && py < height {
                    light(&mut pixels[py * width + px], CYAN, 0.85 * alpha);
                }
            }
        }
    }
}

/// A burst of sparks out from `middle`, `since` seconds after it.
fn sparks(
    pixels: &mut [[u8; 4]],
    width: usize,
    middle: (f32, f32),
    since: f32,
    size: f32,
    alpha: f32,
) {
    if since <= 0.0 {
        return;
    }
    let height = pixels.len() / width;
    for spark in 0..SPARKS {
        let life = 0.5 + 0.6 * noise(spark * 3);
        let p = since / life;
        if p >= 1.0 {
            continue;
        }
        let angle = std::f32::consts::TAU * noise(spark * 3 + 1);
        let far = size * (0.6 + 2.6 * noise(spark * 3 + 2));
        // A head and a trail behind it.
        for trail in 0..5 {
            let along = ease((p - 0.035 * trail as f32).max(0.0)) * far;
            let (x, y) = (
                middle.0 + angle.cos() * along,
                middle.1 + angle.sin() * along,
            );
            let bright = 1.6 * alpha * (1.0 - p).powi(2) * (1.0 - 0.2 * trail as f32);
            for dy in -3i32..=3 {
                for dx in -3i32..=3 {
                    let (px, py) = (x as i32 + dx, y as i32 + dy);
                    if px < 0 || py < 0 || px as usize >= width || py as usize >= height {
                        continue;
                    }
                    let soft = (-((dx * dx + dy * dy) as f32) / 2.5).exp();
                    let color = if trail == 0 {
                        [230.0, 255.0, 255.0]
                    } else {
                        CYAN
                    };
                    light(
                        &mut pixels[py as usize * width + px as usize],
                        color,
                        bright * soft,
                    );
                }
            }
        }
    }
}

/// A number from 0 to 1 that looks random, the same for the same `seed`.
fn noise(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    x as f32 / u32::MAX as f32
}

/// Writes `text` on `canvas` with its top left at `at`, in `color`, `alpha` of it, over the dark.
fn write(
    canvas: &mut Canvas,
    painter: &mut Painter,
    at: (u32, u32),
    text: &str,
    color: [f32; 3],
    alpha: f32,
) {
    // Faded to the dark, it would be dark letters over what comes after it.
    if alpha < 0.05 {
        return;
    }
    let columns = text.chars().count().max(1) as u16;
    let size = |n: u16| std::num::NonZeroU16::new(n.max(1)).expect("not 0");
    let mut parser = vt100::Parser::new(size(1), size(columns), 0);
    let [r, g, b] = lerp([DARK[0], DARK[1], DARK[2]], color, alpha).map(|c| c as u8);
    parser.process(format!("\x1b[38;2;{r};{g};{b}m{text}").as_bytes());
    let cells: Vec<vt100::Cell> = (0..columns)
        .filter_map(|column| parser.screen().cell(0, column).cloned())
        .collect();
    let look = Look::default();
    painter.row(
        canvas,
        at,
        0,
        (&cells, &[]),
        &look,
        &std::collections::HashMap::new(),
        None,
    );
}

/// From 0 to 1 as `t` does, slowing at the end.
fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

fn lerp<const N: usize>(a: [f32; N], b: [f32; N], part: f32) -> [f32; N] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * part)
}

fn float(pixel: [u8; 4]) -> [f32; 4] {
    pixel.map(f32::from)
}

fn byte(pixel: [f32; 4]) -> [u8; 4] {
    pixel.map(|channel| (channel + 0.5) as u8)
}

/// Light over a pixel: `color`, `part` of it.
fn light(pixel: &mut [u8; 4], color: [f32; 3], part: f32) {
    let [r, g, b] = color;
    *pixel = byte(lerp(float(*pixel), [r, g, b, 255.0], part.clamp(0.0, 1.0)));
}

/// The logo's layers, a width to fit `width` pixels.
fn layers(width: usize) -> Option<Layers> {
    let lines: Vec<&str> = LOGO.lines().collect();
    let tree = |line: usize| {
        let text = format!("{}\n{}\n{}\n</svg>", lines[0], lines[1], lines[line]);
        let options = usvg::Options::default();
        usvg::Tree::from_str(&text, &options, &usvg::Resolvers::default()).ok()
    };
    let size = tree(GLOW)?.size();
    let scale = (0.42 * width as f32).min(1100.0) / size.width();
    let (w, h) = (
        (size.width() * scale).ceil() as u32,
        (size.height() * scale).ceil() as u32,
    );
    let draw = |line: usize| -> Option<Pixmap> {
        let mut pixmap = Pixmap::new(w, h)?;
        resvg::render(
            &tree(line)?,
            Transform::from_scale(scale, scale),
            &mut pixmap.as_mut(),
        );
        Some(pixmap)
    };
    // The cyan edge's middle, in the logo's own units: its viewBox starts 78 down.
    let middle = (94.2 * scale, (226.3 - 78.0) * scale);
    Some(Layers {
        width,
        facets: FACETS
            .iter()
            .map(|&(line, _)| draw(line))
            .collect::<Option<_>>()?,
        glow: draw(GLOW)?,
        wordmark: draw(WORDMARK)?,
        middle,
    })
}

/// Puts `layer` over `pixels` (`width` wide) with its top left at `at`, `alpha` of it, only left
/// of `edge` if there's one, and all in `tint` if there's one.
#[allow(clippy::too_many_arguments)]
fn put(
    pixels: &mut [[u8; 4]],
    width: usize,
    layer: &Pixmap,
    at: (f32, f32),
    alpha: f32,
    edge: Option<f32>,
    tint: Option<[f32; 3]>,
) {
    if alpha <= 0.0 {
        return;
    }
    let height = pixels.len() / width;
    let (x0, y0) = (at.0.round() as i64, at.1.round() as i64);
    let (w, h) = (layer.width() as i64, layer.height() as i64);
    let rows = (y0.max(0) as usize).min(height)..((y0 + h).max(0) as usize).min(height);
    let right = edge
        .map_or(x0 + w, |edge| edge as i64)
        .min(x0 + w)
        .min(width as i64);
    let data = layer.pixels();
    let part = &mut pixels[rows.start * width..rows.end * width];
    by_rows(part, width, |at, row| {
        let y = (rows.start + at) as i64 - y0;
        for x in x0.max(0)..right.max(0) {
            let source = data[(y * w + x - x0) as usize];
            let (a, out) = (
                f32::from(source.alpha()) * alpha / 255.0,
                &mut row[x as usize],
            );
            let over = [source.red(), source.green(), source.blue(), source.alpha()].map(f32::from);
            let over = match tint {
                Some([r, g, b]) => [r, g, b, 255.0].map(|c| c * over[3] / 255.0),
                None => over,
            };
            *out = byte(std::array::from_fn(|c| {
                over[c] * alpha + f32::from(out[c]) * (1.0 - a)
            }));
        }
    });
}

/// A cyan line across row `y`, from and to the `span` given, soft above and below.
fn line(pixels: &mut [[u8; 4]], width: usize, y: f32, (from, to): (f32, f32), alpha: f32) {
    let height = pixels.len() / width;
    for dy in -8i32..=8 {
        let Some(row) = usize::try_from(y as i32 + dy)
            .ok()
            .filter(|&row| row < height)
        else {
            continue;
        };
        let part = alpha * (-(dy as f32 / 2.5).powi(2)).exp();
        let core = if dy.abs() <= 1 {
            [235.0, 255.0, 255.0]
        } else {
            CYAN
        };
        for x in from.max(0.0) as usize..(to.max(0.0) as usize).min(width) {
            light(&mut pixels[row * width + x], core, part);
        }
    }
}

/// A soft cyan light around `middle`, `reach` pixels far.
fn bloom(pixels: &mut [[u8; 4]], width: usize, middle: (f32, f32), reach: f32, alpha: f32) {
    if alpha <= 0.004 {
        return;
    }
    let height = pixels.len() / width;
    let rows = (middle.1 - reach).max(0.0) as usize..((middle.1 + reach) as usize).min(height);
    let part = &mut pixels[rows.start * width..rows.end * width];
    by_rows(part, width, |at, row| {
        let dy = (rows.start + at) as f32 - middle.1;
        for (x, pixel) in row.iter_mut().enumerate() {
            let far = ((x as f32 - middle.0).powi(2) + dy * dy) / (reach * reach);
            if far < 1.0 {
                light(pixel, CYAN, alpha * (1.0 - far).powi(2));
            }
        }
    });
}

/// A thin cyan ring around `middle`, `radius` pixels out.
fn ring(pixels: &mut [[u8; 4]], width: usize, middle: (f32, f32), radius: f32, alpha: f32) {
    let height = pixels.len() / width;
    let reach = radius + 12.0;
    let rows = (middle.1 - reach).max(0.0) as usize..((middle.1 + reach) as usize).min(height);
    let part = &mut pixels[rows.start * width..rows.end * width];
    by_rows(part, width, |at, row| {
        let dy = (rows.start + at) as f32 - middle.1;
        for (x, pixel) in row.iter_mut().enumerate() {
            let off = ((x as f32 - middle.0).hypot(dy) - radius).abs();
            if off < 12.0 {
                let core = (1.5 - off).clamp(0.0, 1.0);
                light(
                    pixel,
                    CYAN,
                    alpha * (0.9 * core + 0.35 * (-(off / 5.0).powi(2)).exp()),
                );
            }
        }
    });
}

/// The bright edge the wordmark is written behind, at `columns` of `row`.
fn glint(row: &mut [[u8; 4]], (from, to): (f32, f32), alpha: f32) {
    let middle = (from + to) / 2.0;
    let start = (from - 10.0).max(0.0) as usize;
    let end = ((to + 10.0).max(0.0) as usize).min(row.len());
    for (x, pixel) in row.iter_mut().enumerate().take(end).skip(start) {
        let off = (x as f32 - middle).abs();
        let core = if off < 1.5 {
            [235.0, 255.0, 255.0]
        } else {
            CYAN
        };
        light(pixel, core, alpha * (-(off / 4.0).powi(2)).exp());
    }
}

/// Wakes the window for each frame until it's over.
fn tick(wake: EventLoopProxy<Event>) {
    thread::spawn(move || {
        let end = Instant::now() + Duration::from_secs_f32(LENGTH + 0.1);
        while Instant::now() < end {
            thread::sleep(FRAME);
            if wake.send_event(Event::Frame).is_err() {
                return;
            }
        }
        let _ = wake.send_event(Event::Frame);
    });
}

/// Plays the sound, through the desktop's own sound server: nothing if there's none.
fn play() {
    thread::spawn(|| {
        let folder =
            std::env::var_os("XDG_RUNTIME_DIR").map_or_else(std::env::temp_dir, PathBuf::from);
        let path = folder.join("quantika-intro.wav");
        if fs::write(&path, wav(&sound())).is_err() {
            return;
        }
        for player in ["pw-play", "paplay"] {
            let mut command = Command::new(player);
            command
                .arg(&path)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            if let Ok(mut playing) = command.spawn() {
                let _ = playing.wait();
                break;
            }
        }
        let _ = fs::remove_file(&path);
    });
}

const RATE: u32 = 44_100;

/// A resonant state-variable filter: one step gives its low-pass and its band-pass.
#[derive(Default)]
struct Filter {
    low: f32,
    band: f32,
}

impl Filter {
    fn run(&mut self, input: f32, cutoff: f32, damping: f32) -> (f32, f32) {
        let tune = 2.0 * (std::f32::consts::PI * cutoff / RATE as f32).sin();
        self.low += tune * self.band;
        self.band += tune * (input - self.low - damping * self.band);
        (self.low, self.band)
    }
}

/// The sound, timed to the picture, of a ship's computer waking: a hum swelling as its filter
/// opens and a warp rising, data chattering as the facets lock and the wordmark is written, a deep
/// pulse, a choir sliding from "oo" to "ah" and a crystal bell when the edge flashes, a sonar ping
/// for the scan and two notes up for "systems online", all in a wide space.
fn sound() -> Vec<f32> {
    use std::f32::consts::TAU;
    let rate = RATE as f32;
    let mut out = vec![0.0f32; (rate * LENGTH) as usize];
    let mut add = |from: f32, to: f32, voice: &mut dyn FnMut(f32) -> f32| {
        let first = (from * rate) as usize;
        let last = ((to * rate) as usize).min(out.len());
        for (at, sample) in out.iter_mut().enumerate().take(last).skip(first) {
            *sample += voice(at as f32 / rate - from);
        }
    };
    // Detuned saws, summed: the raw stuff of the hum and the choir.
    let saws = |phases: &mut [f32], freqs: &[f32]| -> f32 {
        let mut sum = 0.0;
        for (phase, freq) in phases.iter_mut().zip(freqs) {
            *phase = (*phase + freq / rate) % 1.0;
            sum += 2.0 * *phase - 1.0;
        }
        sum
    };
    // The hum: saws a fifth apart under a resonant filter opening up to the flash and closing
    // behind it, over a sub.
    let (mut filter, mut phases) = (Filter::default(), [0.0f32; 4]);
    add(0.0, LENGTH, &mut |t| {
        let swell = if t < FLASH {
            t / FLASH
        } else {
            (-(t - FLASH) / 1.2).exp()
        };
        let raw = saws(&mut phases, &[110.0, 110.6, 164.8, 165.3]);
        let (low, _) = filter.run(raw, 140.0 + 2200.0 * swell * swell, 0.3);
        (0.05 * low + 0.12 * (TAU * 55.0 * t).sin()) * swell.max(0.25) * (t / 0.3).min(1.0)
    });
    // The warp: noise through a narrow band sweeping up, cut at the flash.
    let mut filter = Filter::default();
    add(0.0, FLASH, &mut |t| {
        let white = 2.0 * noise((t * rate) as u32) - 1.0;
        let (_, band) = filter.run(white, 250.0 * 24f32.powf(t / FLASH), 0.1);
        0.03 * band * (t / FLASH).powi(3) * ((FLASH - t) / 0.02).min(1.0)
    });
    // The computer thinking: quick blips at random notes of a pentatonic scale.
    let (mut at, mut blip) = (0.3, 1_000_000);
    while at < WRITE.1 {
        blip += 3;
        let step = [0, 3, 5, 7, 10, 12, 15, 17, 19, 22][(noise(blip) * 9.99) as usize];
        let note = 1046.5 * 2f32.powf(step as f32 / 12.0);
        let length = 0.03 + 0.03 * noise(blip + 1);
        add(at, at + length, &mut |t| {
            let gate = (t / 0.003).min(1.0) * ((length - t) / 0.005).clamp(0.0, 1.0);
            0.03 * gate * ((TAU * note * t).sin() + 0.25 * (3.0 * TAU * note * t).sin())
        });
        at += length + 0.01 + 0.05 * noise(blip + 2);
    }
    // The flash: a pulse falling deep.
    let mut phase = 0.0f32;
    add(FLASH, LENGTH, &mut |t| {
        phase = (phase + (32.0 + 60.0 * (-t / 0.15).exp()) / rate) % 1.0;
        0.45 * (TAU * phase).sin() * (-t / 0.6).exp() * (t / 0.005).min(1.0)
    });
    // The choir: an A chord of saws through three formants gliding from "oo" to "ah".
    let (mut filters, mut phases) = (<[Filter; 3]>::default(), [0.0f32; 6]);
    add(FLASH, LENGTH, &mut |t| {
        let raw = saws(&mut phases, &[220.0, 220.8, 329.6, 330.5, 440.0, 441.1]);
        let open = ease(t / 0.5);
        let mut voice = 0.0;
        for (filter, (from, to, gain)) in filters.iter_mut().zip([
            (300.0, 800.0, 1.0),
            (870.0, 1150.0, 0.6),
            (2240.0, 2900.0, 0.3),
        ]) {
            voice += gain * filter.run(raw, from + (to - from) * open, 0.15).1;
        }
        0.012 * voice * (t / 0.15).min(1.0) * (-t / 1.0).exp()
    });
    // The bell: frequency modulation at an odd ratio, its brightness dying first.
    add(FLASH, LENGTH, &mut |t| {
        let bend = 4.0 * (-t / 0.25).exp() * (TAU * 1760.0 * 1.4 * t).sin();
        0.07 * (TAU * 1760.0 * t + bend).sin() * (-t / 0.8).exp() * (t / 0.002).min(1.0)
    });
    // The scan: a sonar ping.
    add(SCAN.0, LENGTH, &mut |t| {
        0.08 * (TAU * 1975.5 * t).sin() * (-t / 0.3).exp() * (t / 0.002).min(1.0)
    });
    // Systems online: two notes up, a fourth apart.
    for (at, note) in [(TYPE.1 + 0.02, 1318.5), (TYPE.1 + 0.14, 1760.0)] {
        add(at, LENGTH, &mut |t| {
            0.06 * (TAU * note * t).sin() * (-t / 0.35).exp() * (t / 0.004).min(1.0)
        });
    }
    // Space: a reverb of four damped combs and two all-passes, then an echo.
    let mut wet = vec![0.0f32; out.len()];
    for delay in [0.0297, 0.0371, 0.0411, 0.0437] {
        let delay = (delay * rate) as usize;
        let (mut comb, mut damped) = (vec![0.0f32; out.len()], 0.0f32);
        for at in delay..out.len() {
            damped += 0.4 * (comb[at - delay] - damped);
            comb[at] = out[at] + 0.84 * damped;
            wet[at] += 0.25 * comb[at];
        }
    }
    for delay in [0.005, 0.0017] {
        let delay = (delay * rate) as usize;
        let input = wet.clone();
        for at in delay..wet.len() {
            wet[at] = -0.7 * input[at] + input[at - delay] + 0.7 * wet[at - delay];
        }
    }
    let delay = (0.23 * rate) as usize;
    for at in 0..out.len() {
        out[at] += 0.5 * wet[at];
        if at >= delay {
            out[at] += 0.3 * out[at - delay];
        }
    }
    // Nothing over full scale, and a quiet end.
    let peak = out
        .iter()
        .fold(0.0f32, |peak, sample| peak.max(sample.abs()));
    let fade = (0.08 * rate) as usize;
    let length = out.len();
    for (at, sample) in out.iter_mut().enumerate() {
        *sample *= 0.85 / peak.max(1e-6) * ((length - at) as f32 / fade as f32).min(1.0);
    }
    out
}

/// `samples` as a WAV file: one channel, 16 bits, at `RATE`.
fn wav(samples: &[f32]) -> Vec<u8> {
    let data = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data as usize);
    out.extend(b"RIFF");
    out.extend((36 + data).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes()); // PCM
    out.extend(1u16.to_le_bytes()); // one channel
    out.extend(RATE.to_le_bytes());
    out.extend((RATE * 2).to_le_bytes());
    out.extend(2u16.to_le_bytes());
    out.extend(16u16.to_le_bytes());
    out.extend(b"data");
    out.extend(data.to_le_bytes());
    for sample in samples {
        out.extend(((sample.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sound_is_a_short_clean_wav() {
        let samples = sound();
        assert_eq!(samples.len(), (RATE as f32 * LENGTH) as usize);
        let peak = samples
            .iter()
            .fold(0.0f32, |peak, sample| peak.max(sample.abs()));
        assert!((0.8..=0.86).contains(&peak), "loud, never clipping: {peak}");
        assert!(samples.last().unwrap().abs() < 0.01, "it ends quietly");
        let file = wav(&samples);
        assert_eq!(&file[..4], b"RIFF");
        assert_eq!(file.len(), 44 + 2 * samples.len());
    }

    #[test]
    fn the_logo_comes_apart_in_layers() {
        let layers = layers(1920).expect("the logo draws");
        assert_eq!(layers.facets.len(), 5);
        let ink = |pixmap: &Pixmap| pixmap.pixels().iter().filter(|p| p.alpha() > 0).count();
        assert!(
            layers.facets.iter().all(|facet| ink(facet) > 100),
            "each facet has ink"
        );
        assert!(
            ink(&layers.wordmark) > ink(&layers.facets[0]),
            "the wordmark is wider"
        );
        assert!(layers.glow.width() as f32 <= 0.42 * 1920.0 + 1.0);
    }

    #[test]
    fn eases_from_0_to_1() {
        assert_eq!(
            (ease(-1.0), ease(0.0), ease(1.0), ease(2.0)),
            (0.0, 0.0, 1.0, 1.0)
        );
        assert!(ease(0.5) > 0.5, "fast, then slow");
    }
}
