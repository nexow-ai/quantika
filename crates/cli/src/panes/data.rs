//! The catalog's series, and the venues data comes from and orders go to.

use crossterm::event::{KeyCode, KeyEvent, MouseEvent};
use quantika_core::time::fmt_date;
use quantika_data::SeriesInfo;
use quantika_data::oanda::Env;
use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::Style;
use ratatui::text::Span;
use ratatui::widgets::Cell;
use serde_json::{Value, json};

use super::{Action, Cmd, List, Shared, TIMEFRAMES, View, hint, muted, right};
use crate::commands;
use crate::theme::{self, RISE};

/// Where data comes from and orders go: name, venue as symbols are prefixed with it, what it
/// does, and whether it's here yet. The website reads these rows.
const VENUE_ROWS: [(&str, &str, &str, bool); 13] = [
    ("Yahoo Finance", "", "quotes, bars", true),
    ("Binance spot", "binance", "bars, live feed, orders", true),
    (
        "Binance USDⓈ-M",
        "binance-usdm",
        "bars, live feed, orders",
        true,
    ),
    (
        "Binance options",
        "binance-options",
        "bars, chains, greeks",
        true,
    ),
    (
        "Hyperliquid perps",
        "hyperliquid",
        "bars, live feed, orders",
        true,
    ),
    ("Deribit", "deribit", "bars, chains, volatility", true),
    ("DEX pools", "dex", "bars, trending", true),
    (
        "Alpaca US stocks",
        "alpaca",
        "bars, live feed, orders",
        true,
    ),
    (
        "Oanda practice",
        "oanda",
        "bars, live feed, orders, account",
        true,
    ),
    (
        "Oanda live",
        "oanda",
        "bars, live feed, orders, account",
        true,
    ),
    ("IBKR US stocks", "ibkr", "bars, live bars, orders", true),
    ("Yield curves", "curve", "bars, curves", true),
    ("Economies", "econ", "bars, figures", true),
];

/// The variable with each venue row's key, if it needs one.
const VENUE_KEYS: [&str; 13] = [
    "",
    "QUANTIKA_BINANCE_KEY",
    "QUANTIKA_BINANCE_KEY",
    "",
    "QUANTIKA_HYPERLIQUID_SECRET_FILE",
    "",
    "",
    "QUANTIKA_ALPACA_KEY",
    Env::Practice.token_var(),
    Env::Live.token_var(),
    "",
    "",
    "",
];

/// The OANDA environment of venue row `at`, if it's one.
fn row_env(at: usize) -> Option<Env> {
    let var = *VENUE_KEYS.get(at)?;
    Env::ALL.into_iter().find(|env| env.token_var() == var)
}

#[derive(Default)]
pub struct Data {
    /// Whether it shows the venues, not the series.
    venues: bool,
    series_list: List,
    venues_list: List,
}

impl Data {
    pub fn open(saved: &Value) -> Data {
        Data {
            venues: saved["venues"] == true,
            ..Data::default()
        }
    }

    fn list(&mut self, shared: &Shared) -> (&mut List, usize) {
        match self.venues {
            true => (&mut self.venues_list, VENUE_ROWS.len()),
            false => (&mut self.series_list, shared.series.len()),
        }
    }

    /// The action for `code`. `go` says whether a chart takes the focus.
    fn act(&mut self, code: KeyCode, go: bool, shared: &Shared) -> Cmd {
        if code == KeyCode::Char('v') {
            self.venues = !self.venues;
            return Cmd::None;
        }
        if self.venues {
            let env = self
                .venues_list
                .selected(VENUE_ROWS.len())
                .and_then(row_env);
            return match (code, env) {
                (KeyCode::Enter, Some(env)) => Cmd::Account(env),
                _ => Cmd::None,
            };
        }
        let series = self.series_list.selected(shared.series.len());
        let series: Option<&SeriesInfo> = series.map(|at| &shared.series[at]);
        match (code, series) {
            (KeyCode::Char('n'), _) => Cmd::AskFetch,
            (KeyCode::Enter, Some(s)) => {
                let timeframe = (TIMEFRAMES.iter())
                    .position(|&(_, interval, factor)| interval == s.interval && factor == 1);
                Cmd::Chart(commands::label(&s.instrument), timeframe, go)
            }
            (KeyCode::Char('f'), Some(s)) => Cmd::Fetch(commands::label(&s.instrument), s.interval),
            (KeyCode::Char('p'), Some(s)) => {
                Cmd::ReplayBars(commands::label(&s.instrument), s.interval)
            }
            (KeyCode::Char('b'), Some(s)) => Cmd::AskBacktest(Some(format!(
                "sma_cross --symbols {} --interval {} fast=20 slow=100",
                commands::label(&s.instrument),
                s.interval.name()
            ))),
            _ => Cmd::None,
        }
    }

