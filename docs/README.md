# Quantika documentation

The [README](../README.md) is the tour: what Quantika is, how to install it, the commands. These
pages go into how it works.

| Document | Read it when you want to know |
|---|---|
| [The app](./app.md) | How to use the terminal app and its window: projects and the projects folder, the split layout and its keys, every kind of pane, WhatsApp, the footer, themes and backgrounds, alerts, and how agents drive it |
| [Widgets](./widgets.md) | How to write a project's widget: its file, the program that prints its frames, every chart type with an example, and the 3D globe |
| [Architecture](./architecture.md) | How the crates fit together, how one engine loop runs backtests and live runs, how orders fill, what the metrics mean |
| [Data](./data.md) | Where data lives, the bar and tick file formats, the catalog's tables, what `fetch` does for each source |
| [Strategies](./strategies.md) | How to write a strategy, register it, test it, and tune its parameters without fooling yourself |
| [Trading with virtual money](./trading.md) | How the accounts of virtual money work: what trades and on how much margin, when each kind of order fills, interest, dividends, close-outs, and who may trade |
| [Live trading](./live.md) | How a strategy trades on the testnet, on paper, in an account of virtual money or on mainnet, where keys are kept and how a project names them, its bots, how to replay a run's ticks, and how the live daemon and the app talk |
| [Roadmap](./roadmap.md) | Where Quantika is going: a platform that trades every market, from virtual accounts to one margin account, and what each stage takes |

For working on Quantika itself — branches, commits, the test lanes, CI and releases — see
[CONTRIBUTING.md](../CONTRIBUTING.md). For keys and vulnerability reports, see
[SECURITY.md](../SECURITY.md).

Each crate's API is documented in its source; `cargo doc --workspace --no-deps --open` renders it.
