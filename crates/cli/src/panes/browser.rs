//! A web page, any: the project's Chrome draws it, headless, and the pane shows its frames and
//! hands it the keys and the mouse. [`crate::browser`] runs Chrome, and keeps the sign-ins.

use std::net::Ipv4Addr;
use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Wrap};
use serde_json::{Value, json};

use super::{Action, Cmd, Shared, View, hint};
use crate::app::Event;
use crate::browser::{self, Browser, Chrome, Dialog, Page};
use crate::media::{self, Png};
use crate::modal::LineInput;
use crate::theme::{FALL, MUTED};

/// What a new pane shows, with the address to type in.
const BLANK: &str = "about:blank";

const ACTIONS: &[Action] = &[
    ("F5 Reload", KeyCode::F(5)),
    ("F6 Address", KeyCode::F(6)),
    ("F7 Back", KeyCode::F(7)),
    ("F8 Forward", KeyCode::F(8)),
    ("F9 Chrome window", KeyCode::F(9)),
];

/// And in a page another opened.
const POPUP_ACTIONS: &[Action] = &[
    ("F4 Close", KeyCode::F(4)),
    ("F5 Reload", KeyCode::F(5)),
    ("F6 Address", KeyCode::F(6)),
    ("F7 Back", KeyCode::F(7)),
    ("F8 Forward", KeyCode::F(8)),
    ("F9 Chrome window", KeyCode::F(9)),
];

pub const REFUSED: &str = "Only web addresses open here: http, https or about:blank.";

const NO_PICTURES: &str = "A browser pane draws its page as a picture, and this terminal draws \
                           none: open the project in the Quantika window, or in a terminal that \
                           draws pictures, such as kitty, WezTerm or iTerm2.";

/// How soon a press after another counts as one more click: a double click, then a triple.
pub(super) const CLICKS: Duration = Duration::from_millis(500);

/// How far apart, in CSS pixels, the presses of a double click may be.
pub(super) const NEAR: f64 = 4.0;

/// How long after a key, the mouse or a new page the page's frames come as fast as they're
/// drawn. Then one a second, at the app's tick: sending every frame of a page that moves by
/// itself, such as a chart's clock, keeps Chrome and the window at a core or two each.
const LIVELY: Duration = Duration::from_secs(2);

/// The CSS pixels a step of the wheel scrolls.
const WHEEL: f64 = 100.0;

/// What gets the text selected in the page, for Ctrl+C: in a field, or else in the page.
// ponytail: not what's selected in an iframe; ask each frame if that's missed.
pub const SELECTION: &str = "(() => { const field = document.activeElement; \
    if (field && typeof field.value == 'string' && typeof field.selectionStart == 'number') \
    return field.value.slice(field.selectionStart, field.selectionEnd); \
    return String(getSelection()); })()";

/// Whether a page at `url` may be kept and opened again: a web page, not a script or a file.
fn allowed(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.starts_with("https://") || lower.starts_with("http://") || lower == BLANK
}

/// `text` as a URL's query has it.
fn encode(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            b' ' => out.push('+'),
            byte => out += &format!("%{byte:02X}"),
        }
    }
    out
}

/// Where typing `typed` in the address goes: a web address as it's typed, with `https://`, or
/// `http://` for this machine's and an IP's; a search for anything else. Errs for any other
/// scheme: a `javascript:` one would run in a page the user is signed in to.
pub fn address(typed: &str) -> Result<String, String> {
    let typed = typed.trim();
    if typed.is_empty() || typed.eq_ignore_ascii_case(BLANK) {
        return Ok(BLANK.into());
    }
    if allowed(typed) {
        return Ok(typed.into());
    }
    let spaced = typed.contains(char::is_whitespace);
    // A scheme: a letter, then letters, digits, + - or ., then a colon not before a port.
    if let Some((scheme, rest)) = typed.split_once(':') {
        let named = scheme.starts_with(|c: char| c.is_ascii_alphabetic())
            && (scheme.chars()).all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c));
        if named && !spaced && !rest.starts_with(|c: char| c.is_ascii_digit()) {
            return Err(REFUSED.into());
        }
    }
    if !spaced {
        let host = typed.split(['/', '?', '#']).next().unwrap_or_default();
        let name = match host.rsplit_once(':') {
            Some((name, port)) if port.chars().all(|c| c.is_ascii_digit()) => name,
            _ => host,
        };
        let local = name == "localhost"
            || name.ends_with(".localhost")
            || name.starts_with('[')
            || name.parse::<Ipv4Addr>().is_ok();
        if local {
            return Ok(format!("http://{typed}"));
        }
        let dotted = name.contains('.') && !name.starts_with('.') && !name.ends_with('.');
        if dotted && !name.contains(['@', '\\']) {
            return Ok(format!("https://{typed}"));
        }
    }
    Ok(format!("https://duckduckgo.com/?q={}", encode(typed)))
}

