//! An account of virtual money: what it's worth, its positions, orders, fills and statement, to
//! close, protect or cancel. Or an OANDA one's positions, trades and orders.

use std::collections::BTreeSet;
use std::fs;
use std::thread;

use crossterm::event::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind};
use quantika_broker::{
    self as broker, AccountKind, CLOSE_OUT, Day, Entry, Kind, Ledger, Order, Product, Status,
    Verdict, What, World, amount_text, places, price_text, qty_text, rate_symbol, rounded,
};
use quantika_core::time::{DAY, civil_from_days, fmt_date, fmt_rfc3339, fmt_ts};
use quantika_core::{Interval, Money, Price, Qty, Side, Ts};
use quantika_data::oanda::Env;
use quantika_data::yahoo::format_price;
use quantika_run::account::{
    Moved, ahead_text, challenge_text, entry_text, exit, expires_soon, gain, moves, order_text,
    part, percent, signed, today, waits_for,
};
use quantika_run::performance::{INDEX, Performance, Record, level, performance};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Position, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Cell, Paragraph};
use serde_json::{Value, json};

use super::pictures::{Lines, Pictures};
use super::{Action, Cmd, List, Shared, View, Words, hint, muted, right};
use crate::accounts::Held;
use crate::app::Event;
use crate::chart::{Fill, Series};
use crate::oanda;
use crate::theme::{self, FALL, MUTED, NOTE, RISE, Shape, Type};
use crate::ui::{self, Column, TabHits, pack, tab_line};

const TABS: [&str; 6] = [
    "positions",
    "orders",
    "fills",
    "statement",
    "performance",
    "records",
];
const POSITIONS: usize = 0;
const ORDERS: usize = 1;
const FILLS: usize = 2;
const STATEMENT: usize = 3;
const PERFORMANCE: usize = 4;
const RECORDS: usize = 5;

/// How wide the margin's bar is.
const BAR: usize = 24;

#[derive(Default)]
pub struct Account {
    /// The OANDA account it shows, in place of the app's own.
    pub env: Option<Env>,
    tab: usize,
    tabs: TabHits,
    list: List,
    /// How many months back the statement is.
    back: i64,
    pictures: Pictures,
    /// Whether there was none to show, when it was last drawn, and the button that opens one.
    none: bool,
    opens: Rect,
}

impl Account {
    pub fn open(saved: &Value) -> Account {
        let tab = TABS.iter().position(|tab| saved["tab"] == *tab);
        Account {
            env: saved["env"].as_str().and_then(Env::parse),
            tab: tab.unwrap_or(POSITIONS),
            ..Account::default()
        }
    }

    fn pick_tab(&mut self, tab: usize) {
        (self.tab, self.list, self.back) = (tab, List::default(), 0);
    }

    /// The products of the rows of the tab shown, by their ids: none for one of no market.
    fn rows(&self, held: &Held, shared: &Shared) -> Vec<Option<i64>> {
        match self.tab {
            POSITIONS => (held.stands.lines.iter())
                .map(|line| Some(line.product))
                .collect(),
            ORDERS => orders(held).iter().map(|one| Some(one.product)).collect(),
            FILLS => fills(held).iter().map(|entry| entry.product).collect(),
            PERFORMANCE => vec![None; did(&held.record(), shared).months.len()],
            RECORDS => vec![None; records(shared).len()],
            _ => (month(held, self.back).iter())
                .map(|(entry, ..)| entry.product)
                .collect(),
        }
    }

    fn on_own_key(&mut self, key: KeyEvent, shared: &Shared) -> Cmd {
        let Some((held, world)) = shared.accounts.current() else {
            return match key.code {
                KeyCode::Char('m') => Cmd::Accounts,
                KeyCode::Char('n') | KeyCode::Enter if !shared.accounts.is_reading() => {
                    Cmd::OpenAccount
                }
                _ => Cmd::None,
            };
        };
        let rows = self.rows(held, shared);
        if self.list.on_key(key.code, rows.len()) {
            return Cmd::None;
        }
        let at = self.list.selected(rows.len());
        let product = at.and_then(|at| world.products.get(&rows[at]?));
        let last = TABS.len() - 1;
        match key.code {
            KeyCode::Char(']') => self.pick_tab(if self.tab == last { 0 } else { self.tab + 1 }),
            KeyCode::Char('[') => self.pick_tab(self.tab.checked_sub(1).unwrap_or(last)),
            KeyCode::Left if self.tab == STATEMENT => {
                let first = months(held.dealer.account.opened);
                self.back = (self.back + 1).min(months(held.now()) - first);
                self.list = List::default();
            }
            KeyCode::Right if self.tab == STATEMENT => {
                self.back = (self.back - 1).max(0);
                self.list = List::default();
            }
            KeyCode::Char('b') => return Cmd::Order,
            KeyCode::Char('m') => return Cmd::Accounts,
            KeyCode::Char('n') => return Cmd::OpenAccount,
            KeyCode::Char('$') => return ask_cash(held),
            KeyCode::Char('c') => return ask_convert(held),
            KeyCode::Char('w') => return Cmd::Say(save(held, world, shared)),
            KeyCode::Enter => {
                let symbol = product.map(|one| one.symbol.clone());
                return symbol.map_or(Cmd::None, |symbol| Cmd::Chart(symbol, None, true));
            }
            KeyCode::Char(c) => {
                let (Some(at), Some(product)) = (at, product) else {
                    return Cmd::None;
                };
                return match self.tab {
                    POSITIONS => position_key(c, held, world, &held.stands.lines[at], product),
                    ORDERS => order_key(c, held, orders(held)[at], product),
                    _ => Cmd::None,
                };
            }
            _ => {}
        }
        Cmd::None
    }

