//! The broker's side of an account: what its orders do as prices move, what its positions earn
//! and cost, and what's closed for it once its margin runs out.

use std::collections::{BTreeSet, HashMap};

use quantika_core::num::SCALE;
use quantika_core::time::{DAY, HOUR, MINUTE, fmt_date, now};
use quantika_core::{Bar, Money, Price, Qty, Side, Ts};
use quantika_data::yahoo::Action;

use crate::book::rounded;
use crate::prices::point;
use crate::{
    Account, AccountKind, Book, CURRENCIES, Day, Entry, Kind, Ledger, Look, Marks, Order, Product,
    Result, Standing, Status, Store, Verdict, What, Worst, amount_text, is_dollar_coin, margin,
    qty_text,
};

/// What a challenge has to make to be won, a part of what it began with, and what loses it: that
/// much in a day, which starts at 00:00 UTC, or in all. What's open counts as it is now.
pub const GOAL: f64 = 0.1;
pub const MOST_IN_A_DAY: f64 = 0.05;
pub const MOST_IN_ALL: f64 = 0.1;

/// How a challenge goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Challenge {
    /// What it has yet to make. With that made, it's won once nothing is held.
    pub to_go: Money,
    /// What it may lose yet, today and in all.
    pub today: Money,
    pub in_all: Money,
}

impl Challenge {
    /// What the account that's worth `equity` now must stay over.
    pub fn least(&self, equity: Money) -> Money {
        equity - self.today.min(self.in_all)
    }
}

/// What's the same for every account.
#[derive(Clone, Debug, Default)]
pub struct World {
    pub products: HashMap<i64, Product>,
    pub marks: Marks,
    /// Each central bank's rate, in percent a year, by its currency.
    pub rates: HashMap<String, f64>,
    /// When the markets that are shut open next, by their symbols, of those that's known of.
    pub opens: HashMap<String, Ts>,
    /// When it is, if that's in the past.
    pub clock: Option<Ts>,
}

impl World {
    /// The time it is in it.
    pub fn now(&self) -> Ts {
        self.clock.unwrap_or_else(now)
    }

    pub fn product(&self, id: i64) -> Result<&Product> {
        Ok((self.products.get(&id)).ok_or_else(|| format!("there's no product {id}"))?)
    }
}

/// Something that happened in the world, at a time.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// What a market did from the bar's time to the event's.
    Bar(String, Bar),
    /// A dividend on a share, or its split, as its market opened.
    Action(String, Action),
    /// What the longs of a perpetual pay its shorts, a part of its value.
    Funding(String, f64),
    /// A contract is over, and one is worth this: an option on a coin that expired, or an answer
    /// to a question that's decided.
    End(String, Price),
    /// Midnight, UTC, when interest is paid.
    Night,
}

/// The latest that a market's prices come, in the word of those that say how late they are. Past
/// that, what hasn't been heard of didn't happen.
const LATE: Ts = 20 * MINUTE;

/// More than every market is worth together: sums of more don't fit what they're worked out in.
pub(crate) const MOST: f64 = 1e15;

/// An account, with what its entries add up to.
#[derive(Clone, Debug)]
pub struct Dealer {
    pub account: Account,
    pub book: Book,
    /// Those that wait, the oldest first.
    pub orders: Vec<Order>,
    /// The last entry that's in the book.
    pub(crate) last: i64,
    /// The least it was worth since that was last noted.
    low: Option<Money>,
}

/// Gives what there is in the currencies `from`, one after another, for the `short` of `to`: the
/// entries that do.
fn exchange(
    world: &World,
    at: (Ts, &str),
    from: &[(String, Money)],
    (to, mut short): (&str, Money),
) -> Result<Vec<Entry>> {
    let mut entries = Vec::new();
    for (one, has) in from.iter().filter(|(_, has)| *has > Money::ZERO) {
        if short <= Money::ZERO {
            break;
        }
        let worth = world.marks.convert(*has, one, to)?;
        let (given, taken) = match worth > short {
            true => (world.marks.convert(short, to, one)?, short),
            false => (*has, worth),
        };
        let entry = Entry::conversion(at, (one, given), (to, taken));
        if !entry.postings.is_empty() {
            entries.push(entry);
        }
        short -= taken;
    }
    Ok(entries)
}