/// `url` without its scheme and path, for a title.
fn host(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    rest.split(['/', '?', '#']).next().unwrap_or(rest)
}

/// Chrome's modifiers for those held: Alt 1, Ctrl 2, Meta 4, Shift 8.
fn modifiers(held: KeyModifiers) -> u32 {
    u32::from(held.contains(KeyModifiers::ALT))
        | u32::from(held.contains(KeyModifiers::CONTROL)) << 1
        | u32::from(held.contains(KeyModifiers::SUPER) || held.contains(KeyModifiers::META)) << 2
        | u32::from(held.contains(KeyModifiers::SHIFT)) << 3
}

/// The US keyboard's signs: each without Shift and with it, its key's code and its Windows key
/// code, which pages read from `keyCode`.
const SIGNS: [(char, char, &str, u32); 11] = [
    (';', ':', "Semicolon", 186),
    ('=', '+', "Equal", 187),
    (',', '<', "Comma", 188),
    ('-', '_', "Minus", 189),
    ('.', '>', "Period", 190),
    ('/', '?', "Slash", 191),
    ('`', '~', "Backquote", 192),
    ('[', '{', "BracketLeft", 219),
    ('\\', '|', "Backslash", 220),
    (']', '}', "BracketRight", 221),
    ('\'', '"', "Quote", 222),
];

/// The digits' signs with Shift, from 0.
const SHIFTED_DIGITS: &str = ")!@#$%^&*(";

/// What `Input.dispatchKeyEvent` takes for `key`, pressed, then let go: none for a key pages
/// don't get.
pub fn key_events(key: KeyEvent) -> Vec<Value> {
    let named = |name: &str, code: u32| (name.to_owned(), name.to_owned(), code);
    let (name, code, number) = match key.code {
        KeyCode::Enter => named("Enter", 13),
        KeyCode::Tab | KeyCode::BackTab => named("Tab", 9),
        KeyCode::Backspace => named("Backspace", 8),
        KeyCode::Esc => named("Escape", 27),
        KeyCode::Delete => named("Delete", 46),
        KeyCode::Insert => named("Insert", 45),
        KeyCode::Home => named("Home", 36),
        KeyCode::End => named("End", 35),
        KeyCode::PageUp => named("PageUp", 33),
        KeyCode::PageDown => named("PageDown", 34),
        KeyCode::Left => named("ArrowLeft", 37),
        KeyCode::Up => named("ArrowUp", 38),
        KeyCode::Right => named("ArrowRight", 39),
        KeyCode::Down => named("ArrowDown", 40),
        KeyCode::F(n @ 1..=12) => named(&format!("F{n}"), 111 + u32::from(n)),
        KeyCode::Char(c) => {
            let upper = c.to_ascii_uppercase();
            let (code, number) = match c {
                'a'..='z' | 'A'..='Z' => (format!("Key{upper}"), u32::from(upper)),
                '0'..='9' => (format!("Digit{c}"), u32::from(c)),
                ' ' => ("Space".into(), 32),
                _ => match (
                    SHIFTED_DIGITS.find(c),
                    SIGNS.iter().find(|s| s.0 == c || s.1 == c),
                ) {
                    (Some(digit), _) => (format!("Digit{digit}"), 48 + digit as u32),
                    (_, Some(&(_, _, code, number))) => (code.into(), number),
                    _ => (String::new(), 0),
                },
            };
            (c.to_string(), code, number)
        }
        _ => return Vec::new(),
    };
    let mut held = modifiers(key.modifiers);
    if key.code == KeyCode::BackTab {
        held |= 8;
    }
    // What it types: not a shortcut's, with Ctrl or Alt.
    let shortcut = key
        .modifiers
        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT);
    let text = match key.code {
        KeyCode::Enter => Some("\r".to_owned()),
        KeyCode::Char(c) if !shortcut => Some(c.to_string()),
        _ => None,
    };
    let mut down = json!({
        "type": if text.is_some() { "keyDown" } else { "rawKeyDown" },
        "key": name, "code": code, "windowsVirtualKeyCode": number, "modifiers": held,
    });
    if let Some(text) = text {
        down["text"] = json!(text);
        down["unmodifiedText"] = json!(text);
    }
    let up = json!({
        "type": "keyUp", "key": name, "code": code, "windowsVirtualKeyCode": number,
        "modifiers": held,
    });
    vec![down, up]
}

fn button(button: Option<MouseButton>) -> &'static str {
    match button {
        Some(MouseButton::Left) => "left",
        Some(MouseButton::Right) => "right",
        Some(MouseButton::Middle) => "middle",
        None => "none",
    }
}

