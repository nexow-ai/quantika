//! Kwami's face: the kwami library's blob (`src/avatar/renderers/blob-xyz`), drawn on the CPU.
//! The sphere and how each mood moves it (`displacement.ts`, term for term, with simplex noise),
//! its "radial" skin (`skins/poles/fragment.glsl`), and the camera, shape, colours and voice
//! response the kwami app starts with (kwami-app's `stores/avatar.blob-xyz.ts`).

use image::RgbaImage;

/// The sphere's segments around and rings down: the library's 180, fewer for the CPU. Its
/// triangles are still only a few pixels across.
const SEGMENTS: usize = 96;

// The kwami app's blob.
const SPIKES: [f32; 3] = [3.1, 3.6, 2.8];
const AMPLITUDE: [f32; 3] = [0.95, 1.0, 0.88];
const TIME: [f32; 3] = [1.0, 1.0, 1.0];
/// Radians a 60 Hz frame.
const ROTATION: [f32; 3] = [0.002, 0.003, 0.001];
const BREATHING: f32 = 0.035;
const SHININESS: i32 = 50;
const LIGHT: [f32; 3] = [1000.0, 2500.0, 200.0];
/// Its pink, green and violet: #ff0066, #00ff66 and #6600ff.
const COLORS: [[f32; 3]; 3] = [[1.0, 0.0, 0.4], [0.0, 1.0, 0.4], [0.4, 0.0, 1.0]];
/// The camera: 100° of view, 6 from a blob 3.2 across, so this many of its radii away.
const DISTANCE: f32 = 6.0 / 3.2;
const FOV: f32 = 100.0;
/// Nearer than the app's camera, for the blob to fill its picture: the app leaves room around it.
const ZOOM: f32 = 1.25;

// How it answers a voice: the library's spike density and response speed.
const SPIKE_DENSITY: f32 = 1.5;
const RESPONSE: f32 = 0.65;
/// From a loudness (RMS × 4, see `voice.rs`) to how hard it pushes the surface. Speech's bands
/// make the library's push about 0.8 at its loudest; the loudness reads about that then.
const PUSH: f32 = 1.0;
/// The loudness below which the surface doesn't follow it: the library's sensitivity × 0.75.
const QUIET: f32 = 0.075 * 0.75;
/// How far a mood blends in each 60 Hz frame.
const TRANSITION: f32 = 0.05;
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
    /// The sphere's unit directions, ring by ring from the top, `SEGMENTS` a ring.
    directions: Vec<[f32; 3]>,
    /// Each vertex's radius, eased.
    radii: Vec<f32>,
    noise: Noise,
    angles: [f32; 3],
    listening: f32,
    thinking: f32,
    /// When it began to think.
    since: f64,
    /// The seconds of the last frame.
    last: Option<f64>,
    /// Each pixel's colour and nearness, kept between frames to save allocating them.
    pixels: Vec<([u8; 3], f32)>,
    /// The pixels the last frame drew, to clear only those.
    drawn: Bounds,
}

impl Default for Blob {
    fn default() -> Blob {
        let directions: Vec<[f32; 3]> = (0..=SEGMENTS)
            .flat_map(|i| {
                let theta = i as f32 / SEGMENTS as f32 * std::f32::consts::PI;
                (0..SEGMENTS).map(move |j| {
                    let phi = j as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
                    // three's SphereGeometry: the poles up and down.
                    [
                        -phi.cos() * theta.sin(),
                        theta.cos(),
                        phi.sin() * theta.sin(),
                    ]
                })
            })
            .collect();
        // A permutation, shuffled as simplex-noise shuffles one, but the same every time.
        let mut table: Vec<u8> = (0..=255).collect();
        let mut seed: u32 = 0x9e37_79b9;
        for at in (1..256).rev() {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            table.swap(at, seed as usize % (at + 1));
        }
        Blob {
            radii: vec![1.0; directions.len()],
            directions,
            noise: Noise {
                perm: std::array::from_fn(|at| table[at & 255]),
                gradient: std::array::from_fn(|at| GRADIENTS[usize::from(table[at & 255] % 12)]),
            },
            angles: [0.0; 3],
            listening: 0.0,
            thinking: 0.0,
            since: 0.0,
            last: None,
            pixels: Vec::new(),
            drawn: Bounds::default(),
        }
    }
}

