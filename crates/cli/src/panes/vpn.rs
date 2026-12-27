//! The VPN pane: free, open source and paid VPNs, and the user's own WireGuard and OpenVPN
//! connections, each turned on and off by its own official program. Those run in a terminal in
//! the pane, so what they ask, sudo's password among it, goes to the user. Only the user's own
//! keys and clicks do anything here: an agent's or Kwami's are refused, and a frame never opens
//! it.

use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::thread;
use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, MouseEvent, MouseEventKind};
use portable_pty::CommandBuilder;
use quantika_data::library;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::Span;
use ratatui::widgets::{Cell, Paragraph, Wrap};
use serde_json::{Value, json};

use super::{Action, Cmd, List, Shared, View, muted};
use crate::app::Event;
use crate::term::SCROLL_HINTS;
use crate::theme::{self, MUTED, NOTE};

/// A VPN with an official Linux program, and the commands that drive it, each run with `sh -c`.
pub struct Vpn {
    pub name: &'static str,
    /// What its row says of it.
    pub about: &'static str,
    pub paid: bool,
    /// Its program: Quantika takes it as installed once that's on the PATH.
    pub program: &'static str,
    /// Its official installer, run once the user says yes, or none where it's a download from
    /// `page`, which is where to sign up too.
    pub install: &'static str,
    pub page: &'static str,
    /// What turns it on, none where that needs a place, and off.
    pub on: &'static str,
    pub off: &'static str,
    /// What signs in, if there's anything to.
    pub sign_in: &'static str,
    /// What succeeds only while it's signed out, so that turning it on signs in first; none where
    /// that can't be told.
    pub signed_out: &'static str,
    /// How the address starts that its sign-in prints to finish in a browser, opened as it shows.
    pub browser: &'static str,
    /// What lists its places, and what goes to the one typed, `$1`; none where it picks itself.
    pub places: &'static str,
    pub to: &'static str,
    /// What tells whether it's on, and how a line of what it says starts then.
    pub status: &'static str,
    pub on_line: &'static str,
}

