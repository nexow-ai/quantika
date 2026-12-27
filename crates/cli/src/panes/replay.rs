//! A replay: a run's bars, or a stored series', one after another as they came, with the fills and
//! the equity up to then and nothing from after it. Or a market's by the clock of the account that
//! trades the past, which each bar moves on.

use std::ops::Range;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent};
use quantika_broker::{Status, World};
use quantika_core::time::{DAY, fmt_date, fmt_ts, now};
use quantika_core::{Bar, Interval, Price, Qty, Side, Ts};
use quantika_data::yahoo::format_price;
use quantika_data::{FillRow, Series as Stored};
use quantika_run::{past, prices};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use serde_json::{Value, json};

use super::bars::decimals;
use super::chart::{draw_price, draw_prices, draw_times};
use super::pictures::{Lines, Pictures, short};
use super::{Action, Cmd, Shared, View, hint};
use crate::accounts::Held;
use crate::app::Event;
use crate::chart::{self, Axis, Fill, Mark, Plot, Series, Shape};
use crate::commands;
use crate::theme::{self, FALL, MUTED, RISE};
use crate::ui;

/// How many bars a second it plays, slowest first, and the one it starts with.
const SPEEDS: [u32; 8] = [1, 2, 5, 10, 25, 50, 100, 250];
const SPEED: usize = 2;
/// How often it looks whether the next bar is due.
const BEAT: Duration = Duration::from_millis(50);
/// The longest it makes up for after not being looked at, as when another pane was zoomed.
const LATE: Duration = Duration::from_millis(500);
/// The columns a bar takes, and the fewest bars it has room for.
const COLUMNS: usize = 2;
const FEWEST: usize = 10;
/// The most bars of the past it keeps, which is as many as a wide screen shows.
const KEPT: usize = 1_000;

/// What it plays: a run of the catalog's, or a series of it by its symbol, as the command line
/// names it, and its interval.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum What {
    Run(i64),
    Bars(String, Interval),
    /// This market, by the clock of the account that trades the past.
    Past(String),
}

/// Where its bars are: a catalog's in their file, and those of the past here.
enum Kept {
    Stored(Stored),
    Past(Vec<Bar>),
}

/// What its threads say, for the past, whose bars and orders take a while.
#[derive(Default)]
pub(super) struct Said {
    /// Since when the account is moving on, while it is.
    busy: Option<Instant>,
    /// Why it couldn't.
    why: Option<String>,
    /// The bars of a market by a time there.
    pub(super) bars: Option<(String, Ts, Result<past::Charted, String>)>,
}

/// The bars it plays, and a run's fills and equity.
pub(super) struct Tape {
    kept: Kept,
    /// The part of the series it plays.
    range: Range<usize>,
    interval: Interval,
    /// As the command line names it, among those the run traded.
    symbol: String,
    symbols: Vec<String>,
    decimals: usize,
    /// In the symbol played, in order.
    pub(super) fills: Vec<FillRow>,
    pub(super) equity: Vec<(Ts, f64)>,
}

/// What was known after some of the bars.
pub(super) struct Seen<'a> {
    pub(super) bars: &'a [Bar],
    pub(super) fills: &'a [FillRow],
    pub(super) equity: &'a [(Ts, f64)],
}

