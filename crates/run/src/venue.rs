//! An account of virtual money as a live run's venue. The strategy's orders are placed as any
//! command's are, and what becomes of them goes back to the engine, with all else that happens to
//! the account: what its user trades in it, pays in or takes out, its interest and dividends.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;

use quantika_broker::{Product, Status, What};
use quantika_core::time::{MINUTE, now};
use quantika_core::{
    Event, Fill, Instrument, InstrumentId, Money, Order, OrderId, OrderKind, Price, Qty, Side,
    Trade, Ts,
};
use quantika_data::{note, yahoo};
use quantika_engine::{Account, Venue};
use serde_json::Value;

use crate::account::{self, rates_of};
use crate::commands::label;
use crate::prices::{self, Desk, PACE};

fn text<E: ToString>(err: E) -> String {
    err.to_string()
}

/// What the engine asks of the account.
enum Ask {
    Submit(Order),
    Cancel(OrderId),
}

/// The engine's end: it asks, and takes the account as it was read.
pub struct Virtual {
    asks: Sender<Ask>,
    readings: Receiver<Account>,
}

impl Venue for Virtual {
    fn submit(&mut self, order: &Order, _: &Instrument) {
        let _ = self.asks.send(Ask::Submit(*order));
    }

    fn cancel(&mut self, order: &Order, _: &Instrument) {
        let _ = self.asks.send(Ask::Cancel(order.id));
    }

    fn account(&mut self) -> Option<Account> {
        self.readings.try_recv().ok()
    }
}

/// The account's end, which keeps it up with its markets as an open Quantika does.
pub struct Trader {
    dir: PathBuf,
    desk: Desk,
    account: i64,
    number: String,
    pub name: String,
    /// The strategy, which its orders say sent them.
    who: String,
    /// What each instrument is traded as.
    ///
    /// ponytail: a future's month is the one that trades most as the run starts, so a run that's
    /// still on once it expired has to be started again.
    products: Vec<Product>,
    /// How late the prices of the latest of them come.
    late: Ts,
    /// Whether the engine is told what they're at too, as no feed does.
    quotes: bool,
    /// What the engine keeps its account in, which can be pence.
    base: String,
    /// The orders that wait, by their numbers in the account.
    sent: HashMap<i64, OrderId>,
    /// The last of the account's entries and the prices that the engine knows of.
    last: i64,
    told: Vec<Price>,
    read: Option<Account>,
    /// What the engine is yet to hear.
    news: Vec<Event>,
    /// Why something is missing, which is said once.
    missing: String,
    /// Set once the account has ended, and the run with it.
    pub over: Arc<AtomicBool>,
}

impl Trader {
    /// The account called `name`, to trade `instruments` in, which take their contracts' sizes.
    pub fn new(
        dir: &Path,
        name: &str,
        who: &str,
        instruments: &mut [Instrument],
    ) -> Result<Trader, String> {
        let desk = Desk::open(dir)?;
        let named = |one: &quantika_broker::Account| {
            one.name.eq_ignore_ascii_case(name) || one.number == name
        };
        let mut open = desk.broker.dealers();
        let account = (open.find(|dealer| named(&dealer.account)))
            .map(|dealer| dealer.account.clone())
            .ok_or_else(|| {
                format!("no account {name} is open now: quantika-cli account list shows them all")
            })?;
        drop(open);
        let symbols: Vec<String> = instruments.iter().map(label).collect();
        let (mut products, mut late) = (Vec::new(), 0);
        for (instrument, found) in
            (instruments.iter_mut()).zip(prices::each(&symbols, |one| prices::market(one)))
        {
            let found = found?;
            let product = account::usual(&found, &account).ok_or("no way to hold it")?;
            if product.size % 1_000_000 != 0 {
                let (title, size) = (product.title(), product.size as f64 / 1e6);
                return Err(format!(
                    "one {title} is {size} of its market: strategies only trade whole numbers yet"
                ));
            }
            instrument.multiplier = product.size / 1_000_000;
            late = late.max(found.look.delay);
            products.push(product.clone());
        }
        let entries = desk.broker.store().entries(account.id, 0).map_err(text)?;
        Ok(Trader {
            account: account.id,
            number: account.number,
            name: account.name,
            who: who.to_owned(),
            late,
            quotes: false,
            base: instruments
                .first()
                .map_or("USD".into(), |one| one.currency.clone()),
            sent: HashMap::new(),
            last: entries.last().map_or(0, |(id, _)| *id),
            told: vec![Price::ZERO; products.len()],
            read: None,
            news: Vec::new(),
            missing: String::new(),
            over: Arc::default(),
            products,
            dir: dir.to_owned(),
            desk,
        })
    }

