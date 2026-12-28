//! The Quantika app: the glass screen, which quantika-cli draws in a Chrome, or with `--terminal`,
//! or without a Chrome, a window that runs quantika-cli, a project per tab.
//!
//! In that window it's the same program as in a terminal. It draws everything, the window's tabs
//! included, and asks the window for what only a window does: see `tab.rs`.

mod backdrop;
mod gl;
mod intro;
mod keys;
mod paint;
mod tab;
mod window;

use std::error::Error;
use std::io::{BufRead, BufReader, IsTerminal, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, Ime, KeyEvent, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy};
use winit::keyboard::{Key, KeyCode, ModifiersState, NamedKey, PhysicalKey};
use winit::platform::modifier_supplement::KeyEventExtModifierSupplement;
use winit::window::WindowId;

use tab::{Look, Start, Tab};
use window::{OnBar, Win};

/// How many closed tabs Ctrl+Shift+R can bring back.
const CLOSED: usize = 20;
/// How long after a tap of AltGr a number goes to that tab, or of Alt an arrow to a pane.
const TAP: Duration = Duration::from_millis(1500);
/// Asked to close again within this, the window closes without quantika-cli's say.
const INSIST: Duration = Duration::from_secs(5);

/// What the threads tell the app.
pub enum Event {
    Output(u64, Vec<u8>),
    Exit(u64),
    /// Another `quantika` was started, in a folder or nowhere.
    Open(Option<PathBuf>),
    /// A wallpaper has been read.
    Wallpaper,
    /// Time for the welcome's next frame.
    Frame,
}

struct App {
    proxy: EventLoopProxy<Event>,
    clipboard: Option<arboard::Clipboard>,
    windows: Vec<Win>,
    /// The folder it was started on, until its first window opens.
    start: Option<Option<PathBuf>>,
    next_pane: u64,
    /// The projects of the tabs closed, the last last.
    closed: Vec<PathBuf>,
    mods: ModifiersState,
    /// When AltGr last went down, until another key, and whether it's down still.
    altgr: Option<(Instant, bool)>,
    /// The same for the left Alt, which tapped readies ← and → for one jump to a pane.
    alt: Option<(Instant, bool)>,
    /// Where the tabs are kept for the next start, and what was last written there.
    record: PathBuf,
    written: String,
    failed: Option<String>,
}

/// The tabs to reopen, each with the name Alt+R gave it, and which is in front.
type Kept = (Vec<(Start, Option<String>)>, usize);

/// The tabs `record` has whose folders are still there, every window's in one, so Quantika opens
/// as one window however many there were. The one in front is the first window's.
fn kept(record: &str) -> Kept {
    let Ok(Value::Array(windows)) = serde_json::from_str(record) else {
        return (Vec::new(), 0);
    };
    let (mut tabs, mut active, mut seen) = (Vec::new(), None, Vec::new());
    for window in &windows {
        let Some(list) = window["tabs"].as_array() else {
            continue;
        };
        for (index, tab) in list.iter().enumerate() {
            let root = tab["root"].as_str().map(PathBuf::from);
            let Some(root) = root.filter(|root| root.is_dir()) else {
                continue;
            };
            if active.is_none() && window["active"].as_u64() == Some(index as u64) {
                active = Some(tabs.len());
            }
            let again = seen.contains(&root);
            seen.push(root.clone());
            let name = tab["name"].as_str().map(str::to_owned);
            tabs.push((Start::Project(root, again), name));
        }
    }
    (tabs, active.unwrap_or(0))
}

impl App {
    /// The window and the tab with this pane.
    fn find(&self, pane: u64) -> Option<(usize, usize)> {
        (self.windows.iter().enumerate()).find_map(|(window, win)| {
            let tab = win.tabs.iter().position(|tab| tab.pane == pane)?;
            Some((window, tab))
        })
    }

