//! The order ticket: a market, what to buy or sell of it and at what price, and what that would do
//! to the account, worked out as it's typed by what the `buy` and `sell` commands run.

use std::collections::BTreeSet;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use quantika_broker::{
    AccountKind, Dealer, Kind, Ledger, Mark, Order, Product, Standing, World, amount_text,
    price_text, qty_text,
};
use quantika_core::time::{MINUTE, fmt_date, fmt_span, fmt_ts, now, weekday};
use quantika_core::{Money, Price, Qty, Side, Ts};
use quantika_run::account::{
    Level, Size, Wanted, at_expiry, close_out, exit, order_text, signed, waits_for,
};
use quantika_run::basket;
use quantika_run::prices::{Market, known_as};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Margin, Position, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Clear, Paragraph, Wrap};
use serde_json::{Value, json};

use super::account::{color, dot, qty_signed};
use super::whatsapp::wrap;
use super::{Action, Cmd, Shared, View, Words, hint};
use crate::accounts::Held;
use crate::form::{Field, Part};
use crate::modal::LineInput;
use crate::theme::{self, FALL, MUTED, RISE, Type};
use crate::ui;

const MARKET: usize = 0;
const SIDE: usize = 1;
const AS: usize = 2;
const TYPE: usize = 3;
const STOP: usize = 4;
const LIMIT: usize = 5;
const TRAIL: usize = 6;
const SIZE: usize = 7;
const LOSS: usize = 8;
const TARGET: usize = 9;
const UNTIL: usize = 10;

/// The fields' names, as a pane is saved and opened with them.
const NAMES: [&str; 11] = [
    "symbol", "side", "as", "type", "stop", "limit", "trail", "size", "sl", "tp", "until",
];
const TYPES: [&str; 5] = ["market", "limit", "stop", "stop limit", "trailing stop"];

/// How wide the labels and the fields are, and the least width that has room for notes after them.
const LABEL: u16 = 14;
const VALUE: u16 = 24;
const WIDE: u16 = 78;
/// How wide the buttons beside a price are.
const NUDGE: u16 = 3;
/// The least height that has room for a large price, and large buttons.
const TALL: u16 = 18;
/// How many to trade, a click away: of any market.
const OPENS: &str = "Open an account";
const SIZES: [&str; 5] = ["5%", "10%", "25%", "50%", "risk 1%"];

pub struct Ticket {
    /// The market it's for, once that's typed.
    symbol: String,
    fields: Vec<Field>,
    focus: usize,
    /// What a click does, and where.
    presses: Vec<(Press, Rect)>,
}

/// What a click in it does.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Press {
    /// Goes to a field.
    Go(usize),
    /// Picks a field's choice.
    Choose(usize, usize),
    /// Puts a price up, or down.
    Nudge(usize, bool),
    /// Fills in how many.
    Size(&'static str),
    /// Sends the order if that's the side it's for, or makes it that one's.
    Trade(Side),
    Open,
}

/// An order as it's filled in, and what it does.
struct Draft {
    product: Product,
    order: Order,
    world: World,
    after: Dealer,
    stands: Standing,
}

/// An order, or what's wrong and the field it's in.
type Drafted = Result<Draft, (usize, String)>;

impl Ticket {
    pub fn open(saved: &Value) -> Ticket {
        let price = |label, flag, hint| Field::text(label, Part::Option(flag), hint);
        let markets = "AAPL, EURUSD, ^GSPC, BTC-USD, binance:ETHUSDT";
        let mut fields = vec![
            Field::text("Market", Part::Rest, markets),
            Field::choice("Side", Part::Rest, vec!["buy", "sell"]),
            Field::choice("As", Part::Option("--as"), vec!["share"]),
            Field::choice("Type", Part::Rest, TYPES.to_vec()),
            price("Stop price", "--stop", "340, or 2%"),
            price("Limit price", "--limit", "340, or 2%"),
            price("Behind by", "--trail", "5, or 2%"),
            Field::text("Quantity", Part::Rest, "25 or risk 1%"),
            price("Stop loss", "--sl", "320, or 3%"),
            price("Take profit", "--tp", "380, 6% or 2R"),
            price("Good until", "--until", "cancelled"),
        ];
        for (field, name) in fields.iter_mut().zip(NAMES) {
            if let Some(value) = saved[name].as_str()
                && (name == "as" || field.can_be(value))
            {
                field.set(value);
            }
        }
        let symbol = known_as(fields[MARKET].value());
        Ticket {
            focus: if symbol.is_empty() { MARKET } else { SIZE },
            symbol,
            fields,
            presses: Vec::new(),
        }
    }

    /// The fields shown: those its type of order has.
    fn shown(&self) -> Vec<usize> {
        let kind = self.fields[TYPE].value();
        let has = |at: usize| match at {
            STOP => matches!(kind, "stop" | "stop limit"),
            LIMIT => matches!(kind, "limit" | "stop limit"),
            TRAIL => kind == "trailing stop",
            UNTIL => kind != "market",
            _ => true,
        };
        (0..self.fields.len()).filter(|at| has(*at)).collect()
    }

