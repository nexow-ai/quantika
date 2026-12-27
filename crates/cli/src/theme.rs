//! Colors: a theme for the terminal quantika-cli runs in, and the accent it highlights with.
//! From kalipso's theme.rs, adapted: QUANTIKA_ user variables, and its base64 from ide.rs.
//!
//! A theme changes the terminal's own colors with escape sequences most terminals understand
//! (OSC 4, 10, 11 and 12), so everything on screen follows it, Claude Code and shells included.
//! The Quantika window also draws a theme's gradient and glows behind the text, a wallpaper behind
//! those, and glass behind popups. Quantika Pro, a neutral near-black with nothing behind the data,
//! is the one worn until another is picked.

use std::cell::RefCell;
use std::env;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{LazyLock, Mutex};

use ratatui::layout::{Position, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Span;
use serde_json::Value;

/// A theme: the terminal's colors, and what the Quantika window draws behind them.
pub struct Theme {
    pub name: &'static str,
    /// What terminals that can't draw a gradient get: a gradient's middle.
    pub background: &'static str,
    pub foreground: &'static str,
    pub cursor: &'static str,
    /// The window's gradient: its top and bottom, around `background`.
    gradient: Option<(&'static str, &'static str)>,
    /// Soft lights the window draws over the gradient: each one's color at its middle, where that
    /// is across and down the window (0 to 1), and how far it reaches, in window heights.
    glows: &'static [(&'static str, f32, f32, f32)],
    /// How milky popups' glass is in the window, from 0 to 1: with none they're cards.
    frost: f32,
}

/// Glass themes' frost, and the others'.
const GLASS: f32 = 0.16;
const FROST: f32 = 0.07;

const fn plain(
    name: &'static str,
    background: &'static str,
    fg: &'static str,
    cursor: &'static str,
) -> Theme {
    Theme {
        name,
        background,
        foreground: fg,
        cursor,
        gradient: None,
        glows: &[],
        frost: FROST,
    }
}

/// A theme with a gradient, from the top, and glows.
const fn lit(
    name: &'static str,
    [top, background, bottom]: [&'static str; 3],
    fg: &'static str,
    cursor: &'static str,
    glows: &'static [(&'static str, f32, f32, f32)],
) -> Theme {
    Theme {
        gradient: Some((top, bottom)),
        glows,
        ..plain(name, background, fg, cursor)
    }
}

/// A theme whose popups are milkier glass.
const fn glass(
    name: &'static str,
    colors: [&'static str; 3],
    fg: &'static str,
    cursor: &'static str,
    glows: &'static [(&'static str, f32, f32, f32)],
) -> Theme {
    Theme {
        frost: GLASS,
        ..lit(name, colors, fg, cursor, glows)
    }
}

