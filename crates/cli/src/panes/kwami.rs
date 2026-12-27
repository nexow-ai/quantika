//! Kwami: its blob, the conversation, and a line to write to it. A project's Kwami panes share
//! one Kwami, which ends with the last of them.

use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Margin, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Paragraph};
use serde_json::{Map, Value, json};
use unicode_width::UnicodeWidthChar;

use super::browser::{CLICKS, NEAR, pointer};
use super::pictures::Pictures;
use super::{Action, Cmd, Shared, View};
use crate::blob::{Blob, Mood};
use crate::controls::{Asked, Choice, Kind, Panel, hex};
use crate::face::{self, Face, Schema, Settings};
use crate::kwami::{self, Said};
use crate::media;
use crate::modal::LineInput;
use crate::soul;
use crate::surface::Ticker;
use crate::theme::{self, MUTED, NOTE};
use crate::voice::{self, Listed, PERSONAS, Sample, Speech, VOICE, VOICES};

/// Kwami's pink, of its blob.
const PINK: Color = Color::Rgb(0xFF, 0x00, 0x66);
/// How often the blob is drawn: about 15 times a second.
const FRAME: Duration = Duration::from_millis(66);

const ACTIONS: &[Action] = &[
    ("↵ Send", KeyCode::Enter),
    ("Esc Stop", KeyCode::Esc),
    ("F2 Controls", KeyCode::F(2)),
    ("F3 Voice", KeyCode::F(3)),
];

/// The voices in the user's ElevenLabs account, or why not.
type Account = Result<Vec<Listed>, String>;

/// A list chosen from in place of the conversation, and where in it.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Picking {
    /// One of a listed setting's choices, the setting's key and value before kept apart.
    Choice(usize),
}

pub struct Kwami {
    brain: Rc<kwami::Kwami>,
    /// Its face as the kwami library draws it, while it can; else its own blob.
    face: Option<Face>,
    /// Why there's no face, once there isn't.
    faceless: Option<String>,
    settings: Settings,
    /// Its settings, open in place of the conversation, and why the last weren't kept.
    controls: Option<Panel>,
    unkept: Option<String>,
    picking: Option<Picking>,
    /// The listed setting chosen for, and what it was.
    listing: Option<(String, String)>,
    /// What's typed to find a voice, the account's voices once asked for, and a sample playing.
    search: String,
    account: Option<Arc<Mutex<Option<Account>>>>,
    sample: Option<Sample>,
    /// What the controls did, for the footer to say.
    said: Option<String>,
    blob: Blob,
    /// Where its face is drawn, the last press on it, and a click's act waiting to see whether
    /// another click makes it a double one.
    stage: Rect,
    press: Option<(Instant, MouseButton, (f64, f64), u32)>,
    waiting: Option<(Instant, String, (f64, f64))>,
    pictures: Pictures,
    input: LineInput,
    /// How many lines it's scrolled up from the newest.
    scroll: usize,
    /// What it suggests asking, which ↑ and ↓ fill in.
    asks: Vec<String>,
    since: Instant,
    /// What wakes the app to draw the blob moving.
    _ticker: Ticker,
}

impl Kwami {
    pub fn open(shared: &mut Shared) -> Kwami {
        let brain = match shared.kwami.upgrade() {
            Some(brain) => brain,
            None => {
                let brain =
                    kwami::Kwami::start(&shared.root, &shared.quantika, shared.tx.clone(), false);
                let brain = Rc::new(brain);
                shared.kwami = Rc::downgrade(&brain);
                brain
            }
        };
        let settings = face::settings();
        let mut face = Face::start(&shared.tx);
        if let Some(face) = &mut face {
            face.show(settings.look());
        }
        let faceless = face
            .is_none()
            .then(|| "This terminal shows no pictures.".to_owned());
        Kwami {
            brain,
            face,
            faceless,
            settings,
            controls: None,
            unkept: None,
            picking: None,
            listing: None,
            search: String::new(),
            account: None,
            sample: None,
            said: None,
            blob: Blob::default(),
            stage: Rect::default(),
            press: None,
            waiting: None,
            pictures: Pictures::default(),
            input: LineInput::default(),
            scroll: 0,
            asks: try_asking(&shared.root),
            since: Instant::now(),
            _ticker: Ticker::every(&shared.tx, FRAME),
        }
    }
}

/// Asked of Kwami where the project suggests nothing.
const ASKS: [&str; 3] = [
    "What moved most today across markets, and why?",
    "Backtest sma_cross on QQQ since 2020 and open the run",
    "Open a chart of gold beside a tape of bitcoin",
];

/// Three things to ask: the project's own, under "Try asking:" in its AGENTS.md, then Quantika's.
fn try_asking(root: &Path) -> Vec<String> {
    let rules = std::fs::read_to_string(root.join("AGENTS.md")).unwrap_or_default();
    let mut lines = rules
        .lines()
        .skip_while(|line| line.trim() != "Try asking:")
        .skip(1);
    let own = (lines.by_ref())
        .skip_while(|line| line.trim().is_empty())
        .map_while(|line| line.trim().strip_prefix("- "))
        .map(str::to_owned);
    own.chain(ASKS.map(str::to_owned)).take(3).collect()
}

/// `text` in lines of at most `width` columns, broken between words where it can.
pub(super) fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let (mut line, mut used) = (String::new(), 0);
        for word in paragraph.split_inclusive(' ') {
            let wide: usize = word.chars().map(|c| c.width().unwrap_or(0)).sum();
            if used + wide > width && used > 0 {
                lines.push(std::mem::take(&mut line).trim_end().to_owned());
                used = 0;
            }
            for c in word.chars() {
                let wide = c.width().unwrap_or(0);
                if used + wide > width && used > 0 {
                    lines.push(std::mem::take(&mut line));
                    used = 0;
                }
                line.push(c);
                used += wide;
            }
        }
        lines.push(line.trim_end().to_owned());
    }
    lines
}

