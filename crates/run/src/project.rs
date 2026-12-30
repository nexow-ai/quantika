//! A project's own strategies: the Rust files in its `strategies/` folder, a strategy each, run
//! by file name. They are built, with the engine and commands of Quantika's own source, into a
//! program of their own, so they never have to be added to it. That's the checkout this program was
//! built from, or where there's none, as with an installer's, a copy from GitHub. The builds are kept in Quantika's shared data, `~/.local/share/quantika/build`, or in
//! `$QUANTIKA_HOME/build`: every project's, as they share all but their strategies.

use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use quantika_data::os;
use quantika_data::shared_home;

use crate::commands;

/// The folder in a project with its strategies.
pub const FOLDER: &str = "strategies";

/// The longest line a program's output may have: a widget's frame is one.
pub const LINE: u64 = 8 << 20;

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Quantika's source, which projects are built with: the checkout this program was built from, or
/// where there's none, the copy [`fetch`] makes.
pub fn source() -> PathBuf {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    match here.join("Cargo.toml").is_file() {
        true => here.ancestors().nth(2).unwrap_or(here).to_owned(),
        false => shared().join("source"),
    }
}

/// Quantika's shared data, whatever the project.
fn shared() -> PathBuf {
    let home = std::env::var_os("QUANTIKA_HOME").map(PathBuf::from);
    home.unwrap_or_else(shared_home)
}

/// Has [`source`] there and of this program's version, from GitHub if need be, for who has the
/// Rust it's to be built with. It says so on the way if it `tells`.
pub fn fetch(tells: bool) -> Result<PathBuf, String> {
    let source = source();
    if source != shared().join("source") || is_this_version(&source) {
        return Ok(source);
    }
    if !Path::new(cargo().get_program()).is_absolute() {
        return Err(
            "your own strategies are compiled with Rust, which isn't installed: get it from \
             https://rustup.rs, then try again"
                .into(),
        );
    }
    if tells {
        eprintln!("Fetching Quantika {VERSION}'s source, to build your strategies with");
    }
    let new = source.with_file_name(format!("source-{}", std::process::id()));
    let _ = fs::remove_dir_all(&new);
    let done = fs::create_dir_all(&new)
        .map_err(|err| format!("{}: {err}", new.display()))
        .and_then(|()| {
            let url =
                format!("https://github.com/nexow-ai/quantika/archive/refs/tags/v{VERSION}.tar.gz");
            // Of HTTPS only, wherever GitHub sends it on to.
            let only = ["--proto", "=https", "--proto-redir", "=https"];
            let more = ["-fsSL", "--retry", "2", "-o", ARCHIVE, &url];
            runs(&new, "curl", &[&only[..], &more[..]].concat())
        })
        .and_then(|()| unpack(&new, &source));
    let _ = fs::remove_dir_all(&new);
    done.map(|()| source)
        .map_err(|why| format!("Quantika's source, which strategies are built with: {why}"))
}

/// GitHub's archive of the source, in the folder it's unpacked in.
const ARCHIVE: &str = "source.tar.gz";

fn is_this_version(source: &Path) -> bool {
    let manifest = fs::read_to_string(source.join("Cargo.toml")).unwrap_or_default();
    let version = format!("version = \"{VERSION}\"");
    manifest.lines().any(|line| line == version)
}

/// Puts what's in the archive in the folder `new` at `source`, in the place of what was there.
fn unpack(new: &Path, source: &Path) -> Result<(), String> {
    // By its name alone: some take a Windows path for another computer's.
    runs(new, "tar", &["-xzf", ARCHIVE, "--strip-components=1"])?;
    if !is_this_version(new) {
        return Err(format!("what came isn't {VERSION}'s"));
    }
    let wrong = |err: std::io::Error| format!("{}: {err}", source.display());
    fs::remove_file(new.join(ARCHIVE)).map_err(wrong)?;
    if source.exists() {
        fs::remove_dir_all(source).map_err(wrong)?;
    }
    fs::rename(new, source).map_err(wrong)
}

/// Runs `program` in `folder` with `args`, for no longer than a slow connection takes.
fn runs(folder: &Path, program: &str, args: &[&str]) -> Result<(), String> {
    let mut command = Command::new(program);
    command.args(args).current_dir(folder);
    let out = os::alone(&mut command, Duration::from_secs(900));
    let out = out.map_err(|err| format!("{program}: {err}"))?;
    match out.status.success() {
        true => Ok(()),
        false => {
            let said = String::from_utf8_lossy(&out.stderr);
            Err(said.lines().last().unwrap_or(program).trim().to_owned())
        }
    }
}