/// Every theme, as the Theme popover lists them: the default, glass, glow, gradient, then plain.
#[rustfmt::skip]
pub const THEMES: &[Theme] = &[
    Theme { frost: 0.0, ..plain("Quantika Pro", "#0B0D11", "#D3D8E0", "#5BE9F5") },
    lit("Quantika Steel", ["#151A21", "#0E1116", "#07090C"], "#C0C3C8", "#5BE9F5", &[("#0A2A33", 0.5, 1.0, 0.9)]),
    glass("Frosted Aurora", ["#0B1E28", "#08131C", "#0E0A22"], "#E8FFFA", "#5CFFC8", &[("#072D26", 0.2, 0.12, 0.9), ("#27124F", 0.85, 0.88, 0.9)]),
    glass("Ice Glass", ["#101C30", "#0A1220", "#060A14"], "#EAF4FF", "#8FD3FF", &[("#112845", 0.75, 0.08, 1.0), ("#0D2A35", 0.1, 0.9, 0.8)]),
    glass("Rose Glass", ["#1E0F1B", "#140A12", "#0A0509"], "#FFE6F0", "#FF8FB8", &[("#43122C", 0.15, 0.08, 0.9), ("#271443", 0.9, 0.9, 0.8)]),
    glass("Lagoon Glass", ["#052126", "#031417", "#020A0E"], "#DDFBF6", "#2FE6C8", &[("#062C2A", 0.85, 0.12, 0.9), ("#092844", 0.1, 0.95, 0.8)]),
    glass("Amethyst Glass", ["#18112E", "#0E0A1C", "#07050F"], "#EFE6FF", "#C69BFF", &[("#30195A", 0.5, -0.05, 1.0), ("#1D0E37", 0.9, 1.0, 0.8)]),
    glass("Smoked Glass", ["#17181C", "#101114", "#08090B"], "#E6E8EC", "#C8CCD4", &[("#24272E", 0.5, 0.0, 1.0)]),
    lit("Neon Tokyo", ["#120A24", "#0B0716", "#05030C"], "#F2E9FF", "#FF3EA5", &[("#3E0C42", 0.1, 0.05, 0.85), ("#042B37", 0.92, 0.98, 0.8)]),
    lit("Ultraviolet", ["#150A2A", "#0C0518", "#05020B"], "#EADBFF", "#B26BFF", &[("#34115E", 0.82, 0.12, 0.85), ("#0E1C55", 0.12, 0.92, 0.7)]),
    lit("Cyan Reactor", ["#04191E", "#031216", "#010709"], "#D4FBFF", "#3FF2FF", &[("#042B34", 0.5, 1.05, 0.95), ("#0A2238", 0.1, 0.0, 0.6)]),
    lit("Ember Glow", ["#1A0B07", "#120806", "#070302"], "#FFE3D1", "#FF7A3D", &[("#451405", 0.85, 0.05, 0.85), ("#2C0A18", 0.08, 0.95, 0.7)]),
    lit("Solar Flare", ["#1A1104", "#100A02", "#050301"], "#FFF1CC", "#FFC53D", &[("#372304", 0.9, 0.04, 0.8), ("#360D0D", 0.05, 0.95, 0.7)]),
    lit("Toxic Glow", ["#0A1408", "#060C05", "#020401"], "#E6FFD9", "#A6FF3D", &[("#132D06", 0.18, 0.08, 0.8), ("#082D22", 0.9, 0.92, 0.7)]),
    lit("Northern Lights", ["#04211F", "#0A1430", "#1E0B33"], "#C8FFF0", "#5CFFB0", &[("#052D22", 0.25, 0.0, 0.8), ("#2A0F45", 0.85, 0.9, 0.7)]),
    lit("Deep Space", ["#000000", "#080B22", "#170A2C"], "#E2E8FF", "#9D7BFF", &[("#24124A", 0.8, 0.2, 0.6), ("#0A1A40", 0.15, 0.85, 0.7)]),
    lit("Sunset Drive", ["#2A0B3D", "#3A0C2C", "#3B1808"], "#FFD6A5", "#FF6AD5", &[("#490F39", 0.85, 0.1, 0.7)]),
    lit("Ocean Abyss", ["#00283A", "#00131F", "#00050A"], "#7FE7FF", "#FFB347", &[("#002B3C", 0.2, 0.0, 0.8)]),
    lit("Jungle Canopy", ["#0E2A10", "#06180D", "#020A06"], "#C9F2C7", "#FFD23F", &[("#0E2D0E", 0.8, 0.05, 0.8)]),
    lit("Midnight Bloom", ["#1A0B2E", "#0F0A1F", "#03040D"], "#F0E6FF", "#FF6EC7", &[]),
    lit("Vapor Dusk", ["#2B0F3A", "#1A0B26", "#0A0612"], "#FFDDF4", "#00F0FF", &[]),
    lit("Abyssal Teal", ["#002A2E", "#00161A", "#000608"], "#CFFFF7", "#00FFC6", &[]),
    plain("Cyberpunk Base", "#090B10", "#AEE2FF", "#F70A8D"),
    plain("Mainframe Matrix", "#050A05", "#00FF41", "#00FF41"),
    plain("Miami Synthwave", "#262335", "#36F9F6", "#FF7EDB"),
    plain("Old School CRT", "#1A0B00", "#FFB000", "#FFB000"),
    plain("Blood Ice", "#0A0000", "#FF2A2A", "#00FFFF"),
    plain("Corpo Gold", "#111111", "#D4AF37", "#FFFFFF"),
    plain("Netrunner", "#001A22", "#00FFCC", "#FF0055"),
    plain("Toxic Waste", "#0D0D0D", "#BFFF00", "#8A2BE2"),
    plain("Ghost Ops", "#1E2127", "#ABB2BF", "#56B6C2"),
    plain("Neon Pastel", "#1E1E2E", "#D9E0EE", "#F5C2E7"),
    plain("Blacklight", "#0F0019", "#D7B4FF", "#00F0FF"),
    plain("Sakura Circuit", "#1C1117", "#FFC8DD", "#FF5D8F"),
    plain("Carbon Fiber", "#161616", "#D4D4D4", "#FFCC00"),
    plain("Deep Reef", "#001219", "#94D2BD", "#EE9B00"),
    plain("Arctic Signal", "#0B1622", "#DFF6FF", "#7FFFD4"),
];