    fn open_tab(&mut self, window: usize, start: &Start) -> Result<(), String> {
        let win = &mut self.windows[window];
        let look = win
            .front()
            .map_or_else(Look::default, |tab| tab.said().look.clone());
        let pane = self.next_pane;
        self.next_pane += 1;
        let tab = Tab::open(start, pane, win.tab_size(), look, self.proxy.clone())?;
        win.add(tab);
        self.remember();
        Ok(())
    }

    /// A new window with `start` in it. Without one it's still there, for more tabs.
    fn open_window(&mut self, event_loop: &ActiveEventLoop, start: &Start) -> Result<(), String> {
        let win = Win::new(event_loop, self.proxy.clone(), full_screen())
            .map_err(|err| format!("couldn't open a window: {err}"))?;
        self.windows.push(win);
        self.open_tab(self.windows.len() - 1, start)
    }

    /// The first window: `folder`'s, or else with the tabs there were, or else the last project's.
    fn begin(
        &mut self,
        event_loop: &ActiveEventLoop,
        folder: Option<PathBuf>,
    ) -> Result<(), String> {
        if let Some(folder) = folder {
            self.open_window(event_loop, &Start::Project(folder, false))?;
            self.welcome();
            return Ok(());
        }
        let record = std::fs::read_to_string(&self.record).unwrap_or_default();
        let (tabs, active) = kept(&record);
        for (index, (start, name)) in tabs.iter().enumerate() {
            match index {
                0 => self.open_window(event_loop, start)?,
                _ => self.open_tab(0, start)?,
            }
            let win = &mut self.windows[0];
            let at = win.active;
            win.tabs[at].name = name.clone();
        }
        if let Some(win) = self.windows.first_mut() {
            win.activate(active);
        }
        self.remember();
        if self.windows.is_empty() {
            self.open_window(event_loop, &Start::Last)?;
        }
        self.welcome();
        Ok(())
    }

    /// The welcome, in the window in front, unless the settings keep it away.
    fn welcome(&mut self) {
        if let Some(win) = self.windows.last_mut()
            && intro::wanted(&config_folder())
        {
            win.intro = Some(intro::Intro::new(self.proxy.clone()));
        }
    }

    /// Writes the tabs down, if they changed, for quantika-cli, which draws them, and for the next
    /// start. The last ones stay as they were.
    fn remember(&mut self) {
        let windows: Vec<Value> = (self.windows.iter())
            .filter(|win| !win.tabs.is_empty())
            .map(|win| {
                let tabs: Vec<Value> = (win.tabs.iter())
                    .map(|tab| {
                        let mut kept = json!({"pane": tab.pane, "title": tab.title()});
                        if let Some(root) = tab.root() {
                            kept["root"] = json!(root);
                            kept["agents"] = json!(tab.said().agents);
                        }
                        if let Some(name) = &tab.name {
                            kept["name"] = json!(name);
                        }
                        kept
                    })
                    .collect();
                json!({"active": win.active, "tabs": tabs})
            })
            .collect();
        let text = Value::Array(windows).to_string();
        if text != "[]" && text != self.written {
            if let Err(err) = tab::write(&self.record, &text) {
                eprintln!("quantika: {}: {err}", self.record.display());
            }
            self.written = text;
        }
    }

