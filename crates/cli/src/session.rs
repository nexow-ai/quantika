//! Where a project's layout is saved as it changes, to reopen next time, and how one saved by
//! the three panes before 0.21 reads now. Also where the settings live, and writing both safely.
//! From kalipso's session.rs, with `write_atomic` from kalipso's editor.rs.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde_json::{Value, json};

/// `$XDG_CONFIG_HOME/quantika/config.json`, else `~/.config/quantika/config.json`. Tests get one
/// of their own each, never the user's.
pub fn config_path() -> PathBuf {
    if cfg!(test) {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = format!("quantika-config-{}-{n}", std::process::id());
        return std::env::temp_dir().join(dir).join("config.json");
    }
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("quantika/config.json")
}

/// The settings saved at `path`, or none.
pub fn load_config(path: &Path) -> Value {
    (fs::read(path).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .filter(Value::is_object)
        .unwrap_or_else(|| json!({}))
}

pub fn save_config(path: &Path, config: &Value) -> Result<(), String> {
    let text = serde_json::to_string_pretty(config).map_err(|err| err.to_string())?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    }
    write_atomic(path, text.as_bytes()).map_err(|err| err.to_string())
}

/// Where `root`'s session is saved: in its own data, or for a project without, as with
/// `QUANTIKA_HOME`, in a folder next to the settings file, `config`.
pub fn file(config: &Path, root: &Path) -> PathBuf {
    let own = root.join(quantika_data::PROJECT_HOME);
    match own.is_dir() {
        true => own.join("layout.json"),
        false => kept(config, root),
    }
}

/// Where sessions were kept before projects had data of their own.
fn kept(config: &Path, root: &Path) -> PathBuf {
    let name = format!("{}.json", crate::claude::folder_name(root));
    config.with_file_name("sessions").join(name)
}

/// Moves `root`'s session from next to the settings into its own data, now that it has some,
/// leaving a note of where it is behind, for the list of projects worked in.
pub fn move_in(config: &Path, root: &Path) {
    let (from, to) = (kept(config, root), file(config, root));
    // Copied: the two may be on different disks.
    if from != to && from.is_file() && !to.exists() && fs::copy(&from, &to).is_ok() {
        let _ = note(config, root);
    }
}

/// Saves `root`'s session where [`file()`] says. When that's in the project, a note of where it
/// is, next to the settings, keeps it in the list of projects worked in, by when.
pub fn save(config: &Path, root: &Path, session: &Value) -> io::Result<()> {
    let path = file(config, root);
    if path != kept(config, root) {
        note(config, root)?;
    }
    write(&path, session)
}

/// Has the session of the project that was in `from` be that of `to`, where it is now, or with
/// `copy`, of a copy of it there: one that brings none of the programs its panes ran. It's
/// first in the list of projects worked in.
pub fn moved(config: &Path, from: &Path, to: &Path, copy: bool) -> io::Result<()> {
    let own = to.join(quantika_data::PROJECT_HOME).join("layout.json");
    let (kept_from, kept_to) = (kept(config, from), kept(config, to));
    for (read, write_to) in [(&own, &own), (&kept_from, &kept_to)] {
        let saved = fs::read(read)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok());
        let Some(mut saved): Option<Value> = saved else {
            continue;
        };
        saved["root"] = json!(to.to_string_lossy());
        if copy && saved["layout"].is_object() {
            saved["layout"] = crate::app::bare(&saved["layout"]);
            for dashboard in saved["dashboards"].as_array_mut().into_iter().flatten() {
                dashboard["layout"] = crate::app::bare(&dashboard["layout"]);
            }
            saved["closed"] = json!([]);
            saved["closed_dashboards"] = json!([]);
        }
        write(write_to, &saved)?;
    }
    match copy {
        true => Ok(()),
        false => fs::remove_file(kept_from).or_else(|err| match err.kind() {
            io::ErrorKind::NotFound => Ok(()),
            _ => Err(err),
        }),
    }
}

/// Where `root` is, where its session was kept.
fn note(config: &Path, root: &Path) -> io::Result<()> {
    write(
        &kept(config, root),
        &json!({"root": root.to_string_lossy()}),
    )
}

fn write(path: &Path, value: &Value) -> io::Result<()> {
    (path.parent().map_or(Ok(()), fs::create_dir_all))
        .and_then(|()| write_atomic(path, value.to_string().as_bytes()))
}

