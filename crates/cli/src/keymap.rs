//! Every command with its keys, for the F1 list, the Keys popover and the footer's buttons.
//! Running one presses its keys where they belong, so the list can't drift from what the keys
//! do. From kalipso's commands.rs, adapted to quantika's panes.

use crossterm::event::{KeyCode, KeyModifiers};

/// Where a command's keys go.
#[derive(Clone, Copy)]
pub enum Place {
    /// Wherever the focus is.
    Here,
    /// A pane of this kind, by its key in `panes::KINDS`.
    Kind(&'static str),
    /// A pane that runs a program.
    Program,
}

#[derive(Clone, Copy)]
pub enum Action {
    Keys(&'static [(KeyCode, KeyModifiers)]),
    /// A footer button's popover, which has no key.
    Popover(Popover),
    /// Asks the Quantika window to do it, which has the keys for it, but for renaming's.
    Window(&'static str),
    /// Goes to the pane of this kind used last, or opens one. A program is always a new one.
    Open(&'static str),
    /// Gives the panes even sizes.
    Even,
    /// Puts the panes in three columns: lists, programs and the rest.
    Classic,
    /// Makes the projects' bar wide, or thin again.
    FoldProjects,
    /// Opens the tools' panel at this section of what a pane can show, by its place.
    Section(usize),
    /// Has the tools' panel stay beside the panes, or open over them.
    FoldTools,
    /// Puts the screen shown back as its desk or template is.
    ResetScreen,
    /// Keeps it as a template, for any project.
    KeepScreen,
    /// Saves it to a file.
    ShareScreen,
}

/// The footer's popovers: a button's commands and settings, in a list above it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Popover {
    /// Switching and opening projects.
    Project,
    Keys,
    /// Backtest runs: a new one, or one to open.
    Runs,
    /// The accounts of virtual money: another to show, a new one, and what's done to one.
    Accounts,
    /// Coding agents: a new one, and Claude Code's model and effort.
    Agent,
    /// Every coding agent's skills.
    Skills,
    Layout,
    Theme,
    /// The actions of the focused pane that don't fit its row, behind its ….
    Actions,
    /// The right-click menu of a pane's title.
    Pane,
    /// The right-click menu inside a pane: its market, its keys, then its title's menu.
    Menu,
    /// The right-click menu of a screen's tab, on the top row.
    Screen,
    /// The right-click menu of a project's tab, on the Quantika window's tab row.
    ProjectTab,
    /// What the data home holds, and what the machine and Quantika use.
    Stats,
}

impl Popover {
    /// Whether its rows end in the keys that do the same, drawn as keycaps.
    pub fn shows_keys(self) -> bool {
        use Popover::*;
        matches!(
            self,
            Project | Keys | Agent | Layout | Actions | Pane | Menu | Screen | ProjectTab
        )
    }
}

pub struct Command {
    pub name: &'static str,
    pub keys: &'static str,
    pub place: Place,
    pub action: Action,
}

impl Command {
    /// The same command, shown with these keys.
    const fn keyed(self, keys: &'static str) -> Command {
        Command { keys, ..self }
    }

    /// The command as the F1 list and the popovers show it.
    pub fn item(&self) -> String {
        row(self.name, self.keys)
    }
}

/// A list's row for what some keys do: its label, then the keys after two spaces, which the
/// lists draw as keycaps on the right. With no keys, the label.
pub fn row(label: &str, keys: &str) -> String {
    match keys {
        "" => label.to_owned(),
        keys => format!("{label}  {keys}"),
    }
}

/// A list row's label and its keys, as [`row`] made it, or `None` for a row with no keys.
pub fn split_row(item: &str) -> Option<(&str, &str)> {
    let (label, keys) = item.rsplit_once("  ")?;
    (!keys.is_empty() && !keys.starts_with(' ')).then(|| (label.trim_end(), keys))
}

const NONE: KeyModifiers = KeyModifiers::NONE;
const ALT: KeyModifiers = KeyModifiers::ALT;
const CTRL: KeyModifiers = KeyModifiers::CONTROL;
const SHIFT: KeyModifiers = KeyModifiers::SHIFT;

const fn keys(
    name: &'static str,
    keys: &'static str,
    place: Place,
    press: &'static [(KeyCode, KeyModifiers)],
) -> Command {
    Command {
        name,
        keys,
        place,
        action: Action::Keys(press),
    }
}

const fn popover(name: &'static str, kind: Popover) -> Command {
    Command {
        name,
        keys: "",
        place: Place::Here,
        action: Action::Popover(kind),
    }
}

const fn window(name: &'static str, keys: &'static str, what: &'static str) -> Command {
    Command {
        name,
        keys,
        place: Place::Here,
        action: Action::Window(what),
    }
}

const fn open(name: &'static str, kind: &'static str) -> Command {
    Command {
        name,
        keys: "",
        place: Place::Here,
        action: Action::Open(kind),
    }
}

const fn layout(name: &'static str, action: Action) -> Command {
    Command {
        name,
        keys: "",
        place: Place::Here,
        action,
    }
}

use KeyCode::{BackTab, Char, Down, Enter, Esc, F, Left, Right, Tab, Up};
use Place::{Here, Kind, Program};

const ALT_SHIFT: KeyModifiers = ALT.union(SHIFT);
const CTRL_SHIFT: KeyModifiers = CTRL.union(SHIFT);
const CTRL_ALT: KeyModifiers = CTRL.union(ALT);
const CHART: Place = Kind("chart");
const WATCHLIST: Place = Kind("watchlist");
const DATA: Place = Kind("data");
const RUN: Place = Kind("backtest");
const RUNS: Place = Kind("runs");
const SWEEP: Place = Kind("sweep");
const LIVE: Place = Kind("live");
const ACCOUNT: Place = Kind("account");
const TICKET: Place = Kind("ticket");
const MONTE_CARLO: Place = Kind("monte-carlo");
const CORRELATION: Place = Kind("correlation");
const BASKET: Place = Kind("basket");
const CHARTS: Place = Kind("charts");
const MARKETS: Place = Kind("markets");
const SURFACE: Place = Kind("surface");
const OPTIONS: Place = Kind("options");
const ECONOMY: Place = Kind("economy");
const CALENDAR: Place = Kind("calendar");
const NEWS: Place = Kind("news");
const SIGNALS: Place = Kind("signals");
const GLOBE: Place = Kind("globe");
const COUNTRY: Place = Kind("country");
const REPLAY: Place = Kind("replay");
const ALERTS: Place = Kind("alerts");
const WIDGET: Place = Kind("widget");
const PORTFOLIO: Place = Kind("portfolio");
const WHATSAPP: Place = Kind("whatsapp");
const BROWSER: Place = Kind("browser");
const KWAMI: Place = Kind("kwami");
const TAPE: Place = Kind("tape");
const BOOK: Place = Kind("book");
const LIQUIDITY: Place = Kind("liquidity");
const FOOTPRINT: Place = Kind("footprint");
const STRATEGIES: Place = Kind("strategies");

#[rustfmt::skip] // A row each, to read as a table.
pub const COMMANDS: &[Command] = &[
    keys("Show every command", "F1", Here, &[(F(1), NONE)]),
    keys("Buy or sell the market in this pane", "F2", Here, &[(F(2), NONE)]),
    popover("Project: switch, open, new tab or window", Popover::Project),
    popover("Show the keys for the focused pane", Popover::Keys),
    popover("Runs: backtest, open a run, or go live", Popover::Runs),
    popover("Accounts: pick, open, pay into, reset or end one", Popover::Accounts),
    popover("Agent: open one, Claude Code's model and effort", Popover::Agent),
    popover("Skills: every agent's, on or off, into its pane", Popover::Skills),
    popover("Layout: split, zoom and quotes", Popover::Layout),
    popover("Change the theme or the accent color", Popover::Theme),
    popover("Stats: the data on disk, the machine and Quantika's use", Popover::Stats),

    keys("Split: a new pane on the right", "Alt+Shift+→", Here, &[(Right, ALT_SHIFT)]),
    keys("Split: a new pane below", "Alt+Shift+↓", Here, &[(Down, ALT_SHIFT)]),
    keys("Split: a new pane on the left", "Alt+Shift+←", Here, &[(Left, ALT_SHIFT)]),
    keys("Split: a new pane above", "Alt+Shift+↑", Here, &[(Up, ALT_SHIFT)]),
    keys("Split in two, one pane above the other", "Alt+-", Here, &[(Char('-'), ALT)]),
    keys("Choose what the focused pane shows", "Alt+T", Here, &[(Char('t'), ALT)]),
    keys("Zoom the focused pane", "Alt+Z", Here, &[(Char('z'), ALT)]),
    keys(
        "Link the focused pane, ① to ④: a symbol opened on a link shows in each pane on it",
        "Alt+L",
        Here,
        &[(Char('l'), ALT)],
    ),
    keys(
        "Move the focused pane: arrows swap it, R turns its split",
        "Alt+M",
        Here,
        &[(Char('m'), ALT)],
    ),
    layout("Give the panes even sizes", Action::Even),
    layout("Classic three panes: lists, programs, the rest", Action::Classic),
    keys("Close the focused pane", "Alt+W", Here, &[(Char('w'), ALT)]),
    keys("Reopen the pane closed last", "Alt+Shift+T", Here, &[(Char('T'), ALT_SHIFT)]),
    keys("Duplicate the focused pane", "Alt+Shift+D", Here, &[(Char('D'), ALT_SHIFT)]),
    keys("Rename the focused pane", "Alt+Shift+R", Here, &[(Char('R'), ALT_SHIFT)]),
    keys("Go to the pane on the right", "Alt+→", Here, &[(Right, ALT)]),
    keys("Go to the pane on the left", "Alt+←", Here, &[(Left, ALT)]),
    keys("Go to the pane above", "Alt+↑", Here, &[(Up, ALT)]),
    keys("Go to the pane below", "Alt+↓", Here, &[(Down, ALT)]),
    keys("Go to a pane by number", "Alt+1…9", Here, &[(Char('1'), ALT)]),
    keys("Previous pane", "Alt+PgUp", Here, &[(KeyCode::PageUp, ALT)]),
    keys("Next pane", "Alt+PgDn", Here, &[(KeyCode::PageDown, ALT)]),
    keys("Next pane (Quantika window: tap Alt, then →)", "Ctrl+Alt+→", Here, &[(Right, CTRL_ALT)]),
    keys("Previous pane (Quantika window: tap Alt, then ←)", "Ctrl+Alt+←", Here, &[(Left, CTRL_ALT)]),
    keys("First pane", "Alt+Home", Here, &[(KeyCode::Home, ALT)]),
    keys("Last pane", "Alt+End", Here, &[(KeyCode::End, ALT)]),
    keys("Resize the focused pane to the right", "Ctrl+Shift+→", Here, &[(Right, CTRL_SHIFT)]),
    keys("Resize the focused pane to the left", "Ctrl+Shift+←", Here, &[(Left, CTRL_SHIFT)]),
    keys("Resize the focused pane up", "Ctrl+Shift+↑", Here, &[(Up, CTRL_SHIFT)]),
    keys("Resize the focused pane down", "Ctrl+Shift+↓", Here, &[(Down, CTRL_SHIFT)]),

    keys("Screens: go to one, or add a desk: Crypto, Quant Lab…", "Alt+D", Here, &[(Char('d'), ALT)]),
    keys("Next screen", "Ctrl+Tab", Here, &[(Tab, CTRL)]),
    keys("Previous screen", "Ctrl+Shift+Tab", Here, &[(BackTab, CTRL_SHIFT)]),
    keys("Go to a screen by number, 9 the last", "Ctrl+1…9", Here, &[(Char('1'), CTRL)]),
    keys("New screen: a desk, a template or an empty one", "Ctrl+Shift+T", Here, &[(Char('T'), CTRL_SHIFT)]),
    keys("Rename the screen", "Alt+R", Here, &[(Char('r'), ALT)]),
    keys("Duplicate the screen", "Ctrl+Shift+D", Here, &[(Char('D'), CTRL_SHIFT)]),
    keys("Close the screen", "Ctrl+Shift+W", Here, &[(Char('W'), CTRL_SHIFT)]),
    keys("Reopen the screen closed last", "Ctrl+Shift+R", Here, &[(Char('R'), CTRL_SHIFT)]),
    layout("Put the screen back as its desk or template is", Action::ResetScreen),
    layout("Keep the screen as a template, for any project", Action::KeepScreen),
    layout("Save the screen to a file, to share", Action::ShareScreen),

    open("Open a chart", "chart"),
    open("Open the watchlist", "watchlist"),
    open("Open the world board: every kind of market at once", "world"),
    open("Open the markets: every one, by kind and country", "markets"),
    open("Open a surface: volatility or yields in 3D", "surface"),
    open("Open an options chain, with its greeks and smile", "options"),
    open("Open the economies: every country's figures and curves", "economy"),
    open("Open this week's economic calendar", "calendar"),
    open("Open the news", "news"),
    open("Open the globe: wars, disasters, straits and markets", "globe"),
    open("Open a country's page: warnings, markets, figures, odds and news", "country"),
    open("Open the signals: crosses, breakouts, spikes", "signals"),
    open("Open a tape: live quotes and trades", "tape"),
    open("Open an order book: live bids, asks and trades", "book"),
    open("Open an order surface: where the book rested, second by second", "liquidity"),
    open("Open a trade surface: footprint, volume profile and cumulative delta", "footprint"),
    open("Open the price alerts", "alerts"),
    open("Open the watchlist's correlation", "correlation"),
    open("Open a basket: its index and what each member did", "basket"),
    open("Open a grid of charts: the watchlist's, a basket's or a group's", "charts"),
    open("Open the strategies", "strategies"),
    open("Open the data and venues", "data"),
    open("Open a backtest", "backtest"),
    open("Open a sweep map", "sweep"),
    open("Open a Monte Carlo of a backtest", "monte-carlo"),
    open("Open a replay: a run or bars as they came", "replay"),
    open("Open the runs, to sort and compare", "runs"),
    open("Open the live run", "live"),
    open("Open the account: positions, orders and statement", "account"),
    open("Open an order ticket: buy or sell any market", "ticket"),
    open("Open the portfolio: what the accounts hold", "portfolio"),
    open("Open WhatsApp: your chats, once your phone scans a QR code", "whatsapp"),
    open("Open your email: read, write and reply, encrypted or Gmail", "email"),
    open("Open a browser: any web page or app, signed in between runs", "browser"),
    open("New terminal", "terminal").keyed("Alt+T 1"),
    open("New agent: Claude Code, Codex and more", "agent").keyed("Alt+T 2"),
    open("Open the VPNs: free and paid ones, on and off", "vpn").keyed("Alt+T 3"),
    open("Open all projects: copy, rename or archive one", "projects"),
    open("Open the system's use", "system"),
    open("Open a widget: charts an agent made for the project", "widget"),
    open("Kwami: an AI that knows and works Quantika", "kwami"),
    keys("Kwami: talk, or stop listening", "Alt+K", Here, &[(Char('k'), ALT)]),

    keys("Projects: go to one, or open another", "Alt+E", Here, &[(Char('e'), ALT)]),
    layout("Projects' bar: with their names, or thin", Action::FoldProjects),
    layout("Markets: charts, lists, order books, options", Action::Section(0)),
    layout("Crypto: what moves on its exchanges", Action::Section(1)),
    layout("Macro: economies, news, the calendar and the globe", Action::Section(2)),
    layout("Research: strategies, backtests and your data", Action::Section(3)),
    layout("Trading: orders, accounts, live runs and alerts", Action::Section(4)),
    layout("Agents: coding agents, Kwami and terminals", Action::Section(5)),
    layout("Apps & widgets: a browser, WhatsApp, email, VPNs and yours", Action::Section(6)),
    layout("Tools' panel: open beside the panes, or only its icons", Action::FoldTools),
    keys("Open another folder: the welcome", "Alt+O", Here, &[(Char('o'), ALT)]),
    window("New project tab: the welcome", "", "tab"),
    window("New window: the welcome", "", "window"),
    window("Next project tab", "AltGr+↓", "next"),
    window("Previous project tab", "AltGr+↑", "previous"),
    window("Reopen the project tab closed last", "", "reopen"),
    window("Duplicate the project tab", "", "duplicate"),
    window("Rename the project tab", "", "rename"),
    window("Close the project tab", "", "close"),
    window("Full screen, and back to the small window", "Alt+Enter", "fullscreen"),
    keys("Quit", "Ctrl+Q", Here, &[(Char('q'), CTRL)]),

    keys("Program: scroll back (Esc leaves)", "Alt+S", Program, &[(Char('s'), ALT)]),
    keys("Watchlist: buy or sell the one selected", "b", WATCHLIST, &[(Char('b'), NONE)]),
    keys("Watchlist: chart the selected symbol", "Enter", WATCHLIST, &[(Enter, NONE)]),
    keys("Watchlist: add a symbol", "a", WATCHLIST, &[(Char('a'), NONE)]),
    keys("Watchlist: remove the selected symbol", "d", WATCHLIST, &[(Char('d'), NONE)]),
    keys("Watchlist: fetch the selected's daily bars into Data", "f", WATCHLIST, &[(Char('f'), NONE)]),
    keys("Watchlist: an alert for the selected's price", "!", WATCHLIST, &[(Char('!'), NONE)]),
    keys("Watchlist: refresh the quotes", "r", WATCHLIST, &[(Char('r'), NONE)]),
    keys("Watchlist: change over a longer timeframe", "→", WATCHLIST, &[(Right, NONE)]),
    keys("Watchlist: change over a shorter timeframe", "←", WATCHLIST, &[(Left, NONE)]),
    keys("Strategies: backtest the selected one", "Enter", STRATEGIES, &[(Enter, NONE)]),
    keys("Strategies: build the project's again", "r", STRATEGIES, &[(Char('r'), NONE)]),
    keys("Data: chart the selected series", "Enter", DATA, &[(Enter, NONE)]),
    keys("Data: fetch a series", "n", DATA, &[(Char('n'), NONE)]),
    keys("Data: update the selected series", "f", DATA, &[(Char('f'), NONE)]),
    keys("Data: backtest the selected series", "b", DATA, &[(Char('b'), NONE)]),
    keys("Data: replay the selected series", "p", DATA, &[(Char('p'), NONE)]),
    keys("Data: the venues, or back to the series", "v", DATA, &[(Char('v'), NONE)]),
    keys("Chart: buy or sell its symbol", "b", CHART, &[(Char('b'), NONE)]),
    keys("Chart: another symbol", "Enter", CHART, &[(Enter, NONE)]),
    keys("Chart: the next timeframe", "]", CHART, &[(Char(']'), NONE)]),
    keys("Chart: the previous timeframe", "[", CHART, &[(Char('['), NONE)]),
    keys("Chart: an alert for its price, or its level's", "!", CHART, &[(Char('!'), NONE)]),
    keys("Chart: a level at the price under the mouse, or the cursor's close", "h", CHART, &[(Char('h'), NONE)]),
    keys("Chart: a trend line, from where t is pressed to where it's pressed again", "t", CHART, &[(Char('t'), NONE)]),
    keys("Chart: remove the level or line nearest the mouse, or the cursor's close", "d", CHART, &[(Char('d'), NONE)]),
    keys("Chart: zoom in", "+", CHART, &[(Char('+'), NONE)]),
    keys("Chart: zoom out", "-", CHART, &[(Char('-'), NONE)]),
    keys("Chart: candles, hollow, Heikin-Ashi, bars, a line or an area", "c", CHART, &[(Char('c'), NONE)]),
    keys("Chart: a log scale, or back", "g", CHART, &[(Char('g'), NONE)]),
    keys("Chart: indicators, over it or under it", "i", CHART, &[(Char('i'), NONE)]),
    keys("Chart: compare with another market", "a", CHART, &[(Char('a'), NONE)]),
    keys("Chart: by percent, own scales, ratio or spread", "v", CHART, &[(Char('v'), NONE)]),
    keys("Chart: compare with none", "x", CHART, &[(Char('x'), NONE)]),
    keys("Chart: a low-pass filter over it", "l", CHART, &[(Char('l'), NONE)]),
    keys("Chart: refresh it", "r", CHART, &[(Char('r'), NONE)]),
    keys("Alerts: add one", "a", ALERTS, &[(Char('a'), NONE)]),
    keys("Alerts: remove the selected one", "d", ALERTS, &[(Char('d'), NONE)]),
    keys("Alerts: have one that fired wait again", "r", ALERTS, &[(Char('r'), NONE)]),
    keys("Alerts: chart the selected's symbol", "Enter", ALERTS, &[(Enter, NONE)]),
    keys("Widget: run its program again", "r", WIDGET, &[(Char('r'), NONE)]),
    keys("Order: send it", "Enter", TICKET, &[(Enter, NONE)]),
    keys("Order: the next field, or the one before", "Tab ⇧Tab", TICKET, &[(Tab, NONE)]),
    keys("Order: another choice, such as sell or limit", "← →", TICKET, &[(Right, NONE)]),
    keys("Order: clear it", "Esc", TICKET, &[(Esc, NONE)]),
    keys("Account: trade the one selected", "b", ACCOUNT, &[(Char('b'), NONE)]),
    keys("Account: close the position, or cancel the order", "x", ACCOUNT, &[(Char('x'), NONE)]),
    keys("Account: the position's stop loss and target, or the order's price", "e", ACCOUNT, &[(Char('e'), NONE)]),
    keys("Account: reverse the position, or read OANDA's again", "r", ACCOUNT, &[(Char('r'), NONE)]),
    keys("Account: close every position, or cancel every order", "F", ACCOUNT, &[(Char('F'), NONE)]),
    keys("Account: chart the one selected, or open an account", "Enter", ACCOUNT, &[(Enter, NONE)]),
    keys("Account: positions, orders, fills or the statement", "] [", ACCOUNT, &[(Char(']'), NONE)]),
    keys("Account: the statement's month before, or after", "← →", ACCOUNT, &[(Left, NONE)]),
    keys("Account: pay cash in, or take it out", "$", ACCOUNT, &[(Char('$'), NONE)]),
    keys("Account: convert a currency to another", "c", ACCOUNT, &[(Char('c'), NONE)]),
    keys("Account: save the statement as a CSV in the project", "w", ACCOUNT, &[(Char('w'), NONE)]),
    keys("Account: the others, OANDA's too", "m", ACCOUNT, &[(Char('m'), NONE)]),
    keys("Account: open a new one", "n", ACCOUNT, &[(Char('n'), NONE)]),
    keys("Portfolio: the test accounts or the live ones", "m", PORTFOLIO, &[(Char('m'), NONE)]),
    keys("Portfolio: read the accounts again", "r", PORTFOLIO, &[(Char('r'), NONE)]),
    keys("Live: pick one of the project's bots to run", "b", LIVE, &[(Char('b'), NONE)]),
    keys("Live: keep the run as a bot of the project's", "w", LIVE, &[(Char('w'), NONE)]),
    keys("Widget: ask to run the project's widgets", "Enter", WIDGET, &[(Enter, NONE)]),
    keys("Browser: type an address or a search", "F6", BROWSER, &[(F(6), NONE)]),
    keys("Browser: load the page again", "F5", BROWSER, &[(F(5), NONE)]),
    keys("Browser: back", "F7", BROWSER, &[(F(7), NONE)]),
    keys("Browser: forward", "F8", BROWSER, &[(F(8), NONE)]),
    keys("Browser: close the pop-up", "F4", BROWSER, &[(F(4), NONE)]),
    keys("Browser: zoom in", "Alt+.", BROWSER, &[(Char('.'), ALT)]),
    keys("Browser: zoom out", "Alt+,", BROWSER, &[(Char(','), ALT)]),
    keys("Browser: the pages' own size", "Alt+0", BROWSER, &[(Char('0'), ALT)]),
    keys("Browser: open the page in a Chrome window, for what can't sign in here", "F9", BROWSER, &[(F(9), NONE)]),
    keys("Kwami: its controls: avatar, template and every setting", "F2", KWAMI, &[(F(2), NONE)]),
    keys("Kwami: its voices, to find, hear and choose", "F3", KWAMI, &[(F(3), NONE)]),
    keys("Widget globe: move over the Earth, or drag it", "← → ↑ ↓", WIDGET, &[(Left, NONE)]),
    keys("Widget globe: zoom in or out, or the wheel", "+ -", WIDGET, &[(Char('+'), NONE)]),
    keys("Widget globe: tip it toward the horizon", "t", WIDGET, &[(Char('t'), NONE)]),
    keys("Widget globe: the next map: satellite, streets, terrain, night", "m", WIDGET, &[(Char('m'), NONE)]),
    keys("Widget globe: go to the next or the previous feature", "] [", WIDGET, &[(Char(']'), NONE)]),
    keys("Widget globe: spin it, or stop", "Space", WIDGET, &[(Char(' '), NONE)]),
    keys("Widget globe: back to the view it says", "0", WIDGET, &[(Char('0'), NONE)]),
    keys("WhatsApp: link it, open the chat picked, or send", "Enter", WHATSAPP, &[(Enter, NONE)]),
    keys("WhatsApp: back to the chats, or clear the search", "Esc", WHATSAPP, &[(KeyCode::Esc, NONE)]),
    keys("WhatsApp: back to the chat open", "Tab", WHATSAPP, &[(KeyCode::Tab, NONE)]),
    keys("WhatsApp: sign out, pressed twice", "Ctrl+O", WHATSAPP, &[(Char('o'), CTRL)]),
    keys("Tape: buy or sell its symbol", "b", TAPE, &[(Char('b'), NONE)]),
    keys("Tape: another symbol", "Enter", TAPE, &[(Enter, NONE)]),
    keys("Tape: pause it to read, or go on", "p", TAPE, &[(Char('p'), NONE)]),
    keys("Tape: chart its symbol", "c", TAPE, &[(Char('c'), NONE)]),
    keys("Tape: connect again", "r", TAPE, &[(Char('r'), NONE)]),
    keys("Order book: buy or sell its symbol", "b", BOOK, &[(Char('b'), NONE)]),
    keys("Order book: another symbol", "Enter", BOOK, &[(Enter, NONE)]),
    keys("Order book: pause it to read, or go on", "p", BOOK, &[(Char('p'), NONE)]),
    keys("Order book: chart its symbol", "c", BOOK, &[(Char('c'), NONE)]),
    keys("Order book: connect again", "r", BOOK, &[(Char('r'), NONE)]),
    keys("Order surface: in 3D, or flat again", "3", LIQUIDITY, &[(Char('3'), NONE)]),
    keys("Order surface: turn it in 3D", "← →", LIQUIDITY, &[(Left, NONE)]),
    keys("Order surface: tip it in 3D", "↑ ↓", LIQUIDITY, &[(Up, NONE)]),
    keys("Order surface: spin it in 3D, or stop", "Space", LIQUIDITY, &[(Char(' '), NONE)]),
    keys("Order surface: zoom in 3D", "+ -", LIQUIDITY, &[(Char('+'), NONE)]),
    keys("Order surface: another symbol", "Enter", LIQUIDITY, &[(Enter, NONE)]),
    keys("Order surface: pause it to read, or go on", "p", LIQUIDITY, &[(Char('p'), NONE)]),
    keys("Order surface: chart its symbol", "c", LIQUIDITY, &[(Char('c'), NONE)]),
    keys("Order surface: connect again", "r", LIQUIDITY, &[(Char('r'), NONE)]),
    keys("Trade surface: another symbol", "Enter", FOOTPRINT, &[(Enter, NONE)]),
    keys("Trade surface: pause it to read, or go on", "p", FOOTPRINT, &[(Char('p'), NONE)]),
    keys("Trade surface: buy or sell its symbol", "b", FOOTPRINT, &[(Char('b'), NONE)]),
    keys("Trade surface: chart its symbol", "c", FOOTPRINT, &[(Char('c'), NONE)]),
    keys("Trade surface: connect again", "r", FOOTPRINT, &[(Char('r'), NONE)]),
    keys("Correlation: chart the row's symbol", "Enter", CORRELATION, &[(Enter, NONE)]),
    keys("Correlation: over 60, 120 or 250 days", "d", CORRELATION, &[(Char('d'), NONE)]),
    keys("Correlation: get the bars again", "r", CORRELATION, &[(Char('r'), NONE)]),
    keys("Basket: chart the row's member", "Enter", BASKET, &[(Enter, NONE)]),
    keys("Basket: another basket", "o", BASKET, &[(Char('o'), NONE)]),
    keys("Basket: over a month, three, a year or all its days", "d", BASKET, &[(Char('d'), NONE)]),
    keys("Basket: its chart's next or previous timeframe", "] [", BASKET, &[(Char(']'), NONE), (Char('['), NONE)]),
    keys("Basket: work it out again", "r", BASKET, &[(Char('r'), NONE)]),
    keys("Charts: chart the one selected", "Enter", CHARTS, &[(Enter, NONE)]),
    keys("Charts: of the watchlist or a basket", "o", CHARTS, &[(Char('o'), NONE)]),
    keys("Charts: a longer or a shorter timeframe", "] [", CHARTS, &[(Char(']'), NONE), (Char('['), NONE)]),
    keys("Markets: a grid of charts of the kind and country", "g", MARKETS, &[(Char('g'), NONE)]),
    keys("Markets: buy or sell the one selected", "b", MARKETS, &[(Char('b'), NONE)]),
    keys("Markets: chart the one selected", "Enter", MARKETS, &[(Enter, NONE)]),
    keys("Markets: a list, a heat map of moves or a map", "v", MARKETS, &[(Char('v'), NONE)]),
    keys("Markets: the next or the previous kind", "] [", MARKETS, &[(Char(']'), NONE)]),
    keys("Markets: the next or the previous country", "→ ←", MARKETS, &[(Right, NONE)]),
    keys("Markets: find one in the whole library", "/", MARKETS, &[(Char('/'), NONE)]),
    keys("Markets: watch the one selected", "a", MARKETS, &[(Char('a'), NONE)]),
    keys("Markets: fetch its daily bars", "f", MARKETS, &[(Char('f'), NONE)]),
    keys("Markets: fetch all theirs, or stop", "F", MARKETS, &[(Char('F'), NONE)]),
    keys("Markets: how they move together", "c", MARKETS, &[(Char('c'), NONE)]),
    keys("Markets: their signals", "s", MARKETS, &[(Char('s'), NONE)]),
    keys("Backtest: run another", "Enter", RUN, &[(Enter, NONE)]),
    keys("Backtest: edit it and run it again", "e", RUN, &[(Char('e'), NONE)]),
    keys("Backtest: a Monte Carlo of the run's trades", "m", RUN, &[(Char('m'), NONE)]),
    keys("Backtest: replay the run", "p", RUN, &[(Char('p'), NONE)]),
    keys("Backtest: delete the run", "x", RUN, &[(Char('x'), NONE)]),
    keys("Sweep map: backtest the selected cell, or run the sweep", "Enter", SWEEP, &[(Enter, NONE)]),
    keys("Sweep map: the next metric", "m", SWEEP, &[(Char('m'), NONE)]),
    keys("Sweep map: the next parameter across", "x", SWEEP, &[(Char('x'), NONE)]),
    keys("Sweep map: the next parameter down", "y", SWEEP, &[(Char('y'), NONE)]),
    keys("Sweep map: the best cell", "b", SWEEP, &[(Char('b'), NONE)]),
    keys("Sweep map: edit it and run it again", "e", SWEEP, &[(Char('e'), NONE)]),
    keys("Sweep map: run it again", "r", SWEEP, &[(Char('r'), NONE)]),
    keys("Sweep map: stop the sweep", "s", SWEEP, &[(Char('s'), NONE)]),
    keys("Sweep map: in 3D, or flat again", "3", SWEEP, &[(Char('3'), NONE)]),
    keys("Surface: turn it", "← →", SURFACE, &[(Left, NONE)]),
    keys("Surface: tip it", "↑ ↓", SURFACE, &[(Up, NONE)]),
    keys("Surface: spin it, or stop", "Space", SURFACE, &[(Char(' '), NONE)]),
    keys("Surface: zoom in or out", "+ -", SURFACE, &[(Char('+'), NONE)]),
    keys("Surface: the next or the previous", "] [", SURFACE, &[(Char(']'), NONE)]),
    keys("Surface: another symbol's options, or curve: and a country", "/", SURFACE, &[(Char('/'), NONE)]),
    keys("Surface: ask for it again", "r", SURFACE, &[(Char('r'), NONE)]),
    keys("Options: the strike above or below", "↑ ↓", OPTIONS, &[(Up, NONE)]),
    keys("Options: the call or the put", "← →", OPTIONS, &[(Left, NONE)]),
    keys("Options: the next expiry or the previous", "] [", OPTIONS, &[(Char(']'), NONE)]),
    keys("Options: chart the contract selected", "Enter", OPTIONS, &[(Enter, NONE)]),
    keys("Options: buy or sell the contract selected", "b", OPTIONS, &[(Char('b'), NONE)]),
    keys("Options: their volatility in 3D", "s", OPTIONS, &[(Char('s'), NONE)]),
    keys("Options: another symbol's", "/", OPTIONS, &[(Char('/'), NONE)]),
    keys("Options: ask for them again", "r", OPTIONS, &[(Char('r'), NONE)]),
    keys("Economy: chart the figure selected", "Enter", ECONOMY, &[(Enter, NONE)]),
    keys("Economy: countries' yield curves, or the table", "v", ECONOMY, &[(Char('v'), NONE)]),
    keys("Economy: the next country's curves or the previous", "] [", ECONOMY, &[(Char(']'), NONE)]),
    keys("Calendar: the news of the release selected", "Enter", CALENDAR, &[(Enter, NONE)]),
    keys("Calendar: one country's, or the next's", "] [", CALENDAR, &[(Char(']'), NONE)]),
    keys("Calendar: those that move markets more, or all", "i", CALENDAR, &[(Char('i'), NONE)]),
    keys("News: open the story selected", "Enter", NEWS, &[(Enter, NONE)]),
    keys("News: the next tab or the previous", "] [", NEWS, &[(Char(']'), NONE)]),
    keys("News: search it", "/", NEWS, &[(Char('/'), NONE)]),
    keys("Signals: buy or sell the one selected", "b", SIGNALS, &[(Char('b'), NONE)]),
    keys("Signals: chart the market selected", "Enter", SIGNALS, &[(Enter, NONE)]),
    keys("Signals: the next kind or the previous", "] [", SIGNALS, &[(Char(']'), NONE)]),
    keys("Signals: get the bars again", "r", SIGNALS, &[(Char('r'), NONE)]),
    keys("Globe: chart the first market the event touches", "Enter", GLOBE, &[(Enter, NONE)]),
    keys("Globe: the next event or the previous", "] [", GLOBE, &[(Char(']'), NONE)]),
    keys("Globe: the news of where the event is", "n", GLOBE, &[(Char('n'), NONE)]),
    keys("Globe: the event's source, in a browser pane", "o", GLOBE, &[(Char('o'), NONE)]),
    keys("Globe: the page of the event's country", "c", GLOBE, &[(Char('c'), NONE)]),
    keys("Globe: Claude Code's brief of the world, sourced", "b", GLOBE, &[(Char('b'), NONE)]),
    keys("Globe: one layer of events, the next, or all", "l", GLOBE, &[(Char('l'), NONE)]),
    keys("Globe: turn it, zoom, tilt, or the next map", "← → + t m", GLOBE, &[(Left, NONE)]),
    keys("Country: chart the line's market, or open its story", "Enter", COUNTRY, &[(Enter, NONE)]),
    keys("Country: the line's source, in a browser pane", "o", COUNTRY, &[(Char('o'), NONE)]),
    keys("Country: its news", "n", COUNTRY, &[(Char('n'), NONE)]),
    keys("Country: the next country or the one before", "] [", COUNTRY, &[(Char(']'), NONE)]),
    keys("Replay: play, or pause", "Space", REPLAY, &[(Char(' '), NONE)]),
    keys("Replay: on a bar (PgDn 20, End to the last)", "→", REPLAY, &[(Right, NONE)]),
    keys("Replay: back a bar (PgUp 20, Home to the first)", "←", REPLAY, &[(Left, NONE)]),
    keys("Replay: on to the next fill", "f", REPLAY, &[(Char('f'), NONE)]),
    keys("Replay: faster", "+", REPLAY, &[(Char('+'), NONE)]),
    keys("Replay: slower", "-", REPLAY, &[(Char('-'), NONE)]),
    keys("Replay: the run's next symbol", "s", REPLAY, &[(Char('s'), NONE)]),
    keys("Replay: another run or series", "Enter", REPLAY, &[(Enter, NONE)]),
    keys("Monte Carlo: run it, or draw others", "Enter", MONTE_CARLO, &[(Enter, NONE)]),
    keys("Monte Carlo: edit it and run it again", "e", MONTE_CARLO, &[(Char('e'), NONE)]),
    keys("Monte Carlo: stop it", "s", MONTE_CARLO, &[(Char('s'), NONE)]),
    keys("Runs: open the selected one", "Enter", RUNS, &[(Enter, NONE)]),
    keys("Runs: mark the selected one to compare its equity", "Space", RUNS, &[(Char(' '), NONE)]),
    keys("Runs: sort by the next column", "s", RUNS, &[(Char('s'), NONE)]),
    keys("Runs: a Monte Carlo of the selected one", "m", RUNS, &[(Char('m'), NONE)]),
    keys("Runs: replay the selected one", "p", RUNS, &[(Char('p'), NONE)]),
    keys("Runs: backtest a new one", "n", RUNS, &[(Char('n'), NONE)]),
    keys("Runs: delete the selected one", "x", RUNS, &[(Char('x'), NONE)]),
    keys("Live: edit the run and start it", "e", LIVE, &[(Char('e'), NONE)]),
    keys("Live: start the run, or follow the one going", "Enter", LIVE, &[(Enter, NONE)]),
    keys("Live: stop the run, which keeps it", "s", LIVE, &[(Char('s'), NONE)]),
];

/// The footer's buttons, each with the command it runs. Those that open a popover get a ▴.
pub const FOOTER: [(&str, &str); 8] = [
    ("Project", "Project: switch, open, new tab or window"),
    ("Keys", "Show the keys for the focused pane"),
    ("Runs", "Runs: backtest, open a run, or go live"),
    ("Agent", "Agent: open one, Claude Code's model and effort"),
    ("Skills", "Skills: every agent's, on or off, into its pane"),
    ("Layout", "Layout: split, zoom and quotes"),
    ("Theme", "Change the theme or the accent color"),
    (
        "Stats",
        "Stats: the data on disk, the machine and Quantika's use",
    ),
];

/// The command that opens `kind`'s popover.
pub fn popover_command(kind: Popover) -> Option<&'static Command> {
    (COMMANDS.iter()).find(|command| matches!(command.action, Action::Popover(k) if k == kind))
}

pub fn named(name: &str) -> Option<&'static Command> {
    COMMANDS.iter().find(|command| command.name == name)
}

#[cfg(test)]
#[path = "../tests/unit/keymap.rs"]
mod tests;
