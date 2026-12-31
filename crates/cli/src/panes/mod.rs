//! What a pane can show. [`KINDS`] lists it all: the grid that asks what a new pane shows, the
//! saved sessions and the tests read it from there. Each kind is a [`View`] in a
//! file of its own, with what only its pane needs; what several panes need is in [`Shared`].

mod account;
mod alerts;
mod bars;
mod basket;
mod book;
pub mod browser;
mod calendar;
mod chart;
mod charts;
pub mod companion;
mod correlation;
mod country;
mod data;
mod economy;
mod feed;
mod footprint;
pub mod globe;
mod job;
mod kwami;
mod liquidity;
pub mod live;
mod markets;
mod monte_carlo;
mod news;
pub mod options;
mod pictures;
mod portfolio;
mod program;
mod projects;
mod replay;
mod run;
mod runs;
pub mod signals;
mod strategies;
pub mod surface;
mod sweep;
mod system;
mod tape;
mod ticket;
mod watchlist;
pub mod whatsapp;
mod widget;
mod world;

use std::any::Any;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::SyncSender;
use std::thread;
use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind};
use quantika_core::time::{SECOND, now};
use quantika_core::{Interval, Ts};
use quantika_data::live::Tick;
use quantika_data::oanda::Env;
use quantika_data::yahoo::{LastPrice, Quote};
use quantika_data::{Catalog, RunInfo, SeriesInfo, Watch};
use quantika_run::project::{self, Info};
use ratatui::Frame;
use ratatui::layout::{Position, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Cell, Paragraph, TableState, Wrap};
use serde_json::{Value, json};

use crate::accounts::Accounts;
use crate::app::Event;
use crate::modal::Trades;
use crate::oanda::{self, Act};
use crate::term::{self, Terminals};
use crate::theme::{self, MUTED};
use crate::ui::{self, Column, TabHits};
use crate::usage::Usage;

pub use account::{Account, ask_cash};
pub use bars::TIMEFRAMES;
pub use basket::BasketPane;
pub use chart::{Chart, Study};
pub use charts::{Charts, Of};
pub use companion::Companion;
pub use live::LiveRun;
pub use monte_carlo::MonteCarlo;
pub use program::Program;
pub use projects::Projects;
pub use replay::Replay;
pub use run::RunPane;
pub use sweep::Sweep;
pub use tape::Tape;
pub use widget::Widget;

/// Something a pane can show.
pub struct Kind {
    /// What a saved session calls it.
    pub key: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    /// Its icon: what's drawn, in `currentColor`, inside a 24 by 24 SVG.
    pub icon: &'static str,
    /// A character in its place, where the terminal draws no pictures.
    pub glyph: &'static str,
    /// Opens it as `saved`, by [`View::saved`], or afresh when that's null.
    open: Open,
}

type Open = fn(&mut Shared, &Value) -> Result<Box<dyn View>, String>;