/// The conversation as lines `width` wide: what each says, under their name, Kwami's its soul's.
fn lines(said: &[Said], name: &str, width: usize) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    let mut last = None;
    for said in said {
        let you = matches!(said, Said::You(_));
        if last != Some(you) {
            if !lines.is_empty() {
                lines.push(Line::default());
            }
            let (name, color) = match you {
                true => ("You", theme::accent()),
                false => (name, PINK),
            };
            lines.push(Line::styled(
                name.to_owned(),
                Style::new().fg(color).add_modifier(Modifier::BOLD),
            ));
            last = Some(you);
        }
        let (text, style) = match said {
            Said::You(text) | Said::Kwami(text) => (text.trim().to_owned(), Style::new()),
            Said::Step(text) => (
                text.clone(),
                Style::new().fg(MUTED).add_modifier(Modifier::ITALIC),
            ),
            Said::Sources(text) => (format!("Sources: {text}"), Style::new().fg(MUTED)),
        };
        let wrapped = wrap(&text, width.saturating_sub(2).max(1));
        lines.extend(
            wrapped
                .into_iter()
                .map(|line| Line::styled(format!("  {line}"), style)),
        );
    }
    lines
}

/// What the pane says before anything's been said: what to ask, and how.
fn welcome(asks: &[String], width: usize) -> Vec<Line<'static>> {
    let muted = Style::new().fg(MUTED);
    let about = "Ask Kwami about markets, your project or Quantika, or to open and run things for \
                 you. Alt+K talks to it.";
    let mut lines = vec![Line::styled(
        "Kwami",
        Style::new().fg(PINK).add_modifier(Modifier::BOLD),
    )];
    lines.extend(wrap(about, width).into_iter().map(Line::raw));
    lines.push(Line::default());
    lines.push(Line::styled("↑ fills in one of these:", muted));
    for ask in asks {
        let wrapped = wrap(ask, width.saturating_sub(4).max(1));
        lines.extend(wrapped.into_iter().enumerate().map(|(at, line)| {
            let mark = if at == 0 { "  › " } else { "    " };
            Line::from(vec![
                Span::styled(mark, Style::new().fg(theme::accent())),
                Span::styled(line, muted),
            ])
        }));
    }
    lines
}

impl Kwami {
    /// What the face offers, once it's drawn.
    fn schema(&self) -> Option<Arc<Schema>> {
        self.face.as_ref().filter(|face| face.ready())?.schema()
    }

    /// Why there are no controls of its face.
    fn why_not(&self) -> String {
        match &self.faceless {
            Some(why) => format!(
                "Kwami's avatars are the kwami library's, which Chrome draws on the GPU. {why} \
                 Kwami draws its own blob instead."
            ),
            None => "Kwami's avatars come once its face has started…".into(),
        }
    }

    /// The face's settings as the controls show them: the page's, with the avatar and template.
    /// None until the page has said them, as after another avatar's chosen.
    fn values(&self) -> Option<Map<String, Value>> {
        let values = self.face.as_ref().map(Face::values);
        let mut values = values.filter(|values| !values.is_empty())?;
        self.look_into(&mut values);
        Some(values)
    }

    /// Puts the avatar and template in `values`, and which settings move as one.
    fn look_into(&self, values: &mut Map<String, Value>) {
        // Whether a setting's X, Y and Z move as one is the controls' own, not the page's.
        values.extend(
            self.settings
                .edits()
                .into_iter()
                .filter(|(key, _)| key.ends_with("Linked")),
        );
        values.extend(Speech::of(&self.settings.speech).values().clone());
        values.extend(soul::of(&self.settings.soul));
        let name = &self.settings.name;
        let worn = if name.is_empty() { "None yet" } else { name };
        values.insert("wear".into(), json!(name));
        values.insert("wearLabel".into(), json!(worn));
        values.insert("forgetLabel".into(), json!("Choose one"));
        values.insert("voice".into(), json!(self.voice()));
        if let Some(voice) = self.voices(true).into_iter().find(|v| v.id == self.voice()) {
            values.insert("voiceLabel".into(), json!(voice.name));
        }
        values.insert("avatar".into(), json!(self.settings.avatar));
        values.insert(
            "template".into(),
            json!(self.settings.template().unwrap_or_default()),
        );
    }

    /// Keeps the settings, saying why not if it can't.
    fn keep(&mut self) {
        self.unkept = unkept(&self.settings);
    }

    /// Shows the look kept, and keeps it.
    fn shown(&mut self) {
        self.keep();
        if let Some(face) = &mut self.face {
            face.show(self.settings.look());
        }
    }

