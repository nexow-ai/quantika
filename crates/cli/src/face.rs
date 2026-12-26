//! Kwami's face as the kwami library draws it. `face.js` bundles the library and LexDictum's looks
//! (`npm run build` in `crates/cli/face`); a headless Chrome of its own runs it on the GPU, and the
//! Kwami pane shows its frames. Without Chrome or a GPU the pane draws its own blob instead.

use std::collections::HashSet;
use std::fs::{self, DirBuilder, Permissions};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::SyncSender;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use ratatui::Frame;
use ratatui::layout::Rect;
use serde_json::{Map, Value, json};

use crate::app::Event;
use crate::blob::Mood;
use crate::browser::{Chrome, Page};
use crate::controls::{self, Choice, Field, Kind, Section, Tab};
use crate::media::{self, Png};

const FACE: &str = include_str!("face.js");
/// How often the page is told it's seen: it sleeps after three seconds unseen.
const SEEN_EVERY: Duration = Duration::from_secs(1);

/// How Kwami looks and sounds, the same in every project.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// The avatar shown: `blob`, `eleven`, `jarvis`, `black-hole`, `eye` or `particles`.
    pub avatar: String,
    /// For each avatar: `{template, edits}`, the template it starts from and what's changed over it.
    pub looks: Map<String, Value>,
    /// What's behind it, whichever avatar's shown: what's changed of the scene's settings.
    pub scene: Map<String, Value>,
    /// An ElevenLabs voice, else the key's, else the default.
    pub voice: Option<String>,
    /// How it speaks and listens: what's changed of the Voice tab's settings.
    pub speech: Map<String, Value>,
    /// Who it is and what it thinks with: what's changed of the Soul tab's settings.
    pub soul: Map<String, Value>,
    /// The saved Kwami it was last saved as or put on, if any.
    pub name: String,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            avatar: "blob".into(),
            looks: Map::new(),
            scene: Map::new(),
            speech: Map::new(),
            soul: Map::new(),
            name: String::new(),
            voice: None,
        }
    }
}

impl Settings {
    /// The template the avatar shown starts from: the kwami app's blob, before any's chosen.
    pub fn template(&self) -> Option<String> {
        match self.looks.get(&self.avatar) {
            Some(look) => look["template"].as_str().map(str::to_owned),
            None => (self.avatar == "blob").then(|| "kwami".to_owned()),
        }
    }

    /// What's changed over the template.
    pub fn edits(&self) -> Map<String, Value> {
        let look = self.looks.get(&self.avatar);
        look.and_then(|look| look["edits"].as_object().cloned())
            .unwrap_or_default()
    }

    /// Changes over the template, kept with those there were.
    pub fn edit(&mut self, changes: &Map<String, Value>) {
        let mut edits = self.edits();
        edits.extend(changes.clone());
        let template = self.template();
        self.looks.insert(
            self.avatar.clone(),
            json!({"template": template, "edits": edits}),
        );
    }

    /// A template to start from, with nothing changed over it.
    pub fn choose(&mut self, template: Option<&str>) {
        self.looks.insert(
            self.avatar.clone(),
            json!({"template": template, "edits": {}}),
        );
    }

    /// The avatar shown as it was before anything was chosen or changed.
    pub fn reset(&mut self) {
        self.looks.remove(&self.avatar);
    }

    /// The look as the page takes it.
    pub fn look(&self) -> Value {
        let (avatar, template) = (&self.avatar, self.template());
        json!({"avatar": avatar, "template": template, "edits": self.edits(), "scene": self.scene})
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

/// Where the Kwamis saved by name are: each whole, look, voice and soul, in a file of its own.
fn saved_folder() -> PathBuf {
    settings_file().with_file_name("kwamis")
}

/// A saved Kwami's file, its name made safe for one.
fn saved_file(name: &str) -> Option<PathBuf> {
    let name: String = (name.trim().chars())
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.'))
        .take(40)
        .collect();
    let name = name.trim_matches(['.', ' ']);
    (!name.is_empty()).then(|| saved_folder().join(format!("{name}.json")))
}

/// The saved Kwamis' names, in order.
pub fn saved() -> Vec<String> {
    let mut names: Vec<String> = (fs::read_dir(saved_folder()).into_iter().flatten().flatten())
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            name.strip_suffix(".json").map(str::to_owned)
        })
        .collect();
    names.sort_by_key(|name| name.to_lowercase());
    names
}

