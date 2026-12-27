use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, sync_channel};

use quantika_data::Catalog;

use super::*;

/// Says how it was called, one line in `said` beside it, then what `<its name>.says` holds.
const STAND_IN: &str = r#"#!/bin/sh
here=$(dirname "$0")
name=$(basename "$0")
{ printf '%s' "$name"; for arg; do printf ' [%s]' "$arg"; done; echo; } >> "$here/said"
cat "$here/$name.says" 2>/dev/null
[ ! -e "$here/$name.fails" ]
"#;

/// Shared state of its own, with a stand-in for every VPN's program, NetworkManager's and curl
/// first on its PATH: nothing here touches a real VPN or the network. Its folder goes with it.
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
        let root = std::env::temp_dir().join(format!("quantika-vpn-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let bin = root.join("bin");
        fs::create_dir_all(&bin).unwrap();
        for program in VPNS.iter().map(|vpn| vpn.program).chain(["nmcli", "curl"]) {
            let path = bin.join(program);
            fs::write(&path, STAND_IN).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        }
        fs::write(bin.join("curl.says"), "fl=1\nip=203.0.113.7\nloc=CH\n").unwrap();
        let catalog = Catalog::open(&root.join("data")).unwrap();
        let (tx, rx) = sync_channel(1024);
        let mut shared = Shared::new(root.clone(), catalog, tx);
        let path = format!("{}:/usr/bin:/bin", bin.display());
        shared.terms.env.push(("PATH".into(), path));
        Rig { shared, root, rx }
    }

    /// What the stand-ins were asked, a line each.
    fn said(&self) -> String {
        fs::read_to_string(self.root.join("bin/said")).unwrap_or_default()
    }

    /// Hands the programs' output to their terminals, and lets go of those that ended, as the
    /// app does.
    fn pump(&mut self) {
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
    }

    fn press(&mut self, vpns: &mut Vpns, code: KeyCode) -> Cmd {
        vpns.on_key(KeyEvent::from(code), &mut self.shared)
    }
}

