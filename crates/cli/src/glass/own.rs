//! What's behind the panels of the web, the projects and the computer. A page of the web is drawn
//! by a headless Chrome of the project's own, and the screen's page is only given pictures of it.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::SyncSender;

use base64ct::{Base64, Encoding};
use serde_json::{Value, json};

use crate::app::{self, Event};
use crate::browser::{self, Browser, Page};
use crate::panes::browser::{SELECTION, address, key_events};
use crate::usage::{Tile, Usage};
use crate::{control, projects, session, welcome, widget};

/// The largest picture a widget shows.
const PICTURE: u64 = 8 << 20;

/// The web in the Browser's panel.
pub struct Site {
    root: PathBuf,
    tx: SyncSender<Event>,
    browser: Browser,
    /// Where it was sent, once it was.
    url: Option<String>,
    /// The page, then those it opened, the last on top.
    pages: Vec<Page>,
    /// The Chrome they're in.
    chrome: u64,
    why: Option<String>,
    /// The panel's size, and the page that was given it.
    size: (u32, u32),
    sized: Option<String>,
    /// The last picture, and whether the screen has yet to be given it.
    picture: String,
    fresh: bool,
}

impl Site {
    pub fn new(root: &Path, tx: SyncSender<Event>) -> Site {
        Site {
            root: root.to_owned(),
            tx,
            browser: Browser::default(),
            url: None,
            pages: Vec::new(),
            chrome: 0,
            why: None,
            size: (0, 0),
            sized: None,
            picture: String::new(),
            fresh: false,
        }
    }

    /// The screen's page is another now, which has no picture yet.
    pub fn forget(&mut self) {
        self.fresh = !self.picture.is_empty();
    }

    fn send(&self, method: &str, params: Value) {
        if let (Browser::On(chrome), Some(page)) = (&self.browser, self.pages.last()) {
            chrome.send(page, method, params);
        }
    }

    fn close(&mut self) {
        self.pages.clear();
        (self.sized, self.picture, self.fresh) = (None, String::new(), false);
    }

    /// What the user did to the page, or to the panel around it.
    pub fn on_touch(&mut self, touched: &Value) -> Result<(), String> {
        let word = |key: &str| touched[key].as_str().unwrap_or_default();
        let number = |key: &str| touched[key].as_f64().unwrap_or_default();
        let zoom = match &self.browser {
            Browser::On(chrome) => chrome.zoom,
            _ => 1.0,
        };
        let (x, y) = (number("x") / zoom, number("y") / zoom);
        let held = touched["held"].as_u64().unwrap_or_default() & 15;
        let button = Some(word("button")).filter(|one| ["left", "middle", "right"].contains(one));
        let mouse = |kind: &str| {
            json!({"type": kind, "x": x, "y": y, "modifiers": held,
                "button": button.unwrap_or("none"),
                "buttons": touched["buttons"].as_u64().unwrap_or_default() & 7,
                "clickCount": touched["count"].as_u64().unwrap_or_default().min(3)})
        };
        let script = |script: &str| json!({"expression": script});
        match word("act") {
            "go" => {
                let url = address(word("url"))?;
                match self.pages.is_empty() || self.why.is_some() {
                    true => {
                        self.browser.retry();
                        self.close();
                        self.why = None;
                    }
                    false => self.send("Page.navigate", json!({"url": url})),
                }
                self.url = Some(url);
            }
            "again" => {
                self.browser.retry();
                self.close();
                self.why = None;
            }
            "back" => self.send("Runtime.evaluate", script("history.back()")),
            "forward" => self.send("Runtime.evaluate", script("history.forward()")),
            "reload" => self.send("Page.reload", json!({})),
            "closer" | "farther" | "own" => {
                let zoom = match word("act") {
                    "own" => 1.0,
                    act => browser::step(zoom, act == "closer"),
                };
                browser::set_zoom(&self.root, zoom)?;
                self.browser.restart();
            }
            // What headless Chrome can't do, such as Google's sign-in.
            "window" => {
                let url = self.url.clone().unwrap_or_default();
                self.close();
                self.browser.window(&self.root, &url, &self.tx);
            }
            // The page a page opened, over it.
            "shut" if self.pages.len() > 1 => {
                self.pages.pop();
                (self.sized, self.fresh) = (None, false);
            }
            "size" => {
                self.size = (number("x") as u32, number("y") as u32);
                self.sized = None;
            }
            "mouse" => {
                let kind = word("type");
                if ["mousePressed", "mouseReleased", "mouseMoved"].contains(&kind) {
                    self.send("Input.dispatchMouseEvent", mouse(kind));
                }
            }
            "wheel" => {
                let mut event = mouse("mouseWheel");
                (event["deltaX"], event["deltaY"]) = (json!(number("dx")), json!(number("dy")));
                self.send("Input.dispatchMouseEvent", event);
            }
            // A letter as a key, which a page may listen for. More than one was pasted, or composed.
            "text" => {
                let text = word("text");
                let mut letters = text.chars();
                match (letters.next(), letters.next()) {
                    (Some(letter), None) => {
                        for event in key_events(app::typed(letter)) {
                            self.send("Input.dispatchKeyEvent", event);
                        }
                    }
                    _ => self.send("Input.insertText", json!({"text": text})),
                }
            }
            "key" => {
                let Some(key) = super::apps::key(touched) else {
                    return Ok(());
                };
                if touched["ctrl"] == true && ["c", "x"].contains(&word("key")) {
                    self.copy();
                }
                for event in key_events(key) {
                    self.send("Input.dispatchKeyEvent", event);
                }
            }
            "answer" => {
                let params = json!({"accept": touched["yes"] == true, "promptText": word("text")});
                self.send("Page.handleJavaScriptDialog", params);
            }
            // Chrome draws the next picture once this one was shown.
            "drawn" => {
                if let (Browser::On(chrome), Some(page)) = (&self.browser, self.pages.last()) {
                    chrome.ack(page);
                }
            }
            _ => {}
        }
        self.look();
        Ok(())
    }

