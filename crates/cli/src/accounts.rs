//! The accounts of virtual money as they were last looked at, for the panes and the footer. A
//! thread keeps them up with their markets and sends what it sees: nothing that draws reads their
//! file, or waits for it.

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Sender, SyncSender};
use std::thread;
use std::time::{Duration, Instant};

use quantika_broker::{
    Broker, Challenge, Day, Dealer, Entry, Line, Look, Mark, Order, Product, Standing, Status,
    What, World,
};
use quantika_core::time::now;
use quantika_core::{Price, Qty, Ts};
use quantika_data::yahoo;
use quantika_run::account;
use quantika_run::performance::{Record, closed};
use quantika_run::prices::{self, Market, PACE};
use ratatui::style::Color;

use crate::app::Event;
use crate::theme;

pub struct Accounts {
    /// Where they're kept: in a test, its own.
    pub dir: PathBuf,
    /// The one the app shows, by its name. With none called that, it's the first.
    pub name: String,
    /// None until they're first looked at.
    pub seen: Option<Seen>,
    /// Those in the past, where it's another day.
    pub then: Option<Seen>,
    /// Has them looked at again now, once something changed one.
    pub changed: Changed,
    /// The markets of the tickets on screen, by the symbols they're asked for with.
    quotes: HashMap<String, Quoted>,
    /// Held by the one Quantika that shows the desktop's notices, of those open.
    herald: Option<File>,
}

/// Tells the threads that look at the accounts that something changed one.
#[derive(Clone, Default)]
pub struct Changed(pub Vec<Sender<()>>);

impl Changed {
    pub fn tell(&self) {
        for one in &self.0 {
            let _ = one.send(());
        }
    }
}

/// A market as a ticket sees it.
#[derive(Default)]
pub struct Quoted {
    pub found: Option<Market>,
    /// The price now, and those of the currencies that were asked for with it.
    pub looks: Vec<(String, Look)>,
    /// Why it can't be traded, or its price can't be had now.
    pub why: Option<String>,
    currencies: Vec<String>,
    /// When it was for the account it was asked for, if that's in the past.
    clock: Option<Ts>,
    /// When it was last asked for, and whether that's still to be answered.
    asked: Option<Instant>,
    pending: bool,
}

/// What an account has in a market, for the market's chart.
#[derive(Default)]
pub struct OnChart {
    /// The prices of its positions and of the orders that wait.
    pub levels: Vec<(f64, Color)>,
    /// When it bought or sold, at what price, and whether it bought.
    pub fills: Vec<(Ts, f64, bool)>,
    /// Its positions, by what else than the market itself they're called, as a CFD on it.
    pub held: Vec<(String, Line)>,
}

/// How long a market that couldn't be asked about waits for the next try, or a shut one.
const SLOW: Duration = Duration::from_secs(60);

#[derive(Default)]
pub struct Seen {
    pub world: World,
    /// Those that are open, the oldest first.
    pub held: Vec<Held>,
    /// Why anything isn't up to date.
    pub missing: Vec<String>,
    /// What there's to say of those that are over since the last look, but for their owner.
    pub over: Vec<String>,
    /// Those that are over, the last to end first.
    pub past: Arc<Vec<Record>>,
}

/// What was read of the accounts at the last look, to read only what's new at the next.
#[derive(Default)]
pub struct Read {
    entries: HashMap<i64, Entries>,
    past: Arc<Vec<Record>>,
}

/// An account, and all there is to show of it.
pub struct Held {
    pub dealer: Dealer,
    pub stands: Standing,
    pub days: Vec<(Ts, Day)>,
    /// Every order it ever had, the oldest first.
    pub orders: Vec<Order>,
    pub entries: Entries,
    /// At what price of its market the margin runs out, by the product held.
    pub close_outs: HashMap<i64, String>,
    pub challenge: Option<Challenge>,
}

type Entries = Arc<Vec<(i64, Entry)>>;

/// A market, with the prices to trade it at.
pub type Asked = (Market, Vec<(String, Look)>);

/// What asking for one came to.
pub type Answer = Result<Box<Asked>, String>;

