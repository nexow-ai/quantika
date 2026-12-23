//! Pictures in the terminal: real pixels where it can draw them (the Quantika window, kitty,
//! iTerm2, sixel terminals), half blocks elsewhere. From kalipso's media.rs, cut down to what
//! Quantika draws.

use std::sync::OnceLock;

use base64ct::{Base64, Encoding};
use image::{DynamicImage, RgbaImage};
use ratatui::Frame;
use ratatui::layout::{Rect, Size};
use ratatui_image::picker::{Picker, ProtocolType};
use ratatui_image::protocol::iterm2::Iterm2;
use ratatui_image::protocol::{Protocol, StatefulProtocol};
use ratatui_image::{FontSize, Image, Resize, StatefulImage};

static PICKER: OnceLock<Picker> = OnceLock::new();

/// What the Quantika window sets in quantika-cli's environment when it can say where the mouse
/// is in pixels, as it does once [`PIXELS_ON`] asks: as SGR reports, in pixels for cells.
pub const PIXEL_MOUSE: &str = "QUANTIKA_PIXEL_MOUSE";
pub const PIXELS_ON: &str = "\x1b[?1016h";
pub const PIXELS_OFF: &str = "\x1b[?1016l";

/// Asks the terminal how it draws pictures. Must run before anything else reads stdin, which
/// would take the answer. The Quantika window takes iTerm2's pictures, and needn't be asked.
pub fn init() {
    let mut picker = Picker::halfblocks();
    if std::env::var_os("QUANTIKA_APP").is_some() {
        picker.set_protocol_type(ProtocolType::Iterm2);
    } else if std::env::var_os("TERM_PROGRAM").is_none_or(|name| name != "quantika") {
        picker = Picker::from_query_stdio().unwrap_or(picker);
    } // Or else it's in a Terminal tab, which draws none, whatever the terminal around it does.
    let _ = PICKER.set(picker);
}

fn picker() -> &'static Picker {
    PICKER.get_or_init(Picker::halfblocks)
}

/// Whether the terminal draws real pixels, not half blocks.
pub fn pixels() -> bool {
    picker().protocol_type() != ProtocolType::Halfblocks
}

/// A cell's size in pixels, as the terminal says now. The answer asked for at startup can come
/// before the window has its font, and a font size change makes it stale. Half blocks show two
/// pixels a cell, one over the other, so pictures for them are drawn that small.
pub fn cell_size() -> (u16, u16) {
    if !pixels() {
        return (1, 2);
    }
    let asked = picker().font_size();
    match crossterm::terminal::window_size() {
        Ok(size) if size.columns > 0 && size.rows > 0 && size.width >= size.columns => {
            (size.width / size.columns, size.height / size.rows)
        }
        _ => (asked.width, asked.height),
    }
}

/// A picture ready to draw.
pub struct Shown {
    protocol: StatefulProtocol,
}

impl Shown {
    pub fn new(image: DynamicImage) -> Shown {
        // How the terminal draws pictures, from the picker, with the cell size it has now.
        let kind =
            (picker().new_resize_protocol(DynamicImage::new_rgba8(1, 1))).protocol_type_owned();
        let (width, height) = cell_size();
        Shown {
            protocol: StatefulProtocol::new(image, FontSize::new(width, height), None, kind),
        }
    }
}

/// An SVG document drawn as large as fits `area`, in cells, transparent where it is.
pub fn svg(text: &str, area: Size) -> Result<Shown, String> {
    let options = resvg::usvg::Options::default();
    let tree = resvg::usvg::Tree::from_str(text, &options, &resvg::usvg::Resolvers::default())
        .map_err(|err| err.to_string())?;
    let size = tree.size();
    let cell = cell_size();
    let room = (
        f32::from(area.width.max(1)) * f32::from(cell.0),
        f32::from(area.height.max(1)) * f32::from(cell.1),
    );
    let scale = (room.0 / size.width()).min(room.1 / size.height());
    let (width, height) = (
        (size.width() * scale).ceil() as u32,
        (size.height() * scale).ceil() as u32,
    );
    let mut pixmap =
        resvg::tiny_skia::Pixmap::new(width, height).ok_or("the SVG has no size".to_owned())?;
    let scaled = resvg::tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(&tree, scaled, &mut pixmap.as_mut());
    let image = RgbaImage::from_raw(width, height, pixmap.take_demultiplied())
        .ok_or("the SVG didn't draw".to_owned())?;
    Ok(Shown::new(DynamicImage::ImageRgba8(image)))
}

/// Where [`draw`] puts the picture in `area`: at its top left, as large as fits.
pub fn fitted(shown: &Shown, area: Rect) -> Rect {
    let fits = (shown.protocol).size_for(Resize::Fit(None), Size::new(area.width, area.height));
    Rect {
        width: fits.width.min(area.width),
        height: fits.height.min(area.height),
        ..area
    }
}

/// The picture fitted in `area`, at its top left.
pub fn draw(frame: &mut Frame, area: Rect, shown: &mut Shown) {
    let at = fitted(shown, area);
    frame.render_stateful_widget(StatefulImage::default(), at, &mut shown.protocol);
}

/// A PNG drawn as large as it is: a browser page's frame.
pub enum Png {
    /// As it came, where the terminal takes iTerm2's pictures, as the Quantika window does:
    /// nothing to decode or encode again.
    Sent(Protocol),
    /// Decoded, for the terminal's own kind of picture.
    Shown(Shown, Size),
}

impl Png {
    /// The PNG `png`, in base64, `width` by `height` pixels.
    pub fn new(png: &str, (width, height): (u32, u32)) -> Option<Png> {
        let cell = cell_size();
        let cells = |pixels: u32, cell: u16| pixels.div_ceil(u32::from(cell.max(1))) as u16;
        let size = Size::new(cells(width, cell.0), cells(height, cell.1));
        if picker().protocol_type() != ProtocolType::Iterm2 {
            let bytes = Base64::decode_vec(png).ok()?;
            let image = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png);
            return Some(Png::Shown(Shown::new(image.ok()?), size));
        }
        // As ratatui-image's own: the cells under it emptied first, then the picture.
        let mut data = String::new();
        for _ in 0..size.height {
            data += &format!("\x1b[{}X\x1b[1B", size.width);
        }
        data += &format!(
            "\x1b[{}A\x1b]1337;File=inline=1;size={};width={width}px;height={height}px;\
             doNotMoveCursor=1:{png}\x07",
            size.height,
            png.len() / 4 * 3 - png.bytes().rev().take_while(|&byte| byte == b'=').count(),
        );
        Some(Png::Sent(Protocol::ITerm2(Iterm2 {
            data,
            size,
            is_tmux: false,
        })))
    }

    /// The cells it covers.
    pub fn size(&self) -> Size {
        match self {
            Png::Sent(protocol) => protocol.size(),
            Png::Shown(_, size) => *size,
        }
    }

    /// Draws it at the top left of `area`, unless it's larger: then it would cover what's beside.
    pub fn draw(&mut self, frame: &mut Frame, area: Rect) {
        let size = self.size();
        if size.width > area.width || size.height > area.height {
            return;
        }
        let at = Rect::new(area.x, area.y, size.width, size.height);
        match self {
            Png::Sent(protocol) => frame.render_widget(Image::new(protocol), at),
            Png::Shown(shown, _) => draw(frame, at, shown),
        }
    }
}