/// The strategies in `root`, by file name, in order. Other files and folders there, such as a
/// module a strategy uses, aren't strategies.
pub fn names(root: &Path) -> Vec<String> {
    let files = fs::read_dir(root.join(FOLDER)).into_iter().flatten();
    let mut names: Vec<String> = (files.flatten())
        .map(|file| file.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs") && path.is_file())
        .filter_map(|path| Some(path.file_stem()?.to_string_lossy().into_owned()))
        .filter(|name| !name.starts_with('.'))
        .collect();
    names.sort();
    names
}

/// A project whose strategies can be built.
pub struct Project {
    root: PathBuf,
    names: Vec<String>,
}

/// The project in `root`, if `command` with `args` needs its strategies: to list them, or to run
/// one of them.
pub fn needed(root: &Path, command: &str, args: &[String]) -> Result<Option<Project>, String> {
    let names = names(root);
    let wanted = match command {
        "strategies" => !names.is_empty(),
        _ => args.first().is_some_and(|name| names.contains(name)),
    };
    if !wanted {
        return Ok(None);
    }
    for name in &names {
        if quantika_strategies::find(name).is_some() {
            return Err(format!(
                "{FOLDER}/{name}.rs: Quantika has a {name} of its own, so call it something else"
            ));
        }
        let word = name
            .chars()
            .all(|c| matches!(c, 'a'..='z' | '0'..='9' | '_'));
        if !word || !name.starts_with(|c: char| c.is_ascii_lowercase()) {
            return Err(format!(
                "{FOLDER}/{name}.rs: name it in lowercase letters, digits and _, like my_strategy.rs"
            ));
        }
    }
    let root = os::real(root).map_err(|err| format!("{}: {err}", root.display()))?;
    Ok(Some(Project { root, names }))
}

impl Project {
    /// Builds the strategies and runs `command` with them, in this process's place. Returns only
    /// if that fails.
    pub fn exec(&self, command: &str, args: &[String]) -> String {
        match self.build() {
            Ok(program) => {
                let mut run = Command::new(&program);
                os::named(&mut run, "quantika-cli").arg(command).args(args);
                format!("{}: {}", program.display(), os::replace(&mut run))
            }
            Err(err) => err,
        }
    }

    /// Builds the strategies, if they or Quantika changed, and returns the program.
    fn build(&self) -> Result<PathBuf, String> {
        let source = fetch(true)?;
        let mut hasher = DefaultHasher::new();
        self.root.hash(&mut hasher);
        // Of its own name, as every project's program goes in the one target folder: they share
        // the build of everything but their strategies.
        let id = format!("project-{:016x}", hasher.finish());
        // Not in the project's own data: the build of all but its strategies is the same.
        let build = shared().join("build");
        let dir = build.join(&id);
        let wrong = |err: std::io::Error| format!("{}: {err}", dir.display());
        fs::create_dir_all(dir.join("src")).map_err(wrong)?;
        let dir = os::real(&dir).map_err(wrong)?;
        // Quantika's versions of its dependencies, again whenever it changes them.
        let locked = fs::read_to_string(source.join("Cargo.lock")).map_err(wrong)?;
        if write(&dir.join("quantika.lock"), &locked).map_err(wrong)? {
            fs::write(dir.join("Cargo.lock"), &locked).map_err(wrong)?;
            eprintln!(
                "Building {}'s strategies: a few minutes the first time, then seconds",
                self.root.display()
            );
        }
        write(&dir.join("Cargo.toml"), &manifest(&id, &source)?).map_err(wrong)?;
        write(&dir.join("src/main.rs"), &self.program()?).map_err(wrong)?;

        let mut cargo = cargo();
        cargo
            .args([
                "build",
                "--quiet",
                "--message-format=json-render-diagnostics",
            ])
            .arg("--manifest-path")
            .arg(dir.join("Cargo.toml"))
            // Where .cargo/config.toml builds for this machine's CPU.
            .current_dir(&source)
            .stdin(Stdio::null())
            .stderr(Stdio::inherit());
        // As this program was built: tests don't wait for an optimized build.
        if !cfg!(debug_assertions) {
            cargo.arg("--release");
        }
        if std::env::var_os("CARGO_TARGET_DIR").is_none() {
            cargo.arg("--target-dir").arg(dir.with_file_name("target"));
        }
        let built = (cargo.output())
            .map_err(|err| format!("cargo, which builds a project's strategies: {err}"))?;
        if !built.status.success() {
            return Err(format!(
                "{FOLDER}/ doesn't compile: quantika-cli strategies, in the project, shows why"
            ));
        }
        (String::from_utf8_lossy(&built.stdout).lines())
            .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
            .filter_map(|message| message["executable"].as_str().map(PathBuf::from))
            .next_back()
            .ok_or_else(|| "cargo built no program".into())
    }

    /// The source of the program: a module for each strategy, and the commands.
    fn program(&self) -> Result<String, String> {
        let mut program = format!(
            "// Written by quantika-cli for the strategies in {:?}.\n\n\
             #[allow(unused_imports)]\nuse quantika_strategies::{{Entry, Params}};\n\n",
            self.root
        );
        let mut listed = String::new();
        for name in &self.names {
            let file = self.root.join(FOLDER).join(format!("{name}.rs"));
            let file = utf8(&file)?;
            // r#, as a strategy may be called what Rust calls something else.
            program += &format!("#[path = {file:?}]\nmod r#{name};\n");
            listed += &format!("    ({name:?}, r#{name}::ENTRY),\n");
        }
        program += &format!(
            "\nconst STRATEGIES: &[(&str, Entry)] = &[\n{listed}];\n\n\
             fn main() -> std::process::ExitCode {{\n    quantika_run::main(STRATEGIES)\n}}\n"
        );
        Ok(program)
    }
}

fn utf8(path: &Path) -> Result<&str, String> {
    path.to_str()
        .ok_or_else(|| format!("{}: its name isn't UTF-8", path.display()))
}

/// The manifest of project `id`'s program, with the crates of the Quantika in `source`.
fn manifest(id: &str, source: &Path) -> Result<String, String> {
    let mut manifest = format!(
        "# Written by quantika-cli.\n[package]\nname = \"{id}\"\nversion = \"0.0.0\"\n\
         edition = \"2024\"\npublish = false\n\n[workspace]\n\n\
         # Not Quantika's fat LTO: the engine runs some 25% slower for it, but an edited strategy\n\
         # builds in seconds.\n\
         [profile.release]\nincremental = true\n\n[dependencies]\n"
    );
    for name in ["core", "data", "engine", "run", "strategies"] {
        let path = source.join("crates").join(name);
        // A JSON string is a TOML one too.
        let path = serde_json::Value::from(utf8(&path)?);
        manifest += &format!("quantika-{name} = {{ path = {path} }}\n");
    }
    Ok(manifest)
}

/// Writes `text` to `path` unless that's what is there, for cargo to see only real changes.
/// Returns whether it did.
fn write(path: &Path, text: &str) -> std::io::Result<bool> {
    if fs::read_to_string(path).is_ok_and(|now| now == text) {
        return Ok(false);
    }
    fs::write(path, text).map(|()| true)
}

/// `cargo`, also from where rustup puts it, which a program started from the desktop's menu may
/// not have on its PATH.
fn cargo() -> Command {
    let home = std::env::var_os("CARGO_HOME").map(PathBuf::from);
    let home = home.or_else(|| std::env::home_dir().map(|home| home.join(".cargo")));
    let path = std::env::var_os("PATH").unwrap_or_default();
    let dirs = std::env::split_paths(&path).chain(home.map(|home| home.join("bin")));
    let path = std::env::join_paths(dirs).unwrap_or(path);
    // Looked up here, as a Command may do it on the PATH it was started with.
    let mut cargo = Command::new(os::on_path(&path, "cargo").unwrap_or_else(|| "cargo".into()));
    cargo.env("PATH", path);
    cargo
}

/// A strategy as a list or a form shows it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Info {
    pub name: &'static str,
    pub about: &'static str,
    /// Each parameter and its default.
    pub params: &'static [(&'static str, f64)],
}