    /// Does what the quantika-cli in `pane` asks, or what a key does:
    ///
    /// `tab` and `window` open the welcome, `next`, `previous` and `activate` go to a tab, `project`
    /// to the one on a folder, which it opens if there's none, `move` takes it to a place in its
    /// window, `close`, `duplicate` and `rename` it, `reopen` brings back the one closed last,
    /// `fullscreen` fills the screen or comes down from it, `fill` fills it as the settings now say
    /// and `quit` closes them all, to be reopened. Those about a tab take its pane, or else are
    /// about the one in front.
    fn ask(&mut self, event_loop: &ActiveEventLoop, pane: u64, what: &str) -> Result<(), String> {
        let (what, rest) = what.split_once(' ').unwrap_or((what, ""));
        let (of, rest) = rest.split_once(' ').unwrap_or((rest, ""));
        let Some((window, tab)) = self.find(of.parse().unwrap_or(pane)) else {
            return Ok(());
        };
        let win = &mut self.windows[window];
        match what {
            "tab" => self.open_tab(window, &Start::Welcome)?,
            "window" => self.open_window(event_loop, &Start::Welcome)?,
            "next" => win.cycle(1),
            "previous" => win.cycle(-1),
            "activate" => win.activate(tab),
            "project" => {
                let root = PathBuf::from(rest);
                let on = |win: &Win| win.tabs.iter().position(|tab| tab.root() == Some(&root));
                let open = (self.windows.iter().enumerate())
                    .find_map(|(window, win)| Some((window, on(win)?)));
                match open {
                    Some((other, tab)) => {
                        self.windows[other].activate(tab);
                        if other != window {
                            self.windows[other].window.focus_window();
                        }
                    }
                    None => self.open_tab(window, &Start::Project(root, false))?,
                }
            }
            "move" => win.move_tab(tab, rest.parse().unwrap_or(tab)),
            "rename" => {
                win.tabs[tab].name = Some(rest.to_owned()).filter(|name| !name.is_empty());
                win.arrange();
            }
            // Its quantika-cli asks first about what's open in it.
            "close" => {
                win.activate(tab);
                let tab = &win.tabs[tab];
                tab.send(if tab.root().is_some() {
                    keys::CLOSE
                } else {
                    keys::QUIT
                });
            }
            "duplicate" => {
                let root = win.tabs[tab].root().map(Path::to_owned);
                let start = root.map_or(Start::Welcome, |root| Start::Project(root, true));
                self.open_tab(window, &start)?;
            }
            "reopen" => {
                while let Some(root) = self.closed.pop() {
                    if root.is_dir() {
                        let mut tabs = self.windows.iter().flat_map(|win| &win.tabs);
                        let again = tabs.any(|tab| tab.root() == Some(&root));
                        self.open_tab(window, &Start::Project(root, again))?;
                        break;
                    }
                }
            }
            // The whole screen unless the settings say otherwise: some desktops draw what's
            // behind as black then, which shows through at under 100% opacity.
            "fullscreen" => win.toggle_fill(full_screen()),
            "fill" => win.fill(Some(full_screen())),
            "quit" => {
                event_loop.exit();
                return Ok(());
            }
            _ => {}
        }
        self.remember();
        Ok(())
    }

    /// The same, saying so if it fails.
    fn act(&mut self, event_loop: &ActiveEventLoop, pane: u64, what: &str) {
        if let Err(err) = self.ask(event_loop, pane, what) {
            eprintln!("quantika: {err}");
        }
    }

    /// A tab's quantika-cli ended: the tab goes, then its window, then the app.
    fn exited(&mut self, event_loop: &ActiveEventLoop, pane: u64) {
        let Some((window, at)) = self.find(pane) else {
            return;
        };
        if let Some(root) = self.windows[window].remove(at).root() {
            self.closed.push(root.to_owned());
            let extra = self.closed.len().saturating_sub(CLOSED);
            self.closed.drain(..extra);
        }
        if self.windows[window].tabs.is_empty() {
            self.windows.remove(window);
        }
        if self.windows.is_empty() {
            return event_loop.exit();
        }
        self.remember();
    }

    fn paste(&mut self, window: usize) {
        let text = self
            .clipboard
            .as_mut()
            .and_then(|clipboard| clipboard.get_text().ok());
        if let (Some(text), Some(tab)) = (text, self.windows[window].front()) {
            tab.send(keys::paste(&text));
        }
    }

