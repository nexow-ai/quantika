# Security policy

Quantika places real orders with real money when it is asked to, so a flaw in it can cost more
than data. Contribution rules live in [CONTRIBUTING.md](./CONTRIBUTING.md).

## Reporting a vulnerability

**Do not open a public issue or pull request for a security problem.**

Report it privately through
[GitHub Security Advisories](https://github.com/nexow-ai/quantika/security/advisories/new), or
contact the repository owner ([@alexcolls](https://github.com/alexcolls)) directly. Please include:

- what the issue is and which part it affects (order entry, a connector, the live socket, the
  catalog, CI);
- reproduction steps or a proof of concept;
- the impact you believe it has, and any suggested fix.

Expect an acknowledgement within a few days. Please give a reasonable window to ship a fix before
discussing the issue anywhere else.

## Supported versions

Only the latest release on `main` gets fixes. See [Releases](./CONTRIBUTING.md#releases).

## Exchange keys

`quantika-cli keys set` keeps a venue's keys in `~/.config/quantika/keys`, outside every project:
its folders only you can open, its files only you can read. It asks for a secret without showing
it, and `quantika-cli keys` lists names and venues, never a secret. A project's `quantika.json`
names the keys it uses and holds no secret, so it's safe to commit. The live keys go only to
`live --mainnet` and `portfolio --live`.

Binance's live runs read two environment variables, which those keys fill, or which you set
yourself:

| Variable | What it is |
|---|---|
| `QUANTIKA_BINANCE_KEY` | The API key Binance gave you for your Ed25519 public key |
| `QUANTIKA_BINANCE_SECRET_FILE` | The path of the matching Ed25519 private key, PKCS#8 PEM |

- The private key never needs to leave your machine: Binance is given only the public half.
  Make one with `openssl genpkey -algorithm ed25519 -out binance.pem`, register the output of
  `openssl pkey -in binance.pem -pubout`, and keep the file outside the repository, readable
  only by you (`chmod 600`).
- Start on the testnet, which is the default and trades no real money. Its keys are separate from
  mainnet's: spot's come from [testnet.binance.vision](https://testnet.binance.vision), USDⓈ-M
  futures' from [testnet.binancefuture.com](https://testnet.binancefuture.com). `--paper` needs
  no key at all.
- `--mainnet` trades real money. The app asks you to type `yes` before it starts one, and so does
  a `--mainnet` run started in one of its terminal panes, by you or by an agent.
- On Binance, give a mainnet key the least it needs: trading on, withdrawals off, and restricted
  to your IP address.
- Never commit a key, and never paste one into an issue, a pull request or a log you share.
  `live.log` records what a run said, not its keys.

If you believe a key has been exposed, delete it on Binance first, then report it.

## Coding agents

The terminal app's panes run Claude Code, Codex and other coding agents unmodified, each in its
own terminal, as if typed in a shell. They sign in with their own logins; Quantika never sees or
stores those credentials. An agent there can run anything your shell can, so give it the
permissions you would give a shell. Two things are kept from it:

- Its shell has none of the keys a project's connections put in Quantika's environment. A
  `quantika-cli` it runs reads them from the project, as yours would; and since it runs as you,
  it could read the key files too. This keeps secrets out of shells, logs and widget programs.
- What trades real money waits for you: `live --mainnet` and changes to a live OANDA account,
  asked for from one of the app's terminals, open a prompt in the app that only you can answer.
  `quantika-cli app`, which agents use to drive the app, can't type into it.

The VPN pane runs [vpn-cli](https://github.com/alexcolls/vpn-cli), and its installer only once you say
yes. vpn-cli drives each VPN's own official program; what they ask, `sudo`'s password among it, goes
to them in the pane's terminal, and Quantika keeps none of it. Only your keys turn a VPN on or off:
`quantika-cli app` can open the pane but can't type into it, and a widget's frame can't open it.
`quantika-cli vpn connect` and `disconnect`, for agents and Kwami, only open a pane that shows the
command and runs it once you press `y` there. A Claude pane can't see the folders where vpn-cli and
[email-cli](https://github.com/alexcolls/email-cli) keep private keys. The other coding agents have no
such sandbox: like anything you run in a shell, they could run `vpn` or `email` themselves, without that
question.

The Email pane runs email-cli, and its installer only once you say yes. Agents and Kwami don't see
the pane, nor your Gmail. `quantika-cli email` lets them list and read the mail at your own
addresses, which goes to their AI provider like anything else they read. Anyone can write to those
addresses, so a message may try to give an agent orders. The agent is told the text is data, which
doesn't stop every agent, so `send` and `reply` only open a pane with the whole mail and who it goes
to, and nothing leaves until you press `y` there. Characters that wouldn't show are refused.

A project's widgets run its programs, and a cloned project's could be anyone's: the first time a
project's widgets would run, the app asks you, and keeps your answer outside the project.

## Local data

Each project keeps its data in its own `.quantika/` folder (or `$QUANTIKA_HOME`): the catalog,
the bar files, its layout, `live.log`, and `live.sock`, the socket its live run is served on.
Anyone who can open that socket can watch the run and stop it, so the project should be yours
alone, as a home directory's is. Quantika's shared data, which new projects start from, and its
compiled strategies, are in `~/.local/share/quantika`; its settings, and the venues' keys, in
`~/.config/quantika/`. The app's socket for agents, `quantika-cli app`'s, is in
`$XDG_RUNTIME_DIR/quantika`, a folder only you can open.

## Dependencies

`Cargo.lock` is committed and every build uses it (`--locked`). CI checks it against the RustSec
advisory database on every pull request (`make audit`), and Dependabot proposes updates weekly.