impl Tape {
    /// Reads `what`, and of a run, its `nth` symbol, going round.
    pub(super) fn read(shared: &Shared, what: &What, nth: usize) -> Result<Tape, String> {
        let catalog = &shared.catalog;
        let (symbols, interval, run) = match what {
            What::Bars(symbol, interval) => (vec![symbol.clone()], *interval, None),
            What::Past(symbol) => return Err(format!("{symbol} isn't stored")),
            What::Run(id) => {
                let run = (shared.runs.iter().find(|run| run.id == *id))
                    .ok_or_else(|| format!("Run #{id} isn't in the catalog any more."))?;
                let words: Vec<String> = run.spec.split_whitespace().map(str::to_owned).collect();
                let spec = commands::parse_spec(&words)?;
                (spec.symbols, spec.interval, Some(run))
            }
        };
        let symbol = symbols[nth % symbols.len()].clone();
        let (venue, name) = commands::split_symbol(&symbol)?;
        let missing = || format!("No {} bars of {symbol} are stored.", interval.name());
        let (id, instrument) = (catalog.instrument(name, venue))
            .map_err(|err| err.to_string())?
            .ok_or_else(missing)?;
        let stored = catalog.open_series(id, interval).map_err(|_| missing())?;
        let bars = stored.bars();
        let closes = |bar: &Bar| bar.ts + interval.nanos();
        let range = match run {
            Some(run) => {
                bars.partition_point(|bar| closes(bar) < run.from)
                    ..bars.partition_point(|bar| closes(bar) <= run.to)
            }
            None => 0..bars.len(),
        };
        if range.is_empty() {
            return Err(missing());
        }
        let (mut fills, mut equity) = (Vec::new(), Vec::new());
        if let Some(run) = run {
            fills = catalog.run_fills(run.id).map_err(|err| err.to_string())?;
            fills.retain(|fill| fill.symbol.eq_ignore_ascii_case(&symbol));
            fills.sort_by_key(|fill| fill.ts);
            equity = catalog.run_equity(run.id).map_err(|err| err.to_string())?;
        }
        Ok(Tape {
            range,
            interval,
            decimals: decimals(instrument.tick),
            fills,
            equity,
            symbol,
            symbols,
            kept: Kept::Stored(stored),
        })
    }

    /// The market `symbol` by the time it is for `held`'s account, what that traded of it, at the
    /// prices since its splits, and what the account was worth.
    fn past(symbol: &str, (held, world): (&Held, &World), charted: past::Charted) -> Tape {
        let past::Charted { bars, splits, tick } = charted;
        let mut fills = Vec::new();
        for (_, entry) in held.entries.iter() {
            let product = entry.product.and_then(|id| world.products.get(&id));
            let postings = entry.postings.iter();
            let qty = postings.fold(Qty::ZERO, |sum, one| sum + one.qty);
            let (Some(price), false) = (entry.price, qty.is_zero()) else {
                continue;
            };
            if product.is_none_or(|product| product.symbol != symbol) {
                continue;
            }
            let since = splits.iter().filter(|(ts, _)| *ts > entry.ts);
            let split: f64 = since.map(|(_, made)| made).product();
            let side = if qty > Qty::ZERO {
                Side::Buy
            } else {
                Side::Sell
            };
            fills.push(FillRow {
                ts: entry.ts,
                symbol: symbol.to_owned(),
                side: side.name().to_owned(),
                price: Price::from_f64(price.to_f64() / split),
                qty: Qty::from_f64(qty.to_f64().abs() * split),
                fee: 0.0,
            });
        }
        let days = held.record().days;
        let equity = days.iter().map(|(ts, day)| (*ts, day.equity.to_f64()));
        Tape {
            range: 0..bars.len(),
            interval: past::step(held.now()),
            decimals: decimals(tick),
            fills,
            equity: equity.collect(),
            symbol: symbol.to_owned(),
            symbols: vec![symbol.to_owned()],
            kept: Kept::Past(bars),
        }
    }

    pub(super) fn bars(&self) -> &[Bar] {
        let all = match &self.kept {
            Kept::Stored(stored) => stored.bars(),
            Kept::Past(bars) => bars,
        };
        &all[self.range.clone()]
    }

    /// What was known when the last of the first `count` bars closed. The equity is stamped as its
    /// bar closes, but a fill as its bar opens, or on ticks within it: one of the next bar's open,
    /// at that same moment, isn't known yet.
    pub(super) fn seen(&self, count: usize) -> Seen<'_> {
        let bars = &self.bars()[..count];
        let now = bars.last().map_or(Ts::MIN, |bar| self.closed(bar));
        Seen {
            bars,
            fills: &self.fills[..self.fills.partition_point(|fill| fill.ts < now)],
            equity: &self.equity[..self.equity.partition_point(|point| point.0 <= now)],
        }
    }

    pub(super) fn closed(&self, bar: &Bar) -> Ts {
        bar.ts + self.interval.nanos()
    }

    /// The bar `fill` came in, the last to open by then, by its place among those played.
    pub(super) fn bar_of(&self, fill: &FillRow) -> usize {
        let opened = self.bars().partition_point(|bar| bar.ts <= fill.ts);
        opened.saturating_sub(1)
    }
}

