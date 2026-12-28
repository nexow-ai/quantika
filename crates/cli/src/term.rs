//! The programs that panes run: shells, Claude Code and other coding agents, each in its own pty.
//! From kalipso's term.rs, adapted: the install question's OSC is quantika's, and each program
//! has a pane of its own.

use std::io::{Read, Write};
use std::num::NonZeroU16;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Sender, SyncSender};
use std::thread;
use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};
use ratatui::Frame;
use ratatui::buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Span;
use ratatui::widgets::Paragraph;
use tui_term::widget::{Cursor, PseudoTerminal};

use crate::app::Event;

pub const SCROLL_HINTS: &str = "SCROLL MODE  ↑↓ PgUp/PgDn Home/End move  Esc leaves";

const SCROLLBACK: usize = 10_000;
/// The rows and columns a program starts with, until its pane is drawn.
const NEW_SIZE: (u16, u16) = (24, 80);
const READ_CHUNK: usize = 8192;
/// The status records a program keeps, as the Program Status Protocol asks at least.
const MAX_RECORDS: usize = 64;
/// Output this soon after a key is taken for its echo, not for work.
const ECHO: Duration = Duration::from_secs(1);
/// Output that goes on at least this long is taken for work, and that stops this long for done.
const MIN_BURST: Duration = Duration::from_secs(2);
const QUIET: Duration = Duration::from_secs(3);

/// What a program is doing, least pressing first: its pane shows the most pressing of
/// its records. Coding agents say it with the Program Status Protocol (OSC 7501), whose states
/// these are; `Blocked` waits on the user, for a permission, an answer or a login.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub enum Status {
    #[default]
    Idle,
    Done,
    Working,
    Error,
    Blocked,
}

/// What a pane can run.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Shell,
    Claude,
    Agent(&'static crate::claude::Agent),
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Shell => "Terminal",
            Kind::Claude => "Claude Code",
            Kind::Agent(agent) => agent.label,
        }
    }

    /// Its title until the program sets one, and an agent's name in a saved session.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Shell => "terminal",
            Kind::Claude => "claude",
            Kind::Agent(agent) => agent.program,
        }
    }
}

/// Output from every terminal, in any pane, arrives on one channel, so ids are unique across them.
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// Answers the questions programs ask their terminal. Without this, anything that
/// queries the cursor position or terminal type stalls until it times out.
#[derive(Default)]
struct Hooks {
    reply: Vec<u8>,
    title: Option<String>,
    /// Whether the launch script is asking to install the program.
    asks_install: bool,
    /// The program's status records, by id, the last updated last.
    records: Vec<(String, Status)>,
    /// Whether the program speaks the Program Status Protocol: it asked or reported.
    speaks: bool,
}

impl Hooks {
    /// A status report, `state=working:id=a/b` and other keys, which replaces the record of its
    /// id. `state=clear` removes the record and those under it, or every record without an id.
    /// Without a state it isn't a report, and is ignored.
    fn report(&mut self, body: &[u8]) {
        let body = String::from_utf8_lossy(body);
        let (mut state, mut id) = (None, "");
        for pair in body.split(':') {
            match pair
                .split_once('=')
                .map(|(key, value)| (key.trim(), value.trim()))
            {
                Some(("state", value)) => state = Some(value),
                Some(("id", value)) => id = value,
                _ => {}
            }
        }
        let status = match state {
            Some("idle") => Status::Idle,
            Some("working") => Status::Working,
            Some("blocked") => Status::Blocked,
            Some("done") => Status::Done,
            Some("error") => Status::Error,
            Some("clear") if id.is_empty() => {
                self.speaks = true;
                self.records.clear();
                return;
            }
            Some("clear") => {
                self.speaks = true;
                let under = format!("{id}/");
                (self.records).retain(|(record, _)| record != id && !record.starts_with(&under));
                return;
            }
            _ => return,
        };
        self.speaks = true;
        self.records.retain(|(record, _)| record != id);
        self.records.push((id.to_owned(), status));
        if self.records.len() > MAX_RECORDS {
            self.records.remove(0);
        }
    }
}

impl vt100::Callbacks for Hooks {
    fn set_window_title(&mut self, _: &mut vt100::Screen, title: &[u8]) {
        let text = String::from_utf8_lossy(title);
        self.title = Some(text.chars().filter(|c| !c.is_control()).take(24).collect());
    }

    /// The launch script's own sequence, on while it waits to hear whether to install, and the
    /// Program Status Protocol's.
    fn unhandled_osc(&mut self, _: &mut vt100::Screen, params: &[&[u8]]) {
        match params {
            [b"quantika-install", state] => self.asks_install = *state == b"on",
            // Asks whether reports are taken. The answer goes before that to the device
            // attributes query sent next, whose answer coming first would mean no.
            [b"7501", b"?"] => {
                self.speaks = true;
                self.reply.extend(b"\x1b]7501;?\x1b\\");
            }
            [b"7501", body] => self.report(body),
            _ => {}
        }
    }