    fn draw_own(&mut self, frame: &mut Frame, area: Rect, focused: bool, shared: &Shared) {
        (self.tabs, self.opens) = (TabHits::default(), Rect::default());
        let current = shared.accounts.current();
        self.none = current.is_none() && !shared.accounts.is_reading();
        let Some((held, world)) = current else {
            let text = match self.none {
                false => "Reading your accounts…",
                true => {
                    "No account is open. Enter opens one: 100,000 of virtual money to trade every \
                     market with, at its real prices, with no commission and a broker's accounting."
                }
            };
            hint(frame, area, text);
            if self.none && area.height > 4 {
                let button = Rect {
                    y: area.y + 4,
                    height: 1,
                    width: 24.min(area.width),
                    ..area
                };
                let label = Line::raw("Open an account");
                ui::button(frame, button, label, Some(theme::accent()));
                self.opens = button;
            }
            return;
        };
        let waiting = held.dealer.orders.len();
        let titles = [
            format!("Positions {}", held.stands.lines.len()),
            format!("Orders {waiting}"),
            format!("Fills {}", fills(held).len()),
            "Statement".to_owned(),
            "Performance".to_owned(),
            "Records".to_owned(),
        ];
        let missing = (shared.accounts.place()).map_or(&[][..], |seen| &seen.missing);
        let foot = u16::from(!missing.is_empty() && area.height > 6);
        // What's left once the tabs, and a table of a few rows, have their room.
        let room = area.height.saturating_sub(5 + foot);
        let large = theme::glassy() && area.width >= 4 * FIGURE && room > FIGURES;
        let mut facts = Vec::new();
        if large {
            let did = did(&held.record(), shared);
            let all = (cash(held).into_iter().chain(reserved(held))).chain(beside(held, &did));
            facts = pack(all, area.width);
            facts.truncate((room - FIGURES).into());
        }
        let head = match large {
            true => Vec::new(),
            false => head(held, shared, area.width, room),
        };
        let [top, tabs, body, under] = Layout::vertical([
            Constraint::Length(match large {
                true => FIGURES + facts.len() as u16,
                false => head.len() as u16,
            }),
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(foot),
        ])
        .areas(area);
        match large {
            true => draw_figures(frame, top, held, shared, facts),
            false => frame.render_widget(Paragraph::new(head), top),
        }
        let (line, hits) = tab_line(&titles, &[], self.tab, tabs);
        self.tabs = hits;
        frame.render_widget(Paragraph::new(line), tabs);
        let why = format!("Not up to date: {}", missing.join("; "));
        frame.render_widget(Paragraph::new(why).style(Style::new().fg(NOTE)), under);

        let mut body = body;
        if self.tab == STATEMENT && body.height > 1 {
            let line = Rect { height: 1, ..body };
            frame.render_widget(Paragraph::new(month_line(held, self.back)), line);
            (body.y, body.height) = (body.y + 1, body.height - 1);
        }
        let (columns, rows) = match self.tab {
            POSITIONS => positions_table(held, world),
            ORDERS => orders_table(held, world),
            FILLS => fills_table(held, world),
            PERFORMANCE => {
                let record = held.record();
                let did = did(&record, shared);
                let line = Rect {
                    height: body.height.min(1),
                    ..body
                };
                frame.render_widget(Paragraph::new(did_line(&record, &did)), line);
                (body.y, body.height) = (body.y + line.height, body.height - line.height);
                // The lines over the table, where there's room for both.
                if body.height >= 12 {
                    let plot = Rect {
                        height: (body.height / 2).min(14),
                        ..body
                    };
                    self.pictures.lines(frame, plot, grown(&record, &did));
                    (body.y, body.height) = (body.y + plot.height, body.height - plot.height);
                }
                months_table(held.currency(), &did)
            }
            RECORDS => records_table(&records(shared)),
            _ => month_table(held, world, self.back),
        };
        if rows.is_empty() {
            return hint(
                frame,
                body,
                match self.tab {
                    POSITIONS => "Nothing held. b buys something",
                    ORDERS => "No orders yet.",
                    FILLS => "Nothing bought or sold yet.",
                    PERFORMANCE => "Its first day isn't written down yet.",
                    _ => "Nothing moved this month.",
                },
            );
        }
        self.list.draw(frame, body, focused, columns, rows);
    }
}