/// Everything a pane can show, in the order the grid offers it.
pub const KINDS: &[Kind] = &[
    Kind {
        key: "chart",
        name: "Chart",
        about: "A symbol's price, as candles or a line",
        icon: r#"<path d="M7 3v4M7 15v5M17 5v3M17 16v3"/><rect x="4.5" y="7" width="5" height="8" rx="1"/><rect x="14.5" y="8" width="5" height="8" rx="1" fill="currentColor"/>"#,
        glyph: "▟",
        open: |_, saved| Ok(Box::new(Chart::open(saved))),
    },
    Kind {
        key: "world",
        name: "World board",
        about: "Every kind of market at once, all over the world",
        icon: r#"<circle cx="12" cy="12" r="9"/><path d="M6.500 14.500l3.500-3.500 2.500 2.500 5-5.500"/><path d="M14 8h3.500v3.500"/>"#,
        glyph: "⊙",
        open: |_, _| Ok(Box::<world::Board>::default()),
    },
    Kind {
        key: "watchlist",
        name: "Watchlist",
        about: "Live prices of the symbols you follow",
        icon: r#"<path d="M2 12s3.6-6.5 10-6.5S22 12 22 12s-3.6 6.5-10 6.5S2 12 2 12z"/><circle cx="12" cy="12" r="3"/>"#,
        glyph: "◉",
        open: |_, _| Ok(Box::new(watchlist::Watchlist::default())),
    },
    Kind {
        key: "markets",
        name: "Markets",
        about: "Every market, by kind and country",
        icon: r#"<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c2.800 2.500 4 5.500 4 9s-1.200 6.500-4 9c-2.800-2.500-4-5.500-4-9s1.200-6.500 4-9z"/>"#,
        glyph: "⊕",
        open: |_, saved| Ok(Box::new(markets::Markets::open(saved))),
    },
    Kind {
        key: "surface",
        name: "Surface",
        about: "Volatility and yields in 3D",
        icon: r#"<path d="M3 15c3-7 5-9 8-4s5 5 10-3"/><path d="M3 15l4 5h14l0-8"/><path d="M7 20c2-4 4-5 6-2s4 2 8-6"/>"#,
        glyph: "◭",
        open: |_, saved| Ok(Box::new(surface::Surface::open(saved))),
    },
    Kind {
        key: "options",
        name: "Options",
        about: "A chain's prices, volatility and greeks",
        icon: r#"<path d="M3 6h6l6 12h6"/><path d="M14 6h7"/>"#,
        glyph: "⌥",
        open: |_, saved| Ok(Box::new(options::Options::open(saved))),
    },
    Kind {
        key: "economy",
        name: "Economy",
        about: "Every country's figures and curves",
        icon: r#"<rect x="3" y="4" width="18" height="16" rx="1"/><path d="M3 10h18M3 15h18M9 4v16M15 4v16"/>"#,
        glyph: "⊞",
        open: |_, saved| Ok(Box::new(economy::Economy::open(saved))),
    },
    Kind {
        key: "calendar",
        name: "Calendar",
        about: "This week's economic releases",
        icon: r#"<rect x="3" y="5" width="18" height="16" rx="2"/><path d="M3 10h18M8 3v4M16 3v4"/><circle cx="12" cy="15" r="2"/>"#,
        glyph: "◷",
        open: |_, saved| Ok(Box::new(calendar::Calendar::open(saved))),
    },
    Kind {
        key: "news",
        name: "News",
        about: "Headlines of the world, a country or a symbol",
        icon: r#"<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M7 9h10M7 13h10M7 17h6"/>"#,
        glyph: "¶",
        open: |_, saved| Ok(Box::new(news::News::open(saved))),
    },
    Kind {
        key: "globe",
        name: "Globe",
        about: "Wars, disasters, straits and markets on the Earth",
        icon: r#"<circle cx="11" cy="13" r="8"/><path d="M3 13h16M11 5c2.400 2.200 3.500 4.900 3.500 8s-1.100 5.800-3.500 8c-2.400-2.200-3.500-4.900-3.500-8s1.100-5.800 3.500-8z"/><path d="M20 2v6" stroke-width="2.500"/>"#,
        glyph: "♁",
        open: |_, saved| Ok(Box::new(globe::World::open(saved))),
    },
    Kind {
        key: "country",
        name: "Country",
        about: "A country's warnings, markets, odds and news",
        icon: r#"<path d="M5 21V3"/><path d="M5 4h12l-2.500 4L17 12H5"/>"#,
        glyph: "⚑",
        open: |_, saved| Ok(Box::new(country::Page::open(saved))),
    },
    Kind {
        key: "signals",
        name: "Signals",
        about: "Crosses, breakouts and spikes",
        icon: r#"<path d="M3 12h4l3-8 4 16 3-8h4"/>"#,
        glyph: "↯",
        open: |_, saved| Ok(Box::new(signals::Signals::open(saved))),
    },
    Kind {
        key: "tape",
        name: "Tape",
        about: "A symbol's live quotes and trades",
        icon: r#"<path d="M3 6h9M3 12h13M3 18h7"/><path d="M18 9V3.5M15.8 5.7L18 3.5l2.2 2.2M18 15v5.5M15.8 18.3l2.2 2.2 2.2-2.2"/>"#,
        glyph: "⇅",
        open: |_, saved| Ok(Box::new(Tape::open(saved))),
    },
    Kind {
        key: "book",
        name: "Order Book",
        about: "A symbol's live bids, asks and trades",
        icon: r#"<path d="M3 4h7M3 7.500h11M3 11h16"/><path d="M3 14h17M3 17.500h12M3 21h6"/>"#,
        glyph: "▤",
        open: |_, saved| Ok(Box::new(Tape::book(saved))),
    },
    Kind {
        key: "liquidity",
        name: "Order Surface",
        about: "Where a symbol's book rested, second by second",
        icon: r#"<path d="M3 3v18h18"/><path d="M7 6h3M12 6h5M7 9h8M7 12h3M13 12h6M7 15h10M7 18h4M14 18h5"/>"#,
        glyph: "▦",
        open: |_, saved| Ok(Box::new(Tape::surface(saved))),
    },
    Kind {
        key: "footprint",
        name: "Trade Surface",
        about: "What traded at each price, bar by bar",
        icon: r#"<path d="M3 3v18h18"/><path d="M7 7h4v3H7zM13 9h4v3h-4zM7 12h4v3H7zM13 14h4v3h-4z"/>"#,
        glyph: "▥",
        open: |_, saved| Ok(Box::new(Tape::trades(saved))),
    },
    Kind {
        key: "correlation",
        name: "Correlation",
        about: "How the watchlist moves together",
        icon: r#"<circle cx="9" cy="12" r="6"/><circle cx="15" cy="12" r="6"/><path d="M12 6.800a6 6 0 0 1 0 10.400a6 6 0 0 1 0-10.400z" fill="currentColor"/>"#,
        glyph: "≈",
        open: |_, saved| Ok(Box::new(correlation::Correlation::open(saved))),
    },
    Kind {
        key: "basket",
        name: "Basket",
        about: "A basket's index and what each member did",
        icon: r#"<path d="M3 10h18l-2 10H5z"/><path d="M8 10l4-6 4 6"/><path d="M9 14v3M12 14v3M15 14v3"/>"#,
        glyph: "◫",
        open: |_, saved| Ok(Box::new(basket::BasketPane::open(saved))),
    },
    Kind {
        key: "charts",
        name: "Charts",
        about: "A grid of charts of a watchlist, basket or group",
        icon: r#"<rect x="3" y="3" width="8" height="8" rx="1"/><rect x="13" y="3" width="8" height="8" rx="1"/><rect x="3" y="13" width="8" height="8" rx="1"/><rect x="13" y="13" width="8" height="8" rx="1"/><path d="M4.500 9l2-2.500 1.500 1.500 2-3M14.500 19l2-3 1.500 1 2-2.500"/>"#,
        glyph: "▦",
        open: |_, saved| Ok(Box::new(charts::Charts::open(saved))),
    },
    Kind {
        key: "strategies",
        name: "Strategies",
        about: "Quantika's and yours, ready to backtest",
        icon: r#"<circle cx="6" cy="6" r="2.5"/><circle cx="6" cy="18" r="2.5"/><circle cx="18" cy="8" r="2.5"/><path d="M6 8.5v7M18 10.5c0 4-6 3-11 5.5"/>"#,
        glyph: "⑂",
        open: |_, _| Ok(Box::new(strategies::Strategies::default())),
    },
    Kind {
        key: "data",
        name: "Data",
        about: "The bars you have, and where more come from",
        icon: r#"<ellipse cx="12" cy="5.5" rx="8" ry="2.8"/><path d="M4 5.5v13c0 1.6 3.6 2.8 8 2.8s8-1.2 8-2.8v-13M4 12c0 1.6 3.6 2.8 8 2.8s8-1.2 8-2.8"/>"#,
        glyph: "≡",
        open: |_, saved| Ok(Box::new(data::Data::open(saved))),
    },
    Kind {
        key: "backtest",
        name: "Backtest",
        about: "Run a strategy over the past and see how it did",
        icon: r#"<path d="M3 12a9 9 0 1 0 3-6.7"/><path d="M3 4v4.5h4.5M12 7.5V12l3.5 2"/>"#,
        glyph: "↺",
        open: |_, saved| Ok(Box::new(RunPane::open(saved))),
    },
    Kind {
        key: "replay",
        name: "Replay",
        about: "Watch a run or a chart unfold, bar by bar",
        icon: r#"<path d="M9 8.5v7l6-3.500z" fill="currentColor"/><circle cx="12" cy="12" r="9"/>"#,
        glyph: "▸",
        open: |_, saved| Ok(Box::new(replay::Replay::open(saved))),
    },
    Kind {
        key: "sweep",
        name: "Sweep map",
        about: "Try every mix of a strategy's parameters",
        icon: r#"<rect x="3.5" y="3.5" width="17" height="17" rx="1.5"/><path d="M9.2 3.5v17M14.8 3.5v17M3.5 9.2h17M3.5 14.8h17"/><path d="M9.2 9.2h5.6v5.6H9.2zM14.8 3.5h5.7v5.7h-5.7z" fill="currentColor"/>"#,
        glyph: "▩",
        open: |_, saved| Ok(Box::new(Sweep::open(saved))),
    },
    Kind {
        key: "monte-carlo",
        name: "Monte Carlo",
        about: "How much of a backtest was luck",
        icon: r#"<path d="M3 13c5-1 9-4 18-9M3 13c6-.3 11-1.500 18-3M3 13c6 .5 11 1.500 18 3M3 13c5 1.500 9 4.500 18 7"/><circle cx="3.500" cy="13" r="1.500" fill="currentColor"/>"#,
        glyph: "∝",
        open: |_, saved| Ok(Box::new(MonteCarlo::open(saved))),
    },
    Kind {
        key: "runs",
        name: "Runs",
        about: "Every backtest, to sort and compare",
        icon: r#"<path d="M4 20V11M10 20V4M16 20v-6M21 20H3"/>"#,
        glyph: "▤",
        open: |_, _| Ok(Box::new(runs::Runs::default())),
    },
    Kind {
        key: "live",
        name: "Live",
        about: "The live run: its account, orders and log",
        icon: r#"<circle cx="12" cy="12" r="2" fill="currentColor"/><path d="M8 16a5.7 5.7 0 0 1 0-8M16 8a5.7 5.7 0 0 1 0 8M5 19a10 10 0 0 1 0-14M19 5a10 10 0 0 1 0 14"/>"#,
        glyph: "●",
        open: |_, _| Ok(Box::new(live::Live::default())),
    },
    Kind {
        key: "alerts",
        name: "Alerts",
        about: "Be told when a price gets where you say",
        icon: r#"<path d="M6 16.500V11a6 6 0 0 1 12 0v5.500l1.500 2h-15z"/><path d="M10 21h4"/>"#,
        glyph: "!",
        open: |_, _| Ok(Box::new(alerts::Alerts::default())),
    },
    Kind {
        key: "account",
        name: "Account",
        about: "Your positions, orders and statement",
        icon: r#"<rect x="3" y="6" width="18" height="13" rx="2"/><path d="M3 10h18M15 14.5h3"/>"#,
        glyph: "$",
        open: |_, saved| Ok(Box::new(Account::open(saved))),
    },
    Kind {
        key: "ticket",
        name: "Order",
        about: "Buy or sell any market, with a stop and a target",
        icon: r#"<path d="M4 3h12l4 4v14H4z"/><path d="M8 9h5M8 13h8M8 17h4"/><path d="M17 14.500v5M14.500 17h5"/>"#,
        glyph: "±",
        open: |_, saved| Ok(Box::new(ticket::Ticket::open(saved))),
    },
    Kind {
        key: "portfolio",
        name: "Portfolio",
        about: "What your accounts hold, venue by venue",
        icon: r#"<path d="M19 7V4a1 1 0 0 0-1-1H5a2 2 0 0 0 0 4h15a1 1 0 0 1 1 1v4h-3a2 2 0 0 0 0 4h3a1 1 0 0 0 1-1v-2a1 1 0 0 0-1-1"/><path d="M3 5v14a2 2 0 0 0 2 2h15a1 1 0 0 0 1-1v-4"/>"#,
        glyph: "◈",
        open: |_, saved| Ok(Box::new(portfolio::Portfolio::open(saved))),
    },
    Kind {
        key: "whatsapp",
        name: "WhatsApp",
        about: "Your chats, once your phone scans a QR code",
        icon: r#"<path d="M21 11.500a8.500 8.500 0 0 1-12.300 7.600L3 21l1.900-5.700A8.500 8.500 0 1 1 21 11.500z"/><circle cx="8.500" cy="11.500" r="1" fill="currentColor"/><circle cx="12.500" cy="11.500" r="1" fill="currentColor"/><circle cx="16.500" cy="11.500" r="1" fill="currentColor"/>"#,
        glyph: "✆",
        open: |_, saved| Ok(Box::new(whatsapp::WhatsApp::open(saved))),
    },
    Kind {
        key: "email",
        name: "Email",
        about: "Your mail, encrypted or through Gmail",
        icon: r#"<rect x="3" y="5" width="18" height="14" rx="2"/><path d="M3.500 7l8.500 6 8.500-6"/>"#,
        glyph: "✉",
        open: |_, saved| Ok(Box::new(Companion::open(&companion::EMAIL, saved)?)),
    },
    Kind {
        key: "browser",
        name: "Browser",
        about: "Any web page or app, signed in between runs",
        icon: r#"<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M3 9h18"/><circle cx="6" cy="6.500" r="0.800" fill="currentColor"/><circle cx="8.700" cy="6.500" r="0.800" fill="currentColor"/>"#,
        glyph: "◰",
        open: |_, saved| Ok(Box::new(browser::Web::open(saved)?)),
    },
    Kind {
        key: "vpn",
        name: "VPN",
        about: "Free and paid VPNs, on and off",
        icon: r#"<path d="M12 3l7 3v5c0 4.500-3 8.500-7 10-4-1.500-7-5.500-7-10V6z"/><path d="M9 12l2 2 4-4"/>"#,
        glyph: "◈",
        open: |_, saved| Ok(Box::new(Companion::open(&companion::VPN, saved)?)),
    },
    Kind {
        key: "terminal",
        name: "Terminal",
        about: "A shell in the project's folder",
        icon: r#"<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M7 9l3 3-3 3M13 15h4"/>"#,
        glyph: ">",
        open: |shared, saved| Program::open(shared, term::Kind::Shell, saved),
    },
    Kind {
        key: "agent",
        name: "Agent",
        about: "Claude Code, Codex and more coding agents",
        icon: r#"<rect x="5" y="8" width="14" height="11" rx="2"/><path d="M12 8V4M9.5 4h5M9.5 13v1.5M14.5 13v1.5M2.5 12v4M21.5 12v4"/>"#,
        glyph: "@",
        open: program::Agents::open,
    },
    Kind {
        key: "kwami",
        name: "Kwami",
        about: "An AI that works Quantika for you",
        icon: r#"<path d="M12 3c4.5 0 8.5 3.5 8 8.5S16.5 21 12 21s-8.5-4-8-9.5S7.5 3 12 3z"/><path d="M7.5 12c2.5-2 6.5-2 9 0M8.5 16c2 1.2 5 1.2 7 0"/>"#,
        glyph: "◉",
        open: |shared, _| Ok(Box::new(kwami::Kwami::open(shared))),
    },
    Kind {
        key: "widget",
        name: "Widget",
        about: "Charts an agent makes for this project",
        icon: r#"<rect x="3" y="3" width="7" height="9" rx="1"/><rect x="14" y="3" width="7" height="5" rx="1"/><rect x="14" y="12" width="7" height="9" rx="1"/><rect x="3" y="16" width="7" height="5" rx="1"/>"#,
        glyph: "◫",
        open: |shared, saved| Ok(Box::new(Widget::open(shared, saved))),
    },
    Kind {
        key: "projects",
        name: "Projects",
        about: "Every project: open, copy, rename or archive one",
        icon: r#"<path d="M3 7.5V18a1.5 1.5 0 0 0 1.5 1.5h15A1.5 1.5 0 0 0 21 18V9a1.5 1.5 0 0 0-1.5-1.5H12L10 5H4.5A1.5 1.5 0 0 0 3 6.5z"/><path d="M7 12h10M7 15.5h6"/>"#,
        glyph: "▤",
        open: |shared, _| Ok(Box::new(projects::Projects::new(shared))),
    },
    Kind {
        key: "system",
        name: "System",
        about: "What the machine and Quantika are using",
        icon: r#"<rect x="7" y="7" width="10" height="10" rx="1.5"/><path d="M10 3v4M14 3v4M10 17v4M14 17v4M3 10h4M3 14h4M17 10h4M17 14h4"/>"#,
        glyph: "▦",
        open: |_, _| Ok(Box::new(system::System)),
    },
];