/// What `Input.dispatchMouseEvent` takes for the mouse at `x`, `y`: `kind` with `pressed`, as
/// `held` is held, the `clicks`th click.
pub(super) fn pointer(
    kind: &str,
    (x, y): (f64, f64),
    pressed: Option<MouseButton>,
    held: Option<MouseButton>,
    clicks: u32,
    modifiers: u32,
) -> Value {
    let buttons = match held {
        Some(MouseButton::Left) => 1,
        Some(MouseButton::Right) => 2,
        Some(MouseButton::Middle) => 4,
        None => 0,
    };
    json!({
        "type": kind, "x": x, "y": y, "button": button(pressed), "buttons": buttons,
        "clickCount": clicks, "modifiers": modifiers,
    })
}

/// A page of the pane's, the frame it shows, and the one that came after.
struct Layer {
    page: Page,
    png: Option<Png>,
    next: Option<Png>,
    /// Whether the last frame was drawn, and acked: Chrome sends the next once it is.
    drawn: bool,
    acked: bool,
}

impl Layer {
    fn new(page: Page) -> Layer {
        Layer {
            page,
            png: None,
            next: None,
            drawn: true,
            acked: true,
        }
    }

    /// Asks for the next frame, once this one's drawn.
    fn ack(&mut self, chrome: &Chrome) {
        if self.drawn && !self.acked {
            chrome.ack(&self.page);
            self.acked = true;
        }
    }
}

pub struct Web {
    /// The page's address, as it was last, to open it again.
    url: String,
    /// The page, then the pages it opened, as pop-ups, the last on top.
    layers: Vec<Layer>,
    /// The Chrome they're in, and the zoom it draws at.
    chrome: u64,
    zoom: f64,
    /// Why there's no page: Chrome's not running, or the page closed or crashed.
    why: Option<String>,
    /// The address being typed, while it is.
    address: Option<LineInput>,
    /// The page's question, and the answer typed to a prompt.
    dialog: Option<(Dialog, LineInput)>,
    /// The size, in CSS pixels, the page was last given, and which page.
    sized: Option<(String, (u32, u32))>,
    /// Where the address and the page were drawn, and a cell's size in pixels.
    bar: Rect,
    page: Rect,
    cell: (u16, u16),
    /// The last press, for double clicks: when, where, its button and its count.
    press: Option<(Instant, (f64, f64), MouseButton, u32)>,
    held: Option<MouseButton>,
    /// When the user last did something to the page, or it changed.
    touched: Instant,
}

impl Web {
    pub fn open(saved: &Value) -> Result<Web, String> {
        let url = match saved["url"].as_str() {
            Some(url) => address(url)?,
            None => BLANK.into(),
        };
        Ok(Web {
            address: (url == BLANK).then(LineInput::default),
            url,
            layers: Vec::new(),
            chrome: 0,
            zoom: 1.0,
            why: None,
            dialog: None,
            sized: None,
            bar: Rect::default(),
            page: Rect::default(),
            cell: (1, 1),
            press: None,
            held: None,
            touched: Instant::now(),
        })
    }

