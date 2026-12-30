//! Kwami's voice, as LEX's: what the user says, heard through ElevenLabs' realtime Scribe, and
//! its answers spoken through ElevenLabs' Text to Dialogue, both over WebSockets. The microphone
//! is `parec`, else `pw-record`, and the speaker `pacat`, else `pw-play`. The API key goes in a
//! header, never on a command line or in the environment.

use std::process::Stdio;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use base64ct::{Base64, Encoding};
use futures_util::{SinkExt, StreamExt};
use quantika_data::ws::{self, Message, tungstenite};
use serde_json::{Map, Value, json};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::process::{Child, Command};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::task::JoinHandle;
use tokio::time::Instant;

use crate::blob::Mood;
use crate::kwami::Talk;

const API: &str = "wss://api.elevenlabs.io";
/// LEX's: the fastest of the models the Text to Dialogue socket takes.
const MODEL: &str = "eleven_v4_turbo";
/// The default voice, for a key that names none: ElevenLabs' George.
pub const VOICE: &str = "JBFqnCBsd6RMkjVDRZzb";
/// The voices the Kwami pane offers, as kwami.io, LexDictum and Nexow do: ElevenLabs' own, the
/// ones designed for Jarvis and Friday, and LexDictum's Castilian ones (the kwami library's
/// `ELEVEN_VOICES`). Each with its gender, how it sounds and whose it is.
pub const VOICES: [(&str, &str, char, &str, &str); 30] = [
    (
        "George",
        VOICE,
        'm',
        "English man: warm, steady, unhurried",
        "jarvis",
    ),
    (
        "Cine",
        "hJ8c5S51sAyQqz7QaCFy",
        'm',
        "Jarvis: deep, controlled, a cinematic butler",
        "jarvis",
    ),
    (
        "Grave",
        "gPMMGH6RuQIzTEF7tPvh",
        'm',
        "Jarvis: deep, with more presence",
        "jarvis",
    ),
    (
        "Sobrio",
        "qSukQ8DWG391NxzhQB8J",
        'm',
        "Jarvis: even and calm",
        "jarvis",
    ),
    (
        "Claro",
        "TPiookPUZQ1R0cC2Enwe",
        'm',
        "Jarvis: a touch brighter",
        "jarvis",
    ),
    (
        "Británico",
        "WHOJDqzCafRk2dAUIxxB",
        'm',
        "Jarvis: light and British",
        "jarvis",
    ),
    (
        "Seco",
        "tjU8IXOtwi9SR61U8hgY",
        'm',
        "Jarvis: the briskest",
        "jarvis",
    ),
    (
        "Roger",
        "CwhRBWXzGAHq8TQ4Fs17",
        'm',
        "American man: deep, flat, easy-going",
        "jarvis",
    ),
    (
        "Daniel",
        "onwK4e9ZLuTAKqWW03F9",
        'm',
        "British man: formal and slow",
        "jarvis",
    ),
    (
        "Brian",
        "nPczCjzI2devNBz1zQrb",
        'm',
        "American man: deep and resonant",
        "jarvis",
    ),
    (
        "Irlandesa",
        "7DhuphZTKDjiMKbUjawV",
        'f',
        "Friday: soft, with a light Irish lilt",
        "friday",
    ),
    (
        "Serena",
        "r38nWKEfEkdcb3l6HqyC",
        'f',
        "Friday: lower and flatter",
        "friday",
    ),
    (
        "Jessica",
        "cgSgspJ2msm6clMCkdW9",
        'f',
        "Young woman: bright and warm",
        "friday",
    ),
    (
        "Alice",
        "Xb7hH8MSUJpSbSDYk0k2",
        'f',
        "British woman: melodic and quick",
        "friday",
    ),
    (
        "Sarah",
        "EXAVITQu4vr4xnSDxMaL",
        'f',
        "Young woman: bright and soft",
        "friday",
    ),
    (
        "Lily",
        "pFZP5JQG7iQjIQuC4Bku",
        'f',
        "British woman: velvety",
        "friday",
    ),
    (
        "Rachel",
        "21m00Tcm4TlvDq8ikWAM",
        'f',
        "American woman: calm and young",
        "nexow",
    ),
    (
        "Adam",
        "pNInz6obpgDQGcFmaJgB",
        'm',
        "American man: deep",
        "nexow",
    ),
    (
        "Alex",
        "7ilYbYb99yBZGMUUKSaf",
        'm',
        "Spanish man: neutral, clear and calm",
        "lex",
    ),
    (
        "Gabriela",
        "ERYLdjEaddaiN9sDjaMX",
        'f',
        "Spanish woman: bright and professional",
        "lex",
    ),
    (
        "Emilio",
        "ZCh4e9eZSUf41K4cmCEL",
        'm',
        "Spanish man: warm, firm and convincing",
        "lex",
    ),
    (
        "Sara",
        "KHCvMklQZZo0O30ERnVn",
        'f',
        "Spanish woman: kind and full of nuance",
        "lex",
    ),
    (
        "Jesús",
        "5IDdqnXnlsZ1FCxoOFYg",
        'm',
        "Spanish man: deep, firm and reassuring",
        "lex",
    ),
    (
        "Lydia",
        "SDVJaMLoJa7wc3s2sn7d",
        'f',
        "Spanish woman: warm, energetic and confident",
        "lex",
    ),
    (
        "David",
        "y6WtESLj18d0diFRruBs",
        'm',
        "Spanish young man: clear, calm and elegant",
        "lex",
    ),
    (
        "Raquel",
        "1eHrpOW5l98cxiSRjbzJ",
        'f',
        "Spanish young woman: bright and cheerful",
        "lex",
    ),
    (
        "Jaime",
        "43h7ymOnaaYdWr3dRbsS",
        'm',
        "Spanish man: confident, clear and warm",
        "lex",
    ),
    (
        "Eva",
        "RgXx32WYOGrd7gFNifSf",
        'f',
        "Spanish woman: warm, soft and convincing",
        "lex",
    ),
    (
        "Carmelo",
        "5egO01tkUjEzu7xSSE8M",
        'm',
        "Spanish older man: deep and unhurried",
        "lex",
    ),
    (
        "Alegría",
        "9oWKy782oltLmeuOUdq7",
        'f',
        "Spanish older woman: diplomatic and confident",
        "lex",
    ),
];

/// kwami.io's character voices: who they are and the voice each starts with.
pub const PERSONAS: [(&str, &str, &str); 2] = [
    ("jarvis", "Jarvis", "hJ8c5S51sAyQqz7QaCFy"),
    ("friday", "Friday", "7DhuphZTKDjiMKbUjawV"),
];

/// What the Voice tab sets, each at its default: the voice's model and tuning (ElevenLabs' own
/// defaults), when it speaks, and how it listens.
/// The other engines' voices: Deepgram's Aura 2, OpenAI's and Gemini's own, by id and name.
const DEEPGRAM: [(&str, &str); 22] = [
    ("thalia", "Thalia · woman"),
    ("andromeda", "Andromeda · woman"),
    ("helena", "Helena · woman"),
    ("amalthea", "Amalthea · Filipino woman"),
    ("athena", "Athena · mature woman"),
    ("aurora", "Aurora · woman"),
    ("cora", "Cora · woman"),
    ("luna", "Luna · woman"),
    ("minerva", "Minerva · woman"),
    ("pandora", "Pandora · British woman"),
    ("theia", "Theia · Australian woman"),
    ("apollo", "Apollo · man"),
    ("arcas", "Arcas · man"),
    ("aries", "Aries · man"),
    ("atlas", "Atlas · mature man"),
    ("jupiter", "Jupiter · man"),
    ("mars", "Mars · man"),
    ("neptune", "Neptune · man"),
    ("orpheus", "Orpheus · man"),
    ("zeus", "Zeus · deep man"),
    ("draco", "Draco · British man"),
    ("hyperion", "Hyperion · Australian man"),
];
const OPENAI: [&str; 13] = [
    "marin", "cedar", "alloy", "ash", "ballad", "coral", "echo", "fable", "nova", "onyx", "sage",
    "shimmer", "verse",
];
const GEMINI: [(&str, &str); 30] = [
    ("Kore", "firm"),
    ("Puck", "upbeat"),
    ("Zephyr", "bright"),
    ("Charon", "informative"),
    ("Fenrir", "excitable"),
    ("Leda", "youthful"),
    ("Orus", "firm"),
    ("Aoede", "breezy"),
    ("Callirrhoe", "easy-going"),
    ("Autonoe", "bright"),
    ("Enceladus", "breathy"),
    ("Iapetus", "clear"),
    ("Umbriel", "easy-going"),
    ("Algieba", "smooth"),
    ("Despina", "smooth"),
    ("Erinome", "clear"),
    ("Algenib", "gravelly"),
    ("Rasalgethi", "informative"),
    ("Laomedeia", "upbeat"),
    ("Achernar", "soft"),
    ("Alnilam", "firm"),
    ("Schedar", "even"),
    ("Gacrux", "mature"),
    ("Pulcherrima", "forward"),
    ("Achird", "friendly"),
    ("Zubenelgenubi", "casual"),
    ("Vindemiatrix", "gentle"),
    ("Sadachbia", "lively"),
    ("Sadaltager", "knowledgeable"),
    ("Sulafat", "warm"),
];

