//! Unit tests for `src/examples.rs`.

use super::*;

/// The panes in a layout, by kind, in reading order.
fn kinds(layout: &Value, found: &mut Vec<String>) {
    match layout["parts"].as_array() {
        Some(parts) => parts.iter().for_each(|part| kinds(part, found)),
        None => found.push(layout["pane"].as_str().unwrap_or_default().to_owned()),
    }
}

#[test]
fn every_example_is_made_once_with_its_panes_bots_and_prompts() {
    let dir = std::env::temp_dir().join(format!("quantika-examples-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let dir = quantika_data::os::real(&dir).unwrap();
    let (config, folder) = (dir.join("config.json"), dir.join("projects"));
    assert_eq!(upgrade(&config), None, "nothing without a projects folder");

    let first = create_all(&config, &folder).unwrap();
    assert_eq!(first, Some(folder.join("Examples/World Markets")));
    for example in &EXAMPLES {
        let root = path(&folder, example);
        assert_eq!(of(&root).map(|found| found.name), Some(example.name));
        // A session the app reopens: its root, and panes of kinds it has, five or more.
        let saved = fs::read(session::file(&config, &root)).unwrap();
        let saved: Value = serde_json::from_slice(&saved).unwrap();
        assert_eq!(saved["root"], root.to_string_lossy().as_ref());
        let mut found = Vec::new();
        kinds(&saved["layout"], &mut found);
        assert!(found.len() >= 5, "{}: {found:?}", example.name);
        for kind in &found {
            assert!(
                crate::panes::kind(kind).is_some(),
                "{}: {kind}",
                example.name
            );
        }
        assert_eq!(
            saved[crate::app::FIRST].as_str(),
            (!example.first.is_empty()).then_some(example.first)
        );
        let rules = fs::read_to_string(root.join("AGENTS.md")).unwrap();
        assert!(rules.contains("never commit, push or open a pull request"));
        for prompt in example.prompts {
            assert!(rules.contains(&format!("- {prompt}\n")), "{prompt}");
        }
        for (name, spec) in example.bots {
            assert_eq!(crate::bots::spec(&root, name).as_deref(), Some(*spec));
        }
        // Data of its own, kept out of git.
        let ignored = fs::read_to_string(root.join(PROJECT_HOME).join(".gitignore")).unwrap();
        assert_eq!(ignored, "*\n");
    }
    assert_eq!(
        session::recent(&config),
        Vec::<PathBuf>::new(),
        "none is recent until opened"
    );

    // Made once: one deleted stays deleted, until the welcome makes it again.
    let memes = path(&folder, &EXAMPLES[4]);
    fs::remove_dir_all(&memes).unwrap();
    assert_eq!(create_all(&config, &folder).unwrap(), None);
    assert_eq!(upgrade(&config), None);
    assert!(!memes.exists());
    create(&config, &folder, &EXAMPLES[4]).unwrap();
    assert!(memes.join("AGENTS.md").is_file());

    // An install that had a projects folder before gets them, and is told.
    let (config, folder) = (dir.join("old.json"), dir.join("old"));
    session::save_config(&config, &json!({"projects": folder})).unwrap();
    let said = upgrade(&config).unwrap();
    assert!(said.starts_with("Seven example projects are in"), "{said}");
    assert!(path(&folder, &EXAMPLES[6]).join(PROJECT_HOME).is_dir());
    let _ = fs::remove_dir_all(&dir);
}
