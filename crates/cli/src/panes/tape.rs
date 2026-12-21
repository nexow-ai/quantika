//! The tape: one symbol's live quote and trades, as they happen.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent};
use quantika_core::{Side, Ts};
use quantika_data::yahoo::format_price;
use quantika_run::project::{self, Running};
use quantika_run::tape::clock;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Cell, Paragraph, Wrap};
use serde_json::{Value, json};

use super::{Action, Cmd, Shared, View, hint, muted, right};
use crate::app::Event;
use crate::theme::{FALL, MUTED, NOTE, RISE};
use crate::ui;

/// The trades it keeps, the newest: more than fit a tall pane.
const KEPT: usize = 500;
/// What the share of buys is over.
const WINDOW: Duration = Duration::from_secs(60);
/// The columns the bar of buys and sells takes.
const BAR: u16 = 20;

#[derive(Clone)]
struct Trade {
    ts: Ts,
    price: f64,
    qty: f64,
    side: Option<Side>,
}

/// How many trades came at once, and how much they bought and sold.
#[derive(Clone)]
struct Flow {
    at: Instant,
    count: u64,
    bought: f64,
    sold: f64,
}

/// What the feed has said, which its thread writes and the pane draws.
#[derive(Clone, Default)]
struct Heard {
    /// The bid, its size, the ask and its size.
    quote: Option<[f64; 4]>,
    /// The newest first.
    trades: VecDeque<Trade>,
    /// Those of the last minute.
    flows: VecDeque<Flow>,
    /// The most decimals a price and a size have had, for all to line up.
    decimals: (usize, usize),
    /// What it ran into, until something comes again.
    trouble: Option<String>,
    /// It ended, and why.
    ended: Option<String>,
    /// Whether it has said anything, if only that nothing trades.
    connected: bool,
}

impl Heard {
    /// Takes a line `quantika-cli tape --json` printed.
    fn take(&mut self, line: &str, at: Instant) {
        let Ok(said) = serde_json::from_str::<Value>(line) else {
            return;
        };
        self.connected = true;
        let read = |value: &Value, decimals: &mut usize| -> Option<f64> {
            let text = value.as_str()?;
            let after = text.split_once('.').map_or(0, |(_, after)| after.len());
            *decimals = after.max(*decimals);
            text.parse().ok()
        };
        let (prices, sizes) = (&mut self.decimals.0, &mut self.decimals.1);
        let quote = &said["quote"];
        let mut whole = || {
            Some([
                read(&quote["bid"], prices)?,
                read(&quote["bid_qty"], sizes)?,
                read(&quote["ask"], prices)?,
                read(&quote["ask_qty"], sizes)?,
            ])
        };
        let quote = whole();
        for trade in said["trades"].as_array().into_iter().flatten() {
            let (Some(ts), Some(price), Some(qty)) = (
                trade["ts"].as_i64(),
                read(&trade["price"], &mut self.decimals.0),
                read(&trade["qty"], &mut self.decimals.1),
            ) else {
                continue;
            };
            let side = match trade["side"].as_str() {
                Some("buy") => Some(Side::Buy),
                Some("sell") => Some(Side::Sell),
                _ => None,
            };
            self.trades.push_front(Trade {
                ts,
                price,
                qty,
                side,
            });
        }
        self.trades.truncate(KEPT);
        if let Some(count) = said["count"].as_u64() {
            self.flows.push_back(Flow {
                at,
                count,
                bought: said["bought"].as_f64().unwrap_or(0.0),
                sold: said["sold"].as_f64().unwrap_or(0.0),
            });
        }
        self.forget(at);
        if quote.is_some() || said["count"].is_u64() {
            self.trouble = None;
        }
        self.quote = quote.or(self.quote);
    }

    /// Lets go of what's over a minute old by `now`.
    fn forget(&mut self, now: Instant) {
        while (self.flows.front()).is_some_and(|flow| now.duration_since(flow.at) > WINDOW) {
            self.flows.pop_front();
        }
    }
}

/// A `quantika-cli tape` that runs. Dropping it ends it.
struct Feed {
    heard: Arc<Mutex<Heard>>,
    /// Whether it has said something since the pane was last drawn.
    news: Arc<AtomicBool>,
    running: Running,
}

impl Drop for Feed {
    fn drop(&mut self) {
        self.running.cancel();
    }
}