impl Held {
    /// What it did since it was opened, and until now.
    pub fn record(&self) -> Record {
        let mut days = self.days.clone();
        if let Some((_, last)) = days.last_mut() {
            (last.equity, last.paid_in) = (self.stands.equity, self.stands.paid_in);
        }
        Record {
            account: self.dealer.account.clone(),
            days,
            closed: closed(self.entries.iter().map(|(_, entry)| entry)),
        }
    }

    pub fn name(&self) -> &str {
        &self.dealer.account.name
    }

    /// A line on `order`, one of its own: what it waits for, or what it came to.
    pub fn line(&self, order: &Order, world: &World) -> String {
        let mut entries = self.entries.iter().rev().map(|(_, entry)| entry);
        let fill = match order.status {
            Status::Filled => entries.find(|entry| entry.order == Some(order.id)),
            _ => None,
        };
        account::order_line(order, fill, world)
    }

    pub fn currency(&self) -> &str {
        &self.dealer.account.currency
    }

    /// The time it is for it.
    pub fn now(&self) -> Ts {
        self.dealer.account.clock.unwrap_or_else(now)
    }

    /// What it has in the market `symbol`, for its chart. Prices are in the market's main currency,
    /// as a chart's are: pounds, where the market quotes pence. A chart of the past is in pence.
    pub fn on_chart(&self, symbol: &str, world: &World) -> OnChart {
        let mut on = OnChart::default();
        let on_it = |one: &&Product| one.symbol == symbol || one.market() == symbol;
        for product in world.products.values().filter(on_it) {
            let per = match world.clock {
                None => yahoo::unit(&product.currency).1 as f64,
                Some(_) => 1.0,
            };
            let price = |price: Price| price.to_f64() / per;
            for order in self
                .dealer
                .orders
                .iter()
                .filter(|one| one.product == product.id)
            {
                let color = match (order.qty.is_none(), order.is_stop()) {
                    (false, _) => theme::NOTE,
                    (true, true) => theme::FALL,
                    (true, false) => theme::RISE,
                };
                on.levels
                    .extend(order.near().map(|near| (price(near), color)));
            }
            for (_, entry) in self
                .entries
                .iter()
                .filter(|(_, one)| one.product == Some(product.id))
            {
                if let (What::Fill, Some(at)) = (entry.what, entry.price) {
                    let buy = entry.postings.iter().any(|one| one.qty > Qty::ZERO);
                    on.fills.push((entry.ts, price(at), buy));
                }
            }
            if let Some(line) = self
                .stands
                .lines
                .iter()
                .find(|one| one.product == product.id)
            {
                let entry = product.average(self.dealer.book.position(product.id));
                on.levels.push((price(entry), theme::accent()));
                let title = product.title();
                let what = if title == symbol { "held" } else { &title };
                on.held.push((what.to_owned(), *line));
            }
        }
        on
    }
}

impl Accounts {
    pub fn new(dir: PathBuf) -> Accounts {
        Accounts {
            dir,
            name: String::new(),
            seen: None,
            then: None,
            changed: Changed::default(),
            quotes: HashMap::new(),
            herald: None,
        }
    }

    /// Whether this Quantika is the one that shows the desktop's notices: two that are open would
    /// each show the same.
    pub fn heralds(&mut self) -> bool {
        if self.herald.is_none() {
            let lock = File::create(self.dir.join("notices.lock")).ok();
            self.herald = lock.filter(|lock| lock.try_lock().is_ok());
        }
        self.herald.is_some()
    }

    pub fn quoted(&self, symbol: &str) -> Option<&Quoted> {
        self.quotes.get(symbol)
    }

