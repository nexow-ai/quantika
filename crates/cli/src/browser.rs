//! Chrome, headless, behind the project's browser panes: one for the project, on a profile of
//! its own in `~/.config/quantika/browser/`, outside the project's folder, so sites keep their
//! sign-ins and storage between runs and none of it goes where the project goes. Quantika speaks
//! Chrome's DevTools protocol to it over a pipe, `--remote-debugging-pipe`, never a port another
//! program could reach: JSON messages, each ended by a NUL. Each pane's page is a target of its
//! own, drawn from the frames `Page.startScreencast` sends.

use std::collections::{HashMap, VecDeque};
use std::fs;
use std::io::{BufRead, BufReader, PipeWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, SyncSender};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError, Weak};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64ct::{Base64, Encoding};
use quantika_data::os::{self, private_folder};
use serde_json::{Value, json};

use crate::app::Event;
use crate::programs;

/// Chromes, by the names `PATH` has them under, the first found used.
const PROGRAMS: [&str; 7] = [
    "google-chrome",
    "google-chrome-stable",
    "chromium",
    "chromium-browser",
    "brave-browser",
    "microsoft-edge",
    "microsoft-edge-stable",
];

/// And where macOS keeps them.
#[cfg(not(windows))]
const APPS: [&str; 4] = [
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    "/Applications/Chromium.app/Contents/MacOS/Chromium",
    "/Applications/Brave Browser.app/Contents/MacOS/Brave Browser",
    "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
];

/// And Windows, in one of the folders it has for programs.
#[cfg(windows)]
const APPS: [&str; 4] = [
    r"Google\Chrome\Application\chrome.exe",
    r"Chromium\Application\chrome.exe",
    r"BraveSoftware\Brave-Browser\Application\brave.exe",
    r"Microsoft\Edge\Application\msedge.exe",
];

pub const NO_CHROME: &str = "This runs in the Chrome, Chromium, Brave or Edge installed here, and \
                             there's none: install one.";

/// How long a session cookie is kept once Quantika keeps it: a project left longer signs in
/// again.
const KEPT_FOR: Duration = Duration::from_secs(30 * 24 * 3600);

/// How long an answer is waited for.
const WAIT: Duration = Duration::from_secs(10);

/// And the first, which waits for Chrome to start: long on a busy machine.
const START: Duration = Duration::from_secs(30);

/// And of Quantika's own screen, whose window its user sees by then: closing it on them, on a
/// machine out of memory, would be worse than waiting.
const SCREEN_START: Duration = Duration::from_secs(180);

/// The function Quantika's own screen calls to tell it something, with a string.
const TOLD: &str = "quantika";

/// The lines it said as errors that are kept, the last, to say why it ended.
const SAID: usize = 3;

/// The zooms a page steps through, as Chrome's own.
pub const ZOOMS: [f64; 13] = [
    0.5, 0.67, 0.75, 0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0,
];

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Where `root`'s browser keeps its profile: sign-ins, cookies, sites' storage. A folder only
/// the user opens.
pub fn profile(root: &Path) -> PathBuf {
    // Once: each test's settings are elsewhere.
    static FOLDER: OnceLock<PathBuf> = OnceLock::new();
    let folder = FOLDER.get_or_init(|| crate::session::config_path().with_file_name("browser"));
    folder.join(crate::claude::folder_name(root))
}

fn made(dir: &Path) -> Result<(), String> {
    let wrong = |err: std::io::Error| format!("{}: {err}", dir.display());
    private_folder(dir).map_err(wrong)
}

/// The zoom `root`'s pages are drawn at, 1 unless the user changed it.
pub fn zoom(root: &Path) -> f64 {
    let text = fs::read_to_string(profile(root).join("zoom")).unwrap_or_default();
    let zoom = text.trim().parse().unwrap_or(1.0);
    match (ZOOMS[0]..=ZOOMS[ZOOMS.len() - 1]).contains(&zoom) {
        true => zoom,
        false => 1.0,
    }
}

/// Keeps `zoom` for `root`'s pages.
pub fn set_zoom(root: &Path, zoom: f64) -> Result<(), String> {
    let dir = profile(root);
    made(&dir)?;
    fs::write(dir.join("zoom"), zoom.to_string()).map_err(|err| err.to_string())
}

/// The zoom after `zoom`, a step in or out.
pub fn step(zoom: f64, closer: bool) -> f64 {
    let next = match closer {
        true => ZOOMS.iter().find(|&&step| step > zoom + 0.001),
        false => ZOOMS.iter().rev().find(|&&step| step < zoom - 0.001),
    };
    next.copied().unwrap_or(zoom)
}

fn program() -> Option<PathBuf> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let folders: Vec<PathBuf> = match cfg!(windows) {
        true => ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"]
            .iter()
            .filter_map(|name| std::env::var_os(name).map(PathBuf::from))
            .collect(),
        false => vec![PathBuf::new()],
    };
    let mut apps = (APPS.iter()).flat_map(|app| folders.iter().map(move |folder| folder.join(app)));
    (PROGRAMS.iter())
        .find_map(|name| os::on_path(&path, name))
        .or_else(|| apps.find(|path| path.is_file()))
}