/// The VPNs, keyed 1 to 9, then 0: the free ones first.
pub const VPNS: [Vpn; 10] = [
    Vpn {
        name: "Proton VPN",
        about: "open source; free with no data limit",
        paid: false,
        program: "protonvpn",
        install: "cd \"$(mktemp -d)\" && curl -fsSLO https://repo.protonvpn.com/debian/dists/stable/main/binary-all/protonvpn-stable-release_1.0.10_all.deb && sudo dpkg -i ./protonvpn-stable-release_1.0.10_all.deb && sudo apt-get update && sudo apt-get install -y proton-vpn-cli",
        page: "https://protonvpn.com/support/linux-cli",
        on: "protonvpn connect",
        off: "protonvpn disconnect",
        sign_in: "printf 'Proton username: ' && read -r user && protonvpn signin \"$user\"",
        signed_out: "protonvpn info 2>/dev/null | grep -q \"Account: 'None'\"",
        browser: "",
        places: "protonvpn countries",
        to: "protonvpn connect --country \"$1\"",
        status: "protonvpn status",
        on_line: "Status: Connected",
    },
    Vpn {
        name: "Windscribe",
        about: "open source; free up to 10 GB a month",
        paid: false,
        program: "windscribe-cli",
        install: "url=$(curl -fsSL https://api.github.com/repos/Windscribe/Desktop-App/releases/latest | grep -o \"https://[^\\\"]*/windscribe-cli_[^\\\"]*_$(dpkg --print-architecture).deb\" | head -n 1) && cd \"$(mktemp -d)\" && curl -fsSLo windscribe-cli.deb \"$url\" && sudo apt-get install -y ./windscribe-cli.deb",
        page: "https://windscribe.com/download",
        on: "windscribe-cli connect",
        off: "windscribe-cli disconnect",
        sign_in: "windscribe-cli login",
        signed_out: "windscribe-cli status 2>/dev/null | grep -q 'Logged out'",
        browser: "",
        places: "windscribe-cli locations",
        to: "windscribe-cli connect \"$1\"",
        status: "windscribe-cli status",
        on_line: "Connection: Connected",
    },
    Vpn {
        name: "AdGuard VPN",
        about: "free up to 3 GB a month",
        paid: false,
        program: "adguardvpn-cli",
        install: "curl -fsSL https://raw.githubusercontent.com/AdguardTeam/AdGuardVPNCLI/master/scripts/release/install.sh | sh -s -- -v",
        page: "https://adguard-vpn.com/en/linux-cli/overview.html",
        on: "adguardvpn-cli connect",
        off: "adguardvpn-cli disconnect",
        sign_in: "adguardvpn-cli login",
        signed_out: "",
        browser: "",
        places: "adguardvpn-cli list-locations",
        to: "adguardvpn-cli connect -l \"$1\"",
        status: "adguardvpn-cli status",
        on_line: "Connected to",
    },
    Vpn {
        name: "Cloudflare WARP",
        about: "free; no account, no choice of country",
        paid: false,
        program: "warp-cli",
        install: ". /etc/os-release; dist=${UBUNTU_CODENAME:-$VERSION_CODENAME}; [ \"$ID\" = kali ] && dist=trixie; curl -fsSL https://pkg.cloudflareclient.com/pubkey.gpg | sudo gpg --yes --dearmor -o /usr/share/keyrings/cloudflare-warp-archive-keyring.gpg && echo \"deb [signed-by=/usr/share/keyrings/cloudflare-warp-archive-keyring.gpg] https://pkg.cloudflareclient.com/ $dist main\" | sudo tee /etc/apt/sources.list.d/cloudflare-client.list >/dev/null && sudo apt-get update && sudo apt-get install -y cloudflare-warp",
        page: "https://pkg.cloudflareclient.com/",
        on: "warp-cli registration show >/dev/null 2>&1 || warp-cli registration new; warp-cli connect",
        off: "warp-cli disconnect",
        sign_in: "",
        signed_out: "",
        browser: "",
        places: "",
        to: "",
        status: "warp-cli status",
        on_line: "Status update: Connected",
    },
    Vpn {
        name: "Tailscale",
        about: "open source; out through a machine of yours",
        paid: false,
        program: "tailscale",
        install: "curl -fsSL https://tailscale.com/install.sh | sh",
        page: "https://tailscale.com/download/linux",
        on: "",
        off: "tailscale set --exit-node= 2>/dev/null || sudo tailscale set --exit-node=",
        sign_in: "sudo tailscale up",
        // Stopped or signed out.
        signed_out: "! tailscale status >/dev/null 2>&1",
        browser: "https://login.tailscale.com/",
        places: "tailscale exit-node list",
        to: "tailscale set --exit-node=\"$1\" --exit-node-allow-lan-access 2>/dev/null || sudo tailscale set --exit-node=\"$1\" --exit-node-allow-lan-access",
        status: "tailscale status --json",
        on_line: "\"ExitNodeStatus\": {",
    },
    Vpn {
        name: "Mullvad",
        about: "open source; an account number, no email",
        paid: true,
        program: "mullvad",
        install: "sudo curl -fsSLo /usr/share/keyrings/mullvad-keyring.asc https://repository.mullvad.net/deb/mullvad-keyring.asc && echo \"deb [signed-by=/usr/share/keyrings/mullvad-keyring.asc arch=$(dpkg --print-architecture)] https://repository.mullvad.net/deb/stable stable main\" | sudo tee /etc/apt/sources.list.d/mullvad.list >/dev/null && sudo apt-get update && sudo apt-get install -y mullvad-vpn",
        page: "https://mullvad.net/download/vpn/linux",
        on: "mullvad connect",
        off: "mullvad disconnect",
        sign_in: "mullvad account login",
        // Connected while signed out, Mullvad blocks every connection until it's turned off.
        signed_out: "! mullvad account get 2>/dev/null | grep -q 'account:'",
        browser: "",
        places: "mullvad relay list",
        to: "mullvad relay set location \"$1\" && mullvad connect",
        status: "mullvad status",
        on_line: "Connected",
    },
    Vpn {
        name: "IVPN",
        about: "open source; an account ID, no email",
        paid: true,
        program: "ivpn",
        install: "curl -fsSL https://repo.ivpn.net/stable/debian/generic.gpg | gpg --dearmor | sudo tee /usr/share/keyrings/ivpn-archive-keyring.gpg >/dev/null && curl -fsSL https://repo.ivpn.net/stable/debian/generic.list | sudo tee /etc/apt/sources.list.d/ivpn.list >/dev/null && sudo apt-get update && sudo apt-get install -y ivpn",
        page: "https://www.ivpn.net/apps-linux/",
        on: "ivpn connect -fastest",
        off: "ivpn disconnect",
        sign_in: "printf 'IVPN account ID: ' && read -r id && ivpn login \"$id\"",
        signed_out: "",
        browser: "",
        places: "ivpn servers",
        to: "ivpn connect -any -cc \"$1\"",
        status: "ivpn status",
        on_line: "VPN : CONNECTED",
    },
    Vpn {
        name: "NordVPN",
        about: "open source app",
        paid: true,
        program: "nordvpn",
        install: "f=$(mktemp) && curl -fsSLo \"$f\" https://downloads.nordcdn.com/apps/linux/install.sh && sh \"$f\" && sudo usermod -aG nordvpn \"$USER\" && echo 'Log out and in again, for your user to use NordVPN.'",
        page: "https://nordvpn.com/download/linux/",
        on: "nordvpn connect",
        off: "nordvpn disconnect",
        sign_in: "nordvpn login",
        signed_out: "",
        browser: "",
        places: "nordvpn countries",
        to: "nordvpn connect \"$1\"",
        status: "nordvpn status",
        on_line: "Status: Connected",
    },
    Vpn {
        name: "ExpressVPN",
        about: "signed in once in its own app",
        paid: true,
        program: "expressvpnctl",
        install: "",
        page: "https://www.expressvpn.com/vpn-download/vpn-linux",
        on: "expressvpnctl background enable >/dev/null 2>&1; expressvpnctl connect",
        off: "expressvpnctl disconnect",
        sign_in: "",
        signed_out: "",
        browser: "",
        places: "expressvpnctl get regions",
        to: "expressvpnctl connect \"$1\"",
        status: "expressvpnctl get connectionstate",
        on_line: "Connected",
    },
    Vpn {
        name: "PIA",
        about: "Private Internet Access; open source app",
        paid: true,
        program: "piactl",
        install: "",
        page: "https://www.privateinternetaccess.com/download/linux-vpn",
        on: "piactl background enable && piactl connect",
        off: "piactl disconnect",
        sign_in: "",
        signed_out: "",
        browser: "",
        places: "piactl get regions",
        to: "piactl set region \"$1\" && piactl connect",
        status: "piactl get connectionstate",
        on_line: "Connected",
    },
];

