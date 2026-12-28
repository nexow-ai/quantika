//! WhatsApp: the user's chats, read and written here once their phone has linked Quantika as
//! one of its devices, by the QR code the pane shows. A bridge in Node, `whatsapp.mjs`, does the
//! talking, with Baileys: the pane runs it, and they say JSON lines to each other.

use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::{self, DirBuilder, Permissions};
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::SyncSender;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use image::{DynamicImage, GrayImage, Luma};
use qrcode::{EcLevel, QrCode};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Wrap};
use serde_json::{Value, json};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use super::{Action, Cmd, Shared, View, hint};
use crate::app::Event;
use crate::media::{self, Shown};
use crate::modal::LineInput;
use crate::theme::{self, FALL, MUTED};
use crate::ui;

const BRIDGE: &str = include_str!("whatsapp.mjs");

/// The lines it said as errors that are kept, the last, to say why it ended.
const SAID: usize = 4;

/// White modules around the QR code, for a phone to find its edges.
const QUIET: usize = 2;

/// The rows a photo or a video takes in a chat, and a sticker or a document's first page.
const PHOTO_ROWS: usize = 10;
const STICKER_ROWS: usize = 6;

/// How loud a voice message is, low to high.
const BARS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

/// Where the bridge, its library, the link to WhatsApp and the chats are: a folder only the
/// user opens, as the link reads and sends their messages.
pub fn folder() -> PathBuf {
    crate::session::config_path().with_file_name("whatsapp")
}

/// Whether a phone has linked Quantika: then the pane connects as it opens.
pub fn linked() -> bool {
    folder().join("auth/creds.json").is_file()
}

/// What the bridge said, for the pane to take.
#[derive(Default)]
struct Heard {
    said: Vec<Value>,
    errors: VecDeque<String>,
    ended: bool,
}

/// The bridge, running. Dropping it closes its input, and it ends.
pub struct Bridge {
    input: ChildStdin,
    heard: Arc<Mutex<Heard>>,
    /// Whether it said something since the pane last looked.
    news: Arc<AtomicBool>,
}

/// Changes what was heard, and wakes the app once until it has looked.
fn tell(
    heard: &Mutex<Heard>,
    news: &AtomicBool,
    tx: &SyncSender<Event>,
    change: impl FnOnce(&mut Heard),
) {
    change(&mut heard.lock().unwrap_or_else(PoisonError::into_inner));
    if !news.swap(true, Ordering::AcqRel) {
        let _ = tx.send(Event::Wake);
    }
}

impl Bridge {
    pub fn start(tx: &SyncSender<Event>) -> Result<Bridge, String> {
        if cfg!(test) {
            return Err("No WhatsApp in the tests.".into());
        }
        let dir = folder();
        let wrong = |err: std::io::Error| format!("{}: {err}", dir.display());
        DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&dir)
            .map_err(wrong)?;
        fs::set_permissions(&dir, Permissions::from_mode(0o700)).map_err(wrong)?;
        fs::write(dir.join("bridge.mjs"), BRIDGE).map_err(wrong)?;
        let mut command = Command::new("node");
        // Without the keys the project's connections put in this one's environment.
        for var in crate::keys::applied() {
            command.env_remove(var);
        }
        let mut child = (command.arg("bridge.mjs").current_dir(&dir))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|err| match err.kind() {
                ErrorKind::NotFound => "WhatsApp needs Node.js 20 or newer, and there's no node \
                                        here: install it from nodejs.org or your package manager."
                    .to_owned(),
                _ => format!("node: {err}"),
            })?;
        let (Some(input), Some(out), Some(errors)) =
            (child.stdin.take(), child.stdout.take(), child.stderr.take())
        else {
            return Err("node started without its pipes".into());
        };
        let bridge = Bridge {
            input,
            heard: Arc::default(),
            news: Arc::default(),
        };
        let (heard, news, tx2) = (
            Arc::clone(&bridge.heard),
            Arc::clone(&bridge.news),
            tx.clone(),
        );
        thread::spawn(move || {
            for line in BufReader::new(errors).lines().map_while(Result::ok) {
                tell(&heard, &news, &tx2, |heard| {
                    heard.errors.push_back(line);
                    if heard.errors.len() > SAID {
                        heard.errors.pop_front();
                    }
                });
            }
        });
        let (heard, news, tx) = (
            Arc::clone(&bridge.heard),
            Arc::clone(&bridge.news),
            tx.clone(),
        );
        thread::spawn(move || {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                if let Ok(said) = serde_json::from_str::<Value>(&line) {
                    tell(&heard, &news, &tx, |heard| heard.said.push(said));
                }
            }
            let _ = child.wait();
            tell(&heard, &news, &tx, |heard| heard.ended = true);
        });
        Ok(bridge)
    }

    /// Asks it something. Should it have ended, that shows as it ending.
    pub fn ask(&mut self, what: Value) {
        let _ = writeln!(self.input, "{what}");
    }

    /// What it said since the pane last looked, what it last said as errors, and whether it
    /// ended; or nothing new.
    pub fn take(&self) -> Option<(Vec<Value>, Vec<String>, bool)> {
        if !self.news.swap(false, Ordering::AcqRel) {
            return None;
        }
        let mut heard = self.heard.lock().unwrap_or_else(PoisonError::into_inner);
        let errors = heard.errors.iter().cloned().collect();
        Some((std::mem::take(&mut heard.said), errors, heard.ended))
    }
}

struct Chat {
    id: String,
    name: String,
    /// Its last message, and when, as the user's clock says.
    last: String,
    when: String,
    unread: u64,
}

struct Message {
    id: String,
    /// What file it has, if any: image, sticker, video, audio or document; and where it is,
    /// once fetched.
    media: String,
    file: String,
    /// The small picture that came with it, and how a voice message rises and falls, 0 to 100.
    thumb: String,
    wave: Vec<u8>,
    me: bool,
    /// Who sent it, in a group.
    from: String,
    text: String,
    /// Its day and time, as the user's clock says.
    day: String,
    clock: String,
    /// Mine: 1 waiting, 2 sent, 3 delivered, 4 read, 5 played.
    status: u64,
    reactions: String,
    edited: bool,
}