/// The theme worn until another is picked.
pub const DEFAULT: &str = "Quantika Pro";

fn find(name: &str) -> Option<&'static Theme> {
    THEMES.iter().find(|theme| theme.name == name)
}

impl Theme {
    /// Its background `part` of the way to `color`, or to its text for `None`, for text to be on.
    fn ground(&self, color: Option<Color>, part: f32) -> Color {
        let from = bytes(self.background).map(f32::from);
        let to = color.map_or_else(|| bytes(self.foreground), pixel);
        let [r, g, b] = [0, 1, 2].map(|i| (from[i] + (f32::from(to[i]) - from[i]) * part) as u8);
        Color::Rgb(r, g, b)
    }

    /// Its gradient from the top, if it has one.
    fn colors(&self) -> Option<[&'static str; 3]> {
        let (top, bottom) = self.gradient?;
        Some([top, self.background, bottom])
    }

    /// What kind it is, as the Theme popover tags it.
    fn family(&self) -> &'static str {
        match self {
            _ if self.frost == GLASS => "glass",
            _ if !self.glows.is_empty() => "glow",
            _ if self.gradient.is_some() => "gradient",
            _ => "solid",
        }
    }
}

/// The sixteen ANSI colors all the themes share. The cyan is the brand's, far from the green a
/// price that goes up is in.
const PALETTE: [&str; 16] = [
    "#1B1D27", "#F23F55", "#0ECB81", "#F5C451", "#4C9BFF", "#F70A8D", "#38D6EA", "#E0E5EC",
    "#31354A", "#FF5B6E", "#3FE0A0", "#FAD988", "#7FB8FF", "#FA4DB1", "#7DEBF7", "#FFFFFF",
];

/// The choice that gives the terminal back its own colors.
pub const OWN: &str = "Terminal's own";

/// Puts back the terminal's own palette, foreground, background and cursor.
pub const RESET: &str = "\x1b]104\x07\x1b]110\x07\x1b]111\x07\x1b]112\x07";

/// Whether a theme's colors are on the terminal, for `main` to put its own back on the way out.
pub static THEMED: AtomicBool = AtomicBool::new(false);

/// The accents, in the terminal's own colors so they suit any theme. The first is the default.
/// Magenta and red are the light ones, which read on every theme's background.
pub const ACCENTS: [(&str, Color); 6] = [
    ("Cyan", Color::Cyan),
    ("Magenta", Color::LightMagenta),
    ("Green", Color::Green),
    ("Yellow", Color::Yellow),
    ("Blue", Color::Blue),
    ("Red", Color::LightRed),
];

// The footer's colors, which read on every theme's background (see the test). The palette's
// dark gray doesn't: it is barely lighter than most backgrounds.
/// Text that matters less, like labels. A mid gray, so it reads on a light terminal too.
pub const MUTED: Color = Color::Rgb(0x8A, 0x90, 0xA2);
/// A price that went up, or down, and so what buys and what sells. The first is for nothing else,
/// and the second only for what failed too.
pub const RISE: Color = Color::Green;
pub const FALL: Color = Color::LightRed;
/// The branch.
pub const BRANCH: Color = Color::LightMagenta;
/// Work in progress and messages.
pub const NOTE: Color = Color::Yellow;