/// Whether `dir` is the home folder or `/`: where the app's icon starts, and no project.
pub fn nowhere(dir: &Path) -> bool {
    let home = std::env::var_os("HOME").and_then(|home| Path::new(&home).canonicalize().ok());
    dir.parent().is_none() || Some(dir) == home.as_deref()
}

/// The projects with a saved session, last worked in first: the saved roots that are still
/// folders, but not `nowhere`. A session is saved whenever its tabs change.
pub fn recent(config: &Path) -> Vec<PathBuf> {
    let dir = config.with_file_name("sessions");
    let mut found: Vec<(SystemTime, PathBuf)> = (fs::read_dir(dir).into_iter().flatten())
        .flatten()
        .filter_map(|entry| {
            let modified = entry.metadata().ok()?.modified().ok()?;
            let saved: Value = serde_json::from_slice(&fs::read(entry.path()).ok()?).ok()?;
            let root = PathBuf::from(saved["root"].as_str()?);
            (root.is_dir() && !nowhere(&root)).then_some((modified, root))
        })
        .collect();
    found.sort_by_key(|(modified, _)| std::cmp::Reverse(*modified));
    found.into_iter().map(|(_, root)| root).collect()
}

/// Where the Quantika window keeps its tabs, next to the settings file, `config`. Its
/// `desktop/src/main.rs` writes it as they change and reopens them from it. A list of windows,
/// each `{"active": index, "tabs": [{"pane": id, "title": "app", "root": folder, "agents":
/// "0 1 0 0"}]}`: the title its tab shows, and for one that isn't on the welcome, its project's
/// folder and what its agents are doing.
pub fn window_file(config: &Path) -> PathBuf {
    config.with_file_name("window.json")
}

/// The Quantika window's record: its windows, each with its tabs. Empty without one.
fn windows(config: &Path) -> Vec<Value> {
    let saved: Option<Value> =
        (fs::read(window_file(config)).ok()).and_then(|bytes| serde_json::from_slice(&bytes).ok());
    match saved {
        Some(Value::Array(windows)) => windows,
        _ => Vec::new(),
    }
}

fn tabs_of(window: &Value) -> &[Value] {
    window["tabs"].as_array().map_or(&[][..], Vec::as_slice)
}

/// How many of the Quantika window's tabs, in all its windows, aren't the one whose pane is
/// `pane`, as it saved them. None without a record.
pub fn other_tabs(config: &Path, pane: u64) -> usize {
    (windows(config).iter())
        .flat_map(tabs_of)
        .filter(|tab| tab["pane"].as_u64() != Some(pane))
        .count()
}

/// A tab of the Quantika window, as its record has it.
#[derive(Clone, Debug, PartialEq)]
pub struct WindowTab {
    pub pane: u64,
    /// As its tab shows it: the name given to it, or else its project's.
    pub title: String,
    /// Its project's folder. None on the welcome.
    pub root: Option<PathBuf>,
    /// Whether it's the one its window shows.
    pub front: bool,
    /// What a project's agents are doing: how many wait on an answer, work, are done and failed.
    pub agents: [usize; 4],
}

/// The tabs of the Quantika window that holds the tab whose pane is `pane`, in order, from its
/// record. Empty without one.
pub fn window_tabs(config: &Path, pane: u64) -> Vec<WindowTab> {
    let windows = windows(config);
    let holds = |tabs: &[Value]| tabs.iter().any(|tab| tab["pane"].as_u64() == Some(pane));
    let Some(window) = windows.iter().find(|window| holds(tabs_of(window))) else {
        return Vec::new();
    };
    let active = window["active"].as_u64();
    (tabs_of(window).iter().enumerate())
        .filter_map(|(at, tab)| {
            let pane = tab["pane"].as_u64()?;
            let root = tab["root"].as_str().map(PathBuf::from);
            let folder = (root.as_deref())
                .and_then(Path::file_name)
                .map(|name| name.to_string_lossy().into_owned());
            let title = (tab["title"].as_str().map(str::to_owned))
                .filter(|title| !title.is_empty())
                .or(folder)
                .unwrap_or_else(|| "Quantika".to_owned());
            let mut agents = [0; 4];
            let counts = tab["agents"].as_str().unwrap_or_default().split(' ');
            for (count, text) in agents.iter_mut().zip(counts) {
                *count = text.parse().unwrap_or(0);
            }
            Some(WindowTab {
                pane,
                title,
                root,
                front: active == Some(at as u64),
                agents,
            })
        })
        .collect()
}

