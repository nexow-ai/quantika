//! The example projects: seven dashboards full of data, made once in the projects folder's
//! `Examples`, each with its layout, its bots and its agents' prompts. A new install gets them
//! when it's told where projects go, and opens World Markets; one that had projects before gets
//! them the first time this version starts. `examples` in the settings says which set was made,
//! so one deleted stays deleted, and the welcome offers to make it again.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use quantika_data::os;
use quantika_data::{Catalog, PROJECT_HOME};
use serde_json::{Value, json};

use crate::{session, welcome};

/// The folder in the projects folder they're made in.
pub const FOLDER: &str = "Examples";
/// The setting with the set last made, and this set's number: a set with more examples would be
/// 2, and make only those.
const KEY: &str = "examples";
const VERSION: u64 = 1;

pub struct Example {
    pub name: &'static str,
    pub about: &'static str,
    /// Its panes, as a session saves them.
    layout: fn() -> Value,
    /// A backtest to run the first time it opens, once its symbols' daily bars are fetched,
    /// for its sweep and its Monte Carlo to go on to, or "".
    first: &'static str,
    /// Its bots, by name, with the words after `quantika-cli live`.
    bots: &'static [(&'static str, &'static str)],
    /// What to ask its agents, for its AGENTS.md.
    prompts: &'static [&'static str],
}

fn across(share: f64, left: Value, right: Value) -> Value {
    json!({"split": "across", "share": share, "parts": [left, right]})
}

fn down(share: f64, top: Value, bottom: Value) -> Value {
    json!({"split": "down", "share": share, "parts": [top, bottom]})
}

fn markets(category: &str, region: &str, view: &str) -> Value {
    json!({"pane": "markets", "category": category, "region": region, "view": view})
}

fn chart(symbol: &str, timeframe: &str, candles: bool) -> Value {
    let style = if candles { "candles" } else { "area" };
    json!({"pane": "chart", "symbol": symbol, "timeframe": timeframe, "style": style})
}

fn pane(kind: &str, state: Value) -> Value {
    let mut pane = json!({"pane": kind});
    for (key, value) in state.as_object().into_iter().flatten() {
        pane[key] = value.clone();
    }
    pane
}

/// A built-in tool's pane, of `values`.
fn tool(name: &str, values: &[&str]) -> Value {
    json!({"pane": "widget", "tool": name, "values": values})
}