impl Dealer {
    /// The contract that it has something in already of the future `market`, as `ES=F` is: that's
    /// the one meant, rather than the most traded.
    pub fn contract<'a>(&self, world: &'a World, market: &str) -> Option<&'a Product> {
        let held = self.book.positions().map(|(id, _)| id);
        let ordered = self.orders.iter().map(|order| order.product);
        let mut products = held.chain(ordered).filter_map(|id| world.products.get(&id));
        products.find(|one| one.symbol != market && one.market() == market)
    }

    pub(crate) fn new(account: Account) -> Dealer {
        Dealer {
            account,
            book: Book::default(),
            orders: Vec::new(),
            last: 0,
            low: None,
        }
    }

    /// Reads what others did since it was last read.
    pub(crate) fn refresh(&mut self, store: &Store) -> Result<()> {
        for (id, entry) in store.entries(self.account.id, self.last)? {
            self.book.apply(&entry)?;
            self.last = id;
        }
        self.orders = store.orders(self.account.id, false)?;
        Ok(())
    }

    fn is_cash(&self) -> bool {
        self.account.kind == AccountKind::Cash
    }

    /// What it's worth at the prices now, and what of that is tied up.
    pub fn standing(&self, world: &World) -> Result<Standing> {
        let World {
            products, marks, ..
        } = world;
        let currency = &self.account.currency;
        let mut now = margin::standing(currency, self.is_cash(), &self.book, products, marks)?;
        for order in self.orders.iter().filter(|order| !order.reduce) {
            let product = world.product(order.product)?;
            let price = match order.near() {
                Some(price) => price,
                None => marks.price(product)?,
            };
            let qty = order.signed().unwrap_or_default();
            now.reserved += self.extra(world, product, qty, price)?;
        }
        Ok(now)
    }

    /// The nearest price at which the margin would run out, or the account be worth no more than
    /// `least`, if nothing else moved but what `product` follows, and the market that price is of:
    /// an option's is what it's on.
    ///
    /// ponytail: between a hundredth of its price and ten times it. With options it's looked for in
    /// steps of 3%, which miss a gap narrower than that.
    pub fn closes_at(
        &self,
        world: &World,
        product: i64,
        least: Option<Money>,
    ) -> Option<(String, Price)> {
        let one = world.products.get(&product)?;
        let market = one.underlying.as_ref().unwrap_or(&one.symbol);
        let was = world.marks.0.get(market)?.look;
        let options: Vec<(&Product, Price)> = (self.book.positions())
            .filter_map(|(id, _)| world.products.get(&id))
            .filter(|one| one.underlying.as_ref() == Some(market))
            .filter_map(|one| Some((one, world.marks.price(one).ok()?)))
            .collect();
        let (currency, whole) = (&self.account.currency, self.is_cash());
        let mut marks = world.marks.clone();
        let at = |part: f64| Price::from_f64(was.price.to_f64() * part);
        let mut is_out = |part: f64| {
            let now = Look {
                price: at(part),
                ..was
            };
            marks.put(market, now.price);
            for (option, price) in &options {
                let price = margin::followed(option, *price, was, now).unwrap_or(*price);
                marks.put(&option.symbol, price);
            }
            let stands = margin::standing(currency, whole, &self.book, &world.products, &marks);
            stands.is_ok_and(|now| {
                let out = now.level().is_some_and(|level| level < margin::CLOSE_OUT);
                out || least.is_some_and(|least| now.equity <= least)
            })
        };
        // An answer pays a dollar at most.
        let most = match one.kind {
            Kind::Outcome => 100.0 / was.price.to_f64(),
            _ => 10.0,
        };
        let mut edge = |step: f64| {
            let (mut near, mut far) = (1.0, step);
            while !is_out(far) {
                (near, far) = (far, far * step);
                if !(0.01..=most).contains(&far) {
                    return None;
                }
            }
            for _ in 0..30 {
                let middle = (near + far) / 2.0;
                match is_out(middle) {
                    true => far = middle,
                    false => near = middle,
                }
            }
            Some(far)
        };
        // Without options it only gets worse on the way.
        let (down, up) = match options.is_empty() {
            true => (0.01, most),
            false => (1.0 / 1.03, 1.03),
        };
        let edges = [edge(down), edge(up)].into_iter().flatten();
        let nearest = edges.min_by(|a, b| (a - 1.0).abs().total_cmp(&(b - 1.0).abs()))?;
        Some((market.clone(), at(nearest)))
    }

    /// Whether what `product` ties up is counted together with the options on the same thing, or
    /// isn't a part of what it's worth.
    fn is_hedged(&self, world: &World, product: &Product) -> bool {
        let on = |id: i64| world.products.get(&id)?.underlying.as_deref();
        let mut held = self.book.positions();
        let own = matches!(product.kind, Kind::Option | Kind::Outcome);
        own || held.any(|(id, _)| on(id) == Some(&product.symbol))
    }

    /// How much more `qty` of `product` would tie up at `price`, in the account's currency.
    fn extra(&self, world: &World, product: &Product, qty: Qty, price: Price) -> Result<Money> {
        if self.is_hedged(world, product) {
            let mut world = world.clone();
            world.products.insert(product.id, product.clone());
            world.marks.put(&product.symbol, price);
            let mut after = self.book.clone();
            let held = self.book.position(product.id);
            after.apply(&Entry::fill((0, String::new()), product, held, qty, price))?;
            let tied = |book: &Book| -> Result<Money> {
                let (currency, whole) = (&self.account.currency, self.is_cash());
                let World {
                    products, marks, ..
                } = &world;
                let lines = margin::standing(currency, whole, book, products, marks)?.lines;
                Ok((lines.iter()).fold(Money::ZERO, |sum, line| sum + line.margin))
            };
            return Ok((tied(&after)? - tied(&self.book)?).max(Money::ZERO));
        }
        let held = self.book.position(product.id).qty;
        let more = (held + qty).abs() - held.abs();
        if more <= Qty::ZERO {
            return Ok(Money::ZERO);
        }
        let part = if self.is_cash() {
            1e6
        } else {
            product.margin as f64
        };
        let value = product.value(more, price).abs() * (part / 1e6);
        (world.marks).convert(value, product.pays_in(), &self.account.currency)
    }

    /// Why `qty` of `product` at `price` can't be had for `free`, if it can't.
    fn refusal(
        &self,
        world: &World,
        product: &Product,
        qty: Qty,
        price: Price,
        free: Money,
    ) -> Result<Option<String>> {
        let extra = self.extra(world, product, qty, price)?;
        if extra.is_zero() || extra <= free {
            return Ok(None);
        }
        let currency = &self.account.currency;
        let (needs, has) = match self.is_cash() {
            true => (format!("Costs {}", amount_text(extra, currency)), "there"),
            false => (
                format!("Needs {} of margin", amount_text(extra, currency)),
                "free",
            ),
        };
        let free = free.max(Money::ZERO);
        let mut why = format!("{needs} and {} is {has}", amount_text(free, currency));
        // What `free` pays for, after closing what's held the other way.
        let held = self.book.position(product.id).qty;
        let more = (held + qty).abs() - held.abs();
        let turned = (qty.abs() - more).to_f64();
        let most = turned + more.to_f64() * (free.to_f64() / extra.to_f64());
        let most = product.round(most);
        if more <= Qty::ZERO {
            why += ": it covers options that were sold";
        } else if !most.is_zero() {
            let verb = if qty > Qty::ZERO { "buy" } else { "sell" };
            why = format!("{why}: you can {verb} {}", qty_text(most));
        }
        Ok(Some(why))
    }

    /// Why `order` for `product` makes no sense, or can't be paid for.
    fn check(&self, world: &World, product: &Product, order: &Order) -> Result<()> {
        let symbol = &product.symbol;
        let last = world.marks.price(product)?;
        let held = self.book.position(product.id).qty;
        let buy = order.side == Side::Buy;
        let verb = order.side.name();
        let qty = match order.signed() {
            Some(qty) if qty.0 * order.side.sign() <= 0 => return Err("How many?".into()),
            Some(qty) => qty,
            None if held.0 * order.side.sign() < 0 => -held,
            None if buy => return Err(format!("There's no {symbol} to buy back").into()),
            None => return Err(format!("There's no {symbol} to sell").into()),
        };
        if self.is_cash() {
            if !product.kind.owned() {
                return Err(format!(
                    "A cash account owns what it buys, and nobody owns {}: that takes a margin one",
                    match product.kind {
                        Kind::Fx => "a pair",
                        Kind::Future => "a future",
                        _ => "a CFD",
                    }
                )
                .into());
            }
            if held + qty < Qty::ZERO {
                let has = qty_text(held);
                return Err(
                    format!("A cash account only sells what it has: {has} {symbol}").into(),
                );
            }
        }

        let near = order.near().unwrap_or(last);
        let asked = [order.limit, order.stop, order.stop_loss, order.take_profit];
        let below = |price: Price| price <= Price::ZERO && !product.on_future();
        if asked.into_iter().flatten().any(below)
            || order.trail.is_some_and(|trail| trail <= Price::ZERO)
        {
            return Err("A price is over 0".into());
        }
        if near.0.abs() < 500 {
            return Err(format!("{symbol} is worth too little to count: {near}").into());
        }
        if order.trail.is_some() && order.near().is_some() {
            return Err("A trailing stop has no other price".into());
        }
        // Whether the first of two prices comes before the other as the order's side goes.
        let before = |one: Price, other: Price| if buy { one < other } else { one > other };
        let (over, under) = if buy {
            ("over", "under")
        } else {
            ("under", "over")
        };
        if let Some(stop) = order.stop
            && !before(last, stop)
        {
            let why = format!("A stop to {verb} goes {over} the price, which is {last}");
            return Err(why.into());
        }
        if order.reduce && (order.stop_loss.is_some() || order.take_profit.is_some()) {
            return Err("A stop loss and a take profit go with an order that opens".into());
        }
        if let Some(stop) = order.stop_loss
            && !before(stop, near)
        {
            return Err(format!("The stop loss goes {under} {near}, not at {stop}").into());
        }
        if let Some(target) = order.take_profit
            && !before(near, target)
        {
            return Err(format!("The take profit goes {over} {near}, not at {target}").into());
        }
        if order.until.is_some_and(|until| until <= order.placed) {
            return Err("That time is over".into());
        }

        if product.is_whole() && qty.0 % i128::from(SCALE) != 0 {
            let kind = product.kind.name();
            let a = if kind == "option" { "An" } else { "A" };
            return Err(format!("{a} {kind} is traded in whole contracts").into());
        }
        // Selling what covers an option sold needs what that would alone.
        if order.reduce && (order.waits() || !self.is_hedged(world, product)) {
            return Ok(());
        }
        if let Some(day) = product.expires.filter(|_| product.is_over(order.placed)) {
            return Err(format!("{} expired on {}", product.title(), fmt_date(day)).into());
        }
        let value = product.value(qty, near).abs().to_f64();
        let currency = product.pays_in();
        if !(1.0..MOST).contains(&value) {
            return Err(format!("An order is for 1 {currency} or more, and less than 1e15").into());
        }
        let free = self.standing(world)?.free();
        match self.refusal(world, product, qty, near, free)? {
            Some(why) => Err(why.into()),
            None => Ok(()),
        }
    }

    /// Whether `order` for `product` only closes some of what's held. One that's sent to do that
    /// doesn't open another position if that's closed first.
    fn reduces(&self, product: i64, order: &Order) -> bool {
        let held = self.book.position(product).qty;
        order.signed().is_none_or(|qty| {
            let against = held.0.signum() * qty.0.signum() < 0;
            against && qty.abs() <= held.abs()
        })
    }

    /// It with `order` for `product` filled, and how that stands: at the order's own price, or at
    /// the one now if that's better or it has none. Or why it can't be placed.
    pub fn tried(
        &self,
        world: &World,
        product: &Product,
        order: &Order,
    ) -> Result<(Dealer, Standing)> {
        let order = Order {
            product: product.id,
            reduce: self.reduces(product.id, order),
            ..order.clone()
        };
        self.check(world, product, &order)?;
        let last = world.marks.price(product)?;
        let price = match (order.stop, order.limit, order.side) {
            (None, Some(limit), Side::Buy) => limit.min(last),
            (None, Some(limit), Side::Sell) => limit.max(last),
            _ => order.near().unwrap_or(last),
        };
        let held = self.book.position(product.id).qty;
        let qty = order.signed().unwrap_or(-held);
        let (mut after, mut world) = (self.clone(), world.clone());
        for entry in self.filled(&world, (order.placed, String::new()), product, qty, price)? {
            after.book.apply(&entry)?;
        }
        world.products.insert(product.id, product.clone());
        world.marks.put(&product.symbol, price);
        let stands = after.standing(&world)?;
        Ok((after, stands))
    }

    /// Places `order` for `product`, or says why it can't be, and returns it as it stands: filled
    /// already, where the market is live.
    pub(crate) fn place(
        &mut self,
        store: &Store,
        world: &mut World,
        product: &Product,
        mut order: Order,
        now: Ts,
    ) -> Result<Order> {
        (order.id, order.account, order.product) = (0, self.account.id, product.id);
        (order.placed, order.status) = (now, Status::Working);
        order.reduce = self.reduces(product.id, &order);
        self.check(world, product, &order)?;
        let id = match order.qty.is_none() && order.waits() {
            true => self.exit(store, order)?,
            false => self.keep(store, order)?,
        };
        self.fill_live(store, world, id, now)?;
        Ok(store.order(id)?.ok_or("the order is gone")?)
    }

    /// Changes the prices, the quantity and the time of the order `id` to those of `new`.
    pub(crate) fn change(
        &mut self,
        store: &Store,
        world: &mut World,
        id: i64,
        new: &Order,
        now: Ts,
    ) -> Result<Order> {
        let at = (self.orders.iter().position(|order| order.id == id))
            .ok_or("That order isn't waiting")?;
        let old = self.orders.remove(at);
        let product = world.product(old.product)?.clone();
        let order = Order {
            id,
            account: old.account,
            product: old.product,
            side: old.side,
            // All of a position stays all of it.
            qty: old.qty.map(|qty| new.qty.unwrap_or(qty)),
            // A trailing one trails from the price now.
            stop: new.stop.filter(|_| new.trail.is_none()),
            reduce: old.reduce,
            who: old.who,
            placed: now,
            ..new.clone()
        };
        self.check(world, &product, &order)?;
        self.keep(store, order)?;
        self.fill_live(store, world, id, now)?;
        Ok(store.order(id)?.ok_or("the order is gone")?)
    }

    pub(crate) fn cancel(&mut self, store: &Store, id: i64, now: Ts) -> Result<()> {
        if !self.orders.iter().any(|order| order.id == id) {
            return Err("That order isn't waiting".into());
        }
        self.finish(store, id, (Status::Cancelled, ""), (now, None))
    }

    pub(crate) fn deposit(
        &mut self,
        store: &Store,
        world: &World,
        amount: Money,
        now: Ts,
    ) -> Result<()> {
        if self.account.kind == AccountKind::Challenge {
            return Err("A challenge goes on with what it began with".into());
        }
        let currency = self.account.currency.clone();
        if rounded(amount, &currency).is_zero() || amount.to_f64().abs() >= MOST {
            return Err("How much?".into());
        }
        if amount < Money::ZERO {
            let free = self.standing(world)?.free().min(self.book.cash(&currency));
            if -amount > free {
                let most = amount_text(free.max(Money::ZERO), &currency);
                return Err(format!("{most} can be taken out").into());
            }
        }
        self.post(store, &Entry::deposit(now, &currency, amount))?;
        Ok(())
    }

    pub(crate) fn convert(
        &mut self,
        store: &Store,
        world: &World,
        (from, to): (&str, &str),
        amount: Money,
        now: Ts,
    ) -> Result<Money> {
        for one in [from, to] {
            let had = self.book.currencies().any(|had| had == one);
            if !CURRENCIES.contains(&one) && !is_dollar_coin(one) && !had {
                return Err(format!("An account can't hold {one}").into());
            }
        }
        let taken = rounded(world.marks.convert(amount, from, to)?, to);
        if from == to || amount <= Money::ZERO || taken.is_zero() {
            return Err("How much of what for what?".into());
        }
        let entry = Entry::conversion((now, &now.to_string()), (from, amount), (to, taken));
        if self.is_cash() {
            let has = self.book.cash(from);
            if amount > has {
                return Err(format!("There's {} to convert", amount_text(has, from)).into());
            }
        } else {
            let mut after = self.clone();
            after.book.apply(&entry)?;
            let (before, after) = (self.standing(world)?.free(), after.standing(world)?.free());
            if after < Money::ZERO && after < before {
                let currency = &self.account.currency;
                let short = amount_text(-after, currency);
                return Err(format!("That takes {short} more of margin than is free").into());
            }
        }
        self.post(store, &entry)?;
        Ok(taken)
    }

    /// Fills the order `id` at the price now if it takes it, where that's what it is.
    fn fill_live(&mut self, store: &Store, world: &mut World, id: i64, now: Ts) -> Result<()> {
        let order = self.orders.iter().find(|order| order.id == id);
        let product = world.product(order.ok_or("the order is gone")?.product)?;
        let symbol = product.symbol.clone();
        let mark = world.marks.0.get(&symbol).copied().unwrap_or_default();
        if mark.is_live(now) {
            let bar = point(now, mark.look.price);
            self.reach(store, world, id, (now, now), &bar)?;
            self.close_out(store, world, now)?;
        }
        Ok(())
    }

    /// Keeps `order` among those that wait, and returns its id.
    fn keep(&mut self, store: &Store, mut order: Order) -> Result<i64> {
        store.save_order(&mut order)?;
        let id = order.id;
        self.orders.push(order);
        Ok(id)
    }

    /// Keeps `order`, which closes a position at a price, in place of the one like it: a position
    /// has one stop loss and one take profit.
    fn exit(&mut self, store: &Store, order: Order) -> Result<i64> {
        let like = |one: &Order| {
            let exit = one.qty.is_none() && one.waits();
            exit && one.product == order.product && one.is_stop() == order.is_stop()
        };
        let why = "Another took its place";
        self.cancel_all(store, like, why, order.placed)?;
        self.keep(store, order)
    }

    fn cancel_all(
        &mut self,
        store: &Store,
        which: impl Fn(&Order) -> bool,
        why: &str,
        ts: Ts,
    ) -> Result<()> {
        let which = self.orders.iter().filter(|order| which(order));
        for id in which.map(|order| order.id).collect::<Vec<_>>() {
            self.finish(store, id, (Status::Cancelled, why), (ts, None))?;
        }
        Ok(())
    }

    /// Takes the order `id` off those that wait.
    fn finish(
        &mut self,
        store: &Store,
        id: i64,
        (status, why): (Status, &str),
        (ts, price): (Ts, Option<Price>),
    ) -> Result<()> {
        if let Some(at) = self.orders.iter().position(|order| order.id == id) {
            let mut order = self.orders.remove(at);
            (order.status, order.done, order.price) = (status, Some(ts), price);
            if !why.is_empty() {
                order.reason = why.to_owned();
            }
            store.save_order(&mut order)?;
        }
        Ok(())
    }

    fn post(&mut self, store: &Store, entry: &Entry) -> Result<bool> {
        let id = store.post(self.account.id, &mut self.book, entry)?;
        self.last = id.unwrap_or(self.last);
        Ok(id.is_some())
    }

    /// What `bar` of the market `symbol`, up to `to`, does to it. All of the bar is news to what
    /// was there by `since`.
    pub(crate) fn bar(
        &mut self,
        store: &Store,
        world: &mut World,
        symbol: &str,
        (since, to): (Ts, Ts),
        bar: &Bar,
    ) -> Result<()> {
        let on = |order: &&Order| {
            let product = world.products.get(&order.product);
            product.is_some_and(|product| product.symbol == symbol)
        };
        let turns = |order: &Order| (order.turn(), order.id);
        let mut waiting: Vec<_> = self.orders.iter().filter(on).map(turns).collect();
        waiting.sort_unstable();
        world.marks.put(symbol, bar.open);
        self.close_out(store, world, bar.ts)?;
        for (_, id) in waiting {
            self.reach(store, world, id, (since, to), bar)?;
        }
        world.marks.put(symbol, bar.close);
        self.close_out(store, world, to)
    }

    /// Fills the order `id` if `bar` reaches it.
    fn reach(
        &mut self,
        store: &Store,
        world: &mut World,
        id: i64,
        (since, to): (Ts, Ts),
        bar: &Bar,
    ) -> Result<()> {
        // One that filled before it can have cancelled it.
        let Some(at) = self.orders.iter().position(|order| order.id == id) else {
            return Ok(());
        };
        let mut order = self.orders[at].clone();
        if order.placed > to {
            return Ok(());
        }
        if let Some(until) = order.until.filter(|until| *until < to) {
            return self.finish(store, id, (Status::Expired, ""), (until, None));
        }
        // Of a bar that began before it was placed, only the last price surely came after.
        let bar = match order.placed > since {
            true => point(to, bar.close),
            false => *bar,
        };
        let price = order.reach(&bar);
        if order != self.orders[at] {
            store.save_order(&mut order)?;
            self.orders[at] = order.clone();
        }
        let Some(price) = price else {
            return Ok(());
        };
        let ts = if price == bar.open { bar.ts } else { to };
        if let Some(stop) = self.fill(store, world, &order, price, ts)? {
            // Nothing says what the bar did after that, so the worse is taken: its stop loss is
            // reached if the bar did at all, and its take profit waits for the next.
            let rest = Bar {
                ts,
                open: price,
                ..bar
            };
            self.reach(store, world, stop, (ts, to), &rest)?;
        }
        Ok(())
    }

    /// Fills `order` at `price`, if it can be paid for by now. Returns the stop loss that leaves,
    /// if it does one.
    fn fill(
        &mut self,
        store: &Store,
        world: &mut World,
        order: &Order,
        price: Price,
        ts: Ts,
    ) -> Result<Option<i64>> {
        let product = world.product(order.product)?.clone();
        world.marks.put(&product.symbol, price);
        let held = self.book.position(product.id);
        let mut qty = order.signed().unwrap_or(-held.qty);
        if order.reduce {
            if held.qty.0.signum() * qty.0.signum() >= 0 {
                let why = (Status::Cancelled, "There was nothing left to close");
                self.finish(store, order.id, why, (ts, None))?;
                return Ok(None);
            }
            if qty.abs() > held.qty.abs() {
                qty = -held.qty;
            }
        } else {
            let now = self.standing(world)?;
            let free = now.equity - now.used;
            if let Some(why) = self.refusal(world, &product, qty, price, free)? {
                self.finish(store, order.id, (Status::Rejected, &why), (ts, None))?;
                return Ok(None);
            }
        }
        let key = format!("fill:{}", order.id);
        for entry in self.filled(world, (ts, key), &product, qty, price)? {
            let order = (entry.what == What::Fill).then_some(order.id);
            self.post(store, &Entry { order, ..entry })?;
        }
        self.finish(store, order.id, (Status::Filled, ""), (ts, Some(price)))?;

        let now = self.book.position(product.id).qty;
        if now.0.signum() != held.qty.0.signum() {
            let closes = |one: &Order| one.reduce && one.product == product.id;
            self.cancel_all(store, closes, "Its position was closed", ts)?;
        }
        // It only closed some of a position the other way, opened since it was sent.
        if now.0.signum() != order.side.sign() {
            return Ok(None);
        }
        let out = Order {
            account: self.account.id,
            product: product.id,
            reduce: true,
            placed: ts,
            ..Order::new(other(order.side), None, &order.who)
        };
        if order.take_profit.is_some() {
            let limit = order.take_profit;
            self.exit(
                store,
                Order {
                    limit,
                    ..out.clone()
                },
            )?;
        }
        if order.stop_loss.is_some() {
            let stop = order.stop_loss;
            return Ok(Some(self.exit(store, Order { stop, ..out })?));
        }
        Ok(None)
    }

    /// What buying `qty` of `product` at `price` puts in the book, or selling it: first what a cash
    /// account converts to pay for it.
    fn filled(
        &self,
        world: &World,
        (ts, key): (Ts, String),
        product: &Product,
        qty: Qty,
        price: Price,
    ) -> Result<Vec<Entry>> {
        let mut entries = Vec::new();
        if self.is_cash() {
            let currency = product.pays_in();
            let cost = rounded(product.value(qty, price), currency);
            let short = cost - self.book.cash(currency);
            let mut from: Vec<_> = (self.book.of(Ledger::Cash))
                .filter(|(_, one, _)| *one != currency)
                .map(|(_, one, has)| (one.to_owned(), has))
                .collect();
            from.sort_by_key(|(one, _)| *one != self.account.currency);
            entries = exchange(world, (ts, &key), &from, (currency, short))?;
        }
        let held = self.book.position(product.id);
        entries.push(Entry::fill((ts, key), product, held, qty, price));
        Ok(entries)
    }

    /// How it goes by `ts`, if it's a challenge that stands so `now`.
    pub fn challenge(&self, store: &Store, now: &Standing, ts: Ts) -> Result<Option<Challenge>> {
        if self.account.kind != AccountKind::Challenge {
            return Ok(None);
        }
        let began = now.paid_in;
        let morning = store.worth_before(self.account.id, ts)?.unwrap_or(began);
        Ok(Some(Challenge {
            to_go: began * (1.0 + GOAL) - now.equity,
            today: now.equity - (morning - began * MOST_IN_A_DAY),
            in_all: now.equity - began * (1.0 - MOST_IN_ALL),
        }))
    }

    /// Ends it if it's a challenge that's won or lost by `ts`: then all it has is closed, at the
    /// last price where a market is shut.
    pub(crate) fn judge(&mut self, store: &Store, world: &mut World, ts: Ts) -> Result<()> {
        if self.account.kind != AccountKind::Challenge || self.account.ended.is_some() {
            return Ok(());
        }
        // Some market's price may be still to come.
        let Ok(now) = self.standing(world) else {
            return Ok(());
        };
        let Some(goes) = self.challenge(store, &now, ts)? else {
            return Ok(());
        };
        let held: Vec<i64> = self.book.positions().map(|(id, _)| id).collect();
        let verdict = match () {
            _ if goes.in_all <= Money::ZERO => Verdict::Lost,
            _ if goes.today <= Money::ZERO => Verdict::LostInADay,
            _ if goes.to_go <= Money::ZERO && held.is_empty() => Verdict::Won,
            _ => return Ok(()),
        };
        for id in held {
            self.close(store, world, id, "The challenge was lost", ts)?;
        }
        self.low = Some(self.low.map_or(now.equity, |low| low.min(now.equity)));
        self.note_day(store, world, ts)?;
        self.account.verdict = Some(verdict);
        store.judge(self.account.id, verdict)?;
        self.end(store, ts)
    }

    /// Closes what lost it the most, then the next, for as long as it's worth less than half the
    /// margin it uses. With all of it closed and less than nothing left, the broker bears that,
    /// and the account ends.
    fn close_out(&mut self, store: &Store, world: &mut World, ts: Ts) -> Result<()> {
        self.judge(store, world, ts)?;
        if self.account.ended.is_some() {
            return Ok(());
        }
        let now = loop {
            // Some market's price may be still to come.
            let Ok(now) = self.standing(world) else {
                return Ok(());
            };
            self.low = Some(self.low.map_or(now.equity, |low| low.min(now.equity)));
            let trades = |id: i64| {
                let product = world.products.get(&id);
                let mark = product.and_then(|product| world.marks.0.get(&product.symbol));
                mark.is_some_and(|mark| mark.trades(ts))
            };
            let why = format!("close-out:{}", self.last);
            match now.worst(trades) {
                None => break now,
                Some(Worst::Positions(ids)) => {
                    for id in ids {
                        self.close(store, world, id, "Its margin ran out", ts)?;
                    }
                }
                Some(Worst::Currencies) => {
                    let owed = now.within.iter().find(|(_, has)| *has < Money::ZERO);
                    let Some((currency, owed)) = owed else {
                        break now;
                    };
                    let paid = (currency.as_str(), -*owed);
                    let mut moved = false;
                    for entry in exchange(world, (ts, &why), &now.within, paid)? {
                        moved |= self.post(store, &entry)?;
                    }
                    if !moved {
                        break now;
                    }
                }
            }
        };
        if now.equity >= Money::ZERO || self.book.positions().next().is_some() {
            return Ok(());
        }
        let own = self.account.currency.clone();
        let why = format!("write-off:{ts}");
        for (one, has) in now.within.iter().filter(|(one, _)| *one != own) {
            let worth = world.marks.convert(*has, one, &own)?;
            let entry = match *has > Money::ZERO {
                true => Entry::conversion((ts, &why), (one, *has), (&own, worth)),
                false => Entry::conversion((ts, &why), (&own, -worth), (one, -*has)),
            };
            self.post(store, &entry)?;
        }
        let short = -self.book.cash(&own);
        if short > Money::ZERO {
            self.post(store, &Entry::write_off(ts, &own, short))?;
        }
        self.end(store, ts)
    }

    /// Closes what's held of the product `id` at its last price, as the broker does by itself.
    fn close(
        &mut self,
        store: &Store,
        world: &mut World,
        id: i64,
        why: &str,
        ts: Ts,
    ) -> Result<()> {
        let price = world.marks.price(world.product(id)?)?;
        let side = match self.book.position(id).qty > Qty::ZERO {
            true => Side::Sell,
            false => Side::Buy,
        };
        let mut order = Order {
            account: self.account.id,
            product: id,
            reduce: true,
            placed: ts,
            reason: why.to_owned(),
            ..Order::new(side, None, "broker")
        };
        order.id = self.keep(store, order.clone())?;
        self.fill(store, world, &order, price, ts)?;
        Ok(())
    }

    /// Closes what's held of what expired by `midnight`, and gives up what's ordered of it. A CFD
    /// has moved to the next contract by then, unless none came, and an option on a coin ends when
    /// its venue says at what.
    fn expire(&mut self, store: &Store, world: &mut World, midnight: Ts) -> Result<()> {
        let held = self.book.positions().map(|(id, _)| id);
        let ordered = self.orders.iter().map(|order| order.product);
        let over: BTreeSet<i64> = (held.chain(ordered))
            .filter(|id| {
                world.products.get(id).is_some_and(|one| {
                    let days = if one.kind == Kind::Cfd { 5 * DAY } else { 0 };
                    !one.on_coin() && one.is_over(midnight - days)
                })
            })
            .collect();
        for id in over {
            if !self.book.position(id).qty.is_zero() {
                match world.product(id)?.underlying.clone() {
                    Some(on) => self.exercise(store, world, (id, &on), midnight)?,
                    None => self.close(store, world, id, "It expired", midnight)?,
                }
            }
            self.cancel_all(store, |order| order.product == id, "It expired", midnight)?;
        }
        Ok(())
    }

    /// Ends the option `id`, `on` what its last price is the one it settles at. If it's worth a
    /// cent, one on a share buys or sells those at its strike, and one on an index is paid that.
    /// So is a cash account's, which may not have the money or the shares.
    fn exercise(
        &mut self,
        store: &Store,
        world: &mut World,
        (id, on): (i64, &str),
        ts: Ts,
    ) -> Result<()> {
        let product = world.product(id)?.clone();
        let terms = product.terms().ok_or("that's no option")?;
        let mark = world.marks.0.get(on);
        let spot = mark
            .ok_or_else(|| format!("no price for {on} yet"))?
            .look
            .price;
        let worth = Price::from_f64(terms.intrinsic(spot.to_f64()));
        let delivers = worth >= Price::from_f64(0.01) && !on.starts_with('^') && !self.is_cash();
        let held = self.book.position(id);
        self.pay(
            store,
            &product,
            if delivers { Price::ZERO } else { worth },
            ts,
        )?;
        if !delivers {
            return Ok(());
        }
        let known = |one: &&Product| one.symbol == on && one.kind == Kind::Share;
        let share = match world.products.values().find(known) {
            Some(share) => share.clone(),
            None => {
                let mut share = Product {
                    symbol: on.to_owned(),
                    kind: Kind::Share,
                    margin: 500_000,
                    size: 1_000_000,
                    expires: None,
                    underlying: None,
                    ..product.clone()
                };
                share.id = store.put_product(&share)?;
                world.products.insert(share.id, share.clone());
                share
            }
        };
        let units = Qty(held.qty.0 * i128::from(product.size) / 1_000_000);
        let units = if terms.call { units } else { -units };
        let had = self.book.position(share.id);
        let (key, strike) = (format!("exercise:{id}"), Price::from_f64(terms.strike));
        let entry = Entry {
            what: What::Exercise,
            ..Entry::fill((ts, key), &share, had, units, strike)
        };
        self.post(store, &entry)?;
        if self.book.position(share.id).qty.0.signum() != had.qty.0.signum() {
            let closes = |one: &Order| one.reduce && one.product == share.id;
            self.cancel_all(store, closes, "Its position was closed", ts)?;
        }
        Ok(())
    }

    /// Closes what it has of `product`, which is over and pays `price`.
    fn pay(&mut self, store: &Store, product: &Product, price: Price, ts: Ts) -> Result<()> {
        let (id, held) = (product.id, self.book.position(product.id));
        let key = (ts, format!("expiry:{id}"));
        let entry = Entry {
            what: What::Expiry,
            ..Entry::fill(key, product, held, -held.qty, price)
        };
        self.post(store, &entry)?;
        Ok(())
    }

    /// Ends what it has and has ordered of the contract `symbol`, which is over and pays `price`.
    pub(crate) fn pay_off(
        &mut self,
        store: &Store,
        world: &World,
        symbol: &str,
        price: Price,
        ts: Ts,
    ) -> Result<()> {
        for product in world.products.values().filter(|one| one.symbol == symbol) {
            if !self.book.position(product.id).qty.is_zero() {
                self.pay(store, product, price, ts)?;
            }
            let why = match product.kind {
                Kind::Outcome => "It was decided",
                _ => "It expired",
            };
            self.cancel_all(store, |order| order.product == product.id, why, ts)?;
        }
        Ok(())
    }

    /// Moves what it has in the contract `from`, and its orders for it, to the contract `to`, each
    /// at its own price at `ts`: nothing is made or lost by it.
    pub(crate) fn roll(
        &mut self,
        store: &Store,
        (from, was): (&Product, Price),
        (to, is): (&Product, Price),
        ts: Ts,
    ) -> Result<()> {
        let qty = self.book.position(from.id).qty;
        if !qty.is_zero() {
            for (product, qty, price) in [(from, -qty, was), (to, qty, is)] {
                let key = format!("roll:{}:{}:{}:{ts}", from.id, to.id, product.id);
                let held = self.book.position(product.id);
                let entry = Entry {
                    what: What::Roll,
                    ..Entry::fill((ts, key), product, held, qty, price)
                };
                self.post(store, &entry)?;
            }
        }
        let on = |order: &Order| order.product == from.id;
        let (moved, rest): (Vec<_>, Vec<_>) = self.orders.drain(..).partition(on);
        self.orders = rest;
        for mut order in moved {
            order.product = to.id;
            order.shift(is - was);
            match order.qty.is_none() && order.waits() {
                true => self.exit(store, order)?,
                false => self.keep(store, order)?,
            };
        }
        Ok(())
    }

    /// Ends the account for good. What it still holds stays as it is, on its last statement.
    pub(crate) fn end(&mut self, store: &Store, ts: Ts) -> Result<()> {
        self.cancel_all(store, |_| true, "The account ended", ts)?;
        self.account.ended = Some(ts);
        store.end(self.account.id, ts)
    }

    /// What time alone does to its orders: those past theirs are given up, and one that nothing
    /// has traded since fills at the last price, if that's from the same session.
    pub(crate) fn wait(&mut self, store: &Store, world: &mut World, now: Ts) -> Result<()> {
        for order in self.orders.clone() {
            if let Some(until) = order.until.filter(|until| until + LATE < now) {
                self.finish(store, order.id, (Status::Expired, ""), (until, None))?;
                continue;
            }
            let symbol = &world.product(order.product)?.symbol;
            let Some(mark) = world.marks.0.get(symbol).copied() else {
                continue;
            };
            let same = mark.trades(now) && now - mark.look.at < 12 * HOUR && mark.doubt.is_none();
            if !order.waits() && order.placed + LATE <= now && same {
                self.fill(store, world, &order, mark.look.price, now)?;
            }
        }
        Ok(())
    }

    /// A dividend on the shares it had before the market opened at `ts`, or their split, which its
    /// orders are split by too.
    ///
    /// ponytail: the options on a share that's split are closed at their last price, where an
    /// exchange changes what they're on.
    pub(crate) fn action(
        &mut self,
        store: &Store,
        world: &mut World,
        symbol: &str,
        ts: Ts,
        action: Action,
    ) -> Result<()> {
        let day = fmt_date(ts);
        if let Action::Split(..) = action {
            let on = |id: &i64| {
                let product = world.products.get(id);
                product.is_some_and(|one| one.underlying.as_deref() == Some(symbol))
            };
            let held = self.book.positions().map(|(id, _)| id);
            let ordered = self.orders.iter().map(|order| order.product);
            let options: BTreeSet<i64> = held.chain(ordered).filter(on).collect();
            for id in options {
                let why = format!("{symbol} was split");
                if !store.held(self.account.id, id, ts)?.is_zero() {
                    self.close(store, world, id, &why, ts)?;
                }
                let before = |order: &Order| order.product == id && order.placed < ts;
                self.cancel_all(store, before, &why, ts)?;
            }
        }
        for product in world.products.values().filter(|one| one.symbol == symbol) {
            let held = store.held(self.account.id, product.id, ts)?;
            match action {
                Action::Dividend(paid) if !held.is_zero() => {
                    self.post(store, &Entry::dividend((ts, &day), product, held, paid))?;
                }
                Action::Dividend(_) => {}
                Action::Split(new, old) => {
                    let split = |order: &Order| order.product == product.id && order.placed < ts;
                    if held.is_zero() && !self.orders.iter().any(split) {
                        continue;
                    }
                    let entry = Entry::split((ts, &day), product, held, (new, old));
                    if !self.post(store, &entry)? {
                        continue;
                    }
                    for order in self.orders.iter_mut().filter(|order| split(order)) {
                        order.split(new, old);
                        store.save_order(order)?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Pays or charges the funding of the perpetual `symbol` at `ts`, once, for what it had then.
    pub(crate) fn fund(
        &mut self,
        store: &Store,
        world: &World,
        symbol: &str,
        ts: Ts,
        rate: f64,
    ) -> Result<()> {
        for product in world.products.values().filter(|one| one.symbol == symbol) {
            let held = store.held(self.account.id, product.id, ts)?;
            let price = world.marks.price(product)?;
            let entry = Entry::funding(ts, product, product.value(held, price) * -rate);
            if !entry.postings.is_empty() {
                self.post(store, &entry)?;
            }
        }
        Ok(())
    }

    /// Pays and charges the interest of the night that ended at `midnight`, and what futures made
    /// by then, once. What expired that day is over.
    pub(crate) fn night(&mut self, store: &Store, world: &mut World, midnight: Ts) -> Result<()> {
        if midnight <= self.account.night || self.account.ended.is_some() {
            return Ok(());
        }
        if world.rates.is_empty() {
            return Err("the central banks' rates aren't here yet".into());
        }
        self.note_day(store, world, midnight - 1)?;
        let World {
            products,
            marks,
            rates,
            ..
        } = world;
        for entry in margin::night(midnight, &self.book, products, marks, rates)? {
            self.post(store, &entry)?;
        }
        self.expire(store, world, midnight)?;
        self.judge(store, world, midnight)?;
        self.account.night = midnight;
        store.save_night(self.account.id, midnight)
    }

    /// Notes what it's worth on the day of `ts`, if every price is there.
    pub(crate) fn note_day(&mut self, store: &Store, world: &World, ts: Ts) -> Result<()> {
        if self.account.ended.is_some() {
            return Ok(());
        }
        let Ok(now) = self.standing(world) else {
            return Ok(());
        };
        let day = Day {
            equity: now.equity,
            low: self.low.take().unwrap_or(now.equity).min(now.equity),
            paid_in: now.paid_in,
        };
        store.save_day(self.account.id, ts, &day)
    }
}

fn other(side: Side) -> Side {
    match side {
        Side::Buy => Side::Sell,
        Side::Sell => Side::Buy,
    }
}