/// The kind a session calls `key`. A Claude Code's pane is saved as `claude`, and so is what
/// opens one on a job: an agent's.
pub fn kind(key: &str) -> Option<&'static Kind> {
    let key = if key == "claude" { "agent" } else { key };
    KINDS.iter().find(|kind| kind.key == key)
}

/// A key a pane takes, as its row of actions shows it: `f Fetch`.
pub type Action = (&'static str, KeyCode);

/// What a pane shows. The pane around it, [`Pane`], draws its border, title and actions.
pub trait View: Any {
    /// Its row in [`KINDS`].
    fn key(&self) -> &'static str;

    /// What it shows now: a symbol, a run.
    fn title(&self, _: &Shared) -> String {
        kind(self.key()).map_or_else(String::new, |kind| kind.name.to_owned())
    }

    /// Its keys' names, for its header, if it has any.
    fn actions(&self) -> &'static [Action] {
        &[]
    }

    /// What to ask as soon as someone picks it: a new chart's symbol.
    fn opened(&self) -> Cmd {
        Cmd::None
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, focused: bool, shared: &mut Shared);

    fn on_key(&mut self, key: KeyEvent, shared: &mut Shared) -> Cmd;

    fn on_mouse(&mut self, _: MouseEvent, _: &mut Shared) -> Cmd {
        Cmd::None
    }

    /// Takes text pasted while it has the focus.
    fn on_paste(&mut self, _: &str, _: &mut Shared) {}

    /// Gets what it shows, while it's on the screen, if it's due. Returns whether it changed.
    fn tend(&mut self, _: &mut Shared) -> bool {
        false
    }

    /// Whether it's tended even while the Quantika window shows another project.
    fn restless(&self) -> bool {
        false
    }

    /// The symbols whose prices it shows, which come live while it's on screen, to
    /// [`Shared::live_prices`].
    fn follows(&self, _: &Shared) -> Vec<String> {
        Vec::new()
    }

    /// The keys of a mode it's in, for the footer.
    fn hints(&self, _: &Shared) -> Option<&'static str> {
        None
    }

    /// What it needs to open the same again. Asked every second.
    fn saved(&self, _: &Shared) -> Value {
        json!({})
    }

    /// What opens another like it.
    fn copied(&self, shared: &Shared) -> Value {
        self.saved(shared)
    }

    /// The market selected in it, which `b` and F2 trade.
    fn market(&self, shared: &Shared) -> Option<String> {
        let symbol = self.saved(shared)["symbol"].as_str()?.to_owned();
        Some(symbol).filter(|symbol| !symbol.is_empty())
    }

    /// Lets go of what only it uses. Returns what reopens it.
    fn close(&mut self, shared: &mut Shared) -> Value {
        self.saved(shared)
    }

    /// Whether it already shows what opening its kind as `saved` would.
    fn shows(&self, _: &Value) -> bool {
        true
    }
}