/// Saves `settings` as Kwami `name`, saying its name as saved.
pub fn save_as(name: &str, settings: &Settings) -> Result<String, String> {
    let file = saved_file(name).ok_or("a saved Kwami needs a name")?;
    let mut settings = settings.clone();
    settings.name = (file.file_stem().and_then(|stem| stem.to_str()))
        .unwrap_or(name)
        .to_owned();
    write(&file, &settings)?;
    Ok(settings.name)
}

/// Saved Kwami `name`, if there is one.
pub fn saved_as(name: &str) -> Option<Settings> {
    let file = saved_file(name).filter(|file| file.is_file())?;
    let mut settings = read(&file);
    settings.name = name.to_owned();
    Some(settings)
}

/// Forgets saved Kwami `name`.
pub fn forget(name: &str) -> Result<(), String> {
    let file = saved_file(name).ok_or("no such Kwami")?;
    fs::remove_file(&file).map_err(|err| format!("{}: {err}", file.display()))
}

fn read(file: &Path) -> Settings {
    let text = fs::read_to_string(file).unwrap_or_default();
    let kept: Value = serde_json::from_str(&text).unwrap_or_default();
    let word = |key: &str| kept[key].as_str().filter(|word| !word.is_empty());
    let mut settings = Settings::default();
    if let Some(avatar) = word("avatar") {
        settings.avatar = avatar.to_owned();
        settings.looks = kept["looks"].as_object().cloned().unwrap_or_default();
        settings.scene = kept["scene"].as_object().cloned().unwrap_or_default();
    } else if let (Some(kind), Some(name)) = (word("kind"), word("name")) {
        // As v0.42.0 kept it: a look's kind and name, LexDictum's Jarvis ones by their bare names.
        settings.avatar = kind.to_owned();
        let template = match kind {
            "jarvis" => format!("lex-{name}"),
            _ => name.to_owned(),
        };
        settings.choose(Some(&template));
    }
    settings.voice = word("voice").map(str::to_owned);
    settings.speech = kept["speech"].as_object().cloned().unwrap_or_default();
    settings.soul = kept["soul"].as_object().cloned().unwrap_or_default();
    settings.name = word("name").unwrap_or_default().to_owned();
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
    let kept = json!({
        "avatar": settings.avatar, "looks": settings.looks, "scene": settings.scene,
        "voice": settings.voice, "speech": settings.speech, "soul": settings.soul,
        "name": settings.name,
    });
    fs::write(file, kept.to_string()).map_err(wrong)
}

/// What the page offers: each avatar's settings in tabs, and the quick palettes.
pub struct Schema {
    avatars: Vec<(String, Vec<Tab>)>,
    /// The scene's settings, kept apart from the avatar's.
    scene: HashSet<String>,
    pub palettes: Vec<String>,
}

impl Schema {
    /// The tabs of `avatar`'s settings: which avatar and template, then the page's own.
    pub fn tabs(&self, avatar: &str) -> &[Tab] {
        let tabs = self.avatars.iter().find(|(id, _)| id == avatar);
        tabs.or(self.avatars.first()).map_or(&[], |(_, tabs)| tabs)
    }

    pub fn is_scene(&self, key: &str) -> bool {
        self.scene.contains(key)
    }

    /// `avatar`'s setting `key`, in any tab.
    pub fn field(&self, avatar: &str, key: &str) -> Option<&Field> {
        let mut fields = (self.tabs(avatar).iter())
            .flat_map(|tab| &tab.sections)
            .flat_map(|section| &section.fields);
        fields.find(|field| field.key == key)
    }