/// What the user agent says once it doesn't say Chrome runs headless: what Chrome itself says,
/// as it's said since Chrome 110, by its major version. A person browses here, and sites refuse
/// `HeadlessChrome`.
fn agent(program: &Path) -> Option<String> {
    let text = match cfg!(windows) {
        // It opens a window there, whatever it's asked. Its version is the name of a folder.
        true => (program.parent()?.read_dir().ok()?.flatten())
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .find(|name| name.split('.').count() == 4 && name.starts_with(char::is_numeric))?,
        false => {
            let mut asks = Command::new(program);
            let said = os::alone(asks.arg("--version"), Duration::from_secs(20)).ok()?;
            String::from_utf8_lossy(&said.stdout).into_owned()
        }
    };
    let major: u32 = text
        .split_whitespace()
        .find(|word| word.contains('.'))?
        .split('.')
        .next()?
        .parse()
        .ok()
        // Not Chromium's version, as Brave's may be: Chrome's own user agent then.
        .filter(|&major| major >= 100)?;
    let platform = match std::env::consts::OS {
        "macos" => "Macintosh; Intel Mac OS X 10_15_7",
        "windows" => "Windows NT 10.0; Win64; x64",
        _ => "X11; Linux x86_64",
    };
    Some(format!(
        "Mozilla/5.0 ({platform}) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/{major}.0.0.0 \
         Safari/537.36"
    ))
}

/// Whether another Chrome has `dir` open: another Quantika tab on the project, or a window.
fn locked(dir: &Path) -> bool {
    // On Windows a file, there while Chrome has it open.
    if cfg!(windows) {
        return dir.join("lockfile").exists();
    }
    // Chrome's lock is a link to `host-pid`, left behind when it crashes.
    let Ok(to) = fs::read_link(dir.join("SingletonLock")) else {
        return false;
    };
    let pid = to
        .to_string_lossy()
        .rsplit('-')
        .next()
        .unwrap_or_default()
        .to_owned();
    let pid = pid.parse().unwrap_or_default();
    programs::started_with(pid, &dir.to_string_lossy())
}

/// A frame of a page, as Chrome drew it.
pub struct Frame {
    /// A PNG, in base64.
    pub png: String,
    pub width: u32,
    pub height: u32,
}

/// The width and height of the PNG `png` is, in base64.
pub fn png_size(png: &str) -> Option<(u32, u32)> {
    let mut head = [0; 24];
    let head = Base64::decode(png.get(..32)?, &mut head).ok()?;
    if &head[..8] != b"\x89PNG\r\n\x1a\n" || &head[12..16] != b"IHDR" {
        return None;
    }
    let number =
        |at: usize| u32::from_be_bytes([head[at], head[at + 1], head[at + 2], head[at + 3]]);
    Some((number(16), number(20)))
}

/// A question a page asks: an alert, a confirm, a prompt or whether to leave it.
#[derive(Clone, Debug, PartialEq)]
pub struct Dialog {
    pub kind: String,
    pub message: String,
    pub default: String,
}

/// What Chrome said of a page.
#[derive(Default)]
pub struct Heard {
    /// The last frame not yet taken, and how many frames are owed an ack: Chrome sends none
    /// while two are.
    pub frame: Option<Frame>,
    owed: u32,
    /// The screencast the frames are of.
    cast: Value,
    pub url: String,
    pub title: String,
    pub dialog: Option<Dialog>,
    /// Pages it opened since it was last looked at: pop-ups, and links to open elsewhere.
    pub opened: Vec<Page>,
    /// What it told Quantika since then through [`TOLD`], the oldest first.
    pub told: Vec<String>,
    /// Why it isn't there, once it isn't: it closed, crashed, or never opened.
    pub gone: Option<String>,
}

/// A page in Chrome, its target, and what Chrome said of it.
#[derive(Default)]
pub struct Tab {
    target: OnceLock<String>,
    session: OnceLock<String>,
    heard: Mutex<Heard>,
    /// Whether it heard something since its pane last looked.
    news: AtomicBool,
}

impl Tab {
    /// Its session, once it's attached: what input goes to.
    pub fn session(&self) -> Option<&str> {
        self.session.get().map(String::as_str)
    }

    /// Changes what was heard, and wakes the app, once until the pane has looked: a flood of
    /// frames never fills its queue.
    fn tell(&self, tx: &SyncSender<Event>, change: impl FnOnce(&mut Heard)) {
        change(&mut lock(&self.heard));
        if !self.news.swap(true, Ordering::AcqRel) {
            let _ = tx.send(Event::Wake);
        }
    }