    /// The option that the field `at` is in the command, if it's one.
    fn flag(&self, at: usize) -> Option<&'static str> {
        match self.fields[at].part {
            Part::Option(flag) => Some(flag),
            _ => None,
        }
    }

    fn side(&self) -> Side {
        match self.fields[SIDE].value() {
            "sell" => Side::Sell,
            _ => Side::Buy,
        }
    }

    /// Goes to the field `at`. The market is looked up once it's typed.
    fn go(&mut self, at: usize) {
        let typed = known_as(self.fields[MARKET].value());
        if self.focus == MARKET && typed != self.symbol {
            self.symbol = typed;
            for at in [STOP, LIMIT, TRAIL, SIZE, LOSS, TARGET] {
                if !goes_with_any(self.fields[at].value()) {
                    self.fields[at].set("");
                }
            }
        }
        self.focus = at;
        // What's typed takes the place of what's there.
        let field = &mut self.fields[at];
        if field.choices.is_empty() {
            field.input = LineInput::selected(field.value());
        }
    }

    fn step(&mut self, by: usize) {
        let shown = self.shown();
        let now = shown.iter().position(|at| *at == self.focus);
        self.go(shown[(now.unwrap_or(0) + by) % shown.len()]);
    }

    fn edit(&mut self, key: KeyEvent, shared: &Shared) {
        self.fields[self.focus].on_key(key);
        self.wait_from_now(shared);
    }

    /// Starts a price to wait for from the one now, once its type of order is picked.
    fn wait_from_now(&mut self, shared: &Shared) {
        let quoted = shared.accounts.quoted(&self.symbol);
        let found = quoted.and_then(|quoted| quoted.found.as_ref());
        // Typing replaces it.
        if let (TYPE, Some(found)) = (self.focus, found) {
            let now = found.look.price.to_string();
            for at in [STOP, LIMIT] {
                if self.fields[at].value().is_empty() && self.shown().contains(&at) {
                    self.fields[at].input = LineInput::selected(&now);
                }
            }
        }
    }

    /// Whether it's of a basket, `basket:NAME`.
    fn basket(&self) -> bool {
        (self.symbol.split_once(':'))
            .is_some_and(|(venue, _)| venue.eq_ignore_ascii_case(basket::VENUE))
    }

    /// The command that sends it, for the account called `name`.
    fn words(&self, name: &str) -> Words {
        let mut words = vec![self.side().name().to_owned(), self.symbol.clone()];
        words.extend((self.fields[SIZE].value().split_whitespace()).map(str::to_owned));
        for at in self.shown() {
            let value = self.fields[at].value();
            if let Some(flag) = self.flag(at).filter(|_| !value.is_empty()) {
                words.extend([flag.to_owned(), value.to_owned()]);
            }
        }
        words.extend(["--account".to_owned(), name.to_owned()]);
        words
    }

    /// The order it is for `held`'s account, and what it would do. An error comes with the field
    /// it's in.
    fn draft(&self, held: &Held, world: &World, shared: &Shared) -> Drafted {
        let quoted = shared.accounts.quoted(&self.symbol);
        let found = quoted.and_then(|quoted| Some((quoted, quoted.found.as_ref()?)));
        let Some((quoted, found)) = found else {
            return Err((MARKET, String::new()));
        };
        for at in self.shown() {
            let value = self.fields[at].value();
            let wrong = match at {
                SIZE if value.is_empty() => Some(String::new()),
                SIZE => Size::parse(value).err(),
                STOP | LIMIT | TRAIL if value.is_empty() => {
                    Some(format!("a {} order needs one", self.fields[TYPE].value()))
                }
                STOP | LIMIT | TRAIL | LOSS | TARGET if !value.is_empty() => {
                    Level::parse(value).err()
                }
                _ => None,
            };
            if let Some(why) = wrong {
                return Err((at, why));
            }
        }
        let mut world = world.clone();
        let looked = world.now();
        for (symbol, look) in &quoted.looks {
            let mark = world.marks.0.entry(symbol.clone()).or_default();
            // The accounts' own can be newer.
            if look.at >= mark.look.at {
                *mark = Mark {
                    look: *look,
                    looked,
                    doubt: None,
                };
            }
        }
        let opens = found.turns(looked).filter(|_| !found.look.open);
        (world.opens).extend(opens.map(|at| (found.ways[0].symbol.clone(), at)));
        let words = self.words(held.name());
        let tried = Wanted::parse(self.side(), &words[1..], false)
            .and_then(|wanted| wanted.draft(found, &held.dealer, &world, "you"))
            .and_then(|(product, order)| {
                let tried = held.dealer.tried(&world, &product, &order);
                let (after, stands) = tried.map_err(|err| err.to_string())?;
                Ok((product, order, after, stands))
            });
        match tried {
            Ok((product, order, after, stands)) => Ok(Draft {
                product,
                order,
                world,
                after,
                stands,
            }),
            Err(why) => {
                let at = match () {
                    () if why.contains("stop loss goes") => LOSS,
                    () if why.contains("take profit goes") || why.contains("R is what") => TARGET,
                    () if why.contains("A stop to") => STOP,
                    () if why.contains("until") || why.contains("time is over") => UNTIL,
                    () if why.contains("pair") || why.contains("CFD:") => AS,
                    () => SIZE,
                };
                Err((at, why.replace(": --sl", "")))
            }
        }
    }

    fn submit(&mut self, shared: &Shared) -> Cmd {
        let Some((held, world)) = shared.accounts.current() else {
            return Cmd::OpenAccount;
        };
        // ponytail: a basket's orders aren't drafted here, a member at a time; the command
        // checks them, and says what's wrong.
        if self.basket() {
            // Each member is held in its usual way.
            let mut words = self.words(held.name());
            if let Some(at) = words.iter().position(|word| word == "--as") {
                words.drain(at..at + 2);
            }
            self.fields[SIZE].set("");
            self.focus = SIZE;
            return Cmd::Trade(String::new(), vec![words]);
        }
        match self.draft(held, world, shared) {
            Ok(draft) => {
                let mut words = self.words(held.name());
                // Of a future, the month that's shown.
                words[1] = draft.product.symbol;
                // Another needs its own quantity, so a second Enter doesn't send it twice.
                self.fields[SIZE].set("");
                self.focus = SIZE;
                Cmd::Trade(String::new(), vec![words])
            }
            Err((at, why)) => {
                self.go(at);
                let why = match why.is_empty() {
                    true if at == SIZE => "How many? 25, 5000 EUR, 10% or risk 1%".to_owned(),
                    true => "Which market? AAPL, EURUSD, BTC-USD…".to_owned(),
                    false => why,
                };
                Cmd::Say(why)
            }
        }
    }

    /// What's said beside the field `at` of the order it is.
    fn note(&self, at: usize, draft: &Draft, held: &Held) -> String {
        let Draft {
            product,
            order,
            world,
            ..
        } = draft;
        let (own, paid) = (held.currency(), product.pays_in());
        let last = world.marks.price(product).unwrap_or_default();
        let near = order.near().unwrap_or(last);
        let holds = held.dealer.book.position(product.id).qty;
        let qty = order.signed().unwrap_or(-holds);
        let ours = |amount: Money| world.marks.convert(amount, paid, own).unwrap_or_default();
        let price = |price| price_text(price, product.decimals);
        let part = |amount: Money| {
            let equity = held.stands.equity.to_f64();
            format!("{:.1}% of account", amount.abs().to_f64() / equity * 100.0)
        };
        let away = |level: Price| {
            let percent = (level.to_f64() / last.to_f64() - 1.0) * 100.0;
            let way = if percent < 0.0 { "under" } else { "over" };
            format!("{}, {:.2}% {way} the price", price(level), percent.abs())
        };
        // They're for all that's held by then.
        let all = draft.after.book.position(product.id).qty;
        let exit = |level: Price, verb: &str| {
            let made = ours(product.value(all, level) - product.value(all, near));
            format!(
                "{}, {verb} {}, {}",
                price(level),
                amount_text(made.abs(), own),
                part(made)
            )
        };
        match at {
            SIDE if self.side() == Side::Sell && holds.is_zero() => "sells short".to_owned(),
            AS if product.margin < 1_000_000 && held.dealer.account.kind != AccountKind::Cash => {
                format!("{:.0}:1", 1e6 / product.margin as f64)
            }
            STOP => order.stop.map(away).unwrap_or_default(),
            LIMIT => order.limit.map(away).unwrap_or_default(),
            TRAIL => order.trail.map_or(String::new(), |trail| {
                format!("{} behind its best price", price(trail))
            }),
            SIZE => {
                let value = product.value(qty, near).abs();
                let mut text = format!("{} = {}", qty_text(qty), amount_text(value, paid));
                if paid != own {
                    text += &format!(" = {}", amount_text(ours(value), own));
                }
                text
            }
            LOSS => (order.stop_loss).map_or(String::new(), |level| exit(level, "loses")),
            TARGET => (order.take_profit).map_or(String::new(), |level| exit(level, "makes")),
            UNTIL => (order.until).map_or(String::new(), |until| format!("{} UTC", fmt_ts(until))),
            _ => String::new(),
        }
    }

    /// The market's name and whether it trades, then its price.
    fn head(&self, found: &Market, draft: Option<&Draft>, clock: Option<Ts>) -> [Line<'static>; 3] {
        let product = draft.map_or(&found.ways[0], |draft| &draft.product);
        let price = found.look.price;
        let muted = Style::new().fg(MUTED);
        let mut name = vec![Span::styled(product.title(), Style::new().bold())];
        // An option's title says what it's on.
        if product.kind != Kind::Option {
            name.push(Span::styled(format!("  {}", product.name), muted));
        }
        let mut cost = vec![Span::styled(
            format!("{} ", price_text(price, product.decimals)),
            Style::new().bold(),
        )];
        cost.push(Span::styled(product.currency.clone(), muted));
        if let Some(close) = found.close {
            let change = (price.to_f64() / close.to_f64() - 1.0) * 100.0;
            cost.push(Span::styled(format!(" {change:+.2}%"), color(change)));
        }
        let state = match clock {
            Some(clock) => vec![Span::raw(format!(
                "at {} UTC: orders fill at the next price",
                fmt_ts(clock)
            ))],
            None => vec![dot(found.look.open), Span::raw(trades(found))],
        };
        let state = Line::from(state).style(muted);
        [Line::from(name), Line::from(cost), state]
    }

    /// Puts the price in the field `at` a step up, or down: from none, a percent away.
    fn nudge(&mut self, at: usize, up: bool, shared: &Shared) {
        let quoted = shared.accounts.quoted(&self.symbol);
        let Some(found) = quoted.and_then(|quoted| quoted.found.as_ref()) else {
            return;
        };
        let decimals = found.ways[0].decimals;
        let value = nudged(
            self.fields[at].value(),
            up,
            found.look.price.to_f64(),
            decimals,
        );
        self.fields[at].set(&value);
        self.focus = at;
    }

    /// Draws the fields from the top of `area`, and what the order would do under them.
    fn draw_fields(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        focused: bool,
        ready: Option<(&Held, &Drafted)>,
        rest: Vec<Line<'static>>,
    ) {
        let muted = Style::new().fg(MUTED);
        let wide = area.width >= WIDE;
        let right = area.width.saturating_sub(LABEL);
        // Each with how many rows it takes: a field, its choices, or what's said of it.
        let mut rows: Vec<(usize, u16, Vec<Line>)> = Vec::new();
        for at in self.shown() {
            let field = &self.fields[at];
            if at == SIDE || (at == AS && field.choices.len() < 2) {
                continue; // The large buttons are the sides.
            }
            let choices: Vec<&str> = field.choices.iter().map(String::as_str).collect();
            let height = match choices.is_empty() {
                true => 1,
                false => ui::chip_rows(&choices, right),
            };
            let (note, style) = match ready {
                Some((held, Ok(draft))) => (self.note(at, draft, held), muted),
                Some((_, Err((named, why)))) if *named == at => {
                    (why.clone(), Style::new().fg(FALL))
                }
                _ => (String::new(), muted),
            };
            let room = match wide && height == 1 && choices.is_empty() {
                true => area.width - LABEL - VALUE - 1,
                false => right,
            };
            let note = wrap(&note, room.into())
                .into_iter()
                .filter(|line| !line.is_empty());
            let note = note.map(|line| Line::styled(line, style)).collect();
            rows.push((at, height, note));
        }
        let beside = |at: usize| wide && self.fields[at].choices.is_empty();
        let tall = |(at, height, note): &(usize, u16, Vec<Line>)| match beside(*at) {
            true => (*height).max(note.len() as u16),
            false => height + note.len() as u16,
        };
        let all: u16 = rows.iter().map(tall).sum();
        // A row between them, and one of quantities, where there's room.
        let count = rows.len() as u16;
        let sizes = all < area.height;
        let gap = u16::from(all + 1 + count <= area.height);
        // What's said of one takes that row, for those under it to stay where they are.
        let height = |row: &(usize, u16, Vec<Line>)| {
            tall(row).max(row.1 + gap) + u16::from(sizes && row.0 == SIZE)
        };
        // The one typed in is in sight.
        let focus = rows.iter().position(|(at, ..)| *at == self.focus);
        let mut first = 0;
        if let Some(focus) = focus {
            while first < focus && rows[first..=focus].iter().map(height).sum::<u16>() > area.height
            {
                first += 1;
            }
        }
        let mut y = area.y;
        for row in &rows[first..] {
            let (at, chips, note) = (row.0, row.1, &row.2);
            let on = focused && at == self.focus;
            let line = Rect::new(area.x, y, area.width, 1).intersection(area);
            y += height(row);
            if line.is_empty() {
                break;
            }
            self.presses.push((Press::Go(at), line));
            let label = match on {
                true => Style::new().fg(theme::accent()).bold(),
                false => muted,
            };
            frame.render_widget(Line::styled(self.fields[at].label, label), line);
            let value = Rect {
                x: line.x + LABEL.min(line.width),
                width: right,
                ..line
            };
            if !self.fields[at].choices.is_empty() {
                let several = Rect {
                    height: chips,
                    ..value
                };
                let field = &self.fields[at];
                let titles: Vec<&str> = field.choices.iter().map(String::as_str).collect();
                let chosen = field.choices.iter().position(|one| one == field.value());
                let hits = ui::chips(frame, several.intersection(area), &titles, chosen);
                let picks = hits
                    .0
                    .into_iter()
                    .map(|(one, hit)| (Press::Choose(at, one), hit));
                self.presses.extend(picks);
            } else {
                let mut edge = Rect {
                    width: value.width.min(VALUE),
                    ..value
                };
                if [STOP, LIMIT, LOSS, TARGET].contains(&at) && edge.width > 4 * NUDGE {
                    let down = Rect {
                        width: NUDGE,
                        ..edge
                    };
                    let up = Rect {
                        x: edge.right() - NUDGE,
                        ..down
                    };
                    for (sign, spot) in [("−", down), ("+", up)] {
                        ui::button(frame, spot, Line::raw(sign), None);
                        self.presses.push((Press::Nudge(at, sign == "+"), spot));
                    }
                    edge = edge.inner(Margin::new(NUDGE, 0));
                }
                let inside = ui::field(frame, edge, on);
                self.fields[at].draw(frame, inside, on);
            }
            let mut said = match beside(at) {
                true => Rect {
                    x: value.x + VALUE + 1,
                    width: right.saturating_sub(VALUE + 1),
                    ..line
                },
                false => Rect {
                    y: line.y + chips,
                    ..value
                },
            };
            if sizes && at == SIZE {
                let under = Rect {
                    y: line.y + 1,
                    ..value
                };
                let chosen = SIZES
                    .iter()
                    .position(|one| *one == self.fields[SIZE].value());
                let hits = ui::chips(frame, under.intersection(area), &SIZES, chosen);
                let picks = hits
                    .0
                    .into_iter()
                    .map(|(one, hit)| (Press::Size(SIZES[one]), hit));
                self.presses.extend(picks);
                said.y += u16::from(!beside(at));
            }
            for line in note {
                let row = said.intersection(area);
                theme::typed(Type::SmallLeft, row);
                frame.render_widget(line, row);
                said.y += 1;
            }
        }
        let rest_at = Rect { y, ..area }.intersection(area);
        frame.render_widget(Paragraph::new(rest).wrap(Wrap { trim: false }), rest_at);
    }

    /// Draws what sells and what buys in `area`, the side the order is for lit, or with no account
    /// what opens one.
    fn draw_sides(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        focused: bool,
        ready: Option<Option<&Draft>>,
    ) {
        let half = Rect {
            width: area.width.saturating_sub(1) / 2,
            ..area
        };
        let other = Rect {
            x: area.right() - half.width,
            ..half
        };
        for (side, area, verb, color) in [
            (Side::Sell, half, "Sell", FALL),
            (Side::Buy, other, "Buy", RISE),
        ] {
            let on = self.side() == side;
            let draft = ready.flatten().filter(|_| on);
            let text = match draft {
                Some(draft) => {
                    let qty = draft.order.qty.map_or("all".to_owned(), qty_text);
                    format!("{verb} {qty} {}", draft.product.title())
                }
                None => verb.to_owned(),
            };
            let text = match on && focused && self.focus == SIDE {
                true => format!("‹ {text} ›"),
                false => text,
            };
            let label = match ready {
                None => Line::styled(text, MUTED),
                Some(_) if !on => Line::styled(text, color),
                Some(_) => Line::raw(text),
            };
            ui::button(frame, area, label, (on && ready.is_some()).then_some(color));
            if ready.is_some() {
                self.presses.push((Press::Trade(side), area));
            }
        }
    }
}