impl Feed {
    fn start(symbol: &str, shared: &Shared) -> Result<Feed, String> {
        let words = ["tape", symbol, "--json"];
        let asked = project::start(&shared.quantika, &shared.root, &words)?;
        let feed = Feed {
            heard: Arc::default(),
            news: Arc::default(),
            running: asked.running(),
        };
        let (heard, news) = (Arc::clone(&feed.heard), Arc::clone(&feed.news));
        let tx = shared.tx.clone();
        thread::spawn(move || {
            let tell = |change: &dyn Fn(&mut Heard)| {
                change(&mut heard.lock().unwrap_or_else(PoisonError::into_inner));
                // Once, until the pane has looked: a flood never fills the app's queue.
                if !news.swap(true, Ordering::AcqRel) {
                    let _ = tx.send(Event::Wake);
                }
            };
            let ended = asked.follow(|line, trouble| {
                tell(&|heard| match trouble {
                    true => heard.trouble = Some(line.to_owned()),
                    false => heard.take(line, Instant::now()),
                });
            });
            let why = ended.err().unwrap_or_else(|| "The feed ended".into());
            tell(&|heard| heard.ended = Some(why.clone()));
        });
        Ok(feed)
    }

    fn heard(&self) -> Heard {
        let mut heard = self.heard.lock().unwrap_or_else(PoisonError::into_inner);
        heard.forget(Instant::now());
        heard.clone()
    }
}

#[derive(Default)]
pub struct Tape {
    /// As the command line names it. Empty before one is picked.
    symbol: String,
    feed: Option<Feed>,
    /// Why there's no feed, if it couldn't start.
    failed: Option<String>,
    /// What it showed when it was paused, to read it.
    paused: Option<Heard>,
}

impl Tape {
    pub fn open(saved: &Value) -> Tape {
        Tape {
            symbol: saved["symbol"].as_str().unwrap_or_default().to_owned(),
            ..Tape::default()
        }
    }

    /// Follows another symbol, from the next time it's tended.
    pub fn set_symbol(&mut self, symbol: String) {
        *self = Tape {
            symbol,
            ..Tape::default()
        };
    }
}