    /// What was heard, if something was since the last look.
    pub fn news(&self) -> Option<MutexGuard<'_, Heard>> {
        (self.news.swap(false, Ordering::AcqRel)).then(|| lock(&self.heard))
    }

    /// What was heard.
    pub fn heard(&self) -> MutexGuard<'_, Heard> {
        lock(&self.heard)
    }
}

/// A pane's page. Dropping it closes it in Chrome.
pub struct Page {
    tab: Arc<Tab>,
    chrome: Weak<Inner>,
}

impl std::ops::Deref for Page {
    type Target = Tab;

    fn deref(&self) -> &Tab {
        &self.tab
    }
}

impl Drop for Page {
    fn drop(&mut self) {
        let Some(inner) = self.chrome.upgrade() else {
            return;
        };
        lock(&inner.tabs).retain(|tab| !Arc::ptr_eq(tab, &self.tab));
        if let Some(target) = self.tab.target.get() {
            inner.send(None, "Target.closeTarget", json!({"targetId": target}));
        }
    }
}

/// What to do with an answer, once it comes. On the thread that reads Chrome: it mustn't wait.
type Then = Box<dyn FnOnce(Result<Value, String>) + Send>;

struct Inner {
    tx: SyncSender<Event>,
    input: OnceLock<Mutex<PipeWriter>>,
    child: Mutex<Option<Child>>,
    next: AtomicU64,
    waiting: Mutex<HashMap<u64, Then>>,
    tabs: Mutex<Vec<Arc<Tab>>>,
    /// Its start: done, or why it failed.
    ready: OnceLock<Result<(), String>>,
    ended: AtomicBool,
    errors: Mutex<VecDeque<String>>,
    /// Whether its session cookies are being kept now.
    keeping: AtomicBool,
    /// The downloads begun, by their guid: their names.
    downloads: Mutex<HashMap<String, String>>,
}

/// What a Chrome is for.
enum How {
    /// A project's pages: headless for its panes, or with this URL in a window of its own.
    Pages {
        root: PathBuf,
        window: Option<String>,
        zoom: f64,
    },
    /// Kwami's face, headless on the GPU, with a profile in this folder that's only its own.
    Face(PathBuf),
    /// Quantika's own screen, the page at this URL in a window with nothing around it, `full`
    /// screen or not, with a profile in this folder that's only its own.
    Screen {
        dir: PathBuf,
        url: String,
        full: bool,
    },
}

/// A Chrome that runs, headless for the panes, or in a window of its own.
pub struct Chrome {
    /// Which this is: a pane whose pages were in another opens them again.
    pub id: u64,
    pub zoom: f64,
    inner: Arc<Inner>,
}

impl Chrome {
    /// Starts one on `root`'s profile, headless, or with `window`'s URL in a window of its own.
    /// It starts on a thread of its own: [`Chrome::ended`] says when it couldn't.
    fn start(root: &Path, window: Option<&str>, tx: &SyncSender<Event>) -> Chrome {
        let (root, window, zoom) = (root.to_owned(), window.map(str::to_owned), zoom(root));
        Chrome::begin(How::Pages { root, window, zoom }, zoom, tx)
    }

    /// Starts one for Kwami's face, its profile in `dir`.
    pub fn face(dir: &Path, tx: &SyncSender<Event>) -> Chrome {
        Chrome::begin(How::Face(dir.to_owned()), 1.0, tx)
    }

    /// Starts one that shows `url`, a page of Quantika's own, in a window with nothing around it,
    /// its profile in `dir`. The page tells Quantika things by calling `quantika(text)`.
    pub fn screen(dir: &Path, url: &str, full: bool, tx: &SyncSender<Event>) -> (Chrome, Page) {
        let (dir, url) = (dir.to_owned(), url.to_owned());
        let how = How::Screen {
            dir,
            url: url.clone(),
            full,
        };
        let chrome = Chrome::begin(how, 1.0, tx);
        let page = chrome.inner.page(Tab::default());
        let (inner, tab) = (Arc::clone(&chrome.inner), Arc::clone(&page.tab));
        thread::spawn(move || {
            let shown = inner.started().and_then(|()| inner.shown(&tab, &url));
            if let Err(why) = shown {
                tab.tell(&inner.tx, |heard| heard.gone = Some(why));
            }
        });
        (chrome, page)
    }

    fn begin(how: How, zoom: f64, tx: &SyncSender<Event>) -> Chrome {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let inner = Arc::new(Inner {
            tx: tx.clone(),
            input: OnceLock::new(),
            child: Mutex::default(),
            next: AtomicU64::new(1),
            waiting: Mutex::default(),
            tabs: Mutex::default(),
            ready: OnceLock::new(),
            ended: AtomicBool::new(false),
            errors: Mutex::default(),
            keeping: AtomicBool::new(false),
            downloads: Mutex::default(),
        });
        let chrome = Chrome {
            id: NEXT.fetch_add(1, Ordering::Relaxed),
            zoom,
            inner: Arc::clone(&inner),
        };
        thread::spawn(move || {
            let started = launch(&inner, &how);
            if started.is_err() {
                inner.ended.store(true, Ordering::Release);
            }
            let _ = inner.ready.set(started);
            let _ = inner.tx.send(Event::Wake);
        });
        chrome
    }