    /// The window's own keys. Returns what they ask, or `None` for quantika-cli's.
    fn shortcut(&mut self, window: usize, key: &KeyEvent) -> Option<String> {
        let (ctrl, alt, shift) = (
            self.mods.control_key(),
            self.mods.alt_key(),
            self.mods.shift_key(),
        );
        let number = match key.physical_key {
            PhysicalKey::Code(code) => [
                KeyCode::Digit1,
                KeyCode::Digit2,
                KeyCode::Digit3,
                KeyCode::Digit4,
                KeyCode::Digit5,
                KeyCode::Digit6,
                KeyCode::Digit7,
                KeyCode::Digit8,
                KeyCode::Digit9,
            ]
            .iter()
            .position(|&digit| digit == code),
            _ => None,
        };
        let win = &mut self.windows[window];
        let go_to = |number: usize| {
            let pane = win.tabs.get(number).map(|tab| tab.pane);
            pane.map_or(String::new(), |pane| format!("activate {pane}"))
        };
        // The project in front, whose screens its quantika-cli switches. The welcome has none: there
        // the same keys go between projects.
        let project = win.front().filter(|tab| tab.root().is_some());
        // AltGr held with an arrow, or tapped before one or a number: held, it types the number's
        // sign. Tapped, it readies one switch.
        if let Some((at, held)) = self.altgr.take() {
            let tapped = !held && at.elapsed() < TAP;
            let way = match &key.logical_key {
                Key::Named(NamedKey::ArrowLeft) => Some((true, "previous")),
                Key::Named(NamedKey::ArrowRight) => Some((true, "next")),
                Key::Named(NamedKey::ArrowUp) => Some((false, "previous")),
                Key::Named(NamedKey::ArrowDown) => Some((false, "next")),
                _ => None,
            };
            match way.filter(|_| held || tapped) {
                Some((screens, way)) => {
                    if held {
                        self.altgr = Some((at, held));
                    }
                    let Some(project) = project.filter(|_| screens) else {
                        return Some(way.into());
                    };
                    let next = way == "next";
                    project.send(if next {
                        keys::NEXT_SCREEN
                    } else {
                        keys::PREVIOUS_SCREEN
                    });
                    return Some(String::new());
                }
                None if tapped && !(ctrl || alt || shift) => {
                    if let Some(number) = number {
                        let Some(project) = project else {
                            return Some(go_to(number));
                        };
                        project.send(keys::screen(number));
                        return Some(String::new());
                    }
                }
                None => {}
            }
        }
        // Ctrl+Shift+9 goes to the last project, as in a browser.
        if ctrl
            && shift
            && !alt
            && let Some(number) = number
        {
            let last = win.tabs.len().saturating_sub(1);
            return Some(go_to(if number == 8 { last } else { number }));
        }
        let base = key.key_without_modifiers();
        let what = match (ctrl, alt, shift, &base) {
            (true, false, true, Key::Character(base)) => match base.to_lowercase().as_str() {
                "t" | "r" | "d" | "w" if project.is_some() => return None,
                "t" => "tab",
                "r" => "reopen",
                "d" => "duplicate",
                "w" => "close",
                "v" => {
                    self.paste(window);
                    ""
                }
                "+" | "=" => {
                    win.zoom(Some(1.0));
                    ""
                }
                _ => return None,
            },
            (true, false, false, Key::Character(base)) => {
                let by = match (base.as_str(), number, project) {
                    ("+" | "=", ..) => Some(1.0),
                    ("-", ..) => Some(-1.0),
                    ("0", ..) => None,
                    (_, Some(number), Some(project)) => {
                        project.send(keys::screen(number));
                        return Some(String::new());
                    }
                    _ => return None,
                };
                win.zoom(by);
                ""
            }
            (false, false, true, Key::Named(NamedKey::Insert)) => {
                self.paste(window);
                ""
            }
            (true, false, _, Key::Named(NamedKey::Tab | NamedKey::PageDown | NamedKey::PageUp))
                if project.is_some() =>
            {
                return None;
            }
            (true, false, false, Key::Named(NamedKey::Tab | NamedKey::PageDown)) => "next",
            (true, false, true, Key::Named(NamedKey::Tab)) => "previous",
            (true, false, false, Key::Named(NamedKey::PageUp)) => "previous",
            (false, true, false, Key::Named(NamedKey::Enter)) => "fullscreen",
            _ => return None,
        };
        Some(what.to_owned())
    }