    fn unhandled_csi(
        &mut self,
        screen: &mut vt100::Screen,
        i1: Option<u8>,
        _: Option<u8>,
        params: &[&[u16]],
        c: char,
    ) {
        let first = params.first().and_then(|p| p.first()).copied().unwrap_or(0);
        match (i1, c, first) {
            (None, 'n', 6) => {
                let (row, col) = screen.cursor_position();
                self.reply
                    .extend(format!("\x1b[{};{}R", row + 1, col + 1).bytes());
            }
            (None, 'n', 5) => self.reply.extend(b"\x1b[0n"),
            (None, 'c', 0) => self.reply.extend(b"\x1b[?62;22c"),
            (Some(b'>'), 'c', 0) => self.reply.extend(b"\x1b[>1;10;0c"),
            _ => {}
        }
    }
}

pub struct Term {
    id: u64,
    kind: Kind,
    number: u64,
    parser: vt100::Parser<Hooks>,
    input: Sender<Vec<u8>>,
    master: Box<dyn MasterPty + Send>,
    child: Box<dyn Child + Send + Sync>,
    ended: bool,
    size: (u16, u16),
    /// The screen's top-left cell on the last draw, to place mouse reports.
    origin: (u16, u16),
    /// Claude's conversation id, to resume it when Quantika reopens.
    session: Option<String>,
    /// Whether its keys move through what it printed.
    scroll_mode: bool,
    /// Where the Install button was drawn, while the launch script asks.
    install: Option<Rect>,
    /// For a guess at what an agent that doesn't say is doing: when a key was last sent, none
    /// before the first, when output last came, when the output that may be work began, and the
    /// guess.
    last_key: Option<Instant>,
    last_output: Instant,
    burst: Option<Instant>,
    guess: Status,
}

impl Drop for Term {
    fn drop(&mut self) {
        let _ = self.child.kill();
    }
}

impl Term {
    pub fn id(&self) -> u64 {
        self.id
    }

    /// Whether its keys move through what it printed.
    pub fn scrolls(&self) -> bool {
        self.scroll_mode
    }

    /// Claude's conversation id.
    pub fn session(&self) -> Option<&str> {
        self.session.as_deref()
    }

    /// The folder the program in the foreground works in: a shell's after its last `cd`. `None`
    /// once it has ended, when another program may have its process id.
    pub fn cwd(&self) -> Option<PathBuf> {
        if self.ended {
            return None;
        }
        let pid = (self.master.process_group_leader())
            .or_else(|| self.child.process_id().map(|pid| pid as i32))?;
        if let Ok(dir) = std::fs::read_link(format!("/proc/{pid}/cwd")) {
            return Some(dir);
        }
        // macOS has no /proc. Its lsof is in /usr/sbin, which a PATH can leave out.
        let out = Command::new("/usr/sbin/lsof")
            .args(["-a", "-d", "cwd", "-Fn", "-p", &pid.to_string()])
            .stderr(Stdio::null())
            .output()
            .ok()?;
        let text = String::from_utf8(out.stdout).ok()?;
        let dir = text.lines().find_map(|line| line.strip_prefix('n'))?;
        Some(PathBuf::from(dir))
    }

    /// What the program is doing: as it says, or else, for a coding agent, as its output
    /// suggests.
    pub fn status(&self) -> Status {
        let hooks = self.parser.callbacks();
        if hooks.speaks {
            hooks
                .records
                .iter()
                .map(|(_, status)| *status)
                .max()
                .unwrap_or_default()
        } else {
            self.guess
        }
    }

    /// Whether its status is guessed: an agent's that doesn't say it.
    fn guesses(&self) -> bool {
        matches!(self.kind, Kind::Claude | Kind::Agent(_)) && !self.parser.callbacks().speaks
    }

    /// The user typed in it, so what the program finished has been seen.
    fn seen(&mut self) {
        self.last_key = Some(Instant::now());
        let records = &mut self.parser.callbacks_mut().records;
        records.retain(|(_, status)| !matches!(status, Status::Done | Status::Error));
        if self.guess == Status::Done {
            self.guess = Status::Idle;
        }
    }

    /// Brings the guess up to `now`: output that went on for `MIN_BURST` is work while it goes
    /// on, and done once it has stopped for `QUIET`. Returns whether the guess changed.
    /// ponytail: output is all there is to go on, so a question goes unseen, and an agent that
    /// animates while it waits looks busy. Each agent that sends OSC 7501 is exact instead.
    pub fn tick(&mut self, now: Instant) -> bool {
        let before = self.guess;
        if let Some(start) = self.burst {
            let long = self.last_output.duration_since(start) >= MIN_BURST;
            if now.duration_since(self.last_output) >= QUIET {
                self.burst = None;
                if long {
                    self.guess = Status::Done;
                }
            } else if long {
                self.guess = Status::Working;
            }
        }
        self.guess != before
    }

