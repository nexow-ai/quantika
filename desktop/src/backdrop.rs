//! What the window draws behind the cells: its theme's gradient and glows, a wallpaper under them,
//! flat panels behind quantika-cli's panes, and glass behind its popups.

use std::sync::{Arc, Mutex};
use std::thread;

use image::RgbImage;
use winit::event_loop::EventLoopProxy;

use crate::Event;
use crate::tab::{Boxes, Look};

/// The wallpaper of our own, by the name quantika-cli's `theme::BUILT_IN` gives it.
const BUILT_IN: &str = "Quantika Glow Dark";
const GLOW_DARK: &[u8] = include_bytes!("../../assets/wallpapers/quantika-glow-dark-4k.png");
/// How much of its opacity the theme covers a wallpaper with: less than the desktop, so it shows.
const TINT: f32 = 0.55;
/// How many wallpapers stay read, for going back to one to be quick. Each is large.
const KEPT: usize = 3;

/// A wallpaper being read, or read: `None` if it couldn't be.
enum Reading {
    Now,
    Done(Option<Arc<RgbImage>>),
}

/// The wallpapers read lately, by name, the last last, for every window.
static READ: Mutex<Vec<(String, Reading)>> = Mutex::new(Vec::new());

/// A wallpaper's name, and its pixels scaled to a window's size.
type Scaled = (String, (u32, u32), Vec<[u8; 3]>);

/// The wallpaper a window shows.
#[derive(Default)]
pub struct Wallpaper {
    shown: Option<Scaled>,
}

impl Wallpaper {
    /// Wallpaper `name` covering `size`, cropped around its middle, with its name. One not read yet
    /// is read on a thread, which tells `wake` when it's done: the one before stays until then.
    /// `None` for none, or one that can't be read.
    pub fn get(
        &mut self,
        name: &str,
        size: (u32, u32),
        wake: &EventLoopProxy<Event>,
    ) -> Option<(&str, &[[u8; 3]])> {
        let shown = |wallpaper: &Wallpaper, wanted: &str| {
            (wallpaper.shown.as_ref()).is_some_and(|(name, at, _)| name == wanted && *at == size)
        };
        if name.is_empty() {
            self.shown = None;
        } else if !shown(self, name) {
            match read_or_start(name, wake) {
                Some(Some(picture)) => {
                    self.shown = Some((name.to_owned(), size, cover(&picture, size)));
                }
                Some(None) => self.shown = None,
                // Reading: the one before, if it still fits.
                None => {
                    let before = self.shown.as_ref().map(|(name, ..)| name.clone());
                    if before.is_some_and(|before| !shown(self, &before)) {
                        self.shown = None;
                    }
                }
            }
        }
        (self.shown.as_ref()).map(|(name, _, pixels)| (name.as_str(), &pixels[..]))
    }
}

/// Wallpaper `name` if it's been read, or else `None`, having it read.
fn read_or_start(name: &str, wake: &EventLoopProxy<Event>) -> Option<Option<Arc<RgbImage>>> {
    let mut read = READ.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    match read.iter().find(|(read, _)| read == name) {
        Some((_, Reading::Done(picture))) => return Some(picture.clone()),
        Some((_, Reading::Now)) => return None,
        None => {}
    }
    read.push((name.to_owned(), Reading::Now));
    let (name, wake) = (name.to_owned(), wake.clone());
    thread::spawn(move || {
        let picture = self::read(&name).map(Arc::new);
        let mut read = READ.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        read.retain(|(read, _)| *read != name);
        read.push((name, Reading::Done(picture)));
        while read
            .iter()
            .filter(|(_, reading)| matches!(reading, Reading::Done(_)))
            .count()
            > KEPT
        {
            let oldest = read
                .iter()
                .position(|(_, reading)| matches!(reading, Reading::Done(_)));
            oldest.map(|at| read.remove(at));
        }
        drop(read);
        let _ = wake.send_event(Event::Wallpaper);
    });
    None
}