impl View for Account {
    fn key(&self) -> &'static str {
        "account"
    }

    fn market(&self, shared: &Shared) -> Option<String> {
        let (held, world) = (shared.accounts.current()).filter(|_| self.env.is_none())?;
        let rows = self.rows(held, shared);
        let product = rows[self.list.selected(rows.len())?]?;
        Some(world.products.get(&product)?.symbol.clone())
    }

    fn title(&self, shared: &Shared) -> String {
        match (self.env, shared.accounts.current()) {
            (Some(env), _) => format!("oanda {}", env.name()),
            (None, Some((held, _))) => format!("Account: {}", held.name()),
            (None, None) => "Account".to_owned(),
        }
    }

    fn actions(&self) -> &'static [Action] {
        use KeyCode::{Char, Enter, Left};
        match (self.env, self.tab) {
            (Some(_), _) => &[
                ("x Close/cancel", Char('x')),
                ("r Refresh", Char('r')),
                ("m Accounts", Char('m')),
            ],
            _ if self.none => &[("Enter Open an account", Enter), ("m Accounts", Char('m'))],
            (None, POSITIONS) => &[
                ("x Close", Char('x')),
                ("e Stop & target", Char('e')),
                ("r Reverse", Char('r')),
                ("X Close all on it", Char('X')),
                ("Enter Chart", Enter),
                ("m Accounts", Char('m')),
                ("] Orders", Char(']')),
                ("$ Deposit", Char('$')),
                ("c Convert", Char('c')),
                ("w Save CSV", Char('w')),
                ("F Close all", Char('F')),
                ("n New account", Char('n')),
            ],
            (None, ORDERS) => &[
                ("x Cancel", Char('x')),
                ("e Change its price", Char('e')),
                ("Enter Chart", Enter),
                ("m Accounts", Char('m')),
                ("] Fills", Char(']')),
                ("F Cancel all", Char('F')),
            ],
            (None, FILLS) => &[
                ("Enter Chart", Enter),
                ("m Accounts", Char('m')),
                ("] Statement", Char(']')),
                ("w Save CSV", Char('w')),
            ],
            (None, PERFORMANCE) => &[
                ("m Accounts", Char('m')),
                ("] Records", Char(']')),
                ("w Save CSV", Char('w')),
                ("$ Deposit", Char('$')),
            ],
            (None, RECORDS) => &[
                ("m Accounts", Char('m')),
                ("] Positions", Char(']')),
                ("n New account", Char('n')),
            ],
            (None, _) => &[
                ("← Month before", Left),
                ("m Accounts", Char('m')),
                ("] Performance", Char(']')),
                ("w Save CSV", Char('w')),
                ("$ Deposit", Char('$')),
                ("c Convert", Char('c')),
            ],
        }
    }

    fn on_key(&mut self, key: KeyEvent, shared: &mut Shared) -> Cmd {
        let Some(env) = self.env else {
            return self.on_own_key(key, shared);
        };
        if key.code == KeyCode::Char('m') {
            return Cmd::Accounts;
        }
        let act = shared.oanda[env as usize].on_key(key.code);
        act.map_or(Cmd::None, |act| Cmd::OandaAct(env, act))
    }

    fn on_mouse(&mut self, mouse: MouseEvent, shared: &mut Shared) -> Cmd {
        if self.env.is_some() {
            return Cmd::None;
        }
        if mouse.kind == MouseEventKind::Down(MouseButton::Left) {
            if self.opens.contains(Position::new(mouse.column, mouse.row)) {
                return Cmd::OpenAccount;
            }
            if let Some(tab) = self.tabs.at(mouse.column, mouse.row) {
                self.pick_tab(tab);
                return Cmd::None;
            }
        }
        let rows = (shared.accounts.current()).map_or(0, |(held, _)| self.rows(held, shared).len());
        match self.list.on_mouse(mouse, rows) {
            Some(true) => self.on_own_key(KeyCode::Enter.into(), shared),
            _ => Cmd::None,
        }
    }

    fn tend(&mut self, shared: &mut Shared) -> bool {
        let Some(env) = self.env else {
            let Some((held, _)) = shared.accounts.current() else {
                return false;
            };
            let mut symbols = BTreeSet::from([INDEX.to_owned()]);
            let mut add = |currency: &str| {
                if currency != "USD" {
                    symbols.insert(rate_symbol(currency).0);
                }
            };
            add(held.currency());
            let mut first = held.dealer.account.opened;
            if self.tab == RECORDS {
                for (one, _) in records(shared) {
                    add(&one.account.currency);
                    first = first.min(one.account.opened);
                }
            }
            let keys = symbols.into_iter().map(|symbol| (symbol, Interval::D1));
            let mut changed = false;
            for key in keys {
                // With a holiday or two before it opened.
                shared.bars.reach(&key, first - 10 * DAY);
                changed |= shared.bars.tend(key, &shared.catalog, &shared.tx);
            }
            return changed;
        };
        let due = shared.oanda[env as usize].due();
        if due {
            let tx = shared.tx.clone();
            thread::spawn(move || drop(tx.send(Event::Oanda(env, oanda::fetch(env)))));
        }
        due
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, focused: bool, shared: &mut Shared) {
        match self.env {
            Some(env) => shared.oanda[env as usize].draw(frame, area, env),
            None => self.draw_own(frame, area, focused, shared),
        }
    }

    fn saved(&self, _: &Shared) -> Value {
        match self.env {
            Some(env) => json!({"env": env.name()}),
            None => json!({"tab": TABS[self.tab]}),
        }
    }

    fn shows(&self, saved: &Value) -> bool {
        saved["env"].as_str() == self.env.map(Env::name)
    }
}

// --- What its keys ask ---

/// An order's words, on the account called or numbered `account`.
fn send(side: Side, product: &Product, account: &str, how: &[&str]) -> Words {
    let mut words = vec![side.name(), &product.symbol];
    words.extend(how);
    words.extend(["--as", product.kind.name(), "--account", account]);
    words.into_iter().map(str::to_owned).collect()
}

/// The side that gets out of a position of `qty`.
fn out_of(qty: Qty) -> Side {
    match qty > Qty::ZERO {
        true => Side::Sell,
        false => Side::Buy,
    }
}

/// `qty` with its sign, as a person reads it.
pub fn qty_signed(qty: Qty) -> String {
    let short = if qty < Qty::ZERO { "-" } else { "" };
    format!("{short}{}", qty_text(qty))
}

/// The commands to run once the user says yes to `question`.
fn confirm(question: String, all: Vec<Words>) -> Cmd {
    Cmd::AskTrade(question, None, Box::new(move |_| Ok(all.clone())))
}

fn position_key(
    key: char,
    held: &Held,
    world: &World,
    line: &broker::Line,
    product: &Product,
) -> Cmd {
    let (account, title) = (held.dealer.account.number.clone(), product.title());
    let (out, name) = (out_of(line.qty), held.name());
    let about = price_text(line.price, product.decimals);
    let result = signed(line.result, held.currency());
    match key {
        'x' => confirm(
            format!(
                "Close {} {title} at about {about}? It's {result} so far",
                qty_signed(line.qty)
            ),
            vec![
                [
                    "close",
                    &product.symbol,
                    "--as",
                    product.kind.name(),
                    "--account",
                    &account,
                ]
                .map(str::to_owned)
                .into(),
            ],
        ),
        'X' => {
            let market = product.underlying.as_ref().unwrap_or(&product.symbol);
            let all = held.stands.lines.iter();
            let on = all.filter(|line| {
                let one = world.products.get(&line.product);
                one.is_some_and(|one| {
                    one.symbol == *market || one.underlying.as_ref() == Some(market)
                })
            });
            confirm(
                format!("Close all {} positions on {market}?", on.count()),
                vec![
                    ["close", "--all", market, "--account", &account]
                        .map(str::to_owned)
                        .into(),
                ],
            )
        }
        'r' => {
            let twice = (line.qty + line.qty).abs().to_string();
            confirm(
                format!(
                    "Reverse {title}, from {} to {}, at about {about}? It's {result} so far",
                    qty_signed(line.qty),
                    qty_signed(-line.qty)
                ),
                vec![send(out, product, &account, &[&twice])],
            )
        }
        'F' => confirm(
            format!("Close all {} positions of {name}?", held.stands.lines.len()),
            vec![
                ["close", "--all", "--account", &account]
                    .map(str::to_owned)
                    .into(),
            ],
        ),
        'e' => {
            let had = [true, false].map(|stop| {
                let order = exit(&held.dealer, line.product, stop)?;
                Some((order.id, order.near()?.to_string()))
            });
            let text = had
                .clone()
                .map(|one| one.map_or("-".to_owned(), |one| one.1));
            let product = product.clone();
            Cmd::AskTrade(
                format!(
                    "{title} is at {about}. Its stop loss and take profit: prices, 5% 10%, or - for \
                     none"
                ),
                Some(text.join(" ")),
                Box::new(move |typed| exits(typed, out, &product, &account, &had)),
            )
        }
        _ => Cmd::None,
    }
}