    /// Output at `now`. From an agent that doesn't say what it's doing, it may be work: once the
    /// user has typed, as there's no task before, and long enough after a key not to be its echo.
    fn output(&mut self, now: Instant) {
        if self.guesses() {
            self.tick(now); // A burst that ended before this output began is done first.
            if self
                .last_key
                .is_some_and(|key| now.duration_since(key) > ECHO)
            {
                self.burst.get_or_insert(now);
            }
        }
        self.last_output = now;
    }

    /// The text on its screen.
    pub fn contents(&self) -> String {
        self.parser.screen().contents()
    }

    /// The title the program set, or else its name.
    pub fn title(&self) -> &str {
        (self.parser.callbacks().title.as_deref())
            .filter(|title| !title.is_empty())
            .unwrap_or(self.kind.name())
    }

    fn send(&mut self, bytes: Vec<u8>) {
        let _ = self.input.send(bytes);
    }

    /// Collects the exit status of a program that has ended.
    pub fn reap(&mut self) {
        self.ended = true;
        let _ = self.child.try_wait();
    }

    /// Sends a key to the program, or moves through the scrollback while in scroll mode.
    pub fn on_key(&mut self, key: KeyEvent) {
        self.seen();
        if self.scroll_mode {
            let page = self.size.0 as isize;
            // Full-screen programs like Claude Code keep no scrollback here, so they scroll themselves.
            let full_screen = self.parser.screen().alternate_screen();
            match key.code {
                KeyCode::Up | KeyCode::Down if full_screen => {
                    self.wheel(key.code == KeyCode::Up, self.origin.0, self.origin.1)
                }
                KeyCode::PageUp | KeyCode::PageDown | KeyCode::Home | KeyCode::End
                    if full_screen =>
                {
                    // Claude Code's top and bottom are Ctrl+Home and Ctrl+End.
                    let modifiers = match key.code {
                        KeyCode::Home | KeyCode::End => KeyModifiers::CONTROL,
                        _ => KeyModifiers::NONE,
                    };
                    let key = KeyEvent::new(key.code, modifiers);
                    let bytes = key_to_bytes(key, self.parser.screen().application_cursor());
                    self.send(bytes);
                }
                KeyCode::Up => self.scroll(1),
                KeyCode::Down => self.scroll(-1),
                KeyCode::PageUp => self.scroll(page),
                KeyCode::PageDown => self.scroll(-page),
                KeyCode::Home => self.scroll(SCROLLBACK as isize),
                KeyCode::End => self.scroll(-(SCROLLBACK as isize)),
                KeyCode::Esc | KeyCode::Char('q') => {
                    self.parser.screen_mut().set_scrollback(0);
                    self.scroll_mode = false;
                }
                _ => {}
            }
            return;
        }
        if key.modifiers == KeyModifiers::ALT && key.code == KeyCode::Char('s') {
            self.scroll_mode = true;
            return;
        }
        let bytes = key_to_bytes(key, self.parser.screen().application_cursor());
        if !bytes.is_empty() {
            self.parser.screen_mut().set_scrollback(0);
            self.send(bytes);
        }
    }

    /// Asks the coding agent `text`, a line and Enter, only if it says it waits for one: never a
    /// shell, nor an agent at work or at a prompt, where Enter would answer it.
    pub fn tell(&mut self, text: &str) -> Result<(), String> {
        if self.kind == Kind::Shell {
            return Err("it's a shell, where a line runs anything: nothing is typed in it".into());
        }
        if !self.parser.callbacks().speaks {
            return Err("this agent doesn't say when it waits, so nothing is typed in it".into());
        }
        match self.status() {
            Status::Idle | Status::Done | Status::Error => {}
            Status::Working => return Err("the agent is working: tell it once it's done".into()),
            Status::Blocked => return Err("the agent waits for the user's answer".into()),
        }
        self.paste(&text.replace(['\r', '\n'], " "));
        self.send(b"\r".to_vec());
        Ok(())
    }

    pub fn paste(&mut self, text: &str) {
        self.seen();
        // Removes control characters, so pasted text can't end the bracket early and run commands.
        let clean: String = text
            .replace("\r\n", "\r")
            .replace('\n', "\r")
            .chars()
            .filter(|c| !c.is_control() || matches!(c, '\r' | '\t'))
            .collect();
        let bytes = if self.parser.screen().bracketed_paste() {
            format!("\x1b[200~{clean}\x1b[201~")
        } else {
            clean
        };
        self.parser.screen_mut().set_scrollback(0);
        self.send(bytes.into_bytes());
    }