    /// Has what's selected copied. Asked before the key goes, as it may cut it.
    fn copy(&self) {
        let (Browser::On(chrome), Some(page)) = (&self.browser, self.pages.last()) else {
            return;
        };
        let tx = self.tx.clone();
        let params = json!({"expression": SELECTION, "returnByValue": true});
        chrome.ask(page, "Runtime.evaluate", params, move |answer| {
            let answer = answer.unwrap_or_default();
            let text = answer["result"]["value"].as_str().unwrap_or_default();
            if !text.is_empty() {
                let _ = tx.send(Event::Copy(text.to_owned()));
            }
        });
    }

    /// Takes what Chrome said of its pages, and starts it for the first.
    pub fn look(&mut self) {
        let Some(url) = self.url.clone() else {
            return;
        };
        let chrome = match self.browser.get(&self.root, &self.tx) {
            Ok(chrome) => chrome,
            Err(why) => {
                self.why = Some(why);
                self.chrome = 0;
                return self.close();
            }
        };
        if self.chrome != chrome.id {
            self.chrome = chrome.id;
            self.pages.clear();
            (self.sized, self.why) = (None, None);
        }
        if self.pages.is_empty() && self.why.is_none() {
            self.pages.push(chrome.open(&url));
        }
        let mut at = 0;
        while at < self.pages.len() {
            let Some(mut heard) = self.pages[at].news() else {
                at += 1;
                continue;
            };
            let web = heard.url.starts_with("https://") || heard.url.starts_with("http://");
            if at == 0 && web {
                self.url = Some(heard.url.clone());
            }
            let (frame, gone) = (heard.frame.take(), heard.gone.take());
            let opened = std::mem::take(&mut heard.opened);
            drop(heard);
            if let Some(frame) = frame
                && at + 1 == self.pages.len()
            {
                (self.picture, self.fresh) = (frame.png, true);
            }
            if let Some(why) = gone {
                // It goes, with those it opened.
                self.pages.truncate(at);
                self.sized = None;
                if at == 0 {
                    self.why = Some(why);
                }
                break;
            }
            if !opened.is_empty() {
                self.sized = None;
                self.pages.extend(opened);
            }
            at += 1;
        }
        if let Some(page) = self.pages.last()
            && let Some(session) = page.session()
            && self.sized.as_deref() != Some(session)
            && self.size.0 > 0
        {
            let across = |size: u32| ((f64::from(size) / chrome.zoom) as u32).max(1);
            let params = json!({"width": across(self.size.0), "height": across(self.size.1),
                "deviceScaleFactor": 0, "mobile": false});
            chrome.send(page, "Emulation.setDeviceMetricsOverride", params);
            self.sized = Some(session.to_owned());
        }
    }