/// A command and its arguments: `buy`, `AAPL`, `25`.
pub type Words = Vec<String>;

/// What a key or click in a pane asks of the app.
pub enum Cmd {
    None,
    /// Chart this symbol, at this timeframe if given, and whether to go there.
    Chart(String, Option<usize>, bool),
    /// Ask for a price to be told of, of this symbol if given.
    AskAlert(Option<String>),
    /// An alert came or went, so other symbols' prices may be needed.
    AlertsChanged,
    /// Tell this in the footer.
    Say(String),
    /// Ask for a symbol whose trades to follow.
    AskTape,
    /// Ask for a symbol to chart.
    AskChart,
    /// Ask for the period of the chart's low-pass filter, which is this one's.
    AskLowPass(Option<usize>),
    /// Ask which indicator to turn on or off on the focused chart.
    AskIndicators,
    /// Ask which basket the focused Basket pane shows.
    AskBasket,
    /// Ask what the focused grid of charts shows.
    AskCharts,
    /// Ask for a market to set beside the focused chart's.
    AskCompare,
    /// Ask for a line for the focused pane: what to say it is, and the one now.
    AskLine(String, String),
    AskWatch,
    Unwatch(String),
    /// The watchlist's quotes, now.
    Refresh,
    /// The watchlist's change over a longer timeframe, or a shorter one.
    Timeframe(isize),
    Fetch(String, Interval),
    AskFetch,
    /// A backtest to edit before it runs: this one, or else like the last.
    AskBacktest(Option<String>),
    /// A backtest of this strategy, over what the last one was, to edit before it runs.
    AskStrategy(&'static str),
    /// A sweep to edit before it runs: this one, or else around the last backtest.
    AskSweep(Option<String>),
    /// Run this backtest.
    Backtest(String),
    /// A Monte Carlo to edit before it runs: this one, or else of the last backtest.
    AskMonteCarlo(Option<String>),
    /// Ask for a run or a stored series to replay.
    AskReplay,
    /// Replay a run, or a stored series by its symbol and its interval.
    ReplayRun(i64),
    ReplayBars(String, Interval),
    /// The Monte Carlo of this run's trades.
    MonteCarlo(i64),
    /// Build the project's strategies again.
    BuildStrategies,
    OpenRun(i64),
    /// The run's backtest, to edit and run again.
    EditRun(i64),
    DeleteRun(i64),
    /// The live run to start, to edit.
    EditLive,
    /// Start the live run, or attach to the one going.
    StartLive,
    StopLive,
    /// An OANDA account's pane.
    Account(Env),
    /// Close or cancel something on an OANDA account, once asked.
    OandaAct(Env, Act),
    /// Run these commands on the accounts of virtual money, then say this, if anything, or else
    /// what the last of them said.
    Trade(String, Vec<Words>),
    /// The same, for what they answer to this question: typed, over this, or with none a yes.
    AskTrade(String, Option<String>, Trades),
    /// Open an account, by its form.
    OpenAccount,
    /// Pick another account, or do something to the one the app shows.
    Accounts,
    /// Fill in an order for the pane's market.
    Order,
    /// Run this in the pane.
    Run(term::Kind),
    /// The actions that didn't fit their row.
    More,
    /// Asks the user whether the project's widgets may run its programs.
    Trust,
    /// Adds this to the watchlist.
    Watch(Watch),
    /// Shows a pane of this, as saved: one that shows it already, or else a new one.
    Show(Value),
    /// Asks which of the project's bots runs next, and the name to keep the next run by.
    Bots,
    /// Opens the project in this folder, asking first if that closes programs.
    OpenProject(PathBuf),
    /// Renames the project open here to this, once the app has closed, and reopens it there.
    RenameHere(PathBuf),
    SaveBot,
}

/// What more than one pane needs.
pub struct Shared {
    pub root: PathBuf,
    /// The settings file: in a test, its own.
    pub config: PathBuf,
    /// The quantika-cli that runs what needs a process of its own.
    pub quantika: PathBuf,
    pub tx: SyncSender<Event>,
    pub catalog: Catalog,
    /// The catalog's series, and its backtest runs, newest first.
    pub series: Vec<SeriesInfo>,
    pub runs: Vec<RunInfo>,
    /// The runs' equity, as they're compared.
    curves: HashMap<i64, Vec<(Ts, f64)>>,
    /// Quantika's strategies and the project's, as they were last built.
    pub strategies: Vec<Info>,
    /// The watchlist's quotes, what their changes are over, an index into `yahoo::TIMEFRAMES`,
    /// and whether the last request for them failed.
    pub quotes: Vec<Quote>,
    /// The last price of each symbol of the watchlist's and the alerts' that Yahoo has one for.
    pub prices: HashMap<String, LastPrice>,
    /// The prices that came live since the panes were last tended, the newest of each symbol:
    /// of the watchlist's, and of what the panes on screen follow.
    pub live_prices: HashMap<String, Tick>,
    pub timeframe: usize,
    pub offline: bool,
    pub bars: bars::Cache,
    pub live: LiveRun,
    /// The OANDA accounts, practice's and live's.
    pub oanda: [oanda::View; 2],
    /// The accounts of virtual money.
    pub accounts: Accounts,
    pub terms: Terminals,
    /// What the data home holds, and what the machine and Quantika use.
    pub stats: Vec<String>,
    pub usage: Usage,
    /// Whether the user let this project's widgets run its programs.
    pub trusted: bool,
    /// The Chrome the browser panes show pages of.
    pub browser: crate::browser::Browser,
    /// Where the mouse was last, in pixels, where the terminal says: the Quantika window.
    pub pointer: Option<(u32, u32)>,
    /// Where a crosshair follows the pointer, as last drawn: a move there draws again.
    pub crosshairs: Vec<ratatui::layout::Rect>,
    /// Where a popup covers the panes, as it was last drawn. A picture sent under it would
    /// cover it in the Quantika window, which marks a picture's every cell as it comes.
    pub covered: ratatui::layout::Rect,
    /// The project's Kwami, while a pane shows it.
    pub kwami: std::rc::Weak<crate::kwami::Kwami>,
    /// Whether what's done now was asked through the socket, not by the user's own keys.
    pub from_socket: bool,
    /// Each symbol's live feed, while a pane has it.
    feeds: HashMap<String, std::sync::Weak<feed::Feed>>,
}

impl Shared {
    pub fn new(root: PathBuf, catalog: Catalog, tx: SyncSender<Event>) -> Shared {
        Shared {
            terms: Terminals::new(root.clone(), tx.clone()),
            accounts: Accounts::new(match cfg!(test) {
                true => root.join("accounts"),
                false => quantika_run::prices::folder(),
            }),
            root,
            config: crate::session::config_path(),
            quantika: match cfg!(test) {
                // Never the tests' own program.
                true => "/bin/false".into(),
                false => std::env::current_exe().unwrap_or_else(|_| "quantika-cli".into()),
            },
            tx,
            catalog,
            series: Vec::new(),
            runs: Vec::new(),
            curves: HashMap::new(),
            strategies: Vec::new(),
            quotes: Vec::new(),
            prices: HashMap::new(),
            live_prices: HashMap::new(),
            timeframe: quantika_data::yahoo::D1,
            offline: false,
            bars: bars::Cache::default(),
            live: LiveRun::new(),
            oanda: Default::default(),
            stats: Vec::new(),
            usage: Usage::default(),
            trusted: false,
            browser: crate::browser::Browser::Off,
            pointer: None,
            crosshairs: Vec::new(),
            covered: ratatui::layout::Rect::default(),
            kwami: std::rc::Weak::new(),
            from_socket: false,
            feeds: HashMap::new(),
        }
    }

