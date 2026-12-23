//! Kwami's face: a wire-mesh blob that breathes, listens, thinks and speaks. A port of LEX's
//! software blob (LexDictum's `app/avatar/softwareBlob.ts`), the kwami library's look drawn on
//! the CPU, with the library's displacement for each mood (`blob-xyz/displacement.ts`) and Kwami's
//! recipe, its "Cotton Candy" template. The noise is LEX's field of sines, not simplex noise: it
//! looks the same at this size and costs a fraction.

use image::RgbaImage;

/// The UV sphere's rings and segments.
const LAT: usize = 26;
const LON: usize = 36;
const COLS: usize = LON + 1;

// Kwami's recipe (LexDictum's `KWAMI_RECIPE`).
const SPIKES: [f64; 3] = [1.2, 1.0, 0.95];
const AMPLITUDE: [f64; 3] = [3.6, 1.3, 0.9];
const TIME: [f64; 3] = [7.3, 0.1, 6.5];
/// Radians a 60 Hz frame.
const ROTATION: [f64; 3] = [0.003, 0.002, 0.004];
const ORIENTATION: [f64; 3] = [22.0, 260.0, 260.0];
const BREATHING: f64 = 0.025;
const SHININESS: f64 = 176.0;
const LIGHT: f64 = 1.6;
/// LEX draws its wire at 0.15 over a dark page; over a terminal it would vanish.
const OPACITY: f64 = 0.85;
/// How much a voice moves the surface, and how many more spikes it grows: under LEX's 1.45 and
/// 1.18, as finer spikes than this mesh's 36 segments break up into shards.
const REACTIVITY: f64 = 0.8;
const SPIKE_DENSITY: f64 = 0.35;
/// The loudness below which the surface doesn't follow it.
const QUIET: f32 = 0.075 * 0.75;
/// One thinking swirl, in seconds.
const THINKING: f64 = 10.0;

/// What Kwami is doing, which the blob shows.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mood {
    #[default]
    Idle,
    /// The microphone is open: the surface draws in and pulses with the voice it hears.
    Listening,
    Thinking,
    /// Its own voice pushes the surface out.
    Speaking,
}

/// A blob, which remembers its last frame to ease into the next.
pub struct Blob {
    /// Each vertex's radius, eased.
    radii: Vec<f64>,
    angles: [f64; 3],
    listening: f64,
    thinking: f64,
    /// When it began to think.
    since: f64,
    /// The seconds of the last frame.
    last: Option<f64>,
}

impl Default for Blob {
    fn default() -> Blob {
        Blob {
            radii: vec![1.0; (LAT + 1) * COLS],
            angles: ORIENTATION.map(f64::to_radians),
            listening: 0.0,
            thinking: 0.0,
            since: 0.0,
            last: None,
        }
    }
}

/// A smooth signed field standing in for simplex noise: bumps about one unit across, as the
/// library's `noise3D`. LEX's.
fn field(x: f64, y: f64, z: f64) -> f64 {
    (x * 3.0 + 1.7 * (y * 2.1).sin()).sin()
        * (y * 3.0 + 1.3).cos()
        * (z * 3.0 + 0.6 * (x * 2.3).cos()).sin()
}

/// The unit directions of the sphere's vertices, ring by ring.
fn directions() -> impl Iterator<Item = [f64; 3]> {
    (0..=LAT).flat_map(|i| {
        let theta = i as f64 / LAT as f64 * std::f64::consts::PI;
        (0..=LON).map(move |j| {
            let phi = j as f64 / LON as f64 * std::f64::consts::TAU;
            [
                theta.sin() * phi.cos(),
                theta.cos(),
                theta.sin() * phi.sin(),
            ]
        })
    })
}

/// How much of the way to a target to go in `dt` seconds, for a step `rate` of a 60 Hz frame.
fn eased(rate: f64, dt: f64) -> f64 {
    1.0 - (1.0 - rate).powf(60.0 * dt)
}

