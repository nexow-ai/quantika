//! The accounts together, over the file they're kept in: what people, agents and the markets do
//! to them. Each act is one transaction, so any number of windows and commands can share them.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::iter;
use std::path::Path;

use quantika_core::time::DAY;
use quantika_core::{Money, Ts};
use quantika_data::yahoo::Action;

use crate::margin::followed;
use crate::{
    Account, AccountKind, Dealer, Event, Kind, Look, Mark, Order, Product, Result, Store, World,
    rate_symbol,
};

pub struct Broker {
    store: Store,
    dealers: BTreeMap<i64, Dealer>,
    world: World,
}

type Dealers = BTreeMap<i64, Dealer>;

fn dealer(dealers: &mut Dealers, account: i64) -> Result<&mut Dealer> {
    Ok((dealers.get_mut(&account)).ok_or("That account isn't open")?)
}

/// Reads what others did since the last time.
fn refresh(store: &Store, dealers: &mut Dealers, world: &mut World) -> Result<()> {
    let open: Vec<Account> = (store.accounts()?.into_iter())
        .filter(|account| account.ended.is_none())
        .collect();
    dealers.retain(|id, _| open.iter().any(|account| account.id == *id));
    for account in open {
        let dealer = (dealers.entry(account.id)).or_insert_with(|| Dealer::new(account.clone()));
        dealer.account = account;
        dealer.refresh(store)?;
    }
    (world.products, world.marks) = (store.products()?, store.marks()?);
    world.clock = (dealers.values()).find_map(|dealer| dealer.account.clock);
    Ok(())
}

/// What's held or has orders that wait.
fn in_use<'a>(dealers: &Dealers, world: &'a World) -> impl Iterator<Item = &'a Product> {
    let mut ids = BTreeSet::new();
    for dealer in dealers.values() {
        ids.extend(dealer.book.positions().map(|(product, _)| product));
        ids.extend(dealer.orders.iter().map(|order| order.product));
    }
    ids.into_iter().filter_map(|id| world.products.get(&id))
}

/// The markets that move the accounts: first those that say what their currencies are worth, as
/// the others are worth what they say, then those held or with orders that wait.
fn watched(dealers: &Dealers, world: &World) -> Vec<String> {
    let (mut currencies, mut markets) = (BTreeSet::new(), BTreeSet::new());
    for dealer in dealers.values() {
        currencies.insert(dealer.account.currency.as_str());
        currencies.extend(dealer.book.currencies());
    }
    for product in in_use(dealers, world) {
        currencies.insert(product.pays_in());
        markets.insert(product.symbol.clone());
        markets.extend(product.underlying.clone());
    }
    currencies.remove("USD");
    let mut all: Vec<String> = (currencies.into_iter())
        .map(|currency| rate_symbol(currency).0)
        .collect();
    markets.retain(|symbol| !all.contains(symbol));
    all.extend(markets);
    all
}

/// Moves the options on `symbol` by what that did since it `was`, if they aren't trading, or it's
/// the past, which nobody knows of them: what they protect moved, and they'd look worthless or
/// ruinous next to it. No order fills at that price: they go on from the next they're seen at.
fn follow(
    store: &Store,
    world: &mut World,
    symbol: &str,
    was: Option<Look>,
    past: bool,
) -> Result<()> {
    let World {
        products, marks, ..
    } = world;
    let (Some(was), Some(now)) = (was, marks.0.get(symbol).map(|mark| mark.look)) else {
        return Ok(());
    };
    if now.at <= was.at {
        return Ok(());
    }
    let on_it = |one: &&Product| one.underlying.as_deref() == Some(symbol);
    for option in products.values().filter(on_it) {
        let Some(mark) = marks.0.get_mut(&option.symbol) else {
            continue;
        };
        let stale = past || !mark.look.open;
        let Some(price) =
            followed(option, mark.look.price, was, now).filter(|_| stale && mark.look.at < now.at)
        else {
            continue;
        };
        (mark.look.price, mark.look.open) = (price, false);
        store.save_mark(&option.symbol, mark)?;
    }
    Ok(())
}

impl Broker {
    /// The accounts kept in `dir`.
    pub fn open(dir: &Path) -> Result<Broker> {
        Broker::over(Store::open(dir)?)
    }

    pub(crate) fn over(store: Store) -> Result<Broker> {
        let mut broker = Broker {
            store,
            dealers: BTreeMap::new(),
            world: World::default(),
        };
        broker.read()?;
        Ok(broker)
    }

    /// Reads what others did since the last time.
    pub fn read(&mut self) -> Result<()> {
        let Broker {
            store,
            dealers,
            world,
        } = self;
        store.read(|store| refresh(store, dealers, world))
    }