    /// Asks for the market `symbol` if that's due, with what each of `currencies` is worth.
    pub fn quote(&mut self, symbol: &str, currencies: Vec<String>, tx: &SyncSender<Event>) {
        let clock = self.current().and_then(|(_, world)| world.clock);
        let had = self.quotes.entry(symbol.to_owned()).or_default();
        if had.clock.is_some() != clock.is_some() && !had.pending {
            // What can be traded isn't the same there.
            *had = Quoted::default();
        }
        let new = !currencies.iter().all(|one| had.currencies.contains(one)) || had.clock != clock;
        let pace = match &had.found {
            Some(found) if found.look.open && had.why.is_none() => PACE,
            _ => SLOW,
        };
        let fresh = had.asked.is_some_and(|at| at.elapsed() < pace);
        if had.pending || (fresh && !new) {
            return;
        }
        (had.pending, had.asked, had.currencies) = (true, Some(Instant::now()), currencies);
        had.clock = clock;
        let (known, currencies) = (had.found.clone(), had.currencies.clone());
        // Of a future, the month that's held is the one meant.
        let held = self.current().and_then(|(held, world)| {
            let contract = held.dealer.contract(world, &prices::known_as(symbol))?;
            Some(contract.symbol.clone())
        });
        let (symbol, tx) = (symbol.to_owned(), tx.clone());
        thread::spawn(move || {
            let currencies: Vec<&str> = currencies.iter().map(String::as_str).collect();
            let answer = prices::quoted(
                held.as_ref().unwrap_or(&symbol),
                known.as_ref(),
                &currencies,
                clock,
            );
            let _ = tx.send(Event::Quoted(symbol, answer.map(Box::new)));
        });
    }

    pub fn on_quoted(&mut self, symbol: String, answer: Answer) {
        let had = self.quotes.entry(symbol).or_default();
        had.pending = false;
        match answer {
            Ok(found) => {
                let (found, looks) = *found;
                (had.found, had.looks, had.why) = (Some(found), looks, None);
            }
            Err(why) => had.why = Some(why),
        }
    }

    /// Those of now, or those in the past, by which the one that the app shows is among.
    pub fn place(&self) -> Option<&Seen> {
        let all = || {
            let all = self.seen.iter().chain(&self.then);
            all.filter(|seen| !seen.held.is_empty())
        };
        let has = |seen: &&Seen| seen.held.iter().any(|one| one.name() == self.name);
        all().find(has).or(all().next())
    }

    /// Every one that's open, those in the past last.
    pub fn open(&self) -> impl Iterator<Item = &Held> {
        let all = self.seen.iter().chain(&self.then);
        all.flat_map(|seen| &seen.held)
    }

    /// The one the app shows, if there's any, and the markets it's in.
    pub fn current(&self) -> Option<(&Held, &World)> {
        let Seen { world, held, .. } = self.place()?;
        let named = held.iter().find(|one| one.name() == self.name);
        Some((named.or(held.first())?, world))
    }

    /// What the account the app shows has in the market `symbol`, for its chart. One in the past
    /// has nothing in a chart of now.
    pub fn on_chart(&self, symbol: &str) -> OnChart {
        let current = self.current().filter(|(_, world)| world.clock.is_none());
        current.map_or_else(OnChart::default, |(held, world)| {
            held.on_chart(symbol, world)
        })
    }

    /// Whether there are some that nobody looked at yet.
    pub fn is_reading(&self) -> bool {
        self.seen.is_none() && self.dir.join("accounts.db").exists()
    }
}

