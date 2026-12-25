//! Kwami's face as the kwami library draws it. `face.js` bundles the library and LexDictum's looks
//! (`npm run build` in `crates/cli/face`); a headless Chrome of its own runs it on the GPU, and the
//! Kwami pane shows its frames. Without Chrome or a GPU the pane draws its own blob instead.

use std::fs::{self, DirBuilder, Permissions};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::SyncSender;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use ratatui::Frame;
use ratatui::layout::Rect;
use serde_json::{Value, json};

use crate::app::Event;
use crate::blob::Mood;
use crate::browser::{Chrome, Page};
use crate::media::{self, Png};

const FACE: &str = include_str!("face.js");
/// How often the page is told it's seen: it sleeps after three seconds unseen.
const SEEN_EVERY: Duration = Duration::from_secs(1);

/// How Kwami looks and sounds, the same in every project.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// `blob`, `jarvis` or `eleven`, and the look's name among that kind's.
    pub kind: String,
    pub name: String,
    /// An ElevenLabs voice, else the key's, else the default.
    pub voice: Option<String>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            kind: "blob".into(),
            name: "kwami".into(),
            voice: None,
        }
    }
}

fn settings_file() -> PathBuf {
    crate::session::config_path()
        .with_file_name("kwami")
        .join("look.json")
}

/// The settings kept, or the defaults.
pub fn settings() -> Settings {
    read(&settings_file())
}

pub fn keep(settings: &Settings) -> Result<(), String> {
    write(&settings_file(), settings)
}

fn read(file: &Path) -> Settings {
    let text = fs::read_to_string(file).unwrap_or_default();
    let kept: Value = serde_json::from_str(&text).unwrap_or_default();
    let word = |key: &str| kept[key].as_str().filter(|word| !word.is_empty());
    let mut settings = Settings::default();
    if let (Some(kind), Some(name)) = (word("kind"), word("name")) {
        (settings.kind, settings.name) = (kind.to_owned(), name.to_owned());
    }
    settings.voice = word("voice").map(str::to_owned);
    settings
}

fn write(file: &Path, settings: &Settings) -> Result<(), String> {
    let wrong = |err: std::io::Error| format!("{}: {err}", file.display());
    if let Some(dir) = file.parent() {
        DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)
            .map_err(wrong)?;
    }
    let kept = json!({"kind": settings.kind, "name": settings.name, "voice": settings.voice});
    fs::write(file, kept.to_string()).map_err(wrong)
}

/// The looks the library has, by kind: each one's name and colours.
pub type Looks = Vec<(String, Vec<(String, Vec<String>)>)>;

/// What Chrome answered of the page.
#[derive(Default)]
struct Heard {
    /// Whether WebGL draws in software there, once it's said.
    software: Option<bool>,
    looks: Looks,
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What a mood is called in the library.
fn state(mood: Mood) -> &'static str {
    match mood {
        Mood::Idle => "idle",
        Mood::Listening => "listening",
        Mood::Thinking => "thinking",
        Mood::Speaking => "speaking",
    }
}

/// The face, drawn in a Chrome that ends with it.
pub struct Face {
    page: Option<Page>,
    chrome: Option<Chrome>,
    /// Its page and Chrome's profile, gone with it.
    dir: PathBuf,
    heard: Arc<Mutex<Heard>>,
    /// The last frame, which says the page runs.
    png: Option<Png>,
    /// The size it's drawn at, the look and the mood it was told.
    sized: Option<(u32, u32)>,
    shown: Option<(String, String)>,
    told: Option<(Mood, u8)>,
    asked: Option<Instant>,
    seen: Option<Instant>,
    gone: Option<String>,
}