/// How much `fills` left held, and its average price.
fn held(fills: &[FillRow]) -> (f64, f64) {
    let (mut qty, mut price) = (0.0_f64, 0.0);
    for fill in fills {
        let sign = if fill.side == "buy" { 1.0 } else { -1.0 };
        let (traded, at) = (fill.qty.to_f64() * sign, fill.price.to_f64());
        let after = qty + traded;
        price = match () {
            // Rounded away: what's left of a position that closed.
            _ if after.abs() < 1e-9 => 0.0,
            // More of it, or the first.
            _ if qty * traded >= 0.0 => (price * qty + at * traded) / after,
            // Turned around: the rest is new.
            _ if after * qty < 0.0 => at,
            _ => price,
        };
        qty = if after.abs() < 1e-9 { 0.0 } else { after };
    }
    (qty, price)
}

/// Wakes the app every [`BEAT`] while it plays. Dropping it stops that.
struct Beat {
    stop: Arc<AtomicBool>,
    /// Whether it has woken the app since the pane last looked.
    woke: Arc<AtomicBool>,
    /// When the pane last looked, and the part of a bar due then.
    looked: Instant,
    owed: f64,
}

impl Beat {
    fn start(shared: &Shared) -> Beat {
        let (stop, woke) = (
            Arc::new(AtomicBool::new(false)),
            Arc::new(AtomicBool::new(false)),
        );
        let (stopped, waking, tx) = (Arc::clone(&stop), Arc::clone(&woke), shared.tx.clone());
        thread::spawn(move || {
            while !stopped.load(Ordering::Relaxed) {
                thread::sleep(BEAT);
                if !waking.swap(true, Ordering::AcqRel) && tx.send(Event::Wake).is_err() {
                    return;
                }
            }
        });
        Beat {
            stop,
            woke,
            looked: Instant::now(),
            owed: 0.0,
        }
    }

    /// How many bars are due by `now`, at `speed` a second.
    fn due(&mut self, now: Instant, speed: u32) -> usize {
        self.woke.store(false, Ordering::Release);
        let passed = now.duration_since(self.looked).min(LATE);
        self.looked = now;
        self.owed += passed.as_secs_f64() * f64::from(speed);
        let due = self.owed.floor();
        self.owed -= due;
        due as usize
    }
}

impl Drop for Beat {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

pub struct Replay {
    what: Option<What>,
    /// Which of the run's symbols.
    nth: usize,
    tape: Option<Result<Tape, String>>,
    /// How many bars have come, at least 1.
    at: usize,
    /// Where it was last paused, for a session to go on from there.
    rested: usize,
    speed: usize,
    beat: Option<Beat>,
    pictures: Pictures,
    /// Of the past: what its threads say, the time and how many of its account's orders were over
    /// when the bars on screen were asked for, and how many bars are due.
    pub(super) said: Arc<Mutex<Said>>,
    pub(super) asked: Option<(Ts, usize)>,
    due: usize,
}

/// Whether what began at `since` takes long enough to say so.
fn is_slow(since: Instant) -> bool {
    since.elapsed() > Duration::from_secs(1)
}

/// The account that trades the past, if there's one, and what its markets are at.
fn trader(shared: &Shared) -> Option<(&Held, &World)> {
    let then = shared.accounts.then.as_ref()?;
    Some((then.held.first()?, &then.world))
}

impl Replay {
    /// What `saved` says, paused where it was.
    pub fn open(saved: &Value) -> Replay {
        let bars = || {
            let interval = Interval::parse(saved["interval"].as_str()?)?;
            Some(What::Bars(saved["symbol"].as_str()?.to_owned(), interval))
        };
        let at = (saved["at"].as_u64()).map_or(1, |at| at.max(1) as usize);
        let past = || {
            let symbol = saved["symbol"].as_str().filter(|_| saved["past"] == true)?;
            Some(What::Past(symbol.to_owned()))
        };
        let run = || saved["run"].as_i64().map(What::Run);
        Replay {
            what: past().or_else(run).or_else(bars),
            nth: saved["nth"].as_u64().unwrap_or(0) as usize,
            tape: None,
            at,
            rested: at,
            speed: SPEED,
            beat: None,
            pictures: Pictures::default(),
            said: Arc::default(),
            asked: None,
            due: 0,
        }
    }

