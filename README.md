<p align="center">
  <a href="https://quantika.trade">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/brand/logo-dark.svg">
      <img alt="Quantika" src="./assets/brand/logo-light.svg" width="560">
    </picture>
  </a>
</p>

<p align="center"><b>The low-latency engine for algorithmic and agentic trading.</b></p>

<p align="center">
  <a href="https://quantika.trade">Website</a> ·
  <a href="https://quantika.trade/install/">Download</a> ·
  <a href="https://quantika.trade/docs/">Docs</a> ·
  <a href="https://quantika.trade/#lab">Research lab</a> ·
  <a href="./CHANGELOG.md">Changelog</a>
</p>

<p align="center">
  <a href="https://github.com/nexow-ai/quantika/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/nexow-ai/quantika/actions/workflows/ci.yml/badge.svg?branch=main"></a>
  <a href="https://github.com/nexow-ai/quantika/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/nexow-ai/quantika?sort=semver&display_name=tag&color=22863a"></a>
  <a href="./Cargo.toml"><img alt="Rust 1.90+" src="https://img.shields.io/badge/Rust-1.90%2B-CE422B?logo=rust&logoColor=white"></a>
  <a href="https://www.conventionalcommits.org/"><img alt="Conventional Commits" src="https://img.shields.io/badge/Conventional%20Commits-1.0.0-fe5196"></a>
  <a href="./LICENSE"><img alt="License: Apache 2.0" src="https://img.shields.io/badge/License-Apache%202.0-blue"></a>
  <a href="./SECURITY.md"><img alt="Security policy" src="https://img.shields.io/badge/Security-policy-B91C1C"></a>
</p>

Quantika researches, backtests, replays ticks and trades live through **one event loop**, in
Rust, on your own machine. A strategy is a Rust type that sees bars, quotes, trades and fills; the
engine that runs it over ten years of history is the one that runs it against Binance tonight, so
a backtest and a live run cannot disagree about what the strategy would have done. Market making,
multi-asset portfolios, perpetual futures and risk limits share that one set of types, and Claude
Code and eleven other coding agents work in a pane beside the charts.