/// The engines Kwami speaks or hears with, each by the key venue its key is kept under.
const ENGINES: [(&str, &str); 5] = [
    ("elevenlabs", "ElevenLabs"),
    ("cartesia", "Cartesia"),
    ("deepgram", "Deepgram"),
    ("openai", "OpenAI"),
    ("gemini", "Gemini"),
];

pub fn defaults() -> Map<String, Value> {
    let defaults = json!({
        "persona": "", "show": "all", "model": MODEL, "speed": 1.0, "stability": 0.5,
        "similarity": 0.75, "style": 0.0, "boost": true, "aloud": "spoken", "language": "",
        "pause": PAUSE, "quiet": 20.0, "threshold": 0.4, "wake": false, "barge": true,
        "engine": "elevenlabs", "hearing": "elevenlabs", "deepgramVoice": "thalia",
        "openaiVoice": "marin", "geminiVoice": "Kore", "cartesiaVoice": "79a125e8-cd45-4c13-8a67-188112f4dd22",
    });
    defaults.as_object().cloned().unwrap_or_default()
}

/// Whether `key` is one of the Voice tab's, kept with the voice and not the face.
pub fn is_speech(key: &str) -> bool {
    key == "voice" || defaults().contains_key(key)
}

/// The Voice tab, in the schema the controls read.
pub fn tab() -> Value {
    let range = |key: &str, label: &str, min: f64, max: f64, step: f64, unit: &str| {
        json!({"key": key, "label": label, "kind": "range", "min": min, "max": max, "step": step,
               "unit": unit, "random": false})
    };
    let choice = |key: &str, label: &str, options: Value| json!({"key": key, "label": label, "kind": "choice", "options": options, "random": false});
    let voices: Vec<Value> = (VOICES.iter())
        .map(|(name, id, ..)| json!([id, name]))
        .collect();
    json!([
        {"title": "Voice", "fields": [
            {"key": "voice", "label": "Voice", "kind": "choice", "listed": true, "options": voices,
             "random": false},
            choice("persona", "Character", json!([["", "None"], ["jarvis", "Jarvis"], ["friday", "Friday"]])),
            choice("show", "The list shows", json!([
                ["all", "Every voice"], ["f", "Women"], ["m", "Men"], ["jarvis", "Jarvis's"],
                ["friday", "Friday's"], ["lex", "LexDictum's"], ["yours", "Your account's"],
            ])),
        ]},
        {"title": "How it sounds", "fields": [
            choice("model", "Model", json!([
                [MODEL, "Eleven v4 Turbo: the most natural"],
                ["eleven_flash_v2_5", "Flash v2.5: the quickest, tuned below"],
                ["eleven_multilingual_v2", "Multilingual v2: tuned below"],
            ])),
            range("speed", "Speed", 0.7, 1.2, 0.05, "×"),
            range("stability", "Stability", 0.0, 1.0, 0.05, ""),
            range("similarity", "Similarity", 0.0, 1.0, 0.05, ""),
            range("style", "Style", 0.0, 1.0, 0.05, ""),
            {"key": "boost", "label": "Speaker boost", "kind": "toggle", "random": false},
        ]},
        {"title": "Conversation", "fields": [
            choice("aloud", "Says its answers", json!([
                ["spoken", "When I talk"], ["always", "Always"], ["never", "Never"],
            ])),
            choice("language", "Language", json!([
                ["", "Any: it hears which"], ["es", "Spanish"], ["en", "English"], ["ca", "Catalan"],
                ["fr", "French"], ["de", "German"], ["it", "Italian"], ["pt", "Portuguese"],
                ["nl", "Dutch"], ["pl", "Polish"], ["sv", "Swedish"], ["ru", "Russian"],
                ["tr", "Turkish"], ["ar", "Arabic"], ["hi", "Hindi"], ["ja", "Japanese"],
                ["ko", "Korean"], ["zh", "Chinese"],
            ])),
            range("pause", "Pause ends my turn", 0.3, 3.0, 0.1, " s"),
            range("quiet", "Silence hangs up", 5.0, 120.0, 5.0, " s"),
            range("threshold", "Hears a voice above", 0.1, 0.9, 0.05, ""),
            {"key": "barge", "label": "Talking over stops it", "kind": "toggle", "random": false},
            {"key": "wake", "label": "Wakes to Hey Kwami", "kind": "toggle", "random": false},
        ]},
        {"title": "Engines", "fields": [
            choice("engine", "Speaks with", json!(ENGINES)),
            choice("hearing", "Hears with", json!([["elevenlabs", "ElevenLabs Scribe"], ["deepgram", "Deepgram Nova 3"]])),
            choice("deepgramVoice", "Deepgram's voice", json!(DEEPGRAM)),
            choice("openaiVoice", "OpenAI's voice", json!(OPENAI.map(|id| [id, id]))),
            choice("geminiVoice", "Gemini's voice", json!(GEMINI.map(|(id, sounds)| [id.to_owned(), format!("{id} · {sounds}")]))),
            {"key": "cartesiaVoice", "label": "Cartesia voice id", "kind": "text", "max": 64},
        ]},
    ])
}

/// How Kwami speaks and listens: the Voice tab's settings, each at its default unless kept.
#[derive(Clone, Debug)]
pub struct Speech(Map<String, Value>);

impl Default for Speech {
    fn default() -> Speech {
        Speech::of(&Map::new())
    }
}

impl Speech {
    pub fn of(kept: &Map<String, Value>) -> Speech {
        let mut all = defaults();
        all.extend(kept.iter().map(|(key, value)| (key.clone(), value.clone())));
        Speech(all)
    }

    pub fn values(&self) -> &Map<String, Value> {
        &self.0
    }

    pub fn word(&self, key: &str) -> &str {
        self.0.get(key).and_then(Value::as_str).unwrap_or_default()
    }

    /// Its `key`, else the default's.
    fn chosen(&self, key: &str) -> String {
        match self.word(key) {
            "" => defaults()[key].as_str().unwrap_or_default().to_owned(),
            word => word.to_owned(),
        }
    }

    /// The engine it speaks or hears with, if not ElevenLabs: its name and key, or why not.
    fn engine(&self, setting: &str) -> Result<Option<(String, String)>, String> {
        let engine = self.chosen(setting);
        let Some((venue, name)) = ENGINES.iter().find(|(venue, _)| *venue == engine) else {
            return Ok(None);
        };
        if *venue == "elevenlabs" {
            return Ok(None);
        }
        let key = crate::keys::secret(venue).ok_or(format!(
            "Kwami needs a {name} key: quantika-cli keys set {venue} --venue {venue}"
        ))?;
        Ok(Some(((*venue).to_owned(), key)))
    }

    fn number(&self, key: &str, min: f64, max: f64) -> f64 {
        let fallback = defaults()[key].as_f64().unwrap_or(min);
        (self.0.get(key).and_then(Value::as_f64)).map_or(fallback, |value| value.clamp(min, max))
    }

    /// ElevenLabs' `language_code`, as a query's last part, unless it's to hear which.
    fn language(&self) -> String {
        match self.word("language") {
            code if code.len() == 2 && code.bytes().all(|b| b.is_ascii_lowercase()) => {
                format!("&language_code={code}")
            }
            _ => String::new(),
        }
    }

    /// Whether it speaks on the Text to Dialogue socket, which takes no tuning: else on the
    /// text to speech one, which does.
    fn dialogue(&self) -> bool {
        !matches!(
            self.word("model"),
            "eleven_flash_v2_5" | "eleven_multilingual_v2"
        )
    }

    /// Whether an answer is said aloud: `spoken` if the user spoke the question.
    pub fn aloud(&self, spoken: bool) -> bool {
        match self.word("aloud") {
            "never" => false,
            "always" => true,
            _ => spoken,
        }
    }

    /// Whether "Hey Kwami" starts a conversation: the microphone then stays open to Scribe.
    pub fn wakes(&self) -> bool {
        self.0.get("wake").and_then(Value::as_bool).unwrap_or(false)
    }

    /// Whether talking over its answer stops it, to listen.
    pub fn barges(&self) -> bool {
        self.0.get("barge").and_then(Value::as_bool).unwrap_or(true)
    }

    fn quiet(&self) -> Duration {
        Duration::from_secs_f64(self.number("quiet", 5.0, 120.0))
    }
}

/// How long a pause ends what the user says: LEX's.
const PAUSE: f64 = 1.3;
/// The microphone's rate and the voice's, of 16-bit mono samples.
const HEARD: u32 = 16_000;
const SPOKEN: u32 = 24_000;
/// What it sends Scribe at a time: 100 ms.
const CHUNK: usize = HEARD as usize / 10 * 2;
/// What it writes to the speaker at a time, 50 ms, and how far ahead of what's heard: the blob
/// moves with the sound, and cutting it off is quick.
const SLICE: usize = SPOKEN as usize / 20 * 2;
const AHEAD: Duration = Duration::from_millis(200);
/// The Text to Dialogue socket closes after 20 s without a message, and a command can take
/// longer.
const KEEP_ALIVE: Duration = Duration::from_secs(15);