    fn parse(json: &Value) -> Schema {
        let text = |json: &Value, key: &str| json[key].as_str().unwrap_or_default().to_owned();
        let all = |key: &str| json[key].as_array().cloned().unwrap_or_default();
        let (avatars, templates) = (all("avatars"), all("templates"));
        let choice = |value: String, label: String, colors: Vec<String>| Choice {
            value,
            label,
            colors,
        };
        let which = || {
            (avatars.iter())
                .map(|avatar| choice(text(avatar, "id"), text(avatar, "name"), Vec::new()))
                .collect()
        };
        let field = |key: &str, label: &str, kind| Field {
            key: key.into(),
            label: label.into(),
            kind,
            link: None,
            random: false,
        };
        let avatars = (avatars.iter()).map(|avatar| {
            let id = text(avatar, "id");
            let mut looks = vec![choice(String::new(), "Its defaults".into(), Vec::new())];
            let own = templates.iter().filter(|t| t["avatar"] == id.as_str());
            looks.extend(own.map(|t| {
                let colors = t["colors"].as_array().into_iter().flatten();
                let colors = colors
                    .filter_map(|c| Some(c.as_str()?.to_owned()))
                    .collect();
                choice(text(t, "id"), text(t, "name"), colors)
            }));
            let options = which();
            let look = Section {
                title: "Look".into(),
                palettes: false,
                fields: vec![
                    field(
                        "avatar",
                        "Avatar",
                        Kind::Choice {
                            options,
                            listed: false,
                        },
                    ),
                    field(
                        "template",
                        "Template",
                        Kind::Choice {
                            options: looks,
                            listed: true,
                        },
                    ),
                    field("reset", "Back to the template", Kind::Action),
                ],
            };
            let mut sections = vec![look];
            sections.extend(controls::sections(&avatar["avatar"]));
            let audio = controls::sections(&avatar["audio"]);
            let tabs = vec![
                Tab {
                    title: "Avatar".into(),
                    sections,
                },
                Tab {
                    title: "Audio".into(),
                    sections: audio,
                },
                Tab {
                    title: "Scene".into(),
                    sections: controls::sections(&json["scene"]),
                },
                Tab {
                    title: "Mouse".into(),
                    sections: controls::sections(&json["mouse"]),
                },
                Tab {
                    title: "Voice".into(),
                    sections: controls::sections(&crate::voice::tab()),
                },
                Tab {
                    title: "Soul".into(),
                    sections: controls::sections(&crate::soul::tab()),
                },
                Tab {
                    title: "Kwamis".into(),
                    sections: controls::sections(&json!([{"title": "Saved Kwamis", "fields": [
                        {"key": "wear", "label": "Put one on", "kind": "choice", "listed": true,
                         "options": [], "random": false},
                        {"key": "saveAs", "label": "Save this one as", "kind": "text", "max": 40},
                        {"key": "forget", "label": "Forget one", "kind": "choice", "listed": true,
                         "options": [], "random": false},
                    ]}])),
                },
            ];
            (id, tabs)
        });
        // The mouse's settings are kept with the scene's: the same whichever avatar's shown.
        let shared = [&json["scene"], &json["mouse"]].map(controls::sections);
        let scene = shared
            .into_iter()
            .flatten()
            .flat_map(|section| section.fields);
        Schema {
            avatars: avatars.collect(),
            scene: scene.map(|field| field.key).collect(),
            palettes: (all("palettes").iter())
                .filter_map(|name| Some(name.as_str()?.to_owned()))
                .collect(),
        }
    }
}