/// Wallpaper `name`: a PNG's path, or ours.
fn read(name: &str) -> Option<RgbImage> {
    let image = match name {
        "" => return None,
        BUILT_IN => image::load_from_memory_with_format(GLOW_DARK, image::ImageFormat::Png),
        path => image::open(path),
    };
    match image {
        Ok(image) => Some(image.into_rgb8()),
        Err(err) => {
            eprintln!("quantika: couldn't read the wallpaper {name}: {err}");
            None
        }
    }
}

/// `picture` scaled to cover `size`, around its middle: halved while it's over twice as large,
/// then read between its pixels.
fn cover(picture: &RgbImage, (width, height): (u32, u32)) -> Vec<[u8; 3]> {
    let mut halved = None;
    let fits = |picture: &RgbImage| {
        (width as f32 / picture.width() as f32).max(height as f32 / picture.height() as f32)
    };
    while fits(halved.as_ref().unwrap_or(picture)) < 0.5 {
        halved = Some(halve(halved.as_ref().unwrap_or(picture)));
    }
    let picture = halved.as_ref().unwrap_or(picture);
    let scale = fits(picture);
    let (w, h) = (picture.width() as usize, picture.height() as usize);
    // Where each column and row of the window is in the picture: the pixel before, and how far on.
    let places = |count: u32, across: usize| -> Vec<(usize, usize, f32)> {
        let offset = (across as f32 - count as f32 / scale) / 2.0;
        (0..count)
            .map(|at| {
                let place =
                    ((at as f32 + 0.5) / scale + offset - 0.5).clamp(0.0, (across - 1) as f32);
                let before = place as usize;
                (before, (before + 1).min(across - 1), place - before as f32)
            })
            .collect()
    };
    let (columns, rows) = (places(width, w), places(height, h));
    let source = picture.as_raw();
    let pixel = |x: usize, y: usize| float([0, 1, 2].map(|c| source[(y * w + x) * 3 + c]));
    let mut pixels = vec![[0; 3]; width as usize * height as usize];
    by_rows(&mut pixels, width as usize, |y, row| {
        let (above, below, down) = rows[y];
        for (out, &(left, right, across)) in row.iter_mut().zip(&columns) {
            let top = lerp(pixel(left, above), pixel(right, above), across);
            let bottom = lerp(pixel(left, below), pixel(right, below), across);
            *out = byte(lerp(top, bottom, down));
        }
    });
    pixels
}

/// `picture` at half its size, each pixel the mean of four.
fn halve(picture: &RgbImage) -> RgbImage {
    let (w, h) = ((picture.width() / 2).max(1), (picture.height() / 2).max(1));
    RgbImage::from_fn(w, h, |x, y| {
        let at = |dx: u32, dy: u32| {
            let (x, y) = (
                (2 * x + dx).min(picture.width() - 1),
                (2 * y + dy).min(picture.height() - 1),
            );
            float(picture.get_pixel(x, y).0)
        };
        let sum = [at(0, 0), at(1, 0), at(0, 1), at(1, 1)]
            .into_iter()
            .fold([0.0; 3], |sum, pixel| {
                std::array::from_fn(|c| sum[c] + pixel[c])
            });
        image::Rgb(byte(sum.map(|channel| channel / 4.0)))
    })
}

/// Runs `each` on each row of `pixels`, `width` wide, with its index: the rows are split between
/// the machine's cores.
pub fn by_rows<T: Send>(pixels: &mut [T], width: usize, each: impl Fn(usize, &mut [T]) + Sync) {
    let width = width.max(1);
    let threads = thread::available_parallelism().map_or(1, |count| count.get());
    let per = (pixels.len() / width).div_ceil(threads).max(1);
    thread::scope(|scope| {
        for (chunk, rows) in pixels.chunks_mut(per * width).enumerate() {
            let each = &each;
            scope.spawn(move || {
                for (at, row) in rows.chunks_mut(width).enumerate() {
                    each(chunk * per + at, row);
                }
            });
        }
    });
}

type Color = [f32; 3];

fn lerp<const N: usize>(a: [f32; N], b: [f32; N], part: f32) -> [f32; N] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * part)
}

fn float<const N: usize>(color: [u8; N]) -> [f32; N] {
    color.map(f32::from)
}