    /// Whether it ended, or never started.
    pub fn ended(&self) -> bool {
        self.inner.ended.load(Ordering::Acquire)
    }

    /// Why it ended.
    /// Asked once it has, so Chrome's last words have been read. They're why only when it
    /// ended as it started; later, they're mostly its log's noise.
    pub fn why(&self) -> String {
        let Some(Err(why)) = self.inner.ready.get() else {
            return ENDED.to_owned();
        };
        let errors = lock(&self.inner.errors);
        match errors.back() {
            Some(last) if why == ENDED => {
                // Without its log's prefix: `[pid:thread:time:ERROR:file.cc:206] `.
                let said = last.rsplit_once("] ").map_or(&last[..], |(_, said)| said);
                format!("{why} It last said: {}", said.trim())
            }
            _ => why.clone(),
        }
    }

    /// Opens `url` in a page of its own, once Chrome has started.
    pub fn open(&self, url: &str) -> Page {
        let page = self.inner.page(Tab::default());
        let (inner, tab, url) = (
            Arc::clone(&self.inner),
            Arc::clone(&page.tab),
            url.to_owned(),
        );
        thread::spawn(move || {
            let opened = inner.started().and_then(|()| {
                let made = inner.call(
                    None,
                    "Target.createTarget",
                    json!({"url": "about:blank", "newWindow": true}),
                )?;
                let target = made["targetId"].as_str().ok_or("Chrome made no page")?;
                let _ = tab.target.set(target.to_owned());
                // Its pane closed meanwhile.
                if !lock(&inner.tabs)
                    .iter()
                    .any(|known| Arc::ptr_eq(known, &tab))
                {
                    inner.send(None, "Target.closeTarget", json!({"targetId": target}));
                    return Ok(());
                }
                inner.attach(&tab)?;
                let params = json!({"url": url});
                inner.call(tab.session(), "Page.navigate", params).map(drop)
            });
            if let Err(why) = opened {
                tab.tell(&inner.tx, |heard| heard.gone = Some(why));
            }
        });
        page
    }

    /// Sends `method` to `tab`'s page, its answer not waited for.
    pub fn send(&self, tab: &Tab, method: &str, params: Value) {
        if let Some(session) = tab.session() {
            self.inner.send(Some(session), method, params);
        }
    }

    /// Asks `method` of `tab`'s page, and has `then` take the answer, on another thread.
    pub fn ask(
        &self,
        tab: &Tab,
        method: &str,
        params: Value,
        then: impl FnOnce(Result<Value, String>) + Send + 'static,
    ) {
        match tab.session() {
            Some(session) => self
                .inner
                .ask(Some(session), method, params, Box::new(then)),
            None => then(Err("the page isn't open yet".into())),
        }
    }

    /// Acks the frames `tab` was sent, now one was drawn, so Chrome sends the next.
    pub fn ack(&self, tab: &Tab) {
        let (owed, cast) = {
            let mut heard = lock(&tab.heard);
            (std::mem::take(&mut heard.owed), heard.cast.clone())
        };
        for _ in 0..owed {
            let params = json!({"sessionId": cast});
            self.send(tab, "Page.screencastFrameAck", params);
        }
    }
}

impl Drop for Chrome {
    /// Keeps its session cookies and closes it, so it writes its profile; or ends it.
    fn drop(&mut self) {
        let inner = &self.inner;
        // Dropped once the lock is let go: a page they opened takes itself off the list.
        let tabs = std::mem::take(&mut *lock(&inner.tabs));
        drop(tabs);
        if inner.ready.wait().is_ok() && !self.ended() {
            let _ = inner.keep();
            let _ = inner.call(None, "Browser.close", json!({}));
        }
        let Some(mut child) = lock(&inner.child).take() else {
            return;
        };
        let until = Instant::now() + Duration::from_secs(3);
        while Instant::now() < until {
            if let Ok(Some(_)) = child.try_wait() {
                return;
            }
            thread::sleep(Duration::from_millis(20));
        }
        let _ = child.kill();
        let _ = child.wait();
    }
}

