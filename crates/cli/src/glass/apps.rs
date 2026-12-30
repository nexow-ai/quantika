//! The programs behind some of the glass screen's panels: terminals and coding agents, vpn-cli and
//! email-cli, and WhatsApp's bridge. A program draws in a terminal here, as in the terminal's own
//! panes, and the page is told the rows that changed, each as runs of text that look the same.
//! Only what the user types and presses in the page gets to them.

use std::collections::HashMap;
use std::path::Path;
use std::process::Child;
use std::sync::mpsc::SyncSender;

use base64ct::{Base64, Encoding};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use portable_pty::CommandBuilder;
use quantika_data::os;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::style::{Color, Modifier};
use ratatui::text::Span;
use serde_json::{Value, json};

use super::own::Site;
use crate::app::Event;
use crate::claude;
use crate::panes::companion::{self, Cli};
use crate::panes::whatsapp::{self, Bridge};
use crate::term::{Kind, Status, Terminals};

/// The most columns and rows a panel's terminal has.
const MOST: (u16, u16) = (400, 160);
/// What a terminal's first sixteen colors are, and the colors of its text and behind it.
const ANSI: [u32; 16] = [
    0x1b2230, 0xf2576b, 0x2fc48d, 0xe0b04c, 0x6ea8fe, 0xb48ef5, 0x43c3d6, 0xc9d1e0, 0x626b80,
    0xff7d8d, 0x5fe0ae, 0xf5cf7c, 0x9cc4ff, 0xcfb3ff, 0x7fe0ee, 0xffffff,
];
const TEXT: u32 = 0xe4e8f1;
const BACK: u32 = 0x10151e;
/// The largest file that's sent from the page.
const FILE: usize = 16 << 20;

/// A program in a panel's terminal, and what the page has of it.
struct Shown {
    /// The panel it's in.
    of: String,
    /// Columns and rows, once the page has said how many fit.
    size: Option<(u16, u16)>,
    rows: Vec<String>,
    cursor: Value,
    changed: bool,
    ended: bool,
}

pub struct Apps {
    pub terms: Terminals,
    /// The web, in the Browser's panel.
    pub site: Site,
    shown: HashMap<u64, Shown>,
    tx: SyncSender<Event>,
    bridge: Option<Bridge>,
    /// What WhatsApp's bridge last said of each thing.
    chats: serde_json::Map<String, Value>,
    /// The voice message playing.
    playing: Option<Child>,
}

impl Drop for Apps {
    fn drop(&mut self) {
        self.hush();
    }
}

impl Apps {
    pub fn new(root: &Path, tx: SyncSender<Event>) -> Apps {
        let mut chats = serde_json::Map::new();
        chats.insert("linked".into(), json!(whatsapp::linked()));
        Apps {
            terms: Terminals::new(root.to_owned(), tx.clone()),
            site: Site::new(root, tx.clone()),
            shown: HashMap::new(),
            tx,
            bridge: None,
            chats,
            playing: None,
        }
    }

    /// The page is another now, which has nothing of them yet.
    pub fn forget(&mut self) {
        for shown in self.shown.values_mut() {
            (shown.rows, shown.cursor) = (Vec::new(), Value::Null);
            shown.changed = true;
        }
        self.site.forget();
    }

    fn keep(&mut self, number: u64, of: &str) {
        self.shown.insert(
            number,
            Shown {
                of: of.to_owned(),
                size: None,
                rows: Vec::new(),
                cursor: Value::Null,
                changed: true,
                ended: false,
            },
        );
    }