/// Rounded, and kept from 0 to 255 by the cast.
fn byte<const N: usize>(color: [f32; N]) -> [u8; N] {
    color.map(|channel| (channel + 0.5) as u8)
}

/// `look`'s gradient and glows over `size` pixels, at `opacity` over the desktop, or over
/// `wallpaper`'s pixels, which leaves the window opaque. Its colors are multiplied by their
/// opacity, as the canvas has them.
pub fn base(
    (width, height): (usize, usize),
    look: &Look,
    opacity: f32,
    wallpaper: Option<&[[u8; 3]]>,
) -> Vec<[u8; 4]> {
    let mut pixels = vec![[0; 4]; width * height];
    // Each glow's middle and reach, in pixels.
    let glows: Vec<(Color, f32, f32, f32)> = (look.glows.iter())
        .map(|glow| {
            let (x, y) = (glow.at.0 * width as f32, glow.at.1 * height as f32);
            (float(glow.color), x, y, glow.reach * height as f32)
        })
        .collect();
    let cover = if wallpaper.is_some() {
        opacity * TINT
    } else {
        opacity
    };
    by_rows(&mut pixels, width, |y, row| {
        let shade = match look.gradient {
            None => float(look.background),
            Some([top, middle, bottom]) => {
                let at = 2.0 * y as f32 / height.max(2) as f32;
                match at < 1.0 {
                    true => lerp(float(top), float(middle), at),
                    false => lerp(float(middle), float(bottom), at - 1.0),
                }
            }
        };
        for (x, pixel) in row.iter_mut().enumerate() {
            let mut color = shade;
            for &(glow, gx, gy, reach) in &glows {
                let (dx, dy) = (x as f32 - gx, y as f32 - gy);
                let far = (dx * dx + dy * dy) / (reach * reach);
                if far < 1.0 {
                    color = lerp(color, glow, (1.0 - far) * (1.0 - far));
                }
            }
            *pixel = match wallpaper {
                Some(picture) => {
                    let [r, g, b] = byte(lerp(float(picture[y * width + x]), color, cover));
                    [r, g, b, 255]
                }
                None => {
                    let [r, g, b] = byte(color.map(|channel| channel * opacity));
                    [r, g, b, byte([255.0 * opacity])[0]]
                }
            };
        }
    });
    pixels
}

/// How much of what's behind a pane its panel covers in a see-through window, and in a solid one,
/// and how much of a wallpaper is dimmed around them, for none of it to shine in the gaps.
const COVER: [f32; 2] = [0.78, 0.97];
const DIM: f32 = 0.5;
/// How far a panel's color is from the theme's background to its text, and its header's.
const BODY: f32 = 0.03;
const HEADER: f32 = 0.11;

/// Draws a flat panel over `pixels` (`base`'s, `width` wide) behind each of `panes`, a thin gap
/// between them: in `look`'s background, which covers more the higher the window's `opacity`, its
/// first row a lighter band, with a line in the accent over the first one, which has the keys.
/// Around them a `wallpaper` is dimmed. The cells are at `grid`: the first one's top left, and a
/// cell's size.
pub fn panes(
    pixels: &mut [[u8; 4]],
    width: usize,
    panes: &Boxes,
    look: &Look,
    opacity: f32,
    (grid, cell): ((u32, u32), (u32, u32)),
    wallpaper: bool,
) {
    let height = pixels.len() / width.max(1);
    let (background, text) = (float(look.background), float(look.foreground));
    let solid = |[r, g, b]: Color| [r, g, b, 255.0];
    if wallpaper && !panes.all.is_empty() {
        let dark = solid(background.map(|channel| channel / 2.0));
        by_rows(pixels, width, |_, row| {
            for pixel in row {
                *pixel = byte(lerp(float(*pixel), dark, DIM));
            }
        });
    }
    let [body, header] = [BODY, HEADER].map(|part| solid(lerp(background, text, part)));
    let accent = solid(float(panes.accent));
    let cover = COVER[0] + (COVER[1] - COVER[0]) * opacity;
    // Half the gap, and the line: they grow with the text.
    let gap = cell.0.div_ceil(5) as usize;
    let radius = 2.0 * gap as f32;
    for (at, &[column, row, across, down]) in panes.all.iter().enumerate() {
        let span = |from: u32, cell: u32, start: u16, cells: u16, most: usize| {
            let start = from as usize + cell as usize * usize::from(start);
            let end = (start + cell as usize * usize::from(cells)).min(most);
            start + gap..end.saturating_sub(gap)
        };
        let xs = span(grid.0, cell.0, column, across, width);
        let ys = span(grid.1, cell.1, row, down, height);
        if xs.len() < 2 * cell.0 as usize || ys.is_empty() {
            continue;
        }
        let tall = ys.len();
        by_rows(
            &mut pixels[ys.start * width..ys.end * width],
            width,
            |y, row| {
                let (color, cover) = match y {
                    _ if at == 0 && y < gap => (accent, 1.0),
                    _ if y + gap < cell.1 as usize => (header, cover),
                    _ => (body, cover),
                };
                // Its corners are round.
                let up = (radius - y.min(tall - 1 - y) as f32 - 0.5).max(0.0);
                let cut = (radius - (radius * radius - up * up).sqrt()).round() as usize;
                for pixel in &mut row[xs.start + cut..xs.end - cut] {
                    *pixel = byte(lerp(float(*pixel), color, cover));
                }
            },
        );
    }
}

