//! The order ticket: a market, what to buy or sell of it and at what price, and what that would do
//! to the account, worked out as it's typed by what the `buy` and `sell` commands run.

use std::collections::BTreeSet;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use quantika_broker::{
    AccountKind, Dealer, Kind, Ledger, Mark, Order, Product, Standing, World, amount_text,
    price_text, qty_text,
};
use quantika_core::time::{HOUR, MINUTE, fmt_date, fmt_ts, now};
use quantika_core::{Money, Price, Qty, Side, Ts};
use quantika_run::account::{
    Level, Size, Wanted, at_expiry, close_out, exit, order_text, signed, waits_for,
};
use quantika_run::basket;
use quantika_run::prices::Market;
use quantika_run::world::weekday;
use ratatui::Frame;
use ratatui::layout::{Position, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Wrap};
use serde_json::{Value, json};

use super::account::{color, dot, qty_signed};
use super::whatsapp::wrap;
use super::{Action, Cmd, Shared, View, Words, hint};
use crate::accounts::Held;
use crate::form::{Field, Part};
use crate::modal::LineInput;
use crate::term::button_style;
use crate::theme::{self, FALL, MUTED, RISE};
use crate::ui::TabHits;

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

/// How wide the labels and the values are, and the least width that has room for notes after them.
const LABEL: u16 = 15;
const VALUE: u16 = 20;
const WIDE: u16 = 74;

pub struct Ticket {
    /// The market it's for, once that's typed.
    symbol: String,
    fields: Vec<Field>,
    focus: usize,
    /// Where its fields are, and what sends it.
    hits: TabHits,
    send: Rect,
}

