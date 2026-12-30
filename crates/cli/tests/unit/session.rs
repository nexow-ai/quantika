//! Unit tests for `src/session.rs`. Compiled as its `tests` module through the `#[path]` there, so
//! they reach private items.

use std::time::{Duration, SystemTime};

use super::*;

#[test]
fn recent_lists_existing_projects_last_worked_in_first() {
    let dir = std::env::temp_dir().join(format!("quantika-session-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let sessions = dir.join("sessions");
    fs::create_dir_all(&sessions).unwrap();
    for name in ["old", "new"] {
        fs::create_dir_all(dir.join(name)).unwrap();
    }
    let dir = quantika_data::os::real(&dir).unwrap();
    let home = std::env::home_dir().unwrap();
    let now = SystemTime::now();
    // Saved most recently first, so only the times can put them in order.
    for (name, root, ago) in [
        ("home", home.to_str().unwrap(), 0),
        ("top", "/", 0),
        ("gone", dir.join("gone").to_str().unwrap(), 0),
        ("new", dir.join("new").to_str().unwrap(), 10),
        ("old", dir.join("old").to_str().unwrap(), 20),
    ] {
        let path = sessions.join(format!("{name}.json"));
        fs::write(&path, json!({"root": root}).to_string()).unwrap();
        let file = fs::File::options().append(true).open(&path).unwrap();
        file.set_modified(now - Duration::from_secs(ago)).unwrap();
    }
    fs::write(sessions.join("broken.json"), "{").unwrap();

    let config = dir.join("config.json");
    assert_eq!(recent(&config), [dir.join("new"), dir.join("old")]);
    assert!(nowhere(Path::new("/")));
    assert!(nowhere(&quantika_data::os::real(&home).unwrap()));
    assert!(!nowhere(&dir));
    let _ = fs::remove_dir_all(&dir);
}

/// A settings file in a folder of its own, for the window's record next to it.
fn config_in(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("quantika-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir.join("config.json")
}

#[test]
fn other_tabs_are_the_window_record_but_this_pane() {
    let config = config_in("session-window");
    assert_eq!(other_tabs(&config, 1), 0, "no record yet");
    fs::write(window_file(&config), "[").unwrap();
    assert_eq!(other_tabs(&config, 1), 0, "a broken one");

    // As the window writes it: two windows, one with two projects, and one on the welcome.
    let record = json!([
        {"active": 1, "tabs": [
            {"pane": 1, "root": "/code/app"},
            {"pane": 2, "root": "/code/site"},
        ]},
        {"active": 0, "tabs": [{"pane": 5, "title": "Quantika"}]},
    ]);
    fs::write(window_file(&config), record.to_string()).unwrap();
    assert_eq!(other_tabs(&config, 1), 2);
    assert_eq!(other_tabs(&config, 9), 3, "a pane it hasn't recorded yet");
}

#[test]
fn window_tabs_are_those_of_the_window_with_this_pane_each_with_its_title() {
    let config = config_in("session-window-tabs");
    assert!(window_tabs(&config, 1).is_empty(), "no record yet");
    // Titles as its tab shows them, or else from the folder: an older record has none.
    let record = json!([
        {"active": 0, "tabs": [{"pane": 9, "root": "/elsewhere", "title": "zsh"}]},
        {"active": 1, "tabs": [
            {"pane": 1, "root": "/code/app", "agents": "2 1 0 0"},
            {"pane": 2, "title": "Quantika"},
            {"pane": 3, "root": "/home/me", "title": "api"},
        ]},
    ]);
    fs::write(window_file(&config), record.to_string()).unwrap();
    let tab = |pane, title: &str, root: Option<&str>, agents| WindowTab {
        pane,
        title: title.to_owned(),
        root: root.map(PathBuf::from),
        front: pane == 2,
        agents,
    };
    assert_eq!(
        window_tabs(&config, 3),
        [
            tab(1, "app", Some("/code/app"), [2, 1, 0, 0]),
            tab(2, "Quantika", None, [0; 4]),
            tab(3, "api", Some("/home/me"), [0; 4]),
        ]
    );
    assert!(window_tabs(&config, 4).is_empty(), "a pane in none of them");
}

/// A session as 0.20 saved it.
fn three_panes() -> Value {
    json!({
        "root": "/code/tides",
        "tabs": [
            {"kind": "claude", "session": "one"},
            {"kind": "terminal", "session": null, "name": "logs"},
            {"kind": "codex", "session": null},
        ],
        "tab": 1,
        "monitor": [
            {"chart": "SPY", "timeframe": "1h", "candles": false, "lowpass": 20},
            {"run": 4},
            {"runs": true},
            {"live": true},
            {"oanda": "live"},
        ],
        "monitor_tab": 0,
    })
}

#[test]
fn an_old_session_shows_what_it_did_and_keeps_the_rest_to_reopen() {
    let config = json!({"panes": {"explorer": 0.25, "monitor": 0.375}});
    let now = upgraded(three_panes(), &config);
    let layout = &now["layout"];
    assert_eq!(layout["share"], 0.25);
    assert_eq!(layout["parts"][0], json!({"pane": "watchlist"}));
    let rest = &layout["parts"][1];
    assert_eq!(rest["share"], 0.5, "the Monitor had half of what's left");
    assert_eq!(
        rest["parts"][0],
        json!({"pane": "terminal", "name": "logs"})
    );
    let chart = &rest["parts"][1];
    assert_eq!(
        (&chart["pane"], &chart["symbol"]),
        (&json!("chart"), &json!("SPY"))
    );
    assert_eq!(
        (&chart["timeframe"], &chart["lowpass"]),
        (&json!("1h"), &json!(20))
    );
    // Alt+Shift+T takes from the end: the programs first, in the order they were.
    assert_eq!(
        now["closed"],
        json!([
            {"pane": "account", "env": "live"},
            {"pane": "live"},
            {"pane": "runs"},
            {"pane": "backtest", "run": 4},
            {"pane": "agent", "program": "codex"},
            {"pane": "claude", "session": "one"},
        ])
    );
    assert_eq!(upgraded(now.clone(), &config), now, "only once");
}

#[test]
fn an_old_session_with_nothing_open_or_broken_is_the_watchlist() {
    let watchlist = json!({"pane": "watchlist"});
    let none =
        json!({"root": "/x", "tabs": [], "tab": 3, "monitor": [{"what": 1}], "monitor_tab": 9});
    for saved in [
        none,
        json!({"root": "/x"}),
        json!({"root": "/x", "tabs": 5}),
    ] {
        let now = upgraded(saved, &json!({"panes": {"explorer": 7}}));
        assert_eq!((&now["layout"], &now["closed"]), (&watchlist, &json!([])));
    }
    let mut one = three_panes();
    one["tabs"] = json!([]);
    let now = upgraded(one, &json!({}));
    assert_eq!(
        now["layout"]["parts"][1]["pane"], "chart",
        "no program to show"
    );
}

#[test]
fn a_session_moves_into_its_project_and_the_project_stays_among_the_recent() {
    let config = config_in("move-in");
    let root = config.with_file_name("tides");
    fs::create_dir_all(&root).unwrap();
    let old = file(&config, &root);
    assert_eq!(
        old.parent(),
        Some(config.with_file_name("sessions").as_path())
    );
    let session = json!({"root": root.to_string_lossy(), "layout": {"pane": "watchlist"}});
    save(&config, &root, &session).unwrap();

    // Once it has data of its own, its session goes there, and a note of it stays.
    fs::create_dir_all(root.join(quantika_data::PROJECT_HOME)).unwrap();
    let new = file(&config, &root);
    assert_eq!(new, root.join(".quantika/layout.json"));
    move_in(&config, &root);
    let read = |path: &Path| -> Value { serde_json::from_slice(&fs::read(path).unwrap()).unwrap() };
    assert_eq!(read(&new), session);
    assert_eq!(read(&old), json!({"root": root.to_string_lossy()}));
    assert_eq!(recent(&config), std::slice::from_ref(&root));
    // Saved from then on in the project, the note again too; moving in again changes nothing.
    let later = json!({"root": root.to_string_lossy(), "layout": {"pane": "runs"}});
    save(&config, &root, &later).unwrap();
    move_in(&config, &root);
    assert_eq!(
        (read(&new), read(&old)["layout"].clone()),
        (later, Value::Null)
    );
    assert_eq!(recent(&config), [root]);
    let _ = fs::remove_dir_all(config.parent().unwrap());
}