fn text(json: &Value, key: &str) -> String {
    json[key].as_str().unwrap_or_default().to_owned()
}

impl Chat {
    fn read(json: &Value) -> Option<Chat> {
        Some(Chat {
            id: json["id"].as_str()?.to_owned(),
            name: text(json, "name"),
            last: text(json, "last"),
            when: text(json, "when"),
            unread: json["unread"].as_u64().unwrap_or(0),
        })
    }
}

impl Message {
    fn read(json: &Value) -> Message {
        Message {
            id: text(json, "id"),
            media: text(json, "media"),
            file: text(json, "file"),
            thumb: text(json, "thumb"),
            wave: (json["wave"].as_array().into_iter().flatten())
                .filter_map(|level| u8::try_from(level.as_u64()?).ok())
                .collect(),
            me: json["me"].as_bool().unwrap_or(false),
            from: text(json, "from"),
            text: text(json, "text"),
            day: text(json, "day"),
            clock: text(json, "clock"),
            status: json["status"].as_u64().unwrap_or(0),
            reactions: text(json, "reactions"),
            edited: json["edited"].as_bool().unwrap_or(false),
        }
    }

    /// The picture it shows: a photo or a sticker once fetched, else the one that came with it.
    fn picture(&self) -> Option<&str> {
        match self.media.as_str() {
            "image" | "sticker" if !self.file.is_empty() => Some(&self.file),
            _ if !self.thumb.is_empty() => Some(&self.thumb),
            _ => None,
        }
    }

    /// Whether to fetch its file as it nears the screen, as WhatsApp does: a photo, a sticker,
    /// or a video with no picture to show, for a still of it.
    fn wanted(&self) -> bool {
        match self.media.as_str() {
            "image" | "sticker" => self.file.is_empty(),
            "video" => self.file.is_empty() && self.thumb.is_empty(),
            _ => false,
        }
    }
}

/// The WhatsApp id of a phone number typed in the search, with its country code: 7 to 15 digits.
fn number(typed: &str) -> Option<String> {
    let typed = typed.trim();
    let digits: String = typed.chars().filter(char::is_ascii_digit).collect();
    let only = typed
        .chars()
        .all(|c| c.is_ascii_digit() || " +-().".contains(c));
    (only && (7..=15).contains(&digits.len())).then(|| format!("{digits}@s.whatsapp.net"))
}

/// The file a draft starts with, as its path is typed, pasted or dropped, and the caption after.
fn attachment(draft: &str) -> Option<(PathBuf, String)> {
    let draft = draft.trim();
    let file = |path: &str| -> Option<PathBuf> {
        // Terminals quote a dropped path, or escape its spaces.
        let path = path.trim_matches(|c| c == '\'' || c == '"');
        let path = path
            .strip_prefix("file://")
            .unwrap_or(path)
            .replace("\\ ", " ");
        let path = match path.strip_prefix("~/") {
            Some(rest) => PathBuf::from(std::env::var_os("HOME")?).join(rest),
            None => PathBuf::from(path),
        };
        (path.is_absolute() && path.is_file()).then_some(path)
    };
    // The longest start that's a file: a path may have spaces.
    let ends: Vec<usize> = (draft.match_indices(' ').map(|(at, _)| at))
        .chain([draft.len()])
        .collect();
    ends.iter()
        .rev()
        .find_map(|&end| Some((file(&draft[..end])?, draft[end..].trim().to_owned())))
}

/// Opens `file` with the program the desktop opens it with.
pub fn view(file: &str) -> Result<(), String> {
    let opener = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let mut child = (Command::new(opener).arg(file))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|err| format!("{opener}: {err}"))?;
    // Waited for, or it stays as a zombie.
    thread::spawn(move || child.wait());
    Ok(())
}

/// Plays a sound without a window where ffplay is, else opens it as any file.
pub fn play(file: &str) -> Result<Option<Child>, String> {
    let quiet = ["-nodisp", "-autoexit", "-loglevel", "quiet"];
    let child = (Command::new("ffplay").args(quiet).arg(file))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    match child {
        Ok(child) => Ok(Some(child)),
        Err(err) if err.kind() == ErrorKind::NotFound => view(file).map(|()| None),
        Err(err) => Err(format!("ffplay: {err}")),
    }
}

/// How a voice message rises and falls, at most `width` wide.
fn waveform(wave: &[u8], width: usize) -> String {
    let width = width.min(wave.len());
    (0..width)
        .map(|at| BARS[(usize::from(wave[at * wave.len() / width].min(100)) * 7 + 50) / 100])
        .collect()
}

/// A photo, a sticker or a video's still, ready to draw, or none where it doesn't read.
fn picture(file: &str) -> Option<Shown> {
    // By what it is, not its name: a thumbnail has none.
    let reader = image::ImageReader::open(file)
        .ok()?
        .with_guessed_format()
        .ok()?;
    // ponytail: decoded as it's drawn, a stutter on a screen of new photos; a thread if it shows.
    let image = reader.decode().ok()?;
    // Never more pixels than a pane shows.
    Some(Shown::new(image.thumbnail(800, 800)))
}

/// The open chat as lines.
#[derive(Default)]
struct Drawn {
    lines: Vec<Line<'static>>,
    /// Each message's first line, and the one after its last.
    spans: Vec<(usize, usize)>,
    /// Each picture's first line, how many it takes, and its message.
    pictures: Vec<(usize, usize, usize)>,
}

/// What's typed in `input`, with the cursor when `typing`, or `placeholder` muted when nothing is.
fn typed(frame: &mut Frame, area: Rect, input: &LineInput, placeholder: &str, typing: bool) {
    match (input.text().is_empty(), typing) {
        (false, true) => input.draw(frame, area),
        (false, false) => frame.render_widget(Span::raw(input.text().to_owned()), area),
        (true, _) => {
            frame.render_widget(
                Span::styled(placeholder.to_owned(), Style::new().fg(MUTED)),
                area,
            );
            if typing {
                frame.set_cursor_position((area.x, area.y));
            }
        }
    }
}