    /// Replays the market `symbol` in place of the one it does, for the account in the past.
    pub fn set_market(&mut self, symbol: &str) {
        self.pause();
        (self.what, self.asked) = (Some(What::Past(prices::known_as(symbol))), None);
    }

    fn said(&self) -> MutexGuard<'_, Said> {
        self.said.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keeps up with the account that trades the past: asks for the bars by the time it is there,
    /// and has them on the tape once they come. It pauses when the account did something. Returns
    /// whether anything changed.
    fn follow(&mut self, symbol: &str, shared: &Shared) -> bool {
        let Some((held, world)) = trader(shared) else {
            self.pause();
            return self.tape.take().is_some();
        };
        let over = held
            .orders
            .iter()
            .filter(|one| one.status != Status::Working);
        let (clock, over) = (held.now(), over.count());
        let mut changed = false;
        if self.asked != Some((clock, over)) {
            if self.asked.is_some_and(|(_, had)| had != over) {
                self.pause();
            }
            self.asked = Some((clock, over));
            let (said, tx) = (Arc::clone(&self.said), shared.tx.clone());
            let symbol = symbol.to_owned();
            thread::spawn(move || {
                let bars = past::chart(&symbol, clock, KEPT);
                let mut said = said.lock().unwrap_or_else(PoisonError::into_inner);
                said.bars = Some((symbol, clock, bars));
                drop(said);
                let _ = tx.send(Event::Wake);
            });
        }
        let came = self.said().bars.take();
        // One that took longer than the next is late.
        let wanted = came.filter(|(of, at, _)| of == symbol && *at == clock);
        if let Some((.., bars)) = wanted {
            let tape = bars.map(|bars| Tape::past(symbol, (held, world), bars));
            let tape = tape.and_then(|tape| match tape.range.is_empty() {
                true => Err(format!("{symbol} has no price by {}.", fmt_date(clock))),
                false => Ok(tape),
            });
            self.at = tape.as_ref().map_or(1, |tape| tape.range.len());
            self.tape = Some(tape);
            changed = true;
        }
        if self.said().why.is_some() && self.beat.is_some() {
            self.pause();
            changed = true;
        }
        if let Some(beat) = &mut self.beat {
            // Those that a slow computer is behind by are left out, not played in one jump.
            let speed = SPEEDS[self.speed];
            self.due = (self.due + beat.due(Instant::now(), speed)).min(speed.div_ceil(2) as usize);
        }
        let busy = self.said().busy;
        changed |= busy.is_some_and(is_slow);
        if self.due > 0 && busy.is_none() {
            let bars = std::mem::take(&mut self.due);
            self.go_on(symbol, bars, shared);
        }
        changed
    }

    /// Moves the account in the past on by so many `bars` of the market `symbol`, unless it is
    /// already.
    fn go_on(&self, symbol: &str, bars: usize, shared: &Shared) {
        let mut said = self.said();
        if said.busy.is_some() {
            return;
        }
        (said.busy, said.why) = (Some(Instant::now()), None);
        let (told, tx, symbol) = (Arc::clone(&self.said), shared.tx.clone(), symbol.to_owned());
        let (dir, changed) = (shared.accounts.dir.clone(), shared.accounts.changed.clone());
        thread::spawn(move || {
            let went = past::play(&dir, &symbol, bars);
            changed.tell();
            let mut said = told.lock().unwrap_or_else(PoisonError::into_inner);
            (said.busy, said.why) = (None, went.err());
            drop(said);
            let _ = tx.send(Event::Wake);
        });
    }