    /// Starts what the user asked for in the panel `of`: a shell, a coding agent, or what
    /// vpn-cli or email-cli does with the words given, or its installer.
    pub fn start(&mut self, asked: &Value) -> Result<(), String> {
        let word = |key: &str| asked[key].as_str().filter(|word| !word.is_empty());
        let of = word("of").unwrap_or_default();
        let number = match of {
            "terminal" => self.terms.start(Kind::Shell, None, None)?,
            "agent" => {
                let program = word("program").unwrap_or("claude");
                let kind = std::iter::once(Kind::Claude)
                    .chain(claude::AGENTS.iter().map(Kind::Agent))
                    .find(|kind| kind.name() == program)
                    .ok_or("no such agent")?;
                self.terms.start(kind, word("session"), word("prompt"))?
            }
            // The key of a broker's or an exchange's account, asked for in the terminal.
            "portfolio" => {
                let venue = word("venue").ok_or("which venue?")?;
                let which = match asked["real"] == true {
                    true => "live",
                    false => "test",
                };
                let program = std::env::current_exe().map_err(|err| err.to_string())?;
                let mut command = CommandBuilder::new(program);
                let name = format!("{venue}-{which}");
                command.args(["keys", "set", &name, "--venue", venue, "--use", which]);
                return self.launch(of, command);
            }
            _ => {
                let cli = Cli::of(of).ok_or("nothing to start there")?;
                let words = asked["words"].as_array().into_iter().flatten();
                let words: Vec<String> = words
                    .filter_map(|word| word.as_str().map(str::to_owned))
                    .collect();
                return self.run(cli, &words, asked["install"] == true);
            }
        };
        self.keep(number, of);
        Ok(())
    }

    /// Runs `cli`'s program with `words` in its panel, or its installer.
    pub fn run(
        &mut self,
        cli: &'static Cli,
        words: &[String],
        install: bool,
    ) -> Result<(), String> {
        let path = companion::path_of(&self.terms.env);
        let mut command = match install {
            true => {
                let words = os::shell(cli.install).into_iter().map(Into::into);
                CommandBuilder::from_argv(words.collect())
            }
            false => {
                let mut command = CommandBuilder::new(cli.found(&path)?);
                command.args(words);
                command
            }
        };
        command.env("PATH", path);
        self.launch(cli.key, command)
    }

    /// Runs `command` in the panel `of`, which shows what it said once it ends.
    fn launch(&mut self, of: &str, command: CommandBuilder) -> Result<(), String> {
        let number = self.terms.run(command)?;
        // The one before it that ended has been read.
        let old: Vec<u64> = (self.shown.iter())
            .filter(|(_, shown)| shown.of == of && shown.ended)
            .map(|(number, _)| *number)
            .collect();
        old.into_iter().for_each(|number| self.end(number));
        self.keep(number, of);
        Ok(())
    }

    pub fn end(&mut self, number: u64) {
        self.terms.close(number);
        self.shown.remove(&number);
    }

    /// Takes what came from a program or the bridge. Returns whether it was theirs.
    pub fn on_event(&mut self, event: Event) -> bool {
        match event {
            Event::PtyOutput { id, bytes } => {
                self.terms.on_output(id, &bytes);
                if let Some(number) = self.terms.number_of(id)
                    && let Some(shown) = self.shown.get_mut(&number)
                {
                    shown.changed = true;
                }
            }
            Event::PtyExit { id } => {
                let Some(number) = self.terms.on_exit(id) else {
                    return true;
                };
                // What a shell or an agent said last goes with it, as they were told to end.
                match self.shown.get_mut(&number) {
                    Some(shown) if !["terminal", "agent"].contains(&&*shown.of) => {
                        shown.ended = true;
                    }
                    _ => self.end(number),
                }
            }
            Event::Wake => {
                self.hear();
                self.site.look();
            }
            _ => return false,
        }
        true
    }

    /// What the user did in the page: typed, pasted, turned the wheel, pressed, or gave it another
    /// size.
    pub fn on_touch(&mut self, act: &str, touched: &Value) {
        let number = touched["n"].as_u64().unwrap_or_default();
        let at = |key: &str| touched[key].as_u64().unwrap_or_default().min(4096) as u16;
        let text = touched["text"].as_str().unwrap_or_default();
        if act == "close" {
            return self.end(number);
        }
        let (Some(shown), Some(term)) = (self.shown.get_mut(&number), self.terms.get_mut(number))
        else {
            return;
        };
        shown.changed = true;
        match act {
            "size" => {
                shown.size = Some((at("x").clamp(2, MOST.0), at("y").clamp(1, MOST.1)));
                (shown.rows, shown.cursor) = (Vec::new(), Value::Null);
            }
            "type" => {
                for c in text.chars().filter(|c| !c.is_control()) {
                    term.on_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
                }
            }
            "key" => {
                if let Some(key) = key(touched) {
                    term.on_key(key);
                }
            }
            "paste" => term.paste(text),
            "wheel" => term.wheel(touched["up"] == true, at("x"), at("y")),
            "press" => {
                if !term.click_install(at("x"), at("y"))
                    && let Some(url) = term.url_at(at("x"), at("y"))
                {
                    let _ = crate::term::open_url(&url);
                }
            }
            _ => {}
        }
    }