    /// Quantika's strategies and the project's, with the parameters of those built.
    pub fn all_strategies(&self) -> Vec<Info> {
        let mut all = project::unbuilt(&self.root);
        for info in &mut all {
            if let Some(known) = self.strategies.iter().find(|known| known.name == info.name) {
                *info = *known;
            }
        }
        all
    }

    /// Builds the project's strategies on a thread of its own, if it has any, for their
    /// parameters.
    pub fn build_strategies(&self) {
        if project::names(&self.root).is_empty() {
            return;
        }
        let (quantika, root) = (self.quantika.clone(), self.root.clone());
        let tx = self.tx.clone();
        thread::spawn(move || {
            let _ = tx.send(Event::Strategies(project::built(&quantika, &root)));
        });
    }
}

/// A pane: what it shows, the name it was given, if any, and where its actions were drawn.
/// Backtested by itself when a pane that shows runs opens and there are none, for it to show.
pub const SAMPLE: &str = "sma_cross --symbols SPY";

/// The panes that show runs, which [`SAMPLE`] is for.
pub const SHOW_RUNS: [&str; 5] = ["backtest", "replay", "monte-carlo", "sweep", "runs"];

/// What a browser opens on when nothing says: every stock of the S&P 500 by its day.
const MARKETS_PAGE: &str = "https://finviz.com/map";

/// `saved`, with what its pane shows when it says nothing: a symbol everyone follows, the newest
/// run, or [`SAMPLE`] for those that run one. Never nothing.
fn blank(shared: &Shared, mut saved: Value) -> Value {
    let none = |saved: &Value, key: &str| saved[key].is_null() || saved[key] == "";
    let newest = shared.runs.iter().max_by_key(|run| run.id);
    let spec = || newest.map_or(SAMPLE.to_owned(), |run| run.spec.clone());
    match saved["pane"].as_str().unwrap_or_default() {
        "chart" if none(&saved, "symbol") => saved["symbol"] = json!("^GSPC"),
        "ticket" if none(&saved, "symbol") => saved["symbol"] = json!("AAPL"),
        "tape" | "book" | "liquidity" | "footprint" if none(&saved, "symbol") => {
            saved["symbol"] = json!("binance:BTCUSDT")
        }
        "backtest" if none(&saved, "run") => saved["run"] = json!(newest.map(|run| run.id)),
        "replay" if none(&saved, "run") && none(&saved, "symbol") => {
            saved["run"] = json!(newest.map(|run| run.id));
        }
        "monte-carlo" if none(&saved, "spec") => saved["spec"] = json!(spec()),
        // Each parameter tried around the one it has, as the form does.
        "sweep" if none(&saved, "spec") => {
            let form =
                crate::form::Form::new(crate::form::Kind::Sweep, &spec(), shared.all_strategies());
            saved["spec"] = json!(form.words().join(" "));
        }
        "browser" if none(&saved, "url") => saved["url"] = json!(MARKETS_PAGE),
        _ => {}
    }
    saved
}

pub struct Pane {
    pub view: Box<dyn View>,
    pub name: Option<String>,
    /// The link it's on, 1 to 4: a symbol a pane on it opens shows in each one on it.
    pub link: Option<u8>,
    actions: TabHits,
}

/// The links' badges.
pub const LINKS: [&str; 4] = ["①", "②", "③", "④"];

impl Pane {
    pub fn new(view: Box<dyn View>) -> Pane {
        Pane {
            view,
            name: None,
            link: None,
            actions: TabHits::default(),
        }
    }