    /// The Chrome its pages are in, while it runs.
    fn chrome<'a>(&self, shared: &'a Shared) -> Option<&'a Chrome> {
        match &shared.browser {
            Browser::On(chrome) if chrome.id == self.chrome && !chrome.ended() => Some(chrome),
            _ => None,
        }
    }

    /// The page shown and its Chrome.
    fn shown<'a>(&'a self, shared: &'a Shared) -> Option<(&'a Page, &'a Chrome)> {
        Some((&self.layers.last()?.page, self.chrome(shared)?))
    }

    /// The address of the page shown.
    fn shown_url(&self) -> String {
        let heard = self
            .layers
            .last()
            .map(|layer| layer.page.heard().url.clone());
        heard
            .filter(|url| !url.is_empty() && url != BLANK)
            .unwrap_or_else(|| self.url.clone())
    }

    /// Lets go of its pages: Chrome closes them.
    fn forget(&mut self) {
        self.layers.clear();
        (self.dialog, self.sized) = (None, None);
    }

    /// Opens the page again, as Chrome does once the next look starts it.
    fn retry(&mut self, shared: &mut Shared) {
        shared.browser.retry();
        self.forget();
        self.why = None;
    }

    /// The page's question, as the one on top asks it now.
    fn ask_again(&mut self) {
        let now = (self.layers.last()).and_then(|layer| layer.page.heard().dialog.clone());
        if now.as_ref() != self.dialog.as_ref().map(|(dialog, _)| dialog) {
            self.dialog = now.map(|dialog| {
                let input = LineInput::selected(&dialog.default);
                (dialog, input)
            });
        }
    }

    fn go(&mut self, typed: &str, shared: &mut Shared) -> Cmd {
        let url = match address(typed) {
            Ok(url) => url,
            Err(why) => return Cmd::Say(why),
        };
        self.address = None;
        match self.shown(shared) {
            Some((page, chrome)) => chrome.send(page, "Page.navigate", json!({"url": url})),
            None => {
                self.url = url;
                self.retry(shared);
            }
        }
        Cmd::None
    }

    fn run(&self, script: &str, shared: &Shared) {
        if let Some((page, chrome)) = self.shown(shared) {
            chrome.send(page, "Runtime.evaluate", json!({"expression": script}));
        }
    }

    /// Pages drawn at another zoom: Chrome draws at one zoom, so it starts again at the new one,
    /// and the project's pages open again.
    fn zoom(&mut self, closer: Option<bool>, shared: &mut Shared) -> Cmd {
        let zoom = closer.map_or(1.0, |closer| browser::step(self.zoom, closer));
        if zoom == self.zoom {
            return Cmd::None;
        }
        if let Err(why) = browser::set_zoom(&shared.root, zoom) {
            return Cmd::Say(format!("Can't keep the zoom: {why}"));
        }
        self.zoom = zoom;
        shared.browser.restart();
        Cmd::Say(format!("The pages open again at {:.0}%.", zoom * 100.0))
    }

    /// Sends `key` to the page, after copying what's selected for Ctrl+C and Ctrl+X.
    fn type_key(&self, key: KeyEvent, shared: &Shared) {
        let Some((page, chrome)) = self.shown(shared) else {
            return;
        };
        let copies = matches!(key.code, KeyCode::Char('c' | 'x'));
        if copies && key.modifiers == KeyModifiers::CONTROL {
            let tx = shared.tx.clone();
            let params = json!({"expression": SELECTION, "returnByValue": true});
            // Asked first: Chrome answers in order, before the key cuts it.
            chrome.ask(page, "Runtime.evaluate", params, move |answer| {
                let text = answer
                    .ok()
                    .and_then(|answer| answer["result"]["value"].as_str().map(str::to_owned));
                if let Some(text) = text.filter(|text| !text.is_empty()) {
                    let _ = tx.send(Event::Copy(text));
                }
            });
        }
        for event in key_events(key) {
            chrome.send(page, "Input.dispatchKeyEvent", event);
        }
    }

    fn answer(&mut self, key: KeyEvent, shared: &Shared) {
        let Some((dialog, input)) = &mut self.dialog else {
            return;
        };
        match key.code {
            KeyCode::Enter | KeyCode::Esc => {
                let params = json!({
                    "accept": key.code == KeyCode::Enter, "promptText": input.text(),
                });
                self.dialog = None;
                if let Some((page, chrome)) = self.shown(shared) {
                    chrome.send(page, "Page.handleJavaScriptDialog", params);
                }
            }
            _ if dialog.kind == "prompt" => drop(input.edit_key(key)),
            _ => {}
        }
    }

    /// Frames as fast as they're drawn, for a while.
    fn touch(&mut self, shared: &Shared) {
        self.touched = Instant::now();
        if let (Some(chrome), Some(layer)) = (self.chrome(shared), self.layers.last_mut()) {
            layer.ack(chrome);
        }
    }

    /// Where on the page the mouse is, in CSS pixels, from the pointer's pixels where the
    /// terminal says them, or else its cell's middle. Outside the page, none, or the nearest
    /// point on it when `clamp`, as a drag that ends outside still ends.
    fn point(
        &self,
        mouse: MouseEvent,
        pixels: Option<(u32, u32)>,
        clamp: bool,
    ) -> Option<(f64, f64)> {
        let (width, height) = (u32::from(self.cell.0), u32::from(self.cell.1));
        let (x, y) = pixels.unwrap_or((
            u32::from(mouse.column) * width + width / 2,
            u32::from(mouse.row) * height + height / 2,
        ));
        let (left, top) = (
            u32::from(self.page.x) * width,
            u32::from(self.page.y) * height,
        );
        let (right, bottom) = (
            left + u32::from(self.page.width) * width,
            top + u32::from(self.page.height) * height,
        );
        if self.page.is_empty() {
            return None;
        }
        let inside = (left..right).contains(&x) && (top..bottom).contains(&y);
        if !inside && !clamp {
            return None;
        }
        let (x, y) = (x.clamp(left, right - 1), y.clamp(top, bottom - 1));
        Some((
            f64::from(x - left) / self.zoom,
            f64::from(y - top) / self.zoom,
        ))
    }

    fn draw_bar(&mut self, frame: &mut Frame, area: Rect, focused: bool) {
        let muted = Style::new().fg(MUTED);
        if let Some((dialog, input)) = &self.dialog {
            let asks = match dialog.kind.as_str() {
                "alert" => "says",
                "beforeunload" => "asks to leave it",
                _ => "asks",
            };
            let mut line = Line::from(vec![
                Span::styled(format!("The page {asks}: "), Style::new().fg(FALL)),
                Span::raw(dialog.message.replace(['\r', '\n'], " ")),
                Span::styled("  ↵ OK  Esc cancel", muted),
            ]);
            if dialog.kind == "prompt" {
                let used = line.width() as u16 + 2;
                let [_, typed] =
                    Layout::horizontal([Constraint::Length(used), Constraint::Fill(1)]).areas(area);
                line.spans.push(Span::raw("  "));
                frame.render_widget(Paragraph::new(line), area);
                return input.draw(frame, typed);
            }
            return frame.render_widget(Paragraph::new(line), area);
        }
        let [lead, rest] =
            Layout::horizontal([Constraint::Length(2), Constraint::Fill(1)]).areas(area);
        frame.render_widget(
            Span::styled("› ", Style::new().fg(crate::theme::accent())),
            lead,
        );
        if let Some(input) = &self.address {
            if input.text().is_empty() {
                let hint = Span::styled("Type an address, or what to search for", muted);
                frame.render_widget(hint, rest);
                if focused {
                    frame.set_cursor_position((rest.x, rest.y));
                }
                return;
            }
            return input.draw(frame, rest);
        }
        let mut line = Line::default();
        if self.layers.len() > 1 {
            line.spans.push(Span::styled(
                "pop-up  ",
                Style::new().add_modifier(Modifier::BOLD),
            ));
        }
        line.spans.push(Span::styled(self.shown_url(), muted));
        if self.zoom != 1.0 {
            line.spans
                .push(Span::styled(format!("  {:.0}%", self.zoom * 100.0), muted));
        }
        frame.render_widget(Paragraph::new(line), rest);
    }
}