/// Quantika's own strategies, then those of the project in `root`, without building it: only the
/// names of its own are known.
pub fn unbuilt(root: &Path) -> Vec<Info> {
    let mut all = commands::infos();
    for name in names(root) {
        if !all.iter().any(|info| info.name == name) {
            all.push(Info {
                name: leak(name),
                about: "this project's: reading its parameters…",
                params: &[],
            });
        }
    }
    all
}

/// Quantika's own strategies and those of the project in `root`, built by `quantika`, the
/// quantika-cli to run.
pub fn built(quantika: &Path, root: &Path) -> Result<Vec<Info>, String> {
    let said = ask(quantika, root, &["strategies", "--json"])?;
    let said: serde_json::Value = serde_json::from_str(&said).map_err(|err| err.to_string())?;
    let read = |info: &serde_json::Value| {
        let params = (info["params"].as_array()?.iter())
            .map(|param| Some((leak(param[0].as_str()?.into()), param[1].as_f64()?)))
            .collect::<Option<Vec<_>>>()?;
        Some(Info {
            name: leak(info["name"].as_str()?.into()),
            about: leak(info["about"].as_str()?.into()),
            params: params.leak(),
        })
    };
    (said.as_array().into_iter().flatten().map(read))
        .collect::<Option<_>>()
        .ok_or_else(|| "unreadable strategies".into())
}