    /// The accounts that are open, with what they hold.
    pub fn dealers(&self) -> impl Iterator<Item = &Dealer> {
        self.dealers.values()
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    /// What's kept: every account's entries, orders and days.
    pub fn store(&self) -> &Store {
        &self.store
    }

    /// The markets whose prices move the accounts, in the order they're to be looked at.
    pub fn watched(&self) -> Vec<String> {
        watched(&self.dealers, &self.world)
    }

    /// What the accounts have, or have ordered.
    pub fn in_use(&self) -> impl Iterator<Item = &Product> {
        in_use(&self.dealers, &self.world)
    }

    /// The CFDs in the accounts whose contract expires before `by`, or isn't known: they move to
    /// the next one.
    pub fn expiring(&self, by: Ts) -> Vec<Product> {
        let on = |one: &&Product| one.kind == Kind::Cfd && one.on_future();
        (in_use(&self.dealers, &self.world).filter(on))
            .filter(|one| one.expires.is_none_or(|day| day < by))
            .cloned()
            .collect()
    }

    /// Moves what every account has of `from` to the contract `to`, as `look` has it at the last
    /// time that `from` was looked at.
    pub fn roll(&mut self, from: i64, to: &Product, look: Look) -> Result<()> {
        self.act(|store, dealers, world| {
            let from = world.product(from)?.clone();
            let was = world.marks.price(&from)?;
            let mut to = to.clone();
            to.id = store.put_product(&to)?;
            world.products.insert(to.id, to.clone());
            if !watched(dealers, world).contains(&to.symbol) {
                let mark = Mark {
                    look,
                    looked: look.at,
                    doubt: None,
                };
                store.save_mark(&to.symbol, &mark)?;
                world.marks.0.insert(to.symbol.clone(), mark);
            }
            for dealer in dealers.values_mut() {
                dealer.roll(store, (&from, was), (&to, look.price), look.at)?;
            }
            Ok(())
        })
    }

    /// The midnights by `now` that some account hasn't had the interest of.
    pub fn nights(&self, now: Ts) -> Vec<Ts> {
        let last = self.dealers().map(|dealer| dealer.account.night).min();
        iter::successors(last, |night| Some(night + DAY))
            .skip(1)
            .take_while(|night| *night <= now)
            .collect()
    }

    /// Sets each central bank's rate, in percent a year, by its currency. No night is paid without.
    pub fn set_rates(&mut self, rates: HashMap<String, f64>) {
        self.world.rates = rates;
    }

    /// Notes that the market `symbol`, which is shut, opens next at `at`.
    pub fn set_opens(&mut self, symbol: &str, at: Ts) {
        self.world.opens.insert(symbol.to_owned(), at);
    }

    /// Does `act` on what's there now, all of it or, if it fails, none.
    fn act<T>(
        &mut self,
        act: impl FnOnce(&Store, &mut Dealers, &mut World) -> Result<T>,
    ) -> Result<T> {
        let Broker {
            store,
            dealers,
            world,
        } = self;
        let done = store.write(|store| {
            refresh(store, dealers, world)?;
            act(store, dealers, world)
        });
        match done {
            Ok(_) => dealers.retain(|_, dealer| dealer.account.ended.is_none()),
            Err(_) => {
                // What's in memory went further than what's kept. If it can't be read either, the
                // next act does.
                dealers.clear();
                let _ = self.read();
            }
        }
        done
    }

    pub fn open_account(
        &mut self,
        name: &str,
        currency: &str,
        kind: AccountKind,
        cash: Money,
        now: Ts,
    ) -> Result<Account> {
        let account = (self.store).open_account(name, currency, kind, cash, (now, false))?;
        self.read()?;
        Ok(account)
    }

    /// Opens an account as [`Broker::open_account`] does, in the past: it's `clock` there. All that
    /// are open in one file share their markets' prices, so there's one of these at a time.
    pub fn open_past(
        &mut self,
        name: &str,
        currency: &str,
        kind: AccountKind,
        cash: Money,
        clock: Ts,
    ) -> Result<Account> {
        self.read()?;
        if let Some(open) = self.dealers().next() {
            let open = &open.account.name;
            return Err(format!("{open} is in the past already: end it first").into());
        }
        let account = (self.store).open_account(name, currency, kind, cash, (clock, true))?;
        self.read()?;
        Ok(account)
    }

    /// Has it be `ts` for the accounts here, which are in the past.
    pub fn set_clock(&mut self, ts: Ts) -> Result<()> {
        self.act(|store, dealers, world| {
            world.clock = Some(ts);
            for dealer in dealers.values_mut() {
                dealer.account.clock = Some(ts);
                store.set_clock(dealer.account.id, ts)?;
            }
            Ok(())
        })
    }

    /// Lets commands and agents trade `account`, or no longer.
    pub fn let_agents(&mut self, account: i64, may: bool) -> Result<()> {
        self.act(|store, dealers, _| {
            dealer(dealers, account)?.account.agents = may;
            store.let_agents(account, may)
        })
    }

    /// Ends `account` for good: it can be read, and that's all.
    pub fn end(&mut self, account: i64, now: Ts) -> Result<()> {
        self.act(|store, dealers, _| dealer(dealers, account)?.end(store, now))
    }

    /// Pays `amount` into `account` in its currency, or with less than zero takes it out.
    pub fn deposit(&mut self, account: i64, amount: Money, now: Ts) -> Result<()> {
        self.act(|store, dealers, world| {
            dealer(dealers, account)?.deposit(store, world, amount, now)
        })
    }

    /// Gives `amount` of a currency for as much of another as it's worth now, which it returns.
    pub fn convert(
        &mut self,
        account: i64,
        (from, to): (&str, &str),
        amount: Money,
        now: Ts,
    ) -> Result<Money> {
        self.act(|store, dealers, world| {
            dealer(dealers, account)?.convert(store, world, (from, to), amount, now)
        })
    }

    /// Places `order` for `product` in `account`, or says why it can't be. Returns it as it
    /// stands: filled already, where the market is live.
    pub fn place(
        &mut self,
        account: i64,
        product: &Product,
        order: Order,
        now: Ts,
    ) -> Result<Order> {
        self.act(|store, dealers, world| {
            let mut product = product.clone();
            product.id = store.put_product(&product)?;
            world.products.insert(product.id, product.clone());
            dealer(dealers, account)?.place(store, world, &product, order, now)
        })
    }

    /// Changes the prices, the quantity and the time of an order that waits to those of `new`.
    pub fn change(&mut self, account: i64, order: i64, new: &Order, now: Ts) -> Result<Order> {
        self.act(|store, dealers, world| {
            dealer(dealers, account)?.change(store, world, order, new, now)
        })
    }

    pub fn cancel(&mut self, account: i64, order: i64, now: Ts) -> Result<()> {
        self.act(|store, dealers, _| dealer(dealers, account)?.cancel(store, order, now))
    }

    /// What a look at markets, each by its symbol, does to every account. Currencies come first,
    /// as the others are worth what they say.
    pub fn look(&mut self, looks: &[(String, Look)], now: Ts) -> Result<()> {
        self.act(|store, dealers, world| {
            let watched = watched(dealers, world);
            for (symbol, look) in looks {
                // The last look at one that nobody has can be from long ago: this is its first.
                if !watched.contains(symbol) {
                    world.marks.0.remove(symbol);
                }
                let was = world.marks.0.get(symbol).map(|mark| mark.look);
                let news = world.marks.see(symbol, *look, now);
                follow(store, world, symbol, was, false)?;
                if let Some(mark) = world.marks.0.get(symbol) {
                    store.save_mark(symbol, mark)?;
                }
                let Some((since, bar)) = news else {
                    continue;
                };
                for dealer in dealers.values_mut() {
                    dealer.bar(store, world, symbol, (since, bar.ts), &bar)?;
                }
            }
            for dealer in dealers.values_mut() {
                dealer.wait(store, world, now)?;
                dealer.judge(store, world, now)?;
                dealer.note_day(store, world, now)?;
            }
            Ok(())
        })
    }

    /// What happened while nobody looked, in the order it did, to every account. Of what's known
    /// already, nothing happens twice.
    pub fn advance(&mut self, events: &[(Ts, Event)]) -> Result<()> {
        self.act(|store, dealers, world| {
            for (ts, event) in events {
                match event {
                    Event::Bar(symbol, bar) => {
                        let was = world.marks.0.get(symbol).map(|mark| mark.look);
                        if was.is_some_and(|was| *ts <= was.at) {
                            continue;
                        }
                        world.marks.pass(symbol, *ts, bar);
                        follow(store, world, symbol, was, true)?;
                        for dealer in dealers.values_mut() {
                            dealer.bar(store, world, symbol, (bar.ts, *ts), bar)?;
                        }
                    }
                    Event::Action(symbol, action) => {
                        for dealer in dealers.values_mut() {
                            dealer.action(store, world, symbol, *ts, *action)?;
                        }
                        if let Action::Split(new, old) = *action {
                            world.marks.split(symbol, *ts, (new, old));
                        }
                    }
                    Event::Funding(symbol, rate) => {
                        for dealer in dealers.values_mut() {
                            dealer.fund(store, world, symbol, *ts, *rate)?;
                        }
                    }
                    Event::End(symbol, price) => {
                        for dealer in dealers.values_mut() {
                            dealer.pay_off(store, world, symbol, *price, *ts)?;
                        }
                    }
                    Event::Night => {
                        for dealer in dealers.values_mut() {
                            dealer.night(store, world, *ts)?;
                        }
                    }
                }
            }
            for (symbol, mark) in &world.marks.0 {
                store.save_mark(symbol, mark)?;
            }
            // Whatever came late, it's worth this on the day of the last price there is.
            if let Some(last) = world.marks.0.values().map(|mark| mark.look.at).max() {
                for dealer in dealers.values_mut() {
                    dealer.note_day(store, world, last)?;
                }
            }
            Ok(())
        })
    }
}