/// A desk's name, and its layout, as a session saves one.
pub type Desk = (&'static str, fn() -> Value);

/// The screen every project starts on, the same in each: the world's markets, what moves and
/// what's happening.
pub const HOME: &str = "Home";

/// Home as it is until the user changes it.
pub fn home() -> Value {
    across(
        0.7,
        down(
            0.62,
            pane("world", json!({})),
            across(
                0.55,
                markets("stocks", "US", "map"),
                tool("movers", &["stocks"]),
            ),
        ),
        down(
            0.45,
            pane("globe", json!({})),
            down(
                0.5,
                pane("news", json!({"topic": "world"})),
                pane("calendar", json!({"region": "all", "impact": "medium"})),
            ),
        ),
    )
}

/// The screens a new project has: Home, shown, then the desks to trade and to see what's held.
pub fn new_session(root: &Path) -> Value {
    let desk = |name: &str| {
        let (_, layout) = DESKS.iter().find(|(desk, _)| *desk == name)?;
        Some(json!({"name": name, "layout": layout(), "focus": 0}))
    };
    let mut session = session_of(root, home());
    session[crate::app::HOME_KEY] = json!(true);
    session["dashboard"] = json!(HOME);
    session["place"] = json!(0);
    session["dashboards"] = ["Trade", "Portfolio"]
        .into_iter()
        .filter_map(desk)
        .collect();
    session
}

/// The gallery's dashboards, each of what Quantika has: Alt+D adds one to a project.
pub const DESKS: [Desk; 13] = [
    // On one link: what's picked in the watchlist or the account is what's charted and ordered.
    ("Trade", || {
        let linked = |kind, state| {
            let mut pane = pane(kind, state);
            pane["link"] = 1.into();
            pane
        };
        let daily = json!({"symbol": "AAPL", "timeframe": "1d", "candles": true});
        across(
            0.24,
            linked("watchlist", json!({})),
            across(
                0.56,
                down(0.6, linked("chart", daily), linked("account", json!({}))),
                linked("ticket", json!({"symbol": "AAPL"})),
            ),
        )
    }),
    // What the accounts hold, and how it moves together.
    ("Portfolio", || {
        across(
            0.5,
            down(
                0.5,
                pane("portfolio", json!({})),
                pane("account", json!({"tab": "statement"})),
            ),
            down(
                0.55,
                pane("correlation", json!({"days": 120})),
                pane("alerts", json!({})),
            ),
        )
    }),
    ("Overview", || {
        across(
            0.28,
            pane("watchlist", json!({})),
            across(
                0.52,
                down(
                    0.6,
                    chart("^GSPC", "1d", true),
                    pane("news", json!({"topic": "world"})),
                ),
                down(0.55, tool("indices", &[]), tool("movers", &["binance"])),
            ),
        )
    }),
    ("Crypto", || {
        across(
            0.34,
            down(
                0.5,
                tool("movers", &["binance"]),
                tool("movers", &["hyperliquid"]),
            ),
            across(
                0.6,
                down(
                    0.62,
                    chart("binance:BTCUSDT", "1h", true),
                    pane("tape", json!({"symbol": "binance:BTCUSDT"})),
                ),
                down(
                    0.5,
                    pane(
                        "signals",
                        json!({"category": "crypto", "region": "binance"}),
                    ),
                    pane("news", json!({"topic": "crypto"})),
                ),
            ),
        )
    }),
    ("Equities", || {
        across(
            0.5,
            down(
                0.6,
                markets("stocks", "US", "map"),
                markets("indices", "US", "list"),
            ),
            down(
                0.55,
                chart("SPY", "1d", true),
                across(
                    0.5,
                    pane("signals", json!({"category": "stocks", "region": "US"})),
                    pane("news", json!({"topic": "US"})),
                ),
            ),
        )
    }),
    ("Rates & Macro", || {
        across(
            0.5,
            down(0.55, tool("curve", &["world"]), pane("economy", json!({}))),
            down(
                0.5,
                pane("calendar", json!({"region": "all", "impact": "medium"})),
                markets("bonds", "US", "list"),
            ),
        )
    }),
    ("FX & Commodities", || {
        across(
            0.4,
            down(
                0.5,
                markets("forex", "EU", "list"),
                markets("commodities", "metals", "list"),
            ),
            down(
                0.5,
                across(
                    0.5,
                    chart("EURUSD=X", "1d", true),
                    chart("GC=F", "1d", true),
                ),
                across(
                    0.5,
                    markets("commodities", "energy", "list"),
                    pane("calendar", json!({"region": "all", "impact": "high"})),
                ),
            ),
        )
    }),
    ("World", || {
        across(
            0.6,
            down(
                0.65,
                pane("globe", json!({})),
                pane("news", json!({"topic": "world"})),
            ),
            down(
                0.3,
                tool("indices", &[]),
                down(
                    0.65,
                    pane("country", json!({"code": "US"})),
                    pane("calendar", json!({"region": "all", "impact": "medium"})),
                ),
            ),
        )
    }),
    ("Order Flow", || {
        across(
            0.5,
            down(
                0.6,
                chart("binance:BTCUSDT", "1m", true),
                pane("tape", json!({"symbol": "binance:BTCUSDT"})),
            ),
            down(
                0.5,
                pane("tape", json!({"symbol": "binance:ETHUSDT"})),
                tool("movers", &["binance-usdm"]),
            ),
        )
    }),
    ("Quant Lab", || {
        across(
            0.34,
            down(0.5, pane("strategies", json!({})), pane("runs", json!({}))),
            down(
                0.5,
                pane("backtest", json!({})),
                across(
                    0.5,
                    pane("sweep", json!({})),
                    pane("monte-carlo", json!({})),
                ),
            ),
        )
    }),
    ("Risk", || {
        across(
            0.5,
            down(
                0.5,
                pane("portfolio", json!({})),
                pane("account", json!({})),
            ),
            down(
                0.5,
                pane("correlation", json!({"days": 120})),
                pane("monte-carlo", json!({})),
            ),
        )
    }),
    ("Bots", || {
        across(
            0.55,
            down(0.6, pane("live", json!({})), pane("runs", json!({}))),
            down(0.5, pane("account", json!({})), pane("alerts", json!({}))),
        )
    }),
    ("Research", || {
        across(
            0.5,
            down(
                0.55,
                pane("news", json!({"topic": "world"})),
                pane("signals", json!({})),
            ),
            down(0.5, pane("kwami", json!({})), pane("browser", json!({}))),
        )
    }),
];

/// Quant Lab's sweep and Monte Carlo: sma_cross over SPY and QQQ, once their bars have come.
const SWEEP: &str = "sma_cross --symbols SPY,QQQ fast=5,10,20,30,40 slow=50,100,150,200,250";
const PATHS: &str = "sma_cross --symbols SPY,QQQ --paths 2000";

pub const EXAMPLES: [Example; 7] = [
    Example {
        name: "World Markets",
        about: "Every country's indices, the US's stocks on a map, the S&P 500, the world's \
            news, this week's economic calendar and how the watchlist moves together.",
        layout: || {
            across(
                0.55,
                down(
                    0.62,
                    markets("indices", "US", "list"),
                    across(
                        0.5,
                        pane("news", json!({"topic": "world"})),
                        pane("calendar", json!({"region": "all", "impact": "medium"})),
                    ),
                ),
                down(
                    0.62,
                    chart("^GSPC", "1d", true),
                    across(
                        0.5,
                        markets("stocks", "US", "map"),
                        pane("correlation", json!({"days": 120})),
                    ),
                ),
            )
        },
        first: "",
        bots: &[],
        prompts: &[
            "Which of the world's indices are up most this year, and what moved them?",
            "Open Japan's stocks as a map, then chart the one that moved most today.",
            "Write a widget that shows the S&P 500 against the Nikkei 225, both from 100.",
        ],
    },
    Example {
        name: "Crypto Desk",
        about: "Binance's coins and Hyperliquid's perpetuals, Bitcoin's hourly chart and live \
            trades, the coins' signals, and two paper bots to start from the Live pane.",
        layout: || {
            across(
                0.38,
                down(
                    0.55,
                    markets("crypto", "binance", "list"),
                    markets("crypto-futures", "hyperliquid", "list"),
                ),
                across(
                    0.6,
                    down(
                        0.6,
                        chart("binance:BTCUSDT", "1h", true),
                        pane(
                            "signals",
                            json!({"category": "crypto", "region": "binance"}),
                        ),
                    ),
                    down(
                        0.55,
                        pane("tape", json!({"symbol": "binance:BTCUSDT"})),
                        pane("live", json!({})),
                    ),
                ),
            )
        },
        first: "",
        bots: &[
            (
                "sma-btc",
                "sma_cross --symbols binance:BTCUSDT --interval 1h --paper",
            ),
            (
                "hold-majors",
                "buy_hold --symbols binance:BTCUSDT,binance:ETHUSDT,binance:SOLUSDT --interval 1h --paper",
            ),
        ],
        prompts: &[
            "Backtest sma_cross on binance:BTCUSDT 1h over the last year and explain how it did.",
            "Start the sma-btc paper bot and tell me each time it trades.",
            "Which of Hyperliquid's perpetuals moved most today, and on what volume?",
        ],
    },
    Example {
        name: "Options & Volatility",
        about: "SPY's options chain with its greeks and smile, bitcoin's and SPY's implied \
            volatility as surfaces in 3D, the VIX beside Deribit's DVOL, and every volatility \
            index.",
        layout: || {
            across(
                0.5,
                down(
                    0.6,
                    pane("options", json!({"symbol": "SPY"})),
                    across(
                        0.5,
                        chart("^VIX", "1d", false),
                        chart("deribit:BTC-DVOL", "1d", false),
                    ),
                ),
                down(
                    0.62,
                    across(
                        0.5,
                        pane("surface", json!({"symbol": "deribit:BTC"})),
                        pane("surface", json!({"symbol": "SPY"})),
                    ),
                    markets("volatility", "US", "list"),
                ),
            )
        },
        first: "",
        bots: &[],
        prompts: &[
            "Where is SPY's volatility smile steepest, and what does that say about demand?",
            "Compare bitcoin's implied volatility with what it has moved over the last month.",
            "Which expiry of SPY's options is the cheapest to buy a month's protection with?",
        ],
    },
    Example {
        name: "Rates & Macro",
        about: "Every country's rates, inflation, jobs and growth, the US yield curve's history \
            in 3D, yield curves now and a year ago, the week's releases, the 10-year yield and \
            the US's bonds.",
        layout: || {
            across(
                0.5,
                down(
                    0.55,
                    pane("economy", json!({"view": "table", "country": "US"})),
                    across(
                        0.5,
                        pane("calendar", json!({"region": "all", "impact": "high"})),
                        chart("^TNX", "1d", false),
                    ),
                ),
                down(
                    0.5,
                    pane("surface", json!({"symbol": "curve:US"})),
                    across(
                        0.5,
                        pane("economy", json!({"view": "curves", "country": "US"})),
                        markets("bonds", "US", "list"),
                    ),
                ),
            )
        },
        first: "",
        bots: &[],
        prompts: &[
            "Which countries' yield curves are inverted now, and since when?",
            "Chart US inflation against the policy rate since 2015 and say what changed.",
            "What on this week's calendar could move the dollar most?",
        ],
    },
    Example {
        name: "Meme Coins",
        about: "Binance's meme coins and Hyperliquid's on a map, PEPE's hourly chart and live \
            trades, their signals and crypto's news.",
        layout: || {
            across(
                0.4,
                down(
                    0.5,
                    markets("memes", "binance", "list"),
                    markets("memes", "hyperliquid", "map"),
                ),
                across(
                    0.6,
                    down(
                        0.6,
                        chart("binance:PEPEUSDT", "1h", true),
                        pane("signals", json!({"category": "memes", "region": "binance"})),
                    ),
                    down(
                        0.5,
                        pane("tape", json!({"symbol": "binance:PEPEUSDT"})),
                        pane("news", json!({"topic": "crypto"})),
                    ),
                ),
            )
        },
        first: "",
        bots: &[],
        prompts: &[
            "Which meme coins had a spike in volume today, and did the price follow?",
            "Write a strategy that buys a new 52-week high and backtest it on binance:PEPEUSDT.",
            "Find meme coins trending on Solana's exchanges with dex: and chart the first.",
        ],
    },
    Example {
        name: "FX & Commodities",
        about: "The euro's crosses over a day to a year, metals on a map, energy's prices, EURUSD's \
            chart, the releases that move markets most and how the crosses move together.",
        layout: || {
            across(
                0.5,
                down(
                    0.42,
                    markets("forex", "EU", "deltas"),
                    across(
                        0.5,
                        markets("commodities", "metals", "map"),
                        markets("commodities", "energy", "list"),
                    ),
                ),
                down(
                    0.6,
                    chart("EURUSD=X", "1d", true),
                    across(
                        0.5,
                        pane("calendar", json!({"region": "all", "impact": "high"})),
                        pane("correlation", json!({"category": "forex", "region": "EU"})),
                    ),
                ),
            )
        },
        first: "",
        bots: &[],
        prompts: &[
            "How has gold moved against the dollar this year, and with real yields?",
            "Which of the euro's crosses move together most, and which least?",
            "Backtest sma_cross on EURUSD=X daily since 2010 with 1 bp of fees.",
        ],
    },
    Example {
        name: "Quant Lab",
        about: "Claude Code and the strategies; sma_cross backtested on SPY and QQQ, swept and \
            drawn in 3D, its Monte Carlo, and every run. The bars are fetched the first time it \
            opens, and the backtest, the sweep and the Monte Carlo run once they're in.",
        layout: || {
            across(
                0.5,
                down(
                    0.6,
                    pane("claude", json!({})),
                    pane("strategies", json!({})),
                ),
                down(
                    0.5,
                    pane("sweep", json!({"spec": SWEEP, "3d": true})),
                    across(
                        0.5,
                        pane("monte-carlo", json!({"spec": PATHS})),
                        pane("runs", json!({})),
                    ),
                ),
            )
        },
        first: "sma_cross --symbols SPY,QQQ",
        bots: &[],
        prompts: &[
            "Write a strategy that buys when the RSI is under 30 and sells over 70, then sweep it on SPY.",
            "Walk sma_cross forward on QQQ: do its best parameters hold up on bars they weren't picked on?",
            "Explain the Monte Carlo: how much of sma_cross's return on SPY and QQQ was luck?",
        ],
    },
];

/// Where `example` is in the projects folder `folder`.
pub fn path(folder: &Path, example: &Example) -> PathBuf {
    folder.join(FOLDER).join(example.name)
}

/// The example `path` is, if it's one.
pub fn of(path: &Path) -> Option<&'static Example> {
    let name = path.file_name()?.to_str()?;
    let parent = path.parent()?.file_name()?;
    (parent == FOLDER).then(|| EXAMPLES.iter().find(|example| example.name == name))?
}