/// What puts the stop loss and the take profit `typed` on a position that's got out of on the side
/// `out`, in place of those it `had`: their orders, and their prices as they were shown. A `-` is
/// none.
fn exits(
    typed: &str,
    out: Side,
    product: &Product,
    account: &str,
    had: &[Option<(i64, String)>; 2],
) -> Result<Vec<Words>, String> {
    let levels: Vec<&str> = typed.split_whitespace().collect();
    if !(1..=2).contains(&levels.len()) {
        return Err("Type a stop loss and a take profit: 95 110, or 95 - for no target".into());
    }
    let mut all = Vec::new();
    for ((level, flag), had) in levels.iter().zip(["--stop", "--limit"]).zip(had) {
        match (*level, had) {
            ("-", None) => {}
            ("-", Some((id, _))) => {
                all.push(
                    ["orders", "cancel", &id.to_string()]
                        .map(str::to_owned)
                        .into(),
                );
            }
            // As it was: a trailing stop goes on trailing.
            (level, Some((_, was))) if level == was => {}
            (level, _) => all.push(send(out, product, account, &["all", flag, level])),
        }
    }
    Ok(all)
}

fn order_key(key: char, held: &Held, order: &Order, product: &Product) -> Cmd {
    let id = order.id.to_string();
    let change = |verb: &str, id: &str| -> Words { ["orders", verb, id].map(str::to_owned).into() };
    match key {
        'x' | 'e' if !is_working(order) => {
            let status = order.status.name();
            Cmd::Say(format!("Order {id} doesn't wait any more: it was {status}"))
        }
        // No question: it can be sent again.
        'x' => Cmd::Trade(String::new(), vec![change("cancel", &id)]),
        'F' if held.dealer.orders.is_empty() => Cmd::Say("No order waits".into()),
        'F' => {
            let mut words = change("cancel", "--all");
            words.extend(["--account".to_owned(), held.dealer.account.number.clone()]);
            let (count, name) = (held.dealer.orders.len(), held.name());
            confirm(format!("Cancel all {count} orders of {name}?"), vec![words])
        }
        'e' => {
            let mut had: Vec<(&str, String)> = Vec::new();
            let mut has = |flag, price: Option<Price>| {
                had.extend(price.map(|price| (flag, price.to_string())));
            };
            match order.trail {
                Some(_) => has("--trail", order.trail),
                None => {
                    has("--stop", order.stop);
                    has("--limit", order.limit);
                }
            }
            if had.is_empty() {
                return Cmd::Say(format!("Order {id} takes the next price: it has none"));
            }
            let now: Vec<&str> = had.iter().map(|(_, price)| price.as_str()).collect();
            let now = now.join(" ");
            let what = match (&had[..], order.trail) {
                (_, Some(_)) => "How far behind the best price it trails",
                ([_, _], _) => "The stop, then the limit",
                _ => "A new price",
            };
            let flags: Vec<&str> = had.iter().map(|(flag, _)| *flag).collect();
            let words = change("change", &id);
            Cmd::AskTrade(
                format!("{what}, for order {id}: {}", order_text(order, product)),
                Some(now),
                Box::new(move |typed| {
                    let prices: Vec<&str> = typed.split_whitespace().collect();
                    if prices.len() != flags.len() {
                        return Err(format!("Type {}, as 95.50 or 3%", flags.len()));
                    }
                    let mut words = words.clone();
                    for (flag, price) in flags.iter().zip(prices) {
                        words.extend([(*flag).to_owned(), price.to_owned()]);
                    }
                    Ok(vec![words])
                }),
            )
        }
        _ => Cmd::None,
    }
}

/// Asks for cash to pay into `held`, or to take out.
pub fn ask_cash(held: &Held) -> Cmd {
    let (name, currency) = (held.name(), held.currency());
    let account = held.dealer.account.number.clone();
    Cmd::AskTrade(
        format!("{currency} to pay into {name}, or to take out: 5000 or -5000"),
        Some(String::new()),
        Box::new(move |typed| {
            let (verb, amount) = match typed.trim().strip_prefix('-') {
                Some(amount) => ("withdraw", amount),
                None => ("deposit", typed.trim()),
            };
            let words = ["account", verb, amount, "--account", &account];
            Ok(vec![words.map(str::to_owned).into()])
        }),
    )
}

/// Asks for a currency to change into another.
fn ask_convert(held: &Held) -> Cmd {
    let account = held.dealer.account.number.clone();
    let (own, other) = match held.currency() {
        "USD" => ("USD", "EUR"),
        own => (own, "USD"),
    };
    Cmd::AskTrade(
        format!("Convert, at the rate now: 5000 {own} {other}"),
        Some(String::new()),
        Box::new(move |typed| {
            let mut words = vec!["account", "convert"];
            words.extend(typed.split_whitespace());
            words.extend(["--account", &account]);
            Ok(vec![words.into_iter().map(str::to_owned).collect()])
        }),
    )
}

/// Saves all of `held`'s statement in the project, and says where.
fn save(held: &Held, world: &World, shared: &Shared) -> String {
    let file = format!("statement-{}.csv", held.dealer.account.number);
    match fs::write(shared.root.join(&file), csv(held, world)) {
        Ok(()) => format!("Saved {file} in the project"),
        Err(why) => format!("Can't save {file}: {why}"),
    }
}

/// All `held`'s entries, a line for each currency that one moved.
fn csv(held: &Held, world: &World) -> String {
    let quoted = |text: &str| format!("\"{}\"", text.replace('"', "\"\""));
    let mut lines = vec!["time,what,symbol,order,price,made,currency,amount,balance".to_owned()];
    for (entry, cash) in moves(&held.entries) {
        let product = entry.product.and_then(|id| world.products.get(&id));
        let start = [
            fmt_rfc3339(entry.ts),
            quoted(&entry_text(entry, &world.products)),
            product.map_or(String::new(), |one| quoted(&one.symbol)),
            entry.order.map_or(String::new(), |id| id.to_string()),
            entry.price.map_or(String::new(), |price| price.to_string()),
            gain(entry).map_or(String::new(), |(made, _)| made.to_string()),
        ]
        .join(",");
        match cash.is_empty() {
            true => lines.push(format!("{start},,,")),
            false => lines.extend(
                (cash.iter()).map(|(of, amount, left)| format!("{start},{of},{amount},{left}")),
            ),
        }
    }
    lines.join("\n") + "\n"
}