/// Where the voice goes and comes from: ElevenLabs and this machine's sound, or stand-ins.
#[derive(Clone, Debug)]
pub struct Setup {
    pub api: String,
    pub key: String,
    pub voice: String,
    pub speech: Speech,
    pub record: Vec<String>,
    pub play: Vec<String>,
}

impl Setup {
    /// ElevenLabs with the user's key, and this machine's sound, or why not.
    pub fn find() -> Result<Setup, String> {
        let speech = Speech::of(&crate::face::settings().speech);
        let others = (speech.engine("engine")?, speech.engine("hearing")?);
        let (key, voice) = match crate::keys::voice() {
            Some(found) => found,
            None if others.0.is_some() && others.1.is_some() => Default::default(),
            None => {
                return Err(
                    "Kwami needs an ElevenLabs key to talk: quantika-cli keys set voice \
                                --venue elevenlabs"
                        .into(),
                );
            }
        };
        let words = |words: &[&str]| words.iter().map(|word| (*word).to_owned()).collect();
        let record = if OWN_SOUND {
            own_sound("hear")?
        } else if have("parec") {
            words(&[
                "parec",
                "--raw",
                "--format=s16le",
                "--rate=16000",
                "--channels=1",
                "--latency-msec=50",
            ])
        } else if have("pw-record") {
            words(&[
                "pw-record",
                "--format=s16",
                "--rate=16000",
                "--channels=1",
                "-",
            ])
        } else {
            return Err("Kwami hears through parec or pw-record: neither is installed".into());
        };
        Ok(Setup {
            api: API.into(),
            key,
            voice,
            speech,
            record,
            play: player()?,
        })
    }
}

/// Whether `program` is on the PATH.
fn have(program: &str) -> bool {
    let path = std::env::var_os("PATH").unwrap_or_default();
    quantika_data::os::on_path(&path, program).is_some()
}

/// Whether this program is itself what hears and plays sound: see `sound.rs`.
const OWN_SOUND: bool = cfg!(any(windows, target_os = "macos"));

fn own_sound(does: &str) -> Result<Vec<String>, String> {
    let this = std::env::current_exe().map_err(|err| err.to_string())?;
    let this = this.into_os_string().into_string();
    let this = this.map_err(|_| "quantika-cli is in a folder whose name isn't text")?;
    Ok(vec![this, "sound".into(), does.into()])
}

/// What plays 24 kHz 16-bit mono sound from its input, or why nothing does.
fn player() -> Result<Vec<String>, String> {
    let words = |words: &[&str]| words.iter().map(|word| (*word).to_owned()).collect();
    let play = if OWN_SOUND {
        own_sound("say")?
    } else if have("pacat") {
        words(&[
            "pacat",
            "--raw",
            "--format=s16le",
            "--rate=24000",
            "--channels=1",
            "--latency-msec=100",
        ])
    } else if have("pw-play") {
        words(&[
            "pw-play",
            "--format=s16",
            "--rate=24000",
            "--channels=1",
            "--latency=100ms",
            "-",
        ])
    } else {
        return Err("Kwami speaks through pacat or pw-play: neither is installed".into());
    };
    Ok(play)
}

fn lock(talk: &Mutex<Talk>) -> std::sync::MutexGuard<'_, Talk> {
    talk.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A request to `url` with the key in its header.
fn request(url: &str, key: &str) -> Result<tungstenite::handshake::client::Request, String> {
    with_header(url, "xi-api-key", key)
}

fn with_header(
    url: &str,
    name: &'static str,
    value: &str,
) -> Result<tungstenite::handshake::client::Request, String> {
    use tungstenite::client::IntoClientRequest;
    let mut request = url.into_client_request().map_err(|err| err.to_string())?;
    let value = tungstenite::http::HeaderValue::from_str(value).map_err(|_| "the key isn't one")?;
    request.headers_mut().insert(name, value);
    Ok(request)
}

/// `words` run, reading from it if `record`, else writing to it. Killed when it drops.
fn spawn(words: &[String], record: bool) -> Result<Child, String> {
    let (program, args) = words.split_first().ok_or("no program")?;
    let piped = |yes: bool| if yes { Stdio::piped() } else { Stdio::null() };
    Command::new(program)
        .args(args)
        .stdin(piped(!record))
        .stdout(piped(record))
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(|err| format!("couldn't run {program}: {err}"))
}

/// How loud 16-bit samples are, 0 to 1.
fn level(pcm: &[u8]) -> f32 {
    let samples =
        (pcm.as_chunks::<2>().0.iter()).map(|pair| f32::from(i16::from_le_bytes(*pair)) / 32768.0);
    let (sum, count) = samples.fold((0.0, 0), |(sum, count), sample| {
        (sum + sample * sample, count + 1)
    });
    if count == 0 {
        0.0
    } else {
        ((sum / count as f32).sqrt() * 4.0).min(1.0)
    }
}

/// What the ears tell.
#[derive(Debug, PartialEq)]
enum Heard {
    /// Someone is speaking: what they've said so far.
    Partial(String),
    Said(String),
    Failed(String),
}

/// What the ears do with what the microphone hears: send it and move the blob with it, send
/// silence in its place, or send it and leave the blob alone, as when Kwami speaks or waits to
/// be woken.
const LIVE: u8 = 0;
const MUTED: u8 = 1;
const OVERHEARD: u8 = 2;

/// A text's words, lowercase, each with where it is in the text.
fn words(text: &str) -> Vec<(String, usize, usize)> {
    let mut words = Vec::new();
    let mut start = None;
    for (at, c) in text.char_indices().chain([(text.len(), ' ')]) {
        match (c.is_alphanumeric(), start) {
            (true, None) => start = Some(at),
            (false, Some(from)) => {
                words.push((text[from..at].to_lowercase(), from, at));
                start = None;
            }
            _ => {}
        }
    }
    words
}

/// Whether `heard` is Kwami's own voice back through the speakers: no word of three letters or
/// more, or mostly words among the last it said.
pub fn echo(heard: &str, spoken: &str) -> bool {
    let heard = words(heard);
    let spoken = words(spoken);
    let recent: std::collections::HashSet<&str> = (spoken.iter().rev().take(80))
        .map(|(word, ..)| word.as_str())
        .collect();
    let new = (heard.iter())
        .filter(|(word, ..)| !recent.contains(word.as_str()))
        .count();
    heard.iter().all(|(word, ..)| word.chars().count() < 3) || new * 2 < heard.len()
}

/// What follows "Hey Kwami" in `heard`, if it was said: Kwami as Scribe tends to spell it, or
/// the soul's `name`, after a greeting.
pub fn woken(heard: &str, name: &str) -> Option<String> {
    const GREETINGS: [&str; 9] = [
        "hey", "hi", "hello", "ok", "okay", "oye", "hola", "ey", "eh",
    ];
    const KWAMI: [&str; 8] = [
        "kwami", "kwame", "quami", "kuami", "qwami", "kwamie", "quamie", "guami",
    ];
    let name = name.trim().to_lowercase();
    let said = words(heard);
    let at = said.windows(2).position(|pair| {
        GREETINGS.contains(&pair[0].0.as_str())
            && (KWAMI.contains(&pair[1].0.as_str()) || pair[1].0 == name)
    })?;
    let rest = &heard[said[at + 1].2..];
    Some(
        rest.trim_start_matches(|c: char| !c.is_alphanumeric())
            .trim()
            .to_owned(),
    )
}

/// The microphone, open to Scribe until it drops.
pub struct Ears {
    heard: UnboundedReceiver<Heard>,
    mode: Arc<AtomicU8>,
    /// Why it stopped, heard while waiting for something else.
    failed: Option<String>,
    /// How long it listens to nothing before it stops.
    quiet: Duration,
    until: Instant,
    task: JoinHandle<()>,
}

impl Drop for Ears {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl Ears {
    pub async fn open(setup: &Setup, talk: Arc<Mutex<Talk>>) -> Result<Ears, String> {
        let speech = &setup.speech;
        let deepgram = speech.engine("hearing")?.map(|(_, key)| key);
        let socket = match &deepgram {
            Some(key) => {
                let pause = (speech.number("pause", 0.3, 3.0) * 1000.0).round();
                let language = match speech.word("language") {
                    code if code.len() == 2 => code,
                    _ => "multi",
                };
                let url = format!(
                    "wss://api.deepgram.com/v1/listen?model=nova-3&encoding=linear16\
                     &sample_rate={HEARD}&channels=1&interim_results=true&smart_format=true\
                     &endpointing={pause}&utterance_end_ms={}&language={language}",
                    pause.max(1000.0)
                );
                ws::connect(with_header(&url, "authorization", &format!("Token {key}"))?).await?
            }
            None => Self::scribe(setup).await?,
        };
        let mut recorder = spawn(&setup.record, true)?;
        let microphone = recorder
            .stdout
            .take()
            .ok_or("the microphone has no output")?;
        let (told, heard) = unbounded_channel();
        let mode = Arc::new(AtomicU8::new(LIVE));
        let task = tokio::spawn(hear(
            socket,
            (recorder, microphone),
            (mode.clone(), deepgram.is_some()),
            talk,
            told,
        ));
        Ok(Ears {
            heard,
            mode,
            failed: None,
            quiet: speech.quiet(),
            until: Instant::now() + speech.quiet(),
            task,
        })
    }

