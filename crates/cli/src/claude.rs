//! Claude Code, and the other coding agents' CLIs, run unmodified in the Terminal pane. People sign
//! in through their own logins, with their plan or a key. Quantika never sees or stores those
//! credentials: each pane is a terminal running `claude`, `codex` and the like, as if it had been
//! typed in a shell. From kalipso's claude.rs, adapted: the install question's OSC is quantika's,
//! and `claude_dir` comes from kalipso's ide.rs.

use std::path::{Path, PathBuf};

use portable_pty::CommandBuilder;

/// The models and efforts a new Claude can start with, chosen in the footer's Agent popover.
/// `/model` and `/effort` change them within a session.
pub const MODELS: [&str; 6] = [
    "claude-fable-5-2",
    "claude-opus-5-6",
    "claude-sonnet-5-6",
    "claude-opus-5-5",
    "claude-sonnet-5-5",
    "claude-haiku-5-5",
];
pub const EFFORTS: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];
/// The model and effort until the user picks others.
pub const DEFAULT: (&str, &str) = ("claude-opus-5-5", "xhigh");
/// Told to every Claude, as a folder opened as a project may not have the rules a new project
/// starts with, and may be a Quantika checkout.
const RULES: &str = "You are in Quantika's terminal app, in the user's project folder. A trading \
    strategy you write goes in this folder as strategies/NAME.rs, with an ENTRY named NAME, and \
    runs with `quantika-cli backtest NAME`: it is compiled when it runs. Never add the user's \
    strategies to Quantika's own source (crates/strategies), and never commit, push or open a \
    pull request with them to the Quantika repository. `quantika-cli app --help` tells how to see \
    and drive the Quantika app you run in: its panes, its commands and its keys. Asked for a chart, \
    a widget or a dashboard, write a widget, which `quantika-cli widget --help` explains. Your shell \
    commands run in a sandbox that hides Quantika's keys: one that needs a key, such as `live \
    --testnet`, fails there, so ask the user to start it. Anything that trades real money waits for \
    the user to type yes in the app: never try to get around that. `quantika-cli account`, `buy`, \
    `sell`, `orders` and `close` trade virtual money, in accounts the user says yes to once each. \
    `quantika-cli vpn` tells about the user's VPNs, and asks the user to turn one on or off, and \
    `quantika-cli email` reads their mail, and asks them to send one: never run `vpn` or `email` \
    itself.";
const INSTALL: &str = "curl -fsSL https://claude.ai/install.sh | bash";

/// A coding agent's CLI other than Claude Code, which runs as it is, offered for install first if
/// it's missing. It can't be told a session id, so a reopened pane runs it with `resume`, which
/// picks up its last session there: as close as it gets to its own.
#[derive(PartialEq, Eq, Debug)]
pub struct Agent {
    pub label: &'static str,
    pub program: &'static str,
    pub install: &'static str,
    pub args: &'static [&'static str],
    pub resume: &'static [&'static str],
}

const fn agent_row(
    label: &'static str,
    program: &'static str,
    install: &'static str,
    resume: &'static [&'static str],
) -> Agent {
    Agent {
        label,
        program,
        install,
        args: &[],
        resume,
    }
}

/// In the order of the Agent pane's menu, after Claude Code.
pub static AGENTS: [Agent; 11] = [
    agent_row(
        "Codex",
        "codex",
        "npm install -g @openai/codex",
        &["resume", "--last"],
    ),
    agent_row(
        "Antigravity CLI",
        "agy",
        "curl -fsSL https://antigravity.google/cli/install.sh | bash",
        &["--continue"],
    ),
    agent_row(
        "OpenCode",
        "opencode",
        "curl -fsSL https://opencode.ai/install | bash",
        &["--continue"],
    ),
    agent_row(
        "Copilot CLI",
        "copilot",
        "npm install -g @github/copilot",
        &["--continue"],
    ),
    agent_row(
        "Aider",
        "aider",
        "curl -LsSf https://aider.chat/install.sh | sh",
        &["--restore-chat-history"],
    ),
    agent_row(
        "Qwen Code",
        "qwen",
        "npm install -g @qwen-code/qwen-code@latest",
        &["--continue"],
    ),
    // Its installer also makes `agent`, a name some other program may have.
    agent_row(
        "Cursor CLI",
        "cursor-agent",
        "curl https://cursor.com/install -fsS | bash",
        &["resume"],
    ),
    // No flag picks up Amp's last thread, so a reopened pane starts a new one.
    agent_row(
        "Amp",
        "amp",
        "curl -fsSL https://ampcode.com/install.sh | bash",
        &[],
    ),
    agent_row(
        "Crush",
        "crush",
        "npm install -g @charmland/crush",
        &["--continue"],
    ),
    Agent {
        label: "Goose",
        program: "goose",
        install: "curl -fsSL https://github.com/block/goose/releases/download/stable/download_cli.sh | bash",
        args: &["session"],
        resume: &["session", "--resume"],
    },
    agent_row(
        "Droid",
        "droid",
        "curl -fsSL https://app.factory.ai/cli | sh",
        &["--resume"],
    ),
];