    /// The keys of a replay of the past: it only goes on.
    fn on_past_key(&mut self, key: KeyEvent, symbol: &str, shared: &Shared) -> Cmd {
        let Some((held, _)) = trader(shared) else {
            return match key.code {
                KeyCode::Enter => Cmd::OpenAccount,
                _ => Cmd::None,
            };
        };
        let bars = match key.code {
            KeyCode::Enter => {
                let title = "Which market of the past? AAPL, EURUSD, ^GSPC, BTC-USD";
                return Cmd::AskLine(title.into(), symbol.to_owned());
            }
            KeyCode::Char('+' | '=') => {
                self.speed = (self.speed + 1).min(SPEEDS.len() - 1);
                return Cmd::None;
            }
            KeyCode::Char('-') => {
                self.speed = self.speed.saturating_sub(1);
                return Cmd::None;
            }
            KeyCode::Char(' ') if self.beat.is_some() => {
                self.pause();
                return Cmd::None;
            }
            KeyCode::Char(' ') => 0,
            KeyCode::Right => 1,
            KeyCode::PageDown => 20,
            _ => return Cmd::None,
        };
        if shared.from_socket {
            // An agent's go through its command, which needs the account's yes.
            let words = ["account", "play", &held.dealer.account.number];
            return Cmd::Trade(String::new(), vec![words.map(str::to_owned).to_vec()]);
        }
        match bars {
            0 => {
                self.said().why = None;
                self.beat = Some(Beat::start(shared));
            }
            bars => {
                self.pause();
                self.go_on(symbol, bars, shared);
            }
        }
        Cmd::None
    }

    /// Reads its bars, once.
    fn load(&mut self, shared: &Shared) {
        let Some(what) = self.what.as_ref().filter(|_| self.tape.is_none()) else {
            return;
        };
        if let What::Past(_) = what {
            return;
        }
        let tape = Tape::read(shared, what, self.nth);
        if let Ok(tape) = &tape {
            self.go(self.at, tape.range.len());
        }
        self.tape = Some(tape);
    }

    /// Goes to after the first `at` bars of `len`.
    fn go(&mut self, at: usize, len: usize) {
        self.at = at.clamp(1, len);
        if self.beat.is_none() {
            self.rested = self.at;
        }
    }

    fn pause(&mut self) {
        (self.beat, self.due) = (None, 0);
        self.rested = self.at;
    }
}

impl View for Replay {
    fn key(&self) -> &'static str {
        "replay"
    }

    fn title(&self, shared: &Shared) -> String {
        match &self.what {
            Some(What::Past(symbol)) => {
                let account =
                    trader(shared).map_or(String::new(), |(held, _)| format!(", {}", held.name()));
                format!("{symbol} in the past{account}")
            }
            None => "Replay".into(),
            Some(What::Run(id)) => format!("run #{id} replay"),
            Some(What::Bars(symbol, interval)) => format!("{symbol} {} replay", interval.name()),
        }
    }