/// `color` as the themes' palette has it, for pixels, which can't ask the terminal.
pub fn pixel(color: Color) -> [u8; 3] {
    let index = match color {
        Color::Rgb(r, g, b) => return [r, g, b],
        Color::Black => 0,
        Color::Red => 1,
        Color::Green => 2,
        Color::Yellow => 3,
        Color::Blue => 4,
        Color::Magenta => 5,
        Color::Cyan => 6,
        Color::DarkGray => 8,
        Color::LightRed => 9,
        Color::LightGreen => 10,
        Color::LightYellow => 11,
        Color::LightBlue => 12,
        Color::LightMagenta => 13,
        Color::LightCyan => 14,
        Color::White => 15,
        _ => 7,
    };
    bytes(PALETTE[index])
}

/// `#AEE2FF` as its red, green and blue.
fn bytes(hex: &str) -> [u8; 3] {
    let byte = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).unwrap_or(0);
    [byte(1), byte(3), byte(5)]
}

/// The theme the terminal wears, by its place in [`THEMES`]: past them for its own colors.
static WORN: AtomicUsize = AtomicUsize::new(0);

/// How far what a selected row is on is from the theme's background: to its text in a pane, and to
/// the accent in a popup, whose glass is lighter.
const SELECTED: f32 = 0.12;
const PICKED: f32 = 0.25;

fn worn() -> Option<&'static Theme> {
    THEMES.get(WORN.load(Ordering::Relaxed))
}

/// How a pane's selected row shows: every color of ours reads on it. In the terminal's own colors,
/// which can't be asked, it's inverted.
pub fn selected() -> Style {
    marked(None, SELECTED)
}

/// Whether popups are cards with no lines around: in the window, with a theme that says so.
pub fn cards() -> bool {
    glassy() && worn().is_some_and(|theme| theme.frost == 0.0)
}

/// How a popup's does.
pub fn picked() -> Style {
    marked(Some(accent()), PICKED)
}

fn marked(color: Option<Color>, part: f32) -> Style {
    match worn() {
        Some(theme) => Style::new().bg(theme.ground(color, part)),
        None => Style::new().add_modifier(Modifier::REVERSED),
    }
}

/// The worn theme's [`Theme::ground`]: dark gray in the terminal's own colors.
pub fn ground(color: Option<Color>, part: f32) -> Color {
    worn().map_or(Color::DarkGray, |theme| theme.ground(color, part))
}

static ACCENT: AtomicUsize = AtomicUsize::new(0);

/// The color quantika-cli highlights the focused pane and the selection with.
pub fn accent() -> Color {
    ACCENTS[ACCENT.load(Ordering::Relaxed)].1
}

/// Makes `name` the accent. Returns whether it is one.
pub fn set_accent(name: &str) -> bool {
    let found = ACCENTS.iter().position(|(accent, _)| *accent == name);
    if let Some(index) = found {
        ACCENT.store(index, Ordering::Relaxed);
    }
    found.is_some()
}

/// `#AEE2FF` as `rgb:ae/e2/ff`, the form every terminal that takes colors reads.
fn rgb(hex: &str) -> String {
    let hex = hex.trim_start_matches('#').to_lowercase();
    format!("rgb:{}/{}/{}", &hex[0..2], &hex[2..4], &hex[4..6])
}