    /// One that shows nothing yet.
    pub fn empty() -> Pane {
        Pane::new(Box::new(Empty))
    }

    /// Opens what `saved`, by [`Pane::saved`], says, or what [`blank`] has it show.
    pub fn open(shared: &mut Shared, saved: &Value) -> Result<Pane, String> {
        let key = saved["pane"].as_str().unwrap_or_default();
        if key.is_empty() {
            return Ok(Pane::empty()); // As it was left.
        }
        let kind = kind(key).ok_or_else(|| format!("no pane shows {key:?}"))?;
        let saved = &blank(shared, saved.clone());
        let mut pane = Pane::new((kind.open)(shared, saved)?);
        pane.name = saved["name"].as_str().map(str::to_owned);
        let link = saved["link"].as_u64().filter(|link| (1..=4).contains(link));
        pane.link = link.map(|link| link as u8);
        Ok(pane)
    }

    pub fn saved(&self, shared: &Shared) -> Value {
        self.labeled(self.view.saved(shared))
    }

    /// What opens another like it.
    pub fn copied(&self, shared: &Shared) -> Value {
        self.labeled(self.view.copied(shared))
    }

    /// Ends what it runs. Returns what reopens it.
    pub fn close(&mut self, shared: &mut Shared) -> Value {
        let saved = self.view.close(shared);
        self.labeled(saved)
    }