    /// The http(s) URL at `column`, `row` of the window, if there's one. A URL too long for
    /// its row goes on at the start of the next.
    pub fn url_at(&self, column: u16, row: u16) -> Option<String> {
        let screen = self.parser.screen();
        let (rows, cols) = screen.size();
        let (rows, cols) = (rows.get(), cols.get());
        let (row, col) = (
            row.checked_sub(self.origin.1)?,
            column.checked_sub(self.origin.0)?,
        );
        if row >= rows || col >= cols {
            return None;
        }
        // One char per cell, so a char's index is its column.
        let text = |r: u16| -> Vec<char> {
            (0..cols)
                .map(|c| {
                    let cell = screen.cell(r, c);
                    (cell.and_then(|cell| cell.contents().chars().next())).unwrap_or(' ')
                })
                .collect()
        };
        // ponytail: a row whose text reaches the last 3 columns is taken to wrap onto the next,
        // so a URL that ends right there may get the next row's first word.
        let last_text = |r: u16| text(r).iter().rposition(|c| !c.is_whitespace());
        let wraps = |r: u16| r + 1 < rows && last_text(r) >= Some(cols.saturating_sub(3) as usize);
        let (mut first, mut last) = (row, row);
        while first > 0 && wraps(first - 1) {
            first -= 1;
        }
        while wraps(last) {
            last += 1;
        }
        let (mut chars, mut at) = (Vec::new(), None);
        for r in first..=last {
            let line = text(r);
            let start = match r {
                _ if r == first => 0,
                _ => line.iter().position(|c| !c.is_whitespace()).unwrap_or(0),
            };
            let end = match r {
                _ if r == last => line.len(),
                _ => last_text(r).map_or(start, |end| end + 1),
            };
            for (c, &ch) in line.iter().enumerate().take(end).skip(start) {
                if (r, c as u16) == (row, col) {
                    at = Some(chars.len());
                }
                chars.push(ch);
            }
        }
        let at = at?;
        let stop = |c: &char| c.is_whitespace() || matches!(c, '"' | '\'' | '<' | '>' | '`');
        if stop(&chars[at]) {
            return None;
        }
        let left = chars[..at].iter().rposition(stop).map_or(0, |i| i + 1);
        let right = chars[at..]
            .iter()
            .position(stop)
            .map_or(chars.len(), |i| at + i);
        let word: String = chars[left..right].iter().collect();
        let start = word.find("https://").or_else(|| word.find("http://"))?;
        let url = word[start..].trim_end_matches(['.', ',', ';', ':', '!', '?', ')', ']']);
        url.split_once("://")
            .is_some_and(|(_, rest)| !rest.is_empty())
            .then(|| url.to_owned())
    }

    /// The wheel at `column`, `row` of the window.
    pub fn wheel(&mut self, up: bool, column: u16, row: u16) {
        let screen = self.parser.screen();
        if screen.mouse_protocol_mode() != vt100::MouseProtocolMode::None {
            // Programs that read the mouse, like Claude Code, scroll themselves.
            let button = if up { 64 } else { 65 };
            let x = column.saturating_sub(self.origin.0) + 1;
            let y = row.saturating_sub(self.origin.1) + 1;
            let report = match screen.mouse_protocol_encoding() {
                vt100::MouseProtocolEncoding::Sgr => {
                    format!("\x1b[<{button};{x};{y}M").into_bytes()
                }
                vt100::MouseProtocolEncoding::Utf8 => {
                    let field = |v: u16| char::from_u32(32 + v as u32).unwrap_or(' ');
                    format!("\x1b[M{}{}{}", field(button), field(x), field(y)).into_bytes()
                }
                vt100::MouseProtocolEncoding::Default => {
                    let field = |v: u16| (32 + v).min(255) as u8;
                    [b'\x1b', b'[', b'M', field(button), field(x), field(y)].to_vec()
                }
            };
            self.send(report);
        } else if screen.alternate_screen() {
            // Full-screen programs like less have no scrollback, so the wheel moves them instead.
            let code = if up { KeyCode::Up } else { KeyCode::Down };
            let arrow = key_to_bytes(
                KeyEvent::new(code, KeyModifiers::NONE),
                self.parser.screen().application_cursor(),
            );
            self.send(arrow.repeat(3));
        } else {
            self.scroll(if up { 3 } else { -3 });
        }
    }

    /// Where the program's cursor is, if it shows one.
    pub fn cursor(&self) -> Option<(u16, u16)> {
        let screen = self.parser.screen();
        let shows = !screen.hide_cursor() && screen.scrollback() == 0 && !self.scroll_mode;
        let (row, col) = screen.cursor_position();
        shows.then_some((col, row))
    }