impl View for Web {
    fn key(&self) -> &'static str {
        "browser"
    }

    fn title(&self, _: &Shared) -> String {
        let title = (self.layers.last()).map(|layer| layer.page.heard().title.clone());
        match title.filter(|title| !title.is_empty()) {
            Some(title) => title,
            None if self.url == BLANK => "Browser".into(),
            None => host(&self.url).to_owned(),
        }
    }

    fn actions(&self) -> &'static [Action] {
        match (media::pixels(), self.layers.len() > 1) {
            (false, _) => &[],
            (true, false) => ACTIONS,
            (true, true) => POPUP_ACTIONS,
        }
    }

    fn hints(&self, _: &Shared) -> Option<&'static str> {
        if !media::pixels() {
            return None;
        }
        Some(match (&self.dialog, &self.address) {
            (Some(_), _) => "↵ answers OK · Esc cancels",
            (None, Some(_)) => "type an address or a search · ↵ go · Esc back to the page",
            (None, None) => {
                "keys go to the page · Ctrl+L address · Alt+. Alt+, zoom, Alt+0 its own · \
                 Ctrl+C copies · Ctrl+Shift+V pastes"
            }
        })
    }

    fn on_key(&mut self, key: KeyEvent, shared: &mut Shared) -> Cmd {
        if !media::pixels() {
            return Cmd::None;
        }
        self.touch(shared);
        if self.dialog.is_some() {
            self.answer(key, shared);
            return Cmd::None;
        }
        if let Some(input) = &mut self.address {
            match key.code {
                KeyCode::Enter => {
                    let typed = input.text().to_owned();
                    return self.go(&typed, shared);
                }
                // Back to the page, unless there's none to go back to.
                KeyCode::Esc if self.url != BLANK || !self.layers.is_empty() => {
                    self.address = None;
                }
                _ => drop(input.edit_key(key)),
            }
            return Cmd::None;
        }
        let plain = key.modifiers.is_empty();
        let alt = key.modifiers.contains(KeyModifiers::ALT)
            && !key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::F(6) if plain => self.address = Some(LineInput::selected(&self.shown_url())),
            KeyCode::Char('l') if key.modifiers == KeyModifiers::CONTROL => {
                self.address = Some(LineInput::selected(&self.shown_url()));
            }
            KeyCode::F(5) | KeyCode::Enter if plain && self.why.is_some() => self.retry(shared),
            KeyCode::F(5) if plain => {
                if let Some((page, chrome)) = self.shown(shared) {
                    chrome.send(page, "Page.reload", json!({}));
                }
            }
            KeyCode::F(7) if plain => self.run("history.back()", shared),
            KeyCode::F(8) if plain => self.run("history.forward()", shared),
            KeyCode::F(9) if plain => {
                let url = self.shown_url();
                self.forget();
                shared.browser.window(&shared.root, &url, &shared.tx);
            }
            KeyCode::F(4) if plain && self.layers.len() > 1 => {
                self.layers.pop();
                (self.sized, self.dialog) = (None, None);
                self.ask_again();
            }
            // Alt+- splits the pane: zoom is on , and ., under < and >.
            KeyCode::Char('.' | '=' | '+') if alt => return self.zoom(Some(true), shared),
            KeyCode::Char(',') if alt => return self.zoom(Some(false), shared),
            KeyCode::Char('0') if alt => return self.zoom(None, shared),
            _ => self.type_key(key, shared),
        }
        Cmd::None
    }

    fn on_paste(&mut self, text: &str, shared: &mut Shared) {
        self.touch(shared);
        match (&mut self.address, &mut self.dialog) {
            (_, Some((dialog, input))) if dialog.kind == "prompt" => input.insert(text),
            (_, Some(_)) => {}
            (Some(input), None) => input.insert(text),
            (None, None) => {
                if let Some((page, chrome)) = self.shown(shared) {
                    chrome.send(page, "Input.insertText", json!({"text": text}));
                }
            }
        }
    }

    fn on_mouse(&mut self, mouse: MouseEvent, shared: &mut Shared) -> Cmd {
        if !media::pixels() {
            return Cmd::None;
        }
        self.touch(shared);
        let on_bar = self.bar.contains((mouse.column, mouse.row).into());
        if mouse.kind == MouseEventKind::Down(MouseButton::Left) && on_bar {
            if self.dialog.is_none() && self.address.is_none() {
                self.address = Some(LineInput::selected(&self.shown_url()));
            }
            return Cmd::None;
        }
        let ends = matches!(mouse.kind, MouseEventKind::Up(_) | MouseEventKind::Drag(_));
        let Some(at) = self.point(mouse, shared.pointer, ends) else {
            return Cmd::None;
        };
        let held = modifiers(mouse.modifiers);
        let event = match mouse.kind {
            MouseEventKind::Down(pressed) => {
                self.address = None;
                let clicks = match self.press {
                    Some((when, from, before, clicks))
                        if before == pressed
                            && when.elapsed() < CLICKS
                            && (from.0 - at.0).abs() <= NEAR
                            && (from.1 - at.1).abs() <= NEAR =>
                    {
                        clicks % 3 + 1
                    }
                    _ => 1,
                };
                self.press = Some((Instant::now(), at, pressed, clicks));
                self.held = Some(pressed);
                pointer(
                    "mousePressed",
                    at,
                    Some(pressed),
                    Some(pressed),
                    clicks,
                    held,
                )
            }
            MouseEventKind::Up(pressed) => {
                self.held = None;
                let clicks = self.press.map_or(1, |press| press.3);
                pointer("mouseReleased", at, Some(pressed), None, clicks, held)
            }
            MouseEventKind::Drag(pressed) => {
                pointer("mouseMoved", at, Some(pressed), Some(pressed), 0, held)
            }
            MouseEventKind::Moved => pointer("mouseMoved", at, None, self.held, 0, held),
            wheel => {
                let (x, y) = match wheel {
                    MouseEventKind::ScrollUp => (0.0, -WHEEL),
                    MouseEventKind::ScrollDown => (0.0, WHEEL),
                    MouseEventKind::ScrollLeft => (-WHEEL, 0.0),
                    _ => (WHEEL, 0.0),
                };
                // Shift turns the wheel sideways, as in Chrome.
                let (x, y) = match mouse.modifiers.contains(KeyModifiers::SHIFT) {
                    true => (y, x),
                    false => (x, y),
                };
                let mut event = pointer("mouseWheel", at, None, self.held, 0, held);
                (event["deltaX"], event["deltaY"]) = (json!(x), json!(y));
                event
            }
        };
        if let Some((page, chrome)) = self.shown(shared) {
            chrome.send(page, "Input.dispatchMouseEvent", event);
        }
        Cmd::None
    }

    fn tend(&mut self, shared: &mut Shared) -> bool {
        if !media::pixels() {
            return false;
        }
        let chrome = match shared.browser.get(&shared.root, &shared.tx) {
            Ok(chrome) => chrome,
            Err(why) => {
                let changed = self.why.as_ref() != Some(&why);
                if changed {
                    self.forget();
                    (self.why, self.chrome) = (Some(why), 0);
                }
                return changed;
            }
        };
        let mut changed = false;
        if self.chrome != chrome.id {
            (self.chrome, self.zoom) = (chrome.id, chrome.zoom);
            self.forget();
            (self.why, changed) = (None, true);
        }
        if self.layers.is_empty() && self.why.is_none() {
            self.layers.push(Layer::new(chrome.open(&self.url)));
            (self.touched, changed) = (Instant::now(), true);
        }
        let mut at = 0;
        while at < self.layers.len() {
            let layer = &mut self.layers[at];
            let Some(mut heard) = layer.page.news() else {
                at += 1;
                continue;
            };
            changed = true;
            // Not the blank page it's opened on, before it goes to its own.
            if at == 0 && allowed(&heard.url) && heard.url != BLANK && heard.url != self.url {
                self.url.clone_from(&heard.url);
                self.touched = Instant::now();
            }
            if let Some(frame) = heard.frame.take() {
                layer.next = Png::new(&frame.png, (frame.width, frame.height));
                (layer.drawn, layer.acked) = (false, false);
            }
            let opened = std::mem::take(&mut heard.opened);
            let gone = heard.gone.take();
            drop(heard);
            if let Some(why) = gone {
                // It goes, and the pages it opened.
                self.layers.truncate(at);
                self.sized = None;
                if at == 0 {
                    self.why = Some(why);
                }
                break;
            }
            if !opened.is_empty() {
                self.sized = None;
                (self.layers).extend(opened.into_iter().map(Layer::new));
                self.touched = Instant::now();
            }
            at += 1;
        }
        self.ask_again();
        // Quiet: the next frame, at most one a tick.
        if let Some(layer) = self.layers.last_mut() {
            layer.ack(chrome);
        }
        changed
    }

    fn saved(&self, _: &Shared) -> Value {
        json!({"url": self.url})
    }

    fn close(&mut self, shared: &mut Shared) -> Value {
        self.forget();
        self.saved(shared)
    }

    fn shows(&self, saved: &Value) -> bool {
        (saved["url"].as_str()).is_none_or(|url| address(url).is_ok_and(|url| url == self.url))
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, focused: bool, shared: &mut Shared) {
        (self.bar, self.page) = (Rect::default(), Rect::default());
        if !media::pixels() {
            return hint(frame, area, NO_PICTURES);
        }
        let [bar, page] =
            Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(area);
        self.bar = bar;
        self.draw_bar(frame, bar, focused);
        if let Some(why) = &self.why {
            let lines = vec![
                Line::styled(why.clone(), Style::new().fg(FALL)),
                Line::default(),
                Line::styled("Enter tries again.", Style::new().fg(MUTED)),
            ];
            let text = Paragraph::new(lines).wrap(Wrap { trim: false });
            return frame.render_widget(text, page);
        }
        self.page = page;
        self.cell = media::cell_size();
        let Some(chrome) = self.chrome(shared) else {
            return;
        };
        let pixels = (
            f64::from(page.width) * f64::from(self.cell.0),
            f64::from(page.height) * f64::from(self.cell.1),
        );
        let size = (
            ((pixels.0 / self.zoom).floor() as u32).max(1),
            ((pixels.1 / self.zoom).floor() as u32).max(1),
        );
        let Some(layer) = self.layers.last_mut() else {
            return;
        };
        if let Some(session) = layer.page.session() {
            let sized = Some((session.to_owned(), size));
            if self.sized != sized {
                let params = json!({
                    "width": size.0, "height": size.1, "deviceScaleFactor": 0, "mobile": false,
                });
                chrome.send(&layer.page, "Emulation.setDeviceMetricsOverride", params);
                self.sized = sized;
            }
        }
        // Under a popup, the frame shown stays, and Chrome waits for the popup to go.
        if layer.next.is_some() && !page.intersects(shared.covered) {
            layer.png = layer.next.take();
        }
        match &mut layer.png {
            Some(png) => png.draw(frame, page),
            None => {
                let opening =
                    Span::styled(format!("Opening {}…", self.url), Style::new().fg(MUTED));
                frame.render_widget(opening, page);
            }
        }
        if layer.next.is_none() {
            layer.drawn = true;
            if self.touched.elapsed() < LIVELY {
                layer.ack(chrome);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_typed_in_the_address_goes_to_the_web_or_a_search() {
        for (typed, url) in [
            ("", "about:blank"),
            ("https://example.com/a?b", "https://example.com/a?b"),
            ("HTTP://Example.com", "HTTP://Example.com"),
            ("example.com", "https://example.com"),
            (
                "news.ycombinator.com/item?id=1",
                "https://news.ycombinator.com/item?id=1",
            ),
            ("localhost:3000", "http://localhost:3000"),
            ("app.localhost/x", "http://app.localhost/x"),
            ("127.0.0.1:8080/", "http://127.0.0.1:8080/"),
            ("192.168.1.10", "http://192.168.1.10"),
            ("[::1]:5173", "http://[::1]:5173"),
            ("rust ownership", "https://duckduckgo.com/?q=rust+ownership"),
            ("SPY", "https://duckduckgo.com/?q=SPY"),
            ("what is 2+2?", "https://duckduckgo.com/?q=what+is+2%2B2%3F"),
            ("note: a b", "https://duckduckgo.com/?q=note%3A+a+b"),
        ] {
            assert_eq!(address(typed).as_deref(), Ok(url), "{typed:?}");
        }
        for typed in [
            "javascript:alert(1)",
            "JavaScript:void(0)",
            "file:///etc/passwd",
            "data:text/html,hi",
            "chrome://settings",
            "view-source:https://example.com",
            "mailto:a@b.c",
        ] {
            assert_eq!(address(typed), Err(REFUSED.into()), "{typed:?}");
        }
        assert!(allowed("about:blank") && allowed("https://a.b") && !allowed("data:,x"));
    }

    #[test]
    fn keys_reach_the_page_as_chrome_has_them() {
        let key = |code, modifiers| key_events(KeyEvent::new(code, modifiers));
        let none = KeyModifiers::NONE;
        let a = key(KeyCode::Char('a'), none);
        assert_eq!(a.len(), 2, "pressed, then let go");
        assert_eq!(
            a[0],
            json!({"type": "keyDown", "key": "a", "code": "KeyA", "windowsVirtualKeyCode": 65,
                   "modifiers": 0, "text": "a", "unmodifiedText": "a"})
        );
        assert_eq!(a[1]["type"], "keyUp");
        let capital = key(KeyCode::Char('A'), KeyModifiers::SHIFT);
        assert_eq!(
            (&capital[0]["text"], &capital[0]["modifiers"]),
            (&json!("A"), &json!(8))
        );
        // A shortcut types nothing: the page does what it does.
        let all = key(KeyCode::Char('a'), KeyModifiers::CONTROL);
        assert_eq!(all[0]["type"], "rawKeyDown");
        assert!(all[0].get("text").is_none());
        assert_eq!(all[0]["modifiers"], 2);
        let enter = key(KeyCode::Enter, none);
        assert_eq!(
            (&enter[0]["key"], &enter[0]["text"]),
            (&json!("Enter"), &json!("\r"))
        );
        let back = key(KeyCode::BackTab, KeyModifiers::SHIFT);
        assert_eq!(
            (&back[0]["key"], &back[0]["modifiers"]),
            (&json!("Tab"), &json!(8))
        );
        assert_eq!(key(KeyCode::Left, none)[0]["windowsVirtualKeyCode"], 37);
        assert_eq!(key(KeyCode::F(12), none)[0]["code"], "F12");
        assert_eq!(
            key(KeyCode::Char('!'), KeyModifiers::SHIFT)[0]["code"],
            "Digit1"
        );
        assert_eq!(
            key(KeyCode::Char('?'), KeyModifiers::SHIFT)[0]["code"],
            "Slash"
        );
        assert_eq!(key(KeyCode::Char('é'), none)[0]["text"], "é");
        assert!(key(KeyCode::CapsLock, none).is_empty());
        let mods = KeyModifiers::ALT | KeyModifiers::CONTROL | KeyModifiers::SHIFT;
        assert_eq!(modifiers(mods | KeyModifiers::SUPER), 15);
    }

    #[test]
    fn the_mouse_lands_where_it_points_on_the_page_at_any_zoom() {
        let mut web = Web::open(&json!({"url": "https://example.com"})).unwrap();
        // A page from the 3rd column and the 2nd row, 10 by 5 cells of 8 by 16 pixels.
        (web.page, web.cell) = (Rect::new(2, 1, 10, 5), (8, 16));
        let mouse = |column, row| MouseEvent {
            kind: MouseEventKind::Moved,
            column,
            row,
            modifiers: KeyModifiers::NONE,
        };
        assert_eq!(
            web.point(mouse(2, 1), Some((16, 16)), false),
            Some((0.0, 0.0))
        );
        assert_eq!(
            web.point(mouse(3, 2), Some((29, 37)), false),
            Some((13.0, 21.0))
        );
        // Without the pixels, the cell's middle.
        assert_eq!(web.point(mouse(3, 2), None, false), Some((12.0, 24.0)));
        assert_eq!(web.point(mouse(0, 0), Some((3, 3)), false), None, "outside");
        assert_eq!(
            web.point(mouse(20, 9), Some((500, 500)), true),
            Some((79.0, 79.0)),
            "a drag that leaves ends at the edge"
        );
        web.zoom = 2.0;
        assert_eq!(
            web.point(mouse(3, 2), Some((30, 40)), false),
            Some((7.0, 12.0))
        );
    }

    #[test]
    fn a_page_reopens_only_where_it_may() {
        let web = Web::open(&json!({"url": "example.com"})).unwrap();
        assert_eq!(web.url, "https://example.com");
        assert!(web.shows(&json!({"url": "https://example.com"})));
        assert!(web.shows(&json!({})));
        assert!(!web.shows(&json!({"url": "https://example.org"})));
        assert!(Web::open(&json!({"url": "javascript:alert(1)"})).is_err());
        let fresh = Web::open(&json!({})).unwrap();
        assert!(fresh.address.is_some(), "a new pane asks where to go");
        assert_eq!(host("https://a.b.c:8/x?y"), "a.b.c:8");
    }
}