    /// Does what the controls ask: through the socket, never opening the microphone.
    fn asked(&mut self, asked: Asked, from_socket: bool) {
        let Some(face) = &self.face else {
            return;
        };
        match asked {
            Asked::Set(set) => {
                for (key, value) in set {
                    match key.as_str() {
                        "avatar" => {
                            self.settings.avatar = value.as_str().unwrap_or("blob").to_owned();
                            return self.shown();
                        }
                        "template" => {
                            self.settings.choose(value.as_str());
                            return self.shown();
                        }
                        "voice" => {
                            self.settings.voice = value.as_str().map(str::to_owned);
                            self.keep();
                        }
                        "soul" => self.become_soul(value.as_str().unwrap_or("kwami")),
                        "saveAs" => {
                            let name = value.as_str().unwrap_or_default();
                            self.said = Some(match face::save_as(name, &self.settings) {
                                Ok(name) => {
                                    self.settings.name = name.clone();
                                    self.keep();
                                    format!("Saved this Kwami as {name}.")
                                }
                                Err(why) => format!("Couldn't save it: {why}"),
                            });
                        }
                        "importSoul" => self.import_soul(value.as_str().unwrap_or_default()),
                        "wake" if from_socket => {
                            self.said = Some("Only the user's own keys turn on Hey Kwami".into());
                        }
                        "wake" => {
                            self.settings.speech.insert(key.clone(), value);
                            self.keep();
                            self.brain.wake();
                        }
                        own if soul::is_soul(own) => {
                            self.settings.soul.insert(key.clone(), value);
                            self.keep();
                        }
                        speech if voice::is_speech(speech) => {
                            // A character starts with its own voice, and lists its own.
                            let persona = (PERSONAS.iter()).find(|(id, ..)| value == *id);
                            if let Some((id, _, first)) = persona {
                                self.settings.voice = Some((*first).to_owned());
                                self.settings.speech.insert("show".into(), json!(id));
                            }
                            self.settings.speech.insert(key.clone(), value);
                            self.keep();
                        }
                        linked if linked.ends_with("Linked") => {
                            self.settings.edit(&Map::from_iter([(key.clone(), value)]));
                            self.unkept = unkept(&self.settings);
                        }
                        _ => {
                            if let Some(face) = &self.face {
                                face.change(&key, &value);
                            }
                        }
                    }
                }
            }
            Asked::Random(section) => face.random(section.as_deref()),
            Asked::Palette(name, of) => face.palette(&name, &of),
            Asked::Do(reset) if reset == "reset" => {
                self.settings.reset();
                self.shown();
            }
            Asked::Do(what) if what == "resetSoul" => self.become_soul("kwami"),
            Asked::Do(what) if what == "exportSoul" => {
                self.said = Some(match export_soul(&self.settings.soul) {
                    Ok(file) => format!("Kwami's soul is in {}", file.display()),
                    Err(why) => format!("Couldn't export the soul: {why}"),
                });
            }
            Asked::Do(reset) if reset == "resetScene" => {
                self.settings.scene.clear();
                self.shown();
            }
            Asked::List(key) => self.open_list(key),
            Asked::Close => self.controls = None,
            Asked::Do(_) | Asked::Nothing => {}
        }
    }

    /// Takes preset `id`'s soul, keeping the brain it thinks with.
    fn become_soul(&mut self, id: &str) {
        let Some(soul) = soul::preset(id) else {
            return;
        };
        let brain = ["brain", "effortSpoken", "effortTyped"];
        self.settings
            .soul
            .retain(|key, _| brain.contains(&key.as_str()));
        let name = soul["name"].as_str().unwrap_or("Kwami").to_owned();
        self.settings.soul.extend(soul);
        self.keep();
        self.said = Some(format!(
            "Kwami's soul is {name}'s now, from its next answer."
        ));
    }

    /// Takes the soul in file `path`, keeping the brain it thinks with.
    fn import_soul(&mut self, path: &str) {
        let path = path.trim();
        let path = match path.strip_prefix("~/") {
            Some(rest) => std::env::var_os("HOME")
                .map_or(PathBuf::from(path), |home| Path::new(&home).join(rest)),
            None => PathBuf::from(path),
        };
        let read = std::fs::read_to_string(&path).map_err(|err| err.to_string());
        let soul = read.and_then(|text| {
            let file: Value =
                serde_json::from_str(&text).map_err(|_| "it isn't JSON".to_owned())?;
            soul::imported(&file)
        });
        self.said = Some(match soul {
            Ok(soul) => {
                let brain = ["brain", "effortSpoken", "effortTyped"];
                self.settings
                    .soul
                    .retain(|key, _| brain.contains(&key.as_str()));
                self.settings.soul.extend(soul);
                self.keep();
                format!("Kwami's soul comes from {} now.", path.display())
            }
            Err(why) => format!("Couldn't import {}: {why}", path.display()),
        });
    }

    /// Opens a listed setting's list at what it's set to: the voices asking ElevenLabs for the
    /// account's, the first time.
    fn open_list(&mut self, key: String) {
        if key == "voice" && self.account.is_none() {
            let account = Arc::new(Mutex::new(None));
            self.account = Some(account.clone());
            std::thread::spawn(move || {
                let found = match crate::keys::voice() {
                    Some((key, _)) => voice::account(&key),
                    None => Err("Your account's voices come with an ElevenLabs key: \
                                 quantika-cli keys set voice --venue elevenlabs"
                        .into()),
                };
                *account.lock().unwrap_or_else(PoisonError::into_inner) = Some(found);
            });
        }
        self.search.clear();
        let was = self.chosen(&key);
        let at = (self.choices(&key).iter()).position(|choice| choice.value == was);
        self.picking = Some(Picking::Choice(at.unwrap_or(0)));
        self.listing = Some((key, was));
    }

    /// Every voice offered, the account's after the apps' own: those the list shows, found by
    /// what's typed, unless `all`.
    fn voices(&self, all: bool) -> Vec<Listed> {
        let account = (self.account.as_ref())
            .and_then(|account| {
                account
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .clone()
            })
            .and_then(Result::ok)
            .unwrap_or_default();
        let mut voices: Vec<(Listed, &str)> = (VOICES.iter())
            .map(|(name, id, gender, sounds, from)| {
                let sample = account.iter().find(|voice| voice.id == *id);
                let voice = Listed {
                    id: (*id).to_owned(),
                    name: (*name).to_owned(),
                    gender: *gender,
                    sounds: (*sounds).to_owned(),
                    sample: sample.map(|voice| voice.sample.clone()).unwrap_or_default(),
                };
                (voice, *from)
            })
            .collect();
        for voice in &account {
            if !voices.iter().any(|(listed, _)| listed.id == voice.id) {
                voices.push((voice.clone(), "yours"));
            }
        }
        let speech = Speech::of(&self.settings.speech);
        let show = if all { "all" } else { speech.word("show") };
        let words = self.search.to_lowercase();
        let found = |voice: &Listed| {
            words.is_empty()
                || voice.name.to_lowercase().contains(&words)
                || voice.sounds.to_lowercase().contains(&words)
        };
        (voices.into_iter())
            .filter(|(voice, from)| match show {
                "m" | "f" => show.starts_with(voice.gender),
                "yours" => account.iter().any(|listed| listed.id == voice.id),
                "all" | "" => true,
                group => *from == group,
            })
            .filter(|(voice, _)| all || found(voice))
            .map(|(voice, _)| voice)
            .collect()
    }