/// Runs Chrome and sets it up.
fn launch(inner: &Arc<Inner>, how: &How) -> Result<(), String> {
    if cfg!(test) {
        return Err("No Chrome in the tests.".into());
    }
    let program = program().ok_or(NO_CHROME)?;
    let (dir, window) = match how {
        How::Pages { root, window, .. } => (profile(root), window.as_deref()),
        How::Face(dir) => (dir.clone(), None),
        How::Screen { dir, url, .. } => (dir.clone(), Some(url.as_str())),
    };
    made(&dir)?;
    if matches!(how, How::Screen { .. }) && locked(&dir) {
        return Err("Quantika's glass screen is open already.".into());
    }
    if matches!(how, How::Pages { .. }) && locked(&dir) {
        return Err(
            "This project's browser is open elsewhere: in another Quantika tab on the \
                    project, or in its Chrome window. Close that first."
                .into(),
        );
    }
    let mut args = vec![
        "--remote-debugging-pipe".to_owned(),
        format!("--user-data-dir={}", dir.display()),
        "--no-first-run".into(),
        "--no-default-browser-check".into(),
    ];
    match (how, window) {
        (How::Screen { full, .. }, _) => {
            args.push(format!("--app={}", window.unwrap_or_default()));
            // Nothing of its own goes on the network, nor asks for the keyring.
            let flags = [
                "--disable-sync",
                "--disable-extensions",
                "--password-store=basic",
            ];
            args.extend(flags.map(str::to_owned));
            args.extend(["--disable-background-networking", "--class=quantika"].map(str::to_owned));
            args.extend(full.then(|| "--start-fullscreen".to_owned()));
        }
        (_, Some(url)) => args.push(url.to_owned()),
        // Drawn on the GPU, which headless Chrome leaves alone unless asked: in software, the
        // face takes several cores. Through EGL, with no display server: any, as Xvfb, can
        // leave it without WebGL.
        (How::Face(_), None) => {
            args.extend(["--headless=new", "--enable-gpu"].map(str::to_owned));
            args.extend(cfg!(target_os = "linux").then(|| "--use-angle=gles-egl".to_owned()));
            args.extend(["--force-device-scale-factor=1", "--mute-audio"].map(str::to_owned));
        }
        (How::Pages { zoom, .. }, None) => {
            args.push("--headless=new".into());
            // The only scale its frames are drawn at: emulating one only scales them down.
            args.push(format!("--force-device-scale-factor={zoom}"));
            if let Some(agent) = agent(&program) {
                args.push(format!("--user-agent={agent}"));
            }
        }
    }
    let started = os::over_pipes(&program, &args, |command| {
        // Without the keys the project's connections put in this one's environment, or the way to
        // drive the app: pages are the web's.
        for var in crate::keys::applied() {
            command.env_remove(var);
        }
        command.env_remove(crate::control::VAR);
        if let How::Face(_) = how {
            command.env_remove("DISPLAY").env_remove("WAYLAND_DISPLAY");
        }
    });
    let (mut child, input, out) = started.map_err(|err| format!("{}: {err}", program.display()))?;
    let errors = (child.stderr.take()).ok_or("Chrome started without its pipes")?;
    let _ = inner.input.set(Mutex::new(input));
    *lock(&inner.child) = Some(child);
    let said = Arc::clone(inner);
    thread::spawn(move || {
        for line in BufReader::new(errors).lines().map_while(Result::ok) {
            let mut errors = lock(&said.errors);
            errors.push_back(line);
            if errors.len() > SAID {
                errors.pop_front();
            }
        }
    });
    let reader = Arc::clone(inner);
    thread::spawn(move || {
        for said in messages(out) {
            reader.hear(said);
        }
        reader.end();
    });
    let start = match how {
        How::Screen { .. } => SCREEN_START,
        _ => START,
    };
    inner.call_within(
        start,
        None,
        "Target.setDiscoverTargets",
        json!({"discover": true}),
    )?;
    if window.is_some() {
        return Ok(());
    }
    if let How::Pages { root, .. } = how {
        let downloads = root.join("downloads");
        let params = json!({
            "behavior": "allow", "downloadPath": downloads, "eventsEnabled": true,
        });
        inner.call(None, "Browser.setDownloadBehavior", params)?;
    }
    // The page it opens with: the panes open their own.
    let targets = inner.call(None, "Target.getTargets", json!({}))?;
    for target in targets["targetInfos"].as_array().into_iter().flatten() {
        if target["type"] == "page" {
            let params = json!({"targetId": target["targetId"]});
            inner.send(None, "Target.closeTarget", params);
        }
    }
    Ok(())
}

/// The messages Chrome writes to `out`, each ended by a NUL, until it closes the pipe.
pub fn messages(out: impl Read) -> impl Iterator<Item = Value> {
    let mut out = BufReader::with_capacity(1 << 20, out);
    let mut message = Vec::new();
    std::iter::from_fn(move || {
        loop {
            message.clear();
            match out.read_until(0, &mut message) {
                Ok(0) | Err(_) => return None,
                Ok(_) => {}
            }
            if message.last() == Some(&0) {
                message.pop();
            }
            if let Ok(said) = serde_json::from_slice(&message) {
                return Some(said);
            }
        }
    })
}