/// Makes `example` in the projects folder `folder`, unless it's there: a project with data of its
/// own, its layout and its bots, and its prompts after the agents' rules. `config` is the
/// settings file. Returns its folder.
pub fn create(config: &Path, folder: &Path, example: &Example) -> io::Result<PathBuf> {
    let root = path(folder, example);
    if root.exists() {
        return Ok(root);
    }
    welcome::start_project(&root)?;
    let root = os::real(&root)?;
    let mut rules = fs::read_to_string(root.join("AGENTS.md"))?;
    rules += &format!(
        "\n## This example: {}\n\n{}\n\nTry asking:\n\n",
        example.name, example.about
    );
    for prompt in example.prompts {
        rules += &format!("- {prompt}\n");
    }
    fs::write(root.join("AGENTS.md"), rules)?;
    for (name, spec) in example.bots {
        crate::bots::save(&root, name, spec).map_err(io::Error::other)?;
    }
    // Data of its own from the start, not a copy of the shared: it fetches what it shows.
    let home = root.join(PROJECT_HOME);
    fs::create_dir_all(&home)?;
    fs::write(home.join(".gitignore"), "*\n")?;
    Catalog::open(&home).map_err(io::Error::other)?;
    let mut session = session_of(&root, (example.layout)());
    if !example.first.is_empty() {
        session[crate::app::FIRST] = json!(example.first);
    }
    // In its data, as a session is saved: not in the list of those worked in until it is.
    session::write_atomic(
        &session::file(config, &root),
        session.to_string().as_bytes(),
    )?;
    Ok(root)
}

