//! Kwami's voice, as LEX's: what the user says, heard through ElevenLabs' realtime Scribe, and
//! its answers spoken through ElevenLabs' Text to Dialogue, both over WebSockets. The microphone
//! is `parec`, else `pw-record`, and the speaker `pacat`, else `pw-play`. The API key goes in a
//! header, never on a command line or in the environment.

use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use base64ct::{Base64, Encoding};
use futures_util::{SinkExt, StreamExt};
use quantika_data::ws::{self, Message, tungstenite};
use serde_json::{Value, json};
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
/// The voices the Kwami pane offers: George, then LexDictum's Castilian ones (the kwami library's
/// `ELEVEN_VOICES`), each with how it sounds.
pub const VOICES: [(&str, &str, &str); 13] = [
    ("George", VOICE, "English man: warm and steady"),
    (
        "Alex",
        "7ilYbYb99yBZGMUUKSaf",
        "Spanish man: neutral, clear and calm",
    ),
    (
        "Gabriela",
        "ERYLdjEaddaiN9sDjaMX",
        "Spanish woman: bright and professional",
    ),
    (
        "Emilio",
        "ZCh4e9eZSUf41K4cmCEL",
        "Spanish man: warm, firm and convincing",
    ),
    (
        "Sara",
        "KHCvMklQZZo0O30ERnVn",
        "Spanish woman: kind and full of nuance",
    ),
    (
        "Jesús",
        "5IDdqnXnlsZ1FCxoOFYg",
        "Spanish man: deep, firm and reassuring",
    ),
    (
        "Lydia",
        "SDVJaMLoJa7wc3s2sn7d",
        "Spanish woman: warm, energetic and confident",
    ),
    (
        "David",
        "y6WtESLj18d0diFRruBs",
        "Spanish young man: clear, calm and elegant",
    ),
    (
        "Raquel",
        "1eHrpOW5l98cxiSRjbzJ",
        "Spanish young woman: bright and cheerful",
    ),
    (
        "Jaime",
        "43h7ymOnaaYdWr3dRbsS",
        "Spanish man: confident, clear and warm",
    ),
    (
        "Eva",
        "RgXx32WYOGrd7gFNifSf",
        "Spanish woman: warm, soft and convincing",
    ),
    (
        "Carmelo",
        "5egO01tkUjEzu7xSSE8M",
        "Spanish older man: deep and unhurried",
    ),
    (
        "Alegría",
        "9oWKy782oltLmeuOUdq7",
        "Spanish older woman: diplomatic and confident",
    ),
];
/// How long a pause ends what the user says: LEX's.
const PAUSE: f64 = 1.3;
/// How long it listens to nothing before it stops.
const QUIET: Duration = Duration::from_secs(20);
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
    pub record: Vec<String>,
    pub play: Vec<String>,
}