/// The keys of [`VPNS`], in order.
const KEYS: [&str; 10] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"];
/// Between checks while the pane is on screen; and after a command ends, as a VPN settles.
const EVERY: Duration = Duration::from_secs(30);
const SETTLE: Duration = Duration::from_secs(3);
/// Where VPNs put their programs off the PATH.
const MORE_PATH: &str = "/opt/adguardvpn_cli:/opt/piavpn/bin";
/// Says where a request comes from, as the internet sees it.
const TRACE: &str = "https://www.cloudflare.com/cdn-cgi/trace";
const ONLY_YOU: &str = "Only you turn a VPN on or off: keys from agents and Kwami don't reach it";
const STILL: &str = "Still looking at which VPNs are installed…";
const HINTS: &str = "↵ or 1-9 0 on/off  l country  s sign in  a a file of yours  r check again";

/// Runs `$1` with `sh -c`, the rest its arguments. One that fails leaves what it said on screen
/// until Enter.
const RUN: &str = r#"script=$1
shift
sh -c "$script" sh "$@" && exit
printf '\nThat failed. Press Enter to go back.\n'
read -r _"#;

/// `script`, after signing in where `vpn` says it's signed out. A sign-in that fails goes no
/// further.
fn signed(vpn: &Vpn, script: &str) -> String {
    if vpn.signed_out.is_empty() || vpn.sign_in.is_empty() {
        return script.to_owned();
    }
    format!(
        "if {}; then\nprintf '{} needs you signed in first.\\n\\n'\n{} || exit\nfi\n{script}",
        vpn.signed_out, vpn.name, vpn.sign_in
    )
}

