//! The tape: one symbol's live quote and trades, as they happen. The order book is its other kind.

use std::sync::Arc;

use crossterm::event::{KeyCode, KeyEvent};
use quantika_core::Side;
use quantika_data::yahoo::format_price;
use quantika_run::tape::clock;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Cell, Paragraph, Wrap};
use serde_json::{Value, json};

use super::feed::{Feed, Heard};
use super::{Action, Cmd, Shared, View, book, hint, muted, right};
use crate::theme::{FALL, MUTED, NOTE, RISE};
use crate::ui;

/// The columns the bar of buys and sells takes.
const BAR: u16 = 20;

#[derive(Default)]
pub struct Tape {
    /// Whether it's the Order Book pane, which shows the book beside the trades.
    book: bool,
    /// As the command line names it. Empty before one is picked.
    symbol: String,
    feed: Option<Arc<Feed>>,
    /// How many times the feed had said something when it was last looked at.
    drawn: u64,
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

    /// The Order Book pane.
    pub fn book(saved: &Value) -> Tape {
        Tape {
            book: true,
            ..Tape::open(saved)
        }
    }

    /// Follows another symbol, from the next time it's tended.
    pub fn set_symbol(&mut self, symbol: String) {
        *self = Tape {
            book: self.book,
            symbol,
            ..Tape::default()
        };
    }
}

impl View for Tape {
    fn key(&self) -> &'static str {
        if self.book { "book" } else { "tape" }
    }

    fn title(&self, _: &Shared) -> String {
        let paused = if self.paused.is_some() { " paused" } else { "" };
        match (self.symbol.as_str(), self.book) {
            ("", false) => "Tape".into(),
            ("", true) => "Order Book".into(),
            (symbol, false) => format!("{symbol} tape{paused}"),
            (symbol, true) => format!("{symbol} book{paused}"),
        }
    }

    fn actions(&self) -> &'static [Action] {
        use KeyCode::{Char, Enter};
        match (self.symbol.is_empty(), &self.paused) {
            (true, _) => &[("↵ Symbol", Enter)],
            (false, None) => &[
                ("↵ Symbol", Enter),
                ("p Pause", Char('p')),
                ("b Buy or sell", Char('b')),
                ("c Chart", Char('c')),
                ("r Reconnect", Char('r')),
            ],
            (false, Some(_)) => &[
                ("↵ Symbol", Enter),
                ("p Go on", Char('p')),
                ("b Buy or sell", Char('b')),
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
            KeyCode::Char('b') => return Cmd::Order,
            KeyCode::Char('p') => {
                self.paused = match self.paused.take() {
                    Some(_) => None,
                    None => Some(
                        self.feed
                            .as_ref()
                            .map(|feed| feed.heard())
                            .unwrap_or_default(),
                    ),
                };
            }
            KeyCode::Char('r') => {
                shared.feed_again(&self.symbol);
                self.set_symbol(self.symbol.clone());
                self.tend(shared);
            }
            _ => {}
        }
        Cmd::None
    }

    fn tend(&mut self, shared: &mut Shared) -> bool {
        if let Some(feed) = &self.feed {
            let said = feed.said();
            return std::mem::replace(&mut self.drawn, said) != said;
        }
        if self.symbol.is_empty() || self.failed.is_some() {
            return false;
        }
        match shared.feed(&self.symbol) {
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

    /// The quote and the last minute's share of buys, then the trades, the newest first. The
    /// book's are drawn by [`book`].
    fn draw(&mut self, frame: &mut Frame, area: Rect, _: bool, _: &mut Shared) {
        if self.symbol.is_empty() {
            let text = "Enter asks for a symbol: binance:BTCUSDT, hyperliquid:BTC, \
                        deribit:BTC-PERPETUAL, or alpaca:SPY with its keys.";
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
        if self.book {
            top = book::heading(&heard);
        } else if let Some([bid, bid_qty, ask, ask_qty]) = heard.quote {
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
        if count > 0 && !self.book {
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
            let none = if self.book {
                "No book yet"
            } else {
                "No quote yet"
            };
            lines.push(Line::styled(none, gray));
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
        if self.book {
            return book::draw(frame, body, &heard);
        }
        if heard.trades.is_empty() {
            if heard.connected && self.symbol.starts_with("oanda:") {
                hint(frame, body, "OANDA streams its prices, not trades.");
            } else if heard.connected {
                hint(frame, body, "No trades since it connected.");
            }
            return;
        }
        trades(frame, body, &heard);
    }
}

/// `heard`'s trades in `area`, the newest first, each with its side.
pub fn trades(frame: &mut Frame, area: Rect, heard: &Heard) {
    let (prices, sizes) = heard.decimals;
    let shown = usize::from(area.height.saturating_sub(1));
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
    frame.render_widget(ui::table(area.width, columns, rows), area);
}

/// The last minute's trades, and how much of what they traded was bought.
fn shares(count: u64, bought: f64, sold: f64) -> Line<'static> {
    let gray = Style::new().fg(MUTED);
    let mut line = vec![Span::styled(format!("last minute {count} trades  "), gray)];
    if bought + sold > 0.0 {
        line.extend(split(bought / (bought + sold)));
    }
    Line::from(line)
}

/// A bar of `share`, rising, and the rest, falling, with both in percent.
pub fn split(share: f64) -> [Span<'static>; 4] {
    let filled = (share * f64::from(BAR)).round() as usize;
    [
        Span::styled(format!("▲ {:.0}% ", share * 100.0), Style::new().fg(RISE)),
        Span::styled("━".repeat(filled), Style::new().fg(RISE)),
        Span::styled("━".repeat(usize::from(BAR) - filled), Style::new().fg(FALL)),
        Span::styled(
            format!(" {:.0}% ▼", 100.0 - (share * 100.0).round()),
            Style::new().fg(FALL),
        ),
    ]
}