    /// How late the bars of its markets come: their prices do, and are asked for each minute.
    pub fn late(&self) -> Ts {
        self.late + MINUTE
    }

    /// Reads the account, which `events` then start with, and trades in it from now on. With
    /// `quotes` it tells what the markets are at too, between their bars.
    pub fn start(mut self, quotes: bool, events: Sender<Event>) -> Result<Virtual, String> {
        self.quotes = quotes;
        let ((asks, asked), (to, readings)) = (mpsc::channel(), mpsc::channel());
        let first = self.refresh();
        self.look(&to).map_err(|why| match first.is_empty() {
            true => why,
            false => first,
        })?;
        for event in self.news.drain(..) {
            events.send(event).map_err(text)?;
        }
        thread::spawn(move || {
            loop {
                match asked.recv_timeout(PACE) {
                    Ok(ask) => {
                        self.act(ask, &events);
                        while let Ok(ask) = asked.try_recv() {
                            self.act(ask, &events);
                        }
                    }
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => return,
                }
                let mut missing = self.refresh();
                if let Err(why) = self.look(&to) {
                    missing = why;
                }
                if missing != self.missing {
                    if !missing.is_empty() {
                        note(format!("{}: {missing}", self.name));
                    }
                    self.missing = missing;
                }
                let heard = self.news.drain(..).all(|event| events.send(event).is_ok());
                if !heard || self.over.load(Ordering::Relaxed) {
                    return;
                }
            }
        });
        Ok(Virtual { asks, readings })
    }

    /// Brings the account up to now, and returns why anything is missing.
    fn refresh(&mut self) -> String {
        let own = (self.desk.broker.dealers())
            .find(|dealer| dealer.account.id == self.account)
            .map_or("USD", |dealer| &dealer.account.currency);
        let mut also = rates_of(&[own, yahoo::unit(&self.base).0]);
        if self.quotes {
            also.extend(self.products.iter().map(|one| one.symbol.clone()));
        }
        also.retain(|symbol| {
            let mark = self.desk.mark(symbol);
            mark.is_none_or(|mark| mark.look.open || now() - mark.looked >= MINUTE)
        });
        match self.desk.refresh(&also) {
            Ok(missing) => missing.join("; "),
            Err(why) => why,
        }
    }

    /// Does as the engine asks, and tells it at once if an order was turned down.
    fn act(&mut self, ask: Ask, events: &Sender<Event>) {
        let run = |command: &str, words: Vec<String>| {
            let words = [words, vec!["--account".into(), self.number.clone()]].concat();
            let ask = |_: &str| {
                Err(format!(
                    "commands and strategies may no longer trade {0}: quantika-cli account agents \
                     on \"{0}\"",
                    self.name
                ))
            };
            account::run(&self.dir, command, &words, &self.who, Some(&ask))
        };
        match ask {
            Ask::Submit(order) => {
                let product = &self.products[order.inst.index()];
                let mut words = vec![product.market(), order.qty.to_string()];
                words.extend(["--json", "--as", product.kind.name()].map(str::to_owned));
                match order.kind {
                    OrderKind::Market => {}
                    OrderKind::Limit(price) => words.extend(["--limit".into(), price.to_string()]),
                    OrderKind::Stop(price) => words.extend(["--stop".into(), price.to_string()]),
                }
                let side = if order.side == Side::Buy {
                    "buy"
                } else {
                    "sell"
                };
                let placed = run(side, words).and_then(|said| {
                    let json: Value = serde_json::from_str(&said).map_err(text)?;
                    json[0]["id"].as_i64().ok_or(said)
                });
                match placed {
                    Ok(id) => drop(self.sent.insert(id, order.id)),
                    Err(why) => {
                        let (qty, title) = (order.qty, product.title());
                        note(format!("{side} {qty} {title}: turned down: {why}"));
                        let (order, ts) = (order.id, now());
                        let _ = events.send(Event::Closed { order, ts });
                    }
                }
            }
            Ask::Cancel(order) => {
                let sent = self.sent.iter().find(|(_, one)| **one == order);
                let Some((id, _)) = sent else {
                    return; // It's over already, as the engine is about to hear.
                };
                if let Err(why) = run("orders", vec!["cancel".into(), id.to_string()]) {
                    note(format!("order {id}: not cancelled: {why}"));
                }
            }
        }
    }