// --- What it shows ---

/// The color of a gain or a loss.
pub fn color(amount: f64) -> Style {
    match amount {
        _ if amount > 0.0 => Style::new().fg(RISE),
        _ if amount < 0.0 => Style::new().fg(FALL),
        _ => Style::new(),
    }
}

/// The arrow of a gain or a loss, and none for neither.
fn arrow(amount: f64) -> &'static str {
    match amount {
        _ if amount > 0.0 => "▲ ",
        _ if amount < 0.0 => "▼ ",
        _ => "",
    }
}

/// `▲ 388.32 +0.38%`
fn change(amount: Money, percent: f64, currency: &str) -> Span<'static> {
    let amount = rounded(amount, currency);
    let arrow = arrow(amount.to_f64());
    let bare = format_price(amount.abs().to_f64(), places(currency));
    Span::styled(
        format!("{arrow}{bare} {}", part(Some(percent))),
        color(amount.to_f64()),
    )
}

/// How `record`'s account did, against the S&P 500 once its prices came.
fn did(record: &Record, shared: &Shared) -> Performance {
    let bars = |symbol: &str| {
        let bars = shared.bars.get(&(symbol.to_owned(), Interval::D1))?;
        Some(&bars.bars[..])
    };
    performance(&record.days, level(bars, &record.account))
}

/// Every account there was with how it did, the one that made the most first.
fn records(shared: &Shared) -> Vec<(Record, Performance)> {
    let Some(seen) = shared.accounts.place() else {
        return Vec::new();
    };
    let open = seen.held.iter().map(Held::record);
    let mut all: Vec<_> = (open.chain(seen.past.iter().cloned()))
        .map(|record| {
            let did = did(&record, shared);
            (record, did)
        })
        .collect();
    all.sort_by(|(_, a), (_, b)| b.made().total_cmp(&a.made()));
    all
}

/// How many rows an account's large figures take, without its facts, and the least columns each has.
const FIGURES: u16 = 6;
const FIGURE: u16 = 19;

/// Draws what `held` is worth, what it made today and in all, and what's left to trade with, large,
/// over its margin, its `facts` and what kind of account it is.
fn draw_figures(
    frame: &mut Frame,
    area: Rect,
    held: &Held,
    shared: &Shared,
    facts: Vec<Line<'static>>,
) {
    let (account, stands) = (&held.dealer.account, &held.stands);
    let currency = account.currency.as_str();
    let bare = |amount: Money| format_price(amount.to_f64(), places(currency));
    let made = |amount: Money, percent: f64| {
        let amount = rounded(amount, currency);
        let style = color(amount.to_f64());
        let sign = if amount > Money::ZERO { "+" } else { "" };
        let value = Line::styled(format!("{sign}{}", bare(amount)), style);
        (part(Some(percent)), value)
    };
    let (day, percent) = today(&held.days, stands, held.now());
    let did = did(&held.record(), shared);
    let (today, day) = made(day, percent);
    let (ever, all) = made(stands.equity - stands.paid_in, did.made());
    let worth = Line::raw(bare(stands.equity)).style(Style::new().bold());
    let figures = [
        (format!("Value, {currency}"), worth),
        (format!("Today {today}"), day),
        (format!("In all {ever}"), all),
        ("Available".to_owned(), Line::raw(bare(stands.free()))),
    ];
    let wide = area.width / figures.len() as u16;
    for (x, (label, value)) in (area.x..).step_by(wide.into()).zip(figures) {
        let label_at = Rect::new(x, area.y, wide - 1, 1);
        theme::typed(Type::SmallLeft, label_at);
        frame.render_widget(Line::styled(label, MUTED), label_at);
        ui::big(frame, Rect::new(x, area.y + 1, wide - 1, 2), value);
    }
    let row = |down: u16| Rect::new(area.x, area.y + down, area.width, 1);
    let mut about = Line::styled(about(held), MUTED);
    if account.kind != AccountKind::Cash {
        let part = match stands.equity > Money::ZERO {
            true => (stands.used.to_f64() / stands.equity.to_f64()).min(1.0),
            false => 1.0,
        };
        let color = match part {
            _ if part >= 1.0 => FALL,
            _ if part >= 0.75 => NOTE,
            _ => theme::accent(),
        };
        let used = format!("Margin {:.0}%, {} used", part * 100.0, bare(stands.used));
        let bar = Rect {
            x: area.x + 2 * wide,
            width: 2 * wide - 1,
            ..row(3)
        };
        let full = Rect {
            width: (f64::from(bar.width) * part).round() as u16,
            ..bar
        };
        theme::shape(Shape::Bar, Color::DarkGray, bar);
        theme::shape(Shape::Bar, color, full);
        frame.render_widget(
            Line::styled(used, MUTED),
            Rect {
                width: 2 * wide - 1,
                ..row(3)
            },
        );
        if stands.level().is_some_and(|level| level < 1.0) {
            let end = 1.0 / CLOSE_OUT * 100.0;
            let call =
                format!("MARGIN CALL: only orders that close pass, till {end:.0}% closes them");
            about = Line::styled(call, FALL);
        }
    }
    let last = row(4 + facts.len() as u16);
    let facts_at = Rect {
        height: facts.len() as u16,
        ..row(4)
    };
    frame.render_widget(Paragraph::new(facts), facts_at);
    theme::typed(Type::SmallLeft, last);
    frame.render_widget(about, last);
}

/// How the S&P 500 did meanwhile, and how `held`'s challenge goes.
fn beside(held: &Held, did: &Performance) -> impl Iterator<Item = Line<'static>> {
    let label = |text: &str| Span::styled(format!("{text} "), Style::new().fg(MUTED));
    let index = did.index_made().map(|index| {
        Line::from(vec![
            label("S&P 500, same days"),
            Span::styled(format!("{}{index:+.2}%", arrow(index)), color(index)),
        ])
    });
    let challenge = held.challenge.as_ref().map(|goes| {
        let paid = held.stands.paid_in;
        // It's near its end with a fifth of a day's loss left.
        let near = goes.today.min(goes.in_all) < paid * 0.01;
        let style = match near {
            true => Style::new().fg(FALL),
            false => Style::new().bold(),
        };
        let text = Span::styled(challenge_text(goes, paid), style);
        Line::from(vec![label("Challenge"), text])
    });
    index.into_iter().chain(challenge)
}