    /// The programs that run, for the page's lists.
    pub fn list(&self) -> Value {
        let programs = self.terms.programs();
        (programs.iter())
            .filter_map(|one| {
                let shown = self.shown.get(&one.number)?;
                let status = self.terms.get(one.number)?.status();
                Some(json!({"n": one.number, "of": shown.of, "title": one.title,
                "label": one.kind.label(), "program": one.kind.name(),
                "session": one.session, "ended": shown.ended,
                "status": match status {
                    Status::Idle => "idle",
                    Status::Working => "working",
                    Status::Blocked => "blocked",
                    Status::Done => "done",
                    Status::Error => "error",
                }}))
            })
            .collect()
    }

    /// What the page is to run to draw what changed in the programs whose panels are open.
    pub fn scripts(&mut self, open: &[String]) -> Vec<String> {
        let mut scripts = Vec::new();
        for (number, shown) in &mut self.shown {
            let Some((columns, rows)) = shown.size.filter(|_| shown.changed) else {
                continue;
            };
            let Some(term) = self.terms.get_mut(*number) else {
                continue;
            };
            if !open.contains(&shown.of) {
                continue;
            }
            shown.changed = false;
            let Ok(mut screen) = ratatui::Terminal::new(TestBackend::new(columns, rows));
            let mut cursor = Value::Null;
            let Ok(_) = screen.draw(|frame| term.draw(frame, frame.area(), true));
            if let Some((x, y)) = term.cursor() {
                cursor = json!([x.min(columns - 1), y.min(rows - 1)]);
            }
            let buffer = screen.backend().buffer();
            let mut changed = serde_json::Map::new();
            for y in 0..rows {
                let row = runs(buffer, y);
                let said = row.to_string();
                if shown.rows.get(usize::from(y)) != Some(&said) {
                    changed.insert(y.to_string(), row);
                    shown.rows.resize(usize::from(rows), String::new());
                    shown.rows[usize::from(y)] = said;
                }
            }
            if !changed.is_empty() || cursor != shown.cursor {
                shown.cursor = cursor.clone();
                let said =
                    json!({"of": shown.of, "rows": changed, "lines": rows, "cursor": cursor});
                scripts.push(format!("window.glass&&glass.term({number},{said})"));
            }
        }
        scripts
    }

    /// WhatsApp as far as its bridge has said.
    pub fn chats(&self) -> Value {
        let mut chats = self.chats.clone();
        chats.insert("on".into(), json!(self.bridge.is_some()));
        chats.into()
    }

    /// Takes what the bridge said since.
    fn hear(&mut self) {
        let Some((said, errors, ended)) = self.bridge.as_ref().and_then(Bridge::take) else {
            return;
        };
        for one in said {
            let Value::Object(one) = one else { continue };
            if let Some(notice) = one.get("notify").filter(|notice| notice.is_object()) {
                let of = |key: &str| notice[key].as_str().unwrap_or_default();
                if self.chats.get("chat") != Some(&notice["chat"]) {
                    crate::alerts::notify_as(
                        "WhatsApp",
                        &format!("{}: {}", of("name"), of("text")),
                    );
                }
            }
            if let Some(file) = one.get("view").and_then(Value::as_str) {
                let shown = match one.get("media").and_then(Value::as_str) {
                    Some("audio") => {
                        self.hush();
                        whatsapp::play(file).map(|child| self.playing = child)
                    }
                    _ => whatsapp::view(file),
                };
                if let Err(why) = shown {
                    self.chats.insert("error".into(), json!(why));
                }
                continue;
            }
            if one.contains_key("me") {
                self.chats.remove("qr");
                self.chats.remove("status");
                self.chats.insert("linked".into(), json!(true));
            }
            // Only the chat that's open: one said as another was opened is late.
            if one.contains_key("messages") && one.get("chat") != self.chats.get("chat") {
                continue;
            }
            let of_page = |key: &str| key != "notify";
            (self.chats).extend(one.into_iter().filter(|(key, _)| of_page(key)));
        }
        if let Some(Value::String(code)) = self.chats.get("qr")
            && let Some(squares) = squares(code)
        {
            self.chats.insert("qr".into(), squares);
        }
        if ended {
            self.bridge = None;
            let last = errors.last().cloned().unwrap_or_else(|| "It ended.".into());
            (self.chats.entry("stopped")).or_insert(json!(last));
            self.chats
                .insert("linked".into(), json!(whatsapp::linked()));
        }
    }