/// `cookie`, as Chrome is to set it again to keep until `until`, seconds since 1970: a session
/// cookie that would end with Chrome, as sign-ins mostly are, then lasts. Set by a URL when it's
/// only its host's, so it stays only its host's, as a `domain` would widen it to its subdomains.
pub fn kept(cookie: &Value, until: f64) -> Value {
    let mut kept = json!({"expires": until});
    for key in [
        "name",
        "value",
        "path",
        "secure",
        "httpOnly",
        "sameSite",
        "priority",
        "sourceScheme",
        "sourcePort",
        "partitionKey",
    ] {
        if !cookie[key].is_null() {
            kept[key] = cookie[key].clone();
        }
    }
    let domain = cookie["domain"].as_str().unwrap_or_default();
    if domain.starts_with('.') {
        kept["domain"] = json!(domain);
    } else {
        let scheme = if cookie["secure"] == true {
            "https"
        } else {
            "http"
        };
        let path = cookie["path"].as_str().unwrap_or("/");
        kept["url"] = json!(format!("{scheme}://{domain}{path}"));
    }
    kept
}

impl Inner {
    fn ended(&self) -> bool {
        self.ended.load(Ordering::Acquire)
    }

    /// Waits for it to have started.
    fn started(&self) -> Result<(), String> {
        self.ready.wait().clone()
    }

    fn write(&self, id: u64, session: Option<&str>, method: &str, params: Value) -> bool {
        let mut message = json!({"id": id, "method": method, "params": params});
        if let Some(session) = session {
            message["sessionId"] = json!(session);
        }
        let Some(input) = self.input.get() else {
            return false;
        };
        let mut bytes = message.to_string().into_bytes();
        bytes.push(0);
        lock(input).write_all(&bytes).is_ok()
    }

    fn send(&self, session: Option<&str>, method: &str, params: Value) {
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        self.write(id, session, method, params);
    }

    fn ask(&self, session: Option<&str>, method: &str, params: Value, then: Then) {
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        lock(&self.waiting).insert(id, then);
        // Once it ended, nothing answers.
        if (self.ended() || !self.write(id, session, method, params))
            && let Some(then) = lock(&self.waiting).remove(&id)
        {
            then(Err("Chrome isn't running".into()));
        }
    }

    /// Asks, and waits for the answer: never on the app's thread.
    fn call(&self, session: Option<&str>, method: &str, params: Value) -> Result<Value, String> {
        self.call_within(WAIT, session, method, params)
    }

    fn call_within(
        &self,
        wait: Duration,
        session: Option<&str>,
        method: &str,
        params: Value,
    ) -> Result<Value, String> {
        let (tx, rx) = mpsc::channel();
        let then = Box::new(move |answer| drop(tx.send(answer)));
        self.ask(session, method, params, then);
        (rx.recv_timeout(wait)).map_err(|_| format!("Chrome didn't answer {method}"))?
    }

    /// Finds the page at `url` that Chrome opened with, as `tab`, and lets it call [`TOLD`].
    fn shown(&self, tab: &Tab, url: &str) -> Result<(), String> {
        let until = Instant::now() + SCREEN_START;
        let target = loop {
            let targets = self.call(None, "Target.getTargets", json!({}))?;
            let mut targets = targets["targetInfos"].as_array().into_iter().flatten();
            let ours = targets.find(|one| one["type"] == "page" && one["url"] == url);
            match ours.and_then(|one| one["targetId"].as_str()) {
                Some(target) => break target.to_owned(),
                None if Instant::now() > until => return Err("Chrome opened no window".into()),
                None => thread::sleep(Duration::from_millis(50)),
            }
        };
        let _ = tab.target.set(target);
        let session = self.session(tab)?;
        self.call(Some(session), "Runtime.enable", json!({}))?;
        self.call(Some(session), "Runtime.addBinding", json!({"name": TOLD}))?;
        Ok(())
    }