/// What `held` keeps for its orders, if any.
fn reserved(held: &Held) -> Option<Line<'static>> {
    let (kept, currency) = (held.stands.reserved, &held.dealer.account.currency);
    let text = format_price(kept.to_f64(), places(currency));
    let label = Span::styled("for orders ", Style::new().fg(MUTED));
    (!kept.is_zero()).then(|| Line::from(vec![label, text.into()]))
}

/// The cash `held` has, in each currency.
fn cash(held: &Held) -> Vec<Line<'static>> {
    let all = held.dealer.book.of(Ledger::Cash).enumerate();
    all.map(|(at, (_, of, has))| {
        let style = match has < Money::ZERO {
            true => color(-1.0),
            false => Style::new(),
        };
        let has = Span::styled(amount_text(has, of), style);
        Line::from(match at {
            0 => vec![Span::styled("Cash ", Style::new().fg(MUTED)), has],
            _ => vec![has],
        })
    })
    .collect()
}

/// Which account `held` is, of what kind and since when, and who may trade it.
fn about(held: &Held) -> String {
    let account = &held.dealer.account;
    let who = match account.agents {
        true => "commands and agents may trade it",
        false => "only you may trade it",
    };
    let clock = account.clock.map_or(String::new(), |clock| {
        format!(", and it's {} UTC there", fmt_ts(clock))
    });
    format!(
        "{} · {} account · since {}{clock} · {who}",
        account.number,
        account.kind.name(),
        fmt_date(account.opened),
    )
}

/// What `held` is worth and how it does, on up to `room` lines: the most telling first.
fn head(held: &Held, shared: &Shared, width: u16, room: u16) -> Vec<Line<'static>> {
    let (account, stands) = (&held.dealer.account, &held.stands);
    let currency = account.currency.as_str();
    let label = |text: &str| Span::styled(format!("{text} "), Style::new().fg(MUTED));
    let bare = |amount: Money| format_price(amount.to_f64(), places(currency));
    let bold = Style::new().add_modifier(Modifier::BOLD);

    let (day, part) = today(&held.days, stands, held.now());
    let all = stands.equity - stands.paid_in;
    let did = did(&held.record(), shared);
    let mut worth = vec![
        Line::from(vec![
            label("Value"),
            Span::styled(amount_text(stands.equity, currency), bold),
        ]),
        Line::from(vec![label("Today"), change(day, part, currency)]),
        Line::from(vec![label("In all"), change(all, did.made(), currency)]),
    ];
    worth.extend(beside(held, &did));

    let mut margin = Vec::new();
    if account.kind != AccountKind::Cash {
        let part = match stands.equity > Money::ZERO {
            true => stands.used.to_f64() / stands.equity.to_f64(),
            false => 1.0,
        };
        let style = Style::new().fg(match part {
            _ if part >= 1.0 => FALL,
            _ if part >= 0.75 => NOTE,
            _ => theme::accent(),
        });
        let full = ((part * BAR as f64).ceil() as usize).min(BAR);
        margin.push(Line::from(vec![
            label("Margin"),
            Span::styled("█".repeat(full), style),
            Span::styled("░".repeat(BAR - full), Style::new().fg(MUTED)),
            Span::styled(format!(" {:.0}%", part * 100.0), style),
        ]));
        margin.push(Line::from(vec![label("used"), bare(stands.used).into()]));
    }
    margin.extend(reserved(held));
    margin.push(Line::from(vec![
        label("Available"),
        bare(stands.free()).into(),
    ]));
    let call = stands.level().filter(|level| *level < 1.0).map(|_| {
        let end = 1.0 / CLOSE_OUT * 100.0;
        let text = format!(
            "MARGIN CALL: only orders that close pass, and at {end:.0}% positions are closed for you"
        );
        Line::styled(text, Style::new().fg(FALL).add_modifier(Modifier::BOLD))
    });

    // As they're shown, each with its turn to get room.
    let mut parts = [
        (3, vec![Line::styled(about(held), MUTED)]),
        (0, pack(worth, width)),
        (2, pack(cash(held), width)),
        (1, pack(margin, width).into_iter().chain(call).collect()),
    ];
    let mut left = usize::from(room.max(1));
    for turn in 0..parts.len() {
        for (_, lines) in parts.iter_mut().filter(|(at, _)| *at == turn) {
            if lines.len() > left {
                lines.truncate(if turn == 0 { left } else { 0 });
            }
            left -= lines.len();
        }
    }
    parts.into_iter().flat_map(|(_, lines)| lines).collect()
}

/// The dot of a market that trades now, or doesn't.
pub fn dot(open: bool) -> Span<'static> {
    match open {
        true => Span::raw("● "),
        false => Span::styled("○ ", Style::new().fg(MUTED)),
    }
}

type Table = (Vec<Column<'static>>, Vec<Vec<Cell<'static>>>);

/// When something was, in UTC, for a column: `12-29 16:05`.
fn short(ts: Ts) -> String {
    fmt_ts(ts)[5..].to_owned()
}

fn colored(text: String, amount: f64) -> Cell<'static> {
    right(Span::styled(text, color(amount)))
}