/// What to write to the terminal for it to wear theme `name`, or `None` if there's no such theme.
/// The Quantika window is told its gradient too, from the top, or none, its glows and its frost.
pub fn sequence(name: &str) -> Option<String> {
    let at = THEMES.iter().position(|theme| theme.name == name);
    if at.is_none() && name != OWN {
        return None;
    }
    WORN.store(at.unwrap_or(usize::MAX), Ordering::Relaxed);
    let theme = at.map(|at| &THEMES[at]);
    let gradient = theme
        .and_then(Theme::colors)
        .map_or(String::new(), |colors| colors.join(" "));
    let glows: Vec<String> = (theme.map_or(&[][..], |theme| theme.glows).iter())
        .map(|(color, x, y, reach)| format!("{color} {x} {y} {reach}"))
        .collect();
    let frost = theme.map_or(FROST, |theme| theme.frost);
    let mut out = user_var("QUANTIKA_GRADIENT", &gradient)
        + &user_var("QUANTIKA_GLOW", &glows.join(","))
        + &user_var("QUANTIKA_FROST", &frost.to_string());
    let Some(theme) = theme else {
        return Some(format!("{RESET}{out}"));
    };
    for (index, color) in PALETTE.iter().enumerate() {
        out += &format!("\x1b]4;{index};{}\x07", rgb(color));
    }
    for (code, color) in [
        (10, theme.foreground),
        (11, theme.background),
        (12, theme.cursor),
    ] {
        out += &format!("\x1b]{code};{}\x07", rgb(color));
    }
    Some(out)
}

/// The window opacity saved in `config`, in percent. Not under 10%, where the window would all
/// but vanish.
pub fn saved_opacity(config: &Value) -> Option<u8> {
    (config["opacity"].as_u64()).map(|percent| percent.clamp(10, 100) as u8)
}

/// Asks the Quantika window for `percent` opacity.
pub fn opacity(percent: u8) -> String {
    user_var("QUANTIKA_OPACITY", &percent.to_string())
}

/// The background the window draws with the other themes unless another is picked: a wallpaper of
/// its own, which it knows by this name.
pub const BUILT_IN: &str = "Quantika Glow Dark";
/// The choice of no wallpaper: the window lets the desktop through, at its opacity.
pub const NO_BACKGROUND: &str = "None (see-through)";
/// The Background tab's last row, which asks for a picture of the user's own.
pub const OWN_PICTURE: &str = "Your own picture…";
/// Where, under the home folder, pictures are offered as backgrounds, in it or deeper.
const WALLPAPERS: &str = "Pictures/wallpapers";

/// Whether the window can draw `path` as a background: a PNG or a JPEG.
pub fn is_picture(path: &Path) -> bool {
    let extension = path
        .extension()
        .map(|ext| ext.to_string_lossy().to_lowercase());
    matches!(extension.as_deref(), Some("png" | "jpg" | "jpeg"))
}

/// The backgrounds to pick from, each by name and as the window is told it: none, the built-in
/// one, the user's own `pictures` that are still there, then those in ~/Pictures/wallpapers, by
/// name, the built-in one's copy left out.
pub fn backgrounds(home: &Path, pictures: &[String]) -> Vec<(String, String)> {
    fn found(folder: &Path, pictures: &mut Vec<std::path::PathBuf>) {
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                found(&path, pictures);
            } else if is_picture(&path) {
                pictures.push(path);
            }
        }
    }
    let named =
        |path: std::path::PathBuf| (picture_name(&path), path.to_string_lossy().into_owned());
    let own = (pictures.iter().map(std::path::PathBuf::from))
        .filter(|path| path.is_file())
        .map(named);
    let mut wallpapers = Vec::new();
    found(&home.join(WALLPAPERS), &mut wallpapers);
    let mut wallpapers: Vec<(String, String)> = wallpapers.into_iter().map(named).collect();
    wallpapers.sort();
    let mut all = vec![(NO_BACKGROUND.to_owned(), String::new())];
    all.push((BUILT_IN.to_owned(), BUILT_IN.to_owned()));
    for (name, value) in own.chain(wallpapers) {
        if all.iter().all(|(named, _)| *named != name) {
            all.push((name, value));
        }
    }
    all
}

/// `quantika-glow-dark-4k.png` as `Quantika Glow Dark`: words, without a size.
fn picture_name(path: &Path) -> String {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let words = stem.split(['-', '_', ' ']).filter(|word| {
        let size = ["4k", "5k", "8k", "hd", "uhd", "fhd"];
        !word.is_empty() && !size.contains(&word.to_lowercase().as_str())
    });
    let word = |word: &str| {
        let mut chars = word.chars();
        chars.next().map_or(String::new(), |first| {
            first.to_uppercase().chain(chars).collect()
        })
    };
    words.map(word).collect::<Vec<_>>().join(" ")
}