impl View for Tape {
    fn key(&self) -> &'static str {
        "tape"
    }

    fn title(&self, _: &Shared) -> String {
        let paused = if self.paused.is_some() { " paused" } else { "" };
        match self.symbol.as_str() {
            "" => "Tape".into(),
            symbol => format!("{symbol} tape{paused}"),
        }
    }

    fn actions(&self) -> &'static [Action] {
        use KeyCode::{Char, Enter};
        match (self.symbol.is_empty(), &self.paused) {
            (true, _) => &[("↵ Symbol", Enter)],
            (false, None) => &[
                ("↵ Symbol", Enter),
                ("p Pause", Char('p')),
                ("c Chart", Char('c')),
                ("r Reconnect", Char('r')),
            ],
            (false, Some(_)) => &[
                ("↵ Symbol", Enter),
                ("p Go on", Char('p')),
                ("c Chart", Char('c')),
                ("r Reconnect", Char('r')),
            ],
        }
    }

    fn opened(&self) -> Cmd {
        match self.symbol.is_empty() {
            true => Cmd::AskTape,
            false => Cmd::None,
        }
    }

    fn on_key(&mut self, key: KeyEvent, shared: &mut Shared) -> Cmd {
        match key.code {
            KeyCode::Enter => return Cmd::AskTape,
            _ if self.symbol.is_empty() => {}
            KeyCode::Char('c') => return Cmd::Chart(self.symbol.clone(), None, true),
            KeyCode::Char('p') => {
                self.paused = match self.paused.take() {
                    Some(_) => None,
                    None => Some(self.feed.as_ref().map(Feed::heard).unwrap_or_default()),
                };
            }
            KeyCode::Char('r') => {
                self.set_symbol(self.symbol.clone());
                self.tend(shared);
            }
            _ => {}
        }
        Cmd::None
    }

    fn tend(&mut self, shared: &mut Shared) -> bool {
        if let Some(feed) = &self.feed {
            return feed.news.swap(false, Ordering::AcqRel);
        }
        if self.symbol.is_empty() || self.failed.is_some() {
            return false;
        }
        match Feed::start(&self.symbol, shared) {
            Ok(feed) => self.feed = Some(feed),
            Err(err) => self.failed = Some(err),
        }
        true
    }

    fn saved(&self, _: &Shared) -> Value {
        json!({"symbol": self.symbol})
    }

    fn shows(&self, saved: &Value) -> bool {
        saved["symbol"] == self.symbol.as_str()
    }

    /// The quote and the last minute's share of buys, then the trades, the newest first.
    fn draw(&mut self, frame: &mut Frame, area: Rect, _: bool, _: &mut Shared) {
        if self.symbol.is_empty() {
            let text = "Enter asks for a symbol: binance:BTCUSDT, hyperliquid:BTC, or alpaca:SPY \
                        with its keys.";
            return hint(frame, area, text);
        }
        let heard = match (&self.paused, &self.feed) {
            (Some(paused), _) => paused.clone(),
            (None, Some(feed)) => feed.heard(),
            (None, None) => Heard::default(),
        };
        let trouble = (self.failed.as_ref()).or(heard.ended.as_ref());
        let gray = Style::new().fg(MUTED);
        let (prices, sizes) = heard.decimals;
        let mut top = Vec::new();
        if let Some([bid, bid_qty, ask, ask_qty]) = heard.quote {
            let side = |name: &'static str, price: f64, qty: f64, color: Color| {
                Line::from(vec![
                    Span::styled(name, gray),
                    Span::styled(
                        format_price(price, prices),
                        Style::new().fg(color).add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(format!(" × {}", format_price(qty, sizes)), gray),
                ])
            };
            let (spread, middle) = (ask - bid, (ask + bid) / 2.0);
            let share = spread / middle * 10_000.0;
            top.extend([
                side("bid ", bid, bid_qty, RISE),
                side("ask ", ask, ask_qty, FALL),
                Line::styled(
                    format!("spread {} ({share:.2} bp)", format_price(spread, prices)),
                    gray,
                ),
            ]);
        }
        let count: u64 = heard.flows.iter().map(|flow| flow.count).sum();
        if count > 0 {
            let bought: f64 = heard.flows.iter().map(|flow| flow.bought).sum();
            let sold: f64 = heard.flows.iter().map(|flow| flow.sold).sum();
            top.push(shares(count, bought, sold));
        }
        let mut lines = ui::pack(top, area.width);
        // Red once it's over, yellow while it tries again.
        let said = match (trouble, &heard.trouble) {
            (Some(why), _) => Some((format!("{why}. r tries again."), FALL)),
            (None, Some(why)) => Some((why.clone(), NOTE)),
            (None, None) if !heard.connected => {
                Some((format!("Connecting to {}…", self.symbol), MUTED))
            }
            _ => None,
        };
        let said_rows = said.as_ref().map_or(0, |(text, _)| {
            (text.chars().count() as u16).div_ceil(area.width.max(1))
        });
        if lines.is_empty() && said.is_none() {
            lines.push(Line::styled("No quote yet", gray));
        }
        let [head, says, body] = Layout::vertical([
            Constraint::Length(lines.len() as u16),
            Constraint::Length(said_rows),
            Constraint::Min(0),
        ])
        .areas(area);
        frame.render_widget(Paragraph::new(lines), head);
        if let Some((text, color)) = said {
            let text = Paragraph::new(text).style(Style::new().fg(color));
            frame.render_widget(text.wrap(Wrap { trim: true }), says);
        }
        if heard.trades.is_empty() {
            if heard.connected && self.symbol.starts_with("oanda:") {
                hint(frame, body, "OANDA streams its prices, not trades.");
            } else if heard.connected {
                hint(frame, body, "No trades since it connected.");
            }
            return;
        }

        let shown = usize::from(body.height.saturating_sub(1));
        let mut widest = (5, 4);
        let rows: Vec<(Option<Side>, [String; 3])> = (heard.trades.iter().take(shown))
            .map(|trade| {
                let price = format_price(trade.price, prices);
                let qty = format_price(trade.qty, sizes);
                widest = (widest.0.max(price.len()), widest.1.max(qty.len()));
                (trade.side, [clock(trade.ts), price, qty])
            })
            .collect();
        let rows = rows
            .into_iter()
            .map(|(side, [time, price, qty])| {
                let (mark, color) = match side {
                    Some(Side::Buy) => ("▲", RISE),
                    Some(Side::Sell) => ("▼", FALL),
                    None => (" ", Color::Reset),
                };
                let colored = Style::new().fg(color);
                vec![
                    Cell::from(Span::styled(mark, colored)),
                    right(Line::styled(price, colored)),
                    right(qty),
                    muted(time),
                ]
            })
            .collect();
        let columns = vec![
            (Cell::from(""), Constraint::Length(1), 0),
            (right("price"), Constraint::Length(widest.0 as u16), 0),
            (right("size"), Constraint::Length(widest.1 as u16), 1),
            (Cell::from("time UTC"), Constraint::Length(12), 2),
        ];
        frame.render_widget(ui::table(body.width, columns, rows), body);
    }
}

/// The last minute's trades, and how much of what they traded was bought.
fn shares(count: u64, bought: f64, sold: f64) -> Line<'static> {
    let gray = Style::new().fg(MUTED);
    let mut line = vec![Span::styled(format!("last minute {count} trades  "), gray)];
    if bought + sold > 0.0 {
        let share = bought / (bought + sold);
        let filled = (share * f64::from(BAR)).round() as usize;
        line.extend([
            Span::styled(format!("▲ {:.0}% ", share * 100.0), Style::new().fg(RISE)),
            Span::styled("━".repeat(filled), Style::new().fg(RISE)),
            Span::styled("━".repeat(usize::from(BAR) - filled), Style::new().fg(FALL)),
            Span::styled(
                format!(" {:.0}% ▼", 100.0 - (share * 100.0).round()),
                Style::new().fg(FALL),
            ),
        ]);
    }
    Line::from(line)
}