/// `text` in lines at most `width` wide, broken between words where it can be.
pub(super) fn wrap(text: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let (mut line, mut used) = (String::new(), 0);
        for word in paragraph.split(' ') {
            if used > 0 && used + 1 + word.width() > width {
                lines.push(std::mem::take(&mut line));
                used = 0;
            }
            if used > 0 {
                line.push(' ');
                used += 1;
            }
            // A word wider than a line breaks where it must.
            for c in word.chars() {
                let wide = c.width().unwrap_or(0);
                if used > 0 && used + wide > width {
                    lines.push(std::mem::take(&mut line));
                    used = 0;
                }
                line.push(c);
                used += wide;
            }
        }
        lines.push(line);
    }
    lines
}

#[derive(Default)]
pub struct WhatsApp {
    bridge: Option<Bridge>,
    /// Whether the user asked to connect: a phone that hasn't linked Quantika waits for Enter.
    wants: bool,
    /// What it's doing until the chats show.
    status: String,
    /// Why the bridge stopped, and what it last said as errors: Enter starts it again.
    stopped: Option<String>,
    errors: Vec<String>,
    qr: Option<QrCode>,
    /// The QR code drawn, for the size of the room it had.
    picture: Option<((u16, u16), Shown)>,
    /// Who the phone is, once linked.
    me: Option<String>,
    chats: Vec<Chat>,
    /// The chat open, its name, whether it's a group, and its messages, the last ones.
    open: Option<String>,
    name: String,
    group: bool,
    messages: Vec<Message>,
    /// The row selected in the list, and the first row shown.
    at: usize,
    first: usize,
    search: LineInput,
    draft: LineInput,
    /// Whether keys go to the draft, not the list.
    writing: bool,
    /// How many lines the messages are scrolled up from the last.
    up: usize,
    /// What went wrong sending, until the next key.
    said: Option<String>,
    focused: bool,
    /// Where the list's rows were drawn, for clicks.
    rows: Rect,
    /// The message picked in the chat, whose file Enter opens.
    picked: Option<usize>,
    /// The open chat's pictures near the screen, by their files.
    pictures: HashMap<String, Option<Shown>>,
    /// The messages whose files were asked for to show.
    asked: HashSet<String>,
    /// The voice message playing, and what plays it.
    playing: Option<(String, Child)>,
    /// Whether Ctrl+O was pressed once: twice signs out.
    leaving: bool,
}

impl Drop for WhatsApp {
    fn drop(&mut self) {
        self.stop();
    }
}

/// A row of the list: a chat, or a new one with a number typed in the search.
enum Row<'a> {
    Chat(&'a Chat),
    New(String),
}

impl WhatsApp {
    pub fn open(saved: &Value) -> WhatsApp {
        let mut pane = WhatsApp::default();
        pane.open = saved["chat"].as_str().map(str::to_owned);
        pane
    }

    /// Stops the voice message playing, if one is.
    fn stop(&mut self) {
        if let Some((_, mut child)) = self.playing.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    fn ready(&self) -> bool {
        self.bridge.is_some() && self.me.is_some()
    }

    /// The list's rows, as the search says.
    fn listed(&self) -> Vec<Row<'_>> {
        let typed = self.search.text().trim().to_lowercase();
        let new = number(&typed).filter(|id| self.chats.iter().all(|chat| chat.id != *id));
        let chats = (self.chats.iter()).filter(|chat| {
            typed.is_empty()
                || chat.name.to_lowercase().contains(&typed)
                || chat.id.starts_with(&typed)
        });
        new.map(Row::New)
            .into_iter()
            .chain(chats.map(Row::Chat))
            .collect()
    }

    fn unread(&self) -> u64 {
        self.chats.iter().map(|chat| chat.unread).sum()
    }

    /// Opens the selected row's chat, to write in.
    fn open_selected(&mut self) {
        let (id, name) = match self.listed().get(self.at) {
            Some(Row::Chat(chat)) => (chat.id.clone(), chat.name.clone()),
            Some(Row::New(id)) => (
                id.clone(),
                format!("+{}", id.trim_end_matches("@s.whatsapp.net")),
            ),
            None => return,
        };
        self.search = LineInput::default();
        self.at = (self.chats.iter())
            .position(|chat| chat.id == id)
            .unwrap_or(0);
        (self.messages, self.picked) = (Vec::new(), None);
        (self.name, self.group, self.up, self.writing) = (name, id.ends_with("@g.us"), 0, true);
        self.open = Some(id.clone());
        if let Some(bridge) = &mut self.bridge {
            bridge.ask(json!({"open": id}));
            bridge.ask(json!({"read": id}));
        }
    }

    /// Marks the open chat read, as it shows in a pane that has the focus.
    fn read(&mut self) {
        let unread = |chat: &&Chat| Some(&chat.id) == self.open.as_ref() && chat.unread > 0;
        if self.focused
            && let Some(chat) = self.chats.iter().find(unread)
            && let Some(bridge) = &mut self.bridge
        {
            bridge.ask(json!({"read": chat.id}));
        }
    }

    fn hear(&mut self, said: &Value) {
        if let Some(status) = said["status"].as_str() {
            self.status = status.to_owned();
        }
        if let Some(qr) = said["qr"].as_str() {
            self.qr = QrCode::with_error_correction_level(qr, EcLevel::L).ok();
            self.picture = None;
        }
        if let Some(me) = said["me"].as_str() {
            (self.me, self.qr, self.picture) = (Some(me.to_owned()), None, None);
            self.status.clear();
        }
        if let Some(chats) = said["chats"].as_array() {
            self.chats = chats.iter().filter_map(Chat::read).collect();
        }
        if let Some(messages) = said["messages"].as_array()
            && said["chat"].as_str() == self.open.as_deref()
        {
            self.messages = messages.iter().map(Message::read).collect();
            self.name = text(said, "name");
            self.group = said["group"].as_bool().unwrap_or(false);
        }
        if let Some(error) = said["error"].as_str() {
            self.said = Some(error.to_owned());
        }
        if let Some(why) = said["stopped"].as_str() {
            self.stopped = Some(why.to_owned());
        }
        // A new message, told of unless its chat shows where the user is.
        let notice = &said["notify"];
        let here = self.focused && self.writing && notice["chat"].as_str() == self.open.as_deref();
        if notice.is_object() && !here {
            let (name, message) = (text(notice, "name"), text(notice, "text"));
            crate::alerts::notify_as("WhatsApp", &format!("{name}: {message}"));
        }
        if let Some(file) = said["view"].as_str() {
            let shown = match said["media"].as_str() {
                Some("audio") => {
                    self.stop();
                    play(file).map(|child| {
                        self.playing = child.map(|child| (text(said, "id"), child));
                    })
                }
                _ => view(file),
            };
            if let Err(why) = shown {
                self.said = Some(why);
            }
        }
    }