    /// The panel's state, for the screen's page.
    pub fn state(&self) -> Value {
        let Some(url) = &self.url else {
            return Value::Null;
        };
        let (mut at, mut title, mut dialog) = (url.clone(), String::new(), Value::Null);
        if let Some(page) = self.pages.last() {
            let heard = page.heard();
            title.clone_from(&heard.title);
            if self.pages.len() > 1 {
                at.clone_from(&heard.url);
            }
            if let Some(one) = &heard.dialog {
                dialog = json!({"kind": one.kind, "message": one.message, "default": one.default});
            }
        }
        json!({"url": at, "title": title, "why": self.why, "dialog": dialog,
            "over": self.pages.len() > 1})
    }

    /// What gives the screen's page the last picture, if it hasn't got it.
    pub fn script(&mut self) -> Option<String> {
        std::mem::take(&mut self.fresh)
            .then(|| format!("window.glass&&glass.frame({})", json!(self.picture)))
    }
}

/// The user's projects, and the one that's open here.
pub fn projects() -> Result<Value, String> {
    let here = std::env::current_dir().map_err(|err| err.to_string())?;
    let home = welcome::home();
    let all = projects::list(&session::config_path(), &here, &control::open_roots());
    let all: Vec<Value> = (all.iter())
        .map(|one| {
            json!({"root": one.root, "short": welcome::tilde(&one.root, &home),
                "name": one.root.file_name().unwrap_or_default().to_string_lossy(),
                "tag": one.tag, "worked": one.worked, "runs": one.runs, "open": one.open,
                "strategies": one.strategies, "screens": one.screens})
        })
        .collect();
    Ok(json!({"here": here, "all": all}))
}

/// The folder projects go in: the settings', or else one in the user's documents, made now.
fn folder() -> Result<PathBuf, String> {
    let config = session::config_path();
    let mut settings = session::load_config(&config);
    if let Some(folder) = settings["projects"].as_str() {
        return Ok(PathBuf::from(folder));
    }
    let folder = welcome::suggested(&welcome::home());
    fs::create_dir_all(&folder).map_err(|err| err.to_string())?;
    settings["projects"] = json!(folder);
    session::save_config(&config, &settings)?;
    Ok(folder)
}

/// The project to open when none is given: the one `kept` says the screen had, or else the one
/// worked in last, or any there is, or else a first one, made now.
pub fn last(kept: &Value) -> Result<PathBuf, String> {
    let had = kept["root"].as_str().map(PathBuf::from);
    if let Some(root) = had.filter(|root| root.is_dir()) {
        return Ok(root);
    }
    let config = session::config_path();
    let settings = session::load_config(&config);
    let inside = settings["projects"].as_str().map(Path::new);
    let found = welcome::find_projects(&welcome::home(), &config, inside, false);
    if let Some((root, _)) = found.into_iter().find(|(root, _)| root.is_dir()) {
        return Ok(root);
    }
    let root = folder()?.join("first");
    welcome::start_project(&root).map_err(|err| err.to_string())?;
    Ok(root)
}

/// Copies, renames, archives or brings back the project in `root`, or starts one, as `name`. Says
/// what came of it.
pub fn project(act: &str, root: &Path, name: &str) -> Result<String, String> {
    let config = session::config_path();
    let called = |path: &Path| {
        let name = path.file_name().unwrap_or_default();
        name.to_string_lossy().into_owned()
    };
    match act {
        "new" => {
            let root = projects::beside(&folder()?.join("one"), name)?;
            welcome::start_project(&root).map_err(|err| err.to_string())?;
            Ok(format!("{} is there: open it to work in it", called(&root)))
        }
        "copy" => {
            let to = projects::beside(root, &projects::copy_name(root))?;
            projects::copy(&config, root, &to)?;
            Ok(format!("Copied as {}", called(&to)))
        }
        "rename" => {
            if control::open_roots().iter().any(|open| open == root) {
                return Err(format!("{} is open: close it first", called(root)));
            }
            let to = projects::beside(root, name)?;
            projects::rename(&config, root, &to)?;
            Ok(format!("{} is {} now", called(root), called(&to)))
        }
        "archive" => {
            projects::archive(&config, root, true)?;
            Ok(format!("{} is archived, with all its files", called(root)))
        }
        "restore" => {
            projects::archive(&config, root, false)?;
            Ok(format!("{} is back", called(root)))
        }
        _ => Err("nothing to do with a project".into()),
    }
}