fn rotate([x, y, z]: [f64; 3], [ax, ay, az]: [f64; 3]) -> [f64; 3] {
    let (x1, z1) = (x * ay.cos() + z * ay.sin(), -x * ay.sin() + z * ay.cos());
    let (y2, z2) = (y * ax.cos() - z1 * ax.sin(), y * ax.sin() + z1 * ax.cos());
    [
        x1 * az.cos() - y2 * az.sin(),
        x1 * az.sin() + y2 * az.cos(),
        z2,
    ]
}

/// A vertex on screen: where, how deep, and its colour.
#[derive(Clone, Copy)]
struct Placed {
    x: f64,
    y: f64,
    z: f64,
    rgba: [f64; 4],
}

impl Blob {
    /// Draws the blob at `seconds`, `width` by `height` pixels, transparent around it, in
    /// `colors`' bands, doing `mood` with `level` as the voice's loudness, 0 to 1.
    pub fn frame(
        &mut self,
        seconds: f64,
        mood: Mood,
        level: f32,
        colors: [[u8; 3]; 3],
        (width, height): (u32, u32),
    ) -> RgbaImage {
        let first = self.last.is_none();
        let dt = self
            .last
            .map_or(0.0, |last| (seconds - last).clamp(0.0, 0.5));
        self.last = Some(seconds);
        let loud = matches!(mood, Mood::Listening | Mood::Speaking) && level > QUIET;
        // The library's: bands weighted 0.7, 0.9, 0.5, of one loudness here.
        let push = match loud {
            true => {
                (f64::from(level) * (0.55 * 0.7 + 0.58 * 0.9 + 0.35 * 0.5) * REACTIVITY).min(3.0)
            }
            false => 0.0,
        };
        let boost = 1.0 + push * SPIKE_DENSITY;
        let blend = eased(0.05, dt);
        let to = |on: bool| if on { 1.0 } else { 0.0 };
        self.listening += (to(mood == Mood::Listening) - self.listening) * blend;
        if mood == Mood::Thinking && self.thinking < 0.01 {
            self.since = seconds;
        }
        self.thinking += (to(mood == Mood::Thinking) - self.thinking) * blend;
        let spin = if loud { 0.4 } else { 1.0 };
        for (angle, speed) in self.angles.iter_mut().zip(ROTATION) {
            *angle += speed * 60.0 * dt * spin;
        }
        // The first frame takes its shape at once.
        let follow = match first {
            true => 1.0,
            false => eased(if loud { 0.3 + 0.65 * 0.4 } else { 0.25 }, dt),
        };
        let shape = Shape::new(seconds, push, boost, self, mood);
        for (radius, dir) in self.radii.iter_mut().zip(directions()) {
            *radius += (shape.radius(dir) - *radius) * follow;
        }
        let breath = match loud {
            true => 1.0,
            false => 1.0 + BREATHING * 0.15 * (seconds * 1.8).sin(),
        };
        self.draw(colors, breath, width, height)
    }

    fn draw(&self, colors: [[u8; 3]; 3], breath: f64, width: u32, height: u32) -> RgbaImage {
        let (w, h) = (width as usize, height as usize);
        let mut pixels = vec![0u8; w * h * 4];
        let mut depth = vec![f64::NEG_INFINITY; w * h];
        let fit = w.min(h) as f64 * 1.15;
        let placed: Vec<Placed> = (self.radii.iter().zip(directions()))
            .map(|(&radius, dir)| {
                let world = rotate(dir.map(|d| d * radius * breath), self.angles);
                let normal = rotate(dir, self.angles);
                let s = fit / (3.15 - world[2]);
                // Banded: the undisplaced height picks the band, so bands stay on the surface.
                let band = ((dir[1] + 1.0) * 3.5).floor() as usize % 3;
                Placed {
                    x: w as f64 / 2.0 + world[0] * s,
                    y: h as f64 / 2.0 - world[1] * s,
                    z: world[2],
                    rgba: shade(colors[band], normal[2]),
                }
            })
            .collect();
        for i in 0..LAT {
            for j in 0..LON {
                let a = i * COLS + j;
                let [pa, pb, pc, pd] = [a, a + 1, a + COLS, a + COLS + 1].map(|at| placed[at]);
                // Only the quads facing the viewer.
                if (pb.x - pa.x) * (pc.y - pa.y) - (pc.x - pa.x) * (pb.y - pa.y) >= 0.0 {
                    continue;
                }
                for (from, to) in [(pa, pb), (pb, pd), (pd, pc), (pc, pa)] {
                    line(&mut pixels, &mut depth, (w, h), from, to);
                }
            }
        }
        RgbaImage::from_raw(width, height, pixels).unwrap_or_default()
    }
}