    /// Sends the draft: a message, or the file it starts with and a caption.
    fn send(&mut self) {
        let text = self.draft.text().trim().to_owned();
        let (Some(id), Some(bridge)) = (&self.open, &mut self.bridge) else {
            return;
        };
        let ask = match attachment(&text) {
            Some((file, caption)) => {
                json!({"send": id, "text": caption, "file": file.to_string_lossy()})
            }
            None => json!({"send": id, "text": text}),
        };
        bridge.ask(ask);
        (self.draft, self.up, self.picked) = (LineInput::default(), 0, None);
    }

    /// Opens the picked message's file, fetching it first if it must, or plays it; or stops it.
    fn view_picked(&mut self) {
        let Some(message) = self.picked.and_then(|at| self.messages.get(at)) else {
            return;
        };
        let id = message.id.clone();
        if message.media.is_empty() {
            self.said = Some("That message has no file to open.".into());
        } else if self
            .playing
            .as_ref()
            .is_some_and(|(playing, _)| *playing == id)
        {
            self.stop();
        } else if let Some(bridge) = &mut self.bridge {
            bridge.ask(json!({"fetch": id, "view": true}));
        }
    }

    /// The open chat's messages as lines `width` wide, the last at the end.
    fn lines(&self, width: u16) -> Drawn {
        let width = usize::from(width);
        let room = (width * 4 / 5).max(12).min(width);
        let muted = Style::new().fg(MUTED);
        let mut drawn = Drawn::default();
        let lines = &mut drawn.lines;
        let (mut day, mut sender) = ("", None);
        for (at, message) in self.messages.iter().enumerate() {
            if message.day != day {
                lines.push(Line::styled(format!("─ {} ─", message.day), muted).centered());
                (day, sender) = (message.day.as_str(), None);
            }
            let from = (message.me, message.from.as_str());
            if sender.is_some_and(|sender| sender != from) {
                lines.push(Line::default());
            }
            let start = lines.len();
            if self.group && !message.me && sender != Some(from) {
                let bold = Style::new()
                    .fg(theme::accent())
                    .add_modifier(Modifier::BOLD);
                lines.push(Line::styled(message.from.clone(), bold));
            }
            sender = Some(from);
            let mut meta = vec![Span::styled(message.clock.clone(), muted)];
            if message.edited {
                meta.insert(0, Span::styled("edited ", muted));
            }
            if message.me {
                let (ticks, style) = match message.status {
                    1 => (" …", muted),
                    2 => (" ✓", muted),
                    3 => (" ✓✓", muted),
                    4 | 5 => (" ✓✓", Style::new().fg(theme::accent())),
                    _ => ("", muted),
                };
                meta.push(Span::styled(ticks, style));
            }
            if !message.reactions.is_empty() {
                meta.push(Span::raw(format!(" {}", message.reactions)));
            }
            let meta_width: usize = meta.iter().map(|span| span.content.width()).sum();
            // A picture over the caption, but for one that doesn't read.
            let unread = |file| matches!(self.pictures.get(file), Some(None));
            let rows = match (message.picture(), message.media.as_str()) {
                (Some(file), _) if unread(file) => 0,
                (Some(_), "sticker" | "document") => STICKER_ROWS,
                (Some(_), _) => PHOTO_ROWS,
                (None, _) => 0,
            };
            // What a photo or a sticker is goes without saying once it shows.
            let said = match rows {
                0 => &message.text,
                _ => ["[Photo]", "[Sticker]"]
                    .iter()
                    .find_map(|label| message.text.strip_prefix(label))
                    .map_or(message.text.as_str(), str::trim_start),
            };
            let mut texts: Vec<Line> = (wrap(said, room).into_iter()).map(Line::raw).collect();
            // The time after the last line, where it fits.
            match texts.last_mut() {
                Some(last) if last.width() + 2 + meta_width <= room => {
                    if last.width() > 0 {
                        last.push_span(Span::raw("  "));
                    }
                    meta.into_iter().for_each(|span| last.push_span(span));
                }
                _ => texts.push(Line::from(meta)),
            }
            if !message.wave.is_empty() {
                let playing = (self.playing.as_ref()).is_some_and(|(id, _)| *id == message.id);
                let wave = waveform(&message.wave, room.saturating_sub(2));
                let sign = if playing { "■" } else { "▶" };
                let line = Line::styled(format!("{sign} {wave}"), Style::new().fg(theme::accent()));
                texts.insert(0, line);
            }
            if rows > 0 {
                drawn.pictures.push((lines.len(), rows, at));
                lines.extend(std::iter::repeat_n(Line::default(), rows));
            }
            for line in texts {
                lines.push(match message.me {
                    true => line.right_aligned(),
                    false => line,
                });
            }
            drawn.spans.push((start, lines.len()));
        }
        drawn
    }