/// Adds a WireGuard or OpenVPN file of the user's to NetworkManager, off until they turn it on.
const ADD: &str = r#"printf 'A WireGuard .conf or OpenVPN .ovpn file to add, or just Enter to go back: '
read -r file || exit 0
[ -n "$file" ] || exit 0
case $file in "~/"*) file=$HOME/${file#"~/"} ;; esac
case $file in *.ovpn) type=openvpn ;; *) type=wireguard ;; esac
said=$(nmcli connection import type "$type" file "$file") || exit
echo "$said"
uuid=$(printf %s "$said" | grep -o '[0-9a-f]\{8\}-[0-9a-f]\{4\}-[0-9a-f]\{4\}-[0-9a-f]\{4\}-[0-9a-f]\{12\}' | head -n 1)
nmcli connection modify "$uuid" connection.autoconnect no
nmcli connection down "$uuid" >/dev/null 2>&1
exit 0"#;

/// A WireGuard or OpenVPN connection of the user's, saved in NetworkManager.
#[derive(Clone, Debug, PartialEq)]
struct Own {
    uuid: String,
    name: String,
    wireguard: bool,
    on: bool,
}

/// What a check found.
#[derive(Default)]
struct Found {
    /// Whether each of [`VPNS`] is on, or none where it isn't installed.
    vpns: Vec<Option<bool>>,
    own: Vec<Own>,
    /// Where this computer is seen from: its address and its country's code.
    at: Option<(String, String)>,
}

/// What Enter or y does, once asked.
enum Then {
    /// A script, in the pane's terminal, and its arguments.
    Run(String, Vec<String>),
    Open(&'static str),
}

/// The VPNs, which are on, and where this computer is seen from.
#[derive(Default)]
pub struct Vpns {
    list: List,
    found: Option<Found>,
    checking: Option<Receiver<Found>>,
    /// When the next check is due: at once if none is.
    due: Option<Instant>,
    /// The program of a VPN's that runs in the pane now.
    running: Option<u64>,
    /// What Enter or y does now, and the question that says so.
    asked: Option<(Then, String)>,
    /// How the address starts that the program running may print to sign in, and those opened.
    browser: &'static str,
    opened: Vec<String>,
}

impl Vpns {
    fn len(&self) -> usize {
        VPNS.len() + self.found.as_ref().map_or(0, |found| found.own.len())
    }

    /// Whether VPN `at` is on, none where it isn't installed: once checked.
    fn state(&self, at: usize) -> Option<Option<bool>> {
        Some(*self.found.as_ref()?.vpns.get(at)?)
    }

    /// The names of those that are on.
    fn on(&self) -> Vec<String> {
        let Some(found) = &self.found else {
            return Vec::new();
        };
        let vpns = (VPNS.iter().zip(&found.vpns)).filter(|(_, on)| **on == Some(true));
        let own = found.own.iter().filter(|own| own.on);
        (vpns.map(|(vpn, _)| vpn.name.to_owned()))
            .chain(own.map(|own| own.name.clone()))
            .collect()
    }

    /// Why to ask first before `name` changes the address: a live run, or, as it turns on,
    /// another VPN.
    fn caution(&self, shared: &Shared, name: &str, turning_on: bool) -> Option<String> {
        let mut why = Vec::new();
        if shared.live.is_running() {
            why.push(
                "A live run is trading: a new address can drop its connection, and a venue that \
                 only knows your usual one may refuse its orders."
                    .to_owned(),
            );
        }
        let others: Vec<String> = self.on().into_iter().filter(|on| on != name).collect();
        if turning_on && !others.is_empty() {
            why.push(format!(
                "{} is on already, and two VPNs at once fight over the routes.",
                others.join(" and ")
            ));
        }
        (!why.is_empty()).then(|| {
            format!(
                "{} Enter or y goes on; any other key doesn't.",
                why.join(" ")
            )
        })
    }

    /// Does `then`, or with a `caution`, asks first.
    fn act(&mut self, then: Then, caution: Option<String>, shared: &mut Shared) -> Cmd {
        match caution {
            Some(question) => {
                self.asked = Some((then, question));
                Cmd::None
            }
            None => self.go(then, shared),
        }
    }