/// simplex-noise's permutation, and the gradient of each of its entries.
struct Noise {
    perm: [u8; 512],
    gradient: [[f32; 3]; 512],
}

/// simplex-noise's twelve gradients.
const GRADIENTS: [[f32; 3]; 12] = [
    [1.0, 1.0, 0.0],
    [-1.0, 1.0, 0.0],
    [1.0, -1.0, 0.0],
    [-1.0, -1.0, 0.0],
    [1.0, 0.0, 1.0],
    [-1.0, 0.0, 1.0],
    [1.0, 0.0, -1.0],
    [-1.0, 0.0, -1.0],
    [0.0, 1.0, 1.0],
    [0.0, -1.0, 1.0],
    [0.0, 1.0, -1.0],
    [0.0, -1.0, -1.0],
];

/// 3D simplex noise, -1 to 1: simplex-noise's `noise3D`, without branches, which a CPU guesses
/// wrong here half the time.
fn noise(noise: &Noise, x: f32, y: f32, z: f32) -> f32 {
    const F3: f32 = 1.0 / 3.0;
    const G3: f32 = 1.0 / 6.0;
    // As floor() but quicker: that's a call where the CPU has no instruction for it.
    let floor = |v: f32| {
        let whole = v as i32;
        (whole - i32::from(v < whole as f32)) as f32
    };
    let s = (x + y + z) * F3;
    let (i, j, k) = (floor(x + s), floor(y + s), floor(z + s));
    let t = (i + j + k) * G3;
    let (x0, y0, z0) = (x - (i - t), y - (j - t), z - (k - t));
    // The second and third corners of the cube's simplex it's in.
    let (xy, yz, xz) = (x0 >= y0, y0 >= z0, x0 >= z0);
    let second = [xy & xz, !xy & yz, !xz & !yz].map(usize::from);
    let third = [xy | xz, !xy | yz, !(xz & yz)].map(usize::from);
    let cell = |c: f32| (c as i32 & 255) as usize;
    let (ii, jj, kk) = (cell(i), cell(j), cell(k));
    let corner = |[ci, cj, ck]: [usize; 3], offset: f32| {
        let dx = x0 - ci as f32 + offset;
        let dy = y0 - cj as f32 + offset;
        let dz = z0 - ck as f32 + offset;
        let t = (0.6 - dx * dx - dy * dy - dz * dz).max(0.0);
        let inner = usize::from(noise.perm[jj + cj + usize::from(noise.perm[kk + ck])]);
        let [gx, gy, gz] = noise.gradient[ii + ci + inner];
        let t = t * t;
        t * t * (gx * dx + gy * dy + gz * dz)
    };
    let corners = corner([0; 3], 0.0) + corner(second, G3) + corner(third, 2.0 * G3);
    32.0 * (corners + corner([1; 3], 0.5))
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn unit(v: [f32; 3]) -> [f32; 3] {
    let length = dot(v, v).sqrt().max(1e-12);
    v.map(|c| c / length)
}

/// What turns a point by Euler angles in three's XYZ order: about z, then y, then x.
fn turning(angles: [f32; 3]) -> impl Fn([f32; 3]) -> [f32; 3] {
    let [(sx, cx), (sy, cy), (sz, cz)] = angles.map(f32::sin_cos);
    move |[x, y, z]| {
        let (x, y) = (x * cz - y * sz, x * sz + y * cz);
        let (x, z) = (x * cy + z * sy, -x * sy + z * cy);
        let (y, z) = (y * cx - z * sx, y * sx + z * cx);
        [x, y, z]
    }
}

/// The radial skin's colour where the surface is at `p`, unturned, with `normal` turned as it
/// faces the camera: its three colours around its z axis, and a shine.
fn shade(p: [f32; 3], normal: [f32; 3]) -> [f32; 3] {
    let normal = unit(normal);
    let light = unit(sub(LIGHT, p));
    let view = unit(p.map(|c| -c));
    let bounce = sub(normal.map(|c| c * 2.0 * dot(normal, light)), light);
    let spec = dot(view, bounce).max(0.0).powi(SHININESS) * (SHININESS as f32 / 200.0);
    // cos(angle - k × 120°) for the angle of (x, y); the three weights always sum to 1.5.
    let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
    let (c, s) = match r > 1e-6 {
        true => (p[0] / r, p[1] / r),
        false => (1.0, 0.0),
    };
    let h = 3f32.sqrt() / 2.0;
    let weights = [c, -0.5 * c + h * s, -0.5 * c - h * s].map(|w| (0.5 + 0.5 * w) / 1.5);
    std::array::from_fn(|channel| {
        let color: f32 = (0..3).map(|k| COLORS[k][channel] * weights[k]).sum();
        (color + spec).clamp(0.0, 1.0) * 255.0
    })
}

/// A vertex on screen, in pixels, with how near it is and its colour. Shaded at the vertices:
/// a triangle here is a few pixels across.
#[derive(Clone, Copy)]
struct Placed {
    x: f32,
    y: f32,
    z: f32,
    rgb: [f32; 3],
}

impl Blob {
    /// Draws the blob at `seconds`, `width` by `height` pixels, transparent around it, doing
    /// `mood` with `level` as the voice's loudness, 0 to 1.
    pub fn frame(
        &mut self,
        seconds: f64,
        mood: Mood,
        level: f32,
        (width, height): (u32, u32),
    ) -> RgbaImage {
        let first = self.last.is_none();
        // How many 60 Hz frames this one stands for, at most 3, as the library counts.
        let frames =
            (self.last).map_or(1.0, |last| ((seconds - last) * 60.0).clamp(0.0, 3.0) as f32);
        self.last = Some(seconds);
        let loud = matches!(mood, Mood::Listening | Mood::Speaking) && level > QUIET;
        let push = if loud { (level * PUSH).min(3.0) } else { 0.0 };
        let step = TRANSITION * frames;
        let toward = |blend: f32, on: bool| match on {
            true => (blend + step).min(1.0),
            false => (blend - step).max(0.0),
        };
        self.listening = toward(self.listening, mood == Mood::Listening);
        if mood == Mood::Thinking && self.thinking == 0.0 {
            self.since = seconds;
        }
        self.thinking = toward(self.thinking, mood == Mood::Thinking);
        // It keeps turning while it talks, slower.
        let spin = if loud { 0.4 } else { 1.0 };
        for (angle, speed) in self.angles.iter_mut().zip(ROTATION) {
            *angle += speed * frames * spin;
        }
        let smoothing: f32 = if loud { 0.3 + RESPONSE * 0.4 } else { 0.25 };
        // The first frame takes its shape at once.
        let follow = match first {
            true => 1.0,
            false => 1.0 - (1.0 - smoothing).powf(frames),
        };
        let shape = Shape::new(seconds, push, self, mood);
        for (radius, &dir) in self.radii.iter_mut().zip(&self.directions) {
            *radius += (shape.radius(&self.noise, dir) - *radius) * follow;
        }
        // The library's clock is milliseconds × 3e-5, so its sin(perf × 60) is this.
        let breath = match loud {
            true => 1.0,
            false => 1.0 + BREATHING * 0.15 * (seconds as f32 * 1.8).sin(),
        };
        self.draw(breath, width, height)
    }

    fn draw(&mut self, breath: f32, width: u32, height: u32) -> RgbaImage {
        let (w, h) = (width as usize, height as usize);
        if w == 0 || h == 0 {
            return RgbaImage::new(width, height);
        }
        let ring = SEGMENTS;
        let at = |i: usize, j: usize| i * ring + j % ring;
        let points: Vec<[f32; 3]> = (self.radii.iter().zip(&self.directions))
            .map(|(&radius, dir)| dir.map(|d| d * radius))
            .collect();
        // The camera's: how many pixels a radius at the centre is across.
        let focal = ZOOM * w.min(h) as f32 / 2.0 / (FOV.to_radians() / 2.0).tan();
        let turn = turning(self.angles);
        let placed: Vec<Placed> = (0..=ring)
            .flat_map(|i| (0..ring).map(move |j| (i, j)))
            .map(|(i, j)| {
                let p = points[at(i, j)];
                // Smooth normals, across the neighbours; the poles' point straight out.
                let normal = match i {
                    0 | SEGMENTS => p,
                    _ => {
                        let down = sub(points[at(i + 1, j)], points[at(i - 1, j)]);
                        let around = sub(points[at(i, j + 1)], points[at(i, j + ring - 1)]);
                        let n = cross(down, around);
                        if dot(n, p) < 0.0 { n.map(|c| -c) } else { n }
                    }
                };
                let world = turn(p.map(|c| c * breath));
                let s = focal / (DISTANCE - world[2]);
                Placed {
                    x: w as f32 / 2.0 + world[0] * s,
                    y: h as f32 / 2.0 - world[1] * s,
                    z: world[2],
                    rgb: shade(p, turn(normal)),
                }
            })
            .collect();
        // Only what the last frame drew needs clearing, unless the size changed.
        let empty = ([0; 3], f32::NEG_INFINITY);
        match self.pixels.len() == w * h {
            true => {
                if let (Some(rows), Some((from, to))) = (self.drawn.rows, self.drawn.columns) {
                    for y in rows.0..=rows.1 {
                        self.pixels[y * w + from..=y * w + to].fill(empty);
                    }
                }
            }
            false => {
                self.pixels.clear();
                self.pixels.resize(w * h, empty);
            }
        }
        let mut drawn = Bounds::default();
        for i in 0..ring {
            for j in 0..ring {
                let [a, b, c, d] = [at(i, j), at(i, j + 1), at(i + 1, j), at(i + 1, j + 1)];
                for corners in [[a, c, b], [b, c, d]] {
                    let [pa, pb, pc] = corners.map(|v| placed[v]);
                    fill(&mut self.pixels, (w, h), [pa, pb, pc], &mut drawn);
                }
            }
        }
        self.drawn = drawn;
        // Its edge softened: each pixel there as clear as how few of those around it are drawn.
        let mut image = RgbaImage::new(width, height);
        let (Some(rows), Some(columns)) = (drawn.rows, drawn.columns) else {
            return image;
        };
        let drawn_at = |x: usize, y: usize| self.pixels[y * w + x].1 > f32::NEG_INFINITY;
        for y in rows.0..=rows.1 {
            for x in columns.0..=columns.1 {
                let (rgb, near) = self.pixels[y * w + x];
                if near == f32::NEG_INFINITY {
                    continue;
                }
                let inside = x > 0 && y > 0 && x + 1 < w && y + 1 < h;
                let alpha = match inside
                    && [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
                        .iter()
                        .all(|&(x, y)| drawn_at(x, y))
                {
                    true => 255,
                    false => {
                        let around = (y.saturating_sub(1)..=(y + 1).min(h - 1))
                            .flat_map(|y| {
                                (x.saturating_sub(1)..=(x + 1).min(w - 1)).map(move |x| (x, y))
                            })
                            .filter(|&(x, y)| drawn_at(x, y))
                            .count();
                        (around * 255 / 9) as u8
                    }
                };
                image.put_pixel(
                    x as u32,
                    y as u32,
                    image::Rgba([rgb[0], rgb[1], rgb[2], alpha]),
                );
            }
        }
        image
    }
}

/// The pixels drawn: the rows and columns from the first to the last, none at first.
#[derive(Clone, Copy, Default)]
struct Bounds {
    rows: Option<(usize, usize)>,
    columns: Option<(usize, usize)>,
}

impl Bounds {
    fn add(&mut self, row: usize, (from, to): (usize, usize)) {
        let widen = |was: Option<(usize, usize)>, (a, b): (usize, usize)| {
            Some(was.map_or((a, b), |(low, high)| (low.min(a), high.max(b))))
        };
        self.rows = widen(self.rows, (row, row));
        self.columns = widen(self.columns, (from, to));
    }
}

/// `a`, `b` and `c` mixed by `u`, `v` and `t`.
fn mix(a: [f32; 3], b: [f32; 3], c: [f32; 3], (u, v, t): (f32, f32, f32)) -> [f32; 3] {
    [
        a[0] * u + b[0] * v + c[0] * t,
        a[1] * u + b[1] * v + c[1] * t,
        a[2] * u + b[2] * v + c[2] * t,
    ]
}

/// Shades the pixels of a triangle that faces the camera, behind nothing nearer, row by row and
/// only across it, noting where in `drawn`.
fn fill(
    pixels: &mut [([u8; 3], f32)],
    (w, h): (usize, usize),
    [a, b, c]: [Placed; 3],
    drawn: &mut Bounds,
) {
    let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
    // Facing away, or edge on.
    if area > -1e-6 {
        return;
    }
    // Each corner's share at a point is c + across × x + down × y: zero on the far edge, one at
    // the corner.
    let share = |p: Placed, q: Placed| {
        let (across, down) = ((p.y - q.y) / area, (q.x - p.x) / area);
        (across, down, -(across * p.x + down * p.y), 1.0 / across)
    };
    let shares = [share(b, c), share(c, a), share(a, b)];
    let top = a.y.min(b.y).min(c.y).floor().max(0.0) as usize;
    let bottom = (a.y.max(b.y).max(c.y).ceil().max(0.0) as usize).min(h - 1);
    for y in top..=bottom {
        let py = y as f32 + 0.5;
        // Where every share is at least nothing, a hair wider so neighbours leave no gap.
        let (mut low, mut high) = (0.0f32, w as f32);
        for &(across, down, at, inverse) in &shares {
            let rest = at + down * py;
            if across > 0.0 {
                low = low.max(-rest * inverse - 1e-3);
            } else if across < 0.0 {
                high = high.min(-rest * inverse + 1e-3);
            } else if rest < 0.0 {
                high = -1.0;
            }
        }
        if low > high {
            continue;
        }
        let from = (low - 0.5).ceil().max(0.0) as usize;
        let to = ((high - 0.5).floor().max(-1.0) as isize).min(w as isize - 1);
        if to < from as isize {
            continue;
        }
        let to = to as usize;
        drawn.add(y, (from, to));
        let row = &mut pixels[y * w..(y + 1) * w];
        for (x, pixel) in row.iter_mut().enumerate().take(to + 1).skip(from) {
            let px = x as f32 + 0.5;
            let [u, v, t] = shares.map(|(across, down, at, _)| at + across * px + down * py);
            let near = a.z * u + b.z * v + c.z * t;
            if near > pixel.1 {
                let rgb = mix(a.rgb, b.rgb, c.rgb, (u, v, t));
                *pixel = (rgb.map(|c| c as u8), near);
            }
        }
    }
}

/// What a frame's surface does, the same for every vertex.
struct Shape {
    t: [f32; 3],
    push: f32,
    boost: f32,
    detail: f32,
    listening: f32,
    thinking: f32,
    progress: f32,
}

impl Shape {
    fn new(seconds: f64, push: f32, blob: &Blob, mood: Mood) -> Shape {
        let progress = match mood {
            Mood::Thinking => ((seconds - blob.since) / THINKING).fract() as f32,
            _ => 0.0,
        };
        Shape {
            // The library's clock: milliseconds × 3e-5, times each axis's speed.
            t: TIME.map(|speed| seconds as f32 * 0.03 * speed),
            push,
            boost: 1.0 + push * SPIKE_DENSITY,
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
    fn radius(&self, perm: &Noise, [dx, dy, dz]: [f32; 3]) -> f32 {
        let [tx, ty, tz] = self.t;
        let [fx, fy, fz] = SPIKES.map(|f| f.max(0.025));
        let at = |scale: f32, time: f32| {
            let (x, y, z) = (dx * fx * scale, dy * fy * scale, dz * fz * scale);
            noise(perm, x + tx * time, y + ty * time, z + tz * time)
        };
        let depth = dx.abs() * AMPLITUDE[0] + dy.abs() * AMPLITUDE[1] + dz.abs() * AMPLITUDE[2];
        let idle = at(0.5, 1.0) * 0.6 + at(0.3, 0.7) * 0.4;
        let spike = match self.push > 0.0 {
            true => at(self.boost, 1.3),
            false => 0.0,
        };
        let detail = match self.detail > 0.0 {
            true => at(self.boost * 2.0, 1.8) * self.detail,
            false => 0.0,
        };
        let (idle_amp, audio_amp) = (0.14 * depth, self.push * 0.25 * depth);
        let speaking = idle_amp * idle + audio_amp * spike + self.push * 0.08 * depth * detail;
        let listening = -idle_amp * idle * 0.7 + audio_amp * 0.4 * spike;
        let mut moved = speaking * (1.0 - self.listening) + listening * self.listening;
        if self.thinking > 0.01 {
            let p = self.progress;
            let pi = std::f32::consts::PI;
            let phase = [
                (p * pi * 2.0).sin() * 1.5,
                (p * pi * 2.5).cos() * 1.5,
                (p * pi * 3.0).sin() * 1.5,
            ];
            let one = noise(
                perm,
                dx * 2.0 + tx * 3.5 + phase[0],
                dy * 2.0 + ty * 3.5 + phase[1],
                dz * 2.0 + tz * 3.5 + phase[2],
            );
            let two = noise(
                perm,
                dx + tx * 2.5 - p * 3.0,
                dy + ty * 2.5 + p * 2.5,
                dz + tz * 2.5 - p * 3.5,
            );
            let three = noise(
                perm,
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

#[cfg(test)]
mod tests {
    use super::*;

    fn frames(mood: Mood, level: f32) -> (Blob, RgbaImage) {
        let mut blob = Blob::default();
        let mut image = RgbaImage::default();
        for frame in 0..30 {
            image = blob.frame(f64::from(frame) / 15.0, mood, level, (120, 100));
        }
        (blob, image)
    }

    /// How far the surface is from a sphere, on average.
    fn moved(blob: &Blob) -> f32 {
        let total: f32 = blob.radii.iter().map(|radius| (radius - 1.0).abs()).sum();
        total / blob.radii.len() as f32
    }

    #[test]
    fn simplex_noise_stays_within_one_and_varies() {
        let blob = Blob::default();
        let values: Vec<f32> = (0..4000)
            .map(|n| n as f32 * 0.037)
            .map(|t| noise(&blob.noise, t, t * 0.7 + 1.3, -t * 1.1))
            .collect();
        let (low, high) = (values.iter()).fold((0f32, 0f32), |(l, h), &v| (l.min(v), h.max(v)));
        assert!(
            low >= -1.0 && high <= 1.0 && low < -0.5 && high > 0.5,
            "{low} {high}"
        );
    }

    #[test]
    fn it_draws_the_same_from_the_same_and_a_louder_voice_moves_it_more() {
        let (quiet, first) = frames(Mood::Speaking, 0.0);
        assert_eq!(first, frames(Mood::Speaking, 0.0).1);
        let solid = first.pixels().filter(|pixel| pixel[3] == 255).count();
        assert!(solid > 2000, "a solid body, {solid} pixels");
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

    #[test]
    fn it_stays_inside_its_picture() {
        let mut blob = Blob::default();
        for frame in 0..240 {
            let (mood, level) = match frame / 60 {
                0 => (Mood::Idle, 0.0),
                1 => (Mood::Thinking, 0.0),
                2 => (Mood::Listening, 0.5),
                _ => (Mood::Speaking, 0.6),
            };
            let image = blob.frame(f64::from(frame) / 4.0, mood, level, (80, 60));
            let edge = (0..80)
                .flat_map(|x| [(x, 0), (x, 59)])
                .chain((0..60).flat_map(|y| [(0, y), (79, y)]));
            let touching: Vec<_> = edge
                .filter(|&(x, y)| image.get_pixel(x, y)[3] > 0)
                .collect();
            assert!(touching.is_empty(), "{mood:?} at {frame}: {touching:?}");
        }
    }

    #[test]
    fn facing_the_camera_its_pink_green_and_violet_meet_in_the_middle() {
        let (_, image) = frames(Mood::Idle, 0.0);
        let dominant = |x: u32, y: u32| {
            let [r, g, b, _] = image.get_pixel(x, y).0;
            [r, g, b]
                .iter()
                .enumerate()
                .max_by_key(|(_, c)| **c)
                .map(|(at, _)| at)
        };
        // Right of the middle pink, up and left green, down and left violet.
        assert_eq!(dominant(80, 50), Some(0));
        assert_eq!(dominant(50, 35), Some(1));
        assert_eq!(dominant(50, 65), Some(2));
    }
}