    /// What a listed setting's set to now.
    fn chosen(&self, key: &str) -> String {
        let values = self.values().unwrap_or_default();
        match key {
            "template" => self.settings.template().unwrap_or_default(),
            "voice" => self.voice().to_owned(),
            _ => values
                .get(key)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
        }
    }

    /// A listed setting's choices, and what it's called.
    fn choices(&self, key: &str) -> Vec<Choice> {
        if matches!(key, "wear" | "forget") {
            let names = face::saved().into_iter();
            return names
                .map(|name| Choice {
                    value: name.clone(),
                    label: name,
                    colors: Vec::new(),
                })
                .collect();
        }
        if key == "voice" {
            let voices = self.voices(false).into_iter();
            return voices
                .map(|voice| Choice {
                    value: voice.id,
                    label: voice.name,
                    colors: Vec::new(),
                })
                .collect();
        }
        let schema = self.schema();
        let field = (schema.as_deref()).and_then(|schema| schema.field(&self.settings.avatar, key));
        match field.map(|field| &field.kind) {
            Some(Kind::Choice { options, .. }) => options.clone(),
            _ => Vec::new(),
        }
    }

    /// Tries on a listed setting's choice: a template as the look, anything else as itself.
    fn try_on(&mut self, key: &str, value: &str) {
        let Some(face) = &mut self.face else {
            return;
        };
        match key {
            // Heard with Space, never as the cursor passes.
            // Heard with Space, never as the cursor passes; a soul is heard in its answers.
            "voice" | "soul" | "forget" => {}
            // A saved Kwami's look, tried on; the one worn back as it was.
            "wear" => {
                if let Some(saved) = face::saved_as(value) {
                    face.show(saved.look());
                }
            }
            "template" => face.show(json!({
                "avatar": self.settings.avatar, "template": value, "edits": {},
                "scene": self.settings.scene,
            })),
            _ => face.change(key, &json!(value)),
        }
    }

    /// Where `mouse` is on the face's page, in its pixels: only over it, unless `clamp`.
    fn on_stage(
        &self,
        mouse: MouseEvent,
        pixels: Option<(u32, u32)>,
        clamp: bool,
    ) -> Option<(f64, f64)> {
        let (width, height) = media::cell_size();
        let (width, height) = (u32::from(width.max(1)), u32::from(height.max(1)));
        let (x, y) = pixels.unwrap_or((
            u32::from(mouse.column) * width + width / 2,
            u32::from(mouse.row) * height + height / 2,
        ));
        let stage = self.stage;
        let (left, top) = (u32::from(stage.x) * width, u32::from(stage.y) * height);
        let (right, bottom) = (
            left + u32::from(stage.width) * width,
            top + u32::from(stage.height) * height,
        );
        let inside = (left..right).contains(&x) && (top..bottom).contains(&y);
        if stage.is_empty() || !inside && !clamp {
            return None;
        }
        let (x, y) = (x.clamp(left, right - 1), y.clamp(top, bottom - 1));
        Some((f64::from(x - left), f64::from(y - top)))
    }

    /// Does what a click on the avatar asks.
    fn act(&mut self, act: &str) {
        let next = |all: Vec<Choice>, now: &str| {
            let at = all.iter().position(|choice| choice.value == now);
            let next = at.map_or(0, |at| (at + 1) % all.len().max(1));
            all.get(next).map(|choice| choice.value.clone())
        };
        match act {
            "talk" => self.brain.voice(),
            "think" | "pulse" => {
                if let Some(face) = &self.face {
                    face.act(act);
                }
            }
            "random" => {
                if let Some(face) = &self.face {
                    face.random(None);
                }
            }
            "avatar" => {
                if let Some(avatar) = next(self.choices("avatar"), &self.settings.avatar) {
                    self.settings.avatar = avatar;
                    self.shown();
                }
            }
            "template" => {
                let now = self.settings.template().unwrap_or_default();
                if let Some(template) = next(self.choices("template"), &now) {
                    self.settings.choose(Some(&template));
                    self.shown();
                }
            }
            _ => {}
        }
    }

    fn voice(&self) -> &str {
        self.settings.voice.as_deref().unwrap_or(VOICE)
    }

