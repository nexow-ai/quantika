//! The accounts of virtual money as they were last looked at, for the panes and the footer. A
//! thread keeps them up with their markets and sends what it sees: nothing that draws reads their
//! file, or waits for it.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::Sender;

use quantika_broker::{Broker, Day, Dealer, Entry, Order, Standing, World};
use quantika_core::Ts;

pub struct Accounts {
    /// Where they're kept: in a test, its own.
    pub dir: PathBuf,
    /// The one the app shows, by its name. With none called that, it's the first.
    pub name: String,
    /// None until they're first looked at.
    pub seen: Option<Seen>,
    /// Has them looked at again now, once something changed one.
    pub changed: Option<Sender<()>>,
}

#[derive(Default)]
pub struct Seen {
    pub world: World,
    /// Those that are open, the oldest first.
    pub held: Vec<Held>,
    /// Why anything isn't up to date.
    pub missing: Vec<String>,
}

/// An account, and all there is to show of it.
pub struct Held {
    pub dealer: Dealer,
    pub stands: Standing,
    pub days: Vec<(Ts, Day)>,
    /// Every order it ever had, the oldest first.
    pub orders: Vec<Order>,
    pub entries: Entries,
}

type Entries = Arc<Vec<(i64, Entry)>>;

impl Held {
    pub fn name(&self) -> &str {
        &self.dealer.account.name
    }

    pub fn currency(&self) -> &str {
        &self.dealer.account.currency
    }
}

impl Accounts {
    pub fn new(dir: PathBuf) -> Accounts {
        Accounts {
            dir,
            name: String::new(),
            seen: None,
            changed: None,
        }
    }

    /// The one the app shows, if there's any, and the markets it's in.
    pub fn current(&self) -> Option<(&Held, &World)> {
        let Seen { world, held, .. } = self.seen.as_ref()?;
        let named = held.iter().find(|one| one.name() == self.name);
        Some((named.or(held.first())?, world))
    }

    /// Whether there are some that nobody looked at yet.
    pub fn is_reading(&self) -> bool {
        self.seen.is_none() && self.dir.join("accounts.db").exists()
    }
}

/// How `broker`'s accounts are now, with why anything is `missing`. `had` is what it read of their
/// entries before, as only the new ones are read again.
pub fn look(broker: &Broker, missing: &[String], had: &mut HashMap<i64, Entries>) -> Seen {
    let mut seen = Seen {
        world: broker.world().clone(),
        held: Vec::new(),
        missing: missing.to_vec(),
    };
    let store = broker.store();
    for dealer in broker.dealers() {
        let id = dealer.account.id;
        let entries = had.entry(id).or_default();
        let mut held = || -> quantika_broker::Result<Held> {
            let last = entries.last().map_or(0, |(id, _)| *id);
            let new = store.entries(id, last)?;
            if !new.is_empty() {
                Arc::make_mut(entries).extend(new);
            }
            Ok(Held {
                stands: dealer.standing(broker.world())?,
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

/// Main, an account in euros kept in `dir`, for tests: opened 40 days ago, it holds 25 shares of
/// Apple with a stop loss and a take profit, is short 3 of the S&P 500 at a loss, made some on
/// SAP, and has an order that waits for a price and one for its market to open.
#[cfg(test)]
pub fn sample(dir: &std::path::Path) -> Seen {
    use quantika_broker::{AccountKind, Look, offered};
    use quantika_core::time::{DAY, HOUR, now};
    use quantika_core::{AssetClass, Money, Price, Qty, Side};

    let _ = std::fs::remove_dir_all(dir);
    let mut broker = Broker::open(dir).unwrap();
    let (opened, money) = (now() - 40 * DAY, Money::from_f64(100_000.0));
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
    look(&broker, &[], &mut HashMap::new())
}