impl Face {
    /// Starts one, unless the terminal shows no pictures.
    pub fn start(tx: &SyncSender<Event>) -> Option<Face> {
        if !media::pixels() {
            return None;
        }
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("quantika-kwami-{}-{n}", std::process::id()));
        let page = dir.join("face.html");
        let made = DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&dir)
            .and_then(|()| fs::set_permissions(&dir, Permissions::from_mode(0o700)))
            .and_then(|()| fs::write(&page, html()));
        let mut face = Face {
            page: None,
            chrome: None,
            dir,
            heard: Arc::default(),
            png: None,
            sized: None,
            shown: None,
            told: None,
            asked: None,
            seen: None,
            gone: made
                .err()
                .map(|err| format!("Its page couldn't be written: {err}.")),
        };
        if face.gone.is_none() {
            let chrome = Chrome::face(&face.dir.join("profile"), tx);
            face.page = Some(chrome.open(&format!("file://{}", page.display())));
            face.chrome = Some(chrome);
        }
        Some(face)
    }

    /// Why it can't be drawn: Chrome didn't start or ended, or draws in software.
    pub fn failed(&self) -> Option<String> {
        if let Some(why) = &self.gone {
            return Some(why.clone());
        }
        if let Some(chrome) = self.chrome.as_ref().filter(|chrome| chrome.ended()) {
            return Some(chrome.why());
        }
        (lock(&self.heard).software == Some(true))
            .then(|| "Chrome draws without a GPU here.".into())
    }

    /// Whether its frames come: until they do, the pane draws its own blob.
    pub fn ready(&self) -> bool {
        self.png.is_some() && lock(&self.heard).software == Some(false)
    }

    pub fn looks(&self) -> Looks {
        lock(&self.heard).looks.clone()
    }

    /// Sends `method` to its page.
    fn send(&self, method: &str, params: Value) {
        if let (Some(chrome), Some(page)) = (&self.chrome, &self.page) {
            chrome.send(page, method, params);
        }
    }

    /// Runs `script` in its page.
    fn run(&self, script: String) {
        self.send("Runtime.evaluate", json!({"expression": script}));
    }

    /// Asks its page `script`, and has `then` take the answer.
    fn ask(&self, script: &str, then: impl FnOnce(&mut Heard, Value) + Send + 'static) {
        let (Some(chrome), Some(page)) = (&self.chrome, &self.page) else {
            return;
        };
        let heard = Arc::clone(&self.heard);
        let params = json!({"expression": script, "returnByValue": true});
        chrome.ask(page, "Runtime.evaluate", params, move |answer| {
            if let Ok(answer) = answer {
                then(&mut lock(&heard), answer["result"]["value"].clone());
            }
        });
    }

    /// Draws it in `area`, `look` and moved by `mood` and a voice as loud as `level`.
    pub fn draw(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        look: (&str, &str),
        mood: Mood,
        level: f32,
    ) {
        let Some(page) = &self.page else {
            return;
        };
        let news = page
            .news()
            .map(|mut heard| (heard.frame.take(), heard.gone.take()));
        if let Some((shot, gone)) = news {
            if let Some(shot) = shot {
                self.png = Png::new(&shot.png, (shot.width, shot.height));
            }
            self.gone = self.gone.take().or(gone);
        }
        if self.page.as_ref().and_then(|page| page.session()).is_none() {
            return;
        }
        let (cell_width, cell_height) = media::cell_size();
        let size = (
            u32::from(area.width) * u32::from(cell_width),
            u32::from(area.height) * u32::from(cell_height),
        );
        if self.sized != Some(size) && size.0 * size.1 > 0 {
            if self.sized.is_none() {
                // See-through around it, on the window's glass.
                let clear = json!({"color": {"r": 0, "g": 0, "b": 0, "a": 0}});
                self.send("Emulation.setDefaultBackgroundColorOverride", clear);
            }
            let params = json!({
                "width": size.0, "height": size.1, "deviceScaleFactor": 1, "mobile": false,
            });
            self.send("Emulation.setDeviceMetricsOverride", params);
            self.sized = Some(size);
        }
        if self.seen.is_none_or(|at| at.elapsed() >= SEEN_EVERY) {
            self.run("kwami.seen()".into());
            self.seen = Some(Instant::now());
        }
        if self.png.is_none() {
            return;
        }
        // Asked until it answers: its first frames can come before its script runs.
        let answered = {
            let heard = lock(&self.heard);
            heard.software.is_some() && !heard.looks.is_empty()
        };
        if !answered && self.asked.is_none_or(|at| at.elapsed() >= SEEN_EVERY) {
            self.asked = Some(Instant::now());
            self.ask("kwami.gpu()", |heard, gpu| {
                if let Some(gpu) = gpu.as_str() {
                    heard.software = Some(gpu.is_empty() || gpu.contains("SwiftShader"));
                }
            });
            self.ask("kwami.looks()", |heard, looks| {
                if looks.is_object() {
                    heard.looks = parse(&looks);
                }
            });
        }
        if !self.ready() {
            self.ack();
            return;
        }
        let wanted = (look.0.to_owned(), look.1.to_owned());
        if self.shown.as_ref() != Some(&wanted) {
            let text = |word: &str| Value::from(word).to_string();
            self.run(format!("kwami.show({}, {})", text(look.0), text(look.1)));
            self.shown = Some(wanted);
        }
        // To a twentieth: a voice changes every few milliseconds.
        let told = (mood, (level.clamp(0.0, 1.0) * 20.0).round() as u8);
        if self.told != Some(told) {
            let level = f32::from(told.1) / 20.0;
            self.run(format!("kwami.set('{}', {level})", state(mood)));
            self.told = Some(told);
        }
        if let Some(png) = &mut self.png {
            png.draw(frame, area);
        }
        self.ack();
    }

    /// Has Chrome send the next frame.
    fn ack(&self) {
        if let (Some(chrome), Some(page)) = (&self.chrome, &self.page) {
            chrome.ack(page);
        }
    }
}