fn positions_table(held: &Held, world: &World) -> Table {
    use Constraint::{Length, Min};
    let currency = held.currency();
    let bare = |amount: Money| format_price(amount.to_f64(), places(currency));
    let columns = vec![
        (Cell::from("  Market"), Min(14), 0),
        (right("How many"), Length(10), 0),
        (right("Entry"), Length(11), 4),
        (right("Now"), Length(12), 2),
        (right("Stop"), Length(10), 5),
        (right("Target"), Length(10), 6),
        (right("Close-out"), Length(11), 7),
        (right(format!("Value, {currency}")), Length(14), 3),
        (right("Result"), Length(13), 0),
        (right("%"), Length(8), 1),
    ];
    let rows = held.stands.lines.iter().filter_map(|line| {
        let product = world.products.get(&line.product)?;
        let mark = world.marks.0.get(&product.symbol);
        let entry = product.average(held.dealer.book.position(line.product));
        // An option's name has its day.
        let soon = expires_soon(&held.dealer.account, product, line.qty)
            .and(product.expires.filter(|_| product.kind == Kind::Future))
            .map(|day| format!("  ends {}", &fmt_date(day)[5..]));
        let level = |stop| {
            let order = exit(&held.dealer, line.product, stop).and_then(Order::near);
            match order {
                Some(price) => right(price_text(price, product.decimals)),
                None => right("–"),
            }
        };
        let late = mark.is_some_and(|mark| mark.look.delay > 0);
        let price = price_text(line.price, product.decimals);
        Some(vec![
            Cell::from(Line::from(vec![
                dot(mark.is_some_and(|mark| mark.look.open)),
                product.title().into(),
                Span::styled(soon.unwrap_or_default(), Style::new().fg(NOTE)),
                Span::styled(format!("  {}", product.name), Style::new().fg(MUTED)),
            ])),
            right(qty_signed(line.qty)),
            // An average has more digits than anything trades with.
            right(format_price(entry.to_f64(), product.decimals)),
            right(format!("{}{price}", if late { "~" } else { "" })),
            level(true),
            level(false),
            right(
                (held.close_outs.get(&line.product))
                    .cloned()
                    .unwrap_or("–".into()),
            ),
            right(bare(line.value)),
            colored(bare(line.result), line.result.to_f64()),
            colored(part(Some(percent(line))), line.result.to_f64()),
        ])
    });
    (columns, rows.collect())
}

/// Whether it's still to fill: at a price, or as its market opens.
fn is_working(order: &Order) -> bool {
    order.status == Status::Working
}

/// Those that wait and then those that don't any more, the newest first.
fn orders(held: &Held) -> Vec<&Order> {
    let (waiting, done): (Vec<&Order>, Vec<&Order>) = held
        .orders
        .iter()
        .rev()
        .partition(|order| is_working(order));
    [waiting, done].concat()
}

fn orders_table(held: &Held, world: &World) -> Table {
    use Constraint::{Length, Min};
    let columns = vec![
        (right("#"), Length(4), 3),
        (Cell::from("Placed, UTC"), Length(11), 4),
        (Cell::from("Order"), Min(26), 0),
        (Cell::from("State"), Min(18), 1),
        (Cell::from("By"), Length(8), 5),
    ];
    let rows = orders(held).into_iter().filter_map(|order| {
        let product = world.products.get(&order.product)?;
        let state = match is_working(order) {
            true => waits_for(order, product, world),
            false => {
                let price = order.price.map(|price| price_text(price, product.decimals));
                let said = (order.status.name().to_owned())
                    + &price.map_or(String::new(), |price| format!(" at {price}"));
                match order.reason.as_str() {
                    "" => said,
                    why => format!("{said}: {why}"),
                }
            }
        };
        let style = match is_working(order) {
            true => Style::new(),
            false => Style::new().fg(MUTED),
        };
        Some(vec![
            right(Span::styled(order.id.to_string(), style)),
            Cell::from(short(order.placed)).style(style),
            Cell::from(order_text(order, product)).style(style),
            Cell::from(state).style(style),
            muted(order.who.clone()),
        ])
    });
    (columns, rows.collect())
}

/// What it bought and sold, the newest first.
fn fills(held: &Held) -> Vec<&Entry> {
    let entries = held.entries.iter().rev().map(|(_, entry)| entry);
    entries.filter(|entry| entry.what == What::Fill).collect()
}

fn fills_table(held: &Held, world: &World) -> Table {
    use Constraint::{Length, Min};
    let columns = vec![
        (Cell::from("When, UTC"), Length(11), 1),
        (Cell::from("Fill"), Min(24), 0),
        (right("Worth"), Length(18), 3),
        (right("Made"), Length(16), 2),
    ];
    let rows = fills(held).into_iter().filter_map(|entry| {
        let product = world.products.get(&entry.product?)?;
        let qty = (entry.postings.iter()).fold(Qty::ZERO, |sum, one| sum + one.qty);
        let worth = product.value(qty, entry.price.unwrap_or_default()).abs();
        let made = gain(entry).map_or(right("–"), |(made, currency)| {
            colored(signed(made, currency), made.to_f64())
        });
        Some(vec![
            muted(short(entry.ts)),
            Cell::from(entry_text(entry, &world.products)),
            right(amount_text(worth, product.pays_in())),
            made,
        ])
    });
    (columns, rows.collect())
}

/// The month `ts` is in, counted from the year 0.
fn months(ts: Ts) -> i64 {
    let (year, month, _) = civil_from_days(ts.div_euclid(DAY));
    year * 12 + i64::from(month) - 1
}

/// The entries of the month `back` months ago, the newest first, once for each currency that one
/// moved.
fn month(held: &Held, back: i64) -> Vec<(&Entry, Option<Moved<'_>>)> {
    let shown = months(held.now()) - back;
    let mut rows = Vec::new();
    for (entry, cash) in moves(&held.entries) {
        if months(entry.ts) != shown {
            continue;
        }
        match cash.is_empty() {
            true => rows.push((entry, None)),
            false => rows.extend(cash.into_iter().map(|moved| (entry, Some(moved)))),
        }
    }
    rows.reverse();
    rows
}

/// What the account was worth as that month began, what was paid in and made in it, and what it
/// was worth as it ended.
fn month_line(held: &Held, back: i64) -> Line<'static> {
    let shown = months(held.now()) - back;
    let by = |month: i64| {
        let mut days = held.days.iter().rev();
        let day = days.find(|(day, _)| months(*day) <= month);
        day.map_or(Day::default(), |(_, day)| *day)
    };
    let (before, mut last) = (by(shown - 1), by(shown));
    if back == 0 {
        (last.equity, last.paid_in) = (held.stands.equity, held.stands.paid_in);
    }
    let currency = held.currency();
    let bare = |amount: Money| format_price(amount.to_f64(), places(currency));
    let paid = last.paid_in - before.paid_in;
    let made = last.equity - before.equity - paid;
    let muted = Style::new().fg(MUTED);
    Line::from(vec![
        Span::raw(format!("{}-{:02}  ", shown / 12, shown % 12 + 1)),
        Span::styled(
            format!(
                "began with {}, paid in {}, made ",
                bare(before.equity),
                bare(paid)
            ),
            muted,
        ),
        Span::styled(signed(made, currency), color(made.to_f64())),
        Span::styled(format!(", value {}", bare(last.equity)), muted),
    ])
}