    /// Draws the screen into `area`, sized to fit it.
    pub fn draw(&mut self, frame: &mut Frame, area: Rect, focused: bool) {
        self.resize(area.height, area.width);
        self.origin = (area.x, area.y);
        crate::theme::typed(crate::theme::Type::Grid, area);
        let screen = self.parser.screen();
        // The widget draws its own cursor block. The real one looks right in every terminal.
        let mut hidden = Cursor::default();
        hidden.hide();
        frame.render_widget(PseudoTerminal::new(&Shown(screen)).cursor(hidden), area);
        crate::ui::join_flags(frame.buffer_mut(), area);
        if focused && let Some((col, row)) = self.cursor() {
            frame.set_cursor_position((
                area.x + col.min(area.width - 1),
                area.y + row.min(area.height - 1),
            ));
        }
        self.install = None;
        if self.parser.callbacks().asks_install && screen.scrollback() == 0 {
            // Below the line the answer is typed on.
            let row = (screen.cursor_position().0 + 1).min(area.height - 1);
            let label = format!(" Install {} ", self.kind.label());
            let button = Rect::new(area.x + 4, area.y + row, label.len() as u16, 1);
            let button = button.intersection(area);
            frame.render_widget(Paragraph::new(label).style(button_style()), button);
            self.install = Some(button);
        }
    }

    /// Answers the launch script's question with yes if `column`, `row` is on the Install
    /// button. Returns whether it was.
    pub fn click_install(&mut self, column: u16, row: u16) -> bool {
        let hit = (self.install).is_some_and(|button| button.contains((column, row).into()));
        if hit {
            self.install = None;
            self.send(b"y\r".to_vec());
        }
        hit
    }

    fn resize(&mut self, rows: u16, cols: u16) {
        if self.size != (rows, cols) {
            self.size = (rows, cols);
            let size = PtySize {
                rows,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            };
            let _ = self.master.resize(size);
            self.parser
                .screen_mut()
                .set_size(nonzero(rows), nonzero(cols));
        }
    }

    pub fn feed(&mut self, bytes: &[u8]) {
        self.parser.process(bytes);
        let reply = std::mem::take(&mut self.parser.callbacks_mut().reply);
        if !reply.is_empty() {
            self.send(reply);
        }
        self.output(Instant::now());
    }

    fn scroll(&mut self, delta: isize) {
        let current = self.parser.screen().scrollback() as isize;
        self.parser
            .screen_mut()
            .set_scrollback((current + delta).max(0) as usize);
    }
}

/// What a new pane of `kind` runs in `root`. Tests run `sh`, so they never start a real program.
/// `conversation` is Claude's, `resume_last` whether another agent picks up its last session.
fn program(
    kind: Kind,
    root: &Path,
    env: &[(String, String)],
    claude: (&str, &str),
    conversation: (&str, bool),
    resume_last: bool,
    prompt: Option<&str>,
) -> CommandBuilder {
    match kind {
        _ if cfg!(test) => {
            let mut command = CommandBuilder::new("/bin/sh");
            command.cwd(root);
            command
        }
        Kind::Shell => {
            // The user's login shell, with the git branch in its prompt.
            let mut command = CommandBuilder::new_default_prog();
            command.cwd(root);
            for (key, value) in env {
                command.env(key, value);
            }
            crate::shell::hook(&mut command);
            command
        }
        Kind::Claude => crate::claude::launch(root, env, claude, conversation, prompt),
        Kind::Agent(agent) => crate::claude::agent(agent, root, env, resume_last),
    }
}

/// vt100 sizes are never zero: a pane squeezed to nothing keeps one row or column.
fn nonzero(n: u16) -> NonZeroU16 {
    NonZeroU16::new(n).unwrap_or(NonZeroU16::MIN)
}

/// A vt100 screen as tui-term draws it, as tui-term's own vt100 feature would, but for the vt100
/// in use: tui-term 0.3 is built on 0.16.
// ponytail: delete it, with tui-term's `default-features = false`, once a tui-term release is
// built on this vt100.
struct Shown<'a>(&'a vt100::Screen);

#[repr(transparent)]
struct ShownCell(vt100::Cell);

impl tui_term::widget::Screen for Shown<'_> {
    type C = ShownCell;

    fn cell(&self, row: u16, col: u16) -> Option<&ShownCell> {
        let cell = self.0.cell(row, col)?;
        // SAFETY: ShownCell is a vt100::Cell, `repr(transparent)`.
        Some(unsafe { &*std::ptr::from_ref(cell).cast::<ShownCell>() })
    }

    fn hide_cursor(&self) -> bool {
        self.0.hide_cursor()
    }

    fn cursor_position(&self) -> (u16, u16) {
        let (row, col) = self.0.cursor_position();
        let scrolled = u16::try_from(self.0.scrollback()).unwrap_or(u16::MAX);
        (row.saturating_add(scrolled), col)
    }
}

impl tui_term::widget::Cell for ShownCell {
    fn has_contents(&self) -> bool {
        self.0.has_contents()
    }