    fn go(&mut self, then: Then, shared: &mut Shared) -> Cmd {
        match then {
            Then::Open(page) => match crate::term::open_url(page) {
                Ok(()) => Cmd::Say(format!("Opened {page}")),
                Err(err) => Cmd::Say(format!("Can't open {page}: {err}")),
            },
            Then::Run(script, args) => {
                let mut command = CommandBuilder::new("/bin/sh");
                command.args(["-c", RUN, "quantika", &script]);
                command.args(&args);
                command.env("PATH", path(shared));
                match shared.terms.run(command) {
                    Ok(number) => {
                        self.running = Some(number);
                        Cmd::None
                    }
                    Err(err) => Cmd::Say(format!("Can't run it: {err}")),
                }
            }
        }
    }

    /// What comes next for row `at`: its installer, or turning it on, or off.
    fn next(&mut self, at: usize, shared: &mut Shared) -> Cmd {
        if self.found.is_none() {
            return Cmd::Say(STILL.into());
        }
        let Some(vpn) = VPNS.get(at) else {
            let own = self
                .found
                .as_ref()
                .and_then(|found| found.own.get(at - VPNS.len()));
            let Some(own) = own.cloned() else {
                return Cmd::None;
            };
            let script = match own.on {
                true => "nmcli connection down uuid \"$1\"",
                false => "nmcli connection up uuid \"$1\"",
            };
            let caution = self.caution(shared, &own.name, !own.on);
            return self.act(Then::Run(script.into(), vec![own.uuid]), caution, shared);
        };
        match self.state(at).flatten() {
            None if vpn.install.is_empty() => {
                let question = format!(
                    "{} installs from its own page, where you sign up too. Enter or y opens {}.",
                    vpn.name, vpn.page
                );
                self.asked = Some((Then::Open(vpn.page), question));
                Cmd::None
            }
            None => {
                let question = format!(
                    "{} isn't installed. Its official installer is:\n\n{}\n\nEnter or y runs it \
                     here, where it may ask for your password; any other key doesn't.",
                    vpn.name, vpn.install
                );
                self.asked = Some((Then::Run(installer(vpn), Vec::new()), question));
                Cmd::None
            }
            Some(true) => {
                let caution = self.caution(shared, vpn.name, false);
                self.act(Then::Run(vpn.off.into(), Vec::new()), caution, shared)
            }
            Some(false) if vpn.on.is_empty() => self.place(at, shared),
            Some(false) => {
                let caution = self.caution(shared, vpn.name, true);
                self.browser = vpn.browser;
                self.act(Then::Run(signed(vpn, vpn.on), Vec::new()), caution, shared)
            }
        }
    }

    /// Lists VPN `at`'s places in the pane's terminal, asks for one and goes there. What's typed
    /// is the command's argument, never run itself.
    fn place(&mut self, at: usize, shared: &mut Shared) -> Cmd {
        let Some(vpn) = VPNS.get(at) else {
            return Cmd::Say("Your own goes where its file says".into());
        };
        match self.state(at) {
            None => return Cmd::Say(STILL.into()),
            Some(None) => return self.next(at, shared),
            Some(Some(_)) if vpn.to.is_empty() => {
                return Cmd::Say(format!("{} picks the place itself", vpn.name));
            }
            Some(Some(_)) => {}
        }
        let script = format!(
            "{}\nprintf '\\nWhere to? Type one as listed above and press Enter, or just Enter to \
             go back: '\nread -r place || exit 0\n[ -n \"$place\" ] || exit 0\nset -- \"$place\"\n{}",
            vpn.places, vpn.to
        );
        let caution = self.caution(shared, vpn.name, true);
        self.browser = vpn.browser;
        self.act(Then::Run(signed(vpn, &script), Vec::new()), caution, shared)
    }