    fn hush(&mut self) {
        if let Some(mut playing) = self.playing.take() {
            let _ = playing.kill();
            let _ = playing.wait();
        }
    }

    /// What the user did in WhatsApp's panel.
    pub fn chat(&mut self, touched: &Value) -> Result<(), String> {
        let word = |key: &str| touched[key].as_str().unwrap_or_default();
        let act = word("act");
        self.chats.remove("error");
        if act == "start" {
            if self.bridge.is_none() {
                self.chats.retain(|key, _| key == "linked");
                self.bridge = Some(Bridge::start(&self.tx)?);
            }
            return Ok(());
        }
        let bridge = self.bridge.as_mut().ok_or("WhatsApp isn't connected")?;
        let id = word("id");
        let ask = match act {
            "open" => {
                self.chats.insert("chat".into(), json!(id));
                self.chats.insert("name".into(), touched["name"].clone());
                self.chats.remove("messages");
                bridge.ask(json!({"open": id}));
                json!({"read": id})
            }
            "leave" => {
                self.chats.remove("chat");
                json!({"open": null})
            }
            "read" => json!({"read": id}),
            "fetch" => json!({"fetch": id}),
            "view" => json!({"fetch": id, "view": true}),
            "logout" => json!({"logout": true}),
            "send" => {
                let file = match touched["file"].as_str() {
                    Some(bytes) => Some(save(word("called"), bytes)?),
                    None => None,
                };
                let text = word("text").trim();
                if text.is_empty() && file.is_none() {
                    return Ok(());
                }
                json!({"send": id, "text": text, "file": file})
            }
            _ => return Ok(()),
        };
        bridge.ask(ask);
        Ok(())
    }
}

/// Keeps a file the user gave the page, called `name`, for the bridge to send. Returns where.
fn save(name: &str, bytes: &str) -> Result<String, String> {
    let bytes = Base64::decode_vec(bytes).map_err(|_| "that file didn't come whole")?;
    if bytes.len() > FILE {
        return Err("Files of up to 16 MB go from here".into());
    }
    let name = Path::new(name).file_name().ok_or("that file has no name")?;
    let dir = whatsapp::folder().join("outbox");
    std::fs::create_dir_all(&dir).map_err(|err| err.to_string())?;
    let file = dir.join(name);
    std::fs::write(&file, bytes).map_err(|err| err.to_string())?;
    Ok(file.to_string_lossy().into_owned())
}

/// A QR code as rows of dark squares and light ones.
fn squares(code: &str) -> Option<Value> {
    let code = qrcode::QrCode::with_error_correction_level(code, qrcode::EcLevel::L).ok()?;
    let (width, colors) = (code.width(), code.to_colors());
    let rows = colors.chunks(width).map(|row| {
        let row = row.iter().map(|one| one.select('1', '0'));
        json!(row.collect::<String>())
    });
    Some(rows.collect())
}

/// A picture of WhatsApp's, for the page, which can't read files: only from its own folder.
pub fn photo(file: &str) -> Result<Value, String> {
    let gone = |_| "that picture is gone".to_owned();
    let folder = whatsapp::folder().canonicalize().map_err(gone)?;
    let file = Path::new(file).canonicalize().map_err(gone)?;
    if !file.starts_with(folder.join("media")) {
        return Err("that isn't a picture of WhatsApp's".into());
    }
    let bytes = std::fs::read(&file).map_err(gone)?;
    let kind = match &bytes[..] {
        [0xff, 0xd8, ..] => "jpeg",
        [0x89, b'P', b'N', b'G', ..] => "png",
        [b'G', b'I', b'F', ..] => "gif",
        [
            b'R',
            b'I',
            b'F',
            b'F',
            _,
            _,
            _,
            _,
            b'W',
            b'E',
            b'B',
            b'P',
            ..,
        ] => "webp",
        _ => return Err("that isn't a picture".into()),
    };
    if bytes.len() > FILE {
        return Err("that picture is too large".into());
    }
    let bytes = Base64::encode_string(&bytes);
    Ok(json!(format!("data:image/{kind};base64,{bytes}")))
}