/// Backtests `words` as `quantika`, a quantika-cli, does in the project in `root`, and returns
/// the run's id.
pub fn backtest(quantika: &Path, root: &Path, words: &[String]) -> Result<i64, String> {
    let words: Vec<&str> = (["backtest"].into_iter())
        .chain(words.iter().map(String::as_str))
        .collect();
    let said = ask(quantika, root, &words)?;
    (said.rsplit_once("run #"))
        .and_then(|(_, id)| id.trim().parse().ok())
        .ok_or_else(|| "the backtest didn't say which run it is".into())
}

/// What `quantika` prints with `args` in `root`, or the last line of why it failed.
fn ask(quantika: &Path, root: &Path, args: &[&str]) -> Result<String, String> {
    start(quantika, root, args)?.answer()
}

/// A quantika-cli that runs.
pub struct Asked {
    child: Child,
    /// Its process, until it has ended.
    running: Running,
}

/// Ends a quantika-cli and all it started, such as the compiler. Shared with whoever waits for
/// its answer.
#[derive(Clone)]
pub struct Running(Arc<Mutex<Option<u32>>>);

impl Running {
    pub fn cancel(&self) {
        if let Ok(process) = self.0.lock()
            && let Some(id) = *process
        {
            os::stop(id);
        }
    }
}

/// Starts `quantika` with `args` in `root`, in a process group of its own.
pub fn start(quantika: &Path, root: &Path, args: &[&str]) -> Result<Asked, String> {
    start_without(quantika, root, args, &[])
}

/// As [`start`], with the environment variables `hidden` left out of its own.
pub fn start_without(
    program: &Path,
    root: &Path,
    args: &[&str],
    hidden: &[&str],
) -> Result<Asked, String> {
    let mut command = Command::new(program);
    for var in hidden {
        command.env_remove(var);
    }
    command
        .args(args)
        .current_dir(root)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let child = os::apart(&mut command)
        .spawn()
        .map_err(|err| format!("{}: {err}", program.display()))?;
    let running = Running(Arc::new(Mutex::new(Some(child.id()))));
    Ok(Asked { child, running })
}

impl Asked {
    pub fn running(&self) -> Running {
        self.running.clone()
    }

    /// Hands `each` what it prints, line by line, and whether it said it as an error, until it
    /// ends. A line over [`LINE`] bytes is skipped, and said as an error. Fails with the last
    /// line of why it did.
    pub fn follow(mut self, each: impl Fn(&str, bool) + Sync) -> Result<(), String> {
        let (out, errors) = (self.child.stdout.take(), self.child.stderr.take());
        let last = Mutex::new(String::new());
        thread::scope(|scope| {
            scope.spawn(|| {
                for (line, _) in errors.into_iter().flat_map(lines) {
                    each(&line, true);
                    if let Ok(mut last) = last.lock() {
                        *last = line;
                    }
                }
            });
            for (line, skipped) in out.into_iter().flat_map(lines) {
                each(&line, skipped);
            }
        });
        match self.wait()? {
            true => Ok(()),
            false => Err(why(last.into_inner().unwrap_or_default().as_bytes())),
        }
    }

    /// Waits for it to end, once it says no more. Returns whether it did well.
    fn wait(&mut self) -> Result<bool, String> {
        // Its id may be another process's once it's waited for, so none cancels it from here on.
        let mut process = self.running.0.lock().map_err(|err| err.to_string())?;
        let status = self.child.wait();
        *process = None;
        Ok(status.map_err(|err| err.to_string())?.success())
    }