/// A session as the layout reads it. One from before panes could be split had three of them,
/// two with tabs: `config`'s widths, the watchlist, and the tabs that showed stay on screen, and
/// the other tabs are as if just closed, for Alt+Shift+T to bring back in order.
pub fn upgraded(saved: Value, config: &Value) -> Value {
    if !saved["layout"].is_null() {
        return saved;
    }
    let list = |key: &str| saved[key].as_array().map_or(&[][..], Vec::as_slice);
    let program = |tab: &Value| {
        let kind = tab["kind"].as_str()?;
        let mut pane = match kind {
            "terminal" => json!({"pane": "terminal"}),
            "claude" => json!({"pane": "claude", "session": tab["session"]}),
            agent => json!({"pane": "agent", "program": agent}),
        };
        if tab["name"].is_string() {
            pane["name"] = tab["name"].clone();
        }
        Some(pane)
    };
    let shown = |tab: &Value| match tab {
        _ if tab["chart"].is_string() => {
            let mut pane = tab.clone();
            pane["symbol"] = tab["chart"].clone();
            pane["pane"] = json!("chart");
            Some(pane)
        }
        _ if tab["run"].is_i64() => Some(json!({"pane": "backtest", "run": tab["run"]})),
        _ if tab["runs"] == true => Some(json!({"pane": "runs"})),
        _ if tab["live"] == true => Some(json!({"pane": "live"})),
        _ if tab["oanda"].is_string() => Some(json!({"pane": "account", "env": tab["oanda"]})),
        _ => None,
    };
    // The tab that showed, then the others.
    let split = |mut panes: Vec<Value>, active: &str| {
        let at = saved[active].as_u64().unwrap_or(0) as usize;
        let on = (!panes.is_empty()).then(|| panes.remove(at.min(panes.len() - 1)));
        (on, panes)
    };
    let (program, programs) = split(list("tabs").iter().filter_map(program).collect(), "tab");
    let (chart, charts) = split(
        list("monitor").iter().filter_map(shown).collect(),
        "monitor_tab",
    );
    let share = |pane: &str, default: f64| {
        (config["panes"][pane].as_f64())
            .filter(|share| (0.05..0.9).contains(share))
            .unwrap_or(default)
    };
    let (left, right) = (share("explorer", 0.2), share("monitor", 0.4));
    let across = |share: f64, first: Value, second: Value| json!({"split": "across", "share": share, "parts": [first, second]});
    let middle = ((1.0 - left - right) / (1.0 - left)).clamp(0.1, 0.9);
    let rest = match (program, chart) {
        (Some(program), Some(chart)) => Some(across(middle, program, chart)),
        (one, other) => one.or(other),
    };
    let watchlist = json!({"pane": "watchlist"});
    json!({
        "root": saved["root"],
        "layout": match rest {
            Some(rest) => across(left, watchlist, rest),
            None => watchlist,
        },
        "focus": 0,
        // The last closed comes back first.
        "closed": charts.into_iter().rev().chain(programs.into_iter().rev()).collect::<Vec<_>>(),
    })
}

/// Creates the temp file for a save. It holds what the real file holds, so it must never be
/// readable by anyone the real file isn't, not even for the moment before it's renamed.
fn open_temp(tmp: &Path, existing: Option<&fs::Metadata>) -> io::Result<fs::File> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    if let Some(meta) = existing {
        options.mode(meta.permissions().mode() & 0o7777);
    }
    options.open(tmp)
}

/// Writes through a temp file and rename, so a crash can't leave a half-written file.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let target = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let name = target
        .file_name()
        .ok_or_else(|| io::Error::other("not a file path"))?;
    let dir = target
        .parent()
        .ok_or_else(|| io::Error::other("no parent directory"))?;
    let tmp = dir.join(format!(
        ".{}.quantika-{}.tmp",
        name.to_string_lossy(),
        std::process::id()
    ));
    let _ = fs::remove_file(&tmp);
    let existing = fs::metadata(&target).ok();
    let result = (|| {
        let mut file = open_temp(&tmp, existing.as_ref())?;
        file.write_all(bytes)?;
        // The umask may have narrowed what open_temp asked for.
        if let Some(meta) = &existing {
            file.set_permissions(meta.permissions())?;
        }
        file.sync_all()?;
        fs::rename(&tmp, &target)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

#[cfg(test)]
#[path = "../tests/unit/session.rs"]
mod tests;
