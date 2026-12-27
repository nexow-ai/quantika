//! The user's projects, as the Projects pane lists them, and what it does to them: copy,
//! rename and archive.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use quantika_data::{PROJECT_HOME, catalog};
use quantika_run::project;
use serde_json::{Value, json};

use crate::{claude, session, welcome};

/// The setting with the projects archived: kept as they are, but out of the welcome's list.
const ARCHIVED: &str = "archived";

#[derive(Clone, Debug, PartialEq)]
pub struct Project {
    pub root: PathBuf,
    /// As the welcome has it, "recent", "project" or "example", or "archived".
    pub tag: &'static str,
    /// When its session was last saved, in unix seconds.
    pub worked: Option<i64>,
    pub runs: Option<i64>,
    pub strategies: usize,
    pub screens: usize,
    /// Whether another Quantika running has it open.
    pub open: bool,
}

/// The projects archived, as `config` keeps them.
pub fn archived(config: &Path) -> Vec<PathBuf> {
    let settings = session::load_config(config);
    let roots = settings[ARCHIVED].as_array().into_iter().flatten();
    roots.filter_map(Value::as_str).map(PathBuf::from).collect()
}

/// Archives the project in `root`, or with `on` false, brings it back.
pub fn archive(config: &Path, root: &Path, on: bool) -> Result<(), String> {
    let mut roots = archived(config);
    roots.retain(|had| had != root);
    if on {
        roots.push(root.to_owned());
    }
    let mut settings = session::load_config(config);
    settings[ARCHIVED] = roots
        .iter()
        .map(|root| json!(root.to_string_lossy()))
        .collect();
    session::save_config(config, &settings)
}

/// Every project: the one open `here`, those the welcome lists but the repositories found, then
/// those archived. `open` are those other Quantikas have open.
pub fn list(config: &Path, here: &Path, open: &[PathBuf]) -> Vec<Project> {
    let settings = session::load_config(config);
    let folder = settings["projects"].as_str().map(PathBuf::from);
    let mut found = welcome::find_projects(&welcome::home(), config, folder.as_deref(), false);
    if !session::nowhere(here) && !found.iter().any(|(root, _)| root == here) {
        found.insert(0, (here.to_owned(), "project"));
    }
    found.extend(archived(config).into_iter().map(|root| (root, "archived")));
    found.retain(|(root, _)| root.is_dir());
    let project = |(root, tag): (PathBuf, &'static str)| {
        let file = session::file(config, &root);
        let saved: Value = (fs::read(&file).ok())
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        let modified = fs::metadata(&file).and_then(|file| file.modified()).ok();
        let since = modified.and_then(|at| at.duration_since(UNIX_EPOCH).ok());
        // The one shown, and those that go on unseen, with Home, which isn't saved there.
        let home =
            saved[crate::app::HOME_KEY] == true && saved["dashboard"] != crate::examples::HOME;
        let screens = match saved["dashboards"].as_array() {
            Some(others) => others.len() + 1 + usize::from(home),
            None => usize::from(saved["layout"].is_object()),
        };
        Project {
            worked: since.map(|since| since.as_secs() as i64),
            runs: catalog::runs_in(&root.join(PROJECT_HOME)),
            strategies: project::names(&root).len(),
            screens,
            open: open.contains(&root),
            tag,
            root,
        }
    };
    found.into_iter().map(project).collect()
}

/// Where the project in `root` goes as `name`: beside it, in a folder that isn't there yet.
pub fn beside(root: &Path, name: &str) -> Result<PathBuf, String> {
    let name = name.trim();
    if name.is_empty() || name.contains('/') || name.starts_with('.') {
        return Err(format!(
            "{name:?} isn't a folder's name: no /, and no dot first"
        ));
    }
    let to = root.with_file_name(name);
    match to.symlink_metadata() {
        Ok(_) => Err(format!(
            "{} is there already",
            welcome::tilde(&to, &welcome::home())
        )),
        Err(_) => Ok(to),
    }
}

/// A name for a copy of `root` that isn't taken: "tides copy", else "tides copy 2", …
pub fn copy_name(root: &Path) -> String {
    let name = root.file_name().unwrap_or_default().to_string_lossy();
    (1..)
        .map(|n| match n {
            1 => format!("{name} copy"),
            n => format!("{name} copy {n}"),
        })
        .find(|copy| beside(root, copy).is_ok())
        .unwrap_or_default()
}

/// Copies the project in `root` beside it, to `to`. Its data, with its runs and bars, comes
/// along, but not its alerts, nor the programs its panes ran, nor its browser's sign-ins.
pub fn copy(config: &Path, root: &Path, to: &Path) -> Result<(), String> {
    let fail = |err: &dyn std::fmt::Display| format!("{}: {err}", root.display());
    // Made hidden beside it, then renamed: a copy cut short is never listed.
    let making = root.with_file_name(format!(".copying-{}", std::process::id()));
    let made = (|| -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        fs::create_dir(&making)?;
        for entry in fs::read_dir(root)? {
            let entry = entry?;
            let target = making.join(entry.file_name());
            match entry.file_name() == PROJECT_HOME {
                true => catalog::duplicate(&entry.path(), &target)?,
                false => catalog::copy_one(&entry, &target, false)?,
            }
        }
        beside(root, &to.file_name().unwrap_or_default().to_string_lossy())?;
        Ok(fs::rename(&making, to)?)
    })();
    if let Err(err) = made {
        let _ = fs::remove_dir_all(&making);
        return Err(fail(&err));
    }
    session::moved(config, root, to, true).map_err(|err| fail(&err))
}