/// The background saved in `config`, as the window is told it. Until one is picked, it's the
/// built-in one, or none with the default theme.
pub fn saved_background(config: &Value) -> String {
    let theme = config["theme"].as_str().unwrap_or(DEFAULT);
    let unless = if theme == DEFAULT { "" } else { BUILT_IN };
    config["background"].as_str().unwrap_or(unless).to_owned()
}

/// Asks the Quantika window for `background`, a PNG's path, the built-in one, or nothing.
pub fn wallpaper(background: &str) -> String {
    user_var("QUANTIKA_WALLPAPER", background)
}

/// Whether popups are glass: in the Quantika window, which draws it behind them. Elsewhere they're
/// solid, to stand out from the panes behind them.
pub fn glassy() -> bool {
    static IN_WINDOW: LazyLock<bool> = LazyLock::new(|| env::var_os("QUANTIKA_APP").is_some());
    if cfg!(test) {
        IN_TEST.get()
    } else {
        *IN_WINDOW
    }
}

thread_local! {
    /// Whether this thread's test draws as in the Quantika window.
    pub static IN_TEST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// What the Quantika window draws around this frame's text.
#[derive(Default)]
struct Around {
    popups: Vec<Rect>,
    /// The one with the keys first.
    panes: Vec<Rect>,
    lines: Vec<(Color, [u32; 4])>,
    areas: Vec<(Type, Rect)>,
    /// The first `under` are under the popups.
    shapes: Vec<(Shape, Color, Rect)>,
    under: usize,
}

/// How the window draws an area's text: in the interface's type, which side of its cells it keeps
/// to, being narrower than they are, and its size. As the window's `Area::heard` reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Type {
    /// On the grid, as a terminal's.
    Grid = 0,
    /// Words to the left, and a number that stands alone to the right, for columns to line up.
    Text = 1,
    Left = 2,
    Right = 3,
    Middle = 4,
    SmallLeft = 10,
    SmallRight = 11,
    /// As high as the area, whose first row has the text.
    Big = 18,
}

/// What the window draws behind an area's text, as its `Shape::heard` reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Shape {
    /// A button, all in its color.
    Solid = 0,
    /// A chip, or what the mouse is over.
    Tint = 1,
    /// Where text is typed, its edge in the color.
    Field = 2,
    /// A line along the bottom, as under the tab that's open.
    Line = 4,
    /// A thin bar across the middle.
    Bar = 5,
}

/// Where the mouse is, and what was drawn this frame that shows it's over it.
#[derive(Default)]
struct Hover {
    at: Option<Position>,
    spots: Vec<Rect>,
}

impl Hover {
    /// The last drawn there, as it's on the others.
    fn spot(&self) -> Option<Rect> {
        let at = self.at?;
        self.spots
            .iter()
            .rev()
            .find(|spot| spot.contains(at))
            .copied()
    }
}

// A frame is drawn on one thread, the main one, or its test's.
thread_local! {
    static AROUND: RefCell<Around> = RefCell::default();
    static HOVER: RefCell<Hover> = RefCell::default();
}
/// What the window was last told of each, which nothing has been yet.
static TOLD: Mutex<[Option<String>; 5]> = Mutex::new([const { None }; 5]);

/// Changes what the window draws around this frame. Other terminals draw nothing.
fn around(change: impl FnOnce(&mut Around)) {
    if glassy() {
        AROUND.with_borrow_mut(change);
    }
}

/// Starts a frame of `area`: its text is the interface's, but for what's said after.
pub fn begin(area: Rect) {
    HOVER.with_borrow_mut(|hover| hover.spots.clear());
    typed(Type::Text, area);
}

/// Whether the mouse is over `area`, which is drawn again as it comes and goes.
pub fn hovers(area: Rect) -> bool {
    HOVER.with_borrow_mut(|hover| {
        hover.spots.push(area);
        hover.at.is_some_and(|at| area.contains(at))
    })
}

