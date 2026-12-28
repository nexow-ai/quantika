//! The glass screen: markets as lines from the same start, with the tools to trade them in panels
//! around, the accounts of virtual money, and Kwami at the top to do it all by voice. It's a page of Quantika's own, `glass/page.html`, in a Chrome
//! window with nothing around it, over the same engine as the terminal's panes. The page only draws
//! what it's told and tells what the user touched: prices, accounts and orders are all here.
//!
//! An order is shown first, with what it risks and makes, and goes once the user says yes: by touch,
//! or aloud, as [`says`] understands it. Claude can only prepare one: no tool of its gives the yes.
//! What trades real money takes a touch, never a spoken yes.

mod apps;
mod own;
mod tools;

use std::collections::HashMap;
use std::fs::{DirBuilder, File};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use base64ct::{Base64, Encoding};
use quantika_broker::{Dealer, Order, World, amount_text, qty_text};
use quantika_core::time::SECOND;
use quantika_core::{Money, Price, Qty, Side};
use quantika_data::book::Book;
use quantika_data::catalog::Watch;
use quantika_data::live::{self, Following};
use quantika_data::yahoo::{self, LastPrice, Quote};
use quantika_data::{Alert, Catalog};
use quantika_data::{binance, library};
use quantika_run::account::{self, Wanted};
use quantika_run::live::{self as running, Run};
use quantika_run::{commands, prices};
use serde_json::{Value, json};

use self::apps::Apps;
use self::tools::Tools;
use crate::accounts::{self, Held, Seen, with_looks};
use crate::alerts;
use crate::app::{self, Event};
use crate::blob::Mood;
use crate::browser::{Chrome, Page};
use crate::control;
use crate::kwami::{Kwami, Said};
use crate::panes::companion::{self, Cli, EMAIL};
use crate::panes::{self, live::LiveRun};
use crate::{session, usage};

/// How far back the chart goes, each by its place in [`yahoo::TIMEFRAMES`].
pub const RANGES: [(&str, usize); 5] = [("1D", 2), ("1M", 4), ("3M", 5), ("1Y", 7), ("5Y", 9)];
/// What's on it the first time: something of each kind of market.
const FIRST: [&str; 5] = ["BTC-USD", "NVDA", "GC=F", "AAPL", "^GSPC"];
/// The panels around the chart, by their names in the page. Those that are the terminal's too go by
/// its panes' keys, and have their icons.
pub const TOOLS: [&str; 41] = [
    "watch",
    "markets",
    "order",
    "account",
    "book",
    "tape",
    "depth",
    "alerts",
    "options",
    "liquidity",
    "footprint",
    "map",
    "globe",
    "world",
    "charts",
    "signals",
    "correlation",
    "basket",
    "news",
    "calendar",
    "economy",
    "country",
    "surface",
    "strategies",
    "data",
    "backtest",
    "replay",
    "sweep",
    "monte-carlo",
    "runs",
    "live",
    "agent",
    "terminal",
    "email",
    "whatsapp",
    "vpn",
    "browser",
    "widget",
    "projects",
    "portfolio",
    "system",
];

/// What each panel shows, for Kwami.
pub fn about() -> String {
    let about = TOOLS.map(|key| {
        let pane = panes::KINDS.iter().find(|kind| kind.key == key);
        let about = match key {
            "watch" => "the watchlist",
            "order" => "the order panel",
            "account" => "the portfolio: positions, orders and results",
            "depth" => "who buys and sells a coin near its price",
            "map" => "the heat map of the day",
            _ => pane.map_or("", |kind| kind.about),
        };
        format!("{key}: {about}")
    });
    about.join("; ")
}

/// The page's own scripts, which it can't load from files.
const SCRIPTS: [&str; 8] = [
    include_str!("glass/charts.js"),
    include_str!("glass/trade.js"),
    include_str!("glass/options.js"),
    include_str!("glass/world.js"),
    include_str!("glass/globe.js"),
    include_str!("glass/lab.js"),
    include_str!("glass/apps.js"),
    include_str!("glass/own.js"),
];
/// The most lines that can still be told apart.
const MOST: usize = 8;
/// The markets of the day's map.
const MAP: [&str; 14] = [
    "^GSPC", "^NDX", "BTC-USD", "ETH-USD", "SOL-USD", "NVDA", "AAPL", "TSLA", "MSFT", "GC=F",
    "CL=F", "EURUSD=X", "^GDAXI", "^N225",
];
const QUOTES_EVERY: Duration = Duration::from_secs(5);
/// How long an order waits for its yes: its price is old by then.
const WAITS: Duration = Duration::from_secs(90);

/// How long a second start waits for the screen that's open to come to the front: it may be opening.
const SHOWS: Duration = Duration::from_secs(20);

/// What the screen keeps for its next start, in its own folder beside the settings.
const KEPT: &str = "screen.json";
/// How often the day's prices are asked for whole: those that trade come live between.
const DAY_EVERY: Duration = Duration::from_secs(15);
/// How often the page is told the live prices, at most.
const LIVE_EVERY: Duration = Duration::from_millis(250);
/// How often it's told how the live run goes, and one that something else started is looked for.
const RUN_EVERY: Duration = Duration::from_secs(1);
/// How much of the live run's log and of its curve the page is told.
const SAID: usize = 200;
const CURVE: usize = 600;
/// How many of Claude Code's conversations are kept to go on with.
const TALKS: usize = 6;
/// How many of the account's orders the page lists.
const ORDERS: usize = 40;
/// The interface's font, and M, the terminals'.
const FONTS: [(&str, u16, &[u8]); 4] = [
    (
        "Q",
        400,
        include_bytes!("../../../desktop/fonts/Inter-Regular.ttf"),
    ),
    (
        "Q",
        600,
        include_bytes!("../../../desktop/fonts/Inter-SemiBold.ttf"),
    ),
    (
        "M",
        400,
        include_bytes!("../../../desktop/fonts/FiraCode-Light.ttf"),
    ),
    (
        "M",
        700,
        include_bytes!("../../../desktop/fonts/FiraCode-Bold.ttf"),
    ),
];

type Words = Vec<String>;
/// What a thread found, for the screen to take.
type Job = Box<dyn FnOnce(&mut Glass) + Send>;

/// What the threads that ask for prices are to ask for.
#[derive(Clone, Default, PartialEq)]
struct Want {
    chart: Vec<Watch>,
    range: usize,
    /// The map's, the watchlist's and the positions', today.
    day: Vec<Watch>,
}

/// An order as it would be, for the chart.
#[derive(Clone, Debug, PartialEq)]
struct Draft {
    symbol: String,
    /// How much of it, and what that's worth in `currency`.
    qty: String,
    worth: f64,
    price: f64,
    stop: Option<f64>,
    target: Option<f64>,
    /// What it loses at its stop and makes at its target, in `currency`.
    risk: Option<f64>,
    gain: Option<f64>,
    currency: String,
    /// Whether it only closes what's held, or some of it.
    closes: bool,
}

/// What the screen asks the user.
struct Question {
    id: u64,
    since: Instant,
    text: String,
    draft: Option<Draft>,
    /// The order's size, stop and target as they were touched, to change them.
    touched: Value,
    /// Whether only a touch is a yes: it's about real money.
    tap: bool,
    then: Then,
}