    fn draw_qr(&mut self, frame: &mut Frame, area: Rect) {
        let Some(code) = &self.qr else {
            return hint(frame, area, &self.status);
        };
        let [top, room] =
            Layout::vertical([Constraint::Length(3), Constraint::Fill(1)]).areas(area);
        let lines = vec![
            Line::styled(
                "Link your WhatsApp",
                Style::new().add_modifier(Modifier::BOLD),
            ),
            Line::styled(
                "On your phone: WhatsApp › Settings › Linked devices › Link a device, and point it at this code.",
                Style::new().fg(MUTED),
            ),
        ];
        frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), top);
        // Whole pixels a module, never scaled after: a blurred code doesn't scan.
        let modules = code.width() + 2 * QUIET;
        let (cell_width, cell_height) = media::cell_size();
        let (wide, tall) = (
            usize::from(room.width) * usize::from(cell_width.max(1)),
            usize::from(room.height) * usize::from(cell_height.max(1)),
        );
        let module = wide.min(tall) / modules;
        if module == 0 {
            return hint(
                frame,
                room,
                "Too small for the QR code: Alt+Z zooms the pane.",
            );
        }
        let size = modules * module;
        let key = (room.width, room.height);
        if self.picture.as_ref().is_none_or(|(was, _)| *was != key) {
            let colors = code.to_colors();
            let width = code.width();
            let image = GrayImage::from_fn(size as u32, size as u32, |x, y| {
                let (x, y) = (x as usize / module, y as usize / module);
                let inside =
                    (QUIET..QUIET + width).contains(&x) && (QUIET..QUIET + width).contains(&y);
                let dark = inside && colors[(y - QUIET) * width + x - QUIET] == qrcode::Color::Dark;
                Luma([if dark { 0 } else { 255 }])
            });
            self.picture = Some((key, Shown::new(DynamicImage::ImageLuma8(image))));
        }
        let cells = |pixels: usize, cell: u16| pixels.div_ceil(usize::from(cell.max(1))) as u16;
        let (width, height) = (
            cells(size, cell_width).min(room.width),
            cells(size, cell_height).min(room.height),
        );
        let at = Rect {
            x: room.x + (room.width - width) / 2,
            width,
            height,
            ..room
        };
        if let Some((_, shown)) = &mut self.picture {
            media::draw(frame, at, shown);
        }
    }

    fn draw_list(&mut self, frame: &mut Frame, area: Rect, focused: bool) {
        let muted = Style::new().fg(MUTED);
        let [head, search, rows] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Fill(1),
        ])
        .areas(area);
        // Who the phone is, or what the link is doing, as when it's reconnecting; or what was
        // said to the keys pressed here.
        let (me, style) = match (&self.said, self.status.is_empty()) {
            (Some(said), _) if !self.writing => (said.clone(), Style::new().fg(FALL)),
            (_, true) => (self.me.clone().unwrap_or_default(), muted),
            (_, false) => (self.status.clone(), muted),
        };
        let head_line = Line::from(vec![
            Span::styled("Chats", Style::new().add_modifier(Modifier::BOLD)),
            Span::styled(format!("  {me}"), style),
        ]);
        frame.render_widget(head_line, head);
        let [label, input] =
            Layout::horizontal([Constraint::Length(2), Constraint::Fill(1)]).areas(search);
        frame.render_widget(Span::styled("⌕ ", muted), label);
        let placeholder = "Search, or a number to message";
        typed(
            frame,
            input,
            &self.search,
            placeholder,
            focused && !self.writing,
        );
        self.rows = rows;
        let count = self.listed().len();
        if count == 0 {
            let text = match self.search.text().is_empty() {
                true => "Your chats come as your phone sends them…",
                false => "No chat is called that.",
            };
            return hint(frame, rows, text);
        }
        let at = self.at.min(count - 1);
        let shown = usize::from(rows.height / 2).max(1);
        self.first = self.first.clamp(at.saturating_sub(shown - 1), at);
        let listed = self.listed();
        let width = usize::from(rows.width);
        let mut lines = Vec::new();
        for row in listed.iter().skip(self.first).take(shown) {
            let (name, when, last, unread) = match row {
                Row::Chat(chat) => (
                    chat.name.as_str(),
                    chat.when.as_str(),
                    chat.last.as_str(),
                    chat.unread,
                ),
                Row::New(id) => (
                    id.trim_end_matches("@s.whatsapp.net"),
                    "",
                    "New chat with this number",
                    0,
                ),
            };
            let open = matches!(row, Row::Chat(chat) if Some(&chat.id) == self.open.as_ref());
            let mut style = Style::new();
            if unread > 0 || open {
                style = style.add_modifier(Modifier::BOLD);
            }
            let when_style = match unread {
                0 => muted,
                _ => Style::new().fg(theme::accent()),
            };
            let badge = match unread {
                0 => String::new(),
                unread => format!(" {unread} "),
            };
            let fit = |text: &str, room: usize| -> String {
                let mut out = String::new();
                for c in text.chars().filter(|c| *c != '\n') {
                    if out.width() + c.width().unwrap_or(0) > room {
                        out.push('…');
                        break;
                    }
                    out.push(c);
                }
                out
            };
            let name = fit(name, width.saturating_sub(when.width() + 2));
            let pad = width.saturating_sub(name.width() + when.width());
            lines.push(Line::from(vec![
                Span::styled(name, style),
                Span::styled(" ".repeat(pad), style),
                Span::styled(when.to_owned(), when_style),
            ]));
            let last = fit(last, width.saturating_sub(badge.width() + 1));
            let pad = width.saturating_sub(last.width() + badge.width());
            let badge_style = Style::new()
                .fg(ratatui::style::Color::Black)
                .bg(theme::accent());
            lines.push(Line::from(vec![
                Span::styled(last, muted),
                Span::raw(" ".repeat(pad)),
                Span::styled(badge, badge_style),
            ]));
        }
        frame.render_widget(Paragraph::new(lines), rows);
        let picking = focused && !self.writing;
        for line in [0, 1] {
            let down = 2 * (at - self.first) + line;
            ui::select(frame.buffer_mut(), rows, down, picking);
        }
    }

    fn draw_chat(&mut self, frame: &mut Frame, area: Rect, focused: bool) {
        let muted = Style::new().fg(MUTED);
        let [head, body, said, compose] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(u16::from(self.said.is_some() && self.writing)),
            Constraint::Length(1),
        ])
        .areas(area);
        let Some(id) = &self.open else {
            return hint(frame, area, "Pick a chat, and Enter opens it.");
        };
        let number = match id.strip_suffix("@s.whatsapp.net") {
            Some(number) if !self.name.starts_with('+') => format!("  +{number}"),
            _ => String::new(),
        };
        let head_line = Line::from(vec![
            Span::styled(self.name.clone(), Style::new().add_modifier(Modifier::BOLD)),
            Span::styled(number, muted),
        ]);
        frame.render_widget(head_line, head);
        let drawn = self.lines(body.width);
        let (count, height) = (drawn.lines.len(), usize::from(body.height));
        // The message picked shows, all of it if it fits.
        if let Some(&(start, end)) = self.picked.and_then(|at| drawn.spans.get(at)) {
            if end > count - self.up.min(count) {
                self.up = count - end;
            } else if start + height + self.up < count {
                self.up = count.saturating_sub(start + height);
            }
        }
        self.up = self.up.min(count.saturating_sub(height));
        let end = count - self.up;
        let first = end.saturating_sub(height);
        // What's on the screen and a screen above it: its files fetched, its pictures kept.
        let near =
            |&(start, stop): &(usize, usize)| stop > first.saturating_sub(height) && start < end;
        let mut kept = HashSet::new();
        for (span, message) in drawn.spans.iter().zip(&self.messages) {
            if !near(span) {
                continue;
            }
            kept.extend(message.picture());
            if message.wanted()
                && self.asked.insert(message.id.clone())
                && let Some(bridge) = &mut self.bridge
            {
                bridge.ask(json!({"fetch": message.id}));
            }
        }
        self.pictures.retain(|file, _| kept.contains(file.as_str()));
        let mut shown: Vec<Line> = drawn.lines[first..end].to_vec();
        if let Some(&(start, stop)) = self.picked.and_then(|at| drawn.spans.get(at)) {
            for line in &mut shown[start.max(first) - first..stop.min(end).max(first) - first] {
                *line = std::mem::take(line).patch_style(theme::selected());
            }
        }
        if drawn.lines.is_empty() {
            hint(frame, body, "No messages here yet: write one below.");
        }
        // The last message at the bottom, as in any chat.
        let pad = height.saturating_sub(shown.len()) as u16;
        let body = Rect {
            y: body.y + pad,
            height: body.height - pad,
            ..body
        };
        frame.render_widget(Paragraph::new(shown), body);
        // The pictures all on the screen, mine on the right.
        for &(line, rows, at) in &drawn.pictures {
            if line < first || line + rows > end {
                continue;
            }
            let message = &self.messages[at];
            let Some(file) = message.picture() else {
                continue;
            };
            let room = Rect {
                y: body.y + (line - first) as u16,
                width: (body.width * 3 / 5).max(1),
                height: rows as u16,
                ..body
            };
            let shown = (self.pictures)
                .entry(file.to_owned())
                .or_insert_with(|| picture(file));
            if let Some(shown) = shown {
                let mut at = media::fitted(shown, room);
                if message.me {
                    at.x = body.right().saturating_sub(at.width);
                }
                media::draw(frame, at, shown);
            }
        }
        if let Some(text) = self.said.as_ref().filter(|_| self.writing) {
            frame.render_widget(Span::styled(text.clone(), Style::new().fg(FALL)), said);
        }
        let [label, input] =
            Layout::horizontal([Constraint::Length(2), Constraint::Fill(1)]).areas(compose);
        frame.render_widget(Span::styled("› ", Style::new().fg(theme::accent())), label);
        typed(
            frame,
            input,
            &self.draft,
            "Write a message, or a file's path to send it",
            focused && self.writing,
        );
    }
}