/// The project's widgets, and whether the user let them run.
pub fn widgets(root: &Path) -> Value {
    let all: Vec<Value> = (widget::specs(root).into_iter())
        .map(|(name, spec)| match spec {
            Ok(spec) => json!({"name": name, "title": spec.title, "about": spec.about,
                "every": spec.every.map(|every| every.as_secs())}),
            Err(why) => json!({"name": name, "title": name, "why": why}),
        })
        .collect();
    let trusted = app::trusts(&session::load_config(&session::config_path()), root);
    json!({"trusted": trusted, "all": all})
}

/// The PNG at `path` in the project in `root`, as an address the page can show.
pub fn picture(root: &Path, path: &str) -> Result<Value, String> {
    let no = |_| format!("no picture at {path}");
    let root = root.canonicalize().map_err(no)?;
    let file = root.join(path).canonicalize().map_err(no)?;
    if !file.starts_with(&root) || file.extension().is_none_or(|end| end != "png") {
        return Err(format!("{path} isn't a PNG of this project"));
    }
    if fs::metadata(&file).map_err(no)?.len() > PICTURE {
        return Err(format!("{path} is too large to show"));
    }
    let bytes = fs::read(&file).map_err(no)?;
    Ok(json!(format!(
        "data:image/png;base64,{}",
        Base64::encode_string(&bytes)
    )))
}

/// The charts of the computer's use, or of Quantika's.
pub fn tiles(usage: &Usage, quantika: bool) -> Value {
    let cores = std::thread::available_parallelism().map_or(1, usize::from) as f64;
    let tile = |one: &Tile| {
        let mut tile = json!({"title": one.title, "value": one.value, "detail": one.detail,
            "history": one.history, "max": one.max, "lines": one.lines});
        match one.title {
            // Counted in tenths of a percent of a core, and said in percent of them all.
            "CPU" if quantika => {
                let part = |&tenths: &u64| tenths as f64 / 10.0 / cores;
                tile["history"] = one.history.iter().map(part).collect();
            }
            "Processes" => tile["detail"] = json!(""),
            _ => {}
        }
        tile
    };
    let of = match quantika {
        true => &usage.quantika,
        false => &usage.machine,
    };
    // This screen has no tabs of projects.
    let all = of.iter().filter(|one| one.title != "Project tabs");
    json!({"tiles": all.map(tile).collect::<Vec<_>>()})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_widget_shows_only_a_png_of_its_own_project() {
        let dir = std::env::temp_dir().join(format!("quantika-picture-{}", std::process::id()));
        let root = dir.join("project");
        fs::create_dir_all(root.join("widgets")).unwrap();
        for file in ["out.png", "project/widgets/a.png", "project/notes.txt"] {
            fs::write(dir.join(file), b"png").unwrap();
        }
        let shown = picture(&root, "widgets/a.png").unwrap();
        assert_eq!(shown, "data:image/png;base64,cG5n");
        for path in ["../out.png", "notes.txt", "widgets/none.png", "/etc/hosts"] {
            assert!(picture(&root, path).is_err(), "{path}");
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_site_is_empty_until_its_sent_somewhere_and_never_to_a_script() {
        let (tx, _events) = std::sync::mpsc::sync_channel(8);
        let mut site = Site::new(Path::new("/nowhere"), tx);
        for touched in [
            json!({"act": "mouse", "type": "mousePressed", "x": 4, "y": 5}),
            json!({"act": "size", "x": 800, "y": 600}),
            json!({"act": "reload"}),
        ] {
            site.on_touch(&touched).unwrap();
        }
        for url in ["javascript:alert(1)", "file:///etc/passwd"] {
            assert!(site.on_touch(&json!({"act": "go", "url": url})).is_err());
        }
        assert_eq!(site.state(), Value::Null);
        assert_eq!(site.script(), None);
    }
}