    fn draw_series(&mut self, frame: &mut Frame, area: Rect, focused: bool, shared: &Shared) {
        let rows = (shared.series.iter())
            .map(|s| {
                vec![
                    Cell::from(commands::label(&s.instrument)),
                    Cell::from(s.interval.name()),
                    right(s.count.to_string()),
                    muted(fmt_date(s.last)),
                ]
            })
            .collect();
        let columns = vec![
            (Cell::from("symbol"), Constraint::Min(8), 0),
            (Cell::from("int"), Constraint::Length(4), 1),
            (right("bars"), Constraint::Length(7), 2),
            (Cell::from("last"), Constraint::Length(10), 3),
        ];
        self.series_list.draw(frame, area, focused, columns, rows);
        if shared.series.is_empty() {
            let text = "No series yet. n fetches one, like SPY, BTC-USD 1h or binance:BTCUSDT 1m.";
            hint(frame, self.series_list.rows, text);
        }
    }

    fn draw_venues(&mut self, frame: &mut Frame, area: Rect, focused: bool, offline: bool) {
        let rows = (VENUE_ROWS.iter().zip(VENUE_KEYS))
            .map(|(&(name, _, does, here), var)| {
                let (dot, state) = match (here, var) {
                    (false, _) => ("○", "phase 4"),
                    (true, "") if offline => ("○", "offline"),
                    (true, "") => ("●", "online"),
                    (true, var) if std::env::var_os(var).is_some() => ("●", "keys set"),
                    (true, _) => ("●", "no keys"),
                };
                let color = match (here, state) {
                    (true, "online" | "keys set") => RISE,
                    (true, _) => theme::NOTE,
                    (false, _) => theme::MUTED,
                };
                vec![
                    Cell::from(Span::styled(dot, Style::new().fg(color))),
                    Cell::from(name),
                    muted(does),
                    Cell::from(Span::styled(state, Style::new().fg(color))),
                ]
            })
            .collect();
        let columns = vec![
            (Cell::from(""), Constraint::Length(1), 0),
            (Cell::from("venue"), Constraint::Length(17), 0),
            (Cell::from("does"), Constraint::Min(10), 2),
            (Cell::from(""), Constraint::Length(8), 1),
        ];
        self.venues_list.draw(frame, area, focused, columns, rows);
    }
}

impl View for Data {
    fn key(&self) -> &'static str {
        "data"
    }

    fn title(&self, _: &Shared) -> String {
        if self.venues { "Venues" } else { "Data" }.into()
    }

    fn actions(&self) -> &'static [Action] {
        use KeyCode::{Char, Enter};
        match self.venues {
            false => &[
                ("↵ Chart", Enter),
                ("n New", Char('n')),
                ("f Update", Char('f')),
                ("b Backtest", Char('b')),
                ("p Replay", Char('p')),
                ("v Venues", Char('v')),
            ],
            true => &[("↵ Account", Enter), ("v Series", Char('v'))],
        }
    }

    fn on_key(&mut self, key: KeyEvent, shared: &mut Shared) -> Cmd {
        let (list, len) = self.list(shared);
        match list.on_key(key.code, len) {
            true => Cmd::None,
            false => self.act(key.code, true, shared),
        }
    }

    /// A click on a row charts it, and the focus stays here.
    fn on_mouse(&mut self, mouse: MouseEvent, shared: &mut Shared) -> Cmd {
        let (list, len) = self.list(shared);
        match list.on_mouse(mouse, len) {
            Some(_) => self.act(KeyCode::Enter, false, shared),
            None => Cmd::None,
        }
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, focused: bool, shared: &mut Shared) {
        match self.venues {
            true => self.draw_venues(frame, area, focused, shared.offline),
            false => self.draw_series(frame, area, focused, shared),
        }
    }

    fn saved(&self, _: &Shared) -> Value {
        json!({"venues": self.venues})
    }
}
