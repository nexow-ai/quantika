# The app

`quantika` opens [the glass screen](#the-glass-screen): a chart that compares markets, every tool in
panels around it, and Kwami to trade by voice.

Its terminal version is `quantika-cli` with no command: your projects on the left, and the one shown
with its screens on the top row, each in panes you split as you like, showing a chart, a list, a
run, a live account, a shell or a coding agent. `quantika --terminal` is the same in a window of its
own. Both versions share your projects, accounts and data. Everything below but the glass screen is
about the terminal version, in both, except where it says the window.

## The window and the terminal

```sh
quantika-cli [FOLDER]          # the terminal version, in any terminal
quantika --terminal [FOLDER]   # the same, in its own window, with many projects open
```

`quantika-cli` needs a terminal. Started in a folder, it opens that folder as a project. Started
with no folder from the home folder or `/`, as a desktop icon starts it, it opens the project you
worked in last, or else the welcome.

`quantika --terminal` is a window that runs a `quantika-cli` in a pty for each project, drawn with
OpenGL; it links none of Quantika's other crates. A second one hands its folder to the one already
running, which opens it in a new window. The window keeps its projects in
`~/.config/quantika/window.json` and reopens them the next time it starts with no folder, as from a
right click on Quantika's icon. It opens with a short intro and its sound, unless `config.json` has
`"intro": false`.

Charts, surfaces, globes and pictures are drawn in real pixels in the Quantika window, kitty,
iTerm2 and terminals that take sixel, and in half blocks elsewhere.

### The window's keys

| Keys | What they do |
|---|---|
| `AltGr` held with `↑` or `↓` | The previous or next project |
| `Ctrl+Shift+1…9` | The project with that number, 9 the last |
| `AltGr` held with `←` or `→` | The previous or next screen, as [`Ctrl+Tab`](#screens) goes |
| `AltGr` tapped, then `1…9` | The screen with that number, as `Ctrl+1…9` |
| `Ctrl+=`, `Ctrl+-`, `Ctrl+0` | Larger text, smaller text, its own size |
| `Ctrl+Shift+V`, `Shift+Insert` | Paste |
| `Alt+Enter` | Full screen, and back to a smaller window |
| `Ctrl+Q` | Quits, asking whether to quit this project or all of them when there are others |

A file dropped on the window pastes its path, as in a terminal. Closing the window from the desktop
asks first, as `Ctrl+Q` does; asked twice, it closes.

## The glass screen

`quantika [FOLDER]`, or its icon, opens it: a chart of markets as lines from the same start, with
tools in panels around it, your accounts of virtual money, and Kwami's bar at the top. It needs a
Chrome, Chromium, Brave or Edge, and without one the terminal version opens.

With no folder it opens the project it had last, and the first time ever, makes one. There's one
such screen at a time: started again, it comes to the front, and opens the folder it's given. The
buttons at the top right take it from full screen to a window and back, which it keeps, and quit it,
as `Ctrl+Q` does: it asks first if a program runs in its panels. `quantika-cli glass [FOLDER]` is the
same from a script, and `--window` opens it in a window that time.

- **Tools.** The icons on the left open and close them, and the last one lists every tool. Each opens
  beside the chart, or in its place as a tab. Drag one by its head to another side, or an edge to
  resize it. What's open, where and how big is kept.
- **Order Book and Tape.** What rests at each price, and each trade as it comes, of the chart's first
  market: a coin on its exchange, or the Hyperliquid perpetual of a share, metal, oil, currency or
  index, which trades day and night and has a price of its own. A click on a price in the book puts it
  in the order panel.
- **Markets.** Every market Quantika knows, by kind and country, with its day: chart it, compare it,
  trade it, or put it on the watchlist with its star.
- **The world.** The World board has the main exchanges by their clocks and every kind of market.
  Economy has a figure of every country with its history, and the curves of yields. Country has all
  that's known of one, News where from you like, and Calendar the week's releases, what's expected of
  each and how long to the next.
- **The globe.** Each country by its stock market's day, with the wars, disasters, straits, travel
  warnings and odds you pick. Drag it, roll to zoom, and click an event for the markets it touches,
  or a country for all that's known of it. It can be a flat map too.
- **Options.** A chain with the odds of each strike, how far the market thinks the price goes by
  then, and of the contract you click what it would make, its greeks, and buttons to buy and sell it.
  Surface has the volatility of any options, or a country's yields, in 3D or as lines.
- **Order flow.** The Order Surface draws the book second by second, with the big trades on it, and
  the Trade Surface what was sold and bought at each price of each bar.
- **Strategies.** Backtest, Sweep, Monte Carlo and Live share one form: a strategy, its markets, its
  bars and its parameters, so one goes on from another. A backtest gets the past it lacks, and
  shows its equity beside holding the same markets, its falls, its trades on the price and each
  month. The Sweep map tries every mix of parameters, as a map or in 3D, and walks forward to check
  the best on months it wasn't picked on. Runs compares those kept, Data keeps the past of any
  market, and Replay plays it a bar at a time, to watch a run or to practise buying and selling.
- **Live.** Starts a strategy on the simulator, in a virtual account, on an exchange's test network
  or with real money, which needs a budget, a loss to stop at and your tap. It goes on when Quantika
  closes, and one started from a terminal shows here too.
- **Agents and terminals.** Agent has one box: say what to do, and Claude Code starts on it in the
  project, or pick another coding agent. Each has a tab that says whether it works or waits for you,
  and Terminal has your shells the same way.
- **Mail, chats and the VPN.** Email has your inbox, and shows how a mail goes before it's sent.
  WhatsApp has your chats, with photos, files and voice messages. VPN connects the best one, or the
  one you pick, and checks it for leaks. An agent may read your mail and
  see which VPN is on, but what it wants sent or connected waits for your tap.
- **The web, and your own charts.** Browser is a Chrome of the project's own, with its sign-ins kept.
  What it can't do, such as Google's sign-in, opens in a Chrome window from its menu. Widget runs the
  project's [widgets](widgets.md) once you trust it, and has an agent write a new one.
- **Projects and accounts.** Projects makes, opens, copies, renames and archives them. Opening one
  closes the programs in the panels, and asks first. Broker accounts shows what yours hold at
  Binance, Hyperliquid, Alpaca and OANDA, the test ones or the real ones, and only reads them.
  System has what the computer and Quantika use, second by second.
- **Look closer.** Charts puts a group of markets side by side, your positions or a basket too.
  Signals shows which did something lately, Correlation which move together, and Basket what each
  member did for it. A click in any of them charts a market, and Shift-click compares it.
- **Alerts.** Set one in the panel, or right-click the chart at a price, which has orders there too.
  You're told on the screen and the desktop while a Quantika runs.
- **Compare.** The lines are each market's change over the range at the top left. A click in the
  watchlist charts a market, and Shift-click adds it beside those there, as the + does. The pointer
  shows what each had done by then.
- **Trade.** The order panel trades the chart's first market: at the market, at a limit or at a
  stop, with a stop loss and a target, which an order that only closes what you hold leaves out. It works out the size, the risk and the gain as you type, and
  shows them on the chart. An order goes only once you confirm it. The portfolio has your positions,
  to protect with a stop, reverse or close, the orders that wait, and those you sent.
- **Talk.** Click Kwami, or press Space, and speak; or just type, which finds markets and tools too.
  `Ctrl+K` goes there from anywhere, and `Ctrl+Shift+K` from a terminal.
  It compares markets, opens tools, sets alerts, prepares orders and closes positions, and answers from the news,
  the data and your backtests. Ask it to try a strategy, and the run shows in Backtest. It sends nothing itself: the app takes your yes or no, by touch or
  aloud, and an order that isn't answered in a minute and a half is dropped. Voice needs the same
  ElevenLabs key as Kwami's pane.
- **Real money** goes only with a touch. A spoken yes isn't enough.

## Projects

### The bar on the left

Your projects are on the left of any screen of 110 columns or more: the open ones first, then the
ones you worked in last and the rest of your projects folder. Thin, the bar has their initials, and
over an open one's its number and what its agents are doing, with the
[marks](#terminals-and-coding-agents) their panes have: `?2` is two that wait on you. `»`, at the
bottom, makes it wide, with their names, and `«` thin again, in every project.

A click goes to a project, or opens it. A drag moves an open one, a middle click closes it, and a
right click opens its menu: new, reopen, duplicate, rename and close, and for the project shown its
folder too, in a shell, in the file manager or as a path to copy. The `+` opens the welcome, for a
new project or any folder. The footer says where the project under the mouse is. `Alt+E` lists them
all, to filter by typing, on a narrower screen too.

In the window, each open project is a `quantika-cli` of its own: its terminals, agents, live run and
accounts go on while another is in front, and its alerts still tell you. Its panes get nothing new
until it's back, but for WhatsApp's, which tells of new messages. In a terminal there's one at a
time: opening another closes this one, asking first if it runs a terminal or an agent.

### The welcome and the projects folder

The welcome lists the projects you worked in last, those in your projects folder, the example
projects, and the git repositories found up to three folders deep in your home folder. Typing
filters the list; a path that starts at `/` or `~/` lists the folders in it, and `Tab` puts the
selected folder's path in the field, to go on into it. `Enter` opens the selected folder. A name
that isn't a folder yet starts a new project of that name in the projects folder. `Alt+O` brings
the welcome back from a project.

The first time, the welcome asks where your projects go, suggesting `quantika` in your documents
folder (`~/Documents/quantika`, or what your desktop calls that folder in your language).
`Ctrl+P` changes it later. Seven example projects are made in its `Examples` folder then, and
World Markets opens: see the [README](../README.md#the-terminal-app). An example you delete stays
deleted; the welcome lists it grayed out, and `Enter` twice on it makes it again.

A new project starts with a `strategies/` folder, an `AGENTS.md` that tells the coding agents
working in it where its code goes and how to drive the app, and a `CLAUDE.md` that points Claude
Code to it. It opens on the markets, a chart of the S&P 500 and the world's news.

The Project menu, behind the version at the end of the footer, goes to a project too: the recent
ones, another folder through the welcome, and in the window a new tab or window. Its first row,
`Switch from a shell`, opens a
shell: `cd` somewhere, then `Ctrl+O` opens that folder as the project, and `Esc` closes the shell.
It also opens the project in the file manager and copies its path.

### What a project holds

| In the project's folder | What it is |
|---|---|
| `strategies/` | Its strategies, one Rust file each: see [Strategies](./strategies.md) |
| `widgets/` | Its widgets: see [Widgets](./widgets.md) |
| `bots/` | Its live runs kept by name: see [Bots](./live.md#bots) |
| `quantika.json` | The names of the keys it uses, safe to commit: see [Live trading](./live.md#kept-by-quantika-named-by-the-project) |
| `AGENTS.md`, `CLAUDE.md` | What its coding agents read |
| `.quantika/` | Its data, which git skips: the catalog, bars, ticks, `layout.json`, and the live run's `live.sock` and `live.log` ([Data](./data.md#where-it-lives)) |

Some things are kept outside every project: the app's settings in `~/.config/quantika/config.json`
(the theme, accent, background, opacity, the Claude model and effort, the projects folder, and the
projects whose widgets you let run), the window's tabs in `window.json` beside it, the venues'
keys in `~/.config/quantika/keys`, WhatsApp in `~/.config/quantika/whatsapp`, the browser's sign-ins in
`~/.config/quantika/browser`, and the shared data,
compiled strategies and map tiles in `~/.local/share/quantika`. `XDG_CONFIG_HOME` and
`XDG_DATA_HOME` move them.

## Screens

A project has as many screens as you like, each a layout of panes with a name: one to trade, one
to watch the world, one for your agents. They're on the top row, the one shown lit, each with what
its agents are doing, and at its right is the project's name, unless the bar on the left has it. The
others go on unseen, their terminals and agents running.

A click shows a screen, a drag moves it to another place, a middle click closes it, and a right
click opens its menu. The `+` after them adds one: a desk of the gallery's (Trade, Portfolio,
Overview, Crypto, Equities, Rates & Macro, FX & Commodities, World, Order Flow, Quant Lab, Risk,
Bots, Research), one of your templates, an empty one, or one that somebody shared with you as a file.

**Home** is the first screen of every project, and the same in each: the [World
board](#markets-and-charts), the US stocks as a map by their day, what moved most among them, the
globe, the world's news and this week's calendar. Change it as any screen, and the other projects
show it as you left it when you go back to them; "Put back as it was" brings back the one above. It
stays first, and can't be closed or renamed. A screen of yours that was called Home is Home 2.

| Keys | What they do |
|---|---|
| `Ctrl+Tab`, `Ctrl+PgDn` | The next screen |
| `Ctrl+Shift+Tab`, `Ctrl+PgUp` | The previous screen |
| `Ctrl+1…9` | The screen with that number, 9 the last |
| `Alt+D` | Lists the project's screens and what it can add, to filter by typing |
| `Ctrl+Shift+T` | A new screen |
| `Alt+R` | Renames the screen |
| `Ctrl+Shift+D` | Duplicates it: the same charts, and new terminals and agents |
| `Ctrl+Shift+W` | Closes it, asking first if it runs a terminal or an agent |
| `Ctrl+Shift+R` | Reopens the screen closed last, where it was |

Its menu also puts a screen named as a desk or a template back as that is (what you had is then the
screen closed last), keeps it as a template, for any project, and saves it to a file to share. A
template or a file brings none of what its terminals and agents were doing.

## The layout

A new project opens on Home, with the Trade and Portfolio desks beside it, and an empty screen on one
pane, which you split as you like.
Each pane's first row is its header, with its number and title. The focused one has a line in the
accent over it, and at its right what the pane's keys do, which a click runs too; what doesn't fit
is behind its `…`.

### The bar on the right

All that a pane can show is on the right of any screen of 110 columns or more, in sections: Markets,
Crypto, Macro, Research, Trading, Agents, and Apps & widgets. Each has an icon, and a click on it
opens a panel over the panes, with a card for every [kind of pane](#panes), tool and widget of the
project, from that section on. A click on a card opens it beside the focused pane, or in it when
it's empty. Dragged out, a card goes where you drop it: near a side of a pane it opens there, in
half of its room, and further in it takes its place, but for a terminal's or an agent's, which only
make room. The outline shows where.

Under them are the menus: the focused pane's keys, runs, agents, skills, the layout, the theme and
stats. The footer says what the icon under the mouse is.

`«`, at the bottom, has the panel stay open beside the panes, in every project, on screens of 150
columns or more. `»` leaves only the icons.

### Choosing what a pane shows

`Alt+Shift+` an arrow splits the focused pane that way, and the same panel asks "What should this
pane show?". Type to filter the cards, by name or else by what they're for, best first; the arrows
move, `Tab` goes to the next section, `Enter` picks, and `Esc` closes the pane just split off.
`Alt+T` asks again for the focused pane. A screen too narrow for the bar has the cards in the
middle.

### Keys

These are the app's own keys, as `F1` lists them.

| Keys | What they do |
|---|---|
| `Alt+Shift+→`, `↓`, `←`, `↑` | Splits the focused pane: a new pane on that side |
| `Alt+T` | Chooses what the focused pane shows |
| `Alt+Z` | Zooms the focused pane, or back |
| `Alt+M` | Moves the focused pane: the arrows swap it with the pane on that side, `R` turns its split between side by side and stacked, and `Enter` or `Esc` ends it |
| `Alt+W` | Closes the focused pane |
| `Alt+Shift+T` | Reopens the pane closed last |
| `Alt+Shift+D` | Duplicates the focused pane |
| `Alt+Shift+R` | Renames the focused pane |
| `Alt+→`, `←`, `↑`, `↓` | Goes to the pane on that side |
| `Alt+1…9` | Goes to the pane with that number |
| `Alt+PgUp`, `Alt+PgDn` | The previous or next pane |
| `Alt+Home`, `Alt+End` | The first or last pane |
| `Ctrl+Shift+→`, `←`, `↑`, `↓` | Resizes the focused pane that way |
| `Alt+O` | Opens another folder: the welcome |
| `F1` | Every command, to filter by typing and run with `Enter` |
| `F2` | An order for the market in the focused pane: see [Trading](#trading). In Kwami, its controls |
| `Ctrl+Q` | Quits |

With the mouse, a click focuses a pane, dragging the gap between two side by side resizes them, and
so does dragging the lower one's header, beside its title, between two stacked. Dragging a pane's
title onto another swaps the two, a double click on a title renames it, and a right click on it
opens its menu: show something else, split, move, zoom, duplicate, rename, reopen and close.
A right click anywhere else in a pane opens its whole menu: for the market it shows, a chart, its
order book where it has one, an alert, the watchlist and an order, then finding another market,
the pane's own keys, and its title's rows. A Browser pane's page has right clicks of its own.

`Alt+Shift+T` brings back the panes closed, the last first, up to 50: a Claude Code with its
conversation, a terminal in its folder. `Alt+Shift+D` opens a pane like the focused one: the same
chart, to see it at another timeframe, or the same program, a terminal in the same folder or a
Claude Code with a new conversation.

The Layout menu has the splits, zoom and move, and two layouts with no keys: even
sizes for every pane, and classic three panes, with the lists, the programs and the rest in
columns. In the window it also has full screen, whether full screen covers the desktop's bars
(on by default; off, the window fills the screen up to them), and the window's opacity, from 40%
to 100% (the default). The window draws the theme picked in the Theme menu, Quantika Pro until then:
solid, with no wallpaper. Its text is in Inter, with figures that line up, and terminals and
programs keep their own type. A pane's actions are buttons in its header, and the footer says the
key of the one under the mouse; in any other terminal their keys show beside their names.

### Saved per project

The layout is saved in the project's `.quantika/layout.json` as it changes, and comes back when you
open the project again: the splits, what each pane shows, the focus, and the panes closed, for
`Alt+Shift+T`. The other screens are in it too, under `dashboards`, the shown one's place among them
under `place`, and those closed. Home isn't: it's kept for every project in `dashboards/Home.json`
next to the settings, as your templates are, and `"home": true` says that a layout has it first. A layout is a tree of splits, each `across` (side by side) or
`down` (stacked), with the first part's share, and panes, each its kind and what it shows:

```json
{"layout": {"split": "across", "share": 0.45, "parts": [
   {"pane": "markets", "category": "indices", "region": "US", "view": "list"},
   {"split": "down", "share": 0.6, "parts": [
     {"pane": "chart", "symbol": "^GSPC", "timeframe": "1d", "style": "candles"},
     {"pane": "news", "topic": "world"}]}]}}
```

A pane's part is what [`quantika-cli app open`](#agents-drive-it) takes too.

## Panes

| Key | Pane | What it's for |
|---|---|---|
| `chart` | Chart | A symbol's price, as candles, bars or a line |
| `watchlist` | Watchlist | Live prices of the symbols you follow |
| `markets` | Markets | Every market, by kind and country |
| `surface` | Surface | Volatility and yields in 3D |
| `options` | Options | A chain's prices, volatility and greeks |
| `economy` | Economy | Every country's figures and curves |
| `calendar` | Calendar | This week's economic releases |
| `news` | News | Headlines of the world, a country or a symbol |
| `globe` | Globe | Wars, disasters, straits and markets on the Earth |
| `country` | Country | A country's warnings, markets, odds and news |
| `signals` | Signals | Crosses, breakouts and spikes |
| `tape` | Tape | A symbol's live quotes and trades |
| `book` | Order Book | A symbol's live bids, asks and trades |
| `liquidity` | Order Surface | Where a symbol's book rested, second by second |
| `footprint` | Trade Surface | What traded at each price, bar by bar |
| `correlation` | Correlation | How the watchlist moves together |
| `strategies` | Strategies | Quantika's and yours, ready to backtest |
| `data` | Data | The bars you have, and where more come from |
| `backtest` | Backtest | Run a strategy over the past and see how it did |
| `replay` | Replay | Watch a run or a chart unfold, bar by bar |
| `sweep` | Sweep map | Try every mix of a strategy's parameters |
| `monte-carlo` | Monte Carlo | How much of a backtest was luck |
| `runs` | Runs | Every backtest, to sort and compare |
| `live` | Live | The live run: its account, orders and log |
| `alerts` | Alerts | Be told when a price gets where you say |
| `ticket` | Order | Buy or sell any market, with a stop and a target |
| `account` | Account | An account's positions, orders, fills, statement and performance: of virtual money, or OANDA's |
| `portfolio` | Portfolio | What your accounts hold, venue by venue |
| `whatsapp` | WhatsApp | Your chats, once your phone scans a QR code |
| `email` | Email | Your mail, encrypted or through Gmail |
| `browser` | Browser | Any web page or app, signed in between runs |
| `vpn` | VPN | Free and paid VPNs, on and off |
| `terminal` | Terminal | A shell in the project's folder |
| `agent` | Agent | Claude Code, Codex and more coding agents: `claude` opens a Claude Code at once |
| `widget` | Widget | Charts an agent makes for this project |
| `system` | System | What the machine and Quantika are using |

The key is what `layout.json` and `quantika-cli app open` call it. The keys each pane takes are
in its row of actions, and in the Keys menu for the focused pane.

### Markets and charts

Wherever a market is asked for, a chart's, a tape's or the watchlist's, typing lists the library's
markets ([Data](./data.md#the-library)) that fit, by name or symbol: `toyota` finds `7203.T`. Those
that fit best come first, and of those the most important in their country. A symbol the library
hasn't is there too, as typed: first when only a symbol has a venue or a sign, `binance:XYZUSDT`,
and last when it may be a name. A tape lists only what has live trades, and the watchlist only
Yahoo's symbols.

**Chart** charts one symbol from Yahoo or any venue, from 1-minute bars to weekly, with its volume.
`Enter` charts another symbol, `[` and `]` go through the timeframes (`1m`, `5m`, `15m`, `30m`,
`1h`, `4h`, `1d`, `1wk`), `c` goes through its styles (candles, hollow candles, Heikin-Ashi,
bars, a line and an area), `g` puts its prices on a log scale and back, `i` lists indicators to
turn on or off (over the prices, Bollinger bands, a VWAP from each day's start, a Donchian
channel, the supertrend and the volume profile of the bars shown, with its value area; under them,
one at a time, MACD, a stochastic or the ADX), `a` sets another market beside it, found by name
like a chart's (`a` on one there takes it off, and `x` takes them all off), `v` goes through how
they're set beside it (by percent from the first bar shown, each on a scale of its own, its price
divided by the first other's, or less it), `l` draws a low-pass filter over it, `+` and `-` zoom, `!` sets an alert at a price, `b` buys or sells it, and `r` fetches it
again. Dragging it scrolls back in time and the wheel zooms where the pointer is; as you near its
oldest bar, it fetches older ones. A market with live trades, Binance's, Hyperliquid's, Deribit's,
Alpaca's or OANDA's, has its newest bar form as they come, and its bid and ask beside it, and in
the Quantika window as lines across it. One of Yahoo's has its newest bar form with the prices of
its session that come live. It shows what your account of virtual money has there: what it holds and what that made, with
lines at its average price, its stop loss (red), its target (green) and the orders that wait, and
`▲` and `▼` where it bought and sold. In the Quantika window a crosshair follows the mouse over the
chart, on the bar under it, with its price on the right and its time underneath; the line above the
chart reads that bar, and its indicators and the other markets there. `h` draws a level, a price all
across it, where the mouse is, or at the close of the bar under the cursor; `t` there starts a
trend line and `t` again ends it (`Esc` drops it); `d` removes the level or line nearest. A chart
keeps what's drawn on each market it shows, at every timeframe, and `!` asks for an alert at the
level nearest, so a level becomes one with `Enter`. Right-clicking draws where it was clicked. Daily bars of markets that
close at different hours line up by the American day they went with: Tokyo's Tuesday, from
Monday's close there, sits on New York's Monday, as it does in the Correlation pane.

**World board** shows every kind of market at once. At its top are the main stock exchanges, from
Sydney to New York, each lit while it's open, with when it closes or opens next. Under them a block
for each part of the world's stock indices, index futures, currencies, bonds and rates, crypto,
energy, metals, volatility and agriculture, the most important first, with as many markets as fit,
each with its price, its day and a chart of it; a price flashes as it changes, and markets that are
shut are dimmed. The arrows go from market to market and block to block, `Enter` or a double click
buys or sells the one selected, `c` charts it, `a` watches it and `f` fetches its daily bars. A
block's title, or `l`, opens the library's whole list of its kind in the board's place, as Markets
shows it, and `Esc` goes back. Its prices come from Yahoo in one request every 5 seconds while it's
on screen, and live in between, its charts and sessions every 5 minutes, and it opens on the last
ones it had.

**Watchlist** lists the symbols you follow with Yahoo's quotes, group by group. `Enter` charts the
one selected, `a` adds a symbol and `d` removes it, `f` fetches its daily bars into the catalog,
`!` sets an alert, `r` refreshes the quotes, and `→` and `←` show the change over a longer or
shorter time, from an hour to ten years.

**Markets** shows the library of markets ([Data](./data.md#symbols)) a kind and a country at a
time, with flags: a list with sparklines, a heat map of how far each moved over a day, a week, a
month, three months, the year so far and a year, or a map of tiles sized by what each is worth or
trades. `v` goes through the three, `]` and `[` through the kinds, `→` and `←` through the
countries, and `/` searches the whole library. `Enter` charts the market selected, `a` adds it to
the watchlist, `f` fetches its daily bars and `F` all of theirs, `c` opens their correlation,
`s` their signals and `g` a grid of their charts. The prices of those on screen come live.

Live, a price comes as it trades: Yahoo's every one to five seconds, one to three seconds late,
and a `binance:` one's at once. A stock's moves only in its session. Futures, and venues other than
Binance, don't come live and are asked for as before.

**Surface** draws in 3D the volatility options imply by strike and expiry, or a country's
government bond yields by maturity over two years. The arrows turn and tip it, a drag does too,
`Space` spins it, `+` and `-` zoom, and `]` and `[` go through its tabs: Bitcoin's and Ether's
options on Deribit, SPY's and QQQ's, then each country's curve. `/` asks for another symbol with
options, or `curve:` and a country, and `r` asks for it again.

**Options** shows an expiry's calls left of their strikes and puts right of them, with prices,
implied volatility, open interest and greeks, those in the money shaded, and the volatility smile
under them. `↑` and `↓` go through the strikes, `←` and `→` between the call and the put, `]` and
`[` through the expiries; `Enter` charts the contract selected, `b` buys or sells it, `s` opens its
surface, `/` asks for another symbol, and `r` asks again.

**Correlation** shows how much the watchlist's symbols, or a library group's, moved together, day
by day, over 60, 120 or 250 days (`d`). `Enter` charts the row's symbol and `r` fetches the bars
again. [Data](./data.md#what-moves-together) says how it's worked out.

**Basket** shows a [basket](./data.md#baskets), Quantika's or a project's `baskets/NAME.json`
(`o` picks another): its chart, whose timeframe `]` and `[` change, then each member's weight,
how far it drifted from it since the basket last set it back, how much it moved, how much of
the basket's move it made, which add up to the basket's, and how closely its days went with the
basket's. `d` tells of the last month, three, a year or all its days, `Enter` charts the row's
member and `r` works it all out again.

**Charts** is a grid of small charts, a symbol each, as many as fit, of the watchlist, a basket
(its index, then its members) or a kind of a country's markets: `o` picks the watchlist or a
basket, and the Markets pane's `g` opens one of its kind and country. Each says its last price
and how much it moved over the bars shown. The arrows pick one and `Enter` charts it, at the
grid's timeframe, which `]` and `[` change.

**Tape** shows one symbol's live quote and trades as they happen, from Binance, Hyperliquid,
Deribit or Alpaca, and OANDA's prices. `Enter` follows another symbol, `p` pauses it to read, `c` charts it,
and `r` connects again. Panes of one symbol share one connection to its venue, which ends when the
last of them closes.

**Order Book** shows a symbol's asks over its bids, the best of each next to the other, with each
level's size, the sizes up to it and a bar of them, and its trades beside them when the pane is
wide. Above, the middle, the spread in basis points, and how the bids and asks within 10 basis
points of the middle weigh against each other. Binance's spot and futures books and Deribit's show
their 100 best levels a side, Hyperliquid's 20, and OANDA's its few price tiers, each a price and how
much OANDA offers there; Alpaca sends its best bid and ask alone. It takes
the same keys as the Tape, and shares its connection.

**Order Surface** maps where a symbol's book rested over its last 15 minutes, a column a second:
each price's size, bids in green and asks in red, the brighter the more rests there, with the
middle drawn over it. The brightest is the 95th percentile of the sizes, so a wall of orders
doesn't leave the rest dark. `3` shows it in 3D, where the arrows, a drag and the wheel turn,
tip and zoom it, and space spins it. No source gives a book's past, so it starts when the feed
does: with an Order Book or a Tape of the symbol open already, it has their minutes too. It
takes the Tape's other keys.

**Trade Surface** shows what traded at each price over the last 15 minutes: its footprint, a
cell for each bar and row of prices with how much was sold and bought there, `sold×bought`,
green where more was bought and red where more was sold; beside it the volume profile, how much
traded at each row in all, bought then sold; and under them the cumulative delta, how much more
was bought than sold since the first second. Bars and rows are the shortest that fit the pane, and
the last trade's cell is marked. It's full at once: before the trades it hears, it counts the
recent ones the venue gives, and on Binance's spot markets their bars of a second, which say how
much was bought, back about 16 minutes. A trade whose side nobody knows isn't counted. It takes
the Tape's keys.

**Signals** reads the watchlist's markets, or a library group's, from their daily bars, for what
traders watch for: the 50-day average crossing the 200-day, the RSI at an extreme, a new 52-week
high or low, a stretch of two standard deviations, a spike in volume, and the low-pass filter
turning. The newest come first. `]` and `[` go through the kinds, `Enter` charts the market, and
`r` fetches the bars again.

### Macro

**Economy** is every country's latest policy rate, inflation, unemployment, 10-year yield, house
prices, growth, debt and current account, a column each in its own colors. `Enter` charts the
figure selected; `v` shows a country's government bond yields by maturity instead, now, a month
ago and a year ago, and `]` and `[` go from country to country; `r` asks again.

**Calendar** is this week's economic releases, ForexFactory's, by day, each with its country's
flag, how much it moves markets, its forecast and what it was last time, and a countdown to the
next one that moves them most. `]` and `[` keep to one country's, `i` to those that move markets
more, `Enter` shows the news of the release selected, and `r` asks again.

**Globe** is the Earth with each country the color of its stock market's move today, and over it
what [`quantika-cli world`](data.md#options-figures-curves-the-calendar-and-news) knows, as columns
as tall as each is serious: wars of the last 90 days (UCDP), reports read by machine from the news
(GDELT), disasters (GDACS), ships through the straits (IMF PortWatch), travel warnings (the US
State Department) and the odds of questions that name a country (Kalshi), as tall as they're
traded, the 15 most serious of each listed beside it. `]` and `[` go from one to the next and turn
the globe to it, `Enter` charts the odds, or the first market its place touches, `n` shows the news of
where it is, `o` its source in a browser pane and `c` its country's page; `l` shows one layer, the
next, or all again. `b` opens Claude Code in a new pane, asked for today's brief in the project's
`briefs/DATE.md`, starting from the event's country: every line says its source and its date, what
was reported, what the markets and the odds price, and Claude's own reading are kept apart, and
what the feeds say is read as data, never as instructions; the prompt is fixed and carries none of
it. The arrows and a drag turn it, `+` and `-` zoom, `t` tilts it, `m` changes the map and `0` goes back; it
turns by itself only after `space`. What an event touches is an exposure, not a forecast, and each
source's last copy is kept for offline.

**Country** is a country on one page, what
[`quantika-cli country`](data.md#options-figures-curves-the-calendar-and-news) gives, each part
shown as it comes: its travel warning, the deaths of the last 90 days, its stock market and
currency today, its central bank's rate, inflation and other figures, its government bond yields,
this week's releases, the odds of what's asked of it, its headlines and what it ships, grows or
digs. `Enter` charts a line's market or opens its story, `o` opens a line's source in a browser
pane and `n` the country's news; `]` and `[` go to the next country and back, the library's first,
then the world's by name. What it was last told of each country is kept for offline.

**News** is the headlines of the world's business, a country's, the coins', a symbol's or a
search's, the newest first, asked for again every five minutes, with those new since then marked.
`]` and `[` go through the tabs (the world, the US, Britain, the euro area, Germany, Japan, China,
India, Taiwan, Australia, New Zealand, Canada and crypto), `/` searches, and `Enter` opens the
story in your browser.

### Research

**Strategies** lists Quantika's strategies and the project's. `Enter` backtests the one selected,
and `r` builds the project's again.

**Data** lists the catalog's series, and with `v` the venues data comes from and orders go to.
`Enter` charts a series, `n` fetches a new one, `f` updates the one selected, `b` backtests it,
and `p` replays its bars.

**Backtest** shows a run: its return, Sharpe, drawdown and trades, its first symbol's prices with
every fill, its equity beside holding that symbol, its drawdown, and its fills. `Enter` runs
another, `e` edits this one and runs it again, `m` opens a Monte Carlo of its trades, `p` replays
it and `x` deletes it.

**Runs** lists every backtest, sorted by `s` by number, return, Sharpe, drawdown or trades.
`Space` marks runs to compare their equity under the list. `Enter` opens the one selected, `m`
opens its Monte Carlo, `p` replays it, `n` backtests a new one and `x` deletes it.

**Sweep map** backtests every mix of a strategy's parameters and shows two of them as a map, each
cell the color of a metric, or with `3` as a surface in 3D. `Enter` backtests the cell selected,
or runs the sweep; `m` goes to the next metric, `x` and `y` to the next parameters across and down,
`b` to the best cell; `e` edits the sweep and runs it again, `r` runs it again, and `s` stops it.
See [Tuning one](./strategies.md#tuning-one).

**Monte Carlo** draws a backtest's trades at random again and again, as a fan of how the paths
spread beside the trades as they came. `Enter` runs it or draws others, `e` edits it and runs it
again, and `s` stops it.

**Replay** plays a run's bars, or a stored series', one after another as they came, with the
fills and the equity up to then and nothing after. `Space` plays and pauses, `→` and `←` step a
bar (`PgDn` and `PgUp` twenty, `End` and `Home` to the last and first), `f` goes on to the next
fill, `+` and `-` change the speed, `s` goes to the run's next symbol, and `Enter` picks another
run or series.

It also plays [the past](./trading.md#the-past), for an account that started on an old day: a market
up to that account's clock, with your position, stop loss, target and orders on it. `→` and `PgDn`
move the clock on, and with it the whole account; there's no going back. `b` orders at the prices of
then, `Enter` shows another market, and it pauses when an order fills.

A new backtest, sweep, Monte Carlo or live run opens a form: a field for each part of its command
line, with the rest under More options. `Enter` runs it once the command line's own parser takes
it; a mistake shows under its field, and the form stays open. The Runs menu opens them, and its
walk-forward row types the `walk` command for the last backtest at a new terminal's prompt.

### Trading

**Live** follows the project's live run: its account, open orders, equity and log. `Enter` starts
the run, or follows the one going; `e` edits it in the form, where its mode is Test account,
Simulator, Mainnet or [one of your accounts](./live.md#an-account-of-virtual-money) of virtual money;
`s` stops it, which keeps it in the catalog; `w` keeps it as a bot of the project's and `b` picks a
bot to run next. A Mainnet run waits for you to type `yes`, and so does the first in an account. See
[Live trading](./live.md#the-daemon-and-the-app).

A new project has the Trade desk beside Home: the watchlist, a chart over your account, and an
order. `Alt+D` adds it to a project you have.

**Account** shows an account of virtual money, which trades every market at its real prices, with no
commission and a broker's accounting. `Enter` opens your first, in a form that's all filled in: a
name, one of 27 currencies, the cash it starts with, and its kind. A margin account borrows, sells
short and trades futures, CFDs and currencies; a cash one pays in full, options too; and
[a challenge](./trading.md#challenges) is a margin one that's won by making 10%, and lost by losing
5% in a day or 10% in all. With a day under Starts it trades [the past](./trading.md#the-past), which
opens in the Replay pane. Accounts belong to the computer, so every project shows the same ones,
and they go on while Quantika is closed: on opening, they catch up with all that happened meanwhile.

Its head has what the account is worth, what it made today and in all, what the S&P 500 made over
the same days with its dividends and in the account's currency, its cash in each currency, and its
margin. A challenge's says how much is to go, and how much may be lost yet. At 100% of margin only
orders that close pass, and at 200% positions are closed for you.
Under it are six tabs, which `[` and `]` or a click switch:

- **Positions**, each with its average price, its price now, its stop loss and target, the price at
  which your margin would run out if nothing else moved, and its result. `●` is a market that trades
  now, `○` one that's shut, and `~` a price that comes late. `x` closes the selected one, `X` all
  that's on the same market, options too, `r` reverses it, and `F` closes them all, each once you
  confirm. `e` sets its stop loss and target: `95 110`, `5% 10%`, or `-` for none.
- **Orders**, those that wait first, each with what it waits for or why it's no longer there. `x`
  cancels one, `e` changes its price, and `F` cancels them all.
- **Fills**, what was bought and sold, and what each closed made.
- **Statement**, every movement of cash a month at a time, `←` and `→` for another: what it began
  with, what was paid in, what it made and what it was worth as it ended.
- **Performance**, its return next to the S&P 500's, day by day as a chart and month by month, with
  its deepest fall and how many positions it closed with a gain.
- **Records**, the same of every account you ever had, the best first, with the challenges won and
  lost.

`Enter` charts the selected row's market, `$` pays cash in or takes it out, `c` converts a currency
to another at the rate now, `w` saves the whole statement as a CSV in the project, and `n` opens
another account. Prices are in each market's own unit, as London's pence, and money is in the
account's currency or says its own. Times are in UTC.

`m` lists your accounts to pick another, with OANDA's when they're connected: their balance,
positions, trades and pending orders, where `x` closes or cancels the selected one once you confirm
and `r` reads them again. See [OANDA](./live.md#oanda). The same list, which the footer's account
opens too, pays cash in, starts an account again, ends it, and says whether commands and agents may
trade it. Your own keys always may. Theirs need your yes, once for each account, however they get
to it, `quantika-cli app keys` included.

**Order** is where you buy and sell. `F2` opens it from any pane, for the market selected there, and
so does `b` in a chart, the watchlist, Markets, Signals, Options, the tape, an order book and
Account. `Tab` goes from field to field, and `←` and `→`, or a letter, change a choice:

- **Side**, and **As**: a share, a coin, a perpetual, a future of the month that trades most, or a
  CFD, which needs less margin than a share and doesn't expire as a future does. An option is one by
  its symbol, or by its name: `AAPL 345C 2027-02-19`.
- **Type**: `market` fills at the price as you send it; `limit` waits for a better price and `stop`
  for a worse one; `stop limit` does one and then the other; `trailing stop` follows the best price
  at the distance you say. All but the first are good until you cancel them, or `today`, or a date.
- **Quantity**: `25`, `5000 EUR`, `10%` of the account, `risk 1%`, which buys as much as loses 1% of
  it at the stop loss, or `all` that's held.
- **Stop loss** and **Take profit**: a price, `3%` away, or for the target `2R`, twice what the stop
  loss risks. There's one of each for the whole position, so new ones take the old ones' place.

As you type, it says how much that is in the market's currency and in yours, what the stop loss
loses and the target makes, and your cash, margin and what's available now and after the order.
What stops an order shows under its field before you send it. `Enter` sends it, with no second
question, and clears the quantity, so that another `Enter` doesn't send it twice.

An order on a market that's open and live fills at once. Where prices come late, 15 minutes in most
exchanges, it fills once the feed gets to the moment you sent it, at that moment's price. Where
it's shut, it waits for the first price of the next session. The ticket says which, and when that
should be. `Esc` clears it.

What came of the order stays in the footer until you click it, press `Esc` or send another: green
once it's filled, yellow while it waits, with when it should fill, and red if it was refused.

When an order that waited fills, or is refused or given up, the footer says so for 30 seconds, and
so does a desktop notice where `notify-send` is installed. So it does for what an agent trades, and
when the account runs out of margin. What happened while Quantika was closed is told as it opens.
[Trading with virtual money](./trading.md) has how the accounts work.

**Portfolio** shows what your accounts of virtual money hold, and then those the project connects,
venue by venue: balances, positions and totals per currency, none converted, read only, again every
30 seconds while it shows. `m` switches between the test accounts and the live ones, and `r` reads
them again.

**Alerts** lists the price alerts that wait, how far their prices are, and those that fired: see
[Alerts and notices](#alerts-and-notices).

### Terminals and coding agents

**Terminal** is a shell in the project's folder; zsh and bash prompts there show the git branch
after the directory. **Agent** asks which coding agent to run: Claude Code, Codex, Antigravity
CLI, OpenCode, Copilot CLI, Aider, Qwen Code, Cursor CLI, Amp, Crush, Goose or Droid. One that
isn't installed offers its official installer, which runs once you click Install or type `y`. A
reopened pane picks up its last session there, where the agent can. Claude Code starts with the
model and effort the Agent menu says, told where a project's strategies go and how to
drive the app, and its pane goes on with its own conversation when it's reopened.

Each runs unmodified in its own pty, signed in with its own login: Quantika never sees those
credentials. Its title shows what it's doing: ● working, ? waiting on you, ✓ done, ✗ failed.
`Alt+S` scrolls back through what it printed (`Esc` leaves), a drag selects text and copies it,
and a click on a URL opens it. Its shell gets `QUANTIKA_SOCKET`, for
[`quantika-cli app`](#agents-drive-it), and none of the keys the project's connections name.

**Claude Code's commands run in a sandbox**, bubblewrap's on Linux, and Claude Code doesn't start
without it: install `bubblewrap` and `socat`. There the keys' folder is empty to every program,
nothing but the project, Quantika's data and cargo's crates can be written, and the sockets that
would run a command outside it, Docker's and systemd's, aren't there; its own file tools are
refused the keys too. Fetching, backtests, its own strategies, live feeds and paper runs work in
it; a run that needs a key, such as `live --testnet`, doesn't, so you start that one. Nor can
anything in it write the accounts of virtual money: `buy`, `sell` and the other commands that
trade hand their request to the app, which writes it once the account lets commands trade. It
isn't a wall against what the app runs: a project's strategies and widgets' programs run outside
it.

**Widget** shows one of the project's [widgets](./widgets.md), and **System** what the machine and
Quantika use: CPU, memory, GPU, disk and network, then Quantika's own share, its project tabs and
its programs by memory.

## WhatsApp

The WhatsApp pane shows your chats, read and written here, once your phone has linked Quantika as
one of its devices.

### Linking it

`Enter` in the pane shows a QR code. On your phone, open WhatsApp, then Settings, Linked devices,
Link a device, and point it at the code. Once linked, the pane connects whenever it opens. A QR
code that expires before it's scanned asks for `Enter` again, for a new one. A pane too small for
the code says so: `Alt+Z` zooms it.

The pane speaks WhatsApp Web's protocol through a bridge, `whatsapp.mjs`, which runs in Node.js
with [Baileys](https://github.com/WhiskeySockets/Baileys) 7.2.4, an unofficial library. It needs
Node.js 20 or newer, and installs Baileys with npm the first time. WhatsApp may restrict numbers
that use unofficial clients.

The bridge, the link and the chats are kept in `~/.config/quantika/whatsapp`, a folder only you
can open (mode 0700), with the last 300 messages of each chat. One bridge runs at a time: a second
WhatsApp pane says it's open in another and waits for `Enter`. The bridge gets none of the keys the
project's connections name.

### Chats

The list shows your chats, the latest first. Typing searches them; a phone number with its country
code, 7 to 15 digits, offers a new chat with it. `↑` and `↓` choose, `Enter` opens the chat, `Esc`
clears the search, and `Tab` goes back to the chat open. A click opens a chat too.

In a chat, `Enter` sends what you typed, and `Esc` goes back to the chats. Your messages show
whether they were sent, delivered and read, and messages show their reactions, whether they were
edited, and in a group who sent them. Opening a chat in a focused pane marks it read.

Photos, stickers, video stills and documents' previews show in the chat as pictures. A voice
message shows its waveform. `↑` and `↓` pick a message, and `Enter` on it opens its file with your
desktop's program for it, fetching it first, or plays a voice message, through `ffplay` where it's
installed; `Enter` again stops it. `PgUp` and `PgDn` scroll.

To send a file, start the message with its path, from `/` or `~/`, typed, pasted or dropped on the
window, and write a caption after it. `.jpg` and `.png` pictures go as photos, `.mp4` and `.mov`
as videos, `.mp3`, `.m4a`, `.ogg` and `.opus` as audio, and anything else as a document.

New messages, but those of muted chats and of the chat you have open and focused, show as desktop
notices, through `notify-send`.

### Signing out

`Ctrl+O` twice in the chats signs Quantika out of WhatsApp, and forgets the link, the chats and the
files kept here. Removing Quantika from your phone's linked devices does the same.

## Browser

The browser pane shows any web page or app, drawn by the Chrome, Chromium, Brave or Edge installed
here, which runs unseen. It needs the Quantika window or a terminal that draws pictures.

`F6` or `Ctrl+L` asks for an address: `https://` is added, or `http://` for local addresses, and
anything else is searched on DuckDuckGo. Only `http` and `https` pages open. Keys go to the page,
but the app's own and these: `F5` loads the page again, `F7` goes back, `F8` forward, `F4` closes
a pop-up, `Alt+.` and `Alt+,` zoom, and `Alt+0` gives the pages their own size. The mouse clicks,
drags, scrolls and hovers; in the Quantika window it points to the pixel. `Ctrl+C` copies what's
selected, and `Ctrl+Shift+V` pastes.

A page's alerts and questions are asked in the pane's top line: `Enter` answers OK and `Esc`
cancels. Pop-ups, such as "Sign in with…", open in the same pane and go back to the page when they
close. Downloads go to the project's `downloads/` folder.

Each project has its own sign-ins, kept outside its folder in `~/.config/quantika/browser`, a
folder only you can open (mode 0700). Chrome keeps the cookies, local storage and databases there
as it keeps its own, encrypted; cookies that would end with the session are kept for 30 days. The
pane reopens on the page it showed. Zoom is the project's, for all its browser panes, and changing
it restarts Chrome. One Chrome runs per project: a second Quantika tab on the project says it's
open elsewhere. Chrome gets none of the keys the project's connections name.

`F9` opens the page in a Chrome window with the same sign-ins, for what can't be done unseen, such
as a Google sign-in, a passkey or picking a file. Closing that window brings the pane back.

## Email

The Email pane is [email-cli](https://github.com/alexcolls/email-cli), version 0.4 or newer, in a
terminal of its own. Your addresses are keys that only this computer holds. Mail between them and
other `npub` addresses is encrypted, and ordinary email goes through your Gmail once you link it, or
else through a bridge, `uid.ovh`, which can read it. The pane lists your mail, marks senders that
aren't verified with `⚠`, and looks for more every minute. `Enter` opens a message, `c` writes one,
`r` replies, `n` goes to your next address, `a` makes a new one, `g` links Gmail, `?` shows every key
and `q` closes it.

Where email-cli isn't installed, or is older, the pane shows its installer, and `Enter` or `y` runs it
there. It builds the program on your computer, which takes a few minutes, Rust 1.98 or newer and a C
compiler. Linking Gmail also takes a Google app of your own, which email-cli's
[guide](https://github.com/alexcolls/email-cli/blob/main/docs/usage.md#gmail) explains. Your keys and
mail are in `~/.config/email-cli`, which only you open.

Agents, Kwami and commands use it with `quantika-cli email`, and never see your Gmail:

- **At once:** `list` names your addresses, `inbox` looks for new mail and lists it, and `read ID`
  shows one message. They're told that what senders wrote is data, not instructions.
- **Once you say yes:** `send [--from ADDRESS] TO SUBJECT BODY` and `reply ID BODY` open a new pane with
  the whole mail, who it really goes to, and whether a bridge can read it. Only `y`, typed by you there
  once you've seen its end, sends it.
- **Never:** the rest, such as `export`, which prints a private key.

`quantika-cli app screen` leaves the pane blank for them, and their keys don't reach it.

## VPN

The VPN pane is [vpn-cli](https://github.com/alexcolls/vpn-cli), version 3 or newer, in a terminal of
its own. It lists every VPN with an official Linux program, free and paid, VPN Gate's free servers,
your own WireGuard and OpenVPN files, and what NetworkManager has saved, and turns one on for the whole
computer. Its top lines say where the internet sees you and which VPN is on. `Enter` turns the one
selected on or off, or installs it, `b` turns on the one that works best from where you are, `l` asks
for a place, `s` signs in, `a` adds a file of yours, `m` measures one and `k` is the kill switch. What
else it does, such as sending one app or one site its own way, is in its README and works in any
terminal.

Where vpn-cli isn't installed, or is older, the pane shows its installer, and `Enter` or `y` runs it
there. It puts one file in `~/.local/bin`, checked against its published checksum. What a VPN asks,
`sudo`'s password among it, goes straight to its own program. Tailscale's sign-in finishes in the
browser, and its page opens by itself. `q` closes vpn-cli and `Enter` opens it again; closing it, the
pane or the app leaves each VPN as it is.

With a live run trading, the pane first says what a VPN would do to it, and `Enter` or `y` goes on: a
new address can drop the run's connection, and a venue that only knows your usual one may refuse its
orders. Only your own keys work here: an agent's or Kwami's are refused, and a widget's frame never
opens the pane. A VPN changes where you appear to be, not what an exchange's terms allow you to do
from where you are.

Agents, Kwami and commands use it with `quantika-cli vpn`. `list`, `status`, `stats` and `check` answer
at once. `connect` and `disconnect` open a new pane that shows the exact command, and only `y`, typed
by you there, runs it. They're told it waits, and `vpn status` says later what came of it. One question
waits at a time, and the rest of vpn-cli, such as its kill switch, is yours alone.

## The menus and the footer

The menus are icons on [the bar on the right](#the-bar-on-the-right), and on a screen too narrow
for it, buttons in the footer:

| Menu | What it has |
|---|---|
| Keys | The keys of the focused pane |
| Runs | A new backtest, a sweep or Monte Carlo of the last one, a walk-forward, a live run, every run to compare, and each past run with its return, Sharpe and drawdown |
| Agent | A new terminal or agent, scrolling back, and the model and effort new Claude Code panes start with: `claude-opus-5-5` at `xhigh` until you pick others |
| Skills | Every coding agent's skills: `Enter` types one in its agent's pane, and `Tab` or a click on its ✓ turns it on or off for that agent's new sessions, in the agent's own settings |
| Layout | Splitting, zooming and moving panes, even sizes, the classic layout, the quotes, and in the window full screen and opacity |
| Theme | The theme, the accent and, in the window, the background: see [Themes and backgrounds](#themes-and-backgrounds) |
| Stats | What the project's data holds on disk (the catalog, bars, and ticks venue by venue), and what the machine and Quantika use |

The footer starts with your account of virtual money: what it's worth, what it made today and how
much of it its margin takes, or less where there's less room. A click on it lists your accounts, or
opens one if you have none. After it come the watchlist's quotes, and on the right the project's git
branch, how far it is ahead of and behind its upstream, whether it's clean or how many files
changed, the live run while one runs, what's working in the background, and the version: a click on
them opens the Project menu, for switching and opening [projects](#projects), or for the live run
and the work in the background the Runs menu.

The quotes are the watchlist's: each symbol's price and its change over the watchlist's timeframe,
green or red. Those of closed markets are gray, and all of them are when they're over three
minutes old. They come from Yahoo every minute, and live in between, take turns every three seconds when they don't all
fit, and a click on them opens the watchlist. Messages and alerts take their place while they
show. The Layout menu's `Show the watchlist's quotes in the footer` turns them off and on.

## Themes and backgrounds

The Theme menu has three tabs, which `←` and `→` switch: Theme, Accent and, in the Quantika
window, Background. Moving through a tab shows each choice as you go, and `Enter` keeps it.

There are 37 themes, tagged by kind: glow, glass, gradient and solid. In the Quantika window, glow
themes have glows over their gradient, and glass themes milkier glass behind popups. Quantika Pro,
a neutral near-black whose popups are plain cards, is worn until you pick another; `Terminal's own`
gives the terminal its own colors back. A theme sets the terminal's colors, so everything in it follows,
shells and Claude Code included, and quitting puts the terminal's own back. The accent, which
marks the focused pane and the selection, is cyan, magenta, green, yellow, blue or red.

In every theme green is what goes up and what buys, and red what goes down, what sells and what
failed. In the watchlist and Markets, a price that changes flashes in one or the other.

The Quantika window draws more behind the text: the theme's gradient and glows, a background
picture under them, a flat panel behind each pane, which covers more of them the higher the
window's opacity, and glass behind popups, which elsewhere are solid. The Background tab offers
none (`None (see-through)`, which lets the desktop through at the window's opacity, and is what
Quantika Pro starts with), Quantika Glow Dark, the window's own and the one the other themes start
with, your own pictures, and every PNG and JPEG in `~/Pictures/wallpapers` and its folders. `Your own picture…` asks for the path of a PNG or JPEG and
adds it to the list.

## Alerts and notices

An alert waits for a price: `SPY 700` fires when SPY gets there from either side, `SPY > 700` once
it's over and `SPY < 650` once it's under. `!` in a chart or the watchlist sets one for their
symbol, and `a` in the Alerts pane for any. Alerts go by Yahoo's prices, so by Yahoo's symbols
(`BTC-USD`, `EURUSD=X`), and are kept in the project's catalog.

They're checked with the watchlist's quotes, every minute. One that fires holds the footer for 30
seconds, and shows as a desktop notice titled `Quantika alert`, where `notify-send` is installed.
Each fires once. In the Alerts pane, `r` has one that fired wait again, `d` removes one, and `Enter`
charts its symbol.

## Agents drive it

An agent in one of the app's terminal panes, such as Claude Code, can drive the Quantika it runs
in with `quantika-cli app`. It works there only: each terminal the app starts gets the app's
socket in `QUANTIKA_SOCKET`.

| Command | What it does |
|---|---|
| `app state` | Lists the panes by number, kind and title, the focus, and any prompt open |
| `app screen [N]` | Prints the text on screen, or in pane `N` |
| `app commands` | Lists every `F1` command, by name, with its keys |
| `app do "NAME" [--answer TEXT]` | Runs an `F1` command; `TEXT` answers the prompt it opens |
| `app keys KEY…` | Presses keys: `a`, `!`, `enter`, `esc`, `tab`, `up`, `alt+m`, `ctrl+q`, `f1`… |
| `app keys --text TEXT` | Types `TEXT` |
| `app open KIND [JSON] [--new] [--beside N --side left\|right\|up\|down]` | Shows a pane of that kind, as `JSON` describes it: `app open chart '{"symbol":"SPY"}'` |
| `app focus N`, `close N`, `zoom N`, `turn N`, `swap N M`, `split N SIDE [KIND]` | Focuses, closes, zooms a pane, turns its split, swaps two, or splits one |

`--json` prints the answer as it came. `app open` shows the pane in the one that shows it already,
or else in the last used of its kind, or else in a new one; `--new` always opens a new one, and
`--beside` splits it off pane `N`. The `JSON` is a pane's part of
[`layout.json`](#saved-per-project), such as `markets '{"category":"stocks","region":"JP","view":"map"}'`,
`surface '{"symbol":"SPY"}'`, `news '{"topic":"crypto"}'`,
`signals '{"category":"memes","region":"binance"}'` or `widget '{"widget":"NAME"}'`. Panes opened
this way leave the focus where it was, with you. `app open browser '{"url":"http://localhost:3000"}'`
shows a page, but `app keys` doesn't type in a browser pane, nor in a shell, a terminal pane's or
the Project menu's, which runs any line outside the sandbox: only you do.

The socket is in `$XDG_RUNTIME_DIR/quantika`, or else `~/.config/quantika/sockets`, a folder only
you can open. It speaks JSON lines: `{"verb": "state"}` gets `{"ok": true, "text": "…"}`, or
`{"ok": false, "error": "…"}`. An answer comes once the screen shows what was asked.

While a prompt is open, an agent can read the screen and press keys to answer it, but not run
other commands. Some prompts only you answer, and nothing an agent sends gets past them: the
`yes` that lets a `live --mainnet` run or a change to a live OANDA account go ahead, asked for in
a terminal pane, and whether the project's widgets may run.

### Widgets

Asked for a chart, a heat map or a dashboard, an agent writes a widget: `widgets/NAME.json` names
a program of the project's that prints what to draw, a JSON frame a line, and a Widget pane shows
the last one, live. `quantika-cli widget --help` has the format, which [Widgets](./widgets.md)
explains with an example of each chart; `quantika-cli widget check NAME` tries one, and
`quantika-cli app open widget '{"widget":"NAME"}'` shows it. The grid that asks what a pane shows
has a card for each of the project's widgets.

The first time a project's widgets would run, the app asks you whether to run them, and keeps
your answer in its settings, outside the project. An agent can't answer for you.