    /// The list being chosen from, its chosen row kept in sight of `room` rows.
    fn list(&self, picking: Picking, width: usize, room: usize) -> Vec<Line<'static>> {
        let accent = theme::accent();
        let row = |chosen: bool, on: bool, mut spans: Vec<Span<'static>>| {
            let mark = if chosen { "› " } else { "  " };
            spans.insert(0, Span::styled(mark, Style::new().fg(accent)));
            if on {
                spans.push(Span::styled("  ✓", Style::new().fg(theme::accent())));
            }
            let style = match chosen {
                true => Style::new().add_modifier(Modifier::BOLD),
                false => Style::new(),
            };
            Line::from(spans).style(style)
        };
        let (mut lines, mut at) = (Vec::new(), 0);
        match picking {
            Picking::Choice(chosen) => {
                let Some((key, _)) = &self.listing else {
                    return Vec::new();
                };
                let choices = self.choices(key);
                if choices.is_empty() {
                    return wrap(&self.why_not(), width)
                        .into_iter()
                        .map(Line::raw)
                        .collect();
                }
                if key == "voice" {
                    return self.voice_list(chosen, width, room);
                }
                let kept = self.chosen(key);
                let title = match key.as_str() {
                    "template" => "Templates",
                    "image" => "Pictures",
                    "video" => "Videos",
                    "hdri" => "HDRIs",
                    "soul" => "Souls",
                    "wear" => "Saved Kwamis",
                    "forget" => "Forget which?",
                    _ => "Choices",
                };
                lines.push(Line::styled(title, Style::new().fg(PINK).bold()));
                for (n, choice) in choices.iter().enumerate() {
                    if n == chosen {
                        at = lines.len();
                    }
                    let mut spans: Vec<Span> = (choice.colors.iter())
                        .map(|color| Span::styled("●", Style::new().fg(hex(color))))
                        .collect();
                    spans.push(Span::raw(format!(" {}", choice.label)));
                    lines.push(row(n == chosen, choice.value == kept, spans));
                }
            }
        }
        in_sight(lines, at, room)
    }

    /// The voices, found by what's typed, each with how it sounds; the chosen in sight.
    fn voice_list(&self, chosen: usize, width: usize, room: usize) -> Vec<Line<'static>> {
        let accent = theme::accent();
        let muted = Style::new().fg(MUTED);
        let voices = self.voices(false);
        let mut lines = vec![Line::from(vec![
            Span::styled("Voices", Style::new().fg(PINK).bold()),
            Span::styled(format!("  {}", voices.len()), muted),
        ])];
        lines.push(match self.search.is_empty() {
            true => Line::styled("Type to find one", muted),
            false => Line::from(vec![
                Span::styled("Find ", muted),
                Span::styled(format!("{}▏", self.search), Style::new().fg(accent)),
            ]),
        });
        let account = (self.account.as_ref()).map(|account| {
            account
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone()
        });
        let note = match account {
            Some(None) => Some("Asking ElevenLabs for your account's voices…".to_owned()),
            Some(Some(Err(why))) => Some(why),
            _ => None,
        };
        let why = self.sample.as_ref().and_then(Sample::why);
        for note in note
            .into_iter()
            .chain(why.map(|why| format!("No sample: {why}")))
        {
            lines.extend(
                wrap(&note, width)
                    .into_iter()
                    .map(|line| Line::styled(line, muted)),
            );
        }
        let mut at = 0;
        for (n, voice) in voices.iter().enumerate() {
            if n == chosen {
                at = lines.len();
            }
            let gender = match voice.gender {
                'm' => "♂ ",
                'f' => "♀ ",
                _ => "  ",
            };
            let mark = if n == chosen { "› " } else { "  " };
            let style = match n == chosen {
                true => Style::new().add_modifier(Modifier::BOLD),
                false => Style::new(),
            };
            let mut spans = vec![
                Span::styled(mark, Style::new().fg(accent)),
                Span::styled(gender, muted),
                Span::raw(format!("{:<12}", voice.name)),
                Span::styled(voice.sounds.clone(), muted),
            ];
            if voice.id == self.voice() {
                spans.push(Span::styled("  ✓", Style::new().fg(theme::accent())));
            }
            lines.push(Line::from(spans).style(style));
        }
        in_sight(lines, at, room)
    }

    /// Keys while choosing: moving, keeping what's chosen, or going back.
    fn pick_key(&mut self, picking: Picking, key: KeyEvent) -> Cmd {
        let (setting, was) = self.listing.clone().unwrap_or_default();
        let choices = self.choices(&setting);
        let Picking::Choice(at) = picking;
        let len = choices.len();
        let last = len.saturating_sub(1);
        // Among the voices, what's typed finds one, and Space plays its sample.
        if setting == "voice" {
            match key.code {
                KeyCode::Char(' ') => {
                    let voices = self.voices(false);
                    let playing = self.sample.take().is_some();
                    if let Some(voice) = voices.get(at)
                        && !playing
                        && let Some((key, _)) = crate::keys::voice()
                    {
                        let (id, url) = (voice.id.clone(), voice.sample.clone());
                        self.sample = Some(Sample::play(key, id, url));
                    }
                    return Cmd::None;
                }
                KeyCode::Char(typed) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                    self.search.push(typed);
                    self.picking = Some(Picking::Choice(0));
                    return Cmd::None;
                }
                KeyCode::Backspace => {
                    self.search.pop();
                    self.picking = Some(Picking::Choice(0));
                    return Cmd::None;
                }
                KeyCode::Esc | KeyCode::Enter => self.sample = None,
                _ => {}
            }
        }
        let to = match key.code {
            KeyCode::Up => at.saturating_sub(1),
            KeyCode::Down => (at + 1).min(last),
            KeyCode::PageUp => at.saturating_sub(10),
            KeyCode::PageDown => (at + 10).min(last),
            KeyCode::Home => 0,
            KeyCode::End => last,
            KeyCode::Esc => {
                self.picking = None;
                // Back to what it was.
                match setting.as_str() {
                    "template" | "wear" => self.shown(),
                    _ => self.try_on(&setting, &was),
                }
                return Cmd::None;
            }
            KeyCode::Enter if len > 0 => {
                self.picking = None;
                let Some(choice) = choices.get(at) else {
                    return Cmd::None;
                };
                let said = match setting.as_str() {
                    "template" => {
                        self.settings.choose(Some(&choice.value));
                        self.shown();
                        format!("Kwami looks like {} now.", choice.label)
                    }
                    "voice" => {
                        self.settings.voice = Some(choice.value.clone());
                        format!(
                            "Kwami speaks as {} now, from its next answer.",
                            choice.label
                        )
                    }
                    "soul" => {
                        self.become_soul(&choice.value);
                        return Cmd::Say(self.said.take().unwrap_or_default());
                    }
                    "wear" => match face::saved_as(&choice.value) {
                        Some(mut saved) => {
                            // Whether "Hey Kwami" keeps the microphone open is the user's own say.
                            let wake = self.settings.speech.get("wake").cloned();
                            saved.speech.remove("wake");
                            saved
                                .speech
                                .extend(wake.map(|wake| ("wake".to_owned(), wake)));
                            self.brain.wake();
                            self.settings = saved;
                            self.shown();
                            format!("Kwami is {} now: its look, voice and soul.", choice.label)
                        }
                        None => format!("There's no {} any more.", choice.label),
                    },
                    "forget" => {
                        let said = match face::forget(&choice.value) {
                            Ok(()) if choice.value == self.settings.name => {
                                self.settings.name.clear();
                                self.keep();
                                format!("Forgot {}.", choice.label)
                            }
                            Ok(()) => format!("Forgot {}.", choice.label),
                            Err(why) => format!("Couldn't forget it: {why}"),
                        };
                        return Cmd::Say(said);
                    }
                    // Already tried on, which keeps it.
                    _ => format!("{} now.", choice.label),
                };
                return match face::keep(&self.settings) {
                    Ok(()) => Cmd::Say(said),
                    Err(why) => Cmd::Say(format!("Couldn't keep that: {why}")),
                };
            }
            _ => return Cmd::None,
        };
        // Tried on as the cursor comes to it.
        if let Some(choice) = choices.get(to) {
            self.try_on(&setting, &choice.value);
        }
        self.picking = Some(Picking::Choice(to));
        Cmd::None
    }
}