/// Whether a market trades, and till when or from when, as is known.
fn trades(found: &Market) -> String {
    let state = match (found.look.open, found.turns(now())) {
        (true, Some(end)) => format!(" Open, closes in {}", fmt_span(end - now())),
        (true, None) => " Open".to_owned(),
        (false, Some(start)) => format!(
            " Shut, should open {} {} UTC, in {}",
            weekday(start),
            &fmt_ts(start)[11..],
            fmt_span(start - now())
        ),
        (false, None) => " Shut".to_owned(),
    };
    match found.look.delay / MINUTE {
        0 => state,
        late => format!("{state} · {late} min late"),
    }
}

/// `value`, a level as it's typed, a step up or down: half a percent, half an R, or about a
/// thousandth of `price` in a round number.
fn nudged(value: &str, up: bool, price: f64, decimals: usize) -> String {
    let way = if up { 1.0 } else { -1.0 };
    let (number, unit) = match value.trim() {
        "" => ("0", "%"),
        text => text.split_at(text.trim_end_matches(['%', 'R', 'r', ' ']).len()),
    };
    let Ok(number) = number.replace(',', "").parse::<f64>() else {
        return value.to_owned();
    };
    if !unit.is_empty() {
        return format!("{}{}", (number + way * 0.5).max(0.5), unit.trim());
    }
    let about = price.abs() * 1e-3;
    let tenth = 10f64.powf(about.log10().floor());
    let step = [1.0, 2.0, 5.0, 10.0].map(|by| by * tenth).into_iter();
    let step = step.min_by(|a, b| (a - about).abs().total_cmp(&(b - about).abs()));
    let least = 10f64.powi(-(decimals as i32));
    let step = step.unwrap_or(least).max(least);
    let next = (number / step + way).round() * step;
    format!("{:.*}", decimals, next.max(least))
}