/// Runs a program, or offers its installer first. $1 is the program, $2 its name, $3 the install
/// command, and the rest are the program's arguments.
const LAUNCH: &str = r#"program=$1 name=$2 install=$3
shift 3
shell=${SHELL:-/bin/sh}
# Where installers put programs, even before the shell config says so. Last,
# so a copy the user put earlier on PATH still wins.
PATH=$PATH:$HOME/.local/bin
export PATH

start() {
    if command -v "$program" >/dev/null 2>&1; then
        exec "$program" "$@"
    fi
    # Installed through nvm, pnpm and the like, it may only be on the interactive shell's PATH.
    if "$shell" -i -c "command -v $program" </dev/null >/dev/null 2>&1; then
        exec "$shell" -i -c 'exec "$0" "$@"' "$program" "$@"
    fi
}

start "$@"
printf "%s isn't installed. Its official installer is:\n\n    %s\n\nClick Install, or type y and press Enter, to run it here. Anything else closes this pane.\n" "$name" "$install"
# Quantika shows an Install button while this is on, and a click on it types y.
printf '\033]quantika-install;on\007'
# Only an explicit yes runs it: an Enter typed ahead, while picking it, must not.
read -r answer || exit 1
printf '\033]quantika-install;off\007'
case $answer in
y | Y | yes | Yes) ;;
*) exit 1 ;;
esac
sh -c "$install" && start "$@"
printf "\n%s didn't install. Press Enter to close this pane.\n" "$name"
read -r _"#;

/// The command for a Claude in `root`, with `env` added to what it inherits, running
/// `model` at `effort`. The conversation is `id`'s: resumed if `resume`, as it has been saved,
/// or else started under that id, so its pane can resume it when Quantika reopens. A `prompt` is
/// sent as the first message.
pub fn launch(
    root: &Path,
    env: &[(String, String)],
    (model, effort): (&str, &str),
    (id, resume): (&str, bool),
    prompt: Option<&str>,
) -> CommandBuilder {
    let mut command = command("claude", "Claude Code", INSTALL, root, env);
    command.args(["--model", model, "--effort", effort]);
    command.args(["--append-system-prompt", RULES]);
    let accounts = quantika_run::prices::folder();
    // Made first, as what it may write is.
    let _ = std::fs::create_dir_all(&accounts);
    command.args(["--settings", &hidden(&secrets(), &accounts, &writes())]);
    command.args([if resume { "--resume" } else { "--session-id" }, id]);
    if let Some(prompt) = prompt {
        command.arg(prompt);
    }
    command
}

/// The folders a Claude never sees into: Quantika's keys, and the private keys of vpn-cli's tunnels
/// and email-cli's addresses, wherever those programs keep them.
fn secrets() -> [PathBuf; 3] {
    let folder = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let home = std::env::home_dir().unwrap_or_default().join(".config");
    let config = folder("XDG_CONFIG_HOME").filter(|path| path.is_absolute());
    [
        crate::keys::folder(),
        config.unwrap_or_else(|| home.clone()).join("vpn-cli"),
        folder("EMAIL_DIR").unwrap_or_else(|| home.join("email-cli")),
    ]
}

/// Claude Code's settings that keep it from what's in `keys`, on top of the user's own. Its
/// file tools are refused there, and its shell's commands run in the system's sandbox
/// (bubblewrap on Linux): there those folders are empty, nothing but the project and `writes`
/// can be written, less the virtual `accounts` in it, which quantika-cli has the app trade, and the
/// sockets that would run a command outside it, Docker's and systemd's, aren't there. Claude Code
/// doesn't start without that sandbox, nor runs a command outside it.
pub fn hidden(keys: &[PathBuf], accounts: &Path, writes: &[PathBuf]) -> String {
    // `//` starts an absolute path in a rule.
    let absolute = |path: &Path| {
        let path = path.display().to_string();
        format!("//{}", path.trim_start_matches('/'))
    };
    let under = |dir: &Path| format!("{}/**", absolute(dir));
    let mut deny: Vec<String> = (keys.iter())
        .flat_map(|dir| ["Read", "Edit"].map(|tool| format!("{tool}({})", under(dir))))
        .collect();
    deny.push(format!("Edit({})", under(accounts)));
    let mut unseen: Vec<String> = keys.iter().map(|dir| absolute(dir)).collect();
    unseen.extend(
        [
            "/run/docker.sock",
            "/var/run/docker.sock",
            "/run/dbus/system_bus_socket",
        ]
        .map(|path| absolute(Path::new(path))),
    );
    if let Some(run) = std::env::var_os("XDG_RUNTIME_DIR").filter(|dir| !dir.is_empty()) {
        // The user's bus and systemd start programs, and so do rootless Docker and Podman.
        let run = PathBuf::from(run);
        unseen.extend(
            ["bus", "systemd", "docker.sock", "podman"].map(|name| absolute(&run.join(name))),
        );
    }
    let writes: Vec<String> = writes.iter().map(|dir| absolute(dir)).collect();
    serde_json::json!({
        "permissions": {"deny": deny},
        "sandbox": {
            "enabled": true,
            "failIfUnavailable": true,
            "allowUnsandboxedCommands": false,
            // What the user is asked stays as it was: the sandbox only takes away.
            "autoAllowBashIfSandboxed": false,
            "filesystem": {"denyRead": unseen, "allowWrite": writes,
                "denyWrite": [absolute(accounts)]},
            // Every site, as quantika-cli's data comes from many, and every Unix socket, as the
            // app's own, for `quantika-cli app`, can't be let through alone on Linux.
            "network": {"allowedDomains": ["*"], "allowAllUnixSockets": true},
        },
    })
    .to_string()
}