/// The key the page says was pressed: what isn't text, or goes with Ctrl or Alt.
pub fn key(said: &Value) -> Option<KeyEvent> {
    let name = said["key"].as_str()?;
    let mut held = KeyModifiers::NONE;
    for (key, one) in [
        ("ctrl", KeyModifiers::CONTROL),
        ("alt", KeyModifiers::ALT),
        ("shift", KeyModifiers::SHIFT),
    ] {
        held.set(one, said[key] == true);
    }
    let code = match name {
        "Enter" => KeyCode::Enter,
        "Backspace" => KeyCode::Backspace,
        "Tab" if held.contains(KeyModifiers::SHIFT) => KeyCode::BackTab,
        "Tab" => KeyCode::Tab,
        "Escape" => KeyCode::Esc,
        "Delete" => KeyCode::Delete,
        "Insert" => KeyCode::Insert,
        "ArrowUp" => KeyCode::Up,
        "ArrowDown" => KeyCode::Down,
        "ArrowLeft" => KeyCode::Left,
        "ArrowRight" => KeyCode::Right,
        "Home" => KeyCode::Home,
        "End" => KeyCode::End,
        "PageUp" => KeyCode::PageUp,
        "PageDown" => KeyCode::PageDown,
        name => match (name.strip_prefix('F').and_then(|n| n.parse().ok()), name) {
            (Some(n @ 1..=24), _) => KeyCode::F(n),
            (_, one) => {
                let mut letters = one.chars();
                match (letters.next(), letters.next()) {
                    (Some(c), None) => KeyCode::Char(c),
                    _ => return None,
                }
            }
        },
    };
    Some(KeyEvent::new(code, held))
}

/// What a color is, or `None` for the terminal's own.
fn color(color: Color) -> Option<u32> {
    let ansi = |at: usize| Some(ANSI[at]);
    match color {
        Color::Reset => None,
        Color::Black => ansi(0),
        Color::Red => ansi(1),
        Color::Green => ansi(2),
        Color::Yellow => ansi(3),
        Color::Blue => ansi(4),
        Color::Magenta => ansi(5),
        Color::Cyan => ansi(6),
        Color::Gray => ansi(7),
        Color::DarkGray => ansi(8),
        Color::LightRed => ansi(9),
        Color::LightGreen => ansi(10),
        Color::LightYellow => ansi(11),
        Color::LightBlue => ansi(12),
        Color::LightMagenta => ansi(13),
        Color::LightCyan => ansi(14),
        Color::White => ansi(15),
        Color::Rgb(r, g, b) => Some(u32::from_be_bytes([0, r, g, b])),
        Color::Indexed(at @ 0..16) => ansi(usize::from(at)),
        // A cube of six steps of each, then grays.
        Color::Indexed(at @ 16..232) => {
            let step = |n: u8| if n == 0 { 0 } else { u32::from(n) * 40 + 55 };
            let at = at - 16;
            Some(step(at / 36) << 16 | step(at / 6 % 6) << 8 | step(at % 6))
        }
        Color::Indexed(at) => Some((u32::from(at - 232) * 10 + 8) * 0x01_01_01),
    }
}