/// What a frame's surface does, the same for every vertex.
struct Shape {
    t: [f64; 3],
    push: f64,
    boost: f64,
    detail: f64,
    listening: f64,
    thinking: f64,
    progress: f64,
}

impl Shape {
    fn new(seconds: f64, push: f64, boost: f64, blob: &Blob, mood: Mood) -> Shape {
        let progress = match mood {
            Mood::Thinking => ((seconds - blob.since) / THINKING).fract(),
            _ => 0.0,
        };
        Shape {
            // The library's clock: milliseconds times 3e-5, times each axis's speed.
            t: TIME.map(|speed| seconds * 0.03 * speed),
            push,
            boost,
            detail: if push > 0.2 {
                ((push - 0.2) * 1.5).min(1.0)
            } else {
                0.0
            },
            listening: blob.listening,
            thinking: blob.thinking,
            progress,
        }
    }

    /// The radius the vertex at `dir` goes to: the library's `displaceVertices`, term for term.
    fn radius(&self, dir: [f64; 3]) -> f64 {
        let [dx, dy, dz] = dir;
        let [tx, ty, tz] = self.t;
        let [fx, fy, fz] = SPIKES.map(|f| f.max(0.025));
        let noise = |scale: f64, time: f64| {
            field(
                dx * fx * scale + tx * time,
                dy * fy * scale + ty * time,
                dz * fz * scale + tz * time,
            )
        };
        let depth = dx.abs() * AMPLITUDE[0] + dy.abs() * AMPLITUDE[1] + dz.abs() * AMPLITUDE[2];
        let idle = noise(0.5, 1.0) * 0.6 + noise(0.3, 0.7) * 0.4;
        let (spike, detail) = match self.push > 0.0 {
            true => (
                noise(self.boost, 1.3),
                noise(self.boost * 2.0, 1.8) * self.detail,
            ),
            false => (0.0, 0.0),
        };
        let (idle_amp, audio_amp) = (0.14 * depth, self.push * 0.25 * depth);
        let speaking = idle_amp * idle + audio_amp * spike + self.push * 0.08 * depth * detail;
        let listening = -idle_amp * idle * 0.7 + audio_amp * 0.4 * spike;
        let mut moved = speaking * (1.0 - self.listening) + listening * self.listening;
        if self.thinking > 0.01 {
            let p = self.progress;
            let pi = std::f64::consts::PI;
            let phase = [
                (p * pi * 2.0).sin() * 1.5,
                (p * pi * 2.5).cos() * 1.5,
                (p * pi * 3.0).sin() * 1.5,
            ];
            let one = field(
                dx * 2.0 + tx * 3.5 + phase[0],
                dy * 2.0 + ty * 3.5 + phase[1],
                dz * 2.0 + tz * 3.5 + phase[2],
            );
            let two = field(
                dx + tx * 2.5 - p * 3.0,
                dy + ty * 2.5 + p * 2.5,
                dz + tz * 2.5 - p * 3.5,
            );
            let three = field(
                dx * 0.5 + tx * 1.5,
                dy * 0.5 + ty * 1.5,
                dz * 0.5 + tz * 1.5,
            );
            let pulse = (p * pi * 5.0).sin() * 0.3 + 0.7;
            let swirl = (one * 0.4 + two * 0.35 + three * 0.25) * pulse;
            let thinking = swirl * 0.35 * (1.0 - p * p) * depth;
            moved = moved * (1.0 - self.thinking) + thinking * self.thinking;
        }
        (1.0 + moved).clamp(0.55, 1.45)
    }
}