    fn apply(&self, to: &mut buffer::Cell) {
        let cell = &self.0;
        if cell.has_contents() {
            to.set_symbol(cell.contents());
        }
        let mut modifier = Modifier::empty();
        for (on, it) in [
            (cell.bold(), Modifier::BOLD),
            (cell.italic(), Modifier::ITALIC),
            (cell.underline(), Modifier::UNDERLINED),
            (cell.inverse(), Modifier::REVERSED),
            (cell.dim(), Modifier::DIM),
        ] {
            modifier.set(it, on);
        }
        let color = |color| match color {
            vt100::Color::Default => Color::Reset,
            vt100::Color::Idx(i) => Color::Indexed(i),
            vt100::Color::Rgb(r, g, b) => Color::Rgb(r, g, b),
        };
        to.set_style(
            Style::reset()
                .fg(color(cell.fgcolor()))
                .bg(color(cell.bgcolor()))
                .add_modifier(modifier),
        );
    }
}

/// Starts `command` in a new terminal. `kind` names it until the program sets a title.
pub fn spawn(
    mut command: CommandBuilder,
    kind: Kind,
    number: u64,
    size: (u16, u16),
    tx: SyncSender<Event>,
) -> Result<Term, String> {
    fn text(err: impl std::fmt::Display) -> String {
        err.to_string()
    }
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let (rows, cols) = size;
    let pair = native_pty_system()
        .openpty(PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        })
        .map_err(text)?;
    command.env("TERM", "xterm-256color");
    command.env("COLORTERM", "truecolor");
    command.env("TERM_PROGRAM", "quantika");
    // This pane is the program's terminal, even when Quantika itself runs inside tmux.
    command.env_remove("TMUX");
    command.env_remove("TMUX_PANE");
    // A quantika-cli run in here is in this pane, not in the Quantika window.
    for name in [
        "QUANTIKA_APP",
        "QUANTIKA_PANE",
        "QUANTIKA_FRESH",
        crate::media::PIXEL_MOUSE,
    ] {
        command.env_remove(name);
    }
    // Nor the keys from the project's connections: an agent's shell never sees a secret.
    for var in crate::keys::applied() {
        command.env_remove(var);
    }
    // And `quantika-cli app` drives this Quantika.
    if let Some(path) = crate::control::PATH.get() {
        command.env(crate::control::VAR, path);
    }
    let child = pair.slave.spawn_command(command).map_err(text)?;
    drop(pair.slave);

    let mut reader = pair.master.try_clone_reader().map_err(text)?;
    let mut writer = pair.master.take_writer().map_err(text)?;

    // Writes go through their own thread: a program that isn't reading its input must
    // never be able to block the UI, for example while pasting a lot of text.
    let (input, queued) = mpsc::channel::<Vec<u8>>();
    thread::spawn(move || {
        while let Ok(bytes) = queued.recv() {
            if writer
                .write_all(&bytes)
                .and_then(|()| writer.flush())
                .is_err()
            {
                break;
            }
        }
    });
    thread::spawn(move || {
        let mut chunk = [0; READ_CHUNK];
        loop {
            match reader.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    let bytes = chunk[..n].to_vec();
                    if tx.send(Event::PtyOutput { id, bytes }).is_err() {
                        return;
                    }
                }
            }
        }
        let _ = tx.send(Event::PtyExit { id });
    });

    Ok(Term {
        id,
        kind,
        number,
        parser: vt100::Parser::new_with_callbacks(
            nonzero(rows),
            nonzero(cols),
            SCROLLBACK,
            Hooks::default(),
        ),
        input,
        master: pair.master,
        child,
        ended: false,
        size,
        origin: (0, 0),
        session: None,
        scroll_mode: false,
        install: None,
        last_key: None,
        last_output: Instant::now(),
        burst: None,
        guess: Status::Idle,
    })
}

/// Opens `url`, or a folder, with the system's default app. Not in tests.
pub fn open_url(url: &str) -> std::io::Result<()> {
    if cfg!(test) {
        return Ok(());
    }
    let program = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let mut child = Command::new(program)
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    thread::spawn(move || child.wait()); // Not left a zombie.
    Ok(())
}

/// A program that runs, as the Skills popover lists it.
pub struct Running {
    pub number: u64,
    pub title: String,
    pub kind: Kind,
    /// Claude's conversation id.
    pub session: Option<String>,
    pub active: bool,
}

/// The programs that run, each in the pane that holds its number.
pub struct Terminals {
    list: Vec<Term>,
    /// The number of the one that had the focus last, which skills go to.
    pub active: u64,
    next_number: u64,
    root: PathBuf,
    tx: SyncSender<Event>,
    /// Added to each new program's environment.
    pub env: Vec<(String, String)>,
    /// The agents whose next pane picks up its last session, while a layout reopens.
    pub resume_last: Vec<&'static crate::claude::Agent>,
    /// The model and effort new Claudes start with.
    pub model: String,
    pub effort: String,
}