/// What a Claude's commands may write outside its project: Quantika's data, where strategies are
/// built too, and cargo's downloaded crates. Made first: the sandbox skips one that's missing.
fn writes() -> Vec<PathBuf> {
    let cargo = std::env::var_os("CARGO_HOME").map(PathBuf::from);
    let cargo = cargo.or_else(|| std::env::home_dir().map(|home| home.join(".cargo")));
    let mut writes = vec![quantika_data::shared_home()];
    writes.extend(
        cargo
            .into_iter()
            .flat_map(|cargo| [cargo.join("registry"), cargo.join("git")]),
    );
    writes.extend(std::env::var_os("CARGO_TARGET_DIR").map(PathBuf::from));
    for dir in &writes {
        let _ = std::fs::create_dir_all(dir);
    }
    writes
}

/// The command for `agent` in `root`, with `env` added to what it inherits. With `resume`,
/// it picks up the last session there.
pub fn agent(agent: &Agent, root: &Path, env: &[(String, String)], resume: bool) -> CommandBuilder {
    let mut command = command(agent.program, agent.label, agent.install, root, env);
    command.args(if resume { agent.resume } else { agent.args });
    command
}

/// Claude Code's own folder.
pub fn claude_dir() -> PathBuf {
    std::env::var_os("CLAUDE_CONFIG_DIR")
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::home_dir().map(|home| home.join(".claude")))
        .unwrap_or_else(|| PathBuf::from(".claude"))
}

/// `root` as Claude Code names its folder of conversations: every character but ASCII letters
/// and digits made a `-`.
pub fn folder_name(root: &Path) -> String {
    (root.to_string_lossy().chars())
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

/// Where Claude Code, with its folder at `claude_dir`, saves the conversation `id` had in `root`.
pub fn conversation(claude_dir: &Path, root: &Path, id: &str) -> PathBuf {
    let folder = claude_dir.join("projects").join(folder_name(root));
    folder.join(format!("{id}.jsonl"))
}

/// Whether `id` looks like a conversation's id. One read from a file mustn't pass as an option.
pub fn is_id(id: &str) -> bool {
    !id.is_empty() && !id.starts_with('-') && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
}

/// A new random (version 4) UUID, for a conversation's id.
pub fn new_id() -> String {
    use std::hash::{BuildHasher, Hasher};
    // ponytail: std's randomly keyed hasher as the randomness, rather than a crate for it. Each
    // RandomState gets new keys, so ids don't repeat; they aren't secrets.
    let random = || {
        let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        hasher.write_u128(now.map_or(0, |since| since.as_nanos()));
        hasher.finish()
    };
    let (a, b) = (random(), random());
    format!(
        "{:08x}-{:04x}-4{:03x}-{:04x}-{:012x}",
        a >> 32,
        (a >> 16) & 0xffff,
        a & 0xfff,
        (b >> 48) & 0x3fff | 0x8000,
        b & 0xffff_ffff_ffff
    )
}

/// `program` in `root`, or its installer. `env` is added to what it inherits.
fn command(
    program: &str,
    name: &str,
    install: &str,
    root: &Path,
    env: &[(String, String)],
) -> CommandBuilder {
    // Windows' own shell, which finds the scripts npm installs there, and says if there's none.
    let words = match cfg!(windows) {
        true => vec!["cmd", "/D", "/C", program],
        false => vec!["/bin/sh", "-c", LAUNCH, "quantika", program, name, install],
    };
    let mut command = CommandBuilder::from_argv(words.into_iter().map(Into::into).collect());
    command.cwd(root);
    for (key, value) in env {
        command.env(key, value);
    }
    command
}

// Their stand-ins for programs are shell scripts.
#[cfg(all(test, unix))]
#[path = "../tests/unit/claude.rs"]
mod tests;