**[Download Quantika desktop](https://quantika.trade/install/)** for Windows, macOS or Linux, or
build it for your CPU on Linux:

```sh
curl -fsSL https://quantika.trade/install.sh | sh
```

## Contents

- [Features](#features)
- [Performance](#performance)
- [Install](#install)
- [Quick start](#quick-start)
- [The app](#the-app)
- [The terminal app](#the-terminal-app)
- [Venues and data](#venues-and-data)
- [Commands](#commands)
- [On disk](#on-disk)
- [Documentation](#documentation)
- [Repository layout](#repository-layout)
- [Development](#development)
- [License](#license)

## Features

| | |
|---|---|
| **HFT-grade core** | One event loop for backtests, tick replays and live runs. Memory-mapped bar files read zero-copy, fixed-point prices (`i64` × 10⁻⁹), sizes and money (`i128` × 10⁻⁹), nanosecond UTC timestamps, and binaries compiled for the exact CPU they run on. No floats are ever matched, so every run reproduces to the last digit. |
| **Market making** | Strategies see every quote and trade (`on_quote`, `on_trade`), rest limit orders, cancel and requote. The simulator works your limit order like the exchange would: it arrives after the latency you choose, takes the touch if it crosses, otherwise waits behind the size already showing; trades at its price eat the queue ahead, and it fills when its turn comes or the market trades or quotes through it. |
| **Order book and tick data** | Every live run records best bid, best offer and trades as 72-byte records, one file per symbol per UTC day. `backtest --ticks` replays them on your own receive clock, with `--latency-ms`, so a paper run and its replay match fill for fill. `fetch --ticks` adds years of Binance's archived trades to replay. |
| **Quant research** | Fifteen metrics on every run: `total_return`, `cagr`, `volatility`, `sharpe`, `sortino`, `max_drawdown` and its length in days, `calmar`, `trades`, `win_rate`, `profit_factor`, `exposure`, `turnover`, `fees` and `final_equity`. Every run, its equity curve and its fills are kept in a SQLite catalog. Decisions are made on a bar's close and filled at the next open: there is no look-ahead to opt out of. `sweep` backtests every combination of a strategy's parameters on every core, `walk` tests the best of each training span on the span after it, and `mc` redraws a run's trades at random to show how much of its result was luck. |
| **Portfolio management** | Many instruments in one run: `target_weight` takes each position to a share of equity. One base currency, with instruments priced in others valued through FX rates; shorts and leverage when you allow them. |
| **Risk limits** | Every order is checked before any venue sees it: lot and tick rounding, no price yet, shorting, gross leverage, maximum order value, warm-up. A run trades within its `--budget`, and once equity falls `--max-drawdown` below its best it closes what it holds and stops. A live run refuses an account already holding more than its limits allow. |
| **Live execution** | Binance spot and USDⓈ-M futures, testnet by default, with Ed25519 API keys; Hyperliquid perpetuals; Alpaca and Interactive Brokers US stocks; OANDA FX, metals and CFDs, on a practice account by default. Keys are kept outside every project, which names those it uses, and a project's bots are its live runs, kept by name. `--paper` trades on live prices, `--account Main` in an account of virtual money on every market, and `--mainnet` with real money when you mean it. A run starts from the account's balances and positions, fetches the bars it missed, and reconciles after every reconnect. It runs as a daemon of its own that outlives the terminal app. |
| **Every market** | A library of some 7,400 markets in fourteen categories, from indices, stocks, ETFs and bonds to commodities, futures, options, crypto, crypto futures, crypto options and meme coins, each split by region with its flag. Quotes, daily candles with volume, options chains with their greeks, every country's economic figures and yield curves, this week's economic calendar and the news, all from free sources that need no key. |
| **Derivatives** | Perpetual futures: USDⓈ-M contracts with leverage and shorts, live and in backtests, through the same engine. Options chains from Deribit, Binance and Yahoo with implied volatility and Greeks, by Black-Scholes where a venue gives none, and volatility surfaces in 3D. Accounts of virtual money trade futures, perpetuals, options on shares, indices and coins, and prediction markets, with their margin, settlement, funding and exercise. |
| **Agentic trading** | Claude Code, Codex and ten other coding agents run in a pane, inside your project, beside the charts and runs: they write strategies in its `strategies/` folder, test them and run backtests, and Quantika compiles them as they run. They drive the app itself through `quantika-cli app`, and build its dashboard: ask one for a chart and it writes a widget, a live pane of the project's. Real money still waits for your yes in the app. The repo ships quant skills that teach them the traps: overfitting and the deflated Sharpe ratio, look-ahead and survivorship bias, cost models, position sizing. The `agent` strategy has Claude trade through the engine itself: at each bar it sets each symbol's share of equity, and every answer is cached by its request, so a backtest run again asks nothing twice and comes out the same. |

## Performance

`quantika-cli bench` times the engine on your machine. On an Intel Core i5-11400H laptop, best of
three, 100 instruments × 100,000 bars (10 million events):

| Run | Time | Throughput |
|---|---:|---:|
| Bare replay | 1,698 ms | 5.9 M events/s |
| `sma_cross` backtest, 100 instruments | 3,058 ms | 3.3 M events/s |

## Install

The latest release has Quantika desktop for each system, with `quantika-cli`, the terminal app, in it:

| System | Download |
|---|---|
| Windows 10 or 11 | [`Quantika-windows-setup.exe`](https://github.com/nexow-ai/quantika/releases/latest/download/Quantika-windows-setup.exe) |
| macOS 11 or newer, Apple silicon | [`Quantika-mac-apple-silicon.dmg`](https://github.com/nexow-ai/quantika/releases/latest/download/Quantika-mac-apple-silicon.dmg) |
| macOS 11 or newer, Intel | [`Quantika-mac-intel.dmg`](https://github.com/nexow-ai/quantika/releases/latest/download/Quantika-mac-intel.dmg) |
| Linux, 64-bit, glibc 2.35 or newer | [`Quantika-linux.AppImage`](https://github.com/nexow-ai/quantika/releases/latest/download/Quantika-linux.AppImage) |

They aren't signed with a paid certificate yet, so Windows and macOS ask the first time:
[the download page](https://quantika.trade/install/) has what to click. On Linux, make the file
executable and open it: it puts Quantika in `~/.local/share/quantika/bin` and in your menu.

On Linux, one line builds the latest release for your CPU, installing Rust with rustup first if
you need it (it asks before doing so). Run it again to update.

```sh
curl -fsSL https://quantika.trade/install.sh | sh
```

The installer is [`install.sh`](./install.sh), about a hundred lines of POSIX shell; read it first
if you like. It checks for `git`, `make`, `curl` and a C compiler (SQLite is built from source) and
WebKitGTK's build files (`libwebkit2gtk-4.1-dev` on Debian and Ubuntu), which draw the window,
clones the latest release tag into `~/quantika` (`QUANTIKA_SRC` picks another folder), and runs
`make install`. It never touches a checkout with changes of your own.

By hand, with Rust 1.90 or newer:

```sh
git clone https://github.com/nexow-ai/quantika && cd quantika
make install    # quantika-cli and quantika into ~/.cargo/bin, with a menu entry and its icon
```

These are built for the CPU they are built on (`target-cpu=native` in
[`.cargo/config.toml`](./.cargo/config.toml)), so build on the machine that runs them.

## Quick start

```sh
quantika-cli fetch SPY QQQ                                   # daily bars from Yahoo, into the catalog
quantika-cli backtest sma_cross --symbols SPY,QQQ fast=20 slow=100
quantika-cli fetch binance:BTCUSDT --interval 1h --from 2024-01-01
quantika-cli backtest sma_cross --symbols binance:BTCUSDT --interval 1h --fee-bps 10
quantika-cli sweep sma_cross --symbols SPY,QQQ fast=5..50:5 slow=50..300:25   # every combination
quantika-cli walk sma_cross --symbols SPY,QQQ fast=5..50:5 slow=50..300:25 --train 3y --test 1y
quantika-cli mc sma_cross --symbols SPY,QQQ fast=20 slow=100                  # how much was luck
quantika-cli live sma_cross --symbols binance:BTCUSDT --interval 1m --paper --budget 5000 --max-drawdown 500
quantika-cli live sma_cross --symbols AAPL,MSFT --interval 1h --account Main  # with virtual money
quantika-cli library stocks --region JP                      # Japan's largest stocks, of 7,400 markets
quantika-cli options SPY                                     # its expiries, implied volatility and open interest
quantika                                                     # the app: the glass screen
quantika-cli                                                 # the terminal app
```

## The app

`quantika`, or its icon, opens one full screen: a chart that compares markets as lines from the same
start, every tool in panels you open and drag around it, and Kwami, who charts, opens tools and
prepares orders as you speak or type. Nothing is sent until you say yes. It has a window of its
own, drawn by the system's web engine.
[More about it](./docs/app.md#the-glass-screen).

## The terminal app

`quantika-cli` opens a project folder on one pane, which you split as you like: `Alt+Shift+` an
arrow splits the focused pane that way, and asks what the new one shows. `Alt+T` asks again for the
pane you're on. Drag the gap between two to resize, or use `Ctrl+Shift+` an arrow; `Alt+` an arrow,
`Alt+1…9` or a click goes to another pane; `Alt+Z` zooms one; `Alt+W` closes it and `Alt+Shift+T`
reopens it. `Alt+M` moves the focused pane: each arrow swaps it with the one on that side, and `R`
turns its split between side by side and stacked. Dragging a pane's title onto another swaps the
two. The layout is kept with the project and comes back when you reopen it.

A project has as many of these screens as you like, by name on the top row: `+` or `Ctrl+Shift+T`
adds a ready-made one (Trade, Crypto, Rates & Macro, Quant Lab…) or an empty one, `Ctrl+Tab` and
`Ctrl+1…9` go between them, and a right click on one renames it, copies it, puts it back as it was,
closes it or saves it to share. The ones you don't see go on running their agents.

It doesn't start empty: seven example projects come with it, made in your projects folder's
`Examples` the first time, each a dashboard full of data: **World Markets**, **Crypto Desk**,
**Options & Volatility**, **Rates & Macro**, **Meme Coins**, **FX & Commodities** and **Quant
Lab**, where Claude Code sits beside a sweep in 3D and its Monte Carlo. Each has prompts to try in
its `AGENTS.md`. A project you start opens on the markets, a chart and the news.

All that a pane can show is on a bar on the right, in sections: a click on one's icon opens its
panel, and a card in it opens beside the pane you're on, or where you drag it. `«` has the panel
stay open. A pane shows one of these:

| Pane | What it shows |
|---|---|
| Chart | A symbol's price in candles, Heikin-Ashi, bars or a line, on a log scale if you like, 1-minute bars to weekly, in real pixels where the terminal draws pictures: `[`/`]` change the timeframe, `c` the style, `i` adds indicators (Bollinger, VWAP, Donchian, supertrend, volume profile, MACD, stochastic, ADX), `l` draws a low-pass filter, `!` sets an alert; drag it back in time and it fetches older bars |
| Watchlist | Live prices of the symbols you follow |
| Markets | Every market in the library by category and region, with flags: a list with sparklines, a heat map of returns over a day to a year, or a map sized by market value or trading |
| Surface | Implied volatility by strike and expiry, or a yield curve's history, in 3D: arrows turn it, space spins it |
| Options | An options chain: calls and puts by strike with implied volatility and Greeks, and the smile |
| Economy | Every country's rate, inflation, unemployment, 10-year yield, house prices and growth, colored by column, and yield curves now, a month and a year ago |
| Calendar | This week's economic releases by day, with their impact, forecast and the time to the next |
| News | The headlines of the world, a country or crypto |
| Globe | The Earth, each country the color of its stock market's move today, with wars, reports read from the news, disasters, straits, travel warnings and the odds of what's asked of a country standing on it as columns: Enter charts a market one touches, or the odds, `n` shows its news, `o` its source, `c` its country's page and `b` asks Claude Code for today's brief in `briefs/DATE.md`, every line sourced and dated |
| Country | A country on one page: its travel warning, deaths, stock market and currency today, figures, yields, this week's releases, odds, headlines and what it trades. Enter charts a line's market or opens its story, `]` and `[` go to the next country |
| Signals | What a group's markets did lately, from their daily bars: moving-average crosses, RSI extremes, 52-week highs and lows, stretches, volume spikes and turns |
| Tape | A symbol's live quotes and trades |
| Correlation | How the watchlist's symbols, or a library group's, moved together |
| Basket | A basket's index, and each member's weight, drift, move, share of the move and correlation |
| Charts | A grid of charts of the watchlist, a basket or a kind of a country's markets |
| Strategies | Quantika's and the project's, ready to backtest |
| Data | The bars in the catalog, and the venues they come from |
| Backtest | A run's metrics, its prices with every fill, its equity, drawdown and fills |
| Replay | A run, a chart, or the past you trade in, unfolding bar by bar |
| Sweep map | Every mix of two of a strategy's parameters, as a heat map or a surface in 3D |
| Monte Carlo | How much of a backtest was luck: its trades redrawn into many paths |
| Runs | Every backtest, to sort and compare |
| Live | The live run: its account, orders and log, and the project's bots |
| Alerts | Prices to be told of, on screen and as a desktop notice |
| Order | Buy or sell any market with virtual money: market, limit, stop and trailing orders, sized in units, money or risk, with a stop loss and a target. It says what the order does to your cash and margin before you send it. `F2` opens it from any pane |
| Account | An account of virtual money that trades every market: its value beside the S&P 500's, margin, positions, orders, fills and statement, its return each month and the records of every account you had, with keys to close, reverse, protect and convert. An OANDA account's positions and orders too |
| Portfolio | What your accounts of virtual money hold, and those the project connects, venue by venue, read only |
| WhatsApp | Your WhatsApp chats, read and written here once your phone links Quantika by the QR code it shows: search them, start one with a number, see read receipts and reactions, see photos, stickers and video stills in the chat, play voice messages, open documents, send a file by its path or by dropping it on the window, and get a desktop notice for new messages; Ctrl+O twice signs out. It needs Node.js 20 or newer, and speaks WhatsApp Web's protocol through [Baileys](https://github.com/WhiskeySockets/Baileys), an unofficial library; the link and the chats stay in `~/.config/quantika/whatsapp`, which only you open |
| Browser | Any web page or app, drawn by the Chrome, Chromium, Brave or Edge you have, with the mouse and keys: still signed in, on the same page, when the project opens again. Each project keeps its own sign-ins, outside its folder. `F9` opens the page in a Chrome window for what needs one, such as a Google sign-in. It needs the Quantika window or a terminal that draws pictures |
| Email | [email-cli](https://github.com/alexcolls/email-cli) in a pane: addresses of your own with no provider, encrypted between them, and ordinary email through your Gmail or a bridge; read, write and reply. Agents can read the mail at your own addresses, never Gmail, and send one only once you've seen it whole and pressed `y` |
| VPN | [vpn-cli](https://github.com/alexcolls/vpn-cli) in a pane: free, open source and paid VPNs, Proton VPN, Windscribe, AdGuard VPN, Cloudflare WARP, Tailscale, Mullvad, IVPN, NordVPN, ExpressVPN, PIA, VPN Gate's free servers, and your own WireGuard or OpenVPN files, on and off for the whole computer, with the best one picked for you, a kill switch, and where the internet sees you |
| Terminal, Agent | A shell, or a coding agent: Claude Code, Codex, Antigravity CLI, OpenCode, Copilot CLI, Aider, Qwen Code, Cursor CLI, Amp, Crush, Goose or Droid, each in its own pty. Each shows what its agent is doing: ● working, ? waiting on you, ✓ done, ✗ failed. Quantika never sees your agents' credentials |
| Kwami | An AI to write to, drawn as a breathing wire blob in your accent. It answers about markets, your project and Quantika, and works the app for you: it runs quantika-cli's commands, opens and arranges panes, and searches the web. Code, like a strategy or a widget, it hands to a Claude Code pane it opens, where you watch it being made. It uses Claude (Opus 5.6) through `ant auth login` or `ANTHROPIC_API_KEY`, billed to that account. It never types in a terminal, never reads your keys, and real money still waits for your typed yes. Its conversation is kept, readable only by you, in `~/.config/quantika/kwami/`. Ctrl+N starts a new one. To talk with it, add an ElevenLabs key once, `quantika-cli keys set voice --venue elevenlabs` (its secret is the API key, its key a voice ID, or Enter for the default), then press Alt+K in any pane: a chime, you speak, it answers aloud and listens again. Alt+K cuts it off, or stops it listening, and 20 seconds of silence end it. The microphone, on Linux through `parec` or `pw-record`, is closed while it speaks, and the footer says whenever it's open |
| Widget | Charts an agent made for the project, live: see below |
| System | What the machine and Quantika are using |

A new backtest, and a live run's `e` Edit, open a form: the strategy and its parameters, the
symbols, the interval and dates, a live run's mode (Test account, Simulator, Mainnet or one of your
accounts of virtual money) and the rest under More options. Enter runs it once the command line's
own parser takes it, and a mistake stays in the form, under the field it's about.

Under them on that bar are the menus: Keys, Runs (new backtest, live run, all runs to compare, every
past run), Agent (the model and effort new Claude Code panes start with), Skills, Layout, Theme (37
themes, Quantika Pro until another is picked) and Stats (what the project's data holds on disk,
ticks included, and what the machine and Quantika use). The footer has how your account stands, the
watchlist's quotes, and the project's git branch and changes. `F1` lists every command and its keys.
Terminal panes show the git branch after the directory in zsh and bash prompts. [The
app](./docs/app.md) has every pane, key and setting.

### Agents drive it, and build its charts

An agent in a terminal pane, such as Claude Code, can drive the Quantika it runs in with
`quantika-cli app`: `app state` lists the panes, `app screen` shows their text, `app do` runs any
`F1` command, `app open` shows a pane and `app keys` presses keys. Ask it for a chart, a heat map
or a dashboard, and it writes a **widget**: `widgets/NAME.json` names a program of the project's
that prints what to draw, a JSON frame a line, and a pane shows it live. Line, area, candles, bars,
heat map, table, stat, text, 3D surface, SVG and PNG charts are drawn, and a **3D globe**: any
GeoJSON (points standing as columns of their values, paths, areas, at their heights) over a
satellite, street, terrain or night map that zooms from the whole Earth to a city's streets, its
tiles from EOX::Maps with no key and kept on disk. `quantika-cli widget --help` has the format. The first time a project's widgets would run, Quantika asks you; an agent can't
answer for you. An agent can show a web app it's building, `app open browser
'{"url":"http://localhost:3000"}'`, but can't type in a browser pane, which may be signed in to
your accounts.

Anything that trades real money waits for you: a `live --mainnet` run, or a change to a live
OANDA account, asked for in a terminal pane opens a prompt in the app, and runs only once you type
yes there.

### Projects keep their own

A project's folder holds what it's made of: its strategies in `strategies/`, its widgets in
`widgets/`, its bots in `bots/` (live runs kept by name: `b` and `w` in the Live pane, or
`quantika-cli live NAME`), and `quantika.json`, which names the keys it uses. Its data, the
catalog, bars, layout and live run, is in `.quantika/`, which git skips: it starts as a copy of
Quantika's shared data the first time you open the project. Keys never are in the project: they're
kept in `~/.config/quantika/keys`, which only you can read, by `quantika-cli keys set`. Terminal
panes and widgets never see them.

## Venues and data

A symbol names its venue: `SPY` is Yahoo's, `binance:BTCUSDT` Binance spot, and
`binance-usdm:BTCUSDT` its perpetual.

| Venue | Symbols | What it does | Status |
|---|---|---|---|
| Yahoo Finance | `SPY`, `^GSPC`, `EURUSD=X`, `GC=F`… | Stocks, ETFs, indices, bonds, FX and futures in every region: quotes, bars, options chains, search and trending | Live |
| Binance spot | `binance:SYMBOL` | Bars, live feed, orders | Live |
| Binance USDⓈ-M | `binance-usdm:SYMBOL` | Bars, live feed, orders, leverage and shorts | Live |
| Binance options | `binance-options:NAME` | Bars, chains with implied volatility and Greeks | Live |
| Hyperliquid | `hyperliquid:COIN` | Perpetuals: bars, live feed, orders, funding and open interest | Live |
| Deribit | `deribit:NAME` | Perpetuals, futures and options: bars, chains, live trades and order books, the DVOL volatility indices | Live |
| DEX pools | `dex:CHAIN:POOL` | The pools trending on each chain, by GeckoTerminal: bars | Live |
| Alpaca | `alpaca:SYMBOL` | US stocks and ETFs on paper and live accounts: bars, live feed, orders | Live |
| OANDA | `oanda:INSTRUMENT` | FX, metals and CFDs on practice and live accounts: bars, live feed, orders, the Account pane, and every v20 endpoint through `quantika-cli oanda` | Live |
| Interactive Brokers | `ibkr:SYMBOL` | US stocks through TWS or IB Gateway, on paper and live accounts: bars, live feed, orders | Live |

Intervals are `1m`, `5m`, `15m`, `30m`, `1h`, `1d` and `1wk`. Every country's economic figures
are symbols too, `econ:US.CPI`, from the BIS, the OECD and the IMF, and so are government bond
yields, `curve:US10Y`, from nine treasuries and central banks, and prediction markets' odds,
`odds:KXGREENLAND-29` from Kalshi or `odds:SLUG` from Polymarket, and baskets of up to 50 of them,
weighted indexes such as `basket:dollar` or a project's own: charts, `bars` and backtests take
them like any other. The calendar is ForexFactory's, and the news Google's and Yahoo's. What
happens where, `quantika-cli world`, is UCDP's, GDELT's, GDACS's, IMF PortWatch's, the State
Department's and Kalshi's. See
[Data](./docs/data.md).

## Commands

| Command | What it does |
|---|---|
| `quantika-cli [FOLDER]` | The terminal app, in a project folder |
| `fetch SYMBOL… [--interval 1d] [--from YYYY-MM-DD]` | Brings bars into the catalog |
| `fetch SYMBOL… --ticks --from YYYY-MM-DD [--to YYYY-MM-DD]` | Brings a Binance symbol's trades, a day at a time from its archive, to replay with `backtest --ticks` |
| `ls [--json]` | The catalog's series: symbol, interval, bar count, first and last date |
| `fetch --library CATEGORY [--region R] [--interval 1d]` | Brings a library category's daily bars, or a region's, four at a time |
| `bars SYMBOL [--interval 1d] [--from] [--to] [--json]` | A symbol's bars from any venue, printed and not stored: what a widget's program reads |
| `library [CATEGORY] [--region R] [--find TEXT] [--json]` | The markets Quantika knows, by category and region; `library check` says which don't answer |
| `tickers VENUE [--json]` | All a venue trades, the busiest first, with funding and open interest for perpetuals |
| `quote SYMBOL… [--json]`, `search [TEXT] [--region R] [--json]` | Where Yahoo's symbols are now, when that was and whether they trade; symbols by name, or those trending in a country |
| `options SYMBOL [--expiry YYYY-MM-DD] [--json]` | An options chain's expiries, or with `--expiry` its contracts with implied volatility and Greeks |
| `economy [COUNTRY…] [--json]`, `curves [COUNTRY] [--json]` | Every country's latest figures; government bond yields by maturity |
| `calendar [--impact low\|medium\|high] [--region R] [--json]` | This week's economic releases, times in UTC |
| `news [SYMBOL] [--region R] [--find TEXT] [--json]` | The latest business headlines: the world's, a country's, a symbol's or a search's |
| `world [war\|reports\|disasters\|straits\|warnings\|odds] [--json]` | What's happening where: wars, reports read by machine, disasters, ships through the straits, travel warnings and Kalshi's odds of what's asked of a country, with the markets each place touches |
| `country CODE [--json]` | All that's known of a country on one page, each part asked on its own: its travel warning, deaths, markets, figures, yields, releases, odds, headlines and what it trades |
| `strategies [--json]` | Quantika's strategies and the project's, and their parameters |
| `backtest NAME --symbols A,B [options] [param=value…]` | Runs a strategy over stored bars, or with `--ticks` over the ticks live runs recorded, prints its metrics and keeps the run |
| `sweep NAME --symbols A,B [options] param=5,10 param=50..200:50 … [--by sharpe] [--top 20] [--json]` | Backtests every combination of the parameters' values on every core, and lists the best by any metric: see [Tuning one](./docs/strategies.md#tuning-one) |
| `walk NAME --symbols A,B [options] param=… --train 3y --test 1y [--by sharpe]` | Walk-forward: picks the best parameters over each training span, runs them over the span after it, and joins those into one out-of-sample result |
| `mc NAME --symbols A,B [options] [--paths 10000] [--seed 1] [--json]` | Monte Carlo: backtests and keeps the run, then redraws its trades at random into many paths and shows how return and drawdown spread |
| `live NAME --symbols binance:A [options] [--paper \| --mainnet]` | Trades a strategy live until Ctrl+C or SIGTERM: see [Live trading](./docs/live.md). `live BOT` runs one of the project's bots |
| `account [NAME] [--json]`, `account open NAME [--currency EUR] [--cash 100000] [--kind margin\|cash\|challenge] [--from YYYY-MM-DD]` | Accounts of virtual money that trade every market with no commission: value, cash in each currency, margin, positions and orders. With `--from` it trades the past, which `account play [NAME] [1d\|2w\|3m\|YYYY-MM-DD]` moves on. `account list\|performance\|records\|statement\|deposit\|withdraw\|convert\|reset\|end\|agents` do the rest |
| `buy\|sell SYMBOL HOW-MANY [--limit P] [--stop P] [--trail P] [--sl P] [--tp P] [--until DAY] [--as share\|future\|cfd]` | Trades a share, fund, index, future, perpetual, option (`AAPL 345C 2027-02-19`), currency, commodity, coin or question (`odds:KXFED-27DEC-T4.00`) in an account, at the price now or at a limit or stop: `25`, `5000 EUR`, `10%` or `risk 1%`, with a stop loss and take profit such as `--sl 3% --tp 2R` |
| `orders [--all] [cancel ID \| change ID …]`, `close SYMBOL\|--all [--as cfd]` | An account's orders, cancelled or changed while they wait; closing a position or all of them |
| `portfolio [--live] [--json]` | What the accounts the project connects hold, read only: balances, positions and totals per currency |
| `keys [set NAME --venue VENUE \| remove NAME]` | The venues' keys, kept outside every project; a project's `quantika.json` names those it uses |
| `app VERB …` | Drives the Quantika app it runs in, from one of its terminal panes: what an agent uses |
| `widget [check NAME \| --help]` | The project's widgets; `check` runs one until its first frame and says what's wrong with it |
| `tape SYMBOL [--json]` | A symbol's live trades as they happen, until Ctrl+C: Binance's, Hyperliquid's, Deribit's or Alpaca's, and OANDA's prices; `--json` adds Binance's, Hyperliquid's and Deribit's order books, OANDA's price tiers, and what traded lately |
| `oanda [--live] NAME [ARG…] [key=value…] [--body JSON]` | Calls any of OANDA's v20 endpoints and prints its JSON; with no NAME, lists them |
| `bench [--instruments 100] [--bars 100000]` | How fast the engine replays and backtests, best and median of three |
| `--version` | The installed version |

`backtest`'s options, which `live` takes too:

```text
--interval 1d     --from YYYY-MM-DD   --to YYYY-MM-DD
--cash 100000     --base CCY          (the symbols' shared currency, else USD)
--fee-bps 0       --fee-unit 0        --fee-min 0
--slippage TICKS  --leverage 1        --short   --fractional
--budget N        trade with at most N of the equity
--max-drawdown N  close out and stop once equity is N below its best
--ticks  --latency-ms 0              (backtest: replay recorded ticks, filling orders on them)
```

Symbols priced in another currency than `--base` are valued with Yahoo's FX rate, which
`backtest` fetches if the catalog lacks it.

## On disk

Each project keeps its data in its own folder, `.quantika/`, which git skips. The first time the
app opens a project, it starts as a copy of Quantika's shared data, `~/.local/share/quantika`, and
`quantika-cli` uses it in any of the project's folders. `QUANTIKA_HOME` says where instead:

```text
<project>/.quantika/
  catalog.db                         SQLite: instruments, series, runs, fills, watchlist, alerts
  bars/<interval>/<id>.bin           one memory-mapped file per instrument and interval
  ticks/<venue>/<SYMBOL>/<date>.bin  what live runs received, one file per UTC day
  layout.json                        the panes, as they were left
  live.sock, live.log                the project's live run, while one runs
```

The compiled strategies are kept in the shared data, `~/.local/share/quantika/build`, and the
venues' keys in `~/.config/quantika/keys`, outside every project.

| File | Header | Record |
|---|---|---|
| Bars | 64 bytes, `QKBARS01` | 56 bytes: `ts`, `open`, `high`, `low`, `close`, `volume` |
| Ticks | 64 bytes, `QKTICK01` | 72 bytes: `received`, `ts`, `kind`, `price`, `qty`, `ask`, `ask_qty` |

Timestamps are nanoseconds since the epoch, UTC; prices are `i64` × 10⁻⁹ and sizes `i128` × 10⁻⁹.
[Data](./docs/data.md) has the formats in full.

## Documentation

The same documents are on [quantika.trade/docs](https://quantika.trade/docs/).

| Document | Contents |
|---|---|
| [The app](./docs/app.md) | Quantika desktop and the terminal app, projects, the split layout and its keys, every pane, WhatsApp, the footer, themes, alerts, and `quantika-cli app` for agents |
| [Widgets](./docs/widgets.md) | The widget file and its program, every chart type with an example, the 3D globe and its maps |
| [Architecture](./docs/architecture.md) | The crates, the one engine loop, events, the simulated venue, risk, metrics |
| [Data](./docs/data.md) | A project's data and the shared data, the bar and tick file formats, the catalog, the symbols, the library of markets, options, figures, curves, the calendar and news, what `fetch` does per source |
| [Strategies](./docs/strategies.md) | Writing one, registering it, its indicators, testing it, tuning it with sweeps, walk-forward and Monte Carlo |
| [Trading with virtual money](./docs/trading.md) | The accounts that trade every market: margin, how orders fill, interest, dividends, close-outs, and who may trade |
| [Live trading](./docs/live.md) | Testnet, paper and mainnet; keys and a project's connections; bots; OANDA practice and live accounts and the `oanda` command; replaying a run's ticks; the live daemon and its socket |
| [Roadmap](./docs/roadmap.md) | From virtual accounts that trade every market to one margin account over real ones: the stages, the licences, best execution, agents' limits |
| [CONTRIBUTING.md](./CONTRIBUTING.md) | Branches, Conventional Commits, the test lanes, CI, releases |
| [SECURITY.md](./SECURITY.md) | Reporting a vulnerability, and handling exchange keys |
| [CHANGELOG.md](./CHANGELOG.md) | Every version, generated from the commit history |

## Repository layout

```text
crates/
  core/         shared types: fixed-point numbers, time, instruments, bars, orders, fills
  data/         storage (mmap bar files, SQLite catalog) and inbound connectors (Yahoo, the venues)
  engine/       the event loop: replay, simulated venue, portfolio, risk, metrics
  exec/         outbound connectors: live order entry (Binance, Hyperliquid, Alpaca, OANDA, IBKR)
  strategies/   the strategies that ship, and their registry; yours go in your project
  run/          the commands, and building and running a project's own strategies
  cli/          quantika-cli: the terminal app; tests/cli.rs is the end-to-end lane
desktop/        quantika: the app's own window, with the glass screen of quantika-cli in it
site/           quantika.trade: the website, in Astro, built from this repository
docs/           the documentation, also served at quantika.trade/docs
install.sh      the one-line installer, served at quantika.trade/install.sh
```

## Development

```sh
make check   # format, clippy, rustdoc, unit and end-to-end tests: the CI gate
make hooks   # Conventional Commit messages, and no pushes straight to main
```

Every merge to `main` is released: semantic-release reads the Conventional Commits since the
last tag, bumps the version in `Cargo.toml`, writes [CHANGELOG.md](./CHANGELOG.md) and publishes
a GitHub Release. [CONTRIBUTING.md](./CONTRIBUTING.md) has the test lanes, the CI checks and the
release flow in full.

The website lives in [`site/`](./site/): `npm run dev` serves it, `npm run deploy` publishes it.
It reads its facts (the version, venues, agents, metrics) from the Rust code at build time, so it
fails to build rather than drift from it.

## License

[Apache License 2.0](./LICENSE). Quantika is software, not investment advice; trading carries
risk of loss.