    /// Attaches to `tab`'s target: its session.
    fn session<'a>(&self, tab: &'a Tab) -> Result<&'a str, String> {
        let target = tab.target.get().ok_or("no page to attach to")?;
        let params = json!({"targetId": target, "flatten": true});
        let attached = self.call(None, "Target.attachToTarget", params)?;
        let session = attached["sessionId"]
            .as_str()
            .ok_or("Chrome didn't attach")?;
        Ok(tab.session.get_or_init(|| session.to_owned()))
    }

    /// Attaches to `tab`'s target, and has its frames sent.
    fn attach(&self, tab: &Tab) -> Result<(), String> {
        let session = self.session(tab)?;
        for (method, params) in [
            ("Page.enable", json!({})),
            // Each page acts as if it had the focus, as it does in its pane.
            (
                "Emulation.setFocusEmulationEnabled",
                json!({"enabled": true}),
            ),
            ("Page.startScreencast", json!({"format": "png"})),
        ] {
            self.call(Some(session), method, params)?;
        }
        // Attached: its pane sizes it.
        tab.tell(&self.tx, |_| {});
        Ok(())
    }

    /// `tab`, as a page of its, for a pane.
    fn page(self: &Arc<Self>, tab: Tab) -> Page {
        let tab = Arc::new(tab);
        lock(&self.tabs).push(Arc::clone(&tab));
        Page {
            tab,
            chrome: Arc::downgrade(self),
        }
    }

    fn tab(&self, by: impl Fn(&Tab) -> bool) -> Option<Arc<Tab>> {
        lock(&self.tabs).iter().find(|tab| by(tab)).cloned()
    }

    fn of_target(&self, target: &Value) -> Option<Arc<Tab>> {
        let target = target.as_str()?;
        self.tab(|tab| tab.target.get().is_some_and(|known| known == target))
    }

    /// Takes what Chrome said: an answer, or something that happened.
    fn hear(self: &Arc<Self>, mut said: Value) {
        if let Some(id) = said["id"].as_u64() {
            let then = lock(&self.waiting).remove(&id);
            if let Some(then) = then {
                then(match said["error"]["message"].as_str() {
                    Some(why) => Err(why.to_owned()),
                    None => Ok(said["result"].take()),
                });
            }
            return;
        }
        let session = said["sessionId"].as_str().map(str::to_owned);
        let of_session =
            || self.tab(|tab| tab.session().is_some() && tab.session() == session.as_deref());
        let method = said["method"].as_str().unwrap_or_default().to_owned();
        let params = &mut said["params"];
        match method.as_str() {
            "Page.screencastFrame" => {
                let Some(tab) = of_session() else { return };
                let Value::String(png) = params["data"].take() else {
                    return;
                };
                let Some((width, height)) = png_size(&png) else {
                    return;
                };
                let cast = params["sessionId"].take();
                tab.tell(&self.tx, |heard| {
                    heard.frame = Some(Frame { png, width, height });
                    (heard.owed, heard.cast) = (heard.owed + 1, cast);
                });
            }
            // Chrome says a page's title as it starts loading, the address until it's read, and
            // not the one it reads after.
            // ponytail: nor one a script sets later; ask on a timer if a pane's title lags.
            "Page.loadEventFired" => {
                let Some(tab) = of_session() else { return };
                let (tx, asked) = (self.tx.clone(), tab.clone());
                let params = json!({"expression": "document.title", "returnByValue": true});
                let then = move |answer: Result<Value, String>| {
                    let title = answer
                        .ok()
                        .and_then(|answer| answer["result"]["value"].as_str().map(str::to_owned));
                    if let Some(title) = title.filter(|title| !title.trim().is_empty()) {
                        asked.tell(&tx, |heard| heard.title = title);
                    }
                };
                self.ask(
                    session.as_deref(),
                    "Runtime.evaluate",
                    params,
                    Box::new(then),
                );
            }
            "Runtime.bindingCalled" if params["name"] == TOLD => {
                let (Some(tab), Some(told)) = (of_session(), params["payload"].as_str()) else {
                    return;
                };
                tab.tell(&self.tx, |heard| heard.told.push(told.to_owned()));
            }
            "Page.javascriptDialogOpening" => {
                let Some(tab) = of_session() else { return };
                let text = |key: &str| params[key].as_str().unwrap_or_default().to_owned();
                let dialog = Dialog {
                    kind: text("type"),
                    message: text("message"),
                    default: text("defaultPrompt"),
                };
                tab.tell(&self.tx, |heard| heard.dialog = Some(dialog));
            }
            "Page.javascriptDialogClosed" => {
                if let Some(tab) = of_session() {
                    tab.tell(&self.tx, |heard| heard.dialog = None);
                }
            }
            "Target.targetInfoChanged" => {
                let info = &params["targetInfo"];
                if info["type"] != "page" {
                    return;
                }
                if let Some(tab) = self.of_target(&info["targetId"]) {
                    let text = |key: &str| info[key].as_str().unwrap_or_default().to_owned();
                    let (url, title) = (text("url"), text("title"));
                    tab.tell(&self.tx, |heard| (heard.url, heard.title) = (url, title));
                }
                // A sign-in mostly ends on another page.
                self.keep_soon();
            }
            "Target.targetCreated" => {
                let info = &params["targetInfo"];
                let Some(opener) = (info["type"] == "page")
                    .then(|| self.of_target(&info["openerId"]))
                    .flatten()
                else {
                    return;
                };
                let tab = Tab::default();
                let _ = tab
                    .target
                    .set(info["targetId"].as_str().unwrap_or_default().into());
                let page = self.page(tab);
                let tab = Arc::clone(&page.tab);
                opener.tell(&self.tx, |heard| heard.opened.push(page));
                let inner = Arc::clone(self);
                thread::spawn(move || {
                    if let Err(why) = inner.attach(&tab) {
                        tab.tell(&inner.tx, |heard| heard.gone = Some(why));
                    }
                });
            }
            "Target.targetDestroyed" | "Target.targetCrashed" => {
                let crashed = method == "Target.targetCrashed";
                let Some(tab) = self.of_target(&params["targetId"]) else {
                    return;
                };
                lock(&self.tabs).retain(|known| !Arc::ptr_eq(known, &tab));
                let why = match crashed {
                    true => "The page crashed: F5 opens it again.",
                    false => "The page closed.",
                };
                tab.tell(&self.tx, |heard| heard.gone = Some(why.into()));
            }
            "Browser.downloadWillBegin" => {
                let text = |key: &str| params[key].as_str().unwrap_or_default().to_owned();
                lock(&self.downloads).insert(text("guid"), text("suggestedFilename"));
            }
            "Browser.downloadProgress" => {
                let (guid, state) = (&params["guid"], &params["state"]);
                let name = match state.as_str() {
                    Some("completed" | "canceled") => {
                        lock(&self.downloads).remove(guid.as_str().unwrap_or_default())
                    }
                    _ => None,
                };
                if let Some(name) = name {
                    let note = match *state == "completed" {
                        true => format!("Downloaded {name} to downloads/."),
                        false => format!("The download of {name} was canceled."),
                    };
                    let _ = self.tx.send(Event::Note(note));
                }
            }
            _ => {}
        }
    }

    /// It ended: nothing will answer what was asked.
    fn end(&self) {
        self.ended.store(true, Ordering::Release);
        let waiting: Vec<Then> = lock(&self.waiting).drain().map(|(_, then)| then).collect();
        for then in waiting {
            then(Err(ENDED.into()));
        }
        let _ = self.tx.send(Event::Wake);
    }

    /// Keeps the session cookies, on a thread, unless that's being done already.
    fn keep_soon(self: &Arc<Self>) {
        if self.keeping.swap(true, Ordering::AcqRel) {
            return;
        }
        let inner = Arc::clone(self);
        thread::spawn(move || {
            let _ = inner.keep();
            inner.keeping.store(false, Ordering::Release);
        });
    }

    /// Has the session cookies last, as Chrome would drop them when it starts again: sites
    /// keep their sign-ins between runs, as Chrome's "Continue where you left off" does. Chrome
    /// keeps them as it keeps any, encrypted where it can.
    // ponytail: kept after page changes and at the end; a sign-in by script that changes no page
    // is lost if Quantika is killed before it ends. Keep them on a timer too if that bites.
    fn keep(&self) -> Result<(), String> {
        let cookies = self.call(None, "Storage.getCookies", json!({}))?;
        let since = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        let until = (since + KEPT_FOR).as_secs_f64();
        let kept: Vec<Value> = (cookies["cookies"].as_array().into_iter().flatten())
            .filter(|cookie| cookie["session"] == true)
            .map(|cookie| kept(cookie, until))
            .collect();
        if kept.is_empty() {
            return Ok(());
        }
        let params = json!({"cookies": kept});
        self.call(None, "Storage.setCookies", params).map(drop)
    }
}