/// `world` with the prices in `looks`, just asked for, of the market `found` and the currencies an
/// order there needs, and when it opens if it's shut: what the order is tried in.
pub fn with_looks(world: &World, found: &Market, looks: &[(String, Look)]) -> World {
    let mut world = world.clone();
    let looked = world.now();
    for (symbol, look) in looks {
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
    world
}

/// How `broker`'s accounts are now, with why anything is `missing`. `had` is what it read of their
/// entries before, as only the new ones are read again.
pub fn look(broker: &Broker, missing: &[String], read: &mut Read) -> Seen {
    let had = &mut read.entries;
    let mut seen = Seen {
        world: broker.world().clone(),
        held: Vec::new(),
        missing: missing.to_vec(),
        ..Seen::default()
    };
    let store = broker.store();
    let open: HashSet<i64> = broker.dealers().map(|one| one.account.id).collect();
    if had.keys().any(|id| !open.contains(id)) {
        for account in store.accounts().unwrap_or_default() {
            let Some(had) = had.remove(&account.id).filter(|_| account.ended.is_some()) else {
                continue;
            };
            let last = had.last().map_or(0, |(id, _)| *id);
            let new = store.entries(account.id, last).unwrap_or_default();
            let name = &account.name;
            if let Some(verdict) = account.verdict {
                seen.over
                    .push(format!("{name}'s challenge is {}", verdict.text()));
            } else if new.iter().any(|(_, entry)| entry.what == What::WriteOff) {
                seen.over
                    .push(format!("{name} lost all it had, and is over"));
            }
        }
        had.retain(|id, _| open.contains(id));
    }
    let over = store.accounts().unwrap_or_default().into_iter();
    let over: Vec<_> = over.filter(|one| one.ended.is_some()).collect();
    if over.len() != read.past.len() {
        // One that can't be read is tried again at the next look.
        let past = over.into_iter().map(|one| Record::of(store, one));
        read.past = Arc::new(past.filter_map(Result::ok).collect());
    }
    seen.past = read.past.clone();
    for dealer in broker.dealers() {
        let id = dealer.account.id;
        let entries = had.entry(id).or_default();
        let mut held = || -> quantika_broker::Result<Held> {
            let last = entries.last().map_or(0, |(id, _)| *id);
            let new = store.entries(id, last)?;
            if !new.is_empty() {
                Arc::make_mut(entries).extend(new);
            }
            let world = broker.world();
            let stands = dealer.standing(world)?;
            let challenge = dealer.challenge(store, &stands, world.now())?;
            let least = challenge.map(|goes| goes.least(stands.equity));
            let closes = |(id, _)| {
                let product = world.products.get(&id)?;
                Some((id, account::close_out(dealer, world, product, least)?))
            };
            Ok(Held {
                close_outs: dealer.book.positions().filter_map(closes).collect(),
                challenge,
                stands,
                days: store.days(id)?,
                orders: store.orders(id, true)?,
                entries: entries.clone(),
                dealer: dealer.clone(),
            })
        };
        match held() {
            Ok(held) => seen.held.push(held),
            Err(why) => seen.missing.push(format!("{}: {why}", dealer.account.name)),
        }
    }
    seen
}

/// What happened between two looks at the accounts that the user may not know of: an order that
/// waited filled or was given up, one that others sent filled, the margin ran out, or all of it is
/// lost.
pub fn news(had: &Seen, seen: &Seen) -> Vec<String> {
    let mut said = Vec::new();
    for held in &seen.held {
        let id = held.dealer.account.id;
        let Some(before) = had.held.iter().find(|one| one.dealer.account.id == id) else {
            continue;
        };
        let name = match seen.held.len() {
            1 => String::new(),
            _ => format!("{}: ", held.name()),
        };
        for order in &held.orders {
            let new = match before.orders.binary_search_by_key(&order.id, |one| one.id) {
                Ok(at) => before.orders[at].status == Status::Working,
                // What the user sends says itself what it came to.
                Err(_) => order.who != "you",
            };
            let over = matches!(
                order.status,
                Status::Filled | Status::Rejected | Status::Expired
            );
            if !new || !over {
                continue;
            }
            let line = held.line(order, &seen.world);
            let line = match (order.qty.is_none() && order.waits(), order.is_stop()) {
                (false, _) => line,
                (true, stop) => {
                    let what = if stop { "Stop loss" } else { "Take profit" };
                    line.replacen(&format!("Order {}", order.id), what, 1)
                }
            };
            said.push(name.clone() + &line);
        }
        let last = before.entries.last().map_or(0, |(id, _)| *id);
        let new = held.entries.iter().filter(|(id, _)| *id > last);
        let by_itself = [What::Roll, What::Expiry, What::Exercise];
        let rolls = new.filter(|(_, entry)| by_itself.contains(&entry.what));
        let products = &seen.world.products;
        said.extend(rolls.map(|(_, one)| name.clone() + &account::entry_text(one, products)));
        // As the nights go by, those that happened with nobody looking too.
        for line in &held.stands.lines {
            let soon = |one: &Held| {
                let product = seen.world.products.get(&line.product)?;
                account::expires_soon(&one.dealer.account, product, line.qty)
            };
            if soon(before).is_none() {
                said.extend(soon(held).map(|soon| name.clone() + &soon));
            }
        }
        let out = |one: &Held| one.stands.used > one.stands.equity;
        if out(held) && !out(before) {
            said.push(format!(
                "{} is out of margin: its orders may only close, and at 200% it's closed out",
                held.name()
            ));
        }
    }
    said.extend(seen.over.iter().cloned());
    said
}

/// Main, an account in euros kept in `dir`, for tests: opened 40 days ago, it holds 25 shares of
/// Apple with a stop loss and a take profit, is short 3 of the S&P 500 at a loss, made some on
/// SAP, and has an order that waits for a price and one for its market to open.
#[cfg(test)]
pub fn sample(dir: &std::path::Path) -> Seen {
    use quantika_broker::{AccountKind, offered};
    use quantika_core::time::{DAY, HOUR, now};
    use quantika_core::{AssetClass, Money, Price, Qty, Side};

    let _ = std::fs::remove_dir_all(dir);
    let mut broker = Broker::open(dir).unwrap();
    // At noon, so its first trade an hour later is on the same day whatever the time now.
    let opened = (now() - 40 * DAY).div_euclid(DAY) * DAY + 12 * HOUR;
    let money = Money::from_f64(100_000.0);
    let main = broker.open_account("Main", "EUR", AccountKind::Margin, money, opened);
    let main = main.unwrap().id;
    let shut = now() - HOUR;
    let see = |broker: &mut Broker, ts: Ts, prices: [(&str, f64); 4]| {
        let looks = prices.map(|(symbol, price)| {
            let look = Look {
                price: Price::from_f64(price),
                // The index was open when it was traded, and shut an hour ago.
                at: if symbol == "^GSPC" { ts.min(shut) } else { ts },
                delay: 0,
                open: symbol != "^GSPC" || ts < shut,
                day: None,
            };
            (symbol.to_owned(), look)
        });
        broker.look(&looks, ts).unwrap();
    };
    let trade = |broker: &mut Broker, ts: Ts, symbol: &str, way: usize, order: Order| {
        let class = match symbol {
            "^GSPC" => AssetClass::Index,
            _ => AssetClass::Equity,
        };
        let currency = if symbol == "SAP.DE" { "EUR" } else { "USD" };
        let ways = offered(symbol, class, (currency, 2), symbol).unwrap();
        broker.place(main, &ways[way], order, ts).unwrap();
    };
    let order = |side, qty, who| Order::new(side, Some(Qty::from_f64(qty)), who);
    let price = |price| Some(Price::from_f64(price));
    let first = [
        ("EUR=X", 0.9),
        ("AAPL", 340.0),
        ("SAP.DE", 180.0),
        ("^GSPC", 7400.0),
    ];
    see(&mut broker, opened + HOUR, first);
    let mut open = first;
    let ts = opened + HOUR;
    let apple = Order {
        stop_loss: price(320.0),
        take_profit: price(380.0),
        ..order(Side::Buy, 25.0, "you")
    };
    trade(&mut broker, ts, "AAPL", 0, apple);
    trade(&mut broker, ts, "SAP.DE", 0, order(Side::Buy, 50.0, "you"));
    trade(
        &mut broker,
        ts,
        "^GSPC",
        0,
        order(Side::Sell, 3.0, "claude"),
    );
    open[1].1 = 344.0;
    open[2].1 = 190.0;
    open[3].1 = 7450.0;
    let ts = shut;
    see(&mut broker, ts, open);
    trade(&mut broker, ts, "SAP.DE", 0, order(Side::Sell, 50.0, "you"));
    let waits = Order {
        limit: price(330.0),
        ..order(Side::Buy, 10.0, "you")
    };
    trade(&mut broker, ts, "AAPL", 0, waits);
    trade(&mut broker, ts, "^GSPC", 0, order(Side::Buy, 1.0, "claude"));
    see(&mut broker, now(), open);
    look(&broker, &[], &mut Read::default())
}

#[cfg(test)]
mod tests {
    use quantika_broker::{AccountKind, Event, offered};
    use quantika_core::time::{DAY, SECOND, now};
    use quantika_core::{AssetClass, Money, Side};

    use super::*;

    #[test]
    fn what_happened_since_the_last_look_is_told_once() {
        let dir = std::env::temp_dir().join(format!("quantika-news-{}", std::process::id()));
        sample(&dir);
        let mut broker = Broker::open(&dir).unwrap();
        let mut entries = Read::default();
        let mut had = look(&broker, &[], &mut entries);
        let mut told = |broker: &Broker| {
            let seen = look(broker, &[], &mut entries);
            let said = news(&had, &seen);
            had = seen;
            said
        };
        assert!(told(&broker).is_empty());
        let mut ts = now();
        let mut see = |broker: &mut Broker, symbol: &str, price: f64| {
            ts += SECOND;
            let look = Look {
                price: Price::from_f64(price),
                at: ts,
                open: true,
                ..Look::default()
            };
            broker.look(&[(symbol.to_owned(), look)], ts).unwrap();
            ts
        };

        // Apple falls through the order at 330 and the stop loss at 320.
        see(&mut broker, "AAPL", 319.0);
        let said = told(&broker);
        assert_eq!(said.len(), 2, "{said:?}");
        let says = |text: &str| said.iter().any(|one| one.contains(text));
        assert!(
            says("Stop loss: Sold ") && says(" AAPL at 320.00"),
            "{said:?}"
        );
        assert!(says(": Bought 10 AAPL at 330.00"), "{said:?}");
        assert!(told(&broker).is_empty(), "once");

        // The user knows what they sent, and not what an agent did.
        let small = (AccountKind::Margin, Money::from_f64(1_000.0));
        let ts = see(&mut broker, "EURUSD=X", 1.1);
        let small = broker.open_account("Small", "USD", small.0, small.1, ts);
        let small = small.unwrap().id;
        assert!(told(&broker).is_empty());
        let ways = offered("EURUSD=X", AssetClass::Fx, ("USD", 5), "EUR/USD").unwrap();
        let buy = |broker: &mut Broker, qty: f64, who: &str| {
            let order = Order::new(Side::Buy, Some(Qty::from_f64(qty)), who);
            broker.place(small, &ways[0], order, ts).unwrap();
        };
        buy(&mut broker, 5_000.0, "you");
        assert!(told(&broker).is_empty());
        buy(&mut broker, 15_000.0, "claude");
        let said = told(&broker);
        assert!(
            said[0].starts_with("Small: Order ") && said[0].contains("Bought 15,000"),
            "{said:?}"
        );

        // Out of margin, then with nothing left.
        see(&mut broker, "EURUSD=X", 1.075);
        let said = told(&broker);
        assert!(
            said.len() == 1 && said[0].starts_with("Small is out of margin"),
            "{said:?}"
        );
        see(&mut broker, "EURUSD=X", 1.03);
        let said = told(&broker);
        assert_eq!(said, ["Small lost all it had, and is over"]);
        assert!(told(&broker).is_empty());

        // A future says it's about to expire as the nights go by, and a CFD on one moves on.
        let contract = |month: &str, way: usize, days: i64| Product {
            expires: Some(ts / DAY * DAY + days * DAY),
            ..offered(month, AssetClass::Future, ("USD", 2), month).unwrap()[way].clone()
        };
        let (now, next) = ("MGCF27.CMX", "MGCG27.CMX");
        let ts = see(&mut broker, now, 3_600.0);
        let rich = broker.store().account("Main").unwrap().unwrap().id;
        for way in [0, 1] {
            let order = Order::new(Side::Buy, Some(Qty::from_f64(1.0)), "you");
            (broker.place(rich, &contract(now, way, 6), order, ts)).unwrap();
        }
        assert!(told(&broker).is_empty());
        let night = ts / DAY * DAY + DAY;
        broker.set_rates(["EUR", "USD"].map(|of| (of.to_owned(), 2.5)).into());
        broker.advance(&[(night, Event::Night)]).unwrap();
        let said = told(&broker);
        assert!(
            said.len() == 1 && said[0].starts_with("MGCF27 expires on "),
            "{said:?}"
        );
        assert!(told(&broker).is_empty(), "once");
        let old = broker.expiring(night + 9 * DAY).remove(0).id;
        let look = Look {
            price: Price::from_f64(3_620.0),
            at: night,
            open: true,
            ..Look::default()
        };
        broker.roll(old, &contract(next, 1, 40), look).unwrap();
        let rolled = [
            "Rolled: -1 MGCF27 CFD at 3,600.00",
            "Rolled: +1 MGCG27 CFD at 3,620.00",
        ];
        assert_eq!(told(&broker), rolled);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn one_quantika_of_those_open_shows_the_desktop_s_notices() {
        let dir = std::env::temp_dir().join(format!("quantika-herald-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (mut one, mut other) = (Accounts::new(dir.clone()), Accounts::new(dir.clone()));
        assert!(one.heralds() && one.heralds() && !other.heralds());
        drop(one);
        assert!(other.heralds(), "the next takes over");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