/// Whether what's typed goes with any market, as `risk 1%` does and a price doesn't.
fn goes_with_any(value: &str) -> bool {
    value.ends_with(['%', 'R', 'r'])
}

/// What the order changes of the account, a line each: as it is now, by how much, and after.
fn effect(draft: &Draft, held: &Held, width: u16) -> impl Iterator<Item = Line<'static>> {
    let own = held.currency();
    let money = |label: String, before: Money, after: Money, of: &str| {
        let bare = |text: String| text.trim_end_matches(of).trim_end().to_owned();
        let amount = |amount| bare(amount_text(amount, of));
        [
            label,
            amount(before),
            bare(signed(after - before, of)),
            amount(after),
        ]
    };
    let (before, after) = (&held.dealer.book, &draft.after.book);
    let currencies: BTreeSet<&str> = (after.of(Ledger::Cash).chain(before.of(Ledger::Cash)))
        .map(|(_, currency, _)| currency)
        .collect();
    let heads = ["", "Now", "This order", "After"].map(str::to_owned);
    let mut rows = vec![heads];
    for one in currencies {
        let (had, has) = (before.cash(one), after.cash(one));
        if had != has {
            rows.push(money(format!("Cash, {one}"), had, has, one));
        }
    }
    let (was, is) = (&held.stands, &draft.stands);
    if held.dealer.account.kind != AccountKind::Cash {
        rows.push(money(format!("Margin used, {own}"), was.used, is.used, own));
    }
    rows.push(money(
        format!("Available, {own}"),
        was.free(),
        is.free(),
        own,
    ));
    let id = draft.product.id;
    let (was, is) = (before.position(id).qty, after.position(id).qty);
    let plus = if is > was { "+" } else { "" };
    let more = format!("{plus}{}", qty_signed(is - was));
    let title = "Position".to_owned();
    rows.push([title, qty_signed(was), more, qty_signed(is)]);

    // Where three columns don't fit, what the order changes shows by what it was and what it is.
    let room = usize::from(width).saturating_sub(20);
    let (all, column) = match room / 3 {
        0..12 => (false, room / 2),
        wide => (true, wide.min(16)),
    };
    rows.into_iter()
        .enumerate()
        .map(move |(at, [label, now, more, then])| {
            let style = match at {
                0 => Style::new().fg(MUTED),
                _ => Style::new(),
            };
            let more = if all {
                format!("{more:>column$}")
            } else {
                String::new()
            };
            Line::from(vec![
                Span::styled(format!("  {label:<18.18}"), Style::new().fg(MUTED)),
                Span::styled(format!("{now:>column$}{more}{then:>column$}"), style),
            ])
        })
}

