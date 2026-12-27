//! Unit tests for `src/keymap.rs`. Compiled as its `tests` module through the `#[path]` there, so
//! they reach private items.

use super::*;
use crate::panes::KINDS;

#[test]
fn every_button_runs_a_command_and_names_are_unique() {
    for (label, name) in FOOTER {
        assert!(named(name).is_some(), "{label}: {name}");
    }
    let mut names: Vec<&str> = COMMANDS.iter().map(|command| command.name).collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), COMMANDS.len());
    for kind in [
        Popover::Project,
        Popover::Keys,
        Popover::Runs,
        Popover::Theme,
    ] {
        assert!(popover_command(kind).is_some(), "{kind:?}");
    }
}

#[test]
fn every_kind_of_pane_opens_from_f1_and_every_place_is_one() {
    for kind in KINDS {
        let opens =
            |command: &Command| matches!(command.action, Action::Open(key) if key == kind.key);
        assert!(COMMANDS.iter().any(opens), "nothing opens {}", kind.key);
    }
    for command in COMMANDS {
        if let Place::Kind(key) = command.place {
            assert!(crate::panes::kind(key).is_some(), "{}: {key}", command.name);
        }
    }
}

#[test]
fn every_section_of_the_grid_has_a_command() {
    for (at, section) in crate::grid::SECTIONS.iter().enumerate() {
        let opens = |command: &&Command| matches!(command.action, Action::Section(n) if n == at);
        let command = COMMANDS.iter().find(opens).expect(section.name);
        let named = command.name.starts_with(&format!("{}: ", section.name));
        assert!(named, "{} isn't {}", command.name, section.name);
    }
}