    /// ElevenLabs' Scribe, as the Voice tab tunes it.
    async fn scribe(setup: &Setup) -> Result<ws::Socket, String> {
        let speech = &setup.speech;
        let url = format!(
            "{}/v1/speech-to-text/realtime?model_id=scribe_v2_realtime&audio_format=pcm_{HEARD}\
             &commit_strategy=vad&vad_silence_threshold_secs={}&vad_threshold={}{}",
            setup.api,
            speech.number("pause", 0.3, 3.0),
            speech.number("threshold", 0.1, 0.9),
            speech.language(),
        );
        ws::connect(request(&url, &setup.key)?).await
    }

    /// What the user said next, or None after its quiet time of nothing.
    pub async fn next(&mut self) -> Result<Option<String>, String> {
        if let Some(why) = self.failed.take() {
            return Err(why);
        }
        loop {
            tokio::select! {
                heard = self.heard.recv() => match heard {
                    Some(Heard::Partial(_)) => self.until = Instant::now() + self.quiet,
                    Some(Heard::Said(text)) if !text.trim().is_empty() => return Ok(Some(text)),
                    Some(Heard::Said(_)) => {}
                    Some(Heard::Failed(why)) => return Err(why),
                    None => return Err("Kwami stopped hearing".into()),
                },
                () = tokio::time::sleep_until(self.until) => return Ok(None),
            }
        }
    }

    /// Closes the microphone, Scribe then hearing silence, or opens it again.
    pub fn mute(&mut self, muted: bool) {
        self.mode
            .store(if muted { MUTED } else { LIVE }, Ordering::Relaxed);
        self.until = Instant::now() + self.quiet;
    }

    /// Keeps hearing, the blob left to what Kwami does: while it speaks, to be talked over.
    pub fn overhear(&mut self) {
        self.mode.store(OVERHEARD, Ordering::Relaxed);
    }

    /// Ears that wait to be woken: overhearing, and never tired of silence.
    pub fn waiting(mut self) -> Ears {
        self.overhear();
        self.quiet = Duration::from_secs(86_400);
        self.until = Instant::now() + self.quiet;
        self
    }

    /// Waits until the user talks over Kwami: words heard that aren't its own, back through the
    /// speakers. What they said, if they've finished saying it.
    pub async fn talked_over(&mut self, talk: &Mutex<Talk>) -> Option<String> {
        loop {
            let heard = self.heard.recv().await;
            let spoken = lock(talk).spoken.clone();
            match heard {
                Some(Heard::Partial(text)) if !echo(&text, &spoken) => return None,
                Some(Heard::Said(text)) if !echo(&text, &spoken) => return Some(text),
                Some(Heard::Failed(why)) => {
                    // Told once Kwami's done speaking.
                    self.failed = Some(why);
                    return std::future::pending().await;
                }
                None => return std::future::pending().await,
                Some(_) => {}
            }
        }
    }
}

async fn hear(
    socket: ws::Socket,
    (_recorder, mut microphone): (Child, tokio::process::ChildStdout),
    (mode, deepgram): (Arc<AtomicU8>, bool),
    talk: Arc<Mutex<Talk>>,
    told: UnboundedSender<Heard>,
) {
    let why = match deepgram {
        true => listen_deepgram(socket, &mut microphone, &mode, &talk, &told).await,
        false => listen(socket, &mut microphone, &mode, &talk, &told).await,
    };
    let _ = told.send(Heard::Failed(why));
}

/// Sends what the microphone hears and tells what Scribe makes of it, until something fails.
async fn listen(
    socket: ws::Socket,
    microphone: &mut (impl AsyncRead + Unpin),
    mode: &AtomicU8,
    talk: &Mutex<Talk>,
    told: &UnboundedSender<Heard>,
) -> String {
    let (mut sink, mut stream) = socket.split();
    let (mut read, mut pending) = (vec![0; CHUNK], Vec::new());
    loop {
        tokio::select! {
            // A read loses nothing when the other branch wins.
            count = microphone.read(&mut read) => {
                match count {
                    Ok(0) | Err(_) => return "the microphone stopped".into(),
                    Ok(count) => pending.extend_from_slice(&read[..count]),
                }
                while pending.len() >= CHUNK {
                    let mut audio: Vec<u8> = pending.drain(..CHUNK).collect();
                    match mode.load(Ordering::Relaxed) {
                        MUTED => audio.fill(0),
                        LIVE => {
                            let mut talk = lock(talk);
                            (talk.mood, talk.level) = (Mood::Listening, level(&audio));
                        }
                        _ => {}
                    }
                    let chunk = json!({
                        "message_type": "input_audio_chunk", "audio_base_64": Base64::encode_string(&audio),
                        "commit": false, "sample_rate": HEARD,
                    });
                    if sink.send(Message::text(chunk.to_string())).await.is_err() {
                        return "ElevenLabs stopped listening".into();
                    }
                }
            }
            message = stream.next() => match message {
                Some(Ok(Message::Text(text))) => {
                    let message: Value = serde_json::from_str(&text).unwrap_or_default();
                    match message["message_type"].as_str().unwrap_or_default() {
                        "partial_transcript" => {
                            let said = message["text"].as_str().unwrap_or_default().to_owned();
                            let _ = told.send(Heard::Partial(said));
                        }
                        "committed_transcript" => {
                            let said = message["text"].as_str().unwrap_or_default().to_owned();
                            let _ = told.send(Heard::Said(said));
                        }
                        kind if kind.contains("error") => {
                            let why = message["error"].as_str().or(message["message"].as_str());
                            return format!("ElevenLabs: {}", why.unwrap_or(kind));
                        }
                        _ => {}
                    }
                }
                Some(Ok(Message::Close(_))) | None => return "ElevenLabs stopped listening".into(),
                Some(Err(err)) => return format!("ElevenLabs: {err}"),
                Some(Ok(_)) => {}
            },
        }
    }
}

/// Sends what the microphone hears and tells what Deepgram makes of it, until something fails.
async fn listen_deepgram(
    socket: ws::Socket,
    microphone: &mut (impl AsyncRead + Unpin),
    mode: &AtomicU8,
    talk: &Mutex<Talk>,
    told: &UnboundedSender<Heard>,
) -> String {
    let (mut sink, mut stream) = socket.split();
    let (mut read, mut pending, mut turn) = (vec![0; CHUNK], Vec::new(), String::new());
    loop {
        tokio::select! {
            count = microphone.read(&mut read) => {
                match count {
                    Ok(0) | Err(_) => return "the microphone stopped".into(),
                    Ok(count) => pending.extend_from_slice(&read[..count]),
                }
                while pending.len() >= CHUNK {
                    let mut audio: Vec<u8> = pending.drain(..CHUNK).collect();
                    match mode.load(Ordering::Relaxed) {
                        MUTED => audio.fill(0),
                        LIVE => {
                            let mut talk = lock(talk);
                            (talk.mood, talk.level) = (Mood::Listening, level(&audio));
                        }
                        _ => {}
                    }
                    if sink.send(Message::binary(audio)).await.is_err() {
                        return "Deepgram stopped listening".into();
                    }
                }
            }
            message = stream.next() => match message {
                Some(Ok(Message::Text(text))) => {
                    let message: Value = serde_json::from_str(&text).unwrap_or_default();
                    if let Some(heard) = deepgram_heard(&message, &mut turn) {
                        let _ = told.send(heard);
                    }
                }
                Some(Ok(Message::Close(frame))) => {
                    let why = frame.map(|frame| frame.reason.to_string()).unwrap_or_default();
                    return format!("Deepgram stopped listening {why}").trim().to_owned();
                }
                None => return "Deepgram stopped listening".into(),
                Some(Err(err)) => return format!("Deepgram: {err}"),
                Some(Ok(_)) => {}
            },
        }
    }
}

/// What a Deepgram message tells: what's being said, or the user's turn, said, once a pause ends
/// it or the utterance ends. Its final words wait in `turn` until then.
fn deepgram_heard(message: &Value, turn: &mut String) -> Option<Heard> {
    let said = message["channel"]["alternatives"][0]["transcript"]
        .as_str()
        .unwrap_or_default();
    match message["type"].as_str().unwrap_or_default() {
        "Results" if message["is_final"] == true => {
            if !said.trim().is_empty() {
                turn.push_str(if turn.is_empty() { "" } else { " " });
                turn.push_str(said.trim());
            }
            let ended = message["speech_final"] == true && !turn.is_empty();
            Some(if ended {
                Heard::Said(std::mem::take(turn))
            } else {
                Heard::Partial(turn.clone())
            })
        }
        "Results" if !said.trim().is_empty() => Some(Heard::Partial(format!("{turn} {said}"))),
        "UtteranceEnd" if !turn.is_empty() => Some(Heard::Said(std::mem::take(turn))),
        _ => None,
    }
}

/// `text` as it's said: links' words without their addresses, and no markdown.
fn speakable(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('[') {
        out += &rest[..at];
        let link = &rest[at + 1..];
        match link
            .find("](")
            .and_then(|middle| Some((middle, link[middle..].find(')')? + middle)))
        {
            Some((middle, end)) => {
                out += &link[..middle];
                rest = &link[end + 1..];
            }
            None => {
                out.push('[');
                rest = link;
            }
        }
    }
    out += rest;
    let words: Vec<&str> = out
        .split(' ')
        .filter(|word| !word.starts_with("http://") && !word.starts_with("https://"))
        .collect();
    words
        .join(" ")
        .replace(['*', '_', '#', '`', '>', '|', '~'], "")
}

/// What of a reply being written can be said now, every finished word but never half a link,
/// and what waits for more.
fn take_speakable(text: &str) -> (String, String) {
    let mut end = text.rfind([' ', '\n']).map_or(0, |at| at + 1);
    if let Some(link) = text.rfind('[').filter(|&link| link < end) {
        let closed = text[link..]
            .find("](")
            .is_some_and(|middle| text[link + middle..].contains(')'));
        if !closed {
            end = link;
        }
    }
    (speakable(&text[..end]), text[end..].to_owned())
}

enum Out {
    Text(String),
    Flush,
    End,
}

/// A reply said aloud as it's written, on a Text to Dialogue socket of its own. Dropping it
/// stops the voice at once.
pub struct Speaker {
    out: UnboundedSender<Out>,
    talk: Arc<Mutex<Talk>>,
    pending: String,
    said: String,
    started: bool,
    task: JoinHandle<Result<(), String>>,
}

impl Drop for Speaker {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl Speaker {
    pub fn start(setup: &Setup, talk: Arc<Mutex<Talk>>) -> Speaker {
        let (out, said) = unbounded_channel();
        let task = tokio::spawn(speak(setup.clone(), said, talk.clone()));
        lock(&talk).spoken.clear();
        Speaker {
            out,
            talk,
            pending: String::new(),
            said: String::new(),
            started: false,
            task,
        }
    }