/// What there is to know before it's sent, in words.
fn says(draft: &Draft, held: &Held, funding: Option<(f64, f64)>) -> Vec<String> {
    let Draft {
        product,
        order,
        world,
        after,
        ..
    } = draft;
    let paid = product.pays_in();
    let mark = world
        .marks
        .0
        .get(&product.symbol)
        .copied()
        .unwrap_or_default();
    let what = order_text(order, product);
    let when = match (order.waits(), mark.is_live(order.placed)) {
        (false, true) => "Fills at once, at the price as you send it".to_owned(),
        _ => waits_for(order, product, world),
    };
    let mut lines = vec![format!(
        "{}{}. {when}. Commission 0.00.",
        what[..1].to_uppercase(),
        &what[1..]
    )];
    let (had, has) = (held.dealer.book.cash(paid), after.book.cash(paid));
    if has < Money::ZERO && has < had {
        lines.push(format!(
            "{} is borrowed, at its central bank's rate, till you convert some to {paid}.",
            amount_text(-has, paid)
        ));
    }
    let one = product.value(Qty::from_f64(1.0), mark.look.price);
    let one = format!("One is worth {}.", amount_text(one, paid));
    match (product.kind, product.last_day().map(fmt_date)) {
        (Kind::Outcome, _) => {
            let (yes, no) = (mark.look.price.to_f64(), 100.0 - mark.look.price.to_f64());
            lines.push(match order.side {
                Side::Buy => {
                    format!("Each costs {yes:.2} cents and pays 100 if that's how it ends.")
                }
                Side::Sell => format!(
                    "Sold without having it, each ties up {no:.2} cents and makes {yes:.2} if that \
                     isn't how it ends."
                ),
            });
        }
        (Kind::Option, Some(day)) => {
            let qty = after.book.position(product.id).qty;
            let ends = at_expiry(&held.dealer.account, product, qty);
            lines.push(format!("{one} It ends on {day}: {ends}."));
        }
        (Kind::Future, Some(day)) => lines.push(format!(
            "{one} What it makes is paid every night, till it expires on {day}."
        )),
        (_, Some(_)) => {
            lines.push("It moves to the next month by itself, at both months' prices.".to_owned());
        }
        _ => {}
    }
    let least = (held.challenge).map(|goes| goes.least(held.stands.equity));
    if let Some(price) = close_out(after, world, product, least) {
        let market = product.underlying.as_ref().unwrap_or(&product.symbol);
        lines.push(format!(
            "If {market} gets to {price}, {}.",
            match least {
                Some(_) => "the challenge is lost",
                None => "your margin runs out and it's closed",
            }
        ));
    }
    if let Some((rate, hours)) = funding {
        let (pays, gets) = match rate < 0.0 {
            true => ("shorts", "longs"),
            false => ("longs", "shorts"),
        };
        lines.push(format!(
            "Funding: {pays} last paid {gets} {:.4}% of it for {hours} h.",
            rate.abs() * 100.0
        ));
    }
    let replaces = |stop: bool, new: Option<Price>| {
        new.is_some() && exit(&held.dealer, product.id, stop).is_some()
    };
    if replaces(true, order.stop_loss) || replaces(false, order.take_profit) {
        lines.push("Its stop loss and target take the place of the position's.".to_owned());
    }
    lines
}