    /// Notes what happened to the account since the last time, as the engine's events. A reading
    /// of the account goes `to` it for each [`Event::Account`].
    fn look(&mut self, to: &Sender<Account>) -> Result<(), String> {
        let ts = now();
        for (at, product) in self.products.iter().enumerate().filter(|_| self.quotes) {
            let mark = self.desk.mark(&product.symbol);
            let Some(price) = mark.map(|mark| mark.look.price) else {
                continue;
            };
            if std::mem::replace(&mut self.told[at], price) != price {
                let (id, qty) = (InstrumentId(at as u32), Qty::ZERO);
                let trade = Trade {
                    ts,
                    price,
                    qty,
                    taker: None,
                };
                self.news.push(Event::Trade { id, trade });
            }
        }

        let (store, world) = (self.desk.broker.store(), self.desk.broker.world());
        let (base, per) = yahoo::unit(&self.base);
        let in_base = |amount: Money, currency: &str| {
            let amount = world.marks.convert(amount, currency, base).map_err(text)?;
            Ok::<Money, String>(amount * per as f64)
        };
        for (id, entry) in store.entries(self.account, self.last).map_err(text)? {
            match entry.what {
                What::Fill => {
                    let ours = entry.order.and_then(|order| self.sent.remove(&order));
                    let qty = entry
                        .postings
                        .iter()
                        .fold(Qty::ZERO, |sum, one| sum + one.qty);
                    let product = entry.product.and_then(|id| world.products.get(&id));
                    let at = product.and_then(|product| self.traded_as(product));
                    if let (Some(order), Some(at)) = (ours, at) {
                        self.news.push(Event::Fill(Fill {
                            order,
                            inst: InstrumentId(at as u32),
                            ts: entry.ts,
                            side: if qty > Qty::ZERO {
                                Side::Buy
                            } else {
                                Side::Sell
                            },
                            price: entry.price.unwrap_or_default(),
                            qty: qty.abs(),
                            fee: Money::ZERO,
                        }));
                    }
                }
                What::Deposit | What::Withdrawal => {
                    if let Some(paid) = entry.postings.first() {
                        let amount = in_base(paid.amount, &paid.currency)?;
                        self.news.push(Event::Transfer { ts, amount });
                    }
                }
                _ => {}
            }
            self.last = id;
        }
        for (id, order) in self.sent.clone() {
            let found = store.order(id).map_err(text)?;
            if found.is_none_or(|one| one.status != Status::Working) {
                self.sent.remove(&id);
                self.news.push(Event::Closed { order, ts });
            }
        }

        let mut dealers = self.desk.broker.dealers();
        let Some(dealer) = dealers.find(|one| one.account.id == self.account) else {
            note(format!("{} has ended, and the run with it", self.name));
            self.over.store(true, Ordering::Relaxed);
            return Ok(());
        };
        let stands = dealer.standing(world).map_err(text)?;
        let mut read = Account {
            cash: in_base(stands.equity, &dealer.account.currency)?,
            held: Vec::new(),
            orders: Vec::new(),
        };
        for at in 0..self.products.len() {
            let (mut held, mut cost) = (Qty::ZERO, None);
            for (id, position) in dealer.book.positions() {
                let product = world.product(id).map_err(text)?;
                if self.traded_as(product) == Some(at) {
                    let price = world.marks.price(product).map_err(text)?;
                    read.cash -= product.value(position.qty, price) * per as f64;
                    held += position.qty;
                    cost = cost.or(Some(product.average(position)));
                }
            }
            read.held.push((InstrumentId(at as u32), held, cost));
        }
        if self.read.as_ref() != Some(&read) {
            self.read = Some(read.clone());
            to.send(read).map_err(text)?;
            self.news.push(Event::Account { ts });
        }
        Ok(())
    }

    /// Which instrument trades as `product`: a future's do in any month.
    fn traded_as(&self, product: &Product) -> Option<usize> {
        let same = |one: &Product| one.kind == product.kind && one.market() == product.market();
        self.products.iter().position(same)
    }
}