    fn labeled(&self, mut saved: Value) -> Value {
        saved["pane"] = json!(self.view.key());
        if let Some(name) = &self.name {
            saved["name"] = json!(name);
        }
        if let Some(link) = self.link {
            saved["link"] = json!(link);
        }
        saved
    }

    /// Its view, if it's a `V`.
    pub fn is<V: View>(&self) -> Option<&V> {
        (self.view.as_ref() as &dyn Any).downcast_ref()
    }

    pub fn is_mut<V: View>(&mut self) -> Option<&mut V> {
        (self.view.as_mut() as &mut dyn Any).downcast_mut()
    }

    pub fn title(&self, shared: &Shared) -> String {
        (self.name.clone()).unwrap_or_else(|| self.view.title(shared))
    }

    /// How many of its actions its row shows, before the … for the rest.
    pub fn actions_shown(&self) -> usize {
        let all = self.view.actions().len();
        self.actions
            .0
            .iter()
            .filter(|(index, _)| *index < all)
            .count()
    }

    /// Where the action `code` presses was drawn.
    pub fn action_rect(&self, code: KeyCode) -> Option<Rect> {
        let index = (self.view.actions().iter()).position(|action| action.1 == code)?;
        self.actions.rect(index)
    }

    /// The key and the name of the action that's drawn at `at`.
    pub fn action_said(&self, at: Position) -> Option<String> {
        let index = self.actions.at(at.x, at.y)?;
        let title = self
            .view
            .actions()
            .get(index)
            .map_or("… The rest", |action| action.0);
        let (key, name) = title.split_once(' ')?;
        Some(format!("{name} ({key})"))
    }

    /// The key of the action clicked, or `None` in it for the … that stands for the rest.
    pub fn action_at(&self, mouse: MouseEvent) -> Option<Option<KeyCode>> {
        if mouse.kind != MouseEventKind::Down(MouseButton::Left) {
            return None;
        }
        let index = self.actions.at(mouse.column, mouse.row)?;
        Some(self.view.actions().get(index).map(|action| action.1))
    }

    /// Draws what it shows in `area`, and its actions at the right of `head`, what its header has
    /// left for them: nothing, unless it has the keys.
    pub fn draw(
        &mut self,
        frame: &mut Frame,
        head: Rect,
        area: Rect,
        focused: bool,
        shared: &mut Shared,
    ) {
        self.actions = TabHits::default();
        let actions = self.view.actions();
        if !head.is_empty() && !actions.is_empty() {
            let titles: Vec<&str> = actions.iter().map(|(title, _)| *title).collect();
            self.actions = ui::draw_actions(frame, &titles, head);
        }
        if !area.is_empty() {
            self.view.draw(frame, area, focused, shared);
        }
    }
}

/// A pane nothing was picked for.
struct Empty;

impl View for Empty {
    fn key(&self) -> &'static str {
        ""
    }

    fn title(&self, _: &Shared) -> String {
        "empty".into()
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, _: bool, _: &mut Shared) {
        hint(
            frame,
            area,
            "Alt+T picks what this pane shows. Alt+Shift+←→↑↓ splits it.",
        );
    }

    fn on_key(&mut self, _: KeyEvent, _: &mut Shared) -> Cmd {
        Cmd::None
    }

    fn shows(&self, _: &Value) -> bool {
        false
    }
}

/// Says in gray what to do in an empty pane or list.
fn hint(frame: &mut Frame, area: Rect, text: &str) {
    let text = Paragraph::new(text).style(Style::new().fg(MUTED));
    frame.render_widget(text.wrap(Wrap { trim: true }), area);
}

/// Where a pane keeps what it was last told of `name`: in its project's data.
fn kept_path(shared: &Shared, name: &str) -> PathBuf {
    let file = format!("{}.json", crate::tools::escape(name));
    shared.catalog.home().join("kept").join(file)
}