/// The project's Chrome, as the panes find it.
#[derive(Default)]
pub enum Browser {
    /// None started yet, or one that should start again.
    #[default]
    Off,
    /// Headless, for the panes.
    On(Chrome),
    /// In a window of its own on the profile, for what headless Chrome can't do: the panes
    /// wait for it to close.
    Window(Chrome),
    /// Why there's none: Enter in a pane tries again.
    Failed(String),
}

/// Why one ended, when Chrome said nothing more.
const ENDED: &str = "Chrome ended.";

/// What the panes say while Chrome is in a window.
pub const IN_WINDOW: &str = "This project's browser is in a Chrome window now, for what it can't \
                             do here: Google's sign-in, passkeys, picking files. Close that \
                             window, and the pages come back here, still signed in. Quitting \
                             Quantika closes it too.";

impl Browser {
    /// The Chrome the panes use, started if it wasn't, or why there's none.
    pub fn get(&mut self, root: &Path, tx: &SyncSender<Event>) -> Result<&Chrome, String> {
        match self {
            Browser::On(chrome) if chrome.ended() => *self = Browser::Failed(chrome.why()),
            Browser::Window(chrome) if chrome.ended() => {
                *self = match chrome.inner.ready.get() {
                    Some(Err(_)) => Browser::Failed(chrome.why()),
                    // Its window closed: back here.
                    _ => Browser::Off,
                }
            }
            _ => {}
        }
        if matches!(self, Browser::Off) {
            *self = Browser::On(Chrome::start(root, None, tx));
        }
        match self {
            Browser::On(chrome) => Ok(chrome),
            Browser::Window(_) => Err(IN_WINDOW.into()),
            Browser::Failed(why) => Err(why.clone()),
            Browser::Off => unreachable!("started above"),
        }
    }

    /// Lets the next look start Chrome again, when it failed.
    pub fn retry(&mut self) {
        if matches!(self, Browser::Failed(_)) {
            *self = Browser::Off;
        }
    }

    /// Closes it, for the next look to start it again, as at another zoom.
    pub fn restart(&mut self) {
        *self = Browser::Off;
    }

    /// Closes it, and opens the profile in a Chrome window, at `url`.
    pub fn window(&mut self, root: &Path, url: &str, tx: &SyncSender<Event>) {
        *self = Browser::Off;
        *self = Browser::Window(Chrome::start(root, Some(url), tx));
    }
}

#[cfg(test)]
#[path = "../tests/unit/browser.rs"]
mod tests;