impl Setup {
    /// ElevenLabs with the user's key, and this machine's sound, or why not.
    pub fn find() -> Result<Setup, String> {
        let (key, voice) = crate::keys::voice().ok_or(
            "Kwami needs an ElevenLabs key to talk: quantika-cli keys set voice --venue elevenlabs",
        )?;
        let path = std::env::var_os("PATH").unwrap_or_default();
        let have =
            |program: &str| std::env::split_paths(&path).any(|dir| dir.join(program).is_file());
        let words = |words: &[&str]| words.iter().map(|word| (*word).to_owned()).collect();
        let record = if have("parec") {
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
        let play = if have("pacat") {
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
        Ok(Setup {
            api: API.into(),
            key,
            voice,
            record,
            play,
        })
    }
}

fn lock(talk: &Mutex<Talk>) -> std::sync::MutexGuard<'_, Talk> {
    talk.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A request to `url` with the key in its header.
fn request(url: &str, key: &str) -> Result<tungstenite::handshake::client::Request, String> {
    use tungstenite::client::IntoClientRequest;
    let mut request = url.into_client_request().map_err(|err| err.to_string())?;
    let key = tungstenite::http::HeaderValue::from_str(key)
        .map_err(|_| "the ElevenLabs key isn't one")?;
    request.headers_mut().insert("xi-api-key", key);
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
enum Heard {
    /// Someone is speaking.
    Partial,
    Said(String),
    Failed(String),
}

/// The microphone, open to Scribe until it drops.
pub struct Ears {
    heard: UnboundedReceiver<Heard>,
    muted: Arc<AtomicBool>,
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
        let url = format!(
            "{}/v1/speech-to-text/realtime?model_id=scribe_v2_realtime&audio_format=pcm_{HEARD}\
             &commit_strategy=vad&vad_silence_threshold_secs={PAUSE}&vad_threshold=0.4",
            setup.api
        );
        let socket = ws::connect(request(&url, &setup.key)?).await?;
        let mut recorder = spawn(&setup.record, true)?;
        let microphone = recorder
            .stdout
            .take()
            .ok_or("the microphone has no output")?;
        let (told, heard) = unbounded_channel();
        let muted = Arc::new(AtomicBool::new(false));
        let task = tokio::spawn(hear(
            socket,
            (recorder, microphone),
            muted.clone(),
            talk,
            told,
        ));
        Ok(Ears {
            heard,
            muted,
            until: Instant::now() + QUIET,
            task,
        })
    }

    /// What the user said next, or None after [`QUIET`] of nothing.
    pub async fn next(&mut self) -> Result<Option<String>, String> {
        loop {
            tokio::select! {
                heard = self.heard.recv() => match heard {
                    Some(Heard::Partial) => self.until = Instant::now() + QUIET,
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
        self.muted.store(muted, Ordering::Relaxed);
        self.until = Instant::now() + QUIET;
    }
}

async fn hear(
    socket: ws::Socket,
    (_recorder, mut microphone): (Child, tokio::process::ChildStdout),
    muted: Arc<AtomicBool>,
    talk: Arc<Mutex<Talk>>,
    told: UnboundedSender<Heard>,
) {
    let why = listen(socket, &mut microphone, &muted, &talk, &told).await;
    let _ = told.send(Heard::Failed(why));
}

/// Sends what the microphone hears and tells what Scribe makes of it, until something fails.
async fn listen(
    socket: ws::Socket,
    microphone: &mut (impl AsyncRead + Unpin),
    muted: &AtomicBool,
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
                    if muted.load(Ordering::Relaxed) {
                        audio.fill(0);
                    } else {
                        let mut talk = lock(talk);
                        (talk.mood, talk.level) = (Mood::Listening, level(&audio));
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
                        "partial_transcript" => drop(told.send(Heard::Partial)),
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
        let task = tokio::spawn(speak(setup.clone(), said, talk));
        Speaker {
            out,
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
    let url = format!(
        "{}/v1/text-to-dialogue/stream-input?model_id={MODEL}&output_format=pcm_{SPOKEN}",
        setup.api
    );
    let mut socket = ws::connect(request(&url, &setup.key)?).await?;
    let send = |value: Value| Message::text(value.to_string());
    let failed = |err: tungstenite::Error| format!("ElevenLabs: {err}");
    socket
        .send(send(json!({"voices": [setup.voice]})))
        .await
        .map_err(failed)?;
    let mut player = spawn(&setup.play, false)?;
    let mut speaker = player.stdin.take().ok_or("the speaker takes nothing")?;
    let (mut ending, mut sent) = (false, Instant::now());
    let mut clock = Clock::default();
    loop {
        tokio::select! {
            out = said.recv(), if !ending => {
                let message = match out {
                    Some(Out::Text(text)) => json!({"inputs": [{"text": text, "voice_id": setup.voice}]}),
                    Some(Out::Flush) => json!({"flush": true}),
                    Some(Out::End) | None => {
                        ending = true;
                        json!({"close_socket": true})
                    }
                };
                socket.send(send(message)).await.map_err(failed)?;
                sent = Instant::now();
            }
            () = tokio::time::sleep_until(sent + KEEP_ALIVE), if !ending => {
                socket.send(send(json!({"keep_alive": true}))).await.map_err(failed)?;
                sent = Instant::now();
            }
            message = socket.next() => match message {
                Some(Ok(Message::Text(text))) => {
                    let message: Value = serde_json::from_str(&text).unwrap_or_default();
                    if let Some(audio) = message["audio"].as_str() {
                        let pcm = Base64::decode_vec(audio).map_err(|_| "ElevenLabs sent no sound")?;
                        clock.play(&mut speaker, &pcm, &talk).await?;
                    } else if message["is_final"] != true && message["is_final_audio_for_turn"] != true {
                        let why = message["message"].as_str().or(message["error"].as_str());
                        return Err(format!("ElevenLabs: {}", why.unwrap_or(&text)));
                    }
                    if message["is_final"] == true {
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
    use std::path::Path;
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

    fn setup(api: String, dir: &Path) -> Setup {
        let shell = |script: String| vec!["sh".into(), "-c".into(), script];
        Setup {
            api,
            key: "key-for-tests".into(),
            voice: "voice-1".into(),
            record: shell(format!("cat {}; sleep 30", dir.join("heard.pcm").display())),
            play: shell(format!("cat >> {}", dir.join("played.pcm").display())),
        }
    }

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
                    () if message["close_socket"] == true => {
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
        });
        let _ = std::fs::remove_dir_all(&dir);
    }
}