impl Terminals {
    pub fn new(root: PathBuf, tx: SyncSender<Event>) -> Terminals {
        Terminals {
            list: Vec::new(),
            active: 0,
            next_number: 1,
            root,
            tx,
            env: Vec::new(),
            resume_last: Vec::new(),
            model: crate::claude::DEFAULT.0.to_owned(),
            effort: crate::claude::DEFAULT.1.to_owned(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn get(&self, number: u64) -> Option<&Term> {
        self.list.iter().find(|term| term.number == number)
    }

    pub fn get_mut(&mut self, number: u64) -> Option<&mut Term> {
        self.list.iter_mut().find(|term| term.number == number)
    }

    fn keep(&mut self, term: Term) -> u64 {
        self.next_number += 1;
        self.list.push(term);
        self.next_number - 1
    }

    /// A shell that starts in `dir`, for the Project popover. The app keeps it.
    pub fn shell_in(&self, dir: &Path) -> Result<Term, String> {
        let claude = (self.model.as_str(), self.effort.as_str());
        let command = program(
            Kind::Shell,
            dir,
            &self.env,
            claude,
            ("", false),
            false,
            None,
        );
        spawn(
            command,
            Kind::Shell,
            self.next_number,
            NEW_SIZE,
            self.tx.clone(),
        )
    }

    /// Starts a shell in `dir`. Returns its number.
    pub fn start_in(&mut self, dir: &Path) -> Result<u64, String> {
        self.shell_in(dir).map(|term| self.keep(term))
    }

    /// Starts `command`, as it is, in the project, for a pane that draws it. Returns its number.
    pub fn run(&mut self, mut command: CommandBuilder) -> Result<u64, String> {
        command.cwd(&self.root);
        let term = spawn(
            command,
            Kind::Shell,
            self.next_number,
            NEW_SIZE,
            self.tx.clone(),
        )?;
        Ok(self.keep(term))
    }

    /// Starts `kind` in the project. Claude goes on with the conversation `saved`, or else
    /// starts one of its own. Returns its number.
    /// Starts `kind`: Claude Code in its conversation `saved`, if there's one, and asked
    /// `prompt` first, if given.
    pub fn start(
        &mut self,
        kind: Kind,
        saved: Option<&str>,
        prompt: Option<&str>,
    ) -> Result<u64, String> {
        let session = (kind == Kind::Claude).then(|| {
            (saved.filter(|id| crate::claude::is_id(id)))
                .map_or_else(crate::claude::new_id, str::to_owned)
        });
        let id = session.as_deref().unwrap_or_default();
        let claude_dir = crate::claude::claude_dir();
        let resume =
            session.is_some() && crate::claude::conversation(&claude_dir, &self.root, id).is_file();
        let resume_last = match kind {
            Kind::Agent(agent) => (self.resume_last.iter().position(|a| *a == agent))
                .map(|index| self.resume_last.swap_remove(index))
                .is_some(),
            _ => false,
        };
        let claude = (self.model.as_str(), self.effort.as_str());
        let command = program(
            kind,
            &self.root,
            &self.env,
            claude,
            (id, resume),
            resume_last,
            prompt,
        );
        let mut term = spawn(command, kind, self.next_number, NEW_SIZE, self.tx.clone())?;
        term.session = session;
        Ok(self.keep(term))
    }

    /// Ends program `number`, as its pane closes.
    pub fn close(&mut self, number: u64) {
        self.list.retain(|term| term.number != number);
    }

    /// The programs, in the order they started.
    pub fn programs(&self) -> Vec<Running> {
        (self.list.iter())
            .map(|term| Running {
                number: term.number,
                title: term.title().to_owned(),
                kind: term.kind,
                session: term.session.clone(),
                active: term.number == self.active,
            })
            .collect()
    }

    /// How many of the programs with a number that's `wanted` are blocked, working, done and
    /// failed, for a tab.
    pub fn statuses(&self, wanted: impl Fn(u64) -> bool) -> [usize; 4] {
        let mut counts = [0; 4];
        for term in self.list.iter().filter(|term| wanted(term.number)) {
            match term.status() {
                Status::Blocked => counts[0] += 1,
                Status::Working => counts[1] += 1,
                Status::Done => counts[2] += 1,
                Status::Error => counts[3] += 1,
                Status::Idle => {}
            }
        }
        counts
    }

    /// Brings the programs' guesses up to `now`. Returns whether one changed.
    pub fn tick(&mut self, now: Instant) -> bool {
        (self.list.iter_mut()).fold(false, |changed, term| term.tick(now) | changed)
    }

    /// The number of the program whose terminal is `id`.
    pub fn number_of(&self, id: u64) -> Option<u64> {
        (self.list.iter().find(|term| term.id == id)).map(|term| term.number)
    }

    pub fn on_output(&mut self, id: u64, bytes: &[u8]) {
        if let Some(term) = self.list.iter_mut().find(|term| term.id == id) {
            term.feed(bytes);
        }
    }

    /// The number of the program that has just ended, for its pane to close.
    pub fn on_exit(&mut self, id: u64) -> Option<u64> {
        let term = self.list.iter_mut().find(|term| term.id == id)?;
        term.reap();
        Some(term.number)
    }
}

/// The icon beside a program's title for what it's doing: working, waiting on the user,
/// done or failed.
pub fn mark(status: Status) -> Span<'static> {
    let (icon, style) = match status {
        Status::Idle => return Span::raw(""),
        Status::Working => ("●", Style::new().fg(crate::theme::accent())),
        Status::Blocked => (
            "?",
            (Style::new().fg(Color::Black).bg(Color::Yellow)).add_modifier(Modifier::BOLD),
        ),
        Status::Done => ("✓", Style::new().fg(crate::theme::accent())),
        Status::Error => ("✗", Style::new().fg(crate::theme::FALL)),
    };
    Span::styled(icon, style)
}

/// The menu's chosen row and the Install button.
pub fn button_style() -> Style {
    (Style::new().bg(crate::theme::accent()).fg(Color::Black)).add_modifier(Modifier::BOLD)
}

/// The bytes a terminal sends for a key press.
pub fn key_to_bytes(key: KeyEvent, application_cursor: bool) -> Vec<u8> {
    let shift = key.modifiers.contains(KeyModifiers::SHIFT);
    let alt = key.modifiers.contains(KeyModifiers::ALT);
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    // xterm's modifier parameter: 1 + shift + 2*alt + 4*ctrl.
    let modifier = 1 + shift as u8 + 2 * alt as u8 + 4 * ctrl as u8;
    let csi_letter = |letter: char| -> Vec<u8> {
        if modifier > 1 {
            format!("\x1b[1;{modifier}{letter}").into_bytes()
        } else if application_cursor {
            format!("\x1bO{letter}").into_bytes()
        } else {
            format!("\x1b[{letter}").into_bytes()
        }
    };
    let csi_tilde = |number: u8| -> Vec<u8> {
        if modifier > 1 {
            format!("\x1b[{number};{modifier}~").into_bytes()
        } else {
            format!("\x1b[{number}~").into_bytes()
        }
    };
    let with_alt = |mut bytes: Vec<u8>| -> Vec<u8> {
        if alt {
            bytes.insert(0, 0x1b);
        }
        bytes
    };
    match key.code {
        KeyCode::Char(c) if ctrl => {
            let control = match c.to_ascii_lowercase() {
                c @ 'a'..='z' => c as u8 - b'a' + 1,
                ' ' | '@' | '2' => 0,
                '[' | '3' => 0x1b,
                '\\' | '4' => 0x1c,
                ']' | '5' => 0x1d,
                '^' | '6' => 0x1e,
                '_' | '-' | '7' => 0x1f,
                '?' | '8' => 0x7f,
                _ => return Vec::new(),
            };
            with_alt(vec![control])
        }
        KeyCode::Char(c) => with_alt(c.to_string().into_bytes()),
        // Meta+Enter, which Claude Code takes as a new line, as it does Option+Enter on macOS.
        KeyCode::Enter if shift => vec![0x1b, b'\r'],
        KeyCode::Enter => with_alt(vec![b'\r']),
        KeyCode::Tab => with_alt(vec![b'\t']),
        KeyCode::BackTab => b"\x1b[Z".to_vec(),
        // Words go as VS Code's terminal sends them: Ctrl+W back, Alt+D forward. Claude Code and
        // the shells take those, but a plain Backspace or Delete for 0x08 and CSI 3;5~.
        KeyCode::Backspace if ctrl => with_alt(vec![0x17]),
        KeyCode::Backspace => with_alt(vec![0x7f]),
        KeyCode::Esc => with_alt(vec![0x1b]),
        KeyCode::Up => csi_letter('A'),
        KeyCode::Down => csi_letter('B'),
        KeyCode::Right => csi_letter('C'),
        KeyCode::Left => csi_letter('D'),
        KeyCode::Home => csi_letter('H'),
        KeyCode::End => csi_letter('F'),
        KeyCode::Insert => csi_tilde(2),
        KeyCode::Delete if ctrl && !shift => with_alt(b"\x1bd".to_vec()),
        KeyCode::Delete => csi_tilde(3),
        KeyCode::PageUp => csi_tilde(5),
        KeyCode::PageDown => csi_tilde(6),
        KeyCode::F(n @ 1..=4) => {
            let letter = (b'P' + n - 1) as char;
            if modifier > 1 {
                format!("\x1b[1;{modifier}{letter}").into_bytes()
            } else {
                format!("\x1bO{letter}").into_bytes()
            }
        }
        KeyCode::F(n @ 5..=12) => csi_tilde([15, 17, 18, 19, 20, 21, 23, 24][n as usize - 5]),
        _ => Vec::new(),
    }
}

#[cfg(test)]
#[path = "../tests/unit/term.rs"]
mod tests;