    fn on_key(&mut self, event_loop: &ActiveEventLoop, window: usize, key: &KeyEvent) {
        let pressed = key.state == ElementState::Pressed;
        if key.logical_key == Key::Named(NamedKey::AltGraph) {
            self.altgr = match (pressed, self.altgr) {
                (true, _) => Some((Instant::now(), true)),
                (false, altgr) => altgr.map(|(at, _)| (at, false)),
            };
            return;
        }
        if key.physical_key == PhysicalKey::Code(KeyCode::AltLeft) {
            self.alt = match (pressed, self.alt) {
                (true, _) => Some((Instant::now(), true)),
                (false, alt) => alt.map(|(at, _)| (at, false)),
            };
            return;
        }
        if !pressed || self.mods.super_key() {
            return;
        }
        // Alt tapped, then ← or →: quantika-cli's Ctrl+Alt+← or →, the previous or next pane.
        let tapped = (self.alt.take()).is_some_and(|(at, held)| !held && at.elapsed() < TAP);
        let jump = tapped
            && self.mods.is_empty()
            && matches!(
                key.logical_key,
                Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowRight)
            );
        let what = (!jump).then(|| self.shortcut(window, key)).flatten();
        let Some(tab) = self.windows[window].front() else {
            return;
        };
        match what {
            Some(what) => {
                let pane = tab.pane;
                self.act(event_loop, pane, &what);
            }
            None => {
                let base = key.key_without_modifiers();
                let mods = match jump {
                    true => ModifiersState::CONTROL | ModifiersState::ALT,
                    false => self.mods,
                };
                tab.send(keys::encode(
                    &key.logical_key,
                    &base,
                    key.text.as_deref(),
                    mods,
                ));
            }
        }
    }

    /// The desktop closes a window: its quantika-cli asks first, as Ctrl+Q does. Asked twice, it
    /// closes, and the last one's tabs are kept.
    fn close(&mut self, event_loop: &ActiveEventLoop, window: usize) {
        let win = &mut self.windows[window];
        if win.closing.is_none_or(|at| at.elapsed() > INSIST) {
            win.closing = Some(Instant::now());
            if let Some(tab) = win.front() {
                tab.send(keys::QUIT);
            }
            return;
        }
        if self.windows.len() == 1 {
            return event_loop.exit();
        }
        self.windows.remove(window);
        self.remember();
    }
}

