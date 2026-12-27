use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::sync::mpsc::sync_channel;
use std::time::Duration;

use quantika_data::Catalog;
use quantika_run::live::Run;

use super::*;

/// Stands in for a program: notes how it was called, one line in `said` beside it, and says what
/// `<its name>.says` holds, its version when asked for it.
const STAND_IN: &str = r#"#!/bin/sh
here=$(dirname "$0")
name=$(basename "$0")
[ "$1" = --version ] && exec cat "$here/$name.version"
{ printf '%s' "$name"; for arg; do printf ' [%s]' "$arg"; done; echo; } >> "$here/said"
cat "$here/$name.says" 2>/dev/null
read -r _ || :
"#;

/// Shared state of its own, with only the programs a test puts on its PATH. Its folder goes with
/// it.
struct Rig {
    shared: Shared,
    root: PathBuf,
    rx: Receiver<Event>,
}

impl Drop for Rig {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

impl Rig {
    fn new(name: &str) -> Rig {
        let root =
            std::env::temp_dir().join(format!("quantika-companion-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("bin")).unwrap();
        let catalog = Catalog::open(&root.join("data")).unwrap();
        let (tx, rx) = sync_channel(1024);
        let mut shared = Shared::new(root.clone(), catalog, tx);
        let path = format!("{}:/usr/bin:/bin", root.join("bin").display());
        shared.terms.env.push(("PATH".into(), path));
        Rig { shared, root, rx }
    }

    /// Puts a stand-in for `program` on the PATH, that says `version`.
    fn install(&self, program: &str, version: &str) {
        let path = self.root.join("bin").join(program);
        fs::write(&path, STAND_IN).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        self.write(&format!("{program}.version"), version);
    }

    fn write(&self, name: &str, text: &str) {
        fs::write(self.root.join("bin").join(name), text).unwrap();
    }

    fn said(&self) -> String {
        fs::read_to_string(self.root.join("bin/said")).unwrap_or_default()
    }

    /// Lets `pane` get on, and hands the programs' output to their terminals, as the app does,
    /// until it's `right`.
    fn until(&mut self, pane: &mut Companion, what: &str, right: impl Fn(&Companion) -> bool) {
        for _ in 0..1000 {
            while let Ok(event) = self.rx.try_recv() {
                match event {
                    Event::PtyOutput { id, bytes } => self.shared.terms.on_output(id, &bytes),
                    Event::PtyExit { id } => {
                        if let Some(number) = self.shared.terms.on_exit(id) {
                            self.shared.terms.close(number);
                        }
                    }
                    _ => {}
                }
            }
            pane.tend(&mut self.shared);
            if right(pane) {
                return;
            }
            thread::sleep(Duration::from_millis(10));
        }
        panic!("never {what}");
    }

    fn press(&mut self, pane: &mut Companion, code: KeyCode) -> Cmd {
        pane.on_key(KeyEvent::from(code), &mut self.shared)
    }
}

fn asks(pane: &Companion) -> bool {
    matches!(pane.now, Now::Asks(..))
}

fn runs(pane: &Companion) -> bool {
    matches!(pane.now, Now::Runs(_, Then::Open(_)))
}

fn rests(pane: &Companion) -> bool {
    matches!(pane.now, Now::Rests(_))
}

#[test]
fn only_the_program_itself_new_enough_fits() {
    for said in [
        "vpn-cli 3.0.0\n",
        "vpn-cli 3.1.2",
        "vpn-cli 10.0.0",
        "vpn 3.0.1-rc.2",
    ] {
        assert!(fits(&VPN, said), "{said}");
    }
    for said in [
        "",
        "vpn-cli",
        "vpn-cli 2.9.9",
        "VPN CLI Manager v3.0.0",
        "openvpn 3.0.0",
        "vpn-cli 3",
        "vpn-cli three",
    ] {
        assert!(!fits(&VPN, said), "{said}");
    }
}

#[test]
fn the_program_opens_in_the_pane_and_enter_opens_it_again_once_closed() {
    let mut rig = Rig::new("opens");
    rig.install("vpn", "vpn-cli 3.0.0");
    rig.write("vpn.says", "every VPN\n");
    let mut pane = Companion::new(&VPN);
    rig.until(&mut pane, "it runs", runs);
    let Now::Runs(number, _) = pane.now else {
        unreachable!()
    };
    // Its keys go to it: Enter ends this one.
    rig.press(&mut pane, KeyCode::Enter);
    rig.until(&mut pane, "it has closed", rests);
    assert!(rig.shared.terms.get(number).is_none());
    assert_eq!(rig.said(), "vpn\n", "with no words: its own screen");

    rig.press(&mut pane, KeyCode::Enter);
    rig.until(&mut pane, "it runs again", runs);
    pane.close(&mut rig.shared);
    assert!(rig.shared.terms.is_empty(), "its pane ends it");
}

#[test]
fn a_missing_or_older_program_shows_its_installer_which_runs_only_on_a_yes() {
    const STUB: Cli = Cli {
        // Beside the older one, which stays first on the PATH.
        install: "mkdir new && cp bin/vpn new/vpn && echo 'vpn-cli 3.0.0' > new/vpn.version",
        ..VPN
    };
    let mut rig = Rig::new("install");
    let mut pane = Companion::new(&STUB);
    rig.until(&mut pane, "it asks", asks);

    rig.install("vpn", "vpn-cli 2.0.0");
    let path = format!("{0}/bin:{0}/new:/usr/bin:/bin", rig.root.display());
    rig.shared.terms.env[0].1 = path;
    let mut pane = Companion::new(&STUB);
    rig.until(&mut pane, "it asks", asks);
    let Now::Asks(then, question) = &pane.now else {
        unreachable!()
    };
    assert_eq!(*then, Then::Install);
    assert!(question.contains(STUB.install), "{question}");

    rig.press(&mut pane, KeyCode::Char('n'));
    assert!(rests(&pane) && rig.shared.terms.is_empty(), "no is no");

    rig.press(&mut pane, KeyCode::Enter);
    rig.until(&mut pane, "it asks again", asks);
    rig.press(&mut pane, KeyCode::Char('y'));
    rig.until(&mut pane, "the new one runs", runs);
    let Now::Runs(_, then) = &pane.now else {
        unreachable!()
    };
    assert_eq!(*then, Then::Open(rig.root.join("new/vpn")));
}

#[test]
fn a_live_run_that_trades_is_said_first() {
    let mut rig = Rig::new("live");
    rig.install("vpn", "vpn-cli 3.0.0");
    rig.shared.live.run = Some(Run::new(rig.shared.live.spec.clone()));
    let mut pane = Companion::new(&VPN);
    rig.until(&mut pane, "it asks", asks);
    let Now::Asks(_, question) = &pane.now else {
        unreachable!()
    };
    assert!(question.starts_with("A live run is trading"), "{question}");
    rig.press(&mut pane, KeyCode::Esc);
    assert!(rests(&pane) && rig.said().is_empty());
    rig.press(&mut pane, KeyCode::Enter);
    rig.until(&mut pane, "it asks again", asks);
    rig.press(&mut pane, KeyCode::Enter);
    rig.until(&mut pane, "it runs", runs);
}

#[test]
fn an_agents_keys_clicks_and_yes_do_nothing() {
    let mut rig = Rig::new("agent");
    let mut pane = Companion::new(&VPN);
    rig.until(&mut pane, "it asks", asks);
    rig.shared.from_socket = true;
    for code in [KeyCode::Enter, KeyCode::Char('y'), KeyCode::Esc] {
        assert!(matches!(rig.press(&mut pane, code), Cmd::Say(_)));
    }
    assert!(asks(&pane) && rig.shared.terms.is_empty());
}

fn words(args: &[&str]) -> Vec<String> {
    args.iter().map(|&arg| arg.to_owned()).collect()
}

#[test]
fn agents_have_it_read_at_once_ask_for_a_vpn_and_nothing_else() {
    for reads in [
        &["status"][..],
        &["list", "Proton VPN", "--json"],
        &["stats", "--json"],
    ] {
        assert_eq!(VPN.waits(&words(reads)), Ok(false), "{reads:?}");
    }
    for asks in [
        &["connect"][..],
        &["connect", "--country", "CH"],
        &["disconnect"],
    ] {
        assert_eq!(VPN.waits(&words(asks)), Ok(true), "{asks:?}");
    }
    let long = "x".repeat(ASKED);
    for never in [
        &[][..],
        &["stats", "--forget"], // Deletes them.
        &["--json", "connect"],
        &["c"],
        &["run", "sh"],
        &["lock", "off"],
        &["install", "Mullvad"],
        &["connect", &long],
    ] {
        assert!(VPN.waits(&words(never)).is_err(), "{never:?}");
        assert!(Companion::open(&VPN, &json!({ "ask": never })).is_err());
    }
    // What only reads has no pane, and a saved pane that isn't asked anything opens as ever.
    assert!(Companion::open(&VPN, &json!({"ask": ["status"]})).is_err());
    assert!(Companion::open(&VPN, &json!({"ask": "connect"})).is_err());
    assert!(!Companion::open(&VPN, &Value::Null).unwrap().asks());

    let rig = Rig::new("reads");
    let path = rig.shared.terms.env[0].1.clone();
    let args = words(&["list", "Proton VPN"]);
    assert!(VPN.read(&args, &path).unwrap_err().contains("isn't here"));
    rig.install("vpn", "vpn-cli 3.0.0");
    rig.write("vpn.says", "two places\n");
    assert_eq!(VPN.read(&args, &path).as_deref(), Ok("two places"));
    assert_eq!(rig.said(), "vpn [list] [Proton VPN]\n");
}

#[test]
fn what_an_agent_asks_for_runs_as_shown_once_the_user_presses_y() {
    let mut rig = Rig::new("asked");
    rig.install("vpn", "vpn-cli 3.0.0");
    let ask = json!({"ask": ["connect", "a\u{1b}[2J\u{202e}b", "--country", "CH"]});
    let shown = r#"vpn connect "a\u{1b}[2J\u{202e}b" --country CH"#;
    for (key, ran) in [
        (KeyCode::Char('n'), false),
        (KeyCode::Char('x'), false),
        (KeyCode::Esc, false),
        (KeyCode::Char('y'), true),
    ] {
        let mut pane = Companion::open(&VPN, &ask).unwrap();
        rig.until(&mut pane, "it asks", asks);
        assert!(pane.asks() && pane.title(&rig.shared).ends_with("asks you"));
        let Now::Asks(_, question) = &pane.now else {
            unreachable!()
        };
        assert!(question.contains(shown), "{question}");
        assert!(!question.contains(['\u{1b}', '\u{202e}']), "{question:?}");

        // Enter may have been meant for another pane, and an agent has no say.
        rig.press(&mut pane, KeyCode::Enter);
        rig.shared.from_socket = true;
        rig.press(&mut pane, KeyCode::Char('y'));
        rig.shared.from_socket = false;
        assert!(asks(&pane) && rig.said().is_empty());

        rig.press(&mut pane, key);
        assert!(!pane.asks());
        if ran {
            rig.until(&mut pane, "it runs", |pane| {
                matches!(pane.now, Now::Runs(_, Then::Run(..)))
            });
            // It reads a key itself, then what it said stays until Enter.
            rig.press(&mut pane, KeyCode::Enter);
            rig.press(&mut pane, KeyCode::Enter);
        }
        rig.until(&mut pane, "it rests", rests);
        let said = "vpn [connect] [a\u{1b}[2J\u{202e}b] [--country] [CH]\n";
        assert_eq!(rig.said(), if ran { said } else { "" });
    }
}

#[test]
fn a_live_run_is_said_before_what_an_agent_asks_even_one_that_starts_later() {
    let mut rig = Rig::new("asked-live");
    rig.install("vpn", "vpn-cli 3.0.0");
    let mut pane = Companion::open(&VPN, &json!({"ask": ["disconnect"]})).unwrap();
    rig.until(&mut pane, "it asks", asks);
    rig.shared.live.run = Some(Run::new(rig.shared.live.spec.clone()));
    rig.until(&mut pane, "it says so", |pane| {
        matches!(&pane.now, Now::Asks(Then::Run(..), question)
            if question.starts_with(LIVE) && question.contains("vpn disconnect"))
    });
}

#[test]
fn a_sign_in_page_it_prints_opens_once() {
    let mut rig = Rig::new("sign-in");
    rig.install("vpn", "vpn-cli 3.0.0");
    let login = "https://login.tailscale.com/a/1f2e3d4c";
    rig.write(
        "vpn.says",
        &format!("To authenticate, visit:\n\n\t{login}\n"),
    );
    let mut pane = Companion::new(&VPN);
    rig.until(&mut pane, "its page opens", |pane| pane.opened == [login]);
    pane.tend(&mut rig.shared);
    assert_eq!(pane.opened, [login]);

    let mut opened = Vec::new();
    open_new(
        VPN.sign_in,
        "see https://example.com/login.tailscale.com/",
        &mut opened,
    );
    assert!(opened.is_empty());
}