    fn sign_in(&mut self, at: usize, shared: &mut Shared) -> Cmd {
        let Some(vpn) = VPNS.get(at) else {
            return Cmd::Say("Your own needs no sign-in here".into());
        };
        match self.state(at) {
            None => Cmd::Say(STILL.into()),
            Some(None) => self.next(at, shared),
            Some(Some(_)) if vpn.sign_in.is_empty() => Cmd::Say(format!(
                "{} has nothing to sign in to here: see {}",
                vpn.name, vpn.page
            )),
            Some(Some(_)) => {
                self.browser = vpn.browser;
                self.go(Then::Run(vpn.sign_in.into(), Vec::new()), shared)
            }
        }
    }

    /// Checks in the background which are installed and on, and where this computer is.
    fn check(&mut self, shared: &Shared) {
        let (found, checking) = channel();
        let (path, wake) = (path(shared), shared.tx.clone());
        thread::spawn(move || {
            if found.send(check(&path)).is_ok() {
                let _ = wake.send(Event::Wake);
            }
        });
        self.checking = Some(checking);
        self.due = Some(Instant::now() + EVERY);
    }

    fn whereabouts(&self) -> String {
        let Some(found) = &self.found else {
            return "Looking at where the internet sees this computer…".into();
        };
        let through = match self.on().as_slice() {
            [] => ", with no VPN on".to_owned(),
            names => format!(", through {}", names.join(" and ")),
        };
        match &found.at {
            Some((ip, code)) => {
                let (flag, country) = library::region(code);
                let flag = if flag.is_empty() {
                    library::flag(code)
                } else {
                    flag
                };
                format!("You're at {ip}, {country} {flag}{through}")
            }
            None => format!("Cloudflare couldn't be reached to see where you are{through}"),
        }
    }
}

impl View for Vpns {
    fn key(&self) -> &'static str {
        "vpn"
    }