impl View for Ticket {
    fn key(&self) -> &'static str {
        "ticket"
    }

    fn title(&self, shared: &Shared) -> String {
        let account = shared.accounts.current();
        let account = account.map_or(String::new(), |(held, _)| format!(", {}", held.name()));
        match self.symbol.as_str() {
            "" => format!("Order{account}"),
            symbol => format!("Order: {symbol}{account}"),
        }
    }

    fn actions(&self) -> &'static [Action] {
        &[
            ("Enter Send", KeyCode::Enter),
            ("Tab Next", KeyCode::Tab),
            ("Esc Clear", KeyCode::Esc),
        ]
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, focused: bool, shared: &mut Shared) {
        self.presses.clear();
        let current = shared.accounts.current();
        if current.is_none() && shared.accounts.is_reading() {
            return hint(frame, area, "Reading your accounts…");
        }
        let quoted = shared.accounts.quoted(&self.symbol);
        let found = quoted.and_then(|quoted| quoted.found.as_ref());
        if let Some(found) = found {
            // The ways to hold it are known once it is.
            let ways: Vec<&str> = found.ways.iter().map(|one| one.kind.name()).collect();
            let field = &mut self.fields[AS];
            if field.choices != ways {
                let had = field.value().to_owned();
                let cash =
                    current.is_some_and(|(held, _)| held.dealer.account.kind == AccountKind::Cash);
                let usual = found.ways.iter().find(|one| !cash || one.kind.owned());
                let usual = usual.map_or(ways[0], |one| one.kind.name());
                field.set(ways.iter().find(|one| **one == had).unwrap_or(&usual));
                field.choices = ways.into_iter().map(str::to_owned).collect();
            }
        }
        let account = current.map(|(held, world)| (held, self.draft(held, world, shared)));
        let ready = account.as_ref().map(|(held, draft)| (*held, draft));
        let draft = ready.and_then(|(_, draft)| draft.as_ref().ok());

        let muted = Style::new().fg(MUTED);
        let tall = area.height >= TALL;
        let why = quoted.and_then(|quoted| quoted.why.clone());
        let clock = current.and_then(|(_, world)| world.clock);
        let one = |line: Line<'static>| [line, Line::default(), Line::default()];
        let [name, price, state] = match (found, why) {
            (Some(found), _) => self.head(found, draft, clock),
            (None, _) if self.basket() => one(Line::styled(
                "A basket: an order for each member, in its weight, at the price now",
                muted,
            )),
            (None, Some(why)) => one(Line::styled(why, Style::new().fg(FALL))),
            (None, None) if self.symbol.is_empty() => one(Line::styled("Which market?", muted)),
            (None, None) => one(Line::styled(format!("Looking for {}…", self.symbol), muted)),
        };
        // Its price is large where there's room, and what trades it always shows.
        let [title, cost, said, _, fields, _, sides] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(if tall { 2 } else { 1 }),
            Constraint::Length(u16::from(tall)),
            Constraint::Length(u16::from(tall)),
            Constraint::Fill(1),
            Constraint::Length(u16::from(tall)),
            Constraint::Length(if tall { 3 } else { 1 }),
        ])
        .areas(area);
        frame.render_widget(name, title);
        ui::big(frame, cost, price);
        theme::typed(Type::SmallLeft, said);
        frame.render_widget(state, said);
        let mut rest = Vec::new();
        if let (Some((held, _)), Some(draft)) = (ready, draft) {
            rest.extend(effect(draft, held, area.width));
            rest.push(Line::default());
            let funding = found.and_then(|found| found.funding);
            let words = says(draft, held, funding).into_iter();
            rest.extend(words.map(|line| Line::styled(line, muted)));
        }
        self.draw_fields(frame, fields, focused && ready.is_some(), ready, rest);
        match ready {
            Some(_) => self.draw_sides(frame, sides, focused, Some(draft)),
            None => {
                // The sides over what opens one, in a row's place if there's only that.
                let above = Rect {
                    y: sides.y.saturating_sub(4),
                    ..sides
                };
                if tall {
                    frame.render_widget(Clear, above);
                    self.draw_sides(frame, above, false, None);
                }
                ui::button(frame, sides, Line::raw(OPENS), Some(theme::accent()));
                self.presses.push((Press::Open, sides));
            }
        }
    }

    fn on_key(&mut self, key: KeyEvent, shared: &mut Shared) -> Cmd {
        match key.code {
            KeyCode::Enter if self.focus == MARKET && !self.fields[MARKET].value().is_empty() => {
                self.go(SIZE)
            }
            KeyCode::Enter => return self.submit(shared),
            KeyCode::Tab | KeyCode::Down => self.step(1),
            KeyCode::BackTab | KeyCode::Up => self.step(self.shown().len() - 1),
            KeyCode::Esc => *self = Ticket::open(&json!({ "symbol": self.symbol })),
            _ if key.modifiers.contains(KeyModifiers::ALT) => {}
            _ => self.edit(key, shared),
        }
        Cmd::None
    }

    fn on_mouse(&mut self, event: MouseEvent, shared: &mut Shared) -> Cmd {
        if event.kind != MouseEventKind::Down(MouseButton::Left) {
            return Cmd::None;
        }
        let at = Position::new(event.column, event.row);
        // A button is drawn over its field's row.
        let pressed = self
            .presses
            .iter()
            .rev()
            .find(|(_, area)| area.contains(at));
        match pressed.map(|(press, _)| *press) {
            Some(Press::Go(at)) => self.go(at),
            Some(Press::Choose(at, one)) => {
                let choice = self.fields[at].choices[one].clone();
                self.go(at);
                self.fields[at].set(&choice);
                self.wait_from_now(shared);
            }
            Some(Press::Nudge(at, up)) => self.nudge(at, up, shared),
            Some(Press::Size(size)) => {
                self.go(SIZE);
                self.fields[SIZE].set(size);
            }
            Some(Press::Trade(side)) if side == self.side() => return self.submit(shared),
            Some(Press::Trade(side)) => self.fields[SIDE].set(side.name()),
            Some(Press::Open) => return Cmd::OpenAccount,
            None => {}
        }
        Cmd::None
    }

    fn on_paste(&mut self, text: &str, _: &mut Shared) {
        if self.fields[self.focus].choices.is_empty() {
            self.fields[self.focus].input.insert(text);
        }
    }

    fn tend(&mut self, shared: &mut Shared) -> bool {
        if self.symbol.is_empty() || shared.offline || shared.accounts.is_reading() {
            return false;
        }
        let size = Size::parse(self.fields[SIZE].value()).ok();
        let worth = size.as_ref().and_then(Size::currency);
        let own = shared.accounts.current().map(|(held, _)| held.currency());
        let currencies = [own, worth.filter(|one| one.len() == 3)];
        let currencies = currencies.into_iter().flatten().map(str::to_owned);
        let (currencies, tx) = (currencies.collect(), shared.tx.clone());
        shared.accounts.quote(&self.symbol, currencies, &tx);
        false
    }

    /// The market, and of the rest what goes with any: `risk 1%` does, and a price doesn't.
    fn saved(&self, _: &Shared) -> Value {
        let mut saved = json!({ "symbol": self.symbol });
        for at in [SIZE, LOSS, TARGET] {
            let value = self.fields[at].value();
            if goes_with_any(value) {
                saved[NAMES[at]] = json!(value);
            }
        }
        saved
    }

    fn shows(&self, saved: &Value) -> bool {
        // One that's filled in for the user is another.
        (saved["symbol"].is_null() || saved["symbol"] == self.symbol.as_str())
            && NAMES[1..].iter().all(|name| saved[*name].is_null())
    }
}

#[cfg(test)]
mod tests {
    use super::nudged;

    #[test]
    fn a_step_is_half_a_percent_or_a_round_part_of_the_price() {
        let up = |value: &str, price: f64, decimals| nudged(value, true, price, decimals);
        assert_eq!(up("", 344.0, 2), "0.5%");
        assert_eq!(up("3%", 344.0, 2), "3.5%");
        assert_eq!(nudged("2R", false, 344.0, 2), "1.5R");
        assert_eq!(nudged("0.5%", false, 344.0, 2), "0.5%", "it stays away");
        assert_eq!(up("344", 344.0, 2), "344.20");
        assert_eq!(up("1.0704", 1.0704, 4), "1.0710");
        assert_eq!(up("87,000", 87_000.0, 2), "87100.00");
        assert_eq!(nudged("0.00001", false, 0.00002, 8), "0.00000998");
        assert_eq!(up("what", 344.0, 2), "what");
    }
}