/// Where the mouse is.
pub fn pointer() -> Option<Position> {
    HOVER.with_borrow(|hover| hover.at)
}

/// The mouse is at `at` now. Returns whether something shows that differently.
pub fn point(at: Position) -> bool {
    HOVER.with_borrow_mut(|hover| {
        let before = hover.spot();
        hover.at = Some(at);
        hover.spot() != before
    })
}

/// Has the window draw glass behind a popup at `area` this frame. What's drawn after it is on it:
/// what was before doesn't show through.
pub fn popup(area: Rect) {
    around(|around| {
        around.popups.push(area);
        around.areas.push((Type::Text, area));
        around.under = around.shapes.len();
    });
}

/// Has the window draw the text in `area` this frame as `how`, over what it was told of it before.
pub fn typed(how: Type, area: Rect) {
    if !area.is_empty() {
        around(|around| around.areas.push((how, area)));
    }
}

/// Has the window draw `shape` in `color` behind the text in `area` this frame.
pub fn shape(shape: Shape, color: Color, area: Rect) {
    if !area.is_empty() {
        around(|around| around.shapes.push((shape, color, area)));
    }
}

/// Has the window draw a flat panel behind the pane at `area` this frame, its first row lighter,
/// with a line in the accent over it when it has the keys.
pub fn pane(area: Rect, focused: bool) {
    around(|around| match focused {
        true => around.panes.insert(0, area),
        false => around.panes.push(area),
    });
}

/// Has the window draw a line in `color` over the pictures this frame: its x, y, width and height,
/// in pixels from the first cell's corner. Moving one draws no picture again.
pub fn line(color: Color, rect: [u32; 4]) {
    around(|around| around.lines.push((color, rect)));
}

/// Takes this frame's lines away.
pub fn clear_lines() {
    around(|around| around.lines.clear());
}

/// What to tell the window of what's around this frame's text: only what changed since the last.
/// Called once a frame, after drawing it.
pub fn told() -> String {
    let around = AROUND.take();
    let now = [
        ("QUANTIKA_GLASS", boxes_said(&around.popups)),
        ("QUANTIKA_PANES", boxes_said(&around.panes)),
        ("QUANTIKA_LINES", lines_said(&around.lines)),
        ("QUANTIKA_TYPE", areas_said(&around.areas)),
        ("QUANTIKA_SHAPES", shapes_said(&around.shapes, around.under)),
    ];
    let mut told = TOLD.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let changed = (now.into_iter().zip(told.iter_mut())).filter_map(|((name, value), told)| {
        let new = told.as_ref() != Some(&value);
        new.then(|| user_var(name, told.insert(value)))
    });
    changed.collect()
}

/// `areas` as the window hears them: how each is drawn, then its column, row, width and height.
fn areas_said(areas: &[(Type, Rect)]) -> String {
    let each = |(how, at): &(Type, Rect)| {
        format!(
            "{} {} {} {} {}",
            *how as u16, at.x, at.y, at.width, at.height
        )
    };
    areas.iter().map(each).collect::<Vec<_>>().join(" ")
}

/// `shapes` as the window hears them, by commas: how many are under the popups, then each one's
/// kind, color, column, row, width and height.
fn shapes_said(shapes: &[(Shape, Color, Rect)], under: usize) -> String {
    let each = |(shape, color, at): &(Shape, Color, Rect)| {
        let [r, g, b] = pixel(*color);
        let kind = *shape as u16;
        format!(
            ",{kind} #{r:02X}{g:02X}{b:02X} {} {} {} {}",
            at.x, at.y, at.width, at.height
        )
    };
    match shapes.is_empty() {
        true => String::new(),
        false => under.to_string() + &shapes.iter().map(each).collect::<String>(),
    }
}