impl Drop for Face {
    /// Closes its Chrome on a thread, as that waits for it to end, then takes its folder away.
    fn drop(&mut self) {
        let (page, chrome) = (self.page.take(), self.chrome.take());
        let dir = std::mem::take(&mut self.dir);
        std::thread::spawn(move || {
            drop(page);
            drop(chrome);
            let _ = fs::remove_dir_all(dir);
        });
    }
}

/// The page: the bundle on a canvas, see-through.
fn html() -> String {
    format!(
        "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><style>html,body{{margin:0;\
         height:100%;overflow:hidden;background:transparent}}canvas{{display:block;width:100vw;\
         height:100vh}}</style></head><body><canvas id=\"kwami\"></canvas><script>{}</script>\
         </body></html>",
        FACE.replace("</script", "<\\/script")
    )
}

/// The looks as the page lists them: `{kind: [[name, [color, …]], …], …}`.
fn parse(looks: &Value) -> Looks {
    let kinds = ["blob", "eleven", "jarvis"];
    (kinds.iter())
        .map(|kind| {
            let all = looks[*kind].as_array().into_iter().flatten();
            let named = all.filter_map(|look| {
                let name = look[0].as_str()?.to_owned();
                let colors = look[1].as_array()?.iter();
                Some((
                    name,
                    colors
                        .filter_map(|c| Some(c.as_str()?.to_owned()))
                        .collect(),
                ))
            });
            ((*kind).to_owned(), named.collect())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_settings_are_kept_and_what_s_unknown_falls_back() {
        let dir = std::env::temp_dir().join(format!("quantika-look-{}", std::process::id()));
        let file = dir.join("look.json");
        assert_eq!(read(&file), Settings::default());
        let chosen = Settings {
            kind: "jarvis".into(),
            name: "oro".into(),
            voice: Some("7ilYbYb99yBZGMUUKSaf".into()),
        };
        write(&file, &chosen).unwrap();
        assert_eq!(read(&file), chosen);
        fs::write(&file, r#"{"kind": "", "voice": 3}"#).unwrap();
        assert_eq!(read(&file), Settings::default());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_page_lists_its_looks_by_kind_and_carries_its_script_whole() {
        let looks = json!({
            "blob": [["kwami", ["#ff0066", "#00ff66", "#6600ff"]], ["broken"]],
            "eleven": [["sand", ["#f6e7d8", "#e0cfc2"]]],
        });
        let parsed = parse(&looks);
        assert_eq!(parsed[0].0, "blob");
        assert_eq!(
            parsed[0].1,
            vec![(
                "kwami".into(),
                vec!["#ff0066".into(), "#00ff66".into(), "#6600ff".into()]
            )]
        );
        assert_eq!(parsed[1].1[0].0, "sand");
        assert!(parsed[2].1.is_empty());
        let page = html();
        assert!(page.contains("window.kwami") && page.matches("</script>").count() == 1);
    }
}