impl View for WhatsApp {
    fn key(&self) -> &'static str {
        "whatsapp"
    }

    fn title(&self, _: &Shared) -> String {
        let mut title = "WhatsApp".to_owned();
        if let unread @ 1.. = self.unread() {
            title.push_str(&format!(" ({unread})"));
        }
        if self.open.is_some() && !self.name.is_empty() {
            title.push_str(&format!(", {}", self.name));
        }
        title
    }

    fn actions(&self) -> &'static [Action] {
        match (self.ready(), self.writing) {
            (false, _) if self.bridge.is_none() => &[("↵ Link WhatsApp", KeyCode::Enter)],
            (false, _) => &[],
            (true, false) => &[("↵ Open", KeyCode::Enter)],
            (true, true) => &[("↵ Send", KeyCode::Enter), ("Esc Chats", KeyCode::Esc)],
        }
    }

    fn hints(&self, _: &Shared) -> Option<&'static str> {
        match (self.ready(), self.writing) {
            (false, _) => None,
            (true, false) => {
                Some("type to search · ↑↓ choose · ↵ open · Tab back to the chat · Ctrl+O sign out")
            }
            (true, true) => {
                Some("↵ send · ↑↓ pick a message, ↵ opens or plays it · Esc the chats · PgUp PgDn")
            }
        }
    }

    fn on_key(&mut self, key: KeyEvent, _: &mut Shared) -> Cmd {
        self.said = None;
        if !self.ready() {
            if key.code == KeyCode::Enter && self.bridge.is_none() {
                (self.wants, self.stopped) = (true, None);
                self.errors.clear();
                self.status = "Starting WhatsApp…".into();
            }
            return Cmd::None;
        }
        // Signing out takes Ctrl+O twice: the chats kept here go with the link.
        if key.code == KeyCode::Char('o') && key.modifiers.contains(KeyModifiers::CONTROL) {
            match std::mem::take(&mut self.leaving) {
                true => {
                    if let Some(bridge) = &mut self.bridge {
                        bridge.ask(json!({"logout": true}));
                    }
                    self.said = Some("Signing out of WhatsApp…".into());
                }
                false => {
                    self.leaving = true;
                    let why = "Ctrl+O again signs Quantika out of WhatsApp, and forgets the chats kept here.";
                    self.said = Some(why.into());
                }
            }
            return Cmd::None;
        }
        self.leaving = false;
        let page = 10;
        if self.writing {
            match key.code {
                KeyCode::Enter if self.draft.text().trim().is_empty() => self.view_picked(),
                KeyCode::Enter => self.send(),
                KeyCode::Esc if self.picked.is_some() => self.picked = None,
                KeyCode::Esc | KeyCode::Tab => self.writing = false,
                KeyCode::Up => {
                    let last = self.messages.len().checked_sub(1);
                    self.picked = self.picked.map(|at| at.saturating_sub(1)).or(last);
                }
                KeyCode::Down => {
                    let count = self.messages.len();
                    self.picked = self.picked.map(|at| at + 1).filter(|at| *at < count);
                }
                KeyCode::PageUp => (self.up, self.picked) = (self.up + page, None),
                KeyCode::PageDown => (self.up, self.picked) = (self.up.saturating_sub(page), None),
                _ => {
                    if self.draft.edit_key(key) {
                        self.picked = None;
                    }
                }
            }
        } else {
            let last = self.listed().len().saturating_sub(1);
            match key.code {
                KeyCode::Enter => self.open_selected(),
                KeyCode::Tab if self.open.is_some() => self.writing = true,
                KeyCode::Esc => (self.search, self.at) = (LineInput::default(), 0),
                KeyCode::Up => self.at = self.at.saturating_sub(1),
                KeyCode::Down => self.at = (self.at + 1).min(last),
                KeyCode::PageUp => self.at = self.at.saturating_sub(page),
                KeyCode::PageDown => self.at = (self.at + page).min(last),
                _ => {
                    if self.search.edit_key(key) {
                        self.at = 0;
                    }
                }
            }
        }
        self.read();
        Cmd::None
    }

    fn on_paste(&mut self, text: &str, _: &mut Shared) {
        match self.writing {
            true => self.draft.insert(text),
            false => self.search.insert(text),
        }
    }

    fn on_mouse(&mut self, mouse: MouseEvent, _: &mut Shared) -> Cmd {
        let on_rows = |rows: Rect| rows.contains((mouse.column, mouse.row).into());
        match mouse.kind {
            MouseEventKind::ScrollUp if self.writing => {
                (self.up, self.picked) = (self.up + 3, None)
            }
            MouseEventKind::ScrollDown if self.writing => {
                (self.up, self.picked) = (self.up.saturating_sub(3), None);
            }
            MouseEventKind::ScrollUp => self.at = self.at.saturating_sub(1),
            MouseEventKind::ScrollDown => {
                self.at = (self.at + 1).min(self.listed().len().saturating_sub(1))
            }
            MouseEventKind::Down(MouseButton::Left) if self.ready() && on_rows(self.rows) => {
                let row = self.first + usize::from((mouse.row - self.rows.y) / 2);
                if row < self.listed().len() {
                    (self.at, self.writing) = (row, false);
                    self.open_selected();
                }
            }
            _ => {}
        }
        Cmd::None
    }

    /// It tells of new messages.
    fn restless(&self) -> bool {
        true
    }

    fn tend(&mut self, shared: &mut Shared) -> bool {
        // A voice message that ended.
        if let Some((_, child)) = &mut self.playing
            && !matches!(child.try_wait(), Ok(None))
        {
            self.stop();
            return true;
        }
        let Some(bridge) = &self.bridge else {
            if self.stopped.is_some() || !(self.wants || linked()) {
                return false;
            }
            match Bridge::start(&shared.tx) {
                Ok(mut bridge) => {
                    if let Some(id) = &self.open {
                        bridge.ask(json!({"open": id}));
                    }
                    self.bridge = Some(bridge);
                    self.status = "Starting WhatsApp…".into();
                }
                Err(why) => self.stopped = Some(why),
            }
            return true;
        };
        let Some((said, errors, ended)) = bridge.take() else {
            return false;
        };
        for one in &said {
            self.hear(one);
        }
        self.errors = errors;
        if ended {
            (self.bridge, self.wants, self.me, self.qr) = (None, false, None, None);
            (self.writing, self.picked) = (false, None);
            if self.stopped.is_none() {
                self.stopped = Some("WhatsApp's bridge ended.".into());
            }
        }
        self.read();
        true
    }

    fn saved(&self, _: &Shared) -> Value {
        json!({"chat": self.open})
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, focused: bool, _: &mut Shared) {
        // Set again where the list is drawn: clicks elsewhere open nothing.
        (self.focused, self.rows) = (focused, Rect::default());
        if let Some(why) = &self.stopped {
            let mut lines = vec![
                Line::styled(why.clone(), Style::new().fg(FALL)),
                Line::default(),
            ];
            let muted = Style::new().fg(MUTED);
            lines.extend(
                self.errors
                    .iter()
                    .map(|line| Line::styled(line.clone(), muted)),
            );
            lines.push(Line::styled("Enter tries again.", muted));
            return frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
        }
        if self.bridge.is_none() && !self.wants && !linked() {
            let text = "Your WhatsApp chats, here: Enter shows a QR code to scan with your phone, \
                        which links Quantika as one of its devices. It speaks WhatsApp Web's \
                        protocol with Baileys, an unofficial library that needs Node.js 20 or \
                        newer, and WhatsApp may restrict numbers that use unofficial clients. \
                        The link and the chats stay in ~/.config/quantika/whatsapp; Ctrl+O in \
                        the chats signs out, as removing Quantika from your phone's linked \
                        devices does.";
            return hint(frame, area, text);
        }
        if self.me.is_none() {
            return self.draw_qr(frame, area);
        }
        if area.width < 64 {
            return match self.writing {
                true => self.draw_chat(frame, area, focused),
                false => self.draw_list(frame, area, focused),
            };
        }
        let list = (area.width * 2 / 5).min(40);
        let [left, line, right] = Layout::horizontal([
            Constraint::Length(list),
            Constraint::Length(1),
            Constraint::Fill(1),
        ])
        .areas(area);
        self.draw_list(frame, left, focused);
        let bar: Vec<Line> = (0..line.height)
            .map(|_| Line::styled("│", Style::new().fg(MUTED)))
            .collect();
        frame.render_widget(Paragraph::new(bar), line);
        let right = Rect {
            x: right.x + 1,
            width: right.width.saturating_sub(1),
            ..right
        };
        self.draw_chat(frame, right, focused);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_wrap_between_words_and_long_words_break() {
        assert_eq!(wrap("hello there world", 11), ["hello there", "world"]);
        assert_eq!(wrap("abcdefghij", 4), ["abcd", "efgh", "ij"]);
        assert_eq!(wrap("one\ntwo", 10), ["one", "two"]);
        assert_eq!(wrap("", 5), [""]);
        // Wide characters take two cells.
        assert_eq!(wrap("日本語です", 4), ["日本", "語で", "す"]);
    }

    #[test]
    fn a_draft_that_starts_with_a_file_sends_it() {
        let dir = std::env::temp_dir().join(format!("quantika-whatsapp-{}", std::process::id()));
        fs::create_dir_all(dir.join("a b")).unwrap();
        let file = dir.join("a b/chart.png");
        fs::write(&file, b"png").unwrap();
        let path = file.to_string_lossy();
        let sent = |draft: &str| attachment(draft);
        assert_eq!(
            sent(&format!("{path} the close")),
            Some((file.clone(), "the close".into()))
        );
        assert_eq!(
            sent(&format!("'{path}'")),
            Some((file.clone(), String::new())),
            "dropped"
        );
        let escaped = path.replace(' ', "\\ ");
        assert_eq!(sent(&escaped), Some((file.clone(), String::new())));
        assert_eq!(
            sent(&format!("file://{path}")),
            Some((file.clone(), String::new()))
        );
        assert_eq!(sent("see /nowhere/at/all.png"), None);
        assert_eq!(sent(&dir.to_string_lossy()), None, "a folder isn't sent");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_waveform_fits_the_room_it_has() {
        assert_eq!(waveform(&[0, 14, 28, 43, 57, 71, 85, 100], 8), "▁▂▃▄▅▆▇█");
        assert_eq!(waveform(&[0, 100, 0, 100], 2), "▁▁");
        assert_eq!(waveform(&[100; 64], 3), "███");
        assert_eq!(
            waveform(&[100; 4], 10),
            "████",
            "never wider than it was said"
        );
        assert_eq!(waveform(&[], 10), "");
    }

    #[test]
    fn a_number_typed_in_the_search_is_a_new_chat() {
        assert_eq!(
            number("+34 600 123 456").as_deref(),
            Some("34600123456@s.whatsapp.net")
        );
        assert_eq!(
            number("1 (555) 010-9999").as_deref(),
            Some("15550109999@s.whatsapp.net")
        );
        assert_eq!(number("12345"), None, "too short");
        assert_eq!(number("Alice 600123456"), None, "a name");
    }

    #[test]
    fn the_pane_shows_what_the_bridge_says() {
        let mut pane = WhatsApp::open(&json!({"chat": "1@s.whatsapp.net"}));
        pane.hear(&json!({"me": "Me +1"}));
        pane.hear(&json!({"chats": [
            {"id": "1@s.whatsapp.net", "name": "Ann", "last": "hi", "when": "09:00", "unread": 2},
            {"id": "2@g.us", "name": "Desk", "last": "Bob: up", "when": "Yesterday", "unread": 0},
        ]}));
        // Another chat's messages, from before it was opened, are left out.
        pane.hear(&json!({"chat": "2@g.us", "messages": [{"text": "no"}]}));
        assert!(pane.messages.is_empty());
        pane.hear(
            &json!({"chat": "1@s.whatsapp.net", "name": "Ann", "group": false, "messages": [
                {"me": false, "text": "hi", "day": "Today", "clock": "09:00"},
                {"me": true, "text": "hello", "day": "Today", "clock": "09:01", "status": 4},
            ]}),
        );
        assert_eq!(pane.messages.len(), 2);
        assert_eq!(pane.unread(), 2);
        pane.search.insert("des");
        assert!(matches!(&pane.listed()[..], [Row::Chat(chat)] if chat.name == "Desk"));
        pane.search = LineInput::new("+44 7700 900123");
        assert!(
            matches!(&pane.listed()[..], [Row::New(id)] if id == "447700900123@s.whatsapp.net")
        );
        let drawn = pane.lines(30);
        let lines: Vec<String> = drawn.lines.iter().map(Line::to_string).collect();
        assert_eq!(lines, ["─ Today ─", "hi  09:00", "", "hello  09:01 ✓✓"]);
        assert_eq!(drawn.spans, [(1, 2), (3, 4)], "each message's lines");
        // A photo fetched takes its rows over its caption; one not yet fetched only its label.
        pane.hear(&json!({"chat": "1@s.whatsapp.net", "messages": [
            {"id": "P1", "media": "image", "file": "/x.jpg", "text": "[Photo] a chart", "day": "Today", "clock": "09:02"},
            {"id": "P2", "media": "image", "text": "[Photo]", "day": "Today", "clock": "09:03"},
        ]}));
        let drawn = pane.lines(40);
        assert_eq!(drawn.pictures, [(1, PHOTO_ROWS, 0)]);
        assert_eq!(
            drawn.spans,
            [(1, 2 + PHOTO_ROWS), (2 + PHOTO_ROWS, 3 + PHOTO_ROWS)]
        );
        let caption = drawn.lines[1 + PHOTO_ROWS].to_string();
        assert_eq!(caption, "a chart  09:02", "a photo shown goes unlabelled");
        assert!(pane.messages[1].wanted() && !pane.messages[0].wanted());
        // A video shows the picture it came with; a voice message how it rises and falls.
        pane.hear(&json!({"chat": "1@s.whatsapp.net", "messages": [
            {"id": "V1", "media": "video", "thumb": "/v.thumb", "text": "[Video 0:42]", "day": "Today", "clock": "09:04"},
            {"id": "A1", "media": "audio", "wave": [0, 50, 100, 100], "text": "[Voice message 0:03]", "day": "Today", "clock": "09:05"},
        ]}));
        let drawn = pane.lines(40);
        assert_eq!(drawn.pictures, [(1, PHOTO_ROWS, 0)]);
        assert!(!pane.messages[0].wanted(), "its picture came with it");
        let lines: Vec<String> = drawn.lines.iter().map(Line::to_string).collect();
        assert_eq!(
            lines[1 + PHOTO_ROWS..],
            [
                "[Video 0:42]  09:04",
                "▶ ▁▅██",
                "[Voice message 0:03]  09:05"
            ]
        );
        // Once it's known not to read, a picture takes no room.
        pane.pictures.insert("/v.thumb".into(), None);
        assert!(pane.lines(40).pictures.is_empty());
        pane.hear(&json!({"stopped": "The QR code expired."}));
        assert_eq!(pane.stopped.as_deref(), Some("The QR code expired."));
    }
}