enum Then {
    /// A command on the accounts, and who asked for it.
    Trade(Words, &'static str),
    Answer(control::Answer),
    /// Deletes a kept run.
    Forget(i64),
    /// What an agent asks one of the programs with a panel to do.
    Run(&'static Cli, Words),
    /// Goes to another project, or quits, which ends the programs that run here.
    Leave(Option<PathBuf>),
}

struct Glass {
    chrome: Chrome,
    page: Page,
    kwami: Kwami,
    jobs: Sender<Job>,
    /// Where the accounts are, and what has them looked at again.
    accounts: PathBuf,
    changed: Sender<()>,
    seen: Option<Seen>,
    /// The account shown, by its name: with none called that, the first.
    account: String,
    want: Arc<Mutex<Want>>,
    poller: Option<thread::Thread>,
    chart: Vec<Quote>,
    /// The range `chart` is of.
    charted: usize,
    day: HashMap<String, Quote>,
    watch: Vec<Watch>,
    /// The prices that came live, and what asks for them.
    live: Arc<Mutex<HashMap<String, f64>>>,
    following: Option<Following>,
    lived: Instant,
    /// The strategy that trades live, where the project's runs are, and when it was last told.
    running: Arc<Mutex<LiveRun>>,
    home: Option<PathBuf>,
    ran: Instant,
    /// The programs in the panels, and what came of the last mail that was sent.
    apps: Apps,
    sent: Value,
    /// Claude Code's last conversations here, the newest first.
    talks: Vec<String>,
    /// The project to go to, once it's to, or none to quit.
    next: Option<Option<PathBuf>>,
    /// What the computer does, and which of the System panel's tabs it's for.
    usage: Value,
    measured: usize,
    /// The coin's book, which changes too often to go through `jobs`: each has all worked out anew.
    depth: Arc<Mutex<Value>>,
    question: Option<Question>,
    asked: u64,
    /// What came of the last order, for Kwami and for a line on the screen.
    last: String,
    note: String,
    found: Value,
    /// What the order in the panel would be, before it's asked for.
    tried: Value,
    /// Which of them was asked for last.
    trying: Value,
    /// What the panels ask for, and the user's alerts.
    tools: Tools,
    alerts: Vec<Alert>,
    /// The panels that are open, by their names.
    open: Vec<String>,
    kept: PathBuf,
    /// What Kwami's conversation last showed.
    spoke: Value,
    /// What the page was last told, by what of.
    told: HashMap<&'static str, String>,
    /// Whether anything but Kwami changed since.
    stale: bool,
}

/// Runs the screen: `glass [FOLDER] [--window]`.
pub fn command(args: &[String]) -> Result<(), String> {
    let mut folder = None;
    let mut full = session::load_config(&session::config_path())["full_screen"] != false;
    for arg in args {
        match arg.as_str() {
            "--window" => full = false,
            flag if flag.starts_with('-') => return Err(format!("glass has no option {flag}")),
            path => folder = Some(PathBuf::from(path)),
        }
    }
    let wrong = |err: std::io::Error| err.to_string();
    let here = std::env::current_dir().map_err(wrong)?;
    let folder = folder.or_else(|| (!session::nowhere(&here)).then_some(here));
    let folder = match folder {
        Some(folder) => {
            let found = folder.canonicalize().ok().filter(|root| root.is_dir());
            Some(found.ok_or("no such folder")?)
        }
        None => None,
    };
    let dir = session::config_path().with_file_name("glass");
    let made = DirBuilder::new().recursive(true).mode(0o700).create(&dir);
    made.map_err(wrong)?;
    // One screen at a time, as they'd share a Chrome: another start shows the one that's open.
    let one = File::create(dir.join("lock")).map_err(wrong)?;
    if one.try_lock().is_err() {
        let until = Instant::now() + SHOWS;
        while !control::show(folder.as_deref()) && Instant::now() < until {
            thread::sleep(Duration::from_millis(250));
        }
        return Ok(());
    }
    let root = match folder {
        Some(folder) => folder,
        None => own::last(&session::load_config(&dir.join(KEPT)))?,
    };
    std::env::set_current_dir(&root).map_err(wrong)?;
    run(&root, &dir, full)
}

fn run(root: &Path, dir: &Path, full: bool) -> Result<(), String> {
    let wrong = |err: std::io::Error| err.to_string();
    let page = dir.join("page.html");
    session::write_atomic(&page, html().as_bytes()).map_err(wrong)?;
    let (tx, events) = mpsc::sync_channel(32);
    let (jobs, done) = mpsc::channel::<Job>();
    // For the commands Kwami runs, which ask here for a yes.
    let listening = control::listen(tx.clone()).map_err(wrong)?;
    usage::watch(tx.clone(), false);
    let url = format!("file://{}", page.display());
    let (chrome, page) = Chrome::screen(&dir.join("profile"), &url, full, &tx);
    let quantika = std::env::current_exe().map_err(wrong)?;
    let (changed, look) = mpsc::channel();
    let kept = dir.join(KEPT);
    let saved = session::load_config(&kept);
    let apps = Apps::new(root, tx.clone());
    let kwami = Kwami::start(root, &quantika, tx, true);
    let mut glass = Glass::new((chrome, page), kwami, jobs.clone(), changed, kept, apps);
    let talks = saved["talks"].as_array().into_iter().flatten();
    glass.talks = talks
        .filter_map(|one| one.as_str().map(str::to_owned))
        .collect();
    glass.account = saved["account"].as_str().unwrap_or_default().to_owned();
    let range = saved["range"].as_u64().unwrap_or(2) as usize;
    let symbols: Vec<String> = (saved["symbols"].as_array().into_iter().flatten())
        .filter_map(|symbol| symbol.as_str().map(str::to_owned))
        .collect();
    let symbols = match symbols.is_empty() {
        true => FIRST.map(str::to_owned).to_vec(),
        false => symbols,
    };
    glass.read_lists();
    let came = glass.live.clone();
    glass.following = Some(live::follow(&[], move |tick| {
        if tick.regular {
            lock(&came).insert(tick.symbol, tick.price);
        }
        true
    }));
    glass.want_chart(&symbols, range);
    glass.want_day();
    glass.poller = Some(poll(glass.want.clone(), jobs.clone()));
    let accounts = glass.accounts.clone();
    let seen = jobs.clone();
    thread::spawn(move || {
        let mut had = accounts::Read::default();
        prices::tend(&accounts, &look, |broker, missing| {
            let look = accounts::look(broker, missing, &mut had);
            seen.send(Box::new(move |glass| glass.on_accounts(look)))
                .is_ok()
        });
    });
    depths(glass.want.clone(), glass.depth.clone());
    loop {
        match events.recv_timeout(Duration::from_millis(33)) {
            // What more a program printed goes with it, in one drawing.
            Ok(event) => {
                glass.on_event(event);
                events
                    .try_iter()
                    .take(256)
                    .for_each(|event| glass.on_event(event));
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
        glass.apps.terms.tick(Instant::now());
        for job in done.try_iter() {
            job(&mut glass);
            glass.stale = true;
        }
        let (told, gone) = {
            let mut heard = glass.page.heard();
            (std::mem::take(&mut heard.told), heard.gone.is_some())
        };
        for told in told {
            if let Ok(told) = serde_json::from_str::<Value>(&told) {
                // What a panel asks for changes nothing here.
                let asks = ["get", "follow", "leave", "term", "browse"]
                    .contains(&told["do"].as_str().unwrap_or_default());
                glass.stale |= !asks;
                glass.on_touch(&told);
            }
        }
        let over = |one: &Question| one.since.elapsed() > WAITS;
        if glass.question.as_ref().is_some_and(over) {
            glass.withdraw("they didn't answer in time");
            glass.stale = true;
        }
        if glass.chrome.ended() {
            // Closed by its user, unless it never opened.
            return match glass.told.is_empty() {
                true => Err(glass.chrome.why()),
                false => Ok(()),
            };
        }
        if gone || glass.next.is_some() {
            break;
        }
        glass.show();
    }
    let Some(Some(next)) = glass.next.take() else {
        return Ok(());
    };
    // Its Chrome closes first: the next one uses the same profile.
    drop(glass);
    drop(listening);
    let mut again = Command::new(quantika);
    again.arg("glass").arg(&next);
    if !full {
        again.arg("--window");
    }
    Err(format!("{}: {}", next.display(), again.exec()))
}

/// The page, with its fonts inside: a file can't load another.
fn html() -> String {
    let faces = FONTS.map(|(name, weight, font)| {
        let font = Base64::encode_string(font);
        format!(
            "@font-face{{font-family:{name};font-weight:{weight};\
             src:url(data:font/ttf;base64,{font})}}"
        )
    });
    let panes = panes::KINDS.iter().map(|kind| {
        let about = json!({"name": kind.name, "about": kind.about, "icon": kind.icon});
        (kind.key.to_owned(), about)
    });
    let panes: serde_json::Map<String, Value> = panes.collect();
    include_str!("glass/page.html")
        .replace("/*FONTS*/", &faces.concat())
        .replace("/*PANES*/", &json!(panes).to_string())
        .replace("/*TOOLS*/", &SCRIPTS.concat())
}

/// Asks for the prices that are wanted, every few seconds and when it's woken.
fn poll(want: Arc<Mutex<Want>>, jobs: Sender<Job>) -> thread::Thread {
    let poller = thread::spawn(move || {
        let mut had: Option<(Instant, Vec<Watch>)> = None;
        let mut venues = HashMap::new();
        loop {
            let wanted = lock(&want).clone();
            let (range, day) = (wanted.range, wanted.day.clone());
            let chart = tools::quotes(&wanted.chart, range, &mut venues);
            let sent = jobs.send(Box::new(move |glass| match chart {
                Some(chart) => (glass.chart, glass.charted) = (chart, range),
                None => glass.note = "No prices: is there a connection?".into(),
            }));
            if sent.is_err() {
                return;
            }
            // What's wanted changed meanwhile: that first.
            if *lock(&want) == wanted {
                let old =
                    (had.as_ref()).is_none_or(|(at, had)| at.elapsed() >= DAY_EVERY || *had != day);
                if old && let Some((quotes, _)) = yahoo::quotes(&day, yahoo::D1) {
                    let quotes = quotes.into_iter().map(|one| (one.symbol.clone(), one));
                    let quotes: Vec<_> = quotes.collect();
                    let _ = jobs.send(Box::new(move |glass| {
                        glass.day.extend(quotes);
                        glass.ring();
                    }));
                    had = Some((Instant::now(), day));
                }
                thread::park_timeout(QUOTES_EVERY);
            }
        }
    });
    poller.thread().clone()
}

/// Binance's name for the first coin that's wanted, or Bitcoin's, and Yahoo's.
fn coin(want: &Want) -> (String, String) {
    let mut coins = want.chart.iter().map(|one| one.symbol.as_str());
    let found = coins
        .find(|symbol| symbol.ends_with("-USD"))
        .unwrap_or("BTC-USD");
    (found.replace("-USD", "USDT"), found.to_owned())
}

/// Keeps the book of the chart's first coin, a few times a second.
fn depths(want: Arc<Mutex<Want>>, to: Arc<Mutex<Value>>) {
    thread::spawn(move || {
        loop {
            let (name, symbol) = coin(&lock(&want));
            let (books, sent) = mpsc::channel::<Book>();
            // Ends once `sent` is dropped.
            binance::book(binance::Market::Spot, &name, None, books);
            while coin(&lock(&want)).0 == name {
                thread::sleep(Duration::from_millis(400));
                if let Some(book) = sent.try_iter().last() {
                    *lock(&to) = depth(&symbol, &book);
                }
            }
        }
    });
}

/// What `book` has within a part of the price, added up from the middle out, each side a list of how
/// far it is and how much there is until there.
fn depth(symbol: &str, book: &Book) -> Value {
    let Some((bid, ask)) = book.best() else {
        return Value::Null;
    };
    let middle = (bid.to_f64() + ask.to_f64()) / 2.0;
    let near = middle * 0.001;
    let side = |levels: &mut dyn Iterator<Item = (&Price, &Qty)>| -> Vec<(f64, f64)> {
        let mut sum = 0.0;
        levels
            .map(|(price, qty)| ((price.to_f64() - middle).abs() / near, qty.to_f64()))
            .take_while(|(away, _)| *away <= 1.0)
            .map(|(away, qty)| {
                sum += qty;
                (away, sum)
            })
            .collect()
    };
    json!({
        "symbol": symbol,
        "bids": side(&mut book.bids.iter().rev()),
        "asks": side(&mut book.asks.iter()),
    })
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The markets that `text` may mean, the likeliest first: those everyone knows, by the names people
/// use, then the library's.
fn matches(text: &str) -> Vec<Watch> {
    let text = text.trim().to_lowercase();
    let is = |word: &str| word.to_lowercase() == text;
    // A coin goes by its own symbol too: ETH.
    let coin = |symbol: &str| symbol.strip_suffix("-USD").is_some_and(is);
    let exact = |one: &&&(&str, &str, &str)| is(one.0) || is(one.1) || is(one.2) || coin(one.1);
    let starts = |one: &&&(&str, &str, &str)| one.2.to_lowercase().starts_with(&text);
    let known: Vec<_> = yahoo::defaults().collect();
    let known = known
        .iter()
        .filter(exact)
        .chain(known.iter().filter(starts));
    let known = known.map(|(label, symbol, name)| (*symbol, *label, *name));
    let library = library::best(&text).into_iter();
    let mut found: Vec<Watch> = Vec::new();
    for (symbol, label, name) in known.chain(library.map(|one| (one.symbol, one.label, one.name))) {
        if !found.iter().any(|had| had.symbol == symbol) {
            // As it's said: Bitcoin, and Gold.
            let name = [" in US dollars", " futures"]
                .iter()
                .fold(name, |name, end| name.strip_suffix(end).unwrap_or(name));
            let [symbol, label, name] = [symbol, label, name].map(str::to_owned);
            found.push(Watch {
                symbol,
                label,
                name,
            });
        }
    }
    // A coin's price in dollars, that all else is compared in, before a venue's own market of it.
    // A symbol given whole is the market meant.
    let first = found.first().filter(|one| !is(&one.symbol));
    let coin = first.map(|one| format!("{}-USD", one.label));
    if let Some(at) = found
        .iter()
        .position(|one| Some(&one.symbol) == coin.as_ref())
    {
        found[..=at].rotate_right(1);
    } else if let Some((label, symbol, name)) =
        yahoo::defaults().find(|one| Some(one.1) == coin.as_deref())
    {
        let [symbol, label, name] = [*symbol, *label, *name].map(str::to_owned);
        found.insert(
            0,
            Watch {
                symbol,
                label,
                name,
            },
        );
    }
    found
}

/// The market that `text` names, by its symbol or as a person would.
///
/// Each is looked for once: the accounts are read again and again, and every market is a lot to look
/// through.
fn named(text: &str) -> Watch {
    static KNOWN: LazyLock<Mutex<HashMap<String, Watch>>> = LazyLock::new(Mutex::default);
    let look = || {
        matches(text).into_iter().next().unwrap_or_else(|| {
            let symbol = prices::known_as(text);
            // A venue's own goes by what it calls it: TSLA of hyperliquid:xyz:TSLA.
            let label = symbol.rsplit(':').next().unwrap_or(&symbol).to_owned();
            Watch {
                name: label.clone(),
                label,
                symbol,
            }
        })
    };
    lock(&KNOWN)
        .entry(text.to_owned())
        .or_insert_with(look)
        .clone()
}

/// Whether `text` is a yes or a no and nothing more. Anything else that's said with one, as "yes, but
/// half of it", isn't one: Kwami takes it.
pub fn says(text: &str) -> Option<bool> {
    const YES: [&str; 22] = [
        "yes",
        "yeah",
        "yep",
        "yes please",
        "yes do it",
        "do it",
        "confirm",
        "confirmed",
        "go ahead",
        "yes go ahead",
        "send it",
        "yes send it",
        "yes yes",
        "sí",
        "si",
        "sí sí",
        "sí hazlo",
        "hazlo",
        "confirmo",
        "adelante",
        "sí adelante",
        "dale",
    ];
    const NO: [&str; 16] = [
        "no",
        "nope",
        "no thanks",
        "no no",
        "cancel",
        "cancel it",
        "stop",
        "don't",
        "don't do it",
        "no don't",
        "never mind",
        "no gracias",
        "cancela",
        "cancélalo",
        "para",
        "déjalo",
    ];
    let words: Vec<String> = text
        .to_lowercase()
        .replace('’', "'")
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect();
    let said = words.join(" ");
    match () {
        () if YES.contains(&said.as_str()) => Some(true),
        () if NO.contains(&said.as_str()) => Some(false),
        () => None,
    }
}

/// Whether `text` is a yes or a no of the user's own, not one in what Kwami just `spoke`, heard back.
pub fn answers(text: &str, spoke: &str) -> bool {
    let word = |text: &str| {
        let letters = |c: char| !c.is_alphanumeric();
        text.split(letters)
            .filter(|word| !word.is_empty())
            .map(str::to_lowercase)
            .collect()
    };
    let (heard, spoke): (Vec<String>, Vec<String>) = (word(text), word(spoke));
    says(text).is_some() && !heard.iter().any(|word| spoke.contains(word))
}

/// The order that `words` are, as it would be in `dealer`'s account at the price now, and what to ask
/// of it.
/// `words` with no stop and no target.
fn without_exits(words: &[String]) -> Words {
    let mut bare = Words::new();
    let mut each = words.iter();
    while let Some(word) = each.next() {
        match word.as_str() {
            "--sl" | "--tp" => drop(each.next()),
            _ => bare.push(word.clone()),
        }
    }
    bare
}

/// Whether `qty` that goes `side` only closes some or all of the `held`: it opens nothing.
fn closes(held: Qty, side: Side, qty: Qty) -> bool {
    let against = match side {
        Side::Buy => held < Qty::ZERO,
        Side::Sell => held > Qty::ZERO,
    };
    against && qty <= held.abs()
}

/// As [`draft`], with the words it goes by. What only closes a position can't have a stop or a target,
/// so those the order panel has ready are left out of it, and of nothing else.
fn drafted(dealer: &Dealer, world: &World, words: Words) -> Result<(Words, String, Draft), String> {
    let why = match draft(dealer, world, &words) {
        Ok((text, draft)) => return Ok((words, text, draft)),
        Err(why) => why,
    };
    let bare = without_exits(&words);
    match bare.len() < words.len() {
        true => match draft(dealer, world, &bare) {
            Ok((text, draft)) if draft.closes => Ok((bare, text, draft)),
            _ => Err(why),
        },
        false => Err(why),
    }
}

fn draft(dealer: &Dealer, world: &World, words: &[String]) -> Result<(String, Draft), String> {
    let side = if words[0] == "buy" {
        Side::Buy
    } else {
        Side::Sell
    };
    let wanted = Wanted::parse(side, &words[1..], false)?;
    let own = dealer.account.currency.as_str();
    let mut currencies = vec![own];
    currencies.extend(wanted.size.currency());
    let (found, looks) = prices::quoted(&wanted.symbol, None, &currencies, None)?;
    let world = with_looks(world, &found, &looks);
    let (product, order) = wanted.draft(&found, dealer, &world, "you")?;
    dealer
        .tried(&world, &product, &order)
        .map_err(|err| err.to_string())?;
    let last = world.marks.price(&product).map_err(|err| err.to_string())?;
    let price = order.near().unwrap_or(last);
    let held = dealer.book.position(product.id).qty.abs();
    let qty = order.qty.unwrap_or(held);
    let worth = |away: Price| product.value(qty, away).abs().to_f64();
    let (stop, target) = (order.stop_loss, order.take_profit);
    let currency = product.pays_in().to_owned();
    let what = named(&wanted.symbol).name;
    let verb = if side == Side::Buy { "Buy" } else { "Sell" };
    let amount = amount_text(product.value(qty, price).abs(), &currency);
    let draft = Draft {
        symbol: product.symbol.clone(),
        qty: qty_text(qty),
        worth: product.value(qty, price).abs().to_f64(),
        price: price.to_f64(),
        stop: stop.map(Price::to_f64),
        target: target.map(Price::to_f64),
        risk: stop.map(|stop| worth(price - stop)),
        gain: target.map(|target| worth(target - price)),
        currency,
        closes: closes(dealer.book.position(product.id).qty, side, qty),
    };
    let mut text = format!("{verb} {} {what}, {amount}", qty_text(qty));
    if order.waits() {
        let at = yahoo::format_price(price.to_f64(), product.decimals);
        text += &format!(", once it's at {at}");
    }
    Ok((text, draft))
}

impl Draft {
    fn json(&self) -> Value {
        json!({
            "symbol": self.symbol, "qty": self.qty, "worth": self.worth, "price": self.price,
            "stop": self.stop, "target": self.target, "risk": self.risk, "gain": self.gain,
            "currency": self.currency, "closes": self.closes,
        })
    }
}

/// The order that was touched, as the words of a command: `buy AAPL 10% --sl 3%`.
fn order_words(touched: &Value) -> Words {
    let word = |key: &str| touched[key].as_str().unwrap_or_default().trim().to_owned();
    let mut words = vec![word("side"), word("symbol"), word("amount")];
    let flags = [
        ("limit", "--limit"),
        ("at", "--stop"),
        ("stop", "--sl"),
        ("target", "--tp"),
    ];
    for (key, flag) in flags {
        if !word(key).is_empty() {
            words.extend([flag.to_owned(), word(key)]);
        }
    }
    words
}

/// `words`, as strings.
fn owned(words: &[&str]) -> Words {
    words.iter().map(|word| (*word).to_owned()).collect()
}

/// Keeps `run` as the live run behind `stream` goes.
fn follow(run: &Arc<Mutex<LiveRun>>, stream: UnixStream) {
    let (attached, updated) = (Arc::clone(run), Arc::clone(run));
    running::attach(
        stream,
        move |run, conn| {
            lock(&attached).attach(run, conn);
            true
        },
        move |update| {
            lock(&updated).on_update(update);
            true
        },
    );
}

impl Glass {
    fn new(
        (chrome, page): (Chrome, Page),
        kwami: Kwami,
        jobs: Sender<Job>,
        changed: Sender<()>,
        kept: PathBuf,
        apps: Apps,
    ) -> Glass {
        Glass {
            chrome,
            page,
            kwami,
            jobs,
            accounts: prices::folder(),
            changed,
            seen: None,
            account: String::new(),
            want: Arc::default(),
            poller: None,
            chart: Vec::new(),
            charted: 0,
            day: HashMap::new(),
            watch: Vec::new(),
            live: Arc::default(),
            following: None,
            lived: Instant::now(),
            running: Arc::new(Mutex::new(LiveRun::new())),
            home: quantika_run::catalog()
                .ok()
                .map(|one| one.home().to_owned()),
            ran: Instant::now(),
            apps,
            sent: Value::Null,
            talks: Vec::new(),
            next: None,
            usage: Value::Null,
            measured: usage::MACHINE,
            depth: Arc::default(),
            question: None,
            asked: 0,
            last: String::new(),
            note: String::new(),
            found: Value::Null,
            tried: Value::Null,
            trying: Value::Null,
            tools: Tools::new(),
            alerts: Vec::new(),
            open: Vec::new(),
            kept,
            spoke: Value::Null,
            told: HashMap::new(),
            stale: true,
        }
    }

    /// The account shown, and the world it's in.
    fn held(&self) -> Option<(&Held, &World)> {
        let seen = self.seen.as_ref()?;
        let named = seen.held.iter().find(|one| one.name() == self.account);
        Some((named.or(seen.held.first())?, &seen.world))
    }

    fn on_accounts(&mut self, seen: Seen) {
        if let Some(had) = &self.seen {
            let news = accounts::news(had, &seen);
            if !news.is_empty() {
                self.note = news.join(". ");
            }
        }
        self.seen = Some(seen);
        self.want_day();
    }

    /// Reads the watchlist and the alerts, which the terminal's Quantika changes too.
    fn read_lists(&mut self) {
        if let Ok(catalog) = quantika_run::catalog() {
            self.watch = catalog.watchlist().unwrap_or_default();
            self.alerts = catalog.alerts().unwrap_or_default();
        }
    }

    /// Changes the watchlist or the alerts, and has what's on them asked for.
    fn list(&mut self, change: impl FnOnce(&Catalog) -> quantika_data::catalog::Result<()>) {
        let changed = quantika_run::catalog()
            .and_then(|catalog| change(&catalog).map_err(|err| err.to_string()));
        if let Err(why) = changed {
            self.note = why;
        }
        self.read_lists();
        self.want_day();
    }

    /// What `symbol` trades at now, and the decimals it's written with.
    fn price(&self, symbol: &str) -> Option<(f64, usize)> {
        let known = (self.day.get(symbol))
            .or_else(|| self.chart.iter().find(|one| one.symbol == symbol))?;
        let live = lock(&self.live).get(symbol).copied();
        Some((live.unwrap_or(known.price), known.decimals))
    }

    /// Tells of the alerts whose price has come.
    fn ring(&mut self) {
        if self.alerts.iter().all(|one| one.fired.is_some()) {
            return;
        }
        let prices = self.alerts.iter().filter_map(|one| {
            let (price, decimals) = self.price(&one.symbol)?;
            Some(LastPrice {
                symbol: one.symbol.clone(),
                price,
                decimals,
            })
        });
        let prices: Vec<LastPrice> = prices.collect();
        let rang = quantika_run::catalog().and_then(|catalog| alerts::check(&catalog, &prices));
        for said in rang.unwrap_or_default() {
            alerts::notify(&said);
            self.note = format!("Alert: {said}");
        }
        self.read_lists();
    }

    fn alerts_now(&self) -> Value {
        let rows = self.alerts.iter().map(|one| {
            let market = named(&one.symbol);
            json!({
                "id": one.id, "symbol": one.symbol, "label": market.label, "name": market.name,
                "above": one.above, "price": one.price,
                "now": self.price(&one.symbol).map(|(price, _)| price),
                "decimals": self.price(&one.symbol).map_or(2, |(_, decimals)| decimals),
                "fired": one.fired.map(|(at, price)| json!([at / SECOND, price])),
            })
        });
        rows.collect()
    }

    /// Asks for the day's quotes of the map's markets and of what's held.
    fn want_day(&mut self) {
        let held = self.held().into_iter().flat_map(|(held, world)| {
            let lines = held.stands.lines.iter().map(|line| line.product);
            let products = lines.chain(held.dealer.orders.iter().map(|order| order.product));
            products.filter_map(|id| Some(world.products.get(&id)?.symbol.clone()))
        });
        let mut day: Vec<Watch> = MAP.iter().map(|symbol| named(symbol)).collect();
        for one in &self.watch {
            if !day.iter().any(|had| had.symbol == one.symbol) {
                day.push(one.clone());
            }
        }
        let waits = self.alerts.iter().filter(|one| one.fired.is_none());
        let waits = waits.map(|one| one.symbol.clone());
        for symbol in held.chain(waits).collect::<Vec<_>>() {
            // A venue's own, with its prefix, isn't Yahoo's to ask for.
            if !symbol.contains(':') && !day.iter().any(|one| one.symbol == symbol) {
                day.push(named(&symbol));
            }
        }
        let new = {
            let mut want = lock(&self.want);
            let new = day.len() > want.day.len();
            want.day = day;
            new
        };
        if new {
            self.wake();
        }
        self.follow();
    }

    /// Follows live the prices of all that's on the screen.
    fn follow(&self) {
        let Some(following) = &self.following else {
            return;
        };
        let want = lock(&self.want).clone();
        let mut symbols: Vec<String> = (want.chart.into_iter().chain(want.day))
            .map(|one| one.symbol)
            .collect();
        symbols.sort_unstable();
        symbols.dedup();
        following.set(&symbols);
    }

    fn wake(&self) {
        if let Some(poller) = &self.poller {
            poller.unpark();
        }
    }

    /// Has the chart show `symbols` over `range`, a place in [`RANGES`], from the next prices on.
    fn want_chart(&mut self, symbols: &[String], range: usize) {
        let mut chart: Vec<Watch> = Vec::new();
        for symbol in symbols {
            let one = named(symbol);
            if !chart.iter().any(|had| had.symbol == one.symbol) && chart.len() < MOST {
                chart.push(one);
            }
        }
        if chart.is_empty() {
            return;
        }
        {
            let mut want = lock(&self.want);
            (want.chart, want.range) = (chart, range.min(RANGES.len() - 1));
        }
        self.wake();
        self.follow();
        self.keep();
    }

    /// Keeps what's shown, for the next time.
    fn keep(&mut self) {
        let want = lock(&self.want).clone();
        let symbols: Vec<&str> = want.chart.iter().map(|one| one.symbol.as_str()).collect();
        let root = std::env::current_dir().ok();
        let kept = json!({"symbols": symbols, "range": want.range, "account": self.account,
            "talks": self.talks, "root": root});
        if let Err(err) = session::write_atomic(&self.kept, kept.to_string().as_bytes()) {
            self.note = format!("The screen can't be kept: {err}");
        }
    }

    /// Has a thread work out `then` and gives what it came to back to the screen.
    fn spawn<T: Send + 'static>(
        &self,
        work: impl FnOnce() -> T + Send + 'static,
        then: impl FnOnce(&mut Glass, T) + Send + 'static,
    ) {
        let jobs = self.jobs.clone();
        thread::spawn(move || {
            let done = work();
            let _ = jobs.send(Box::new(move |glass| then(glass, done)));
        });
    }

    /// Takes back what was asked, with no yes or no.
    fn withdraw(&mut self, why: &str) {
        let Some(question) = self.question.take() else {
            return;
        };
        self.last = format!("Not sent, {why}: {}", question.text);
        if let Then::Answer(to) = question.then {
            let _ = to.send(control::failed(&format!("not run: {why}")));
        }
    }

    /// Asks the user, in place of what was asked before.
    fn ask(&mut self, text: String, draft: Option<Draft>, touched: Value, tap: bool, then: Then) {
        self.withdraw("another took its place");
        self.asked += 1;
        self.note.clear();
        self.question = Some(Question {
            id: self.asked,
            since: Instant::now(),
            text,
            draft,
            touched,
            tap,
            then,
        });
    }

    /// Shows the order that `words` are, for the user's yes. `answer` is where Kwami, who prepared
    /// it, is told what it shows.
    fn propose(&mut self, mut words: Words, touched: Value, answer: Option<control::Answer>) {
        let who = if answer.is_some() { "kwami" } else { "you" };
        let refuse = |answer: Option<control::Answer>, glass: &mut Glass, why: String| match answer
        {
            Some(answer) => drop(answer.send(control::failed(&why))),
            None => glass.note = why,
        };
        let Some((held, world)) = self.held() else {
            let why = "There's no account yet: open one at the top left".to_owned();
            return refuse(answer, self, why);
        };
        words.extend(owned(&["--account", held.name()]));
        let (dealer, world) = (held.dealer.clone(), world.clone());
        self.spawn(
            move || drafted(&dealer, &world, words),
            move |glass, drafted| {
                let (words, text, draft) = match drafted {
                    Ok(drafted) => drafted,
                    Err(why) => return refuse(answer, glass, why),
                };
                let (risk, gain) = (draft.risk, draft.gain);
                let money = |amount: f64| amount_text(Money::from_f64(amount), &draft.currency);
                let says = [
                    risk.map(|risk| format!("It risks {} at its stop.", money(risk))),
                    gain.map(|gain| format!("It makes {} at its target.", money(gain))),
                    (risk.is_none() && !draft.closes).then(|| "It has no stop.".to_owned()),
                    draft.closes.then(|| "It closes what they hold.".to_owned()),
                ];
                let says: Vec<String> = says.into_iter().flatten().collect();
                let told = format!(
                    "On the user's screen, not sent: {text}. {} The app waits for their answer and \
                     sends it itself. Ask them, and end your turn.",
                    says.join(" ")
                );
                // What it's about is what the chart shows.
                let mut symbols = glass.symbols();
                if !symbols.contains(&draft.symbol) && !draft.symbol.contains(':') {
                    symbols.insert(0, draft.symbol.clone());
                    let range = lock(&glass.want).range;
                    glass.want_chart(&symbols, range);
                }
                glass.ask(text, Some(draft), touched, false, Then::Trade(words, who));
                if let Some(answer) = answer {
                    let _ = answer.send(json!({"ok": true, "text": told}));
                }
            },
        );
    }

    /// Works out what the order in the panel would be, for the page: nothing's asked nor sent.
    fn try_order(&mut self, touched: &Value) {
        let key = touched["key"].clone();
        self.trying = key.clone();
        let Some((held, world)) = self.held() else {
            self.tried = json!({"key": key, "why": "Open an account to trade"});
            return;
        };
        let (dealer, world, words) = (held.dealer.clone(), world.clone(), order_words(touched));
        self.spawn(
            move || drafted(&dealer, &world, words),
            move |glass, drafted| {
                // They changed it since, and the answer to that may have come first.
                if glass.trying != key {
                    return;
                }
                glass.tried = match drafted {
                    Ok((_, text, draft)) => {
                        json!({"key": key, "text": text, "draft": draft.json()})
                    }
                    Err(why) => json!({"key": key, "why": why}),
                };
            },
        );
    }

    /// The symbols on the chart, or that will be.
    fn symbols(&self) -> Vec<String> {
        lock(&self.want)
            .chart
            .iter()
            .map(|one| one.symbol.clone())
            .collect()
    }

    /// Takes the user's yes or no to the question, and has it done. `answer` is where Kwami waits to
    /// say what came of it.
    fn decide(&mut self, yes: bool, answer: Option<control::Answer>) {
        let said = |answer: Option<control::Answer>, text: &str| {
            if let Some(answer) = answer {
                let _ = answer.send(json!({"ok": true, "said": text}));
            }
        };
        let Some(question) = self.question.take() else {
            return said(answer, "There's nothing to answer.");
        };
        let (words, who) = match question.then {
            Then::Answer(to) => {
                let _ = to.send(match yes {
                    true => json!({"ok": true}),
                    false => control::failed("not run: the user said no in Quantika"),
                });
                return said(answer, if yes { "Going." } else { "Left it." });
            }
            Then::Run(cli, args) => {
                if yes && let Err(why) = self.apps.run(cli, &cli.command(&args, false), false) {
                    self.note = why;
                }
                return said(answer, if yes { "Going." } else { "Left it." });
            }
            Then::Leave(to) => {
                self.next = yes.then_some(to);
                return said(answer, if yes { "Going." } else { "Left it." });
            }
            Then::Forget(id) => {
                if yes {
                    self.list(|catalog| catalog.delete_run(id));
                }
                return said(answer, if yes { "It's gone." } else { "Left it." });
            }
            Then::Trade(..) if !yes => {
                self.last = format!("The user said no to: {}", question.text);
                return said(answer, "Left it.");
            }
            Then::Trade(words, who) => (words, who),
        };
        self.note = "Sending…".into();
        let (dir, what) = (self.accounts.clone(), question.text);
        // What it's called, in place of its symbol, in what's said of it.
        let symbol = match (&question.draft, words.get(1)) {
            (Some(draft), _) => draft.symbol.clone(),
            (None, Some(title)) => title.clone(),
            _ => String::new(),
        };
        let short = match words[0].as_str() {
            "account" => Some(format!("{} is open", words[2])),
            "orders" => Some("Cancelled".to_owned()),
            _ => None,
        };
        self.spawn(
            // Their yes to just this is what lets it go, so nobody is asked again.
            move || account::run(&dir, &words[0], &words[1..], who, None),
            move |glass, done| {
                let _ = glass.changed.send(());
                let line = match done {
                    Ok(text) => {
                        let line = text.lines().next().unwrap_or("Done").to_owned();
                        let line = match symbol.is_empty() || symbol.starts_with('-') {
                            true => line,
                            false => line.replace(&symbol, &named(&symbol).name),
                        };
                        let line = short.unwrap_or(line);
                        glass.last = format!("The user said yes to: {what}. It came to: {line}");
                        line
                    }
                    Err(why) => {
                        glass.last = format!("The user said yes to: {what}. It failed: {why}");
                        format!("That didn't go through: {why}")
                    }
                };
                glass.note.clone_from(&line);
                said(answer, &line);
            },
        );
    }

    /// The position that `text` names: its product, how much of it there is and what it's called.
    fn position(&self, text: &str) -> Option<(i64, Qty, String, String)> {
        let symbol = named(text).symbol;
        let (held, world) = self.held()?;
        held.stands.lines.iter().find_map(|line| {
            let product = world.products.get(&line.product)?;
            let is = product.symbol == symbol
                || product.symbol.eq_ignore_ascii_case(text)
                || product.title().eq_ignore_ascii_case(text);
            let name = named(&product.symbol).name;
            is.then(|| (line.product, line.qty, product.title(), name))
        })
    }

    /// The order that waits as `text` says: `order 8`, or a market with none of it held.
    fn order(&self, text: &str) -> Option<(i64, String, String)> {
        let mut waiting = self.waiting().into_iter();
        let number = text.to_lowercase();
        match number.strip_prefix("order ").map(|id| id.trim().parse()) {
            Some(id) => waiting.find(|one| Ok(one.0) == id),
            None if self.position(text).is_some() => None,
            None => {
                let symbol = named(text).symbol;
                waiting.find(|one| one.1 == symbol)
            }
        }
    }

    /// The orders that wait on the account shown, each as `(number, symbol, what it is)`: a position's
    /// own stop and target go with it, so they aren't among them.
    fn waiting(&self) -> Vec<(i64, String, String)> {
        let Some((held, world)) = self.held() else {
            return Vec::new();
        };
        (held.dealer.orders.iter())
            .filter_map(|order| {
                let symbol = &world.products.get(&order.product)?.symbol;
                let side = if order.side == Side::Buy {
                    "buy"
                } else {
                    "sell"
                };
                let near = order.near().map(|price| format!(" at {}", price.to_f64()));
                let (qty, name) = (qty_text(order.qty?), named(symbol).name);
                let what = format!("{side} {qty} {name}{}", near.unwrap_or_default());
                Some((order.id, symbol.clone(), what))
            })
            .collect()
    }

    /// Asks whether to close the position in `text`, or `all`, or to cancel the order that waits
    /// there, as `order 8` or its market. What to say of it, or why it can't be.
    fn propose_close(&mut self, text: &str, who: &'static str) -> Result<String, String> {
        let (held, world) = self.held().ok_or("There's no account yet")?;
        let currency = held.currency().to_owned();
        let account = held.name().to_owned();
        let (what, words) = if text.eq_ignore_ascii_case("all") {
            if held.stands.lines.is_empty() {
                return Err("Nothing is open".into());
            }
            let made = account::signed(held.stands.open, &currency);
            let count = held.stands.lines.len();
            (
                format!("Close all {count} positions, {made}"),
                owned(&["close", "--all"]),
            )
        } else if let Some((id, _, what)) = self.order(text) {
            let words = ["orders", "cancel", &id.to_string()].map(str::to_owned);
            (format!("Cancel the order to {what}"), words.to_vec())
        } else {
            let (id, _, title, name) = (self.position(text))
                .ok_or_else(|| format!("There's no {} open", named(text).name))?;
            let line = held.stands.lines.iter().find(|line| line.product == id);
            let paid = world
                .products
                .get(&id)
                .map_or(currency.as_str(), |one| one.pays_in());
            let made = line.map_or(String::new(), |line| account::signed(line.result, paid));
            (format!("Close {name}, {made}"), owned(&["close", &title]))
        };
        let words = match words[0].as_str() {
            // An order's number says whose it is.
            "orders" => words,
            _ => [words, owned(&["--account", &account])].concat(),
        };
        self.ask(
            what.clone(),
            None,
            Value::Null,
            false,
            Then::Trade(words, who),
        );
        Ok(what)
    }

    /// Takes a request: Kwami's own, or one through the socket, which only asks for a yes.
    fn control(&mut self, request: &Value, answer: control::Answer) {
        self.stale = true;
        let word = |key: &str| request[key].as_str().unwrap_or_default().trim().to_owned();
        // The socket says whose each of its requests is, so this one came from Kwami, in here.
        let ours = request.get("pid").is_none() && request["by"] == "kwami";
        let reply = |said: Result<String, String>| match said {
            Ok(text) => json!({"ok": true, "text": text}),
            Err(why) => control::failed(&why),
        };
        let verb = word("verb");
        // Another start of it, by anyone: it opens a folder as this one's user does.
        if !ours && verb == "show" {
            self.chrome.send(&self.page, "Page.bringToFront", json!({}));
            let (root, here) = (PathBuf::from(word("root")), std::env::current_dir());
            if root.is_dir() && here.is_ok_and(|here| here != root) {
                self.on_project("open", root, String::new());
            }
            return drop(answer.send(json!({"ok": true})));
        }
        if !ours {
            let pid = request["pid"]
                .as_u64()
                .and_then(|pid| u32::try_from(pid).ok());
            if !pid.is_some_and(|pid| control::descends(pid, std::process::id())) {
                return drop(answer.send(control::failed(control::NOT_MINE)));
            }
            return match verb.as_str() {
                "confirm" if self.question.is_some() => {
                    drop(answer.send(control::failed(control::BUSY)));
                }
                "confirm" => {
                    let what = request["question"].as_str().map(str::to_owned);
                    let what = what.unwrap_or_else(|| format!("Real money: {}", word("what")));
                    self.ask(what, None, Value::Null, true, Then::Answer(answer));
                }
                "trade" => self.trade(request, answer),
                one if Cli::of(one).is_some() => {
                    if let Some(cli) = Cli::of(one) {
                        self.companion(cli, request, answer);
                    }
                }
                _ => drop(answer.send(control::failed("no verb for the glass screen"))),
            };
        }
        match verb.as_str() {
            "state" => drop(answer.send(json!({"ok": true, "text": self.state()}))),
            "heard" => match says(&word("text")).filter(|_| self.question.is_some()) {
                Some(true) if self.question.as_ref().is_some_and(|one| one.tap) => {
                    let said = "That one needs your tap.";
                    let _ = answer.send(json!({"ok": true, "said": said}));
                }
                Some(yes) => self.decide(yes, Some(answer)),
                None => drop(answer.send(json!({"ok": true}))),
            },
            "chart" => {
                let symbols: Vec<String> = (request["symbols"].as_array().into_iter().flatten())
                    .filter_map(|symbol| symbol.as_str().map(str::to_owned))
                    .collect();
                let range = RANGES.iter().position(|(name, _)| *name == word("range"));
                let range = range.unwrap_or(lock(&self.want).range);
                self.want_chart(&symbols, range);
                let chart = lock(&self.want).chart.clone();
                self.spawn(
                    move || tools::quotes(&chart, range, &mut HashMap::new()),
                    move |glass, quotes| {
                        let said = match quotes {
                            Some(chart) => {
                                (glass.chart, glass.charted) = (chart, range);
                                glass.on_chart()
                            }
                            None => return drop(answer.send(reply(Err("No prices came".into())))),
                        };
                        let _ = answer.send(reply(Ok(said)));
                    },
                );
            }
            "order" => {
                let symbol = named(&word("symbol")).symbol;
                let mut words = vec![word("side"), symbol];
                words.extend(word("amount").split_whitespace().map(str::to_owned));
                for (key, flag) in [("stop", "--sl"), ("target", "--tp"), ("limit", "--limit")] {
                    if !word(key).is_empty() {
                        words.extend([flag.to_owned(), word(key)]);
                    }
                }
                if !["buy", "sell"].contains(&words[0].as_str()) {
                    return drop(answer.send(reply(Err("side: buy or sell".into()))));
                }
                self.propose(words, Value::Null, Some(answer));
            }
            "close" => {
                let said = self.propose_close(&word("symbol"), "kwami").map(|what| {
                    format!("On the user's screen, not sent: {what}. Ask them, and end your turn.")
                });
                let _ = answer.send(reply(said));
            }
            "account" => {
                let named = |one: &&Held| one.name().eq_ignore_ascii_case(&word("name"));
                let held = self.seen.iter().flat_map(|seen| &seen.held).find(named);
                let name = held.map(|one| one.name().to_owned());
                let said = match name {
                    Some(name) => {
                        self.account = name;
                        self.keep();
                        self.want_day();
                        Ok(self.state())
                    }
                    None => Err(format!("no account {}", word("name"))),
                };
                let _ = answer.send(reply(said));
            }
            // Neither trades: done at once.
            act @ ("alert" | "star") => {
                let mut touched = request.clone();
                touched["do"] = json!(act);
                self.note.clear();
                self.on_touch(&touched);
                let said = match self.note.is_empty() {
                    true => Ok(self.state()),
                    false => Err(self.note.clone()),
                };
                let _ = answer.send(reply(said));
            }
            "tool" => {
                let open = request["open"].as_bool().unwrap_or(true);
                let said = match TOOLS.iter().find(|name| **name == word("name")) {
                    Some(name) => {
                        let script = format!(
                            "window.glass&&glass.tool({}, {open}, {})",
                            json!(name),
                            json!(word("find"))
                        );
                        let params = json!({"expression": script});
                        self.chrome.send(&self.page, "Runtime.evaluate", params);
                        Ok(format!(
                            "{name} is {}",
                            if open { "open" } else { "closed" }
                        ))
                    }
                    None => Err(format!("name: {}", TOOLS.join(", "))),
                };
                let _ = answer.send(reply(said));
            }
            _ => drop(answer.send(control::failed("no verb for the glass screen"))),
        }
    }

    /// Runs a command on the accounts that came through the socket, as Kwami's `account deposit`: it
    /// needs the account's yes, as an agent's does.
    fn trade(&self, request: &Value, answer: control::Answer) {
        let word = |key: &str| request[key].as_str().unwrap_or_default().to_owned();
        let args: Words = (request["args"].as_array().into_iter().flatten())
            .filter_map(|arg| arg.as_str().map(str::to_owned))
            .collect();
        let (dir, command, who) = (self.accounts.clone(), word("command"), word("who"));
        let jobs = self.jobs.clone();
        let ask = move |what: &str| -> Result<bool, String> {
            let (to, said) = mpsc::channel();
            let (first, rest) = what.split_at(what.chars().next().map_or(0, char::len_utf8));
            let text = first.to_uppercase() + rest;
            let asked = jobs.send(Box::new(move |glass: &mut Glass| {
                glass.ask(text, None, Value::Null, true, Then::Answer(to));
            }));
            asked.map_err(|_| "Quantika has quit")?;
            let said = said.recv().map_err(|_| "Quantika has quit")?;
            match said["error"].as_str() {
                Some(why) => Err(why.to_owned()),
                None => Ok(true),
            }
        };
        self.spawn(
            move || account::run(&dir, &command, &args, &who, Some(&ask)),
            move |glass, done| {
                let _ = glass.changed.send(());
                let _ = answer.send(match done {
                    Ok(text) => json!({"ok": true, "text": text}),
                    Err(why) => control::failed(&why),
                });
            },
        );
    }

    fn on_event(&mut self, event: Event) {
        match event {
            Event::Control(request, answer) => self.control(&request, answer),
            Event::Copy(text) => {
                self.evaluate(&format!("navigator.clipboard.writeText({})", json!(text)));
            }
            Event::Usage(usage) => {
                self.usage = own::tiles(&usage, self.measured == usage::QUANTIKA);
            }
            event => drop(self.apps.on_event(event)),
        }
    }

    fn evaluate(&self, script: &str) {
        let params = json!({"expression": script});
        self.chrome.send(&self.page, "Runtime.evaluate", params);
    }

    /// Measures what the computer does only while the panel that shows it is open.
    fn measure(&self) {
        let open = self.open.iter().any(|name| name == "system");
        usage::show(match open && self.measured != usage::DATA {
            true => self.measured,
            false => usage::CLOSED,
        });
    }

    /// Goes to the project in `to`, or quits, once its user agrees if that ends any program.
    fn leave(&mut self, to: Option<PathBuf>) {
        let programs = self.apps.list();
        let on = programs.as_array().into_iter().flatten();
        let on = on.filter(|one| one["ended"] != true).count();
        if on == 0 {
            self.next = Some(to);
            return;
        }
        let what = match &to {
            Some(root) => {
                let name = root.file_name().unwrap_or_default().to_string_lossy();
                format!("Open {name}")
            }
            None => "Quit".to_owned(),
        };
        let s = if on == 1 { "" } else { "s" };
        let text = format!("{what}, which ends the {on} program{s} running in the panels here");
        self.ask(text, None, Value::Null, false, Then::Leave(to));
    }

    /// Fills the screen, or comes down from it to a window, and starts that way from now on.
    fn fill(&mut self) {
        let jobs = self.jobs.clone();
        let ask = "Browser.getWindowForTarget";
        self.chrome.ask(&self.page, ask, json!({}), move |said| {
            let Ok(said) = said else { return };
            let _ = jobs.send(Box::new(move |glass| {
                let full = said["bounds"]["windowState"] != "fullscreen";
                let state = if full { "fullscreen" } else { "normal" };
                let to = json!({"windowId": said["windowId"], "bounds": {"windowState": state}});
                glass
                    .chrome
                    .send(&glass.page, "Browser.setWindowBounds", to);
                let path = session::config_path();
                let mut config = session::load_config(&path);
                config["full_screen"] = json!(full);
                if let Err(why) = session::save_config(&path, &config) {
                    glass.note = why;
                }
            }));
        });
    }

    /// Goes to the project in `root`, shows its folder, or changes it as `act` says.
    fn on_project(&mut self, act: &str, root: PathBuf, name: String) {
        match act {
            "folder" => drop(crate::term::open_url(&root.to_string_lossy())),
            "open" if !root.is_dir() => self.note = "That folder is gone".into(),
            "open" => self.leave(Some(root)),
            _ => {
                let act = act.to_owned();
                self.spawn(
                    move || own::project(&act, &root, &name),
                    |glass, said| glass.note = said.unwrap_or_else(|why| why),
                );
            }
        }
    }

    /// Does what the user touched on the page.
    fn on_touch(&mut self, touched: &Value) {
        let word = |key: &str| touched[key].as_str().unwrap_or_default().to_owned();
        let symbol = word("symbol");
        match touched["do"].as_str().unwrap_or_default() {
            // The page has just been opened, or again.
            "ready" => {
                self.told.clear();
                self.tools.leave_all();
                self.apps.forget();
            }
            // Typed and pressed in a program's terminal.
            "term" => {
                let act = word("act");
                self.apps.on_touch(&act, touched);
            }
            "start" => match self.apps.start(touched) {
                Ok(()) => self.remember(),
                Err(why) => self.note = why,
            },
            "chats" => {
                if let Err(why) = self.apps.chat(touched) {
                    self.note = why;
                }
            }
            "mail" => self.send_mail(touched),
            "browse" => {
                if let Err(why) = self.apps.site.on_touch(touched) {
                    self.note = why;
                    self.stale = true;
                }
            }
            "project" => self.on_project(&word("act"), PathBuf::from(word("root")), word("name")),
            "trust" => {
                let path = session::config_path();
                let mut config = session::load_config(&path);
                if let Ok(root) = std::env::current_dir() {
                    app::trust(&mut config, &root);
                }
                if let Err(why) = session::save_config(&path, &config) {
                    self.note = why;
                }
            }
            "widget" => {
                let id = touched["id"].as_u64().unwrap_or_default();
                self.tools.widget(id, &word("name"));
            }
            "measure" => {
                self.measured = match word("of").as_str() {
                    "machine" => usage::MACHINE,
                    "quantika" => usage::QUANTIKA,
                    _ => usage::DATA,
                };
                self.usage = Value::Null;
                self.measure();
            }
            // What a panel shows: what a command says, or a market's trades as they come.
            "get" => {
                let words = touched["words"].as_array().into_iter().flatten();
                let words = words.filter_map(|word| word.as_str().map(str::to_owned));
                let id = touched["id"].as_u64().unwrap_or_default();
                self.tools.get(id, words.collect());
            }
            "follow" => {
                let id = touched["id"].as_u64().unwrap_or_default();
                self.tools.follow(id, &symbol);
            }
            "leave" => self.tools.leave(touched["id"].as_u64().unwrap_or_default()),
            "panels" => {
                let open = touched["open"].as_array().into_iter().flatten();
                self.open = open
                    .filter_map(|name| name.as_str().map(str::to_owned))
                    .collect();
                self.measure();
            }
            "star" => {
                let one = named(&symbol);
                let on = touched["on"] != false;
                self.list(|catalog| match on {
                    true => catalog.add_watch(&one),
                    false => catalog.remove_watch(&one.symbol),
                });
            }
            "alert" => {
                let price = touched["price"].as_f64().filter(|price| price.is_finite());
                let Some(price) = price else {
                    self.note = "An alert needs a price".into();
                    return;
                };
                let symbol = named(&symbol).symbol;
                let now = self.price(&symbol).map(|(now, _)| now);
                let above = now.filter(|now| *now != price).map(|now| now < price);
                self.list(|catalog| catalog.add_alert(&symbol, above, price).map(drop));
            }
            act @ ("unalert" | "realert") => {
                let id = touched["id"].as_i64().unwrap_or_default();
                self.list(|catalog| match act {
                    "unalert" => catalog.remove_alert(id),
                    _ => catalog.renew_alert(id),
                });
            }
            "forget" => {
                let id = touched["id"].as_i64().unwrap_or_default();
                let what = format!("Delete run {id}, with its trades, for good");
                self.ask(what, None, Value::Null, false, Then::Forget(id));
            }
            "golive" => {
                if let Err(why) = self.go_live(&word("spec")) {
                    self.note = why;
                }
            }
            "halt" => self.note = lock(&self.running).stop(),
            // Only a page of the web, in the user's own browser.
            "web" => {
                let url = word("url");
                if url.starts_with("https://") || url.starts_with("http://") {
                    let _ = crate::term::open_url(&url);
                }
            }
            "chart" => {
                let symbols: Vec<String> = (touched["symbols"].as_array().into_iter().flatten())
                    .filter_map(|symbol| symbol.as_str().map(str::to_owned))
                    .collect();
                let range = touched["range"].as_u64().map(|range| range as usize);
                let range = range.unwrap_or(lock(&self.want).range);
                self.want_chart(&symbols, range);
            }
            "find" => {
                let found = matches(&word("text")).into_iter().take(6);
                let found: Vec<Value> = found
                    .map(|one| json!({"symbol": one.symbol, "label": one.label, "name": one.name}))
                    .collect();
                self.found = json!(found);
            }
            "order" => {
                self.propose(order_words(touched), touched.clone(), None);
            }
            "try" => self.try_order(touched),
            "close" => {
                if let Err(why) = self.propose_close(&symbol, "you") {
                    self.note = why;
                }
            }
            // The other way, as much of it, and a stop under what's held.
            act @ ("reverse" | "protect") => {
                let Some((id, qty, title, name)) = self.position(&symbol) else {
                    self.note = format!("There's no {} open", named(&symbol).name);
                    return;
                };
                let side = if qty > Qty::ZERO { "sell" } else { "buy" };
                if act == "reverse" {
                    let twice = qty_text(qty.abs() + qty.abs()).replace(',', "");
                    return self.propose(owned(&[side, &title, &twice]), Value::Null, None);
                }
                let has = self
                    .held()
                    .and_then(|(held, _)| account::exit(&held.dealer, id, true));
                if has.is_some() {
                    self.note = format!("{name} has a stop already");
                    return;
                }
                let words = owned(&[side, &title, "all", "--stop", "3%"]);
                self.propose(words, Value::Null, None);
            }
            // To the question that's shown, not to one that took its place as they touched it.
            act @ ("yes" | "no") => {
                if self
                    .question
                    .as_ref()
                    .is_some_and(|one| touched["id"] == one.id)
                {
                    self.decide(act == "yes", None);
                }
            }
            "account" => {
                self.account = word("name");
                self.keep();
                self.want_day();
            }
            "open" => {
                let taken: Vec<&str> = (self.seen.iter().flat_map(|seen| &seen.held))
                    .map(Held::name)
                    .collect();
                let names = (1..).map(|n| match n {
                    1 => "Main".to_owned(),
                    n => format!("Main {n}"),
                });
                let free = names
                    .into_iter()
                    .find(|name| !taken.contains(&name.as_str()));
                let name = free.unwrap_or_default();
                let words = owned(&["account", "open", &name]);
                let text = format!("Open {name}, with 100,000 of virtual money");
                self.ask(text, None, Value::Null, false, Then::Trade(words, "you"));
            }
            "say" => {
                self.note.clear();
                self.kwami.say(&word("text"), false);
            }
            "voice" => self.kwami.voice(),
            "hush" => self.kwami.stop(),
            "full" => self.fill(),
            "quit" => self.leave(None),
            _ => {}
        }
    }

    /// Keeps Claude Code's conversations here, to go on with later.
    fn remember(&mut self) {
        let programs = self.apps.terms.programs();
        for id in programs.into_iter().filter_map(|one| one.session) {
            if !self.talks.contains(&id) {
                self.talks.insert(0, id);
            }
        }
        self.talks.truncate(TALKS);
        self.keep();
    }

    /// Sends the mail the user wrote, as they saw it would go.
    fn send_mail(&mut self, touched: &Value) {
        let mail = touched["mail"].as_array().into_iter().flatten();
        let mail: Words = mail
            .filter_map(|word| word.as_str().map(str::to_owned))
            .collect();
        let words = tools::send(&mail, false);
        self.sent = json!({"busy": true});
        self.spawn(
            move || EMAIL.does(&words, &companion::path_of(&[])),
            |glass, done| {
                glass.sent = match done {
                    Ok(said) => json!({"ok": true, "said": said}),
                    Err(why) => json!({"why": why}),
                };
            },
        );
    }

    /// What an agent that runs here asks vpn-cli or email-cli: what only reads is answered, and
    /// the rest waits for the user's touch.
    fn companion(&mut self, cli: &'static Cli, request: &Value, answer: control::Answer) {
        let args = request["args"].as_array().into_iter().flatten();
        let args: Words = args
            .filter_map(|arg| arg.as_str().map(str::to_owned))
            .collect();
        let path = companion::path_of(&[]);
        let said = |said: Result<String, String>| match said {
            Ok(text) => json!({"ok": true, "text": text}),
            Err(why) => control::failed(&why),
        };
        match cli.waits(&args) {
            Err(why) => drop(answer.send(control::failed(&why))),
            Ok(false) => {
                thread::spawn(move || drop(answer.send(said(cli.read(&args, &path)))));
            }
            Ok(true) if self.question.is_some() => {
                drop(answer.send(control::failed(control::BUSY)));
            }
            Ok(true) => {
                let asked = args.clone();
                self.spawn(
                    move || cli.question(&cli.found(&path)?, &args, &path),
                    move |glass, question| {
                        let _ = answer.send(match question {
                            Err(why) => control::failed(&why),
                            // Another came first while this one was worked out.
                            Ok(_) if glass.question.is_some() => control::failed(control::BUSY),
                            Ok(question) => {
                                let then = Then::Run(cli, asked);
                                glass.ask(question, None, Value::Null, true, then);
                                said(Ok(format!(
                                    "Nothing has run yet: the screen asks the user, and only they \
                                     say yes there. Tell them it waits. {}",
                                    cli.after
                                )))
                            }
                        });
                    },
                );
            }
        }
    }

    /// Starts the live run `spec` describes, which goes on when this screen closes. One with real
    /// money, or the first on an account, asks here for the user's yes before it trades.
    fn go_live(&mut self, spec: &str) -> Result<(), String> {
        let home = self.home.clone().ok_or("no project to run it in")?;
        let words: Vec<String> = spec.split_whitespace().map(str::to_owned).collect();
        commands::live_spec(&words)?;
        if lock(&self.running).is_running() {
            return Err("A strategy trades already: stop it first".into());
        }
        let run = Arc::clone(&self.running);
        panes::live::launch(&home, &words, move |served| match served {
            Ok(stream) => follow(&run, stream),
            Err(why) => drop(lock(&run).on_update(running::Update::Done(Err(why)))),
        })
        .map_err(|err| format!("Couldn't start it: {err}"))?;
        lock(&self.running).run = Some(Run::new(spec.to_owned()));
        Ok(())
    }

    /// The live run as far as it has gone.
    fn run_now(&self) -> Value {
        // One may have been started from a terminal, or before this screen.
        if !lock(&self.running).is_running()
            && let Some(home) = &self.home
            && let Ok(stream) = UnixStream::connect(running::socket(home))
        {
            follow(&self.running, stream);
        }
        let live = lock(&self.running);
        let Some(run) = &live.run else {
            return Value::Null;
        };
        let snap = run.snap.as_ref().map(|snap| {
            json!({"at": snap.at / SECOND, "equity": snap.equity, "holdings": snap.holdings,
                "orders": snap.orders, "lag": snap.lag.map(|lag| lag as f64 / 1e6)})
        });
        let curve = run.equity.iter().step_by(run.equity.len() / CURVE + 1);
        let curve: Vec<Value> = curve
            .map(|(at, equity)| json!([at / SECOND, equity]))
            .collect();
        let said = &run.log[run.log.len().saturating_sub(SAID)..];
        json!({"spec": run.spec, "started": run.started / SECOND, "running": run.running,
            "start": run.start, "snap": snap, "equity": curve, "log": said})
    }

    /// What the chart shows, in words.
    fn on_chart(&self) -> String {
        let lines: Vec<String> = (self.chart.iter())
            .map(|one| {
                let (name, price) = (&one.name, one.price_text());
                format!("{} ({name}) {:+.2}%, at {price}", one.symbol, one.change)
            })
            .collect();
        let range = RANGES[self.charted].0;
        format!(
            "On the chart, over {range}, from the same start: {}.",
            lines.join("; ")
        )
    }

    /// What's on the screen, for Kwami.
    fn state(&self) -> String {
        let mut said = vec![self.on_chart()];
        match self.held() {
            Some((held, world)) => {
                let currency = held.currency();
                let (made, part) = account::today(&held.days, &held.stands, world.now());
                said.push(format!(
                    "Account {}, of virtual money: worth {}, {} today ({part:+.2}%), {} available.",
                    held.name(),
                    amount_text(held.stands.equity, currency),
                    account::signed(made, currency),
                    amount_text(held.stands.free(), currency),
                ));
                for line in &held.stands.lines {
                    if let Some(product) = world.products.get(&line.product) {
                        let way = if line.qty > Qty::ZERO {
                            "Holds"
                        } else {
                            "Is short"
                        };
                        let stop = account::exit(&held.dealer, line.product, true);
                        let stop = stop.and_then(|order| order.near());
                        said.push(format!(
                            "{way} {} {} ({}), {}, {}.",
                            qty_text(Qty(line.qty.0.abs())),
                            product.title(),
                            named(&product.symbol).name,
                            account::signed(line.result, product.pays_in()),
                            stop.map_or("with no stop".into(), |at| {
                                format!("with a stop at {}", at.to_f64())
                            }),
                        ));
                    }
                }
                for (id, _, what) in self.waiting() {
                    said.push(format!("Order {id} waits: {what}."));
                }
                let all = self.seen.iter().flat_map(|seen| &seen.held);
                let names: Vec<&str> = all.map(Held::name).collect();
                said.push(format!("Accounts: {}.", names.join(", ")));
            }
            None => said.push("There's no account yet: account open Main opens one.".into()),
        }
        if let Some(question) = &self.question {
            said.push(format!(
                "Waiting for the user's yes or no: {}.",
                question.text
            ));
        }
        for one in self.alerts.iter().filter(|one| one.fired.is_none()) {
            let decimals = self.price(&one.symbol).map_or(2, |(_, decimals)| decimals);
            said.push(format!(
                "Alert {}: {}.",
                one.id,
                alerts::tell(one, decimals)
            ));
        }
        if !self.open.is_empty() {
            said.push(format!("Panels open: {}.", self.open.join(", ")));
        }
        if !self.last.is_empty() {
            said.push(self.last.clone());
        }
        said.join("\n")
    }

    /// Tells the page what changed since it was last told.
    fn show(&mut self) {
        if self.page.session().is_none() {
            return;
        }
        let kwami = self.kwami_now();
        // What's said now goes over what was noted before.
        if kwami["text"] != self.spoke {
            self.spoke = kwami["text"].clone();
            self.stale |= !std::mem::take(&mut self.note).is_empty();
        }
        let mut all = vec![("kwami", kwami)];
        if std::mem::take(&mut self.stale) || self.told.len() < 2 {
            all.push(("chart", self.chart_now()));
            all.push(("account", self.account_now()));
            let day = MAP.iter().filter_map(|symbol| self.day.get(*symbol));
            let map = day.map(|one| {
                json!({"symbol": one.symbol, "label": one.label, "name": one.name, "change": one.change})
            });
            all.push(("map", map.collect()));
            all.push(("found", self.found.clone()));
            all.push(("tried", self.tried.clone()));
            all.push(("watch", self.watch_now()));
            all.push(("alerts", self.alerts_now()));
            all.push(("note", json!(self.note)));
            all.push(("question", self.question_now()));
            all.push(("sent", self.sent.clone()));
            all.push(("talks", json!(self.talks)));
        }
        if self.lived.elapsed() >= LIVE_EVERY {
            self.lived = Instant::now();
            all.push(("live", json!(*lock(&self.live))));
            all.push(("depth", lock(&self.depth).clone()));
        }
        if self.ran.elapsed() >= RUN_EVERY {
            self.ran = Instant::now();
            all.push(("run", self.run_now()));
        }
        all.push(("terms", self.apps.list()));
        if self.open.iter().any(|one| one == "whatsapp") {
            all.push(("whatsapp", self.apps.chats()));
        }
        if self.open.iter().any(|one| one == "browser") {
            all.push(("browser", self.apps.site.state()));
            if let Some(script) = self.apps.site.script() {
                self.evaluate(&script);
            }
        }
        all.push(("usage", self.usage.clone()));
        for script in self.apps.scripts(&self.open) {
            self.evaluate(&script);
        }
        for script in self.tools.scripts() {
            self.evaluate(&format!("window.glass&&{script}"));
        }
        for (key, value) in all {
            let text = value.to_string();
            if self.told.get(key) != Some(&text) {
                self.evaluate(&format!("window.glass&&glass.set({}, {text})", json!(key)));
                self.told.insert(key, text);
            }
        }
    }

    fn question_now(&self) -> Value {
        let Some(question) = &self.question else {
            return Value::Null;
        };
        let draft = question.draft.as_ref().map(Draft::json);
        json!({
            "id": question.id, "text": question.text, "draft": draft,
            "touched": question.touched, "tap": question.tap,
            "run": matches!(question.then, Then::Run(..)),
        })
    }

    fn kwami_now(&self) -> Value {
        let talk = self.kwami.talk();
        let mood = match talk.mood {
            Mood::Idle if talk.listening => "listening",
            Mood::Idle => "idle",
            Mood::Listening => "listening",
            Mood::Thinking => "thinking",
            Mood::Speaking => "speaking",
        };
        let last = (talk.live.iter().rev().chain(talk.said.iter().rev()))
            .find(|said| matches!(said, Said::You(_) | Said::Kwami(_)));
        let (who, text) = match last {
            Some(Said::You(text)) => ("you", text.as_str()),
            Some(Said::Kwami(text)) => ("kwami", text.as_str()),
            _ => ("", ""),
        };
        json!({
            "mood": mood, "level": (talk.level * 50.0).round() / 50.0, "busy": talk.busy,
            "listening": talk.listening, "who": who, "text": text, "note": talk.note,
        })
    }

    /// The lines, each point as when it was and how far it was from where all start, in percent.
    fn chart_now(&self) -> Value {
        let want = lock(&self.want);
        let lines: Vec<Value> = (self.chart.iter())
            .filter(|one| want.chart.iter().any(|wanted| wanted.symbol == one.symbol))
            .map(|one| {
                let start = one.price / (1.0 + one.change / 100.0);
                let points: Vec<(f64, f64)> = (one.chart.iter())
                    .map(|(at, price)| (*at, ((price / start - 1.0) * 1e4).round() / 1e2))
                    .collect();
                json!({
                    "symbol": one.symbol, "label": one.label, "name": one.name,
                    "price": one.price, "decimals": one.decimals, "change": one.change,
                    "open": one.open, "points": points,
                })
            })
            .collect();
        let names = RANGES.map(|(name, _)| name);
        json!({"range": want.range, "ranges": names, "shown": self.charted, "lines": lines})
    }

    /// The watchlist, group by group, with the day's prices.
    fn watch_now(&self) -> Value {
        let rows = self.watch.iter().map(|one| {
            let day = self.day.get(&one.symbol);
            json!({
                "symbol": one.symbol, "label": one.label, "name": one.name,
                "group": yahoo::group(&one.symbol).title().1,
                "price": day.map(|day| day.price), "decimals": day.map(|day| day.decimals),
                "change": day.map(|day| day.change), "open": day.map(|day| day.open),
                "spark": self.spark(&one.symbol),
            })
        });
        rows.collect()
    }

    /// The day's prices of `symbol`.
    fn spark(&self, symbol: &str) -> Vec<f64> {
        let day = self.day.get(symbol).into_iter();
        day.flat_map(|day| day.chart.iter().map(|(_, price)| *price))
            .collect()
    }

    fn account_now(&self) -> Value {
        let Some(seen) = &self.seen else {
            // None was ever opened, or they're still being read.
            let none = !self.accounts.join("accounts.db").exists();
            return json!({"none": none});
        };
        let Some((held, world)) = self.held() else {
            return json!({"none": true});
        };
        let (made, part) = account::today(&held.days, &held.stands, world.now());
        let own = held.currency();
        let equity = held.stands.equity.to_f64();
        let positions: Vec<Value> = (held.stands.lines.iter())
            .filter_map(|line| {
                let product = world.products.get(&line.product)?;
                let what = named(&product.symbol);
                let marks = &world.marks;
                let paid = product.pays_in();
                let in_own = |amount| marks.convert(amount, paid, own).ok().map(Money::to_f64);
                let exit = |stop| {
                    let order = account::exit(&held.dealer, line.product, stop);
                    order.and_then(Order::near).map(Price::to_f64)
                };
                let entry = product.average(held.dealer.book.position(line.product));
                Some(json!({
                    "title": product.title(), "symbol": product.symbol, "label": what.label,
                    "name": what.name, "qty": line.qty.to_f64(),
                    "result": in_own(line.result), "value": in_own(line.value),
                    "stop": exit(true), "target": exit(false), "price": line.price.to_f64(),
                    "entry": entry.to_f64(), "decimals": product.decimals,
                    "part": account::percent(line), "margin": in_own(line.margin),
                    "spark": self.spark(&product.symbol),
                }))
            })
            .collect();
        let waiting: Vec<Value> = (self.waiting().into_iter())
            .map(|(id, symbol, what)| {
                let Watch { label, name, .. } = named(&symbol);
                // What it waits for, without its number.
                let line = held.dealer.orders.iter().find(|order| order.id == id);
                let line = line.map_or(what, |order| held.line(order, world));
                let line = line.split_once(": ").map_or(line.as_str(), |(_, rest)| rest);
                json!({"id": id, "symbol": symbol, "label": label, "name": name, "line": line, "spark": self.spark(&symbol)})
            })
            .collect();
        let all: Vec<Value> = (seen.held.iter())
            .map(|one| json!({"name": one.name(), "worth": one.stands.equity.to_f64()}))
            .collect();
        let stands = &held.stands;
        let record = held.record();
        let days: Vec<(i64, f64)> = (record.days.iter())
            .map(|(at, day)| (at / SECOND, day.equity.to_f64()))
            .collect();
        let orders: Vec<String> = (held.orders.iter().rev().take(ORDERS))
            .map(|order| held.line(order, world))
            .collect();
        json!({
            "name": held.name(), "currency": own, "worth": equity, "today": made.to_f64(),
            "part": part, "all": all, "positions": positions, "waiting": waiting,
            "open": stands.open.to_f64(), "closed": stands.closed.to_f64(),
            "free": stands.free().to_f64(), "used": stands.used.to_f64(),
            "paid": stands.paid_in.to_f64(), "days": days, "orders": orders,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_bare_yes_or_no_answers() {
        for yes in ["Yes.", "yes, do it!", "Sí", "Yeah", "YES PLEASE"] {
            assert_eq!(says(yes), Some(true), "{yes}");
        }
        for no in ["No.", "no, don’t", "Cancel it"] {
            assert_eq!(says(no), Some(false), "{no}");
        }
        for neither in [
            "yes but half of it",
            "yesterday",
            "no stop please",
            "buy it",
            "",
            "ok so",
        ] {
            assert_eq!(says(neither), None, "{neither}");
        }
    }

    #[test]
    fn its_own_voice_heard_back_is_no_answer() {
        assert!(answers("Yes.", "You risk 374 to make 747. Shall I?"));
        assert!(answers("no", "Shall I?"));
        assert!(!answers("yes", "Say yes and it goes."));
        assert!(!answers("buy more", "Shall I?"));
    }

    #[test]
    fn markets_go_by_the_names_people_use() {
        for (said, symbol) in [
            ("Bitcoin", "BTC-USD"),
            ("nvidia", "NVDA"),
            ("AAPL", "AAPL"),
            ("gold", "GC=F"),
            ("BTC-USD", "BTC-USD"),
            ("ETH", "ETH-USD"),
            ("ether", "ETH-USD"),
            ("Ethereum", "ETH-USD"),
            ("binance:ETHUSDT", "binance:ETHUSDT"),
            ("Solana", "SOL-USD"),
            ("Apple", "AAPL"),
            ("tesla", "TSLA"),
            ("S&P 500", "^GSPC"),
        ] {
            assert_eq!(named(said).symbol, symbol, "{said}");
        }
        for symbol in FIRST.iter().chain(&MAP) {
            assert_ne!(named(symbol).name, *symbol, "{symbol} has a name");
        }
    }

    /// A screen with no page behind it, as no Chrome runs in the tests.
    fn screen() -> (Glass, mpsc::Receiver<Job>) {
        let dir = std::env::temp_dir().join(format!("quantika-glass-{}", std::process::id()));
        let (tx, _events) = mpsc::sync_channel(8);
        let chrome = Chrome::screen(&dir, "file:///page", false, &tx);
        let apps = Apps::new(&dir, tx.clone());
        let kwami = Kwami::start(&dir, Path::new("quantika-cli"), tx, true);
        let ((jobs, done), (changed, _look)) = (mpsc::channel(), mpsc::channel());
        (
            Glass::new(chrome, kwami, jobs, changed, dir.join("screen.json"), apps),
            done,
        )
    }

    fn asked(glass: &mut Glass, request: Value) -> Value {
        let (answer, answered) = mpsc::channel();
        glass.control(&request, answer);
        answered.try_recv().unwrap_or_default()
    }

    #[test]
    fn real_money_goes_with_a_touch_and_never_with_a_word() {
        let (mut glass, _done) = screen();
        let (answer, answered) = mpsc::channel();
        let real = json!({"verb": "confirm", "what": "live", "pid": std::process::id()});
        glass.control(&real, answer);
        let id = glass.question.as_ref().unwrap().id;

        // Spoken, it says that it needs a touch, and goes on waiting.
        let heard = json!({"verb": "heard", "text": "Yes.", "by": "kwami"});
        let said = asked(&mut glass, heard);
        assert!(said["said"].as_str().unwrap().contains("tap"), "{said}");
        assert!(answered.try_recv().is_err() && glass.question.is_some());

        // A touch on the question before it isn't one on this.
        glass.on_touch(&json!({"do": "yes", "id": id - 1}));
        assert!(answered.try_recv().is_err());
        glass.on_touch(&json!({"do": "yes", "id": id}));
        assert_eq!(answered.try_recv().unwrap()["ok"], true);
        assert!(glass.question.is_none());
    }

    #[test]
    fn it_quits_at_a_touch_and_opens_the_folder_of_another_start() {
        let (mut glass, _done) = screen();
        glass.on_touch(&json!({"do": "quit"}));
        assert_eq!(glass.next.take(), Some(None));

        // Another start is no child of this one, as the socket says.
        let root = std::env::temp_dir().canonicalize().unwrap();
        let show = json!({"verb": "show", "root": root, "pid": 1});
        assert_eq!(asked(&mut glass, show)["ok"], true);
        assert_eq!(glass.next.take(), Some(Some(root.clone())));

        // Without a folder, or with the one that's open, it only comes to the front.
        for root in [Value::Null, json!(std::env::current_dir().unwrap())] {
            let show = json!({"verb": "show", "root": root, "pid": 1});
            assert_eq!(asked(&mut glass, show)["ok"], true);
            assert_eq!(glass.next, None);
        }
        assert_eq!(own::last(&json!({"root": root})), Ok(root));
    }

    #[test]
    fn a_program_can_t_say_yes_for_the_user() {
        let (mut glass, _done) = screen();
        let words = owned(&["buy", "BTC-USD", "1"]);
        glass.ask(
            "Buy 1 Bitcoin".into(),
            None,
            Value::Null,
            false,
            Then::Trade(words, "kwami"),
        );
        // Through the socket, whatever it calls itself.
        for verb in ["heard", "order", "close", "chart", "tool"] {
            let me = std::process::id();
            let request = json!({"verb": verb, "text": "yes", "by": "kwami", "pid": me});
            assert_eq!(asked(&mut glass, request)["ok"], false, "{verb}");
        }
        assert!(glass.question.is_some() && glass.note.is_empty());

        // The user's own no, said to Kwami, drops it.
        let heard = json!({"verb": "heard", "text": "no", "by": "kwami"});
        assert_eq!(asked(&mut glass, heard)["said"], "Left it.");
        assert!(glass.question.is_none());
        // With nothing asked, a yes is for Kwami to understand.
        let heard = json!({"verb": "heard", "text": "yes", "by": "kwami"});
        assert!(asked(&mut glass, heard)["said"].is_null());
    }

    #[test]
    fn an_order_not_answered_is_never_sent() {
        let (mut glass, done) = screen();
        let (answer, answered) = mpsc::channel();
        glass.ask("Real".into(), None, Value::Null, true, Then::Answer(answer));
        let words = owned(&["buy", "BTC-USD", "1"]);
        glass.ask(
            "Buy 1 Bitcoin".into(),
            None,
            Value::Null,
            false,
            Then::Trade(words, "you"),
        );
        assert_eq!(answered.try_recv().unwrap()["ok"], false);
        glass.withdraw("they didn't answer in time");
        assert!(done.try_recv().is_err() && glass.last.starts_with("Not sent"));
    }

    #[test]
    fn an_order_that_waits_shows_and_goes_only_with_a_yes() {
        let (mut glass, _done) = screen();
        let dir = std::env::temp_dir().join(format!("quantika-waits-{}", std::process::id()));
        glass.on_accounts(accounts::sample(&dir));
        // Its position's own stop and target aren't orders of their own.
        let waiting = glass.waiting();
        let what: Vec<&str> = waiting.iter().map(|one| one.2.as_str()).collect();
        assert_eq!(what, ["buy 10 Apple at 330", "buy 1 S&P 500"]);
        assert!(glass.state().contains("waits: buy 10 Apple at 330"));
        // Which way each position is, as one that's sold short makes money as its price falls.
        let state = glass.state();
        assert!(state.contains("Holds 25 AAPL (Apple)") && state.contains("with a stop at 320"));
        assert!(state.contains("Is short 3 "), "{state}");

        let number = format!("Order {}", waiting[0].0);
        let what = glass.propose_close(&number, "kwami").unwrap();
        assert_eq!(what, "Cancel the order to buy 10 Apple at 330");
        let question = glass.question.as_ref().unwrap();
        let words = owned(&["orders", "cancel", &waiting[0].0.to_string()]);
        assert!(matches!(&question.then, Then::Trade(had, "kwami") if *had == words));
        assert!(!question.tap);

        // A market held is closed, whatever waits on it.
        assert!(
            glass
                .propose_close("Apple", "you")
                .unwrap()
                .starts_with("Close Apple")
        );
        assert!(glass.propose_close("order 999", "you").is_err());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_order_panel_s_order_is_a_command_s_words() {
        let touched = json!({"side": "buy", "symbol": "AAPL", "amount": " 10% ", "stop": "3%",
            "target": "", "limit": "330", "at": ""});
        let words = ["buy", "AAPL", "10%", "--limit", "330", "--sl", "3%"];
        assert_eq!(order_words(&touched), owned(&words));
        assert!(Wanted::parse(Side::Buy, &order_words(&touched)[1..], false).is_ok());
    }

    #[test]
    fn only_what_opens_nothing_goes_without_its_stop() {
        let qty = |units: f64| Qty::from_f64(units);
        assert!(closes(qty(10.0), Side::Sell, qty(10.0)) && closes(qty(-3.0), Side::Buy, qty(1.0)));
        for (held, side, wanted) in [
            (0.0, Side::Sell, 1.0),
            (0.0, Side::Buy, 1.0),
            (10.0, Side::Sell, 10.5),
            (10.0, Side::Buy, 1.0),
            (-3.0, Side::Sell, 1.0),
        ] {
            assert!(!closes(qty(held), side, qty(wanted)), "{held} {wanted}");
        }
        let words = owned(&[
            "sell", "SAP.DE", "5", "--sl", "3%", "--limit", "9", "--tp", "2R",
        ]);
        let bare = owned(&["sell", "SAP.DE", "5", "--limit", "9"]);
        assert_eq!(without_exits(&words), bare);
    }

    #[test]
    fn what_an_order_would_be_is_worked_out_and_never_asked_nor_sent() {
        let (mut glass, done) = screen();
        let order = json!({"do": "try", "key": 3, "side": "buy", "symbol": "AAPL", "amount": "1"});
        glass.on_touch(&order);
        assert_eq!(
            glass.tried,
            json!({"key": 3, "why": "Open an account to trade"})
        );
        assert!(glass.question.is_none() && done.try_recv().is_err());
    }

    #[test]
    fn the_page_has_every_tool_kwami_can_open() {
        let page = html();
        for tool in TOOLS {
            assert!(page.contains(&format!("\ntool('{tool}', {{ ")), "{tool}");
            assert!(about().contains(&format!("{tool}: ")), "{tool}");
        }
        assert_eq!(page.matches("\ntool('").count(), TOOLS.len());
        assert!(!page.contains("/*TOOLS*/") && !page.contains("/*PANES*/"));
    }

    /// The scripts are one: a name made twice in them leaves the whole screen blank.
    #[test]
    fn no_name_of_the_page_s_is_made_twice() {
        let page = html();
        let name = |line: &str| {
            let line = (line.strip_prefix("const ")).or_else(|| line.strip_prefix("let "))?;
            let end = line.find(|c: char| !c.is_alphanumeric() && c != '_')?;
            (end > 0).then(|| line[..end].to_owned())
        };
        let mut made: Vec<String> = page.lines().filter_map(name).collect();
        assert!(made.len() > 100);
        made.sort();
        let twice: Vec<_> = made.windows(2).filter(|two| two[0] == two[1]).collect();
        assert!(twice.is_empty(), "{twice:?}");
    }

    #[test]
    fn the_page_has_its_fonts_and_asks_the_network_nothing() {
        let page = html();
        assert!(page.contains("font-weight:600") && !page.contains("/*FONTS*/"));
        assert!(page.contains("default-src 'none'"));
        assert!(!page.contains("https:") && !page.contains("src=\"http"));
    }
}