fn month_table(held: &Held, world: &World, back: i64) -> Table {
    use Constraint::{Length, Min};
    let columns = vec![
        (Cell::from("When, UTC"), Length(11), 2),
        (Cell::from("What"), Min(24), 0),
        (right("Amount"), Length(18), 0),
        (right("Balance"), Length(18), 1),
    ];
    let rows = month(held, back).into_iter().map(|(entry, moved)| {
        let (amount, left) = match moved {
            Some((of, amount, left)) => (
                colored(signed(amount, of), amount.to_f64()),
                right(amount_text(left, of)),
            ),
            None => (right("on margin"), right("")),
        };
        vec![
            muted(short(entry.ts)),
            Cell::from(entry_text(entry, &world.products)),
            amount,
            left,
        ]
    });
    (columns, rows.collect())
}

/// `▲ +1.37%`, in its color, or a dash while it isn't known.
fn grew(percent: Option<f64>) -> Span<'static> {
    let Some(percent) = percent else {
        return Span::styled("–", Style::new().fg(MUTED));
    };
    Span::styled(part(Some(percent)), color(percent))
}

/// How an account did in a line: its return next to the S&P 500's, its deepest fall and what it
/// closed.
fn did_line(record: &Record, did: &Performance) -> Line<'static> {
    let muted = Style::new().fg(MUTED);
    let mut line = vec![Span::styled("Return ", muted), grew(Some(did.made()))];
    if let Some(index) = did.index_made() {
        let ahead = did.made() - index;
        line.push(Span::styled("  S&P 500 ", muted));
        line.push(grew(Some(index)));
        line.push(Span::styled(
            format!(", {}", ahead_text(ahead)),
            color(ahead),
        ));
    }
    if let Some(fall) = did.fall {
        let days = format!(", {} to {}", fmt_date(fall.from), fmt_date(fall.to));
        line.push(Span::styled("  Deepest fall ", muted));
        line.push(grew(Some(fall.part)));
        line.push(Span::styled(days, muted));
    }
    let (closed, won) = record.closed;
    if closed > 0 {
        line.push(Span::styled("  Closed ", muted));
        line.push(Span::raw(format!("{closed}, {won} with a gain")));
    }
    Line::from(line)
}

/// What 100 came to in the account and in the S&P 500, day by day.
fn grown(record: &Record, did: &Performance) -> Lines<'static> {
    let line = |days: &[(Ts, f64)], color, fill| {
        let start = days.first().map(|(first, _)| ((first - DAY) as f64, 0.0));
        let days = days.iter().map(|(ts, worth)| (*ts as f64, worth - 100.0));
        Series {
            points: start.into_iter().chain(days).collect(),
            color,
            fill,
        }
    };
    let own = if did.made() < 0.0 { FALL } else { RISE };
    let last = |days: &[(Ts, f64)]| days.last().map_or(0.0, |(_, worth)| *worth);
    let mut title = vec![Span::styled("━ this account", Style::new().fg(own))];
    if !did.index.is_empty() {
        title.push(Span::styled("  ━ S&P 500", Style::new().fg(MUTED)));
    }
    Lines {
        title: Some(Line::from(title)),
        series: vec![
            line(&did.grew, own, Fill::Under),
            line(&did.index, MUTED, Fill::None),
        ],
        marks: Vec::new(),
        label: &|value| format!("{value:+.1}%"),
        along: None,
        slot: 0,
        key: format!(
            "{} {} {:.3} {:.3}",
            record.account.number,
            did.grew.len(),
            last(&did.grew),
            last(&did.index)
        ),
    }
}

/// The months of an account in `currency`, the newest first.
fn months_table(currency: &str, did: &Performance) -> Table {
    use Constraint::{Length, Min};
    let columns = vec![
        (Cell::from("Month"), Length(8), 0),
        (right(format!("Made, {currency}")), Length(16), 1),
        (right("Return"), Length(10), 0),
        (right("S&P 500"), Length(10), 0),
        (right("Ahead"), Length(10), 0),
        // What's left, so that a wide pane doesn't pull them apart.
        (Cell::from(""), Min(0), 0),
    ];
    let rows = did.months.iter().rev().map(|month| {
        let made = format_price(month.made.to_f64(), places(currency));
        vec![
            Cell::from(fmt_date(month.start)[..7].to_owned()),
            colored(made, month.made.to_f64()),
            right(grew(Some(month.grew))),
            right(grew(month.index)),
            ahead(month.grew, month.index),
            Cell::from(""),
        ]
    });
    (columns, rows.collect())
}

/// By how many points a return is over the index's.
fn ahead(made: f64, index: Option<f64>) -> Cell<'static> {
    match index.map(|index| made - index) {
        Some(ahead) => colored(format!("{ahead:+.2}"), ahead),
        None => right("–"),
    }
}

fn records_table(all: &[(Record, Performance)]) -> Table {
    use Constraint::{Length, Min};
    let columns = vec![
        (Cell::from("Account"), Min(12), 0),
        (right("Opened"), Length(11), 3),
        (right("Ended"), Length(11), 4),
        (right("Days"), Length(6), 2),
        (right("Return"), Length(10), 0),
        (right("S&P 500"), Length(10), 1),
        (right("Ahead"), Length(10), 0),
        (right("Deepest fall"), Length(13), 2),
        (right("Closed"), Length(7), 5),
        (right("With a gain"), Length(12), 6),
    ];
    let rows = all.iter().map(|(record, did)| {
        let account = &record.account;
        let (closed, won) = record.closed;
        let share = match closed {
            0 => "–".to_owned(),
            _ => format!("{:.0}%", won as f64 / closed as f64 * 100.0),
        };
        vec![
            Cell::from(Line::from(vec![
                account.name.clone().into(),
                Span::styled(format!("  {}", account.currency), Style::new().fg(MUTED)),
                match account.verdict {
                    Some(Verdict::Won) => Span::styled("  challenge won", color(1.0)),
                    Some(_) => Span::styled("  challenge lost", color(-1.0)),
                    None => Span::default(),
                },
            ])),
            right(fmt_date(account.opened)),
            right(account.ended.map_or("open".to_owned(), fmt_date)),
            right(record.open_for().to_string()),
            right(grew(Some(did.made()))),
            right(grew(did.index_made())),
            ahead(did.made(), did.index_made()),
            right(grew(did.fall.map(|fall| fall.part))),
            right(closed.to_string()),
            right(share),
        ]
    });
    (columns, rows.collect())
}