/// Row `y` as runs of text that look the same: the text, its color, the one behind it, each
/// empty for the terminal's own, what else it is, as bits, and 1 for a sign two cells wide.
fn runs(buffer: &Buffer, y: u16) -> Value {
    let hex = |color: Option<u32>| color.map_or(String::new(), |color| format!("#{color:06x}"));
    let mut runs: Vec<(String, String, String, u8, u8)> = Vec::new();
    let mut x = 0;
    while x < buffer.area.width {
        let cell = &buffer[(x, y)];
        let wide = Span::raw(cell.symbol()).width() > 1;
        let (mut fg, mut bg) = (color(cell.fg), color(cell.bg));
        if cell.modifier.contains(Modifier::REVERSED) {
            (fg, bg) = (Some(bg.unwrap_or(BACK)), Some(fg.unwrap_or(TEXT)));
        }
        let is = [
            Modifier::BOLD,
            Modifier::DIM,
            Modifier::ITALIC,
            Modifier::UNDERLINED,
            Modifier::CROSSED_OUT,
        ];
        let is = (is.iter().enumerate())
            .filter(|(_, one)| cell.modifier.contains(**one))
            .fold(0, |all, (at, _)| all | 1 << at);
        let (fg, bg) = (hex(fg), hex(bg));
        match runs.last_mut() {
            Some(last) if !wide && last.4 == 0 && (&last.1, &last.2, last.3) == (&fg, &bg, is) => {
                last.0.push_str(cell.symbol());
            }
            _ => runs.push((cell.symbol().to_owned(), fg, bg, is, u8::from(wide))),
        }
        x += if wide { 2 } else { 1 };
    }
    if let Some(last) = runs.last_mut()
        && last.2.is_empty()
        && last.3 & 8 == 0
    {
        last.0.truncate(last.0.trim_end().len());
    }
    json!(runs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::layout::Rect;
    use ratatui::style::Style;

    #[test]
    fn a_row_is_told_as_runs_that_look_the_same() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 12, 1));
        buffer.set_string(0, 0, "ab", Style::new().fg(Color::Red));
        buffer.set_string(2, 0, "cd", Style::new().add_modifier(Modifier::BOLD));
        buffer.set_string(4, 0, "中", Style::new());
        buffer.set_string(6, 0, "x", Style::new().add_modifier(Modifier::REVERSED));
        let row = runs(&buffer, 0);
        assert_eq!(row[0], json!(["ab", "#f2576b", "", 0, 0]));
        assert_eq!(row[1], json!(["cd", "", "", 1, 0]));
        assert_eq!(row[2], json!(["中", "", "", 0, 1]));
        assert_eq!(row[3], json!(["x", "#10151e", "#e4e8f1", 0, 0]));
        // The empty cells after it say nothing.
        assert_eq!(row[4], json!(["", "", "", 0, 0]));
        assert_eq!(color(Color::Indexed(196)), Some(0xff_00_00));
        assert_eq!(color(Color::Indexed(255)), Some(0xee_ee_ee));
    }

    #[test]
    fn keys_of_the_page_are_the_terminal_s() {
        let said = |key: &str| super::key(&json!({"key": key, "ctrl": true}));
        assert_eq!(
            said("c"),
            Some(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL))
        );
        assert_eq!(said("F5").unwrap().code, KeyCode::F(5));
        assert_eq!(said("F").unwrap().code, KeyCode::Char('F'));
        assert_eq!(said("ArrowUp").unwrap().code, KeyCode::Up);
        // What only holds others down, or makes an accent, is no key.
        assert!(said("Shift").is_none() && said("Dead").is_none());
    }

    #[test]
    fn a_shell_s_screen_goes_to_the_page_once() {
        let (tx, events) = std::sync::mpsc::sync_channel(64);
        let mut apps = Apps::new(&std::env::temp_dir(), tx);
        // As the shell is typed to, so its echo isn't what it says.
        let types = match cfg!(windows) {
            true => "echo gl^ass",
            false => "echo gl''ass",
        };
        apps.start(&json!({"of": "terminal"})).unwrap();
        let number = apps.list()[0]["n"].as_u64().unwrap();
        apps.on_touch("size", &json!({"n": number, "x": 40, "y": 5}));
        apps.on_touch("type", &json!({"n": number, "text": types}));
        apps.on_touch("key", &json!({"n": number, "key": "Enter"}));
        let open = ["terminal".to_owned()];
        let mut said = String::new();
        while !said.contains("glass\"") {
            let event = events.recv_timeout(std::time::Duration::from_secs(10));
            assert!(apps.on_event(event.expect("the shell says something")));
            said = apps.scripts(&open).concat();
        }
        assert!(apps.scripts(&open).is_empty());
        // Another page has nothing of it yet.
        apps.forget();
        assert_eq!(apps.scripts(&open).len(), 1);
        apps.on_touch("close", &json!({"n": number}));
        assert_eq!(apps.list(), json!([]));
    }
}