    fn actions(&self) -> &'static [Action] {
        use KeyCode::{Char, Enter, Left, Right};
        match self.what {
            None => &[("↵ Replay", Enter)],
            Some(What::Past(_)) => &[
                ("␣ Play, pause", Char(' ')),
                ("→ On", Right),
                ("b Order", Char('b')),
                ("+ Faster", Char('+')),
                ("- Slower", Char('-')),
                ("↵ Another market", Enter),
            ],
            Some(What::Run(_)) => &[
                ("␣ Play, pause", Char(' ')),
                ("← Back", Left),
                ("→ On", Right),
                ("f Next fill", Char('f')),
                ("+ Faster", Char('+')),
                ("- Slower", Char('-')),
                ("↵ Another", Enter),
            ],
            Some(What::Bars(..)) => &[
                ("␣ Play, pause", Char(' ')),
                ("← Back", Left),
                ("→ On", Right),
                ("+ Faster", Char('+')),
                ("- Slower", Char('-')),
                ("↵ Another", Enter),
            ],
        }
    }

    fn opened(&self) -> Cmd {
        match self.what {
            None => Cmd::AskReplay,
            Some(_) => Cmd::None,
        }
    }

    /// Space plays and pauses, ←/→ step a bar and PgUp/PgDn twenty, Home and End go to the first
    /// and the last, `f` to the next fill, `+`/`-` change its speed, and `s` its symbol.
    fn on_key(&mut self, key: KeyEvent, shared: &mut Shared) -> Cmd {
        if let Some(What::Past(symbol)) = self.what.clone() {
            return self.on_past_key(key, &symbol, shared);
        }
        if key.code == KeyCode::Enter {
            return Cmd::AskReplay;
        }
        self.load(shared);
        let Some(Ok(tape)) = &self.tape else {
            return Cmd::None;
        };
        let len = tape.range.len();
        let to = match key.code {
            KeyCode::Char(' ') if self.beat.is_some() => {
                self.pause();
                return Cmd::None;
            }
            KeyCode::Char(' ') => {
                // From the start again once it has ended.
                if self.at == len {
                    self.at = 1;
                }
                self.beat = Some(Beat::start(shared));
                return Cmd::None;
            }
            KeyCode::Char('+' | '=') => {
                self.speed = (self.speed + 1).min(SPEEDS.len() - 1);
                return Cmd::None;
            }
            KeyCode::Char('-') => {
                self.speed = self.speed.saturating_sub(1);
                return Cmd::None;
            }
            KeyCode::Char('s') if tape.symbols.len() > 1 => {
                (self.nth, self.tape) = ((self.nth + 1) % tape.symbols.len(), None);
                return Cmd::None;
            }
            KeyCode::Left => self.at.saturating_sub(1),
            KeyCode::Right => self.at + 1,
            KeyCode::PageUp => self.at.saturating_sub(20),
            KeyCode::PageDown => self.at + 20,
            KeyCode::Home => 1,
            KeyCode::End => len,
            KeyCode::Char('f') => {
                let seen = tape.seen(self.at).fills.len();
                let next = tape.fills.get(seen).map(|fill| tape.bar_of(fill) + 1);
                next.unwrap_or(len)
            }
            _ => return Cmd::None,
        };
        // A step is to look: it pauses.
        self.pause();
        self.go(to, len);
        Cmd::None
    }

    fn tend(&mut self, shared: &mut Shared) -> bool {
        if let Some(What::Past(symbol)) = self.what.clone() {
            return self.follow(&symbol, shared);
        }
        self.load(shared);
        let Some(Ok(tape)) = &self.tape else {
            return false;
        };
        let len = tape.range.len();
        let Some(beat) = &mut self.beat else {
            return false;
        };
        let due = beat.due(Instant::now(), SPEEDS[self.speed]);
        self.go(self.at + due, len);
        if self.at == len {
            self.pause();
            return true;
        }
        due > 0
    }

    fn saved(&self, _: &Shared) -> Value {
        let (run, symbol, interval) = match &self.what {
            Some(What::Run(id)) => (Some(id), None, None),
            Some(What::Bars(symbol, interval)) => (None, Some(symbol), Some(interval.name())),
            Some(What::Past(symbol)) => (None, Some(symbol), None),
            None => (None, None, None),
        };
        json!({
            "past": matches!(self.what, Some(What::Past(_))),
            "run": run,
            "symbol": symbol,
            "interval": interval,
            "nth": self.nth,
            // Not where it is while it plays: the session would be written every second.
            "at": self.rested,
        })
    }

    fn shows(&self, saved: &Value) -> bool {
        // There's one account in the past, whichever market shows it.
        let past = saved["past"] == true && matches!(self.what, Some(What::Past(_)));
        past || Replay::open(saved).what == self.what
    }

    /// The moment, then the bars up to it with their fills, and under them the equity.
    fn draw(&mut self, frame: &mut Frame, area: Rect, _: bool, shared: &mut Shared) {
        self.load(shared);
        let tape = match &self.tape {
            Some(Ok(tape)) => tape,
            Some(Err(err)) => return hint(frame, area, &format!("{err} Enter picks another.")),
            None if matches!(self.what, Some(What::Past(_))) => {
                let text = match trader(shared) {
                    Some(_) => "Asking for its prices then…",
                    None => {
                        "No account is in the past. Enter opens one: give it a day to start on, and \
                         trade from there, a bar at a time, not knowing what came after."
                    }
                };
                return hint(frame, area, text);
            }
            None => {
                let text = "Enter asks for a run or a stored series, and plays its bars one after \
                            another, with nothing from later on.";
                return hint(frame, area, text);
            }
        };
        let gray = Style::new().fg(MUTED);
        let bold = Style::new().add_modifier(Modifier::BOLD);
        let (seen, len) = (tape.seen(self.at), tape.range.len());
        let Some(last) = seen.bars.last() else {
            return;
        };
        let price = |value: f64| format_price(value, tape.decimals);
        let when = |bar: &Bar| match tape.interval < Interval::D1 {
            true => fmt_ts(bar.ts),
            false => fmt_date(bar.ts),
        };

        let playing = match &self.beat {
            Some(_) => Span::styled("▶ ", Style::new().fg(theme::accent())),
            None => Span::styled("‖ ", gray),
        };
        let past = match self.what {
            Some(What::Past(_)) => trader(shared),
            _ => None,
        };
        // How far through it is: of the past, from the day its account opened until now.
        let (part, count) = match past {
            Some((held, _)) => {
                let (from, at) = (held.dealer.account.opened, held.now());
                let days = |ts: Ts| ts.div_euclid(DAY);
                let count = format!(
                    "day {} of {}, {} until now",
                    days(at) - days(from) + 1,
                    held.name(),
                    days(now()) - days(at)
                );
                ((at - from) as f64 / (now() - from) as f64, count)
            }
            None => {
                let count = format!("bar {} of {len}", self.at);
                (self.at as f64 / len as f64, count)
            }
        };
        let mut top = vec![
            Line::from(vec![playing, Span::styled(when(last), bold)]),
            Line::styled(count, gray),
            Line::styled(format!("{} a second", SPEEDS[self.speed]), gray),
        ];
        let said = self.said();
        if let Some(why) = &said.why {
            top.push(Line::styled(why.clone(), Style::new().fg(theme::NOTE)));
        } else if said.busy.is_some_and(is_slow) {
            top.push(Line::styled("asking what happened next…", gray));
        }
        drop(said);
        let close = last.close.to_f64();
        if tape.symbols.len() > 1 {
            let others = tape.symbols.len();
            let text = format!("{}, one of {others}: s for the next", tape.symbol);
            top.push(Line::raw(text));
        }
        if let (Some(&(_, start)), Some(&(_, now))) = (tape.equity.first(), seen.equity.last()) {
            let gain = (now / start - 1.0) * 100.0;
            top.push(Line::from(vec![
                Span::styled("Equity ", gray),
                Span::styled(format_price(now, 0), bold),
                Span::styled(
                    format!(" {gain:+.2}%"),
                    Style::new().fg(ui::direction_color(gain)),
                ),
            ]));
            let (qty, entry) = held(seen.fills);
            top.push(match qty {
                0.0 => Line::styled("Holds nothing", gray),
                qty => {
                    let gain = (close - entry) * qty;
                    let side = if qty > 0.0 { "Long" } else { "Short" };
                    Line::from(vec![
                        Span::styled(format!("{side} "), gray),
                        Span::styled(short(qty.abs()), bold),
                        Span::styled(format!(" at {} ", price(entry)), gray),
                        Span::styled(
                            format_price(gain, 0),
                            Style::new().fg(ui::direction_color(gain)),
                        ),
                    ])
                }
            });
        }
        let mut top = ui::pack(top, area.width);
        top.truncate(usize::from(area.height / 3).max(1));

        if area.height < 5 {
            return frame.render_widget(Paragraph::new(top), area);
        }
        let below = match tape.equity.is_empty() || area.height < 24 {
            true => 0,
            false => area.height / 4,
        };
        let [head, plot, times, through, equity] = Layout::vertical([
            Constraint::Length(top.len() as u16),
            Constraint::Min(0),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(below),
        ])
        .areas(area);
        frame.render_widget(Paragraph::new(top), head);

        // As many of the last bars as there's room for, from the left until it's full.
        let (low, high) = chart::range(seen.bars);
        let wide = (price(high).len().max(price(low).len()) + 1) as u16;
        let picture = Rect {
            width: plot.width.saturating_sub(wide),
            ..plot
        };
        if picture.width == 0 || plot.height == 0 {
            return;
        }
        let room = (usize::from(picture.width) / COLUMNS).max(FEWEST);
        let start = seen.bars.len().saturating_sub(room);
        let shown = &seen.bars[start..];
        let marks: Vec<Mark> = (seen.fills.iter())
            .map(|fill| (tape.bar_of(fill), fill))
            .filter(|(bar, _)| *bar >= start)
            .map(|(bar, fill)| Mark {
                x: (bar - start) as f64,
                y: fill.price.to_f64(),
                buy: fill.side == "buy",
            })
            .collect();
        let levels = past.map_or(Vec::new(), |(held, world)| {
            held.on_chart(&tape.symbol, world).levels
        });
        let axis = Axis::new(chart::reach(chart::range(shown), &levels), false);
        let candles = Plot {
            bars: shown,
            shape: Shape::Candles,
            lines: &[],
            panel: None,
            profile: None,
            cursor: None,
            axis,
            marks: &marks,
            levels: &levels,
            segments: &[],
            room,
        };
        let of = (last.ts, seen.fills.len(), &levels);
        let key = format!("replay {:?} {} {} {of:?}", self.what, self.nth, self.at);
        let render = |width, height| chart::render(&candles, width, height);
        let pixels = (self.pictures).picture(frame, picture, (0, key.clone()), render);
        let color = if last.close >= last.open { RISE } else { FALL };
        let tall = chart::prices_height(pixels.1);
        draw_prices(frame, (picture, wide), (axis, tall), (close, color), &price);
        for &level in &levels {
            draw_price(frame, (picture, wide), (axis, tall), level, &price);
        }
        let columns = usize::from(picture.width);
        draw_times(frame, (times.x, times.y, picture.width), 0..0, |column| {
            shown.get(column * room / columns).map(when)
        });

        // How far through it is.
        let wide = usize::from(through.width);
        let done = ((part * wide as f64).ceil() as usize).min(wide);
        let bar = Line::from(vec![
            Span::styled("━".repeat(done), Style::new().fg(theme::accent())),
            Span::styled("─".repeat(wide - done), gray),
        ]);
        frame.render_widget(Paragraph::new(bar), through);

        if below > 0 {
            // Dated as the bars are, by when they opened: each bar's close would be the next day.
            let points: Vec<(f64, f64)> = (seen.equity.iter())
                .map(|&(ts, value)| ((ts - tape.interval.nanos()) as f64, value))
                .collect();
            let ends = points.first().zip(points.last());
            let gained = ends.map_or(0.0, |(first, now)| now.1 - first.1);
            let lines = Lines {
                title: Some(Line::raw("Equity")),
                series: vec![Series {
                    points,
                    color: ui::direction_color(gained),
                    fill: Fill::Under,
                }],
                marks: Vec::new(),
                label: &|value| format_price(value, 0),
                along: None,
                slot: 1,
                key,
            };
            self.pictures.lines(frame, equity, lines);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quantika_core::{Price, Qty};

    fn fill(side: &str, qty: f64, price: f64) -> FillRow {
        FillRow {
            ts: 0,
            symbol: "SPY".into(),
            side: side.into(),
            price: Price::from_f64(price),
            qty: Qty::from_f64(qty),
            fee: 0.0,
        }
    }

    #[test]
    fn what_is_held_follows_the_fills() {
        assert_eq!(held(&[]), (0.0, 0.0));
        let fills = [
            fill("buy", 10.0, 100.0),
            fill("buy", 30.0, 120.0),  // 40 at 115.
            fill("sell", 15.0, 200.0), // Some sold: the rest cost the same.
            fill("sell", 25.0, 90.0),
            fill("sell", 5.0, 80.0), // Short.
            fill("buy", 8.0, 70.0),  // And through nothing to long.
        ];
        let after: Vec<(f64, f64)> = (1..=fills.len()).map(|n| held(&fills[..n])).collect();
        let expected = [
            (10.0, 100.0),
            (40.0, 115.0),
            (25.0, 115.0),
            (0.0, 0.0),
            (-5.0, 80.0),
            (3.0, 70.0),
        ];
        assert_eq!(after, expected);
    }

    #[test]
    fn bars_come_at_its_speed_however_often_it_is_looked_at() {
        let from = Instant::now();
        let after = |millis: u64| from + Duration::from_millis(millis);
        let beat = || Beat {
            stop: Arc::default(),
            woke: Arc::default(),
            looked: from,
            owed: 0.0,
        };
        for every in [20, 50, 170, 333] {
            let mut beat = beat();
            let looks = (1..).map(|n| n * every).take_while(|at| *at <= 4_000);
            let last = 4_000 / every * every;
            let come: usize = looks.map(|at| beat.due(after(at), 25)).sum();
            let expected = 25 * last as usize / 1000;
            assert!(come.abs_diff(expected) <= 1, "every {every} ms: {come}");
        }
        // Not looked at for a minute, it goes on from about where it was.
        assert_eq!(beat().due(after(60_000), 10), 5);
    }
}