    fn actions(&self) -> &'static [Action] {
        use KeyCode::{Char, Enter};
        match self.running {
            Some(_) => &[],
            None => &[
                ("↵ On/off", Enter),
                ("l Country", Char('l')),
                ("s Sign in", Char('s')),
                ("a Your own file", Char('a')),
                ("r Check", Char('r')),
            ],
        }
    }

    fn hints(&self, shared: &Shared) -> Option<&'static str> {
        match self.running.and_then(|number| shared.terms.get(number)) {
            Some(term) => term.scrolls().then_some(SCROLL_HINTS),
            None => Some(HINTS),
        }
    }

    fn on_key(&mut self, key: KeyEvent, shared: &mut Shared) -> Cmd {
        if shared.from_socket {
            return Cmd::Say(ONLY_YOU.into());
        }
        if let Some(term) = self.running.and_then(|number| shared.terms.get_mut(number)) {
            term.on_key(key);
            return Cmd::None;
        }
        self.running = None;
        if let Some((then, _)) = self.asked.take() {
            return match key.code {
                KeyCode::Enter | KeyCode::Char('y' | 'Y') => self.go(then, shared),
                _ => Cmd::None,
            };
        }
        let len = self.len();
        if self.list.on_key(key.code, len) {
            return Cmd::None;
        }
        let at = self.list.selected(len).unwrap_or(0);
        match key.code {
            // 1 is the first, 0 the tenth.
            KeyCode::Char(digit @ '0'..='9') => {
                let at = (digit as usize + 9 - '0' as usize) % 10;
                self.list.state.select(Some(at));
                self.next(at, shared)
            }
            KeyCode::Enter => self.next(at, shared),
            KeyCode::Char('l') => self.place(at, shared),
            KeyCode::Char('s') => self.sign_in(at, shared),
            KeyCode::Char('a') => self.go(Then::Run(ADD.into(), Vec::new()), shared),
            KeyCode::Char('r') => {
                self.due = None;
                Cmd::Say("Checking again…".into())
            }
            _ => Cmd::None,
        }
    }

    /// The wheel scrolls a command's terminal; a click on the selected row does what Enter does.
    fn on_mouse(&mut self, mouse: MouseEvent, shared: &mut Shared) -> Cmd {
        if shared.from_socket {
            return Cmd::Say(ONLY_YOU.into());
        }
        if let Some(term) = self.running.and_then(|number| shared.terms.get_mut(number)) {
            match mouse.kind {
                MouseEventKind::ScrollUp => term.wheel(true, mouse.column, mouse.row),
                MouseEventKind::ScrollDown => term.wheel(false, mouse.column, mouse.row),
                _ => {}
            }
            return Cmd::None;
        }
        let len = self.len();
        match self.list.on_mouse(mouse, len) {
            Some(true) if self.asked.is_none() => {
                let at = self.list.selected(len).unwrap_or(0);
                self.next(at, shared)
            }
            _ => Cmd::None,
        }
    }

    fn on_paste(&mut self, text: &str, shared: &mut Shared) {
        if let Some(term) = self.running.and_then(|number| shared.terms.get_mut(number)) {
            term.paste(text);
        }
    }

    /// Takes what a check found, and starts the next when it's due and no command runs.
    fn tend(&mut self, shared: &mut Shared) -> bool {
        let mut changed = false;
        let running = self.running.and_then(|number| shared.terms.get(number));
        if let Some(term) = running.filter(|_| !self.browser.is_empty()) {
            let text = term.contents();
            for url in text
                .split_whitespace()
                .filter(|word| word.starts_with(self.browser))
            {
                if !self.opened.iter().any(|opened| opened == url) {
                    // Where it can't, the address is still there to click.
                    let _ = crate::term::open_url(url);
                    self.opened.push(url.to_owned());
                }
            }
        }
        if self
            .running
            .is_some_and(|number| shared.terms.get(number).is_none())
        {
            self.running = None;
            (self.browser, self.opened) = ("", Vec::new());
            self.due = Some(Instant::now() + SETTLE);
            changed = true;
        }
        if let Some(checking) = &self.checking {
            match checking.try_recv() {
                Ok(found) => {
                    (self.found, self.checking, changed) = (Some(found), None, true);
                }
                Err(TryRecvError::Disconnected) => self.checking = None,
                Err(TryRecvError::Empty) => {}
            }
        }
        let due = self.due.is_none_or(|due| Instant::now() >= due);
        if due && self.checking.is_none() && self.running.is_none() {
            self.check(shared);
        }
        changed
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, focused: bool, shared: &mut Shared) {
        if let Some(term) = self.running.and_then(|number| shared.terms.get_mut(number)) {
            return term.draw(frame, area, focused);
        }
        let [top, _, rest] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Fill(1),
        ])
        .areas(area);
        frame.render_widget(Paragraph::new(self.whereabouts()), top);
        if let Some((_, question)) = &self.asked {
            let question = Paragraph::new(question.as_str()).style(Style::new().fg(NOTE));
            return frame.render_widget(question.wrap(Wrap { trim: false }), rest);
        }
        let bold = Style::new()
            .fg(theme::accent())
            .add_modifier(Modifier::BOLD);
        let row = |key: &'static str, name: String, kind, about: String, state| {
            let (mark, said) = match state {
                None => (Span::raw(""), Span::styled("…", Style::new().fg(MUTED))),
                Some(None) => (
                    Span::raw(""),
                    Span::styled("not installed", Style::new().fg(MUTED)),
                ),
                Some(Some(true)) => (Span::styled("●", bold), Span::styled("on", bold)),
                Some(Some(false)) => (Span::raw("○"), Span::raw("off")),
            };
            vec![
                muted(key),
                Cell::from(mark),
                Cell::from(name),
                Cell::from(said),
                muted(kind),
                muted(about),
            ]
        };
        let mut rows: Vec<Vec<Cell>> = (VPNS.iter().enumerate())
            .map(|(at, vpn)| {
                let kind = if vpn.paid { "paid" } else { "free" };
                row(
                    KEYS[at],
                    vpn.name.into(),
                    kind,
                    vpn.about.into(),
                    self.state(at),
                )
            })
            .collect();
        for own in self.found.iter().flat_map(|found| &found.own) {
            let about = if own.wireguard {
                "WireGuard"
            } else {
                "OpenVPN or another"
            };
            rows.push(row(
                "",
                own.name.clone(),
                "yours",
                about.into(),
                Some(Some(own.on)),
            ));
        }
        let columns = vec![
            (Cell::from(""), Constraint::Length(1), 0),
            (Cell::from(""), Constraint::Length(1), 0),
            (Cell::from("VPN"), Constraint::Length(16), 0),
            (Cell::from(""), Constraint::Length(13), 0),
            (Cell::from(""), Constraint::Length(5), 2),
            (Cell::from(""), Constraint::Min(16), 1),
        ];
        self.list.draw(frame, rest, focused, columns, rows);
    }

    /// Ends a command still running; the VPN stays as it is.
    fn close(&mut self, shared: &mut Shared) -> Value {
        if let Some(number) = self.running.take() {
            shared.terms.close(number);
        }
        json!({})
    }
}

