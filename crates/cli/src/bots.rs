//! A project's bots: the live runs it keeps by name, `bots/NAME.json`, as
//! `{"spec": "sma_cross --symbols binance:BTCUSDT …"}`, the words after `quantika-cli live`.
//! `quantika-cli live NAME` runs one, and the Live pane picks and saves them.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

/// The folder in a project with its bots.
pub const FOLDER: &str = "bots";

fn named(name: &str) -> Result<(), String> {
    let allowed = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    match !name.is_empty() && name.chars().all(allowed) {
        true => Ok(()),
        false => Err(format!(
            "{name:?} isn't a bot's name: letters, digits, - and _"
        )),
    }
}

/// The bot `name`'s words, if the project in `root` has it.
pub fn spec(root: &Path, name: &str) -> Option<String> {
    named(name).ok()?;
    let text = fs::read_to_string(root.join(FOLDER).join(format!("{name}.json"))).ok()?;
    let json: Value = serde_json::from_str(&text).ok()?;
    json["spec"].as_str().map(str::to_owned)
}

/// The project's bots, by name, with their words.
pub fn list(root: &Path) -> Vec<(String, String)> {
    let mut bots: Vec<(String, String)> = (fs::read_dir(root.join(FOLDER)).into_iter().flatten())
        .flatten()
        .filter_map(|entry| {
            let name = entry
                .file_name()
                .to_str()?
                .strip_suffix(".json")?
                .to_owned();
            let spec = spec(root, &name)?;
            Some((name, spec))
        })
        .collect();
    bots.sort();
    bots
}

/// Keeps `spec` as the project's bot `name`, in place of any by that name.
pub fn save(root: &Path, name: &str, spec: &str) -> Result<(), String> {
    named(name)?;
    let folder = root.join(FOLDER);
    let file = folder.join(format!("{name}.json"));
    let wrong = |err: std::io::Error| format!("{}: {err}", file.display());
    fs::create_dir_all(&folder).map_err(wrong)?;
    let text = serde_json::to_string_pretty(&json!({ "spec": spec.trim() }));
    fs::write(&file, text.map_err(|err| err.to_string())? + "\n").map_err(wrong)
}

/// The words after `live`, a bot of the project in `root` in place of its name when the first
/// is one: `live NAME --mainnet` is the bot's words with `--mainnet` after them.
pub fn expand(root: Option<&Path>, args: &[String]) -> Vec<String> {
    let bot = root
        .zip(args.first())
        .and_then(|(root, name)| spec(root, name));
    match bot {
        Some(spec) => (spec.split_whitespace().map(str::to_owned))
            .chain(args[1..].iter().cloned())
            .collect(),
        None => args.to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bots_are_kept_by_name_and_run_by_it() {
        let root = std::env::temp_dir().join(format!("quantika-bots-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let spec = "sma_cross --symbols binance:BTCUSDT --budget 100 --max-drawdown 10";
        save(&root, "btc-trend", &format!(" {spec}\n")).unwrap();
        save(&root, "eth", "sma_cross --symbols binance:ETHUSDT").unwrap();
        fs::write(root.join("bots/broken.json"), "{").unwrap();
        let listed = list(&root);
        let names: Vec<&str> = listed.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["btc-trend", "eth"], "the broken one left out");
        assert_eq!(listed[0].1, spec);
        assert!(
            save(&root, "../x", spec)
                .unwrap_err()
                .contains("isn't a bot's name")
        );

        let words =
            |text: &str| -> Vec<String> { text.split_whitespace().map(str::to_owned).collect() };
        let expanded = expand(Some(&root), &words("btc-trend --mainnet"));
        assert_eq!(expanded, words(&format!("{spec} --mainnet")));
        // A strategy's name, or no project, leaves the words as they are.
        for (dir, args) in [
            (Some(root.as_path()), "sma_cross --symbols SPY"),
            (None, "btc-trend"),
        ] {
            assert_eq!(expand(dir, &words(args)), words(args));
        }
        fs::remove_dir_all(&root).unwrap();
    }
}