/// `boxes` as the window hears them: the accent, then each one's column, row, width and height.
fn boxes_said(boxes: &[Rect]) -> String {
    if boxes.is_empty() {
        return String::new();
    }
    let [r, g, b] = pixel(accent());
    let each = |rect: &Rect| format!(" {} {} {} {}", rect.x, rect.y, rect.width, rect.height);
    format!("#{r:02X}{g:02X}{b:02X}") + &boxes.iter().map(each).collect::<String>()
}

/// `lines` as the window hears them: by commas, each one's color, then its x, y, width and height.
pub fn lines_said(lines: &[(Color, [u32; 4])]) -> String {
    (lines.iter())
        .map(|&(color, [x, y, wide, tall])| {
            let [r, g, b] = pixel(color);
            format!("#{r:02X}{g:02X}{b:02X} {x} {y} {wide} {tall}")
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// The prefixes of the Theme popover's rows, before a theme, an accent or a background.
pub const THEME_ROW: &str = "Theme: ";
pub const ACCENT_ROW: &str = "Accent: ";
pub const BACKGROUND_ROW: &str = "Background: ";

/// A Theme popover row as it's drawn: a swatch, the name without its prefix, and a tag for the
/// right side. `None` for other rows.
pub fn decor(item: &str) -> Option<(Vec<Span<'static>>, &str, &'static str)> {
    let solid =
        |text: &'static str, fg: Color, bg: Color| Span::styled(text, Style::new().fg(fg).bg(bg));
    if let Some(name) = item.strip_prefix(THEME_ROW) {
        let Some(theme) = find(name) else {
            return Some((vec![Span::raw("        ")], name, "terminal"));
        };
        let color = |hex: &str| {
            let [r, g, b] = bytes(hex);
            Color::Rgb(r, g, b)
        };
        let [top, middle, bottom] = theme.colors().unwrap_or([theme.background; 3]);
        let (fg, bg) = (color(theme.foreground), color(middle));
        // Its glows, as bright as they glow, which their dark middles don't show.
        let glow = |at: usize| {
            theme.glows.get(at).map_or(bg, |glow| {
                let Color::Rgb(r, g, b) = color(glow.0) else {
                    return bg;
                };
                let most = f32::from(r.max(g).max(b).max(1));
                let up = |c: u8| (f32::from(c) * 230.0 / most) as u8;
                Color::Rgb(up(r), up(g), up(b))
            })
        };
        let swatch = vec![
            solid(" ", fg, color(top)),
            solid("A", fg, bg),
            solid("a", fg, bg),
            solid("●", glow(0), bg),
            solid("●", glow(1), bg),
            solid("▌", color(theme.cursor), bg),
            solid(" ", fg, color(bottom)),
            Span::raw(" "),
        ];
        return Some((swatch, name, theme.family()));
    }
    if let Some(name) = item.strip_prefix(ACCENT_ROW) {
        let color = ACCENTS
            .iter()
            .find(|accent| accent.0 == name)
            .map_or(MUTED, |accent| accent.1);
        return Some((vec![Span::styled("██ ", Style::new().fg(color))], name, ""));
    }
    let name = item.strip_prefix(BACKGROUND_ROW)?;
    let (mark, tag) = match name {
        NO_BACKGROUND => ("░░ ", ""),
        BUILT_IN => ("▓▓ ", "built in"),
        OWN_PICTURE => (" + ", "PNG, JPEG"),
        _ => ("▓▓ ", ""),
    };
    let color = if name == OWN_PICTURE { accent() } else { MUTED };
    Some((vec![Span::styled(mark, Style::new().fg(color))], name, tag))
}

/// Sets user variable `name` to `value`: how quantika-cli tells the Quantika window things and asks
/// it for others, see `desktop/src/tab.rs`. Other terminals ignore it.
pub fn user_var(name: &str, value: &str) -> String {
    let value = base64(value.as_bytes());
    format!("\x1b]1337;SetUserVar={name}={value}\x07")
}

pub fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let byte = |i: usize| *chunk.get(i).unwrap_or(&0) as u32;
        let n = byte(0) << 16 | byte(1) << 8 | byte(2);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(ALPHABET[(n >> (18 - 6 * i)) as usize & 63] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "../tests/unit/theme.rs"]
mod tests;