fn until(what: &str, mut right: impl FnMut() -> bool) {
    for _ in 0..1000 {
        if right() {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("never {what}");
}

/// A pane that has checked: every VPN installed, those of `on` on, and no check due for an hour.
fn checked(on: &[usize]) -> Vpns {
    let vpns = (0..VPNS.len()).map(|at| Some(on.contains(&at))).collect();
    Vpns {
        found: Some(Found {
            vpns,
            ..Found::default()
        }),
        due: Some(Instant::now() + Duration::from_secs(3600)),
        ..Vpns::default()
    }
}

#[test]
fn each_vpn_reads_as_on_only_from_what_it_says_when_on() {
    // Their own words, from their programs' sources and help.
    let said = [
        (
            "Proton VPN",
            "Status: Connected\nServer: CH#12",
            "Status: Disconnected",
        ),
        (
            "Windscribe",
            "Login: Logged in\nConnection: Connected to Zurich",
            "Connection: Disconnected",
        ),
        (
            "AdGuard VPN",
            "Connected to ZURICH in TUN mode, running on tun0",
            "VPN is disconnected",
        ),
        (
            "Cloudflare WARP",
            "Status update: Connected\nNetwork: healthy",
            "Status update: Unable",
        ),
        (
            "Tailscale",
            "{\n  \"ExitNodeStatus\": {\n    \"ID\": \"n1\",",
            "{\n  \"Self\": {",
        ),
        (
            "Mullvad",
            "Connected\n    Relay: ch-zrh-wg-001",
            "Connecting\n    Relay: ch-zrh-wg-001",
        ),
        (
            "IVPN",
            "VPN                    : CONNECTED",
            "VPN                    : DISCONNECTED",
        ),
        (
            "NordVPN",
            "Status: Connected\nHostname: ch1.nordvpn.com",
            "Status: Disconnected",
        ),
        ("ExpressVPN", "Connected", "Disconnected"),
        ("PIA", "Connected", "Connecting"),
    ];
    for (vpn, (name, on, off)) in VPNS.iter().zip(said) {
        assert_eq!(vpn.name, name);
        assert!(says(on, vpn.on_line), "{name}: {on}");
        assert!(!says(off, vpn.on_line), "{name}: {off}");
        assert!(!says("Disconnected", vpn.on_line), "{name}");
    }
}

#[test]
fn the_users_own_are_networkmanagers_saved_wireguard_and_openvpn_connections() {
    let said = "u1:wireguard:yes:/etc/NetworkManager/system-connections/home.nmconnection:home\n\
                u2:vpn:no:/etc/NetworkManager/system-connections/o.nmconnection:office\\: main\n\
                u3:802-3-ethernet:yes:/etc/NetworkManager/system-connections/w.nmconnection:Wired\n\
                u4:wireguard:yes:/run/NetworkManager/system-connections/p.nmconnection:ProtonVPN\n";
    let own = |uuid: &str, name: &str, wireguard, on| Own {
        uuid: uuid.into(),
        name: name.into(),
        wireguard,
        on,
    };
    assert_eq!(
        super::own(said),
        [
            own("u1", "home", true, true),
            own("u2", "office: main", false, false)
        ]
    );
    assert_eq!(
        whereabouts("fl=1\nip=203.0.113.7\nts=1\nloc=CH\n"),
        Some(("203.0.113.7".into(), "CH".into()))
    );
    assert_eq!(whereabouts("curl: (6) Could not resolve host"), None);
}

#[test]
fn a_check_asks_each_installed_vpn_networkmanager_and_cloudflare() {
    let rig = Rig::new("check");
    let bin = rig.root.join("bin");
    fs::remove_file(bin.join("warp-cli")).unwrap();
    fs::write(bin.join("protonvpn.says"), "Status: Connected\n").unwrap();
    let home = "u1:wireguard:no:/etc/NetworkManager/system-connections/h.nmconnection:home\n";
    fs::write(bin.join("nmcli.says"), home).unwrap();
    let found = check(&path(&rig.shared));
    assert_eq!(
        found.vpns[..4],
        [Some(true), Some(false), Some(false), None]
    );
    assert_eq!(found.own.len(), 1);
    assert_eq!(found.at, Some(("203.0.113.7".into(), "CH".into())));
    assert!(rig.said().contains("protonvpn [status]"), "{}", rig.said());

    let vpns = Vpns {
        found: Some(found),
        ..Vpns::default()
    };
    assert_eq!(vpns.on(), ["Proton VPN"]);
    assert_eq!(
        vpns.whereabouts(),
        "You're at 203.0.113.7, Switzerland 🇨🇭, through Proton VPN"
    );
}

#[test]
fn enter_turns_a_vpn_on_and_off_in_the_panes_terminal() {
    let mut rig = Rig::new("enter");
    let mut vpns = checked(&[]);
    assert!(matches!(rig.press(&mut vpns, KeyCode::Enter), Cmd::None));
    assert!(vpns.running.is_some(), "it runs in the pane");
    until("Proton connects", || {
        rig.said().contains("protonvpn [connect]")
    });
    until("the list comes back", || {
        rig.pump();
        vpns.tend(&mut rig.shared);
        vpns.running.is_none()
    });
    assert!(vpns.checking.is_none(), "it waits for the VPN to settle");

    vpns.found = checked(&[0]).found;
    rig.press(&mut vpns, KeyCode::Enter);
    until("Proton disconnects", || {
        rig.said().contains("protonvpn [disconnect]")
    });
}

#[test]
fn a_typed_place_goes_to_the_vpn_as_text_and_is_never_run() {
    let mut rig = Rig::new("place");
    let mut vpns = checked(&[]);
    rig.press(&mut vpns, KeyCode::Char('l'));
    for c in "CH; touch pwned".chars() {
        rig.press(&mut vpns, KeyCode::Char(c));
    }
    rig.press(&mut vpns, KeyCode::Enter);
    let asked = "protonvpn [connect] [--country] [CH; touch pwned]";
    until("Proton is asked for the place", || {
        rig.said().contains(asked)
    });
    assert!(
        // Whether it's signed in, first.
        rig.said()
            .starts_with("protonvpn [info]\nprotonvpn [countries]\n"),
        "{}",
        rig.said()
    );
    assert!(!rig.root.join("pwned").exists());
}

#[test]
fn a_stopped_tailscale_signs_in_first_and_its_login_page_opens_in_the_browser() {
    let mut rig = Rig::new("stopped");
    let bin = rig.root.join("bin");
    fs::write(bin.join("tailscale.fails"), "").unwrap();
    let login = "https://login.tailscale.com/a/1f2e3d4c";
    fs::write(
        bin.join("tailscale.says"),
        format!("To authenticate, visit:\n\n\t{login}\n"),
    )
    .unwrap();
    // sudo, as asked for nothing.
    fs::write(bin.join("sudo"), "#!/bin/sh\nexec \"$@\"\n").unwrap();
    fs::set_permissions(bin.join("sudo"), fs::Permissions::from_mode(0o755)).unwrap();
    let mut vpns = checked(&[]);
    rig.press(&mut vpns, KeyCode::Char('5'));
    let number = vpns.running.expect("it runs in the pane");
    until("its login page opens", || {
        rig.pump();
        vpns.tend(&mut rig.shared);
        vpns.opened == [login]
    });
    let term = rig.shared.terms.get(number).unwrap();
    assert!(
        term.contents()
            .contains("Tailscale needs you signed in first")
    );
    assert!(rig.said().contains("tailscale [up]"), "{}", rig.said());
    // Its sign-in failed: no exit node is asked for.
    assert!(!rig.said().contains("exit-node"), "{}", rig.said());
    rig.press(&mut vpns, KeyCode::Enter);
    until("the list comes back", || {
        rig.pump();
        vpns.tend(&mut rig.shared);
        vpns.running.is_none()
    });
    assert!(vpns.opened.is_empty() && vpns.browser.is_empty());
}

#[test]
fn enter_signs_a_signed_out_vpn_in_first_then_turns_it_on() {
    let mut rig = Rig::new("signed-out");
    fs::write(rig.root.join("bin/protonvpn.says"), "Account: 'None'\n").unwrap();
    let mut vpns = checked(&[]);
    rig.press(&mut vpns, KeyCode::Enter);
    let number = vpns.running.expect("it runs in the pane");
    until("it asks who", || {
        rig.pump();
        let term = rig.shared.terms.get(number);
        term.is_some_and(|term| term.contents().contains("Proton username: "))
    });
    for c in "alice\r".chars() {
        let code = if c == '\r' {
            KeyCode::Enter
        } else {
            KeyCode::Char(c)
        };
        rig.press(&mut vpns, code);
    }
    until("Proton connects", || {
        rig.said().contains("protonvpn [connect]")
    });
    let said = rig.said();
    let signed = said.find("protonvpn [signin] [alice]").expect(&said);
    assert!(signed < said.find("protonvpn [connect]").unwrap(), "{said}");
    // Signed in, it just connects.
    fs::write(rig.root.join("bin/protonvpn.says"), "Account: 'alice'\n").unwrap();
    until("the list comes back", || {
        rig.pump();
        vpns.tend(&mut rig.shared);
        vpns.running.is_none()
    });
    fs::remove_file(rig.root.join("bin/said")).unwrap();
    rig.press(&mut vpns, KeyCode::Enter);
    until("Proton connects again", || {
        rig.said().contains("protonvpn [connect]")
    });
    assert!(!rig.said().contains("signin"), "{}", rig.said());
}

#[test]
fn another_vpn_on_asks_first_and_an_agents_keys_do_nothing() {
    let mut rig = Rig::new("ask");
    let mut vpns = checked(&[0]);
    rig.shared.from_socket = true;
    assert!(matches!(
        rig.press(&mut vpns, KeyCode::Char('2')),
        Cmd::Say(_)
    ));
    assert!(vpns.asked.is_none() && vpns.running.is_none());
    rig.shared.from_socket = false;

    rig.press(&mut vpns, KeyCode::Char('2'));
    let question = vpns.asked.as_ref().map(|(_, question)| question.clone());
    assert!(question.unwrap().starts_with("Proton VPN is on already"));
    rig.press(&mut vpns, KeyCode::Esc);
    assert!(
        vpns.asked.is_none() && vpns.running.is_none(),
        "any other key doesn't"
    );

    rig.press(&mut vpns, KeyCode::Char('2'));
    rig.press(&mut vpns, KeyCode::Char('y'));
    until("Windscribe connects", || {
        rig.said().contains("windscribe-cli [connect]")
    });
}

#[test]
fn a_missing_vpn_shows_its_installer_first_and_a_paid_download_its_page() {
    let mut rig = Rig::new("install");
    let mut vpns = checked(&[]);
    if let Some(found) = &mut vpns.found {
        (found.vpns[0], found.vpns[8]) = (None, None);
    }
    rig.press(&mut vpns, KeyCode::Enter);
    let question = vpns.asked.as_ref().map(|(_, question)| question.clone());
    assert!(question.unwrap().contains(VPNS[0].install));
    rig.press(&mut vpns, KeyCode::Char('n'));
    assert!(
        vpns.asked.is_none() && vpns.running.is_none(),
        "only a yes installs"
    );
    assert!(installer(&VPNS[0]).starts_with("command -v apt-get"));

    rig.press(&mut vpns, KeyCode::Char('9'));
    let Cmd::Say(said) = rig.press(&mut vpns, KeyCode::Enter) else {
        panic!("ExpressVPN's page opens");
    };
    assert_eq!(said, format!("Opened {}", VPNS[8].page));
    assert_eq!(rig.said(), "");
}