/// Draws glass over `pixels` (`base`'s, `width` wide) behind each of `glass`'s popups: what's
/// behind it, blurred when `blur`, darkened to read on and frosted with `look`'s text color, with
/// a sheen at the top, and its edge glowing in `glass`'s accent. With no frost it's a card instead,
/// over a shadow. The cells are at `grid`: the first one's top left, and a cell's size.
pub fn glass(
    pixels: &mut [[u8; 4]],
    width: usize,
    glass: &Boxes,
    look: &Look,
    (grid, cell): ((u32, u32), (u32, u32)),
    blur: bool,
) {
    let height = pixels.len() / width.max(1);
    let (cw, ch) = (cell.0 as f32, cell.1 as f32);
    let (background, text) = (float(look.background), float(look.foreground));
    let glow = float(glass.accent);
    let card = look.frost == 0.0;
    let (face, line) = (lerp(background, text, 0.06), lerp(background, text, 0.2));
    for &[column, row, across, down] in &glass.all {
        if across < 2 || down < 2 {
            continue;
        }
        // Inside its border, whose lines go down the middle of their cells, round at the corners as
        // the window draws them.
        // A card has no such lines, and takes all of its cells.
        let edge = if card { 0.0 } else { 0.5 };
        let left = grid.0 as f32 + (f32::from(column) + edge) * cw;
        let right = grid.0 as f32 + (f32::from(column + across) - edge) * cw;
        let top = grid.1 as f32 + (f32::from(row) + edge) * ch;
        let bottom = grid.1 as f32 + (f32::from(row + down) - edge) * ch;
        let radius = cw / 2.0;
        let middle = ((left + right) / 2.0, (top + bottom) / 2.0);
        let half = ((right - left) / 2.0, (bottom - top) / 2.0);
        // How far a point is outside it: less than 0 inside.
        let outside = |x: f32, y: f32| {
            let qx = (x - middle.0).abs() - half.0 + radius;
            let qy = (y - middle.1).abs() - half.1 + radius;
            qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - radius
        };
        let (reach, rim) = (1.2 * ch, 0.5 * ch);
        let span = |from: f32, to: f32, most: usize| {
            (from - reach).floor().max(0.0) as usize..((to + reach).ceil() as usize).min(most)
        };
        let (xs, ys) = (span(left, right, width), span(top, bottom, height));
        if xs.is_empty() || ys.is_empty() {
            continue;
        }
        let behind =
            (blur && !card).then(|| Blurred::new(pixels, width, (&xs, &ys), cell.1 as usize));
        let rows = &mut pixels[ys.start * width..ys.end * width];
        by_rows(rows, width, |at, row| {
            let y = ys.start + at;
            for x in xs.clone() {
                let far = outside(x as f32 + 0.5, y as f32 + 0.5);
                if far >= reach {
                    continue;
                }
                let pixel = float(row[x]);
                if card {
                    let shade = 0.5 * (1.0 - far.max(0.0) / reach).powi(2);
                    let around = lerp(pixel, [0.0, 0.0, 0.0, 255.0], shade);
                    let [r, g, b] = if far > -1.0 { line } else { face };
                    let cover = (0.5 - far).clamp(0.0, 1.0);
                    row[x] = byte(lerp(around, [r, g, b, 255.0], cover));
                    continue;
                }
                if far >= 0.5 {
                    // The glow around it.
                    let part = 0.4 * (1.0 - far / reach).powi(2);
                    row[x] = byte(lerp(pixel, [glow[0], glow[1], glow[2], 255.0], part));
                    continue;
                }
                let under = match &behind {
                    Some(behind) => behind.at(x, y),
                    None => pixel,
                };
                let alpha = under[3] / 255.0;
                let mut color = match alpha > 0.004 {
                    true => [under[0], under[1], under[2]].map(|channel| channel / alpha),
                    false => background,
                };
                // Bright pictures are darkened more, for the text on it to read.
                let light = (0.2126 * color[0] + 0.7152 * color[1] + 0.0722 * color[2]) / 255.0;
                color = lerp(color, background, 0.45 + 0.4 * light);
                color = lerp(color, text, look.frost);
                let sheen = 1.0 - (y as f32 - top) / (0.5 * (bottom - top));
                color = lerp(color, [255.0; 3], 0.08 * sheen.clamp(0.0, 1.0));
                if far > -rim {
                    color = lerp(color, glow, 0.3 * (1.0 + far / rim).powi(2));
                }
                let alpha = alpha.max(0.9 - look.frost);
                let [r, g, b] = color.map(|channel| channel * alpha);
                let cover = (0.5 - far).clamp(0.0, 1.0);
                row[x] = byte(lerp(pixel, [r, g, b, 255.0 * alpha], cover));
            }
        });
    }
}