    /// Waits for what it prints, or the last line of why it failed.
    pub fn answer(mut self) -> Result<String, String> {
        // Both at once, as a full pipe would hold it up.
        let mut errors = self.child.stderr.take();
        let errors = thread::spawn(move || {
            let mut said = Vec::new();
            if let Some(errors) = &mut errors {
                let _ = errors.read_to_end(&mut said);
            }
            said
        });
        let mut out = Vec::new();
        let read = (self.child.stdout.take()).map(|mut stdout| stdout.read_to_end(&mut out));
        let errors = errors.join().unwrap_or_default();
        let well = self.wait()?;
        if let Some(Err(err)) = read {
            return Err(err.to_string());
        }
        if well {
            return Ok(String::from_utf8_lossy(&out).into_owned());
        }
        Err(why(&errors))
    }
}

/// What `said` says, line by line without their ends, each with whether it was too long: one over
/// [`LINE`] bytes is skipped, as a program that never ends its line can't fill the memory.
fn lines(said: impl Read) -> impl Iterator<Item = (String, bool)> {
    let mut said = BufReader::new(said);
    std::iter::from_fn(move || {
        let mut line = Vec::new();
        let read = (&mut said)
            .take(LINE + 1)
            .read_until(b'\n', &mut line)
            .ok()?;
        if read == 0 {
            return None;
        }
        // Its end not reached in all that was read: it's longer.
        if line.len() as u64 > LINE && line.last() != Some(&b'\n') {
            // The rest of it, unread, in pieces.
            while line.last() != Some(&b'\n') {
                line.clear();
                match (&mut said).take(LINE).read_until(b'\n', &mut line) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {}
                }
            }
            return Some((format!("a line over {} MB, skipped", LINE >> 20), true));
        }
        while line.last().is_some_and(|end| matches!(end, b'\n' | b'\r')) {
            line.pop();
        }
        Some((String::from_utf8_lossy(&line).into_owned(), false))
    })
}

/// The last line a quantika-cli that failed said.
fn why(errors: &[u8]) -> String {
    let said = String::from_utf8_lossy(errors);
    let why = said
        .lines()
        .last()
        .unwrap_or("it failed, without saying why");
    why.strip_prefix("quantika-cli: ").unwrap_or(why).to_owned()
}