    /// More of the reply: its finished words go to the voice, and its first sentence at once,
    /// as the voice otherwise waits for 40 characters.
    pub fn write(&mut self, text: &str) {
        let (ready, rest) = take_speakable(&(std::mem::take(&mut self.pending) + text));
        self.pending = rest;
        self.say(ready);
        if !self.started && self.said.trim_end().ends_with(['.', '!', '?', ':']) {
            self.started = true;
            let _ = self.out.send(Out::Flush);
        }
    }

    fn say(&mut self, text: String) {
        if !text.trim().is_empty() {
            self.said += &text;
            lock(&self.talk).spoken += &text;
            let _ = self.out.send(Out::Text(text));
        }
    }

    /// Says now all it has: Kwami is about to work.
    pub fn flush(&mut self) {
        let rest = std::mem::take(&mut self.pending) + " ";
        self.say(take_speakable(&rest).0);
        let _ = self.out.send(Out::Flush);
    }

    /// Says the rest, and waits until it's all been heard.
    pub async fn end(mut self) -> Result<(), String> {
        self.flush();
        let _ = self.out.send(Out::End);
        (&mut self.task).await.map_err(|err| err.to_string())?
    }
}

async fn speak(
    setup: Setup,
    mut said: UnboundedReceiver<Out>,
    talk: Arc<Mutex<Talk>>,
) -> Result<(), String> {
    if let Some((engine, key)) = setup.speech.engine("engine")? {
        return speak_with(&engine, &key, setup, said, talk).await;
    }
    let (speech, voice) = (&setup.speech, &setup.voice);
    let (model, language) = (speech.word("model"), speech.language());
    let dialogue = speech.dialogue();
    // The dialogue socket takes no tuning; the text to speech one takes it all, once, first.
    let (url, first) = match dialogue {
        true => (
            format!("/v1/text-to-dialogue/stream-input?model_id={model}"),
            json!({"voices": [voice]}),
        ),
        false => (
            format!(
                "/v1/text-to-speech/{voice}/stream-input?model_id={model}&inactivity_timeout=180"
            ),
            json!({"text": " ", "voice_settings": {
                "stability": speech.number("stability", 0.0, 1.0),
                "similarity_boost": speech.number("similarity", 0.0, 1.0),
                "style": speech.number("style", 0.0, 1.0),
                "use_speaker_boost": speech.0.get("boost").and_then(Value::as_bool).unwrap_or(true),
                "speed": speech.number("speed", 0.7, 1.2),
            }}),
        ),
    };
    let url = format!("{}{url}&output_format=pcm_{SPOKEN}{language}", setup.api);
    let mut socket = ws::connect(request(&url, &setup.key)?).await?;
    let send = |value: Value| Message::text(value.to_string());
    let failed = |err: tungstenite::Error| format!("ElevenLabs: {err}");
    socket.send(send(first)).await.map_err(failed)?;
    let mut player = spawn(&setup.play, false)?;
    let mut speaker = player.stdin.take().ok_or("the speaker takes nothing")?;
    let (mut ending, mut sent) = (false, Instant::now());
    let mut clock = Clock::default();
    loop {
        tokio::select! {
            out = said.recv(), if !ending => {
                let message = match (out, dialogue) {
                    (Some(Out::Text(text)), true) => json!({"inputs": [{"text": text, "voice_id": voice}]}),
                    (Some(Out::Text(text)), false) => json!({"text": text}),
                    (Some(Out::Flush), true) => json!({"flush": true}),
                    (Some(Out::Flush), false) => json!({"text": " ", "flush": true}),
                    (Some(Out::End) | None, _) => {
                        ending = true;
                        match dialogue {
                            true => json!({"close_socket": true}),
                            false => json!({"text": ""}),
                        }
                    }
                };
                socket.send(send(message)).await.map_err(failed)?;
                sent = Instant::now();
            }
            () = tokio::time::sleep_until(sent + KEEP_ALIVE), if !ending => {
                let alive = if dialogue { json!({"keep_alive": true}) } else { json!({"text": " "}) };
                socket.send(send(alive)).await.map_err(failed)?;
                sent = Instant::now();
            }
            message = socket.next() => match message {
                Some(Ok(Message::Text(text))) => {
                    let message: Value = serde_json::from_str(&text).unwrap_or_default();
                    // The dialogue socket says it with an underscore, the other in camel case.
                    let last = message["is_final"] == true || message["isFinal"] == true;
                    if let Some(audio) = message["audio"].as_str() {
                        let pcm = Base64::decode_vec(audio).map_err(|_| "ElevenLabs sent no sound")?;
                        clock.play(&mut speaker, &pcm, &talk).await?;
                    } else if let Some(why) = message["message"].as_str().or(message["error"].as_str())
                        && !last
                    {
                        return Err(format!("ElevenLabs: {why}"));
                    }
                    if last {
                        break;
                    }
                }
                Some(Ok(Message::Close(_))) | None => break,
                Some(Err(err)) => return Err(failed(err)),
                Some(Ok(_)) => {}
            },
        }
    }
    // The speaker plays what it has, then ends.
    drop(speaker);
    let _ = player.wait().await;
    Ok(())
}

/// Speaks with `engine`, each sentence asked of it once it's whole, then played.
async fn speak_with(
    engine: &str,
    key: &str,
    setup: Setup,
    mut said: UnboundedReceiver<Out>,
    talk: Arc<Mutex<Talk>>,
) -> Result<(), String> {
    let mut player = spawn(&setup.play, false)?;
    let mut speaker = player.stdin.take().ok_or("the speaker takes nothing")?;
    let (mut clock, mut pending, mut ended) = (Clock::default(), String::new(), false);
    while !ended {
        let whole = match said.recv().await {
            Some(Out::Text(text)) => {
                pending += &text;
                false
            }
            Some(Out::Flush) => true,
            Some(Out::End) | None => {
                ended = true;
                true
            }
        };
        let cut = if whole {
            pending.len()
        } else {
            sentences(&pending)
        };
        let sentence: String = pending.drain(..cut).collect();
        if sentence.trim().is_empty() {
            continue;
        }
        // ponytail: one sentence at a time, the next asked once this one's played; ask ahead if
        // the pauses between them show.
        let (url, headers, body) = engine_request(engine, key, &setup.speech, sentence.trim());
        let answer = post(&url, &headers, &body).await?;
        let pcm = match engine {
            "gemini" => gemini_sound(&answer)?,
            _ => answer,
        };
        clock.play(&mut speaker, &pcm, &talk).await?;
    }
    drop(speaker);
    let _ = player.wait().await;
    Ok(())
}

/// Where the whole sentences in `text` end: after the last stop followed by a space, if what's
/// before it is long enough to ask for on its own.
fn sentences(text: &str) -> usize {
    let mut cut = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        let next = chars.peek().map(|(_, next)| *next);
        if matches!(c, '.' | '!' | '?' | '\n' | ';' | ':') && next.is_some_and(char::is_whitespace)
        {
            cut = at + c.len_utf8();
        }
    }
    if text[..cut].trim().chars().count() >= 15 {
        cut
    } else {
        0
    }
}

/// What `engine` is asked to say `text` as 16-bit PCM at [`SPOKEN`]: its address, headers and
/// body.
fn engine_request(
    engine: &str,
    key: &str,
    speech: &Speech,
    text: &str,
) -> (String, Vec<String>, Value) {
    let speed = speech.number("speed", 0.7, 1.2);
    let voice = |key: &str| speech.chosen(key);
    let json = "Content-Type: application/json".to_owned();
    match engine {
        "cartesia" => (
            "https://api.cartesia.ai/tts/bytes".into(),
            vec![
                format!("Authorization: Bearer {key}"),
                "Cartesia-Version: 2026-08-14".into(),
                json,
            ],
            json!({"model_id": "sonic-3.6", "transcript": text, "voice": {"id": voice("cartesiaVoice")},
                   "output_format": {"container": "raw", "encoding": "pcm_s16le", "sample_rate": SPOKEN},
                   "generation_config": {"speed": speed}}),
        ),
        "deepgram" => {
            let name: String = (voice("deepgramVoice").chars())
                .filter(char::is_ascii_alphanumeric)
                .collect();
            (
                format!(
                    "https://api.deepgram.com/v1/speak?model=aura-2-{name}-en&encoding=linear16\
                         &sample_rate={SPOKEN}&container=none"
                ),
                vec![format!("Authorization: Token {key}"), json],
                json!({"text": text.chars().take(2000).collect::<String>()}),
            )
        }
        "openai" => (
            "https://api.openai.com/v1/audio/speech".into(),
            vec![format!("Authorization: Bearer {key}"), json],
            // Its PCM is 24 kHz, 16-bit, little-endian: SPOKEN's.
            json!({"model": "gpt-4o-mini-tts", "voice": voice("openaiVoice"), "input": text,
                   "response_format": "pcm", "speed": speed}),
        ),
        _ => (
            "https://generativelanguage.googleapis.com/v1beta/interactions".into(),
            vec![format!("x-goog-api-key: {key}"), json],
            json!({"model": "gemini-3.8-flash-tts",
                   "input": [{"type": "user_input", "content": [{"type": "text", "text": text}]}],
                   "response_format": {"type": "audio", "mime_type": "audio/l16", "sample_rate": SPOKEN},
                   "generation_config": {"speech_config": [{"voice": voice("geminiVoice")}]}}),
        ),
    }
}

/// The sound in Gemini's answer: the first audio in it, without a WAV header if it has one.
fn gemini_sound(answer: &[u8]) -> Result<Vec<u8>, String> {
    fn audio(value: &Value) -> Option<&str> {
        match value {
            Value::Object(map) => {
                let is_audio = (["type", "mime_type", "mimeType"].iter())
                    .filter_map(|kind| map.get(*kind).and_then(Value::as_str))
                    .any(|kind| kind.contains("audio"));
                match map.get("data").and_then(Value::as_str) {
                    Some(data) if is_audio => Some(data),
                    _ => map.values().find_map(audio),
                }
            }
            Value::Array(items) => items.iter().find_map(audio),
            _ => None,
        }
    }
    let answer: Value = serde_json::from_slice(answer).map_err(|_| "Gemini answered no JSON")?;
    let data = audio(&answer).ok_or("Gemini sent no sound")?;
    let sound = Base64::decode_vec(data).map_err(|_| "Gemini sent no sound")?;
    let start = match sound.starts_with(b"RIFF") {
        true => sound
            .windows(4)
            .position(|four| four == b"data")
            .map_or(44, |at| at + 8),
        false => 0,
    };
    Ok(sound.get(start..).unwrap_or_default().to_vec())
}

/// What `url` answers `body`, posted with `headers`: through curl, its headers and body in its
/// config on its input, never on a command line.
async fn post(url: &str, headers: &[String], body: &Value) -> Result<Vec<u8>, String> {
    let quoted = |text: &str| {
        text.replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace(['\n', '\r'], "")
    };
    let mut config = format!(
        "url = \"{}\"\ndata-binary = \"{}\"\n",
        quoted(url),
        quoted(&body.to_string())
    );
    for header in headers {
        config += &format!("header = \"{}\"\n", quoted(header));
    }
    let mut curl = Command::new("curl")
        .args([
            "-sS",
            "--fail-with-body",
            "-m",
            "60",
            "--proto",
            "=https",
            "-K",
            "-",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|err| format!("couldn't run curl: {err}"))?;
    if let Some(mut input) = curl.stdin.take() {
        input
            .write_all(config.as_bytes())
            .await
            .map_err(|err| err.to_string())?;
    }
    let out = curl
        .wait_with_output()
        .await
        .map_err(|err| err.to_string())?;
    if !out.status.success() {
        let why = String::from_utf8_lossy(if out.stdout.is_empty() {
            &out.stderr
        } else {
            &out.stdout
        });
        let host = url.split('/').nth(2).unwrap_or(url);
        return Err(format!(
            "{host}: {}",
            why.trim().chars().take(200).collect::<String>()
        ));
    }
    Ok(out.stdout)
}

/// What was written to the speaker, since when.
#[derive(Default)]
struct Clock {
    since: Option<Instant>,
    written: Duration,
}

impl Clock {
    /// Writes `pcm` to `speaker` a slice at a time, never more than [`AHEAD`] ahead of what's
    /// heard, and moves the blob with each.
    async fn play(
        &mut self,
        speaker: &mut (impl AsyncWrite + Unpin),
        pcm: &[u8],
        talk: &Mutex<Talk>,
    ) -> Result<(), String> {
        for slice in pcm.chunks(SLICE) {
            let since = *self.since.get_or_insert_with(Instant::now);
            if let Some(early) = self.written.checked_sub(since.elapsed() + AHEAD) {
                tokio::time::sleep(early).await;
            }
            speaker
                .write_all(slice)
                .await
                .map_err(|_| "the speaker stopped")?;
            self.written += Duration::from_secs_f64(slice.len() as f64 / 2.0 / f64::from(SPOKEN));
            let mut talk = lock(talk);
            (talk.mood, talk.level) = (Mood::Speaking, level(slice));
        }
        Ok(())
    }
}

/// A voice in the user's ElevenLabs account: its id, name, gender (`m`, `f` or `?`), how it
/// sounds, and where its free sample is.
#[derive(Clone, Debug, PartialEq)]
pub struct Listed {
    pub id: String,
    pub name: String,
    pub gender: char,
    pub sounds: String,
    pub sample: String,
}

/// ElevenLabs' JSON at `path` of its API, asked with `key`: through curl, the key in its config
/// on its input, never on a command line.
fn ask(path: &str, key: &str) -> Result<Value, String> {
    use std::io::Write;
    let mut curl = std::process::Command::new("curl")
        .args(["-sS", "-m", "30", "--proto", "=https", "-K", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| format!("couldn't run curl: {err}"))?;
    let key = key.replace(['"', '\\', '\n'], "");
    let config =
        format!("url = \"https://api.elevenlabs.io{path}\"\nheader = \"xi-api-key: {key}\"\n");
    if let Some(mut input) = curl.stdin.take() {
        let _ = input.write_all(config.as_bytes());
    }
    let out = curl.wait_with_output().map_err(|err| err.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_owned());
    }
    let json: Value =
        serde_json::from_slice(&out.stdout).map_err(|_| "ElevenLabs answered no JSON")?;
    match json["detail"]["message"]
        .as_str()
        .or(json["detail"].as_str())
    {
        Some(why) => Err(format!("ElevenLabs: {why}")),
        None => Ok(json),
    }
}

/// The voices on a page of ElevenLabs' `/v2/voices`.
fn listed(page: &Value) -> Vec<Listed> {
    let mut voices = Vec::new();
    for voice in page["voices"].as_array().into_iter().flatten() {
        let labels = &voice["labels"];
        let label = |key: &str| labels[key].as_str().unwrap_or_default();
        let sounds = [
            label("accent"),
            label("age"),
            label("descriptive"),
            label("description"),
        ]
        .into_iter()
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(", ");
        voices.push(Listed {
            id: voice["voice_id"].as_str().unwrap_or_default().to_owned(),
            name: voice["name"].as_str().unwrap_or_default().to_owned(),
            gender: match label("gender") {
                "male" => 'm',
                "female" => 'f',
                _ => '?',
            },
            sounds,
            sample: voice["preview_url"].as_str().unwrap_or_default().to_owned(),
        });
    }
    voices
}

/// The voices in the account `key` is of, all of them, a hundred at a time.
pub fn account(key: &str) -> Result<Vec<Listed>, String> {
    let mut voices = Vec::new();
    let mut next = String::new();
    loop {
        let page = ask(
            &format!("/v2/voices?page_size=100&include_total_count=false{next}"),
            key,
        )?;
        voices.extend(listed(&page));
        let token = page["next_page_token"]
            .as_str()
            .filter(|_| page["has_more"] == true);
        match token {
            // A page token is letters, digits and a few signs: the rest is escaped.
            Some(token) if voices.len() < 1000 => {
                let escaped: String = (token.bytes())
                    .map(|byte| match byte {
                        b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => {
                            char::from(byte).to_string()
                        }
                        _ => format!("%{byte:02X}"),
                    })
                    .collect();
                next = format!("&next_page_token={escaped}");
            }
            _ => return Ok(voices),
        }
    }
}

/// A voice's free sample, playing: stopped as it drops.
pub struct Sample {
    /// What plays it; None once it's to stop.
    running: Arc<Mutex<Option<Vec<std::process::Child>>>>,
    why: Arc<Mutex<Option<String>>>,
}

impl Drop for Sample {
    fn drop(&mut self) {
        let running = self
            .running
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        for mut child in running.into_iter().flatten() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

impl Sample {
    /// Plays voice `id`'s sample, at `url` if known, else as ElevenLabs gives it: fetched by curl,
    /// decoded by ffmpeg, to the speaker. Samples cost nothing.
    pub fn play(key: String, id: String, url: String) -> Sample {
        let running = Arc::new(Mutex::new(Some(Vec::new())));
        let why = Arc::new(Mutex::new(None));
        let sample = Sample {
            running: running.clone(),
            why: why.clone(),
        };
        std::thread::spawn(move || {
            let played = (|| {
                let url = match url.is_empty() {
                    false => url,
                    true => (ask(&format!("/v1/voices/{id}"), &key)?["preview_url"].as_str())
                        .filter(|url| !url.is_empty())
                        .ok_or("ElevenLabs has no sample of it")?
                        .to_owned(),
                };
                if !url.starts_with("https://") {
                    return Err("its sample isn't on https".to_owned());
                }
                if !have("ffmpeg") {
                    return Err("hearing a sample takes ffmpeg, which isn't installed".to_owned());
                }
                let started = |err: std::io::Error| err.to_string();
                let mut curl = std::process::Command::new("curl")
                    .args([
                        "-sS",
                        "-m",
                        "30",
                        "--proto",
                        "=https",
                        "--proto-redir",
                        "=https",
                        "-L",
                        &url,
                    ])
                    .stdout(Stdio::piped())
                    .stderr(Stdio::null())
                    .spawn()
                    .map_err(started)?;
                let fetched = curl.stdout.take().ok_or("curl gave nothing")?;
                let mut ffmpeg = std::process::Command::new("ffmpeg")
                    .args([
                        "-loglevel",
                        "error",
                        "-i",
                        "pipe:0",
                        "-f",
                        "s16le",
                        "-ac",
                        "1",
                    ])
                    .args(["-ar", &SPOKEN.to_string(), "pipe:1"])
                    .stdin(fetched)
                    .stdout(Stdio::piped())
                    .stderr(Stdio::null())
                    .spawn()
                    .map_err(started)?;
                let decoded = ffmpeg.stdout.take().ok_or("ffmpeg gave nothing")?;
                let play = player()?;
                let (program, args) = play.split_first().ok_or("no player")?;
                let player = std::process::Command::new(program)
                    .args(args)
                    .stdin(decoded)
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .map_err(started)?;
                let mut running = running.lock().unwrap_or_else(PoisonError::into_inner);
                match running.as_mut() {
                    Some(all) => all.extend([curl, ffmpeg, player]),
                    // Stopped while it started.
                    None => {
                        for mut child in [curl, ffmpeg, player] {
                            let _ = child.kill();
                            let _ = child.wait();
                        }
                    }
                }
                Ok(())
            })();
            if let Err(err) = played {
                *why.lock().unwrap_or_else(PoisonError::into_inner) = Some(err);
            }
        });
        sample
    }

    /// Why it couldn't play, once it couldn't.
    pub fn why(&self) -> Option<String> {
        self.why
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

/// A short rising chime, as 24 kHz samples: Kwami listens.
fn chime() -> Vec<u8> {
    let rate = f64::from(SPOKEN);
    let mut pcm = Vec::new();
    for (hertz, seconds) in [(660.0, 0.07), (990.0, 0.11)] {
        let count = (rate * seconds) as usize;
        for at in 0..count {
            let fade = (at.min(count - at) as f64 / (rate * 0.01)).min(1.0);
            let wave = (std::f64::consts::TAU * hertz * at as f64 / rate).sin();
            pcm.extend(((wave * fade * 0.25 * 32767.0) as i16).to_le_bytes());
        }
    }
    pcm
}

/// Plays the chime, in the background.
pub fn ring(setup: &Setup) {
    let play = setup.play.clone();
    tokio::spawn(async move {
        if let Ok(mut player) = spawn(&play, false) {
            if let Some(mut speaker) = player.stdin.take() {
                let _ = speaker.write_all(&chime()).await;
            }
            let _ = player.wait().await;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    use std::path::Path;
    #[cfg(unix)]
    use tokio::net::TcpListener;

    #[test]
    fn what_is_said_skips_links_addresses_and_markdown_and_waits_for_whole_words() {
        let said = speakable("**SPY** is up, see [the chart](https://x.y/z) or https://a.b now");
        assert_eq!(said, "SPY is up, see the chart or now");
        assert_eq!(
            take_speakable("It is up 2"),
            ("It is up ".into(), "2".into())
        );
        // Half a link waits until it's whole.
        assert_eq!(
            take_speakable("See [the ch"),
            ("See ".into(), "[the ch".into())
        );
        assert_eq!(
            take_speakable("See [it](u) now"),
            ("See it ".into(), "now".into())
        );
        assert_eq!(take_speakable("word"), (String::new(), "word".into()));
    }

    /// A stand-in for ElevenLabs on this machine: each connection's first line and messages,
    /// answered as `answer` says.
    #[cfg(unix)]
    async fn elevenlabs(answer: fn(&str) -> Vec<Value>) -> (String, UnboundedReceiver<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let api = format!("ws://{}", listener.local_addr().unwrap());
        let (tell, told) = unbounded_channel();
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let tell = tell.clone();
                tokio::spawn(async move {
                    let callback = |request: &tungstenite::handshake::server::Request, response| {
                        let key = request
                            .headers()
                            .get("xi-api-key")
                            .map(|key| key.to_str().unwrap().to_owned());
                        let _ = tell.send(format!("{} key={key:?}", request.uri()));
                        Ok(response)
                    };
                    let mut socket = tokio_tungstenite::accept_hdr_async(stream, callback)
                        .await
                        .unwrap();
                    while let Some(Ok(Message::Text(text))) = socket.next().await {
                        let _ = tell.send(text.to_string());
                        for reply in answer(&text) {
                            let _ = socket.send(Message::text(reply.to_string())).await;
                        }
                    }
                });
            }
        });
        (api, told)
    }

    #[cfg(unix)]
    fn setup(api: String, dir: &Path) -> Setup {
        let shell = |script: String| vec!["sh".into(), "-c".into(), script];
        Setup {
            api,
            key: "key-for-tests".into(),
            voice: "voice-1".into(),
            speech: Speech::default(),
            record: shell(format!("cat {}; sleep 30", dir.join("heard.pcm").display())),
            play: shell(format!("cat >> {}", dir.join("played.pcm").display())),
        }
    }

    #[test]
    fn the_account_s_voices_are_read_with_their_gender_how_they_sound_and_their_sample() {
        let page = json!({"voices": [
            {"voice_id": "a1", "name": "Ana", "preview_url": "https://x/a1.mp3",
             "labels": {"gender": "female", "accent": "castilian", "age": "young"}},
            {"voice_id": "b2", "name": "Bo", "labels": {"descriptive": "calm"}},
        ], "has_more": false});
        let voices = listed(&page);
        assert_eq!(
            voices[0],
            Listed {
                id: "a1".into(),
                name: "Ana".into(),
                gender: 'f',
                sounds: "castilian, young".into(),
                sample: "https://x/a1.mp3".into(),
            }
        );
        assert_eq!(
            (
                voices[1].gender,
                voices[1].sounds.as_str(),
                voices[1].sample.as_str()
            ),
            ('?', "calm", "")
        );
    }

    #[test]
    fn other_engines_are_asked_for_its_sound_and_deepgram_heard() {
        let speech = Speech::of(&Map::from_iter([("openaiVoice".into(), json!("cedar"))]));
        let (url, headers, body) = engine_request("openai", "k", &speech, "Hi.");
        assert_eq!(url, "https://api.openai.com/v1/audio/speech");
        assert_eq!(headers[0], "Authorization: Bearer k");
        assert_eq!(
            (body["voice"].as_str(), body["response_format"].as_str()),
            (Some("cedar"), Some("pcm"))
        );
        let (url, ..) = engine_request("deepgram", "k", &speech, "Hi.");
        assert!(
            url.contains(
                "model=aura-2-thalia-en&encoding=linear16&sample_rate=24000&container=none"
            )
        );
        let (_, _, body) = engine_request("gemini", "k", &speech, "Hi.");
        assert_eq!(
            body["generation_config"]["speech_config"][0]["voice"],
            "Kore"
        );
        // Gemini's answer, its sound in a WAV.
        let mut wav = b"RIFF\0\0\0\0WAVEfmt ".to_vec();
        wav.extend([0; 16]);
        wav.extend(b"data\x04\0\0\0");
        wav.extend([1, 2, 3, 4]);
        let answer = json!({"steps": [{"type": "model_output", "content": [
            {"type": "audio", "mime_type": "audio/wav", "data": Base64::encode_string(&wav)}]}]});
        assert_eq!(
            gemini_sound(answer.to_string().as_bytes()),
            Ok(vec![1, 2, 3, 4])
        );
        // Sentences go once whole and long enough, numbers not cut.
        assert_eq!(
            sentences("SPY is at 731.5 now. And"),
            "SPY is at 731.5 now.".len()
        );
        assert_eq!(sentences("Yes. And"), 0);
        // Deepgram: what's being said, then the turn once a pause ends it.
        let results = |said: &str, last: bool, ended: bool| {
            json!({"type": "Results",
            "is_final": last, "speech_final": ended, "channel": {"alternatives": [{"transcript": said}]}})
        };
        let mut turn = String::new();
        assert_eq!(
            deepgram_heard(&results("how is", false, false), &mut turn),
            Some(Heard::Partial(" how is".into()))
        );
        assert_eq!(
            deepgram_heard(&results("How is SPY", true, false), &mut turn),
            Some(Heard::Partial("How is SPY".into()))
        );
        assert_eq!(
            deepgram_heard(&results("doing?", true, true), &mut turn),
            Some(Heard::Said("How is SPY doing?".into()))
        );
        assert_eq!(
            deepgram_heard(&json!({"type": "UtteranceEnd"}), &mut turn),
            None
        );
    }

    #[test]
    fn its_own_voice_heard_back_is_not_the_user_talking_over_it_and_hey_kwami_wakes_it() {
        let spoken = "SPY is at 731 dollars, up a bit since the open.";
        assert!(echo("is at 731 dollars", spoken), "its own words");
        assert!(echo("uh mm", spoken), "noise");
        assert!(!echo("stop", spoken) && !echo("wait, what about QQQ?", spoken));
        assert_eq!(
            woken("Hey Kwami, what's SPY at?", "Kwami").as_deref(),
            Some("what's SPY at?")
        );
        assert_eq!(woken("okay, Kwame", "Kwami").as_deref(), Some(""));
        assert_eq!(
            woken("Oye Jarvis: abre el oro", "Jarvis").as_deref(),
            Some("abre el oro")
        );
        assert_eq!(
            woken("the kwami library", "Kwami"),
            None,
            "no greeting, no wake"
        );
        assert_eq!(woken("hey there", "Kwami"), None);
    }

    #[test]
    fn answers_are_said_aloud_as_the_voice_tab_says_and_its_settings_keep_to_their_bounds() {
        let speech = |kept: Value| Speech::of(kept.as_object().unwrap());
        assert!(Speech::default().aloud(true) && !Speech::default().aloud(false));
        assert!(speech(json!({"aloud": "always"})).aloud(false));
        assert!(!speech(json!({"aloud": "never"})).aloud(true));
        let odd = speech(json!({"speed": 9, "pause": "long", "language": "es&x=1"}));
        assert_eq!(odd.number("speed", 0.7, 1.2), 1.2);
        assert_eq!(
            odd.number("pause", 0.3, 3.0),
            PAUSE,
            "not a number: the default"
        );
        assert_eq!(
            odd.language(),
            "",
            "only a language's two letters go in an address"
        );
        assert!(
            Speech::default().dialogue()
                && !speech(json!({"model": "eleven_flash_v2_5"})).dialogue()
        );
        let tab = tab().to_string();
        assert!(
            defaults()
                .keys()
                .all(|key| key == "voice" || tab.contains(&format!("\"{key}\"")))
        );
    }

    #[cfg(unix)] // Its stand-ins for the microphone and the speaker are shell's.
    #[test]
    fn a_question_spoken_is_heard_and_the_answer_comes_out_of_the_speaker() {
        let dir = std::env::temp_dir().join(format!("quantika-voice-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // 150 ms of a voice: a chunk to send and half of one that waits. Then the answer's sound.
        let heard: Vec<u8> = (0..CHUNK as u16 * 3 / 2)
            .flat_map(|at| at.wrapping_mul(50).to_le_bytes())
            .collect();
        std::fs::write(dir.join("heard.pcm"), &heard).unwrap();
        let sound: Vec<u8> = (0..4800u16)
            .flat_map(|at| at.wrapping_mul(7).to_le_bytes())
            .collect();
        static SOUND: std::sync::OnceLock<String> = std::sync::OnceLock::new();
        SOUND.get_or_init(|| Base64::encode_string(&sound));
        let runtime = ws::runtime().unwrap();
        runtime.block_on(async {
            let (api, mut told) = elevenlabs(|text| {
                let message: Value = serde_json::from_str(text).unwrap();
                match () {
                    () if message["message_type"] == "input_audio_chunk" => {
                        vec![json!({"message_type": "partial_transcript", "text": "how"}),
                             json!({"message_type": "committed_transcript", "text": "How's SPY?"})]
                    }
                    () if message["close_socket"] == true || message["text"] == "" => {
                        vec![json!({"audio": SOUND.get().unwrap()}), json!({"is_final": true})]
                    }
                    () => vec![],
                }
            })
            .await;
            let setup = setup(api, &dir);
            let talk = Arc::new(Mutex::new(Talk::default()));
            let mut ears = Ears::open(&setup, talk.clone()).await.unwrap();
            assert_eq!(ears.next().await, Ok(Some("How's SPY?".into())));
            let opened = told.recv().await.unwrap();
            assert!(opened.starts_with("/v1/speech-to-text/realtime?model_id=scribe_v2_realtime"), "{opened}");
            assert!(opened.ends_with("key=Some(\"key-for-tests\")"), "the key in a header: {opened}");
            let chunk: Value = serde_json::from_str(&told.recv().await.unwrap()).unwrap();
            let audio = Base64::decode_vec(chunk["audio_base_64"].as_str().unwrap()).unwrap();
            assert_eq!(audio, heard[..CHUNK]);
            assert_eq!(lock(&talk).mood, Mood::Listening);
            ears.mute(true);
            drop(ears);
            while told.try_recv().is_ok() {}

            let mut speaker = Speaker::start(&setup, talk.clone());
            speaker.write("**It** is at [731](https://x) dollars. ");
            speaker.write("Up a bit");
            speaker.end().await.unwrap();
            let played = std::fs::read(dir.join("played.pcm")).unwrap();
            assert_eq!(played, sound, "all of it, in order");
            let mut sent = Vec::new();
            while let Ok(line) = told.try_recv() {
                sent.push(line);
            }
            assert!(sent[0].starts_with("/v1/text-to-dialogue/stream-input?model_id=eleven_v4_turbo&output_format=pcm_24000"), "{sent:?}");
            let sent: Vec<Value> = sent[1..].iter().map(|line| serde_json::from_str(line).unwrap()).collect();
            let say = |text: &str| json!({"inputs": [{"text": text, "voice_id": "voice-1"}]});
            assert_eq!(
                sent,
                [json!({"voices": ["voice-1"]}), say("It is at 731 dollars. "), json!({"flush": true}),
                 say("Up a "), say("bit "), json!({"flush": true}), json!({"close_socket": true})]
            );

            // Tuned, it speaks on the text to speech socket, with the tuning first.
            std::fs::remove_file(dir.join("played.pcm")).unwrap();
            let kept = json!({"model": "eleven_flash_v2_5", "speed": 1.1, "language": "es", "boost": false});
            let tuned = Setup { speech: Speech::of(kept.as_object().unwrap()), ..setup.clone() };
            let mut speaker = Speaker::start(&tuned, talk.clone());
            speaker.write("Hola. ");
            speaker.end().await.unwrap();
            assert_eq!(std::fs::read(dir.join("played.pcm")).unwrap(), sound);
            let mut sent = Vec::new();
            while let Ok(line) = told.try_recv() {
                sent.push(line);
            }
            assert!(
                sent[0].starts_with("/v1/text-to-speech/voice-1/stream-input?model_id=eleven_flash_v2_5\
                                     &inactivity_timeout=180&output_format=pcm_24000&language_code=es"),
                "{sent:?}"
            );
            let sent: Vec<Value> = sent[1..].iter().map(|line| serde_json::from_str(line).unwrap()).collect();
            let tuning = json!({"stability": 0.5, "similarity_boost": 0.75, "style": 0.0,
                                "use_speaker_boost": false, "speed": 1.1});
            let flush = json!({"text": " ", "flush": true});
            assert_eq!(
                sent,
                [json!({"text": " ", "voice_settings": tuning}), json!({"text": "Hola. "}), flush.clone(),
                 flush, json!({"text": ""})]
            );
        });
        let _ = std::fs::remove_dir_all(&dir);
    }
}