/// How much smaller glass blurs what's behind it: as much softer, and quicker by its square.
const SHRINK: usize = 4;

/// A rectangle of the window's pixels, blurred about as a gaussian is, smaller by `SHRINK`.
struct Blurred {
    /// Where its first pixel is in the window, and how many it has across and down.
    from: (usize, usize),
    size: (usize, usize),
    pixels: Vec<[f32; 4]>,
}

impl Blurred {
    /// `pixels`' rectangle `xs` by `ys` (`width` wide), blurred `radius` pixels wide: three box
    /// blurs each way. What's around it is blurred in too, for its edges to blur as its middle does.
    fn new(
        pixels: &[[u8; 4]],
        width: usize,
        (xs, ys): (&std::ops::Range<usize>, &std::ops::Range<usize>),
        radius: usize,
    ) -> Blurred {
        let height = pixels.len() / width.max(1);
        let room = 3 * radius;
        let (x0, x1) = (xs.start.saturating_sub(room), (xs.end + room).min(width));
        let (y0, y1) = (ys.start.saturating_sub(room), (ys.end + room).min(height));
        let size = ((x1 - x0).div_ceil(SHRINK), (y1 - y0).div_ceil(SHRINK));
        // Each pixel the mean of those it stands for.
        let mut small = vec![[0.0; 4]; size.0 * size.1];
        by_rows(&mut small, size.0, |row, sums| {
            let ys = y0 + row * SHRINK..(y0 + (row + 1) * SHRINK).min(y1);
            let down = ys.len();
            for y in ys {
                for x in x0..x1 {
                    let sum = &mut sums[(x - x0) / SHRINK];
                    let pixel = float(pixels[y * width + x]);
                    *sum = std::array::from_fn(|c| sum[c] + pixel[c]);
                }
            }
            for (x, sum) in sums.iter_mut().enumerate() {
                let across = (x1 - x0 - x * SHRINK).min(SHRINK);
                *sum = sum.map(|channel| channel / (across * down) as f32);
            }
        });
        let radius = (radius / SHRINK).max(1);
        let (mut line, mut sums) = (Vec::new(), Vec::new());
        for (count, lines, step, apart) in
            [(size.0, size.1, 1, size.0), (size.1, size.0, size.0, 1)]
        {
            for which in 0..lines {
                let start = which * apart;
                line.clear();
                line.extend((0..count).map(|i| small[start + i * step]));
                for _ in 0..3 {
                    box_blur(&mut line, radius, &mut sums);
                }
                for (i, &pixel) in line.iter().enumerate() {
                    small[start + i * step] = pixel;
                }
            }
        }
        Blurred {
            from: (x0, y0),
            size,
            pixels: small,
        }
    }