// ponytail: never freed, a few words per strategy each time a form lists them. Give Info Strings
// if something lists them all the time.
fn leak(text: String) -> &'static str {
    text.leak()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(name: &str, files: &[&str]) -> PathBuf {
        let root = std::env::temp_dir().join(format!("quantika-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join(FOLDER).join("shared")).unwrap();
        for file in files {
            fs::write(root.join(FOLDER).join(file), "").unwrap();
        }
        root
    }

    fn words(text: &str) -> Vec<String> {
        text.split_whitespace().map(str::to_owned).collect()
    }

    #[test]
    fn a_line_too_long_is_skipped_and_the_next_one_still_read() {
        let long = "x".repeat(LINE as usize + 10);
        let said = format!("first\r\n{long}\nnext\n\nlast");
        let read: Vec<(String, bool)> = lines(said.as_bytes()).collect();
        let skipped = (format!("a line over {} MB, skipped", LINE >> 20), true);
        let line = |text: &str| (text.to_owned(), false);
        assert_eq!(
            read,
            [line("first"), skipped, line("next"), line(""), line("last")]
        );
        // Exactly as long as allowed, it's read, with its end or without.
        let most = "y".repeat(LINE as usize);
        for said in [format!("{most}\n"), most.clone()] {
            assert_eq!(lines(said.as_bytes()).next(), Some((most.clone(), false)));
        }
    }

    #[test]
    fn canceling_ends_what_the_command_started_too() {
        let dir = std::env::temp_dir();
        // Its child holds the pipe open, as a compiler does.
        let words = match cfg!(windows) {
            true => ["cmd", "/C", "echo started & ping -n 60 127.0.0.1"],
            false => ["/bin/sh", "-c", "sleep 60 & echo started; wait"],
        };
        let asked = start(Path::new(words[0]), &dir, &words[1..]).unwrap();
        let running = asked.running();
        let waits = thread::spawn(move || asked.answer());
        thread::sleep(std::time::Duration::from_millis(100));
        assert!(!waits.is_finished());
        let at = std::time::Instant::now();
        running.cancel();
        assert!(waits.join().unwrap().is_err());
        assert!(at.elapsed().as_secs() < 30, "the sleep ended with it");
        running.cancel(); // Nothing left to end.

        #[cfg(unix)]
        {
            let shell = Path::new("/bin/sh");
            assert_eq!(ask(shell, &dir, &["-c", "echo yes"]), Ok("yes\n".into()));
            let failed = "echo noise >&2; echo 'quantika-cli: no bars' >&2; exit 1";
            assert_eq!(ask(shell, &dir, &["-c", failed]), Err("no bars".into()));
            // Line by line, as it comes, on both.
            let heard = Mutex::new(Vec::new());
            let says = "echo one; echo oops >&2; sleep 0.1; echo two; exit 3";
            let ended = (start(shell, &dir, &["-c", says]).unwrap())
                .follow(|line, error| heard.lock().unwrap().push((line.to_owned(), error)));
            assert_eq!(ended, Err("oops".into()));
            let mut heard = heard.into_inner().unwrap();
            heard.sort();
            let said = |line: &str, error| (line.to_owned(), error);
            assert_eq!(
                heard,
                [said("one", false), said("oops", true), said("two", false)]
            );
            // More than a pipe holds, on both.
            let much = "yes | head -c 300000 >&2; yes | head -c 300000";
            assert_eq!(ask(shell, &dir, &["-c", much]).unwrap().len(), 300_000);
        }
    }

    #[test]
    fn a_project_is_built_only_for_its_own_strategies() {
        let root = project("needed", &["zscore.rs", "notes.md", ".draft.rs", "loop.rs"]);
        assert_eq!(names(&root), ["loop", "zscore"]);
        let needs = |command, args| needed(&root, command, &words(args)).unwrap().is_some();
        assert!(needs("backtest", "zscore --symbols SPY"));
        assert!(needs("strategies", ""));
        assert!(!needs("backtest", "sma_cross --symbols SPY"));
        assert!(!needs("live", "nope --symbols SPY"));
        let empty = project("empty", &[]);
        assert!(needed(&empty, "strategies", &[]).unwrap().is_none());
        assert_eq!(unbuilt(&empty), commands::infos());
        let listed = unbuilt(&root);
        assert_eq!(listed.last().map(|info| info.name), Some("zscore"));
    }

    #[test]
    fn the_source_fetched_takes_the_old_one_s_place_only_if_it_s_this_version_s() {
        let dir = std::env::temp_dir().join(format!("quantika-source-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let (new, source) = (dir.join("new"), dir.join("source"));
        fs::create_dir_all(source.join("old")).unwrap();
        let archive = |version: &str| {
            let _ = fs::remove_dir_all(&new);
            let inside = new.join("quantika");
            fs::create_dir_all(inside.join("crates")).unwrap();
            let manifest = format!("[workspace.package]\nversion = \"{version}\"\n");
            fs::write(inside.join("Cargo.toml"), manifest).unwrap();
            runs(&new, "tar", &["-czf", ARCHIVE, "quantika"]).unwrap();
            fs::remove_dir_all(inside).unwrap();
        };

        archive("0.0.1");
        let why = unpack(&new, &source).unwrap_err();
        assert!(why.starts_with("what came isn't"), "{why}");
        assert!(source.join("old").is_dir() && !is_this_version(&source));

        archive(VERSION);
        assert_eq!(unpack(&new, &source), Ok(()));
        assert!(is_this_version(&source) && source.join("crates").is_dir());
        assert!(!source.join("old").exists() && !source.join(ARCHIVE).exists());
        assert!(!new.exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_name_quantika_has_or_rust_cant_take_is_refused() {
        for (file, said) in [
            ("sma_cross.rs", "Quantika has a sma_cross of its own"),
            ("low-pass.rs", "lowercase letters, digits and _"),
            ("2fast.rs", "lowercase letters, digits and _"),
        ] {
            let root = project("refused", &[file]);
            let name = file.trim_end_matches(".rs");
            let err = needed(&root, "backtest", &words(name)).err().unwrap();
            assert!(err.contains(said), "{file}: {err}");
        }
    }

    #[test]
    fn the_program_names_each_strategys_file() {
        let root = PathBuf::from("/tmp/a \"quoted\" project");
        let names = vec!["loop".into(), "zscore".into()];
        let program = Project { root, names }.program().unwrap();
        let program = program.replace(r"\\", "/"); // Windows' own between folders, escaped.
        assert!(program.contains(
            "#[path = \"/tmp/a \\\"quoted\\\" project/strategies/zscore.rs\"]\nmod r#zscore;"
        ));
        assert!(program.contains("(\"loop\", r#loop::ENTRY),"));
        let manifest = manifest("project-1", Path::new("/q \"x\"")).unwrap();
        let manifest = manifest.replace(r"\\", "/");
        assert!(manifest.contains("quantika-run = { path = \"/q \\\"x\\\"/crates/run\" }"));
    }
}