/// What a pane was last told of `name`, as it kept it, and when, in unix seconds: to open on,
/// offline too.
fn kept(shared: &Shared, name: &str) -> Option<(i64, Value)> {
    let text = std::fs::read_to_string(kept_path(shared, name)).ok()?;
    let mut json: Value = serde_json::from_str(&text).ok()?;
    Some((json["at"].as_i64()?, json["kept"].take()))
}

/// Keeps `value` as what a pane was told of `name` now, for [`kept`]. Written whole beside it,
/// then put in its place, so a reader never finds half of it.
fn keep(shared: &Shared, name: &str, value: Value) {
    let path = kept_path(shared, name);
    let line = json!({"at": now() / SECOND, "kept": value}).to_string();
    let part = path.with_extension(format!("{}.part", std::process::id()));
    let written = (path.parent().map_or(Ok(()), std::fs::create_dir_all))
        .and_then(|()| std::fs::write(&part, line))
        .and_then(|()| std::fs::rename(&part, &path));
    if written.is_err() {
        let _ = std::fs::remove_file(&part);
    }
}

/// How old what's shown is, when it's what was kept at `at`.
fn kept_line(at: i64, offline: bool) -> String {
    let since = widget::since(at, now() / SECOND);
    let then = if offline {
        "offline"
    } else {
        "asking again…"
    };
    format!("Kept {since} · {then}")
}

/// A table's selected row, and where its rows were drawn, for clicks.
#[derive(Default)]
struct List {
    state: TableState,
    rows: Rect,
}

impl List {
    /// The selected row of `len`.
    fn selected(&self, len: usize) -> Option<usize> {
        let last = len.checked_sub(1)?;
        Some(self.state.selected().unwrap_or(0).min(last))
    }

    fn step(&mut self, by: isize, len: usize) {
        if let Some(at) = self.selected(len) {
            let at = at.saturating_add_signed(by).min(len - 1);
            self.state.select(Some(at));
        }
    }

    /// Moves the selection over `len` rows. Returns whether `code` is one of the keys that do.
    fn on_key(&mut self, code: KeyCode, len: usize) -> bool {
        let by = match code {
            KeyCode::Up | KeyCode::Char('k') => -1,
            KeyCode::Down | KeyCode::Char('j') => 1,
            KeyCode::PageUp => -10,
            KeyCode::PageDown => 10,
            KeyCode::Home => isize::MIN,
            KeyCode::End => isize::MAX,
            _ => return false,
        };
        self.step(by, len);
        true
    }

    /// The wheel moves the selection and a click on a row selects it. Returns whether one was
    /// clicked, and if so, whether it was selected already.
    fn on_mouse(&mut self, mouse: MouseEvent, len: usize) -> Option<bool> {
        match mouse.kind {
            MouseEventKind::ScrollUp => self.step(-1, len),
            MouseEventKind::ScrollDown => self.step(1, len),
            MouseEventKind::Down(MouseButton::Left)
                if self.rows.contains((mouse.column, mouse.row).into()) =>
            {
                let at = self.state.offset() + usize::from(mouse.row - self.rows.y);
                if at < len {
                    let again = self.state.selected() == Some(at);
                    self.state.select(Some(at));
                    return Some(again);
                }
            }
            _ => {}
        }
        None
    }

    /// Draws `rows` with those of `columns` that fit.
    fn draw<'a>(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        focused: bool,
        columns: Vec<Column<'a>>,
        rows: Vec<Vec<Cell<'a>>>,
    ) {
        self.state.select(self.selected(rows.len()));
        self.rows = Rect {
            y: area.y + 1,
            height: area.height.saturating_sub(1),
            ..area
        };
        let table = ui::table(area, columns, rows);
        frame.render_stateful_widget(table, area, &mut self.state);
        if let Some(at) = self.state.selected() {
            let down = at.saturating_sub(self.state.offset());
            ui::select(frame.buffer_mut(), self.rows, down, focused);
        }
    }
}

/// A pane's prices that just changed, which show it for a moment: the last one drawn of each
/// symbol, and if it moved, whether that was up and when.
#[derive(Default)]
struct Flashes(HashMap<String, (f64, Option<(bool, Instant)>)>);

impl Flashes {
    /// The least a flash lasts: until the next of the app's ticks after it, a second apart.
    const LAST: Duration = Duration::from_millis(500);

    /// How `symbol`'s `price` shows now: on green once it went up, or on red.
    fn style(&mut self, symbol: &str, price: f64) -> Style {
        let (last, moved) = (self.0.entry(symbol.to_owned())).or_insert((price, None));
        if *last != price {
            *moved = Some((price > *last, Instant::now()));
            *last = price;
        }
        match moved {
            Some((up, _)) => {
                let color = if *up { theme::RISE } else { theme::FALL };
                Style::new().bg(theme::ground(Some(color), 0.4))
            }
            None => Style::new(),
        }
    }

    /// Ends those that showed long enough. Returns whether any did, for the pane to draw again.
    fn end(&mut self) -> bool {
        let mut ended = false;
        for (_, moved) in self.0.values_mut() {
            if moved.is_some_and(|(_, at)| at.elapsed() >= Flashes::LAST) {
                (*moved, ended) = (None, true);
            }
        }
        ended
    }
}

/// A number, or its column's name, at the right of its column.
fn right<'a>(text: impl Into<Line<'a>>) -> Cell<'a> {
    Cell::from(text.into().right_aligned())
}

fn muted<'a>(text: impl Into<Span<'a>>) -> Cell<'a> {
    Cell::from(text.into().style(Style::new().fg(MUTED)))
}

// Their stand-ins for programs are shell scripts.
#[cfg(all(test, unix))]
#[path = "../../tests/unit/panes.rs"]
mod tests;