/// A vertex's colour lit as the library's skins are: from the camera, with a shine and a rim.
fn shade([r, g, b]: [u8; 3], nz: f64) -> [f64; 4] {
    let facing = nz.max(0.0);
    let lambert = 0.42 + 0.58 * facing;
    let spec = facing.powf(10.0 + SHININESS * 0.06) * (SHININESS / 420.0);
    let edge = (1.0 - facing) * (1.0 - facing);
    let glow = (LIGHT / 2.5).clamp(0.0, 3.0) * (0.4 + edge * 0.6);
    let rim = edge * 0.16 + glow;
    let lit = |c: u8| (f64::from(c) * (lambert + rim) + 255.0 * spec).min(255.0);
    [
        lit(r),
        lit(g),
        lit(b),
        OPACITY * (0.62 + 0.38 * facing) * 255.0,
    ]
}

/// A line from `a` to `b`, a pixel wide and a little brighter than its ends, behind nothing
/// nearer.
fn line(pixels: &mut [u8], depth: &mut [f64], (w, h): (usize, usize), a: Placed, b: Placed) {
    let (mut x, mut y) = (a.x.round() as i64, a.y.round() as i64);
    let (x1, y1) = (b.x.round() as i64, b.y.round() as i64);
    let (dx, dy) = ((x1 - x).abs(), (y1 - y).abs());
    let (sx, sy) = (if x < x1 { 1 } else { -1 }, if y < y1 { 1 } else { -1 });
    let steps = dx.max(dy).max(1) as f64;
    let mut err = dx - dy;
    for n in 0.. {
        if (0..w as i64).contains(&x) && (0..h as i64).contains(&y) {
            let at = y as usize * w + x as usize;
            let t = f64::from(n) / steps;
            let z = a.z + (b.z - a.z) * t;
            if z > depth[at] {
                depth[at] = z;
                for (c, (from, to)) in a.rgba.iter().zip(b.rgba).enumerate() {
                    let bright = if c < 3 { 40.0 } else { 0.0 };
                    pixels[at * 4 + c] = (from + (to - from) * t + bright).min(255.0) as u8;
                }
            }
        }
        if (x, y) == (x1, y1) {
            break;
        }
        let e2 = 2 * err;
        if e2 > -dy {
            err -= dy;
            x += sx;
        }
        if e2 < dx {
            err += dx;
            y += sy;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const COLORS: [[u8; 3]; 3] = [[1, 255, 195], [5, 217, 232], [250, 77, 177]];

    fn frames(mood: Mood, level: f32) -> (Blob, RgbaImage) {
        let mut blob = Blob::default();
        let mut image = RgbaImage::default();
        for frame in 0..30 {
            image = blob.frame(f64::from(frame) / 15.0, mood, level, COLORS, (120, 100));
        }
        (blob, image)
    }

    /// How far the surface is from a sphere, on average.
    fn moved(blob: &Blob) -> f64 {
        blob.radii
            .iter()
            .map(|radius| (radius - 1.0).abs())
            .sum::<f64>()
            / blob.radii.len() as f64
    }

    #[test]
    fn it_draws_the_same_from_the_same_and_a_louder_voice_moves_it_more() {
        let (quiet, first) = frames(Mood::Speaking, 0.0);
        assert_eq!(first, frames(Mood::Speaking, 0.0).1);
        let drawn = first.pixels().filter(|pixel| pixel[3] > 0).count();
        assert!(drawn > 500, "{drawn} pixels of wire");
        assert_eq!(first.get_pixel(0, 0)[3], 0, "clear around it");
        let (loud, _) = frames(Mood::Speaking, 0.9);
        assert!(
            moved(&loud) > moved(&quiet) * 1.3,
            "{} {}",
            moved(&loud),
            moved(&quiet)
        );
        let (thinking, _) = frames(Mood::Thinking, 0.0);
        assert!(thinking.thinking > 0.5 && moved(&thinking) != moved(&quiet));
        assert!(
            thinking
                .radii
                .iter()
                .all(|radius| (0.55..=1.45).contains(radius))
        );
    }
}