/// An order as it's filled in, and what it does.
struct Draft {
    product: Product,
    order: Order,
    world: World,
    after: Dealer,
    stands: Standing,
}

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
        let symbol = fields[MARKET].value().to_owned();
        Ticket {
            focus: if symbol.is_empty() { MARKET } else { SIZE },
            symbol,
            fields,
            hits: TabHits::default(),
            send: Rect::default(),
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
        let typed = self.fields[MARKET].value();
        if self.focus == MARKET && typed != self.symbol {
            self.symbol = typed.to_owned();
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
        let quoted = shared.accounts.quoted(&self.symbol);
        let found = quoted.and_then(|quoted| quoted.found.as_ref());
        // A price to wait for starts from the one now, which typing replaces.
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
    fn draft(&self, held: &Held, world: &World, shared: &Shared) -> Result<Draft, (usize, String)> {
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
            format!(
                "{:.1}% of the account",
                amount.abs().to_f64() / equity * 100.0
            )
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

    /// The market's line: its name, its price, and whether it trades.
    fn head(&self, found: &Market, draft: Option<&Draft>, clock: Option<Ts>) -> Line<'static> {
        let product = draft.map_or(&found.ways[0], |draft| &draft.product);
        let price = found.look.price;
        let mut spans = vec![
            Span::styled(product.title(), Style::new().add_modifier(Modifier::BOLD)),
            // An option's says what it's on, and its price has no room after another name.
            Span::styled(
                match product.kind {
                    Kind::Option => "  ".to_owned(),
                    _ => format!("  {}  ", product.name),
                },
                Style::new().fg(MUTED),
            ),
            Span::raw(format!(
                "{} {}",
                price_text(price, product.decimals),
                product.currency
            )),
        ];
        if let Some(close) = found.close {
            let change = (price.to_f64() / close.to_f64() - 1.0) * 100.0;
            spans.push(Span::styled(format!(" {change:+.2}%"), color(change)));
        }
        if let Some(clock) = clock {
            let state = format!("  at {} UTC: orders fill at the next price", fmt_ts(clock));
            spans.push(Span::styled(state, Style::new().fg(MUTED)));
            return Line::from(spans);
        }
        spans.extend([Span::raw("  "), dot(found.look.open)]);
        let turns = found.turns(now());
        let state = match (found.look.open, turns) {
            (true, Some(end)) => format!("closes in {}", span(end - now())),
            (true, None) => "open".to_owned(),
            (false, Some(start)) => format!(
                "shut, expected to open {} {} UTC, in {}",
                weekday(start),
                &fmt_ts(start)[11..],
                span(start - now())
            ),
            (false, None) => "shut".to_owned(),
        };
        let late = match found.look.delay / MINUTE {
            0 => String::new(),
            late => format!(", prices {late} min late"),
        };
        spans.push(Span::styled(state + &late, Style::new().fg(MUTED)));
        Line::from(spans)
    }
}

/// Whether what's typed goes with any market, as `risk 1%` does and a price doesn't.
fn goes_with_any(value: &str) -> bool {
    value.ends_with(['%', 'R', 'r'])
}

/// How long `ts` is: `5 h 55 min`.
fn span(ts: Ts) -> String {
    match (ts / HOUR, ts % HOUR / MINUTE) {
        (0, minutes) => format!("{minutes} min"),
        (hours @ ..48, minutes) => format!("{hours} h {minutes} min"),
        (hours, _) => format!("{} days", hours / 24),
    }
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
        _ => waits_for(order, &mark, order.placed, world.clock.is_some()),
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
        (self.hits, self.send) = (TabHits::default(), Rect::default());
        let Some((held, world)) = shared.accounts.current() else {
            let text = match shared.accounts.is_reading() {
                true => "Reading your accounts…",
                false => {
                    "Trade every market with virtual money, at its real prices.\n\nEnter opens an \
                     account."
                }
            };
            return hint(frame, area, text);
        };
        let quoted = shared.accounts.quoted(&self.symbol);
        let found = quoted.and_then(|quoted| quoted.found.as_ref());
        if let Some(found) = found {
            // The ways to hold it are known once it is.
            let ways: Vec<&str> = found.ways.iter().map(|one| one.kind.name()).collect();
            let field = &mut self.fields[AS];
            if field.choices != ways {
                let had = field.value().to_owned();
                let cash = held.dealer.account.kind == AccountKind::Cash;
                let usual = found.ways.iter().find(|one| !cash || one.kind.owned());
                let usual = usual.map_or(ways[0], |one| one.kind.name());
                field.set(ways.iter().find(|one| **one == had).unwrap_or(&usual));
                field.choices = ways.into_iter().map(str::to_owned).collect();
            }
        }
        let draft = self.draft(held, world, shared);

        let muted = Style::new().fg(MUTED);
        let accent = (Style::new().fg(theme::accent())).add_modifier(Modifier::BOLD);
        let head = match (found, quoted.and_then(|quoted| quoted.why.clone())) {
            (Some(found), _) => self.head(found, draft.as_ref().ok(), world.clock),
            (None, _) if self.basket() => Line::styled(
                "A basket: an order for each member, in its weight, at the price now",
                muted,
            ),
            (None, Some(why)) => Line::styled(why, Style::new().fg(FALL)),
            (None, None) if self.symbol.is_empty() => Line::styled("Which market?", muted),
            (None, None) => Line::styled(format!("Looking for {}…", self.symbol), muted),
        };
        // A field takes two lines where its note doesn't fit beside it.
        let wide = area.width >= WIDE;
        let mut lines = vec![(None, head), (None, Line::default())];
        for at in self.shown() {
            let on = focused && at == self.focus;
            let (marker, style) = if on { ("› ", accent) } else { ("  ", muted) };
            let label = Span::styled(format!("{marker}{}", self.fields[at].label), style);
            let (note, style) = match &draft {
                Ok(draft) => (self.note(at, draft, held), muted),
                Err((named, why)) if *named == at => (why.clone(), Style::new().fg(FALL)),
                Err(_) => (String::new(), muted),
            };
            let gap = " ".repeat(usize::from(LABEL + VALUE).saturating_sub(label.width()));
            if wide {
                let line = Line::from(vec![label, gap.into(), Span::styled(note, style)]);
                lines.push((Some(at), line));
                continue;
            }
            lines.push((Some(at), Line::from(label)));
            if !note.is_empty() {
                let under = wrap(&note, usize::from(area.width).saturating_sub(4)).into_iter();
                lines.extend(under.map(|text| (None, Line::styled(format!("    {text}"), style))));
            }
        }
        if let Ok(draft) = &draft {
            lines.push((None, Line::default()));
            lines.extend(effect(draft, held, area.width).map(|line| (None, line)));
        }
        let mut hits = Vec::new();
        let mut y = area.y;
        for (at, line) in lines {
            let row = Rect::new(area.x, y, area.width, 1).intersection(area);
            frame.render_widget(line, row);
            if let Some(at) = at {
                let value = Rect {
                    x: row.x + LABEL,
                    width: (row.width.saturating_sub(LABEL)).min(VALUE - 1),
                    ..row
                };
                let on = focused && at == self.focus;
                self.fields[at].draw(frame, value.intersection(row), on);
                hits.push((at, row));
            }
            y += 1;
        }
        self.hits = TabHits(hits);
        let Ok(draft) = &draft else {
            return;
        };
        let (side, qty) = (
            self.side(),
            draft.order.qty.map_or("all".to_owned(), qty_text),
        );
        let title = draft.product.title();
        let verb = if side == Side::Buy { "Buy" } else { "Sell" };
        let text = format!("  Enter  {verb} {qty} {title}  ");
        let button = Rect {
            y: y + 1,
            width: text.chars().count() as u16,
            height: 1,
            ..area
        };
        self.send = button.intersection(area);
        let color = if side == Side::Buy { RISE } else { FALL };
        frame.render_widget(Line::styled(text, button_style().bg(color)), self.send);
        let rest = Rect { y: y + 3, ..area };
        let funding = found.and_then(|found| found.funding);
        let text = Paragraph::new(says(draft, held, funding).join("\n")).style(muted);
        frame.render_widget(text.wrap(Wrap { trim: true }), rest.intersection(area));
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
        if self.send.contains(at) {
            return self.submit(shared);
        }
        if let Some(field) = self.hits.at(event.column, event.row) {
            if field == self.focus && !self.fields[field].choices.is_empty() {
                self.edit(KeyCode::Right.into(), shared);
            }
            self.go(field);
        }
        Cmd::None
    }

    fn on_paste(&mut self, text: &str, _: &mut Shared) {
        if self.fields[self.focus].choices.is_empty() {
            self.fields[self.focus].input.insert(text);
        }
    }

    fn tend(&mut self, shared: &mut Shared) -> bool {
        let Some((held, _)) = shared.accounts.current() else {
            return false;
        };
        if self.symbol.is_empty() || shared.offline {
            return false;
        }
        let size = Size::parse(self.fields[SIZE].value()).ok();
        let worth = size.as_ref().and_then(Size::currency);
        let currencies = [Some(held.currency()), worth.filter(|one| one.len() == 3)];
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