/// Makes the examples in the projects folder `folder` that this set has and the last didn't,
/// and notes the set in the settings at `config`. Returns the first's folder, if any was made.
pub fn create_all(config: &Path, folder: &Path) -> io::Result<Option<PathBuf>> {
    let mut settings = session::load_config(config);
    if settings[KEY].as_u64().is_some_and(|made| made >= VERSION) {
        return Ok(None);
    }
    let mut first = None;
    for example in &EXAMPLES {
        let made = create(config, folder, example)?;
        first.get_or_insert(made);
    }
    settings[KEY] = json!(VERSION);
    session::save_config(config, &settings).map_err(io::Error::other)?;
    Ok(first)
}

/// Makes the examples, once, for an install that knows where its projects go. Says so, or why
/// it couldn't.
pub fn upgrade(config: &Path) -> Option<String> {
    let settings = session::load_config(config);
    let folder = PathBuf::from(settings["projects"].as_str()?);
    match create_all(config, &folder) {
        Ok(Some(_)) => Some(format!(
            "Seven example projects are in {}: Alt+O opens them",
            welcome::tilde(&folder.join(FOLDER), &welcome::home())
        )),
        Ok(None) => None,
        Err(err) => Some(format!("The example projects couldn't be made: {err}")),
    }
}

/// A session that shows `layout` in the project in `root`.
pub fn session_of(root: &Path, layout: Value) -> Value {
    json!({"root": root.to_string_lossy(), "layout": layout, "focus": 0, "closed": []})
}

#[cfg(test)]
#[path = "../tests/unit/examples.rs"]
mod tests;