/// Writes `kept`'s soul, without the brain, to a file of its own in Kwami's folder, and says where.
fn export_soul(kept: &Map<String, Value>) -> Result<PathBuf, String> {
    let mut soul = soul::of(kept);
    soul.retain(|key, _| !matches!(key.as_str(), "brain" | "effortSpoken" | "effortTyped"));
    let name = soul.get("name").and_then(Value::as_str).unwrap_or_default();
    let name: String = (name.chars())
        .map(|c| {
            if c.is_alphanumeric() || c == '-' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let name = name.trim_matches('-');
    let dir = crate::session::config_path()
        .with_file_name("kwami")
        .join("souls");
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&dir)
        .map_err(|err| err.to_string())?;
    let file = dir.join(format!(
        "{}.soul.json",
        if name.is_empty() { "soul" } else { name }
    ));
    let text = serde_json::to_string_pretty(&soul).map_err(|err| err.to_string())?;
    std::fs::write(&file, text).map_err(|err| err.to_string())?;
    Ok(file)
}

/// `room` of `lines`, with line `at` in sight.
fn in_sight(lines: Vec<Line<'static>>, at: usize, room: usize) -> Vec<Line<'static>> {
    let from = (at + 1)
        .saturating_sub(room / 2)
        .min(lines.len().saturating_sub(room));
    lines.into_iter().skip(from).take(room).collect()
}

/// Keeps `settings`, saying why not if it can't.
fn unkept(settings: &Settings) -> Option<String> {
    face::keep(settings)
        .err()
        .map(|why| format!("Couldn't keep that: {why}"))
}

/// The middle of `area` that's as many pixels wide as tall.
fn square(area: Rect) -> Rect {
    let (cell_width, cell_height) = media::cell_size();
    let (cell_width, cell_height) = (u32::from(cell_width.max(1)), u32::from(cell_height.max(1)));
    let side = (u32::from(area.width) * cell_width).min(u32::from(area.height) * cell_height);
    let cells = |pixels: u32| u16::try_from(pixels).unwrap_or(u16::MAX);
    area.centered_horizontally(Constraint::Length(cells(side / cell_width)))
        .centered_vertically(Constraint::Length(cells(side / cell_height)))
}

impl View for Kwami {
    fn key(&self) -> &'static str {
        "kwami"
    }

    fn actions(&self) -> &'static [Action] {
        ACTIONS
    }

    fn hints(&self, _: &Shared) -> Option<&'static str> {
        Some(
            "↵ send · Esc stops · Ctrl+N new conversation · F2 controls · F3 voice · PgUp/PgDn scroll",
        )
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, focused: bool, _: &mut Shared) {
        let talk = self.brain.talk();
        // Wide, the blob stands beside the conversation; narrow, over it.
        let (stage, chat) = match area.width >= 90 {
            true => {
                let [stage, _, chat] = Layout::horizontal([
                    Constraint::Length((area.width * 2 / 5).min(72)),
                    Constraint::Length(2),
                    Constraint::Fill(1),
                ])
                .areas(area);
                (stage, chat)
            }
            false => {
                let tall = (area.height * 2 / 5).clamp(4, 18);
                let [stage, chat] =
                    Layout::vertical([Constraint::Length(tall), Constraint::Fill(1)]).areas(area);
                (stage, chat)
            }
        };
        // The face on the whole stage, so what's behind it fills it, or its own blob in a square
        // of it; with what it's doing just under them.
        let whole = Rect {
            height: stage.height.saturating_sub(1),
            ..stage
        };
        let blob = square(whole);
        let status = Rect {
            y: whole.bottom(),
            height: 1.min(stage.height),
            ..stage
        };
        let seconds = self.since.elapsed().as_secs_f64();
        let (mood, level) = (talk.mood, talk.level);
        // Idle, it's drawn about half as often: it hardly moves.
        let every = if mood == Mood::Idle && !talk.busy {
            8.0
        } else {
            15.0
        };
        if let Some(why) = self.face.as_ref().and_then(Face::failed) {
            self.face = None;
            self.faceless = Some(why);
        }
        let mut acts = Vec::new();
        let drawn = match &mut self.face {
            Some(face) => {
                face.draw(frame, whole, mood, level);
                acts = face.acts();
                let changes = face.changes();
                if !changes.is_empty() {
                    // The scene's settings kept apart from the avatar's.
                    let schema = face.schema();
                    let is_scene = |key: &String| schema.as_ref().is_some_and(|s| s.is_scene(key));
                    let (scene, own): (Map<_, _>, Map<_, _>) =
                        changes.into_iter().partition(|(key, _)| is_scene(key));
                    self.settings.scene.extend(scene);
                    self.settings.edit(&own);
                    self.unkept = unkept(&self.settings);
                }
                // A click's own act, once no second click came.
                if let Some((when, act, at)) = self.waiting.take() {
                    match (when.elapsed() >= CLICKS, &self.face) {
                        (true, Some(face)) => face.hit(at, act),
                        (true, None) => {}
                        (false, _) => self.waiting = Some((when, act, at)),
                    }
                }
                self.face.as_ref().is_some_and(Face::ready)
            }
            None => false,
        };
        self.stage = whole;
        if !drawn {
            let state = (0, format!("{}", (seconds * every).floor()));
            self.pictures.picture(frame, blob, state, |width, height| {
                Some(self.blob.frame(seconds, mood, level, (width, height)))
            });
        }
        let (doing, color) = match mood {
            _ if talk.listening => ("Listening · Alt+K stops", theme::accent()),
            _ if talk.waking && mood == Mood::Idle && !talk.busy => {
                ("Hey Kwami, or Alt+K", theme::accent())
            }
            Mood::Speaking => ("Speaking · Alt+K cuts in", PINK),
            Mood::Thinking => ("Thinking…", theme::accent()),
            _ if talk.busy => ("Working…", theme::accent()),
            _ => ("Alt+K to talk", MUTED),
        };
        frame.render_widget(
            Line::styled(doing, Style::new().fg(color)).centered(),
            status,
        );

        let mut said = talk.said.clone();
        said.extend(talk.live.iter().cloned());
        let waiting = talk.busy && !matches!(talk.live.last(), Some(Said::Kwami(_)));
        let note = self.unkept.clone().or_else(|| talk.note.clone());
        drop(talk);
        // What clicks on the avatar asked, once its talk isn't held: one asks it to talk.
        for act in acts {
            self.act(&act);
        }
        // The conversation on a card, over glass in the Quantika window, with where to write
        // at its foot.
        theme::popup(chat);
        let edge = Style::new().fg(if focused { theme::accent() } else { MUTED });
        let card = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(edge);
        let inner = card.inner(chat).inner(Margin::new(1, 0));
        frame.render_widget(card, chat);
        let [log, note_row, rule, input] = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Length(u16::from(note.is_some())),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .areas(inner);
        if chat.width > 2 && rule.height > 0 {
            let line = format!("├{}┤", "─".repeat(usize::from(chat.width - 2)));
            let across = Rect {
                x: chat.x,
                width: chat.width,
                ..rule
            };
            frame.render_widget(Span::styled(line, edge), across);
        }
        let width = usize::from(log.width.max(1));
        let room = usize::from(log.height);
        let schema = self.schema();
        let shown = match (self.picking, said.is_empty()) {
            (Some(picking), _) => self.list(picking, width, room),
            (None, _) if self.controls.is_some() => {
                let values = self.values();
                match (&schema, &mut self.controls, values) {
                    (Some(_), Some(_), None) => vec![Line::styled("  …", Style::new().fg(MUTED))],
                    (Some(schema), Some(panel), Some(values)) => {
                        let tabs = schema.tabs(&self.settings.avatar);
                        panel.draw(frame, log, tabs, &values, &schema.palettes);
                        Vec::new()
                    }
                    _ => wrap(&self.why_not(), width)
                        .into_iter()
                        .map(Line::raw)
                        .collect(),
                }
            }
            // Before anything's said, what to ask, in the middle.
            (None, true) => {
                let lines = welcome(&self.asks, width);
                let above = room.saturating_sub(lines.len()) / 2;
                let mut shown = vec![Line::default(); above];
                shown.extend(lines);
                shown
            }
            // The newest just over where it's written.
            (None, false) => {
                let soul = soul::of(&self.settings.soul);
                let name = soul["name"].as_str().filter(|name| !name.trim().is_empty());
                let mut lines = lines(&said, name.unwrap_or("Kwami"), width);
                if waiting {
                    lines.push(Line::styled("  …", Style::new().fg(MUTED)));
                }
                self.scroll = self.scroll.min(lines.len().saturating_sub(room));
                let end = lines.len() - self.scroll;
                let lines = &lines[end.saturating_sub(room)..end];
                let mut shown = vec![Line::default(); room.saturating_sub(lines.len())];
                shown.extend_from_slice(lines);
                shown
            }
        };
        frame.render_widget(Paragraph::new(shown), log);
        if let Some(why) = note {
            frame.render_widget(Line::styled(why, Style::new().fg(NOTE)), note_row);
        }

        let [prompt, text] =
            Layout::horizontal([Constraint::Length(2), Constraint::Fill(1)]).areas(input);
        frame.render_widget(Span::styled("› ", Style::new().fg(theme::accent())), prompt);
        if focused {
            self.input.draw(frame, text);
        } else {
            frame.render_widget(Span::raw(self.input.text().to_owned()), text);
        }
        if self.input.text().is_empty() {
            let hint = match self.picking {
                Some(_) if self.listing.as_ref().is_some_and(|(key, _)| key == "voice") => {
                    "Type to find · Space hear it · ↑↓ · ↵ keep it · Esc back"
                }
                Some(_) => "↑↓ try one · ↵ keep it · Esc back",
                None if self.controls.as_ref().is_some_and(Panel::editing) => {
                    "↵ keep it · Esc back"
                }
                None if self.controls.is_some() => {
                    "Tab · ↑↓ · ←→ change (⇧ ×10) · ↵ edit · r/R random · Esc back"
                }
                None => "Write to Kwami, or press Alt+K to talk",
            };
            let hint = Span::styled(hint, Style::new().fg(MUTED));
            frame.render_widget(hint, text);
        }
    }

    fn on_key(&mut self, key: KeyEvent, shared: &mut Shared) -> Cmd {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        if let Some(picking) = self.picking
            && !matches!(key.code, KeyCode::F(2) | KeyCode::F(3))
        {
            return self.pick_key(picking, key);
        }
        let editing = self.controls.as_ref().is_some_and(Panel::editing);
        // Keys while another avatar's coming still choose one: its settings come with it.
        let values = self.values().unwrap_or_else(|| {
            let mut values = Map::new();
            self.look_into(&mut values);
            values
        });
        let schema = self.schema();
        if let Some(panel) = &mut self.controls
            && (editing || !matches!(key.code, KeyCode::F(2) | KeyCode::F(3)))
        {
            let asked = match schema {
                Some(schema) => {
                    let tabs = schema.tabs(&self.settings.avatar);
                    panel.on_key(key, tabs, &values, &schema.palettes)
                }
                _ if key.code == KeyCode::Esc => Asked::Close,
                _ => Asked::Nothing,
            };
            self.asked(asked, shared.from_socket);
            return self.said.take().map_or(Cmd::None, Cmd::Say);
        }
        match key.code {
            KeyCode::F(2) => {
                self.picking = None;
                self.controls = match self.controls {
                    Some(_) => None,
                    None => Some(Panel::default()),
                };
                return Cmd::None;
            }
            KeyCode::F(3) => {
                self.open_list("voice".into());
                return Cmd::None;
            }
            KeyCode::Enter => {
                let text = std::mem::take(&mut self.input);
                self.brain.say(text.text(), false);
                self.scroll = 0;
            }
            KeyCode::Esc => self.brain.stop(),
            KeyCode::Char('n') if ctrl => {
                self.brain.forget();
                return Cmd::Say("Kwami starts a new conversation.".into());
            }
            // A suggestion, in place of nothing or another.
            KeyCode::Up | KeyCode::Down
                if !self.asks.is_empty()
                    && (self.input.text().is_empty()
                        || self.asks.iter().any(|ask| ask == self.input.text())) =>
            {
                let len = self.asks.len();
                let shown = self.asks.iter().position(|ask| ask == self.input.text());
                let at = match (key.code, shown) {
                    (KeyCode::Up, None) => 0,
                    (KeyCode::Up, Some(at)) => (at + 1) % len,
                    (_, None) => len - 1,
                    (_, Some(at)) => (at + len - 1) % len,
                };
                self.input = LineInput::new(&self.asks[at]);
            }
            KeyCode::PageUp => self.scroll += 5,
            KeyCode::PageDown => self.scroll = self.scroll.saturating_sub(5),
            _ => {
                self.input.edit_key(key);
            }
        }
        Cmd::None
    }

    /// The mouse over its face: passed to the page, which leans, looks, ripples and turns with it,
    /// and a click on the avatar does what the Mouse tab says, here, so only the user's own click
    /// opens the microphone.
    fn on_mouse(&mut self, mouse: MouseEvent, shared: &mut Shared) -> Cmd {
        let ends = matches!(mouse.kind, MouseEventKind::Up(_) | MouseEventKind::Drag(_));
        let Some(at) = self.on_stage(mouse, shared.pointer, ends) else {
            return Cmd::None;
        };
        let values = self.values().unwrap_or_default();
        let Some(face) = self.face.as_ref().filter(|face| face.ready()) else {
            return Cmd::None;
        };
        let word = |key: &str| {
            values
                .get(key)
                .and_then(Value::as_str)
                .unwrap_or("none")
                .to_owned()
        };
        let drag = values.get("drag").and_then(Value::as_bool).unwrap_or(true);
        let left = Some(MouseButton::Left);
        let near = |(x, y): (f64, f64)| (x - at.0).abs() <= NEAR && (y - at.1).abs() <= NEAR;
        match mouse.kind {
            MouseEventKind::Moved => face.mouse(pointer("mouseMoved", at, None, None, 0, 0)),
            MouseEventKind::Down(button) => {
                let clicks = match self.press {
                    Some((when, before, from, clicks))
                        if before == button && when.elapsed() < CLICKS && near(from) =>
                    {
                        clicks + 1
                    }
                    _ => 1,
                };
                self.press = Some((Instant::now(), button, at, clicks));
                if button == MouseButton::Left && drag {
                    face.mouse(pointer("mousePressed", at, left, left, clicks, 0));
                }
            }
            MouseEventKind::Drag(MouseButton::Left) if drag => {
                face.mouse(pointer("mouseMoved", at, left, left, 0, 0));
            }
            MouseEventKind::Up(button) => {
                let Some((_, _, from, clicks)) = self.press else {
                    return Cmd::None;
                };
                if button == MouseButton::Left {
                    // Not turning it, the press comes with the release: a ripple, never a drag.
                    if !drag {
                        face.mouse(pointer("mousePressed", at, left, left, clicks, 0));
                    }
                    face.mouse(pointer("mouseReleased", at, left, None, clicks, 0));
                }
                if !near(from) {
                    return Cmd::None;
                }
                let (one, two) = match button {
                    MouseButton::Left => ("clickLeft", "clickDouble"),
                    MouseButton::Right => ("clickRight", "clickDoubleRight"),
                    MouseButton::Middle => return Cmd::None,
                };
                let (single, double) = (word(one), word(two));
                if clicks >= 2 && double != "none" {
                    self.waiting = None;
                    face.hit(at, double);
                } else if double != "none" {
                    self.waiting = (single != "none").then(|| (Instant::now(), single, at));
                } else if single != "none" {
                    face.hit(at, single);
                }
            }
            _ => {}
        }
        Cmd::None
    }

    /// Draws it again while the blob moves: always, as it breathes.
    fn tend(&mut self, _: &mut Shared) -> bool {
        true
    }

    fn saved(&self, _: &Shared) -> Value {
        serde_json::json!({})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_suggests_the_project_s_own_asks_then_quantika_s() {
        let root = std::env::temp_dir().join(format!("quantika-asks-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        assert_eq!(try_asking(&root), ASKS, "with no AGENTS.md");
        let rules = "# Rules\n\nTry asking:\n\n- Which basket did best?\n- Sweep its weights\n\n## More\n- not this\n";
        std::fs::write(root.join("AGENTS.md"), rules).unwrap();
        assert_eq!(
            try_asking(&root),
            ["Which basket did best?", "Sweep its weights", ASKS[0]]
        );
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn words_wrap_between_them_and_a_long_one_is_broken() {
        assert_eq!(wrap("the quick brown fox", 10), ["the quick", "brown fox"]);
        assert_eq!(wrap("abcdefghijkl", 5), ["abcde", "fghij", "kl"]);
        assert_eq!(wrap("one\n\ntwo", 10), ["one", "", "two"]);
    }
}