    /// The window's pixel `x`, `y`, read between the small ones.
    fn at(&self, x: usize, y: usize) -> [f32; 4] {
        let place = |at: usize, from: usize, count: usize| {
            let place = ((at - from) as f32 + 0.5) / SHRINK as f32 - 0.5;
            let place = place.clamp(0.0, (count - 1) as f32);
            (
                place as usize,
                (place as usize + 1).min(count - 1),
                place.fract(),
            )
        };
        let (left, right, across) = place(x, self.from.0, self.size.0);
        let (above, below, down) = place(y, self.from.1, self.size.1);
        let pixel = |x: usize, y: usize| self.pixels[y * self.size.0 + x];
        let top = lerp(pixel(left, above), pixel(right, above), across);
        lerp(
            top,
            lerp(pixel(left, below), pixel(right, below), across),
            down,
        )
    }
}

/// Each of `line`'s pixels as the mean of those `radius` either side of it.
fn box_blur(line: &mut [[f32; 4]], radius: usize, sums: &mut Vec<[f32; 4]>) {
    sums.clear();
    sums.push([0.0; 4]);
    for pixel in line.iter() {
        let last = sums[sums.len() - 1];
        sums.push(std::array::from_fn(|i| last[i] + pixel[i]));
    }
    for (i, pixel) in line.iter_mut().enumerate() {
        let (from, to) = (
            i.saturating_sub(radius),
            (i + radius + 1).min(sums.len() - 1),
        );
        let count = (to - from) as f32;
        *pixel = std::array::from_fn(|c| (sums[to][c] - sums[from][c]) / count);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tab::Glow;

    fn look() -> Look {
        Look {
            frost: 0.07,
            wallpaper: String::new(),
            glows: Vec::new(),
            ..Look::default()
        }
    }

    #[test]
    fn glows_light_the_gradient_and_a_wallpaper_shows_through_the_theme() {
        let mut lit = look();
        lit.gradient = None;
        lit.glows = vec![Glow {
            color: [255, 0, 0],
            at: (0.0, 0.0),
            reach: 1.0,
        }];
        let pixels = base((4, 4), &lit, 1.0, None);
        assert_eq!(
            pixels[0],
            [255, 0, 0, 255],
            "the glow's middle is its color"
        );
        assert!(pixels[1][0] > pixels[2][0], "and fades");
        assert_eq!(pixels[15][..3], lit.background, "out of its reach");

        let white = [[255; 3]; 4];
        let pixels = base((2, 2), &look(), 0.5, Some(&white));
        assert_eq!(pixels[0][3], 255, "over a wallpaper the window is opaque");
        assert!(
            pixels[0][0] > 150,
            "and the wallpaper shows: {:?}",
            pixels[0]
        );
    }

    #[test]
    fn a_wallpaper_covers_the_window_from_its_middle() {
        let mut wide = RgbImage::from_pixel(40, 10, image::Rgb([0; 3]));
        for y in 0..10 {
            wide.put_pixel(20, y, image::Rgb([255; 3]));
        }
        let covered = cover(&wide, (10, 10));
        assert_eq!(covered.len(), 100);
        assert!(covered[5][0] > 0, "its middle is kept: {covered:?}");
        assert_eq!(covered[0], [0; 3], "its sides are cut");
        let small = cover(&RgbImage::from_pixel(64, 64, image::Rgb([9; 3])), (5, 5));
        assert!(
            small.iter().all(|&pixel| pixel == [9; 3]),
            "halved, then scaled"
        );
        let ours = read(BUILT_IN).expect("the built-in wallpaper reads");
        assert_eq!(ours.dimensions(), (3840, 2160));
    }

    #[test]
    fn glass_frosts_inside_its_border_and_glows_around_it() {
        let cell = (10, 20);
        let (width, height) = (200, 200);
        let look = look();
        let pixels = base((width, height), &look, 1.0, None);
        let mut frosted = pixels.clone();
        let glass = Boxes {
            accent: [0, 255, 255],
            all: vec![[5, 2, 10, 5]],
        };
        super::glass(&mut frosted, width, &glass, &look, ((0, 0), cell), true);
        let at = |x: usize, y: usize| y * width + x;
        let (inside, around, away) = (at(100, 80), at(100, 35), at(5, 195));
        assert_ne!(frosted[inside], pixels[inside], "frosted inside");
        assert!(
            frosted[around][2] > pixels[around][2],
            "glows around: {:?}",
            frosted[around]
        );
        assert_eq!(frosted[away], pixels[away], "nothing far from it");
        assert_eq!(frosted[inside][3], 255);
        // With no frost, it's a card over a shadow.
        let flat = Look { frost: 0.0, ..look };
        let mut card = pixels.clone();
        super::glass(&mut card, width, &glass, &flat, ((0, 0), cell), true);
        assert_eq!(card[inside], card[at(60, 60)], "one color, to its corners");
        assert!(card[around][2] < pixels[around][2], "a shadow around it");
    }

    #[test]
    fn panes_are_flat_panels_with_a_header_a_gap_and_a_line_on_the_one_with_the_keys() {
        let (cell, width) = ((10, 20), 200);
        let white = vec![[255; 3]; width * 200];
        let look = look();
        let pixels = base((width, 200), &look, 0.4, Some(&white));
        let panes = Boxes {
            accent: [0, 255, 255],
            all: vec![[10, 0, 10, 10], [0, 0, 10, 10]],
        };
        let mut drawn = pixels.clone();
        super::panes(&mut drawn, width, &panes, &look, 0.4, ((0, 0), cell), true);
        let at = |x: usize, y: usize| drawn[y * width + x];
        let light = |[r, g, b, _]: [u8; 4]| u32::from(r) + u32::from(g) + u32::from(b);
        let (body, header, behind) = (at(50, 100), at(50, 10), pixels[100 * width + 50]);
        assert!(light(body) < light(header), "{body:?} {header:?}");
        assert!(light(header) < light(behind) / 2, "it covers the wallpaper");
        assert_eq!(at(120, 100), body, "each pane alike");
        // The gap, and the round corner beside it.
        for x in [99, 100, 102] {
            assert!(light(at(x, 2)) > light(header), "it shows at {x}");
            assert!(light(at(x, 2)) < light(behind), "but dimmed");
        }
        assert_eq!(at(150, 2), [0, 255, 255, 255], "the first has the keys");
        assert_eq!(at(50, 2), header);
        // One pushed off the window's edge, while it's resized, draws what fits.
        let off = Boxes {
            all: vec![[15, 5, 40, 40], [90, 90, 5, 5]],
            ..panes
        };
        super::panes(&mut drawn, width, &off, &look, 0.4, ((0, 0), cell), true);
        // With no wallpaper it's as see-through as before around them.
        let mut clear = base((width, 200), &look, 0.4, None);
        let before = clear.clone();
        super::panes(&mut clear, width, &panes, &look, 0.4, ((0, 0), cell), false);
        assert_eq!(clear[2 * width + 100], before[2 * width + 100]);
    }

    #[test]
    fn a_blur_keeps_a_flat_color_and_softens_an_edge() {
        let mut line = vec![[10.0; 4]; 9];
        box_blur(&mut line, 2, &mut Vec::new());
        assert!(line.iter().all(|pixel| (pixel[0] - 10.0).abs() < 1e-4));
        let mut step: Vec<[f32; 4]> = (0..9)
            .map(|i| [if i < 4 { 0.0 } else { 90.0 }; 4])
            .collect();
        box_blur(&mut step, 1, &mut Vec::new());
        assert!(step[3][0] > 0.0 && step[4][0] < 90.0);

        let flat = vec![[40, 50, 60, 255]; 64 * 64];
        let blurred = Blurred::new(&flat, 64, (&(10..50), &(10..50)), 8);
        assert_eq!(byte(blurred.at(30, 30)), [40, 50, 60, 255]);
    }
}