/// What Chrome answered of the page.
#[derive(Default)]
struct Heard {
    /// Whether WebGL draws in software there, once it's said.
    software: Option<bool>,
    schema: Option<Arc<Schema>>,
    /// The avatar shown, every setting of it, and those changed there that aren't kept yet.
    avatar: String,
    values: Map<String, Value>,
    changes: Map<String, Value>,
    /// What clicks that turned out to be on the avatar ask to do.
    acts: Vec<String>,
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
    /// The size it's drawn at, the look to show it in once it can, and the mood it was told.
    sized: Option<(u32, u32)>,
    wanted: Option<Value>,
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
        if n == 0 {
            sweep(&std::env::temp_dir());
        }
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
            wanted: None,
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

    pub fn schema(&self) -> Option<Arc<Schema>> {
        lock(&self.heard).schema.clone()
    }

    /// Every setting of the avatar shown, as the page says it is.
    pub fn values(&self) -> Map<String, Value> {
        lock(&self.heard).values.clone()
    }

    /// What's been changed since this was last asked, to keep.
    pub fn changes(&self) -> Map<String, Value> {
        std::mem::take(&mut lock(&self.heard).changes)
    }

    /// Shows `look`, as [`Settings::look`] gives it, once the page can.
    pub fn show(&mut self, look: Value) {
        self.wanted = Some(look);
    }

    /// One setting, to `value`.
    pub fn change(&self, key: &str, value: &Value) {
        self.edit(format!("kwami.change({}, {value})", Value::from(key)));
    }

    /// The settings of `section` at random, or every one's.
    pub fn random(&self, section: Option<&str>) {
        let section = section.map_or(Value::Null, Value::from);
        self.edit(format!("kwami.random({section})"));
    }

    /// The colours of the quick palette `name`, for the section titled `of`.
    pub fn palette(&self, name: &str, of: &str) {
        self.edit(format!(
            "kwami.palette({}, {})",
            Value::from(name),
            Value::from(of)
        ));
    }

    /// Passes a mouse event to its page, as `Input.dispatchMouseEvent` takes it.
    pub fn mouse(&self, event: Value) {
        self.send("Input.dispatchMouseEvent", event);
    }

    /// Asks whether the avatar's at `(x, y)` on its page: if so, `act` is among [`Face::acts`].
    pub fn hit(&self, (x, y): (f64, f64), act: String) {
        self.ask(&format!("kwami.hit({x}, {y})"), move |heard, hit| {
            if hit == Value::Bool(true) {
                heard.acts.push(act);
            }
        });
    }

    /// What clicks on the avatar ask to do, since this was last asked.
    pub fn acts(&self) -> Vec<String> {
        std::mem::take(&mut lock(&self.heard).acts)
    }

    /// A click's `think` or `pulse`, which the page does itself.
    pub fn act(&self, name: &str) {
        self.run(format!("kwami.act({})", Value::from(name)));
    }