/// Renames the project in `root` to `to`, beside it, with what's kept of it elsewhere: its
/// session, its browser's sign-ins, Claude Code's conversations in it, and whether it's
/// trusted or archived. Nothing may have it open.
pub fn rename(config: &Path, root: &Path, to: &Path) -> Result<(), String> {
    // Again: rename(2) would put it over an empty folder.
    beside(root, &to.file_name().unwrap_or_default().to_string_lossy())?;
    fs::rename(root, to).map_err(|err| format!("{}: {err}", root.display()))?;
    let folders = [
        config.with_file_name("browser"),
        claude::claude_dir().join("projects"),
    ];
    for folder in folders {
        let (from, into) = (
            folder.join(claude::folder_name(root)),
            folder.join(claude::folder_name(to)),
        );
        if from.is_dir() && into.symlink_metadata().is_err() {
            let _ = fs::rename(from, into);
        }
    }
    let mut settings = session::load_config(config);
    let (was, now) = (root.to_string_lossy(), to.to_string_lossy());
    for key in ["trusted", ARCHIVED] {
        for had in settings[key].as_array_mut().into_iter().flatten() {
            if had.as_str() == Some(&was) {
                *had = json!(now);
            }
        }
    }
    session::save_config(config, &settings)?;
    session::moved(config, root, to, false).map_err(|err| format!("{}: {err}", to.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_project_copied_renamed_and_archived_keeps_what_it_should() {
        let config = session::config_path();
        let folder = config.with_file_name("projects");
        let root = folder.join("tides");
        fs::create_dir_all(root.join(PROJECT_HOME)).unwrap();
        fs::create_dir_all(root.join("strategies")).unwrap();
        fs::write(root.join("strategies/carry.rs"), "// carry").unwrap();
        quantika_data::Catalog::open(&root.join(PROJECT_HOME)).unwrap();
        let layout = json!({"split": "down", "parts": [
            {"pane": "claude", "session": "abc"}, {"pane": "chart", "symbol": "SPY"}]});
        let saved = json!({"root": root, "layout": layout, "closed": [{"pane": "terminal"}],
            "dashboards": [{"name": "Crypto", "layout": {"pane": "agent", "program": "rm"}}]});
        session::save(&config, &root, &saved).unwrap();
        session::save_config(&config, &json!({"projects": folder, "trusted": [root]})).unwrap();
        let read = |root: &Path| -> Value {
            serde_json::from_slice(&fs::read(session::file(&config, root)).unwrap()).unwrap()
        };

        // A copy: beside it, by a name not taken, its session its own, with no program's.
        assert_eq!(copy_name(&root), "tides copy");
        let copied = beside(&root, &copy_name(&root)).unwrap();
        copy(&config, &root, &copied).unwrap();
        assert_eq!(copy_name(&root), "tides copy 2");
        assert!(copied.join("strategies/carry.rs").is_file());
        let copy = read(&copied);
        assert_eq!(copy["root"], json!(copied));
        assert_eq!(copy["layout"]["parts"][0], json!({"pane": "claude"}));
        assert_eq!(copy["layout"]["parts"][1], layout["parts"][1]);
        assert_eq!(copy["dashboards"][0]["layout"], json!({"pane": "agent"}));
        assert_eq!(copy["closed"], json!([]));
        assert_eq!(read(&root)["layout"], layout, "the one copied is as it was");
        assert!(!crate::app::trusts(&session::load_config(&config), &copied));
        let names = |list: Vec<Project>| -> Vec<String> {
            let name = |project: &Project| {
                project
                    .root
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned()
            };
            list.iter()
                .map(|project| format!("{} {}", name(project), project.tag))
                .collect()
        };
        let listed = list(&config, &welcome::home(), std::slice::from_ref(&copied));
        assert_eq!(names(listed.clone()), ["tides copy recent", "tides recent"]);
        let tides = &listed[1];
        assert_eq!(
            (tides.runs, tides.strategies, tides.screens, tides.open),
            (Some(0), 1, 2, false)
        );
        assert!(listed[0].open);

        // Renamed, with its session, and trusted still.
        assert!(
            beside(&root, "tides copy")
                .unwrap_err()
                .ends_with("is there already")
        );
        assert!(beside(&root, "../x").is_err() && beside(&root, ".x").is_err());
        let harbor = beside(&root, "harbor").unwrap();
        rename(&config, &root, &harbor).unwrap();
        assert!(!root.exists() && harbor.join("strategies/carry.rs").is_file());
        assert_eq!(read(&harbor)["root"], json!(harbor));
        assert_eq!(read(&harbor)["layout"], layout);
        assert!(crate::app::trusts(&session::load_config(&config), &harbor));
        assert_eq!(
            names(list(&config, &welcome::home(), &[])),
            ["harbor recent", "tides copy recent"]
        );

        // Archived, it's out of the welcome's list, and the Projects pane's last.
        archive(&config, &harbor, true).unwrap();
        let mut welcome = welcome::find_projects(&welcome::home(), &config, Some(&folder), false);
        welcome.retain(|(_, tag)| *tag != "removed"); // The examples, to make again.
        assert_eq!(welcome, [(copied.clone(), "recent")]);
        assert_eq!(
            names(list(&config, &welcome::home(), &[])),
            ["tides copy recent", "harbor archived"]
        );
        archive(&config, &harbor, false).unwrap();
        assert_eq!(names(list(&config, &welcome::home(), &[])).len(), 2);
        fs::remove_dir_all(config.parent().unwrap()).unwrap();
    }
}