/// `vpn`'s installer, which says where else to look on a system without apt where it needs it.
fn installer(vpn: &Vpn) -> String {
    match vpn.install.contains("apt-get") {
        true => format!(
            "command -v apt-get >/dev/null || {{ echo 'This installer is for Debian and Ubuntu. \
             For others: {}'; exit 1; }}\n{}",
            vpn.page, vpn.install
        ),
        false => vpn.install.to_owned(),
    }
}

/// The PATH the VPNs' programs are looked for on: the app's, or a test's, and where some put
/// theirs.
fn path(shared: &Shared) -> String {
    let set = (shared.terms.env.iter()).find(|(key, _)| key == "PATH");
    let path = set.map_or_else(
        || std::env::var("PATH").unwrap_or_default(),
        |(_, path)| path.clone(),
    );
    format!("{path}:{MORE_PATH}")
}

fn installed(program: &str, path: &str) -> bool {
    std::env::split_paths(path).any(|dir| dir.join(program).is_file())
}

/// Asks each installed VPN whether it's on, NetworkManager for the user's own, and Cloudflare
/// where this computer is seen from. Off the UI's thread: a VPN's program can take seconds.
fn check(path: &str) -> Found {
    let said = |script: &str| {
        let out = Command::new("timeout")
            .args(["10", "sh", "-c", &format!("{script} 2>&1")])
            .env("PATH", path)
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output();
        out.map_or_else(
            |_| String::new(),
            |out| String::from_utf8_lossy(&out.stdout).into_owned(),
        )
    };
    let vpns = (VPNS.iter())
        .map(|vpn| installed(vpn.program, path).then(|| says(&said(vpn.status), vpn.on_line)))
        .collect();
    Found {
        vpns,
        own: own(&said(
            "nmcli -t -f UUID,TYPE,ACTIVE,FILENAME,NAME connection show",
        )),
        at: whereabouts(&said(&format!("curl -sS -m 10 {TRACE}"))),
    }
}

/// Whether a line of `said` starts with `line`, its spaces aside: "Disconnected" never reads as
/// "Connected", nor "VPN      : CONNECTED" as anything but "VPN : CONNECTED".
fn says(said: &str, line: &str) -> bool {
    (said.lines()).any(|said| {
        said.split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .starts_with(line)
    })
}

/// The WireGuard and OpenVPN connections NetworkManager keeps in its files, from `nmcli -t -f
/// UUID,TYPE,ACTIVE,FILENAME,NAME connection show`: not those a VPN's app makes as it connects,
/// which live under /run.
fn own(said: &str) -> Vec<Own> {
    (said.lines())
        .filter_map(|line| {
            let [uuid, kind, active, file, name] = fields(line).try_into().ok()?;
            let wireguard = kind == "wireguard";
            ((wireguard || kind == "vpn") && file.starts_with("/etc/")).then(|| Own {
                uuid,
                name,
                wireguard,
                on: active == "yes",
            })
        })
        .collect()
}

/// A line of `nmcli -t`'s fields, which escapes a `:` or `\` in one with a `\`.
fn fields(line: &str) -> Vec<String> {
    let (mut fields, mut field) = (Vec::new(), String::new());
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => field.extend(chars.next()),
            ':' => fields.push(std::mem::take(&mut field)),
            c => field.push(c),
        }
    }
    fields.push(field);
    fields
}

/// The address and the country's code in Cloudflare's trace.
fn whereabouts(trace: &str) -> Option<(String, String)> {
    let value = |key: &str| {
        (trace.lines())
            .find_map(|line| line.strip_prefix(key))
            .map(str::to_owned)
    };
    Some((value("ip=")?, value("loc=")?))
}

#[cfg(test)]
#[path = "../../tests/unit/vpn.rs"]
mod tests;