    /// Runs `script`, which answers what it changed: kept, unless another avatar's shown by then.
    fn edit(&self, script: String) {
        let avatar = lock(&self.heard).avatar.clone();
        self.ask(&script, move |heard, changes| {
            if let Value::Object(changes) = changes
                && heard.avatar == avatar
            {
                heard.values.extend(changes.clone());
                heard.changes.extend(changes);
            }
        });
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

    /// Draws it in `area`, moved by `mood` and a voice as loud as `level`.
    pub fn draw(&mut self, frame: &mut Frame, area: Rect, mood: Mood, level: f32) {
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
            heard.software.is_some() && heard.schema.is_some()
        };
        if !answered && self.asked.is_none_or(|at| at.elapsed() >= SEEN_EVERY) {
            self.asked = Some(Instant::now());
            self.ask("kwami.gpu()", |heard, gpu| {
                if let Some(gpu) = gpu.as_str() {
                    heard.software = Some(gpu.is_empty() || gpu.contains("SwiftShader"));
                }
            });
            self.ask("kwami.schema()", |heard, schema| {
                if schema.is_object() {
                    heard.schema = Some(Arc::new(Schema::parse(&schema)));
                }
            });
        }
        if !self.ready() {
            self.ack();
            return;
        }
        if let Some(look) = self.wanted.take() {
            let avatar = look["avatar"].as_str().unwrap_or_default().to_owned();
            let mut heard = lock(&self.heard);
            if heard.avatar != avatar {
                heard.values.clear();
            }
            heard.avatar.clone_from(&avatar);
            drop(heard);
            self.ask(&format!("kwami.look({look})"), move |heard, values| {
                if let Value::Object(values) = values
                    && heard.avatar == avatar
                {
                    heard.values = values;
                }
            });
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

/// Takes away the folders in `temp` of this user's faces whose Quantika has ended: one that ends
/// right after its face does leaves its folder, its drop's thread ending with it.
fn sweep(temp: &Path) {
    use std::os::unix::fs::MetadataExt;
    let Ok(me) = fs::metadata("/proc/self").map(|me| me.uid()) else {
        return;
    };
    for entry in fs::read_dir(temp).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(pid) = (name.strip_prefix("quantika-kwami-"))
            .and_then(|rest| rest.split_once('-'))
            .and_then(|(pid, _)| pid.parse::<u32>().ok())
        else {
            continue;
        };
        let ended = !Path::new(&format!("/proc/{pid}")).exists();
        let mine = entry
            .metadata()
            .is_ok_and(|folder| folder.is_dir() && folder.uid() == me);
        if ended && mine {
            let _ = fs::remove_dir_all(entry.path());
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_folders_of_faces_whose_quantika_ended_are_taken_away() {
        let temp = std::env::temp_dir().join(format!("quantika-sweep-{}", std::process::id()));
        let own = format!("quantika-kwami-{}-0", std::process::id());
        // No process has a number past the kernel's highest.
        let folders = [
            own.as_str(),
            "quantika-kwami-4294967295-0",
            "quantika-kwami-x-0",
            "other",
        ];
        for folder in folders {
            fs::create_dir_all(temp.join(folder).join("profile")).unwrap();
        }
        sweep(&temp);
        let left: Vec<bool> = folders
            .iter()
            .map(|folder| temp.join(folder).exists())
            .collect();
        let _ = fs::remove_dir_all(&temp);
        assert_eq!(left, [true, false, true, true]);
    }

    #[test]
    fn its_settings_are_kept_and_v0_42_s_are_read() {
        let dir = std::env::temp_dir().join(format!("quantika-look-{}", std::process::id()));
        let file = dir.join("look.json");
        assert_eq!(read(&file), Settings::default());
        assert_eq!(Settings::default().template().as_deref(), Some("kwami"));
        let mut chosen = Settings {
            avatar: "eye".into(),
            voice: Some("7ilYbYb99yBZGMUUKSaf".into()),
            ..Settings::default()
        };
        assert_eq!(
            chosen.template(),
            None,
            "nothing chosen but the kwami app's blob"
        );
        chosen.choose(Some("eye-hazel"));
        chosen.edit(json!({"pupilRadius": 0.3}).as_object().unwrap());
        chosen.edit(json!({"scale": 5, "pupilRadius": 0.4}).as_object().unwrap());
        assert_eq!(
            chosen.look(),
            json!({
                "avatar": "eye", "template": "eye-hazel", "edits": {"pupilRadius": 0.4, "scale": 5},
                "scene": {},
            })
        );
        chosen.scene.insert("overlay".into(), json!("orbs"));
        chosen.speech.insert("speed".into(), json!(1.1));
        write(&file, &chosen).unwrap();
        assert_eq!(read(&file), chosen);
        chosen.reset();
        assert_eq!(chosen.look()["template"], Value::Null);
        assert_eq!(
            chosen.look()["scene"],
            json!({"overlay": "orbs"}),
            "the avatar's reset, not the scene"
        );
        fs::write(&file, r#"{"kind": "jarvis", "name": "oro", "voice": null}"#).unwrap();
        let old = read(&file);
        assert_eq!(
            (old.avatar.as_str(), old.template().as_deref()),
            ("jarvis", Some("lex-oro"))
        );
        fs::write(&file, r#"{"kind": "", "voice": 3}"#).unwrap();
        assert_eq!(read(&file), Settings::default());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_saved_kwami_s_name_never_leaves_its_folder() {
        let file = |name: &str| {
            saved_file(name).map(|file| {
                let folder = file.parent().and_then(Path::file_name).unwrap().to_owned();
                (
                    folder.into_string().unwrap(),
                    file.file_name().unwrap().to_owned().into_string().unwrap(),
                )
            })
        };
        assert_eq!(
            file("My Kwami!"),
            Some(("kwamis".into(), "My Kwami.json".into()))
        );
        assert_eq!(
            file("../../.ssh/id"),
            Some(("kwamis".into(), "sshid.json".into()))
        );
        assert_eq!(file(" .. "), None);
        assert_eq!(file(""), None);
    }

    #[test]
    fn the_page_s_schema_gives_each_avatar_its_tabs_and_carries_its_script_whole() {
        let schema = json!({
            "avatars": [
                {"id": "blob", "name": "Kwami", "avatar": [{"title": "Skin", "fields": [
                    {"key": "skin", "label": "Skin", "kind": "choice", "options": [["radial", "Radial"]]}
                ]}], "audio": []},
                {"id": "eye", "name": "Eye", "avatar": [], "audio": [{"title": "Voice reaction", "fields": []}]},
            ],
            "templates": [
                {"id": "kwami", "name": "Kwami", "avatar": "blob", "colors": ["#ff0066", "#00ff66"]},
                {"id": "eye-hazel", "name": "Hazel", "avatar": "eye", "colors": []},
            ],
            "scene": [{"title": "Star field", "fields": [
                {"key": "stars", "label": "Stars", "kind": "toggle"},
                {"key": "resetScene", "label": "Back to the glass", "kind": "action"},
            ]}],
            "mouse": [{"title": "Clicks on it", "fields": [
                {"key": "clickLeft", "label": "Click", "kind": "choice", "options": [["none", "Nothing"]]},
            ]}],
            "palettes": ["triadic"],
        });
        let schema = Schema::parse(&schema);
        let blob = schema.tabs("blob");
        assert_eq!(
            blob.iter()
                .map(|tab| tab.title.as_str())
                .collect::<Vec<_>>(),
            [
                "Avatar", "Audio", "Scene", "Mouse", "Voice", "Soul", "Kwamis"
            ]
        );
        let titles: Vec<_> = blob[0].sections.iter().map(|s| s.title.as_str()).collect();
        assert_eq!(titles, ["Look", "Skin"]);
        let Kind::Choice {
            options,
            listed: true,
        } = &blob[0].sections[0].fields[1].kind
        else {
            panic!("no templates to list")
        };
        let names: Vec<_> = options
            .iter()
            .map(|o| (o.value.as_str(), o.colors.len()))
            .collect();
        assert_eq!(
            names,
            [("", 0), ("kwami", 2)],
            "the blob's templates, not the eye's"
        );
        assert_eq!(schema.tabs("eye")[1].sections[0].title, "Voice reaction");
        assert_eq!(
            schema.tabs("nothing")[0].sections[1].title,
            "Skin",
            "the first, unknown"
        );
        assert_eq!(schema.palettes, ["triadic"]);
        assert_eq!(schema.tabs("eye")[2].title, "Scene");
        assert!(matches!(
            schema.field("eye", "resetScene").map(|f| &f.kind),
            Some(Kind::Action)
        ));
        assert!(schema.is_scene("stars") && !schema.is_scene("skin"));
        assert!(
            schema.is_scene("clickLeft"),
            "the mouse's kept with the scene"
        );
        let page = html();
        assert!(page.contains("window.kwami") && page.matches("</script>").count() == 1);
    }
}