impl ApplicationHandler<Event> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(folder) = self.start.take()
            && let Err(err) = self.begin(event_loop, folder)
        {
            self.failed = Some(err);
            event_loop.exit();
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: Event) {
        match event {
            Event::Output(pane, bytes) => {
                let Some((window, at)) = self.find(pane) else {
                    return;
                };
                let win = &mut self.windows[window];
                let (asks, copied) = win.tabs[at].output(&bytes);
                if at == win.active {
                    win.arrange();
                } else {
                    win.window.request_redraw(); // Its title may be on the tabs' row.
                }
                if let (Some(text), Some(clipboard)) = (copied, &mut self.clipboard)
                    && let Err(err) = clipboard.set_text(text)
                {
                    eprintln!("quantika: couldn't copy: {err}");
                }
                for what in asks {
                    self.act(event_loop, pane, &what);
                }
                self.remember();
            }
            Event::Exit(pane) => self.exited(event_loop, pane),
            Event::Wallpaper => self.windows.iter_mut().for_each(Win::redraw),
            Event::Frame => self
                .windows
                .iter()
                .for_each(|win| win.window.request_redraw()),
            Event::Open(folder) => {
                let start = folder.map_or(Start::Welcome, |folder| {
                    let mut tabs = self.windows.iter().flat_map(|win| &win.tabs);
                    let again = tabs.any(|tab| tab.root() == Some(&folder));
                    Start::Project(folder, again)
                });
                if let Err(err) = self.open_window(event_loop, &start) {
                    eprintln!("quantika: {err}");
                }
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(window) = self.windows.iter().position(|win| win.window.id() == id) else {
            return;
        };
        let mods = self.mods;
        let win = &mut self.windows[window];
        match event {
            WindowEvent::RedrawRequested => {
                if let Err(err) = win.draw() {
                    eprintln!("quantika: couldn't draw: {err}");
                }
            }
            WindowEvent::Resized(_) => win.arrange(),
            WindowEvent::ScaleFactorChanged { .. } => win.rescale(),
            WindowEvent::Focused(focused) => win.focus(focused),
            WindowEvent::CloseRequested => self.close(event_loop, window),
            WindowEvent::ModifiersChanged(mods) => self.mods = mods.state(),
            WindowEvent::KeyboardInput {
                event,
                is_synthetic: false,
                ..
            } => self.on_key(event_loop, window, &event),
            WindowEvent::Ime(Ime::Commit(text)) => {
                if let Some(tab) = win.front() {
                    tab.send(text);
                }
            }
            // A file dropped on the window pastes its path, as in a terminal.
            WindowEvent::DroppedFile(path) => {
                if let Some(tab) = win.front() {
                    tab.send(keys::paste(&path.to_string_lossy()));
                }
            }
            WindowEvent::CursorMoved { position, .. } => win.mouse_moved(position, mods),
            WindowEvent::CursorLeft { .. } => win.mouse_left(mods),
            WindowEvent::MouseWheel { delta, .. } => win.mouse_wheel(delta, mods),
            WindowEvent::MouseInput { state, button, .. } => {
                let down = state == ElementState::Pressed;
                let on = win.mouse_button(button, down, mods);
                let front = win.front().map(|tab| tab.pane);
                let pane = match on {
                    Some(OnBar::Tab(tab)) => Some(win.tabs[tab].pane),
                    Some(OnBar::New) => front,
                    None => None,
                };
                let Some(pane) = pane else { return };
                let what = match (on, button) {
                    (Some(OnBar::New), _) => "tab",
                    (_, MouseButton::Middle) => "close",
                    _ => "activate",
                };
                self.act(event_loop, pane, what);
            }
            _ => {}
        }
    }
}

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

/// Where quantika-cli's settings are, too: its `session::config_path`.
fn config_folder() -> PathBuf {
    (std::env::var_os("XDG_CONFIG_HOME").filter(|folder| !folder.is_empty()))
        .map(PathBuf::from)
        .or_else(|| Some(home()?.join(".config")))
        .unwrap_or_else(|| ".".into())
        .join("quantika")
}

/// Whether windows fill the whole screen, over the desktop's bars: unless the settings say
/// `"full_screen": false`.
fn full_screen() -> bool {
    let settings = std::fs::read_to_string(config_folder().join("config.json"));
    let settings: Value = serde_json::from_str(&settings.unwrap_or_default()).unwrap_or_default();
    settings["full_screen"] != false
}

/// The folder to open: the one given, or else the one it's started in, unless that's home or `/`,
/// where its icon starts it.
fn folder(given: Option<PathBuf>) -> Result<Option<PathBuf>, String> {
    let folder = given.clone().or_else(|| std::env::current_dir().ok());
    let Some(folder) = folder else {
        return Ok(None);
    };
    let found = folder.canonicalize().ok().filter(|folder| folder.is_dir());
    let Some(found) = found else {
        let usage = "usage: quantika [--terminal] [folder]";
        return Err(format!("{} isn't a folder\n{usage}", folder.display()));
    };
    let home = home().and_then(|home| home.canonicalize().ok());
    let nowhere = found.parent().is_none() || Some(&found) == home.as_ref();
    Ok((given.is_some() || !nowhere).then_some(found))
}

/// Shows the glass screen, on `folder` or else the project it had, until it's closed. Returns
/// whether it opened: quantika-cli ends with 1 when it couldn't, as with no Chrome here.
fn glass(folder: Option<&Path>) -> bool {
    let ended = Command::new(tab::cli()).arg("glass").args(folder).status();
    ended.is_ok_and(|ended| ended.code() != Some(1))
}

/// Has the Quantika that's running open `folder`, as one keeps all the windows' tabs. Returns
/// whether one is.
fn hand_over(socket: &Path, folder: Option<&Path>) -> bool {
    let Ok(mut stream) = UnixStream::connect(socket) else {
        return false;
    };
    let folder = folder.map_or(String::new(), |folder| {
        folder.to_string_lossy().into_owned()
    });
    stream.write_all(format!("{folder}\n").as_bytes()).is_ok()
}

fn listen(socket: &Path, proxy: EventLoopProxy<Event>) -> std::io::Result<()> {
    let _ = std::fs::remove_file(socket); // One that crashed left it: none answered.
    let listener = UnixListener::bind(socket)?;
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut line = String::new();
            if BufReader::new(stream).read_line(&mut line).is_err() {
                continue;
            }
            let folder = Some(PathBuf::from(line.trim_end_matches('\n')));
            let folder = folder.filter(|folder| folder.is_dir());
            if proxy.send_event(Event::Open(folder)).is_err() {
                break;
            }
        }
    });
    Ok(())
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut args: Vec<_> = std::env::args_os().skip(1).collect();
    if (args.first()).is_some_and(|arg| arg == "-V" || arg == "--version") {
        println!("quantika {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let terminal = args.iter().position(|arg| arg == "--terminal");
    let terminal = terminal.map(|at| args.remove(at));
    let folder = folder(args.into_iter().next().map(PathBuf::from))?;
    // Away from the shell it was typed in, which gets its prompt back at once, and whose end
    // leaves the window open. What goes wrong still shows there.
    if std::io::stdin().is_terminal() {
        let mut command = Command::new(std::env::current_exe()?);
        command
            .args(&terminal)
            .args(&folder)
            .stdin(Stdio::null())
            .stdout(Stdio::null());
        command.process_group(0).spawn()?;
        return Ok(());
    }
    if terminal.is_none() && glass(folder.as_deref()) {
        return Ok(());
    }
    let config = config_folder();
    let socket = (std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from))
        .filter(|folder| folder.is_dir())
        .unwrap_or_else(|| config.clone())
        .join("quantika-window.sock");
    if hand_over(&socket, folder.as_deref()) {
        return Ok(());
    }
    let event_loop = EventLoop::<Event>::with_user_event().build()?;
    let proxy = event_loop.create_proxy();
    if let Err(err) = listen(&socket, proxy.clone()) {
        eprintln!("quantika: {}: {err}", socket.display());
    }
    let mut app = App {
        proxy,
        clipboard: arboard::Clipboard::new().ok(),
        windows: Vec::new(),
        start: Some(folder),
        next_pane: 1,
        closed: Vec::new(),
        mods: ModifiersState::empty(),
        altgr: None,
        alt: None,
        record: config.join("window.json"),
        written: String::new(),
        failed: None,
    };
    event_loop.run_app(&mut app)?;
    let _ = std::fs::remove_file(&socket);
    app.failed.map_or(Ok(()), |err| Err(err.into()))
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("quantika: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kept_tabs_are_reopened_where_their_folders_are() {
        let here = std::env::temp_dir().canonicalize().unwrap();
        let record = json!([
            {"active": 2, "tabs": [
                {"pane": 1, "root": "/gone/away"},
                {"pane": 2, "root": here},
                {"pane": 3, "root": here, "name": "again"},
                {"pane": 4, "title": "Quantika"},
            ]},
            {"active": 0, "tabs": [{"pane": 9, "title": "Quantika"}, {"pane": 10, "root": here}]},
        ]);
        let tab = |again, name: Option<&str>| {
            (Start::Project(here.clone(), again), name.map(str::to_owned))
        };
        // The second window's tab joins the first's, which keeps its tab in front.
        let tabs = vec![tab(false, None), tab(true, Some("again")), tab(true, None)];
        assert_eq!(kept(&record.to_string()), (tabs, 1));
        assert!(kept("[").0.is_empty());
    }
}
