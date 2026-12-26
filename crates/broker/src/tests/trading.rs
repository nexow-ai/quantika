//! Orders, from the moment they're sent to what they do to an account.

use quantika_core::Bar;
use quantika_core::time::{HOUR, MINUTE, SECOND, parse_rfc3339};
use quantika_data::yahoo::Action;

use super::*;

/// An account open at a broker, and the time there.
struct Desk {
    broker: Broker,
    account: i64,
    now: Ts,
}

fn at(time: &str) -> Ts {
    parse_rfc3339(&format!("2026-12-{time}:00Z")).unwrap()
}

fn p(price: f64) -> Price {
    Price::from_f64(price)
}

fn q(qty: f64) -> Qty {
    Qty::from_f64(qty)
}

fn buy(qty: f64) -> Order {
    Order::new(Side::Buy, Some(q(qty)), "you")
}

fn sell(qty: f64) -> Order {
    Order::new(Side::Sell, Some(q(qty)), "you")
}

/// All of a position that's long.
fn sell_all() -> Order {
    Order::new(Side::Sell, None, "you")
}

/// The way `symbol` is held here: the usual one, but gold as a CFD.
fn way(symbol: &str) -> Product {
    if symbol.starts_with("binance-usdm:") {
        let found = quantika_data::perps::Perpetual {
            name: "BTC perpetual".into(),
            currency: "USDT".into(),
            leverage: 20.0,
            price: 50_000.0,
            funding: 0.0001,
            every: 8.0,
        };
        return perpetual(symbol, &found).unwrap();
    }
    if symbol.starts_with("odds:") {
        let found = quantika_data::odds::Question {
            symbol: symbol.into(),
            title: "Rejoin?".into(),
            price: 40.0,
            open: true,
            pays: None,
        };
        return outcome(symbol, &found);
    }
    if symbol.starts_with("deribit:") {
        let found = quantika_data::options::Listed {
            underlying: "deribit:BTC-PERPETUAL".into(),
            currency: "USD".into(),
            size: 1.0,
            price: 1_000.0,
        };
        return coin_option(symbol, &found).unwrap();
    }
    if let Some(terms) = quantika_data::options::Terms::of(symbol) {
        let on = if terms.root == "AAPL" { "AAPL" } else { "^SPX" };
        return option(symbol, on, "USD").unwrap();
    }
    let (class, expires) = match symbol {
        "BTC-USD" => (AssetClass::Crypto, None),
        "^GSPC" => (AssetClass::Index, None),
        "GC=F" => (AssetClass::Future, None),
        "ESZ26.CME" => (AssetClass::Future, Some(at("18T00:00"))),
        "GCZ26.CMX" => (AssetClass::Future, Some(at("29T00:00"))),
        "GCG27.CMX" => (AssetClass::Future, Some(at("29T00:00") + 57 * DAY)),
        _ if symbol.ends_with("=X") => (AssetClass::Fx, None),
        _ => (AssetClass::Equity, None),
    };
    let mut ways = offered(symbol, class, ("USD", 2), symbol).unwrap();
    let gold = usize::from(symbol.starts_with("GC"));
    Product {
        expires,
        ..ways.remove(gold)
    }
}

impl Desk {
    /// An account in euros, at 1.0716 dollars each, on a Wednesday at 15:00.
    fn open(kind: AccountKind, cash: f64) -> Desk {
        let now = at("16T15:00");
        let mut broker = Broker::over(Store::scratch()).unwrap();
        let account = broker.open_account("Main", "EUR", kind, money(cash), now);
        let account = account.unwrap().id;
        broker.set_rates([("EUR".to_owned(), 2.0), ("USD".to_owned(), 3.65)].into());
        let mut desk = Desk {
            broker,
            account,
            now,
        };
        desk.see("EUR=X", 1.0 / 1.0716);
        desk
    }

    fn margin(cash: f64) -> Desk {
        Desk::open(AccountKind::Margin, cash)
    }

    /// A look at `symbol`, live and open, a second after the last.
    fn see(&mut self, symbol: &str, price: f64) {
        self.now += SECOND;
        let look = Look {
            price: p(price),
            at: self.now,
            open: true,
            ..Look::default()
        };
        self.look(symbol, look);
    }

    fn look(&mut self, symbol: &str, look: Look) {
        self.broker
            .look(&[(symbol.to_owned(), look)], self.now)
            .unwrap();
    }

    fn send(&mut self, symbol: &str, order: Order) -> Result<Order> {
        let product = way(symbol);
        // Whatever is sent does what trying it first said.
        let known = self.broker.world().products.values();
        let known = known.filter(|one| one.symbol == symbol).map(|one| one.id);
        let trial = Order {
            placed: self.now,
            ..order.clone()
        };
        let mut found = product.clone();
        found.id = known.max().unwrap_or(0);
        let mut open = self.broker.dealers();
        let dealer = open.find(|dealer| dealer.account.id == self.account);
        let tried = dealer.map(|dealer| dealer.tried(self.broker.world(), &found, &trial));
        drop(open);
        let sent = self.broker.place(self.account, &product, order, self.now);
        let ended = self
            .broker
            .dealers()
            .all(|one| one.account.id != self.account);
        match (tried, &sent) {
            _ if ended => {} // With a challenge that it won, say.
            (Some(Ok((_, tried))), Ok(sent)) if sent.status == Status::Filled => {
                let stands = |one: Standing| (one.equity, one.used, one.reserved, one.within);
                assert_eq!(stands(tried), stands(self.stands()));
            }
            (Some(Err(tried)), Err(sent)) => assert_eq!(tried.to_string(), sent.to_string()),
            (Some(tried), sent) => assert_eq!(tried.is_ok(), sent.is_ok()),
            (None, _) => {} // It ended.
        }
        sent
    }

    fn sent(&mut self, symbol: &str, order: Order) -> Order {
        self.send(symbol, order).unwrap()
    }

    fn refused(&mut self, symbol: &str, order: Order) -> String {
        self.send(symbol, order).unwrap_err().to_string()
    }

    fn order(&self, order: &Order) -> Order {
        self.broker.store().order(order.id).unwrap().unwrap()
    }

    fn dealer(&self) -> &Dealer {
        self.broker
            .dealers()
            .find(|dealer| dealer.account.id == self.account)
            .unwrap()
    }

    /// Where the orders that wait would fill, by kind.
    fn waiting(&self) -> Vec<(Option<f64>, Option<f64>, Option<f64>)> {
        let price = |price: Option<Price>| price.map(Price::to_f64);
        let orders = self.dealer().orders.iter();
        orders
            .map(|one| (one.qty.map(Qty::to_f64), price(one.stop), price(one.limit)))
            .collect()
    }

    fn held(&self, symbol: &str) -> f64 {
        let products = &self.broker.world().products;
        let held = self.dealer().book.positions();
        held.filter(|(id, _)| products[id].symbol == symbol)
            .map(|(_, one)| one.qty.to_f64())
            .sum()
    }

    fn stands(&self) -> Standing {
        self.dealer().standing(self.broker.world()).unwrap()
    }

    /// To the cent, as a float says it.
    fn cash(&self, currency: &str) -> f64 {
        (self.dealer().book.cash(currency).to_f64() * 100.0).round() / 100.0
    }
}

#[test]
fn an_order_on_a_live_market_fills_as_its_sent_at_the_price_now() {
    let mut desk = Desk::margin(10_000.0);
    desk.see("AAPL", 345.67);
    let order = desk.sent("AAPL", buy(10.0));
    assert_eq!(
        (order.status, order.price),
        (Status::Filled, Some(p(345.67)))
    );
    assert_eq!((desk.held("AAPL"), desk.cash("USD")), (10.0, -3456.70));
    // A price that's a while old isn't the price now: the next one is.
    desk.now += 2 * MINUTE;
    let order = desk.sent("AAPL", sell_all());
    assert_eq!(order.status, Status::Working);
    desk.see("AAPL", 350.0);
    assert_eq!(desk.order(&order).price, Some(p(350.0)));
    assert_eq!((desk.held("AAPL"), desk.cash("USD")), (0.0, 43.30));
    let made = desk.stands();
    close(made.closed, money(43.30 / 1.0716), 0.001, "in euros");
    assert_eq!(made.used, Money::ZERO);
}

#[test]
fn on_a_late_market_an_order_waits_for_the_price_of_the_moment_it_was_sent() {
    let mut desk = Desk::margin(10_000.0);
    let late = |price: f64, time: &str| Look {
        price: p(price),
        at: at(time),
        delay: 15 * MINUTE,
        open: true,
        day: None,
    };
    desk.now = at("16T15:15");
    desk.look("AAPL", late(100.0, "16T15:00"));
    let order = desk.sent("AAPL", buy(10.0));
    assert_eq!(order.status, Status::Working);
    for (now, price, time) in [
        ("16T15:20", 101.0, "16T15:05"),
        ("16T15:29", 102.0, "16T15:14"),
    ] {
        desk.now = at(now);
        desk.look("AAPL", late(price, time));
        assert_eq!(
            desk.order(&order).status,
            Status::Working,
            "that was before it was sent"
        );
    }
    desk.now = at("16T15:31");
    desk.look("AAPL", late(103.0, "16T15:16"));
    let order = desk.order(&order);
    assert_eq!(
        (order.price, order.done),
        (Some(p(103.0)), Some(at("16T15:16")))
    );

    // With nothing traded since, the last price still stands, once that's sure.
    let order = desk.sent("AAPL", sell_all());
    desk.now = at("16T15:50");
    desk.look("AAPL", late(103.0, "16T15:16"));
    assert_eq!(desk.order(&order).status, Status::Working);
    desk.now = at("16T15:51");
    desk.look("AAPL", late(103.0, "16T15:16"));
    assert_eq!(desk.order(&order).price, Some(p(103.0)));
}

#[test]
fn on_a_shut_market_it_waits_for_the_next_session_and_fills_at_its_open() {
    let mut desk = Desk::margin(10_000.0);
    let look = |price: f64, time: &str, open: bool, day: [f64; 3]| Look {
        price: p(price),
        at: at(time),
        delay: 15 * MINUTE,
        open,
        day: Some(day.map(p)),
    };
    let wednesday = [100.0, 106.0, 99.0];
    desk.now = at("16T22:00");
    desk.look("AAPL", look(105.0, "16T21:00", false, wednesday));
    let order = desk.sent("AAPL", buy(10.0));
    let over = Order {
        until: Some(at("17T00:00")),
        ..buy(1.0)
    };
    let over = desk.sent("AAPL", over);
    // Open since 14:30, though its first price isn't here yet.
    desk.now = at("17T14:44");
    desk.look("AAPL", look(105.0, "16T21:00", true, wednesday));
    assert_eq!(desk.order(&order).status, Status::Working);
    let expired = desk.order(&over);
    assert_eq!(
        (expired.status, expired.done),
        (Status::Expired, over.until)
    );
    desk.now = at("17T14:47");
    desk.look("AAPL", look(111.0, "17T14:32", true, [110.0, 112.0, 109.0]));
    assert_eq!(
        desk.order(&order).price,
        Some(p(110.0)),
        "the open, not what came after"
    );
}

#[test]
fn a_position_has_one_stop_loss_and_one_take_profit_and_either_ends_the_other() {
    let mut desk = Desk::margin(100_000.0);
    desk.see("AAPL", 100.0);
    let with = |order: Order, stop: f64, target: f64| Order {
        stop_loss: Some(p(stop)),
        take_profit: Some(p(target)),
        ..order
    };
    desk.sent("AAPL", with(buy(10.0), 95.0, 110.0));
    assert_eq!(
        desk.waiting(),
        [(None, None, Some(110.0)), (None, Some(95.0), None)]
    );
    // More, with others: they replace those, and are for all of it.
    desk.sent("AAPL", with(buy(5.0), 96.0, 111.0));
    assert_eq!(
        desk.waiting(),
        [(None, None, Some(111.0)), (None, Some(96.0), None)]
    );
    desk.see("AAPL", 97.0);
    desk.see("AAPL", 95.5);
    assert_eq!((desk.held("AAPL"), desk.waiting()), (0.0, vec![]));
    let orders = desk.broker.store().orders(desk.account, true).unwrap();
    let [.., target, stop] = &orders[..] else {
        panic!("{orders:?}")
    };
    assert_eq!((stop.status, stop.price), (Status::Filled, Some(p(96.0))));
    assert_eq!(
        (target.status, target.reason.as_str()),
        (Status::Cancelled, "Its position was closed")
    );

    // One's changed by placing another, and taken away by cancelling it.
    desk.sent("AAPL", with(sell(10.0), 105.0, 80.0));
    let back = |stop: f64| Order {
        stop: Some(p(stop)),
        ..Order::new(Side::Buy, None, "you")
    };
    let stop = desk.sent("AAPL", back(103.0));
    assert_eq!(
        desk.waiting(),
        [(None, None, Some(80.0)), (None, Some(103.0), None)]
    );
    desk.broker.cancel(desk.account, stop.id, desk.now).unwrap();
    assert_eq!(desk.waiting(), [(None, None, Some(80.0))]);
    // A gap past it fills at what the market opens at.
    desk.sent("AAPL", back(103.0));
    desk.now += HOUR;
    desk.see("AAPL", 104.0);
    assert_eq!((desk.held("AAPL"), desk.waiting()), (0.0, vec![]));
}

#[test]
fn an_order_that_closes_never_opens_the_other_way() {
    let mut desk = Desk::margin(100_000.0);
    desk.see("AAPL", 100.0);
    desk.sent("AAPL", buy(10.0));
    let limit = |qty: f64, limit: f64| Order {
        limit: Some(p(limit)),
        ..sell(qty)
    };
    let first = desk.sent("AAPL", limit(6.0, 105.0));
    let second = desk.sent("AAPL", limit(6.0, 106.0));
    let third = desk.sent("AAPL", limit(1.0, 107.0));
    desk.see("AAPL", 106.0);
    assert_eq!(desk.order(&first).status, Status::Filled);
    assert_eq!(
        desk.order(&second).status,
        Status::Filled,
        "for the 4 that were left"
    );
    assert_eq!(
        (desk.held("AAPL"), desk.order(&third).status),
        (0.0, Status::Cancelled)
    );
    // One for more than is held turns it round, and says so by its size.
    desk.sent("AAPL", buy(10.0));
    desk.sent("AAPL", sell(25.0));
    assert_eq!(desk.held("AAPL"), -15.0);
}

#[test]
fn one_sent_to_open_that_only_closes_by_then_leaves_no_stop_loss() {
    let mut desk = Desk::margin(100_000.0);
    desk.see("AAPL", 100.0);
    let dips = Order {
        limit: Some(p(98.0)),
        stop_loss: Some(p(90.0)),
        take_profit: Some(p(110.0)),
        ..buy(5.0)
    };
    desk.sent("AAPL", dips);
    desk.sent("AAPL", sell(10.0));
    desk.see("AAPL", 97.0);
    assert_eq!((desk.held("AAPL"), desk.waiting()), (-5.0, vec![]));
}

#[test]
fn a_trailing_stop_is_kept_as_it_moves() {
    let mut desk = Desk::margin(100_000.0);
    desk.see("AAPL", 100.0);
    desk.sent("AAPL", buy(10.0));
    let trail = Order {
        trail: Some(p(5.0)),
        ..sell_all()
    };
    let trail = desk.sent("AAPL", trail);
    assert_eq!(trail.stop, Some(p(95.0)), "from the price now");
    for (price, stop) in [(108.0, 103.0), (104.0, 103.0), (109.0, 104.0)] {
        desk.see("AAPL", price);
        assert_eq!(desk.order(&trail).stop, Some(p(stop)));
    }
    desk.see("AAPL", 103.5);
    assert_eq!(desk.order(&trail).price, Some(p(104.0)));
}

#[test]
fn an_order_that_makes_no_sense_or_costs_too_much_is_refused_with_the_reason() {
    let mut desk = Desk::margin(1_000.0);
    assert!(
        desk.refused("AAPL", buy(1.0))
            .contains("no price for AAPL yet")
    );
    desk.see("AAPL", 100.0);
    let price = |price: f64| Some(p(price));
    for (order, why) in [
        (buy(0.0), "How many?"),
        (buy(-1.0), "How many?"),
        (sell_all(), "There's no AAPL to sell"),
        (buy(0.001), "An order is for 1 USD or more"),
        (buy(1e14), "less than 1e15"),
        (
            Order {
                stop: price(99.0),
                ..buy(1.0)
            },
            "A stop to buy goes over the price, which is 100",
        ),
        (
            Order {
                stop: price(101.0),
                ..sell(1.0)
            },
            "A stop to sell goes under the price",
        ),
        (
            Order {
                limit: price(-1.0),
                ..buy(1.0)
            },
            "A price is over 0",
        ),
        (
            Order {
                stop_loss: price(101.0),
                ..buy(1.0)
            },
            "The stop loss goes under 100, not at 101",
        ),
        (
            Order {
                take_profit: price(90.0),
                ..buy(1.0)
            },
            "The take profit goes over 100, not at 90",
        ),
        (
            Order {
                stop_loss: price(99.0),
                ..sell(1.0)
            },
            "The stop loss goes over 100, not at 99",
        ),
        (
            Order {
                until: Some(desk.now),
                ..buy(1.0)
            },
            "That time is over",
        ),
        (
            buy(30.0),
            "Needs 1,399.78 EUR of margin and 1,000.00 EUR is free: you can buy 21",
        ),
        (sell(30.0), "you can sell 21"),
    ] {
        let said = desk.refused("AAPL", order);
        assert!(said.contains(why), "{said:?} isn't {why:?}");
    }
    assert_eq!(desk.broker.store().orders(desk.account, true).unwrap(), []);
    // One that waits holds its margin; one that closes needs none, however little is left.
    desk.sent("AAPL", buy(15.0));
    let waits = Order {
        limit: price(90.0),
        ..buy(5.0)
    };
    desk.sent("AAPL", waits);
    close(
        desk.stands().reserved,
        money(5.0 * 45.0 / 1.0716),
        0.001,
        "held for it",
    );
    let said = desk.refused("AAPL", buy(5.0));
    assert!(said.contains("90.15 EUR is free: you can buy 1"), "{said}");
    // To turn it round takes only what the other side is more.
    let said = desk.refused("AAPL", sell(40.0));
    assert!(said.contains("you can sell 31"), "{said}");
    assert_eq!(desk.sent("AAPL", sell(31.0)).status, Status::Filled);
}

#[test]
fn an_order_that_cant_be_paid_for_once_its_reached_is_rejected() {
    let mut desk = Desk::margin(1_000.0);
    desk.see("AAPL", 100.0);
    desk.see("BTC-USD", 1_000.0);
    let rises = Order {
        stop: Some(p(110.0)),
        ..buy(9.0)
    };
    let rises = desk.sent("AAPL", rises);
    desk.sent("BTC-USD", buy(1.0));
    desk.see("BTC-USD", 850.0);
    desk.see("AAPL", 111.0);
    let order = desk.order(&rises);
    assert_eq!(order.status, Status::Rejected);
    assert!(
        order.reason.starts_with("Needs 466.13 EUR of margin and"),
        "{}",
        order.reason
    );
    assert_eq!((desk.held("AAPL"), desk.waiting()), (0.0, vec![]));
}

#[test]
fn a_cash_account_owns_what_it_buys_and_owes_nothing() {
    let mut desk = Desk::open(AccountKind::Cash, 1_000.0);
    desk.see("AAPL", 100.0);
    desk.see("^GSPC", 7_430.0);
    assert!(
        desk.refused("^GSPC", buy(0.01))
            .contains("nobody owns a CFD")
    );
    assert!(
        desk.refused("EUR=X", buy(1.0))
            .contains("nobody owns a pair")
    );
    assert!(
        desk.refused("AAPL", sell(1.0))
            .contains("only sells what it has: 0 AAPL")
    );
    let said = desk.refused("AAPL", buy(11.0));
    assert_eq!(
        said,
        "Costs 1,026.50 EUR and 1,000.00 EUR is there: you can buy 10"
    );
    // Its euros are converted for it.
    desk.sent("AAPL", buy(10.0));
    assert_eq!((desk.cash("USD"), desk.cash("EUR")), (0.0, 66.82));
    desk.sent("AAPL", sell(4.0));
    assert_eq!(desk.cash("USD"), 400.0);
    let usd = |desk: &mut Desk, amount: f64| {
        desk.broker
            .convert(desk.account, ("USD", "EUR"), money(amount), desk.now)
    };
    let said = usd(&mut desk, 401.0).unwrap_err().to_string();
    assert_eq!(said, "There's 400.00 USD to convert");
    assert_eq!(usd(&mut desk, 200.0).unwrap(), money(186.64));
    let mut pay = |amount: f64| desk.broker.deposit(desk.account, money(amount), desk.now);
    assert_eq!(
        pay(-300.0).unwrap_err().to_string(),
        "253.46 EUR can be taken out"
    );
    pay(-253.46).unwrap();
    assert_eq!(
        (desk.cash("EUR"), desk.stands().borrowed.0),
        (0.0, Money::ZERO)
    );
}

#[test]
fn an_account_out_of_margin_is_closed_one_position_at_a_time_and_never_owes_the_broker() {
    let mut desk = Desk::margin(10_000.0);
    desk.see("^GSPC", 7_000.0);
    desk.see("GC=F", 3_600.0);
    desk.sent("^GSPC", buy(20.0));
    desk.sent("GC=F", buy(5.0));
    desk.see("^GSPC", 6_700.0);
    assert!(desk.stands().free() < Money::ZERO, "a margin call");
    assert_eq!(desk.held("^GSPC"), 20.0);
    assert!(desk.refused("GC=F", buy(1.0)).contains("0.00 EUR is free"));
    desk.see("^GSPC", 6_640.0);
    assert_eq!((desk.held("^GSPC"), desk.held("GC=F")), (0.0, 5.0));
    let orders = desk.broker.store().orders(desk.account, true).unwrap();
    let closed = orders.last().unwrap();
    assert_eq!(
        (closed.who.as_str(), closed.reason.as_str()),
        ("broker", "Its margin ran out")
    );
    assert!(desk.stands().level().unwrap() > 1.0);

    // Gold opens so low on Monday that the account is worth less than nothing.
    let waits = Order {
        limit: Some(p(6_000.0)),
        ..buy(0.1)
    };
    let waits = desk.sent("^GSPC", waits);
    desk.now += 10 * HOUR;
    desk.see("GC=F", 2_800.0);
    desk.see("GC=F", 2_800.0);
    assert!(desk.broker.dealers().next().is_none(), "it ended");
    let store = desk.broker.store();
    assert!(store.accounts().unwrap()[0].ended.is_some());
    assert_eq!(desk.order(&waits).status, Status::Cancelled);
    let book = store.book(desk.account).unwrap();
    assert_eq!(
        (book.cash("EUR"), book.cash("USD")),
        (Money::ZERO, Money::ZERO)
    );
    let entries = store.entries(desk.account, 0).unwrap();
    let last = &entries.last().unwrap().1;
    assert_eq!(last.what, What::WriteOff);
    assert!(last.postings[0].amount > money(300.0), "{last:?}");
    assert!(desk.send("GC=F", buy(1.0)).is_err());
}

#[test]
fn a_position_whose_market_is_shut_is_closed_as_it_opens() {
    let mut desk = Desk::margin(10_000.0);
    desk.see("^GSPC", 7_000.0);
    desk.see("BTC-USD", 10_000.0);
    desk.sent("^GSPC", buy(20.0));
    desk.sent("BTC-USD", buy(0.5));
    let shut = Look {
        price: p(6_580.0),
        at: desk.now + SECOND,
        open: false,
        ..Look::default()
    };
    desk.now += 2 * SECOND;
    desk.look("^GSPC", shut);
    // The coin made it no loss, but it's all that can be closed.
    assert_eq!((desk.held("^GSPC"), desk.held("BTC-USD")), (20.0, 0.0));
    desk.see("BTC-USD", 10_001.0);
    assert_eq!(desk.held("^GSPC"), 20.0);
    desk.see("^GSPC", 6_570.0);
    assert_eq!(desk.held("^GSPC"), 0.0);
}

#[test]
fn a_currency_owed_is_paid_back_once_margin_runs_out() {
    let mut desk = Desk::margin(10_000.0);
    let convert = |desk: &mut Desk, amount: f64| {
        desk.broker
            .convert(desk.account, ("EUR", "USD"), money(amount), desk.now)
    };
    let said = convert(&mut desk, 400_000.0).unwrap_err().to_string();
    assert_eq!(said, "That takes 2,999.87 EUR more of margin than is free");
    convert(&mut desk, 210_000.0).unwrap();
    assert_eq!(desk.cash("EUR"), -200_000.0);
    desk.see("EUR=X", 1.0 / 1.0716 * 0.96);
    let now = desk.stands();
    assert_eq!((now.used, now.borrowed.0), (Money::ZERO, Money::ZERO));
    close(
        now.equity,
        money(10_000.0 - 210_000.0 * 0.04),
        0.1,
        "it lost the 4%",
    );
    assert_eq!(desk.cash("EUR"), 0.0);
}

/// Bars of a minute from `start`, each opening where the last closed.
fn minutes(start: &str, closes: &[f64]) -> Vec<(Ts, Event)> {
    let start = at(start);
    let bar = |(i, pair): (usize, &[f64])| {
        let ts = start + i as i64 * MINUTE;
        let bar = Bar {
            open: p(pair[0]),
            high: p(pair[0].max(pair[1])),
            low: p(pair[0].min(pair[1])),
            ..prices::point(ts, p(pair[1]))
        };
        (ts + MINUTE, Event::Bar("AAPL".to_owned(), bar))
    };
    closes.windows(2).enumerate().map(bar).collect()
}

#[test]
fn a_stop_loss_reached_in_the_bar_that_opened_its_position_is_taken_to_have_come_after() {
    let mut desk = Desk::margin(10_000.0);
    desk.see("AAPL", 101.0);
    let dips = Order {
        limit: Some(p(100.0)),
        stop_loss: Some(p(98.0)),
        take_profit: Some(p(100.5)),
        ..buy(10.0)
    };
    let dips = desk.sent("AAPL", dips);
    let bar = Bar {
        open: p(101.0),
        high: p(102.0),
        low: p(97.0),
        ..prices::point(at("16T15:01"), p(101.5))
    };
    let event = Event::Bar("AAPL".to_owned(), bar);
    desk.broker.advance(&[(at("16T15:02"), event)]).unwrap();
    assert_eq!(desk.order(&dips).price, Some(p(100.0)));
    assert_eq!((desk.held("AAPL"), desk.waiting()), (0.0, vec![]));
    close(
        desk.stands().closed,
        money(-20.0 / 1.0716),
        0.001,
        "2 a share",
    );
}

#[test]
fn looking_all_along_or_catching_up_at_once_in_parts_or_twice_is_the_same() {
    for seed in 0..5 {
        let mut random = Random(seed);
        let mut price = 100.0;
        let walk: Vec<f64> = std::iter::once(price)
            .chain((0..400).map(|_| {
                price = (price * (1.0 + random.around() * 0.01) * 100.0).round() / 100.0;
                price
            }))
            .collect();
        let desk = || {
            let mut desk = Desk::margin(10_000.0);
            desk.see("AAPL", 100.0);
            let order = |order: Order, stop: f64, target: f64| Order {
                stop_loss: Some(p(stop)),
                take_profit: Some(p(target)),
                ..order
            };
            let limit = |order: Order, limit: f64| Order {
                limit: Some(p(limit)),
                ..order
            };
            desk.sent("AAPL", order(limit(buy(20.0), 98.0), 95.0, 103.0));
            desk.sent("AAPL", order(limit(buy(20.0), 94.0), 91.0, 99.0));
            desk.sent("AAPL", limit(sell(70.0), 104.0));
            let trail = Order {
                trail: Some(p(2.5)),
                ..buy(5.0)
            };
            desk.sent("AAPL", trail);
            desk
        };
        let events = minutes("16T15:01", &walk);
        let state = |desk: &Desk| {
            let store = desk.broker.store();
            let entries = store.entries(desk.account, 0).unwrap();
            // Its own opening has the time it was opened at, to the nanosecond.
            let fills: Vec<_> = entries
                .into_iter()
                .skip(1)
                .map(|(_, entry)| entry)
                .collect();
            (
                fills,
                store.orders(desk.account, true).unwrap(),
                desk.dealer().book.clone(),
            )
        };

        let mut whole = desk();
        whole.broker.advance(&events).unwrap();
        let expected = state(&whole);
        whole.broker.advance(&events).unwrap();
        assert_eq!(state(&whole), expected, "twice, seed {seed}");

        let mut parts = desk();
        let half = random.below(400) as usize;
        parts.broker.advance(&events[..half]).unwrap();
        parts.broker.advance(&events[half..]).unwrap();
        assert_eq!(state(&parts), expected, "in two parts, seed {seed}");

        let mut live = desk();
        for (ts, price) in events.iter().map(|(ts, _)| *ts).zip(&walk[1..]) {
            live.now = ts;
            let look = Look {
                price: p(*price),
                at: ts,
                open: true,
                ..Look::default()
            };
            live.look("AAPL", look);
        }
        let (fills, orders, book) = state(&live);
        let prices = |orders: &[Order]| -> Vec<_> {
            orders
                .iter()
                .map(|order| (order.status, order.price))
                .collect()
        };
        assert_eq!(prices(&orders), prices(&expected.1), "live, seed {seed}");
        assert_eq!((fills.len(), book), (expected.0.len(), expected.2.clone()));
    }
}

#[test]
fn a_dividend_a_split_and_a_night_come_once_and_as_they_were_held() {
    let mut desk = Desk::margin(100_000.0);
    desk.see("AAPL", 100.0);
    desk.sent("AAPL", buy(100.0));
    let stop = Order {
        stop: Some(p(80.0)),
        ..sell_all()
    };
    let stop = desk.sent("AAPL", stop);
    let dips = Order {
        limit: Some(p(90.0)),
        stop_loss: Some(p(85.0)),
        ..buy(10.0)
    };
    let dips = desk.sent("AAPL", dips);

    let open = at("17T14:30");
    let paid = |amount| Event::Action("AAPL".to_owned(), Action::Dividend(amount));
    let split = Event::Action("AAPL".to_owned(), Action::Split(4, 1));
    let night = (at("17T00:00"), Event::Night);
    let events = [night, (open, paid(0.26)), (open, split.clone())];
    for _ in 0..2 {
        desk.broker.advance(&events).unwrap();
        assert_eq!(desk.held("AAPL"), 400.0);
        // 10,000 dollars owed, and 100,000 euros earning, for a night.
        assert_eq!(desk.cash("USD"), -10_000.0 - 1.0 + 26.0);
        assert_eq!(desk.cash("EUR"), 100_000.0 + 5.48);
    }
    assert_eq!(desk.order(&stop).stop, Some(p(20.0)));
    let dips = desk.order(&dips);
    let prices = (dips.qty, dips.limit, dips.stop_loss);
    assert_eq!(prices, (Some(q(40.0)), Some(p(22.5)), Some(p(21.25))));
    let world = desk.broker.world();
    assert_eq!(world.marks.0["AAPL"].look.price, p(25.0));
    // The price after it is no fall, and one heard of a day late is for who held it then.
    desk.now = open + MINUTE;
    desk.see("AAPL", 24.0);
    assert_eq!(desk.held("AAPL"), 400.0);
    desk.sent("AAPL", sell_all());
    let before = desk.cash("USD");
    let late = Event::Action("AAPL".to_owned(), Action::Dividend(0.1));
    desk.broker.advance(&[(at("17T14:31"), late)]).unwrap();
    assert_eq!(desk.cash("USD"), before, "that day's is paid already");

    desk.broker.set_rates(HashMap::new());
    let night = [(at("18T00:00"), Event::Night)];
    let said = desk.broker.advance(&night).unwrap_err().to_string();
    assert!(said.contains("rates"), "{said}");
    assert_eq!(
        desk.dealer().account.night,
        at("17T00:00"),
        "it's still to come"
    );
    let days = desk.broker.store().days(desk.account).unwrap();
    let days: Vec<_> = days.iter().map(|(day, _)| *day).collect();
    assert_eq!(days, [at("16T00:00"), at("17T00:00")]);
}

#[test]
fn a_future_pays_what_it_made_every_night_until_it_expires() {
    let es = "ESZ26.CME";
    let mut desk = Desk::margin(100_000.0);
    desk.see(es, 7_000.0);
    assert!(desk.refused(es, buy(0.5)).contains("whole contracts"));
    assert!(desk.refused(es, buy(5.0)).ends_with("you can buy 4"));
    desk.sent(
        es,
        Order {
            stop_loss: Some(p(6_900.0)),
            ..buy(2.0)
        },
    );
    // 50 dollars a point: 7.6% of 700,000, and nothing's paid.
    close(desk.stands().used, money(53_200.0 / 1.0716), 0.01, "margin");
    assert_eq!(desk.cash("USD"), 0.0);
    let night = |desk: &mut Desk, time: &str| {
        desk.now = at(time);
        desk.broker.advance(&[(desk.now, Event::Night)]).unwrap();
    };
    let result = |desk: &Desk| desk.stands().lines[0].result;

    desk.see(es, 7_010.0);
    let (worth, made) = (desk.stands().equity, result(&desk));
    night(&mut desk, "17T00:00");
    assert_eq!(desk.cash("USD"), 1_000.0);
    // What it made since it was bought still shows, and it's worth the same but for the interest.
    assert_eq!(result(&desk), made);
    close(desk.stands().equity, worth + money(5.48), 0.01, "worth");
    night(&mut desk, "17T00:00");
    assert_eq!(desk.cash("USD"), 1_000.0, "once");

    // A contract is sold at a loss of 500, and the 500 it was paid go back too.
    desk.see(es, 6_990.0);
    desk.sent(es, sell(1.0));
    assert_eq!(desk.cash("USD"), 0.0);
    close(result(&desk), money(-500.0 / 1.0716), 0.01, "the other's");
    let (closed, product) = (desk.stands().closed, desk.stands().lines[0].product);
    close(closed, money(-500.0 / 1.0716), 0.01, "what's closed");

    // It trades through its last day, and is over with it.
    night(&mut desk, "18T00:00");
    desk.see(es, 7_020.0);
    let waits = desk.sent(
        es,
        Order {
            limit: Some(p(6_000.0)),
            ..buy(1.0)
        },
    );
    night(&mut desk, "19T00:00");
    assert_eq!((desk.held(es), desk.stands().used), (0.0, Money::ZERO));
    assert_eq!(desk.waiting(), []);
    let waits = desk.order(&waits);
    let over = (Status::Cancelled, "It expired".to_owned());
    assert_eq!((waits.status, waits.reason), over);
    let orders = desk.broker.store().orders(desk.account, true).unwrap();
    let closing = orders.iter().rev().find(|one| one.who == "broker");
    assert_eq!(closing.unwrap().reason, "It expired");
    // 1,000 on the one that was left, and 500 lost on the other.
    let gained: Money =
        (desk.dealer().book.of(Ledger::Gain)).fold(Money::ZERO, |sum, (.., amount)| sum - amount);
    assert_eq!(gained, money(500.0));
    let owed = desk.dealer().book.of(Ledger::Owed).count();
    assert_eq!(
        (owed, desk.dealer().book.position(product).qty),
        (0, Qty::ZERO)
    );
    assert!(desk.refused(es, buy(1.0)).contains("expired on 2026-12-18"));
}

#[test]
fn a_perpetual_s_longs_pay_its_shorts_what_they_had_then() {
    let coin = "binance-usdm:BTCUSDT";
    let funded = |time: &str, rate| (at(time), Event::Funding(coin.to_owned(), rate));
    for (order, sign) in [(buy(0.5), 1.0), (sell(0.5), -1.0)] {
        let mut desk = Desk::margin(10_000.0);
        desk.see("USDT-USD", 1.0);
        desk.see(coin, 50_000.0);
        desk.sent(coin, order);
        let now = desk.stands();
        close(now.used, money(25_000.0 / 20.0 / 1.0716), 0.01, "20 times");
        assert_eq!(desk.cash("USDT"), 0.0, "it costs nothing");
        // It's not for who bought it afterwards, and each time is paid once.
        let events = [
            funded("16T08:00", 0.01),
            funded("16T16:00", 0.0001),
            funded("17T00:00", -0.0002),
        ];
        for _ in 0..2 {
            desk.now = at("17T00:00");
            desk.broker.advance(&events).unwrap();
            assert_eq!(desk.cash("USDT"), sign * (-2.5 + 5.0));
        }
        desk.broker
            .advance(&[(at("17T00:00"), Event::Night)])
            .unwrap();
        // Its night's interest is in its funding, but for what that paid.
        assert_eq!(desk.cash("USDT"), sign * 2.5);
        // Too much of it isn't lent for.
        assert!(desk.refused(coin, buy(5.0)).contains("you can buy"));
    }
}

#[test]
fn an_answer_pays_a_dollar_or_nothing_and_no_more_is_risked() {
    let question = "odds:KXEUUK-25-34";
    let decided = |pays| {
        let event = Event::End(question.to_owned(), p(pays));
        (at("17T12:00"), event)
    };
    // A thousand at 40 cents: 400 dollars for, or 600 against, and what each ends with.
    for (order, ties, pays, made) in [
        (buy(1_000.0), 400.0, 100.0, 600.0),
        (buy(1_000.0), 400.0, 0.0, -400.0),
        (sell(1_000.0), 600.0, 100.0, -600.0),
        (sell(1_000.0), 600.0, 0.0, 400.0),
    ] {
        let mut desk = Desk::margin(10_000.0);
        desk.see(question, 40.0);
        desk.sent(question, order.clone());
        close(desk.stands().used, money(ties / 1.0716), 0.02, "at risk");
        let rest = desk.sent(
            question,
            Order {
                limit: Some(p(30.0)),
                ..buy(10.0)
            },
        );
        let before = desk.cash("USD");
        desk.now = at("17T12:00");
        for _ in 0..2 {
            desk.broker.advance(&[decided(pays)]).unwrap();
        }
        let paid = desk.cash("USD") - before;
        assert_eq!(
            (desk.held(question), paid),
            (0.0, order.side.sign() as f64 * 10.0 * pays)
        );
        close(desk.stands().closed, money(made / 1.0716), 0.01, "made");
        assert_eq!(desk.order(&rest).reason, "It was decided");
    }
    // Nobody bets more than they have, and a cash account only for an answer.
    let mut desk = Desk::open(AccountKind::Cash, 1_000.0);
    desk.see(question, 40.0);
    assert!(
        desk.refused(question, buy(5_000.0))
            .contains("you can buy 2,67")
    );
    assert!(
        desk.refused(question, sell(1.0))
            .contains("only sells what it has")
    );
}

#[test]
fn an_option_on_a_coin_ends_at_eight_at_its_venue_s_price() {
    let (call, coin) = ("deribit:BTC-17DEC26-50000-C", "deribit:BTC-PERPETUAL");
    let mut desk = Desk::margin(100_000.0);
    desk.see(coin, 50_000.0);
    desk.see(call, 1_000.0);
    desk.sent(call, sell(0.5));
    let used = desk.stands().used.to_f64() * 1.0716;
    assert!(
        (4_000.0..5_100.0).contains(&used),
        "10,000 a coin, less its price: {used}"
    );
    desk.now = at("17T07:59");
    desk.see(call, 1_200.0);
    // Its venue takes a while to say, and midnight doesn't end it.
    desk.now = at("17T08:01");
    assert!(desk.refused(call, buy(0.5)).contains("expired"));
    let events = [
        (at("17T00:00"), Event::Night),
        (at("18T00:00"), Event::Night),
    ];
    desk.broker.advance(&events).unwrap();
    assert_eq!(desk.held(call), -0.5);
    let before = desk.cash("USD");
    let end = Event::End(call.to_owned(), p(1_500.0));
    desk.broker.advance(&[(at("17T08:00"), end)]).unwrap();
    assert_eq!((desk.held(call), desk.cash("USD") - before), (0.0, -750.0));
}

#[test]
fn an_option_that_ends_over_its_strike_delivers_the_shares() {
    let (call, put) = ("AAPL261218C00100000", "AAPL261218P00100000");
    let night = |desk: &mut Desk, time: &str| {
        desk.now = at(time);
        desk.broker.advance(&[(desk.now, Event::Night)]).unwrap();
    };
    // Each option, bought or sold, where Apple ends, and the shares and dollars that leaves.
    for (symbol, qty, ends, shares, cash) in [
        (call, 2.0, 107.0, 200.0, -1_000.0 - 20_000.0),
        (call, 2.0, 99.0, 0.0, -1_000.0),
        (call, -1.0, 107.0, -100.0, 500.0 + 10_000.0),
        (put, 1.0, 91.0, -100.0, -500.0 + 10_000.0),
        (put, -2.0, 91.0, 200.0, 1_000.0 - 20_000.0),
        (put, -2.0, 100.0, 0.0, 1_000.0),
    ] {
        let mut desk = Desk::margin(100_000.0);
        desk.see("AAPL", 100.0);
        desk.see(symbol, 5.0);
        assert!(
            desk.refused(symbol, buy(0.5))
                .starts_with("An option is traded in whole")
        );
        desk.sent(symbol, if qty > 0.0 { buy(qty) } else { sell(-qty) });
        assert_eq!(desk.cash("USD"), -500.0 * qty, "100 of each");
        let waits = desk.sent(
            symbol,
            Order {
                limit: Some(p(50.0)),
                ..sell(1.0)
            },
        );
        night(&mut desk, "18T00:00");
        assert_eq!(desk.held(symbol), qty, "it trades for all of its last day");
        let before = desk.cash("USD");
        desk.now = at("18T20:00");
        desk.see("AAPL", ends);
        let worth = if symbol == call {
            ends - 100.0
        } else {
            100.0 - ends
        };
        desk.see(symbol, worth.max(0.01));
        desk.see(symbol, worth.max(0.01));
        let equity = desk.stands().equity;
        night(&mut desk, "19T00:00");
        let what = format!("{qty} {symbol} at {ends}");
        assert_eq!(
            (desk.held(symbol), desk.held("AAPL")),
            (0.0, shares),
            "{what}"
        );
        let moved = desk.cash("USD") - before;
        assert!(
            (moved - (cash + 500.0 * qty)).abs() < 5.0,
            "{what}: {moved}, but for interest"
        );
        // Exercised it's worth what it was, but for the cent it's shown at when it's worth none.
        close(desk.stands().equity, equity, 8.0, &what);
        assert_eq!(desk.order(&waits).reason, "It expired");
        assert!(
            desk.refused(symbol, buy(1.0))
                .contains("expired on 2026-12-18")
        );
    }

    // An index's are paid, and those that settle in the morning are over the day before.
    for (symbol, last, next) in [
        ("SPXW261218C07000000", "18T00:00", "19T00:00"),
        ("SPX261218C07000000", "17T00:00", "18T00:00"),
    ] {
        let mut desk = Desk::margin(100_000.0);
        desk.see("^SPX", 7_000.0);
        desk.see(symbol, 40.0);
        desk.sent(symbol, buy(1.0));
        desk.see("^SPX", 7_030.0);
        night(&mut desk, last);
        assert_eq!(desk.held(symbol), 1.0);
        let before = desk.cash("USD");
        night(&mut desk, next);
        assert_eq!(desk.held(symbol), 0.0);
        assert!((desk.cash("USD") - before - 3_000.0).abs() < 1.0);
        close(
            desk.stands().closed,
            money(-1_000.0 / 1.0716),
            0.01,
            "less what it cost",
        );
    }

    // A cash account's is paid too: it may not have what the shares cost.
    let mut desk = Desk::open(AccountKind::Cash, 1_000.0);
    desk.see("AAPL", 100.0);
    desk.see(call, 5.0);
    assert!(
        desk.refused(call, sell(1.0))
            .contains("only sells what it has")
    );
    desk.sent(call, buy(1.0));
    desk.see("AAPL", 107.0);
    night(&mut desk, "18T00:00");
    night(&mut desk, "19T00:00");
    assert_eq!(
        (desk.held(call), desk.held("AAPL"), desk.cash("USD")),
        (0.0, 0.0, 700.0)
    );
}

#[test]
fn what_covers_an_option_sold_isnt_sold_from_under_it() {
    let (call, higher) = ("AAPL270115C00105000", "AAPL270115C00115000");
    let open = |cash: f64| {
        let mut desk = Desk::margin(cash);
        for (symbol, price) in [("AAPL", 100.0), (call, 2.0), (higher, 0.5)] {
            desk.see(symbol, price);
        }
        desk
    };
    let used = |desk: &Desk| (desk.stands().used.to_f64() * 1.0716).round();

    // Shares cover calls: they need no more than the shares do.
    let mut desk = open(20_000.0);
    assert!(desk.refused(call, sell(20.0)).contains("you can sell"));
    desk.sent("AAPL", buy(300.0));
    assert_eq!(used(&desk), 15_000.0);
    desk.sent(call, sell(3.0));
    assert_eq!(used(&desk), 15_000.0);
    desk.sent("AAPL", sell(300.0));
    let bare = used(&desk);
    assert!(
        (3_900.0..4_200.0).contains(&bare),
        "13 dollars each: {bare}"
    );

    // A spread needs what's between its strikes, and what was bought can't go first.
    let mut desk = open(10_000.0);
    desk.sent(higher, buy(10.0));
    assert_eq!(used(&desk), 500.0, "bought, it's paid in full");
    desk.sent(call, sell(10.0));
    let spread = used(&desk);
    assert!((7_500.0..=8_501.0).contains(&spread), "{spread}");
    let why = desk.refused(higher, sell(10.0));
    assert!(why.ends_with("it covers options that were sold"), "{why}");
    let waits = desk.sent(
        call,
        Order {
            limit: Some(p(1.0)),
            ..buy(10.0)
        },
    );
    assert!(waits.reduce);

    // A split ends them, at their last price.
    let ts = at("17T14:30");
    desk.now = ts;
    let split = Event::Action("AAPL".into(), Action::Split(4, 1));
    let equity = desk.stands().equity;
    desk.broker.advance(&[(ts, split)]).unwrap();
    assert_eq!((desk.held(call), desk.held(higher)), (0.0, 0.0));
    assert_eq!(desk.order(&waits).status, Status::Cancelled);
    assert_eq!(desk.stands().equity, equity);
}

#[test]
fn a_challenge_is_won_with_its_gain_made_and_lost_with_too_much_gone() {
    let start = |qty: f64| {
        let mut desk = Desk::open(AccountKind::Challenge, 100_000.0);
        desk.see("^GSPC", 7_000.0);
        desk.sent("^GSPC", buy(qty));
        desk
    };
    let goes = |desk: &Desk| {
        let dealer = desk.broker.dealers().next()?;
        let now = dealer.standing(desk.broker.world()).unwrap();
        let goes = dealer
            .challenge(desk.broker.store(), &now, desk.now)
            .unwrap()?;
        Some([goes.to_go, goes.today, goes.in_all].map(|left| (left.to_f64() / 100.0).round()))
    };
    let verdict = |desk: &Desk| desk.broker.store().accounts().unwrap()[0].verdict;

    // 21 units are 1,960 euros for each 100 points.
    let mut desk = start(21.0);
    assert_eq!(goes(&desk), Some([100.0, 50.0, 100.0]));
    let paid = desk.broker.deposit(desk.account, money(5_000.0), desk.now);
    assert!(paid.unwrap_err().to_string().contains("what it began with"));
    desk.see("^GSPC", 7_520.0);
    assert_eq!(
        goes(&desk),
        Some([-2.0, 152.0, 202.0]),
        "enough, once it's closed"
    );
    let rest = desk.sent(
        "^GSPC",
        Order {
            limit: Some(p(7_000.0)),
            ..buy(1.0)
        },
    );
    desk.sent("^GSPC", sell(21.0));
    assert_eq!((goes(&desk), verdict(&desk)), (None, Some(Verdict::Won)));
    assert_eq!(desk.order(&rest).status, Status::Cancelled);
    let days = desk.broker.store().days(desk.account).unwrap();
    close(
        days.last().unwrap().1.equity,
        money(110_190.4),
        1.0,
        "its last day",
    );

    // The price that loses it is known, and it's the day's loss that comes first.
    let mut desk = start(21.0);
    let (dealer, world) = (desk.broker.dealers().next().unwrap(), desk.broker.world());
    let now = dealer.standing(world).unwrap();
    let goes_now = dealer
        .challenge(desk.broker.store(), &now, desk.now)
        .unwrap();
    let least = goes_now.map(|goes| goes.least(now.equity));
    assert_eq!(least, Some(money(95_000.0)));
    let held = dealer.book.positions().next().unwrap().0;
    let (_, price) = dealer.closes_at(world, held, least).unwrap();
    desk.see("^GSPC", price.to_f64() + 0.5);
    assert_eq!(verdict(&desk), None);
    desk.see("^GSPC", price.to_f64() - 0.5);
    assert_eq!(verdict(&desk), Some(Verdict::LostInADay));

    // Four percent a day three times: never five in one, but ten in all.
    let mut desk = start(21.0);
    for (day, price, left) in [
        (16, 6_796.0, [140.0, 10.0, 60.0]),
        (17, 6_592.0, [180.0, 10.0, 20.0]),
    ] {
        desk.now = at(&format!("{day}T18:00"));
        desk.see("^GSPC", price);
        let now = goes(&desk).unwrap();
        assert!(
            (0..3).all(|at| (now[at] - left[at]).abs() <= 1.0),
            "{now:?}"
        );
        let night = at(&format!("{}T00:00", day + 1));
        desk.broker.advance(&[(night, Event::Night)]).unwrap();
    }
    desk.now = at("18T18:00");
    desk.see("^GSPC", 6_480.0);
    assert_eq!((goes(&desk), verdict(&desk)), (None, Some(Verdict::Lost)));
    let orders = desk.broker.store().orders(desk.account, true).unwrap();
    assert_eq!(orders.last().unwrap().reason, "The challenge was lost");
    assert_eq!(orders.last().unwrap().status, Status::Filled);

    // And five in one, with nobody looking: nothing happens to it after that.
    let mut desk = start(21.0);
    let minute = |day: &str, price: f64| {
        let ts = at(day);
        let bar = crate::prices::point(ts, p(price));
        (ts + MINUTE, Event::Bar("^GSPC".into(), bar))
    };
    let events = [
        minute("16T16:00", 6_800.0),
        minute("16T17:00", 6_740.0),
        (at("17T00:00"), Event::Night),
        minute("17T16:00", 7_900.0),
    ];
    desk.broker.advance(&events).unwrap();
    let all = desk.broker.store().accounts().unwrap();
    let (ended, verdict) = (all[0].ended.unwrap(), all[0].verdict);
    assert_eq!(
        (ended, verdict),
        (at("16T17:00"), Some(Verdict::LostInADay))
    );
    let entries = desk.broker.store().entries(desk.account, 0).unwrap();
    assert!(entries.iter().all(|(_, entry)| entry.ts <= ended));
}

#[test]
fn the_margin_runs_out_at_the_price_it_was_said_to() {
    let closes = |desk: &Desk, symbol: &str| {
        let dealer = desk.broker.dealers().next().unwrap();
        let world = desk.broker.world();
        let mut held = dealer.book.positions();
        let of = |id| world.products[&id].symbol == symbol;
        let id = held.find(|(id, _)| of(*id)).unwrap().0;
        dealer.closes_at(world, id, None)
    };
    // Up for one sold, down for one bought, and never for shares paid in full.
    for (order, over) in [(buy(20.0), false), (sell(20.0), true)] {
        let mut desk = Desk::margin(10_000.0);
        desk.see("^GSPC", 7_000.0);
        desk.see("AAPL", 100.0);
        desk.sent("AAPL", buy(10.0));
        desk.sent("^GSPC", order);
        assert_eq!(closes(&desk, "AAPL"), None);
        let (market, price) = closes(&desk, "^GSPC").unwrap();
        assert_eq!(market, "^GSPC");
        let price = price.to_f64();
        assert_eq!(price > 7_000.0, over, "{price}");
        let short = if over { -0.5 } else { 0.5 };
        desk.see("^GSPC", price + short);
        assert_eq!(
            desk.held("^GSPC").abs(),
            20.0,
            "at {price}, and nearly there"
        );
        desk.see("^GSPC", price - short);
        assert_eq!(desk.held("^GSPC"), 0.0, "at {price}, and past it");
        assert_eq!(desk.held("AAPL"), 10.0);
    }

    // A put spread ties up all it can lose, so its margin never runs out.
    let (sold, bought) = ("AAPL270219P00095000", "AAPL270219P00085000");
    let mut desk = Desk::margin(2_500.0);
    for (symbol, price) in [("AAPL", 100.0), (sold, 3.0), (bought, 1.0)] {
        desk.see(symbol, price);
    }
    desk.sent(bought, buy(2.0));
    desk.sent(sold, sell(2.0));
    assert_eq!(closes(&desk, sold), None);

    // Calls sold on shares: what they're on says when, and none is left bare.
    let call = "AAPL270219C00105000";
    let mut desk = Desk::margin(20_000.0);
    desk.see("AAPL", 100.0);
    desk.see(call, 2.0);
    desk.sent("AAPL", buy(400.0));
    desk.sent(call, sell(4.0));
    let (market, price) = closes(&desk, call).unwrap();
    assert_eq!(closes(&desk, "AAPL"), Some((market.clone(), price)));
    let price = price.to_f64();
    assert!(market == "AAPL" && (55.0..62.0).contains(&price), "{price}");
    for price in [80.0, 70.0, price + 0.1] {
        desk.see(call, 0.01);
        desk.see("AAPL", price);
    }
    assert_eq!((desk.held("AAPL"), desk.held(call)), (400.0, -4.0));
    desk.see("AAPL", price - 0.1);
    assert_eq!((desk.held("AAPL"), desk.held(call)), (0.0, 0.0));
}

#[test]
fn a_put_protects_its_shares_while_nobody_sees_its_price() {
    let put = "AAPL270219P00095000";
    let start = || {
        let mut desk = Desk::margin(20_000.0);
        desk.see("AAPL", 100.0);
        desk.see(put, 2.5);
        desk.sent("AAPL", buy(400.0));
        desk.sent(put, buy(4.0));
        desk.sent(
            put,
            Order {
                stop: Some(p(1.0)),
                ..sell(4.0)
            },
        );
        desk
    };
    // Apple loses 40% in two days while Quantika is closed: 16,000 dollars of the shares' 40,000.
    let mut desk = start();
    let fall = |day: i64, price: f64| {
        let ts = desk.now + day * DAY;
        let bar = Bar {
            ts,
            ..crate::prices::point(ts, p(price))
        };
        (ts + MINUTE, Event::Bar("AAPL".into(), bar))
    };
    let events = [fall(1, 80.0), fall(2, 60.0)];
    desk.broker.advance(&events).unwrap();
    desk.now += 2 * DAY + MINUTE;
    assert_eq!(
        (desk.held("AAPL"), desk.held(put)),
        (400.0, 4.0),
        "nothing's closed"
    );
    let world = desk.broker.world();
    let mark = world.marks.0[put];
    assert!((35.0..35.5).contains(&mark.look.price.to_f64()), "{mark:?}");
    // They cost 102.50 with the put, which sells them at 95.
    let made = desk.stands().open.to_f64() * 1.0716;
    assert!((-3_000.0..-2_700.0).contains(&made), "{made}");
    // Its next price is far from the last anybody saw, and that's what it goes on from.
    desk.see(put, 35.4);
    desk.see(put, 35.4);
    assert_eq!(desk.held(put), 4.0, "nobody sold it at 1.00");
    assert_eq!(desk.broker.world().marks.0[put].look.price, p(35.4));

    // So it is as a session opens, before the first quote of its options.
    let mut desk = start();
    let shut = |price: f64, at: Ts| Look {
        price: p(price),
        at,
        ..Look::default()
    };
    let last = desk.now;
    desk.look(put, shut(2.5, last));
    desk.now += 17 * HOUR;
    let gap = [
        (
            "AAPL".to_owned(),
            Look {
                open: true,
                ..shut(85.0, desk.now)
            },
        ),
        (put.to_owned(), shut(2.5, last)),
    ];
    desk.broker.look(&gap, desk.now).unwrap();
    let price = desk.broker.world().marks.0[put].look.price.to_f64();
    assert!((10.0..12.0).contains(&price), "{price}");
}

#[test]
fn a_cfd_moves_to_the_next_month_without_making_or_losing_anything() {
    let mut desk = Desk::margin(100_000.0);
    let (december, february) = ("GCZ26.CMX", "GCG27.CMX");
    desk.see(december, 3_600.0);
    desk.sent(
        december,
        Order {
            stop_loss: Some(p(3_500.0)),
            ..buy(5.0)
        },
    );
    desk.sent(
        december,
        Order {
            limit: Some(p(3_400.0)),
            ..buy(1.0)
        },
    );
    // A future of the same month stays what it is.
    let future = Product {
        id: 0,
        kind: Kind::Future,
        ..way(december)
    };
    let order = Order::new(Side::Buy, Some(q(1.0)), "you");
    (desk.broker.place(desk.account, &future, order, desk.now)).unwrap();
    desk.see(december, 3_650.0);

    let expiring = |desk: &Desk, by: &str| {
        let all = desk.broker.expiring(at(by));
        all.iter().map(Product::title).collect::<Vec<_>>()
    };
    assert_eq!(expiring(&desk, "28T00:00"), [""; 0]);
    assert_eq!(expiring(&desk, "30T00:00"), ["GCZ26 CFD"]);
    let from = desk.broker.expiring(at("30T00:00")).remove(0).id;
    let before = desk.stands();
    let mark = desk.broker.world().marks.0[december];
    let look = Look {
        price: p(3_680.0),
        ..mark.look
    };
    for _ in 0..2 {
        desk.broker.roll(from, &way(february), look).unwrap();
        let after = desk.stands();
        close(after.equity, before.equity, 0.001, "worth the same");
        close(after.closed, money(250.0 / 1.0716), 0.001, "made so far");
        assert_eq!((desk.held(february), desk.held(december)), (5.0, 1.0));
        let waiting = [
            (None, Some(3_530.0), None),
            (Some(1.0), None, Some(3_430.0)),
        ];
        assert_eq!(desk.waiting(), waiting, "30 higher, as its price is");
    }
    // From there on, it's the new month's price that moves it.
    desk.see(february, 3_690.0);
    close(
        desk.stands().equity,
        before.equity + money(50.0 / 1.0716),
        0.001,
        "10 more",
    );
    desk.see(february, 3_520.0);
    assert_eq!(desk.held(february), 0.0);
    let held = (desk.dealer().contract(desk.broker.world(), "GC=F")).unwrap();
    assert_eq!(held.symbol, december, "the one it has something in");
}

#[test]
fn an_order_can_be_changed_while_it_waits() {
    let mut desk = Desk::margin(1_000.0);
    desk.see("AAPL", 100.0);
    let limit = |qty: f64, limit: f64| Order {
        limit: Some(p(limit)),
        ..buy(qty)
    };
    let order = desk.sent("AAPL", limit(20.0, 90.0));
    let change =
        |desk: &mut Desk, new: Order| desk.broker.change(desk.account, order.id, &new, desk.now);
    // Its own margin is free for it.
    let changed = change(&mut desk, limit(21.0, 95.0)).unwrap();
    assert_eq!(
        (changed.id, changed.qty, changed.limit),
        (order.id, Some(q(21.0)), Some(p(95.0)))
    );
    assert!(change(&mut desk, limit(99.0, 95.0)).is_err());
    assert_eq!(
        desk.waiting(),
        [(Some(21.0), None, Some(95.0))],
        "as it was"
    );
    let filled = change(&mut desk, limit(21.0, 100.0)).unwrap();
    assert_eq!(
        (filled.status, filled.price),
        (Status::Filled, Some(p(100.0)))
    );
    assert!(change(&mut desk, limit(1.0, 90.0)).is_err());
}

/// Anything at all, on markets that move, stop and jump: what holds of any account still does.
#[test]
fn whatever_is_sent_nobody_ends_up_with_what_they_cant_pay_for() {
    for seed in 0..9 {
        let mut random = Random(seed);
        let kind = if seed % 3 == 0 {
            AccountKind::Cash
        } else {
            AccountKind::Margin
        };
        let mut desk = Desk::open(kind, 10_000.0);
        let mut prices = [
            ("AAPL", 100.0),
            ("BTC-USD", 5_000.0),
            ("^GSPC", 7_000.0),
            ("GC=F", 3_600.0),
            ("AAPL270115C00105000", 4.0),
            ("AAPL270115P00090000", 1.5),
        ];
        for (symbol, price) in prices {
            desk.see(symbol, price);
        }
        for _ in 0..150 {
            let (symbol, price) = &mut prices[random.below(6) as usize];
            let (symbol, last) = (*symbol, *price);
            let away = |random: &mut Random| Some(p(last * (1.0 + random.around() * 0.05)));
            let some = |random: &mut Random| match random.below(3) {
                0 => away(random),
                _ => None,
            };
            if random.below(3) == 0 {
                let qty = match symbol.len() {
                    ..10 => q(random.below(30_000) as f64 / last),
                    _ => q(1.0 + random.below(9) as f64),
                };
                let side = if random.below(2) == 0 {
                    Side::Buy
                } else {
                    Side::Sell
                };
                let order = Order {
                    limit: some(&mut random),
                    stop: some(&mut random),
                    stop_loss: some(&mut random),
                    take_profit: some(&mut random),
                    ..Order::new(side, (random.below(4) > 0).then_some(qty), "you")
                };
                let before = desk.stands();
                if let Ok(order) = desk.send(symbol, order) {
                    let now = desk.stands();
                    if order.status == Status::Filled && now.used > before.used {
                        assert!(now.equity >= now.used, "seed {seed}: {order:?}\n{now:?}");
                    }
                }
            } else {
                let jump = if random.below(20) == 0 { 0.3 } else { 0.02 };
                *price = (last * (1.0 + random.around() * jump)).max(0.5);
                let price = *price;
                desk.see(symbol, price);
                desk.see(symbol, price);
            }
            if desk.broker.dealers().next().is_none() {
                break;
            }
            let (dealer, now) = (desk.dealer(), desk.stands());
            for order in dealer.orders.iter().filter(|order| order.reduce) {
                let held = dealer.book.position(order.product).qty;
                assert!(
                    held.0.signum() == -order.side.sign(),
                    "seed {seed}: {order:?}"
                );
            }
            assert!(
                now.level().is_none_or(|level| level >= CLOSE_OUT),
                "seed {seed}: {now:?}"
            );
            assert!(now.equity >= Money::ZERO, "seed {seed}: {now:?}");
            if kind == AccountKind::Cash {
                let owes = |(_, _, has): (_, _, Money)| has < money(-0.01);
                assert!(!dealer.book.of(Ledger::Cash).any(owes), "seed {seed}");
                assert!(
                    !now.lines.iter().any(|line| line.qty < Qty::ZERO),
                    "seed {seed}"
                );
            }
            let made = now.open + now.closed + now.income + now.currency;
            close(now.equity, now.paid_in + made, 1e-4, "the results add up");
        }
        let kept = desk.broker.store().book(desk.account).unwrap();
        if let Some(dealer) = desk.broker.dealers().next() {
            assert_eq!(dealer.book, kept, "the journal says it all");
        }
    }
}

#[test]
fn what_an_account_holds_says_what_to_watch_and_what_it_may_not_hold() {
    let mut desk = Desk::margin(100_000.0);
    assert_eq!(desk.broker.watched(), ["EUR=X"]);
    desk.see("AAPL", 100.0);
    desk.sent("AAPL", buy(10.0));
    desk.see("BTC-USD", 45_000.0);
    let dip = Order {
        limit: Some(p(40_000.0)),
        ..buy(0.1)
    };
    desk.sent("BTC-USD", dip);
    // Currencies first, and the dollar is what the others are worth in.
    assert_eq!(desk.broker.watched(), ["EUR=X", "AAPL", "BTC-USD"]);

    // A market nobody has is seen afresh: no fall from a price of long ago is held in doubt.
    desk.see("MSFT", 100.0);
    desk.see("MSFT", 50.0);
    let marks = &desk.broker.world().marks.0;
    assert_eq!(
        (marks["MSFT"].look.price, marks["MSFT"].doubt),
        (p(50.0), None)
    );
    desk.see("AAPL", 50.0);
    let marks = &desk.broker.world().marks.0;
    assert_eq!(
        (marks["AAPL"].look.price, marks["AAPL"].doubt),
        (p(100.0), Some(p(50.0)))
    );

    // Opened on the 16th, it's owed the nights since.
    assert_eq!(desk.broker.nights(at("17T23:59")), [at("17T00:00")]);
    assert_eq!(desk.broker.nights(at("18T00:00")).len(), 2);

    assert!(!desk.dealer().account.agents);
    desk.broker.let_agents(desk.account, true).unwrap();
    let kept = desk.broker.store().accounts().unwrap();
    assert!(desk.dealer().account.agents && kept[0].agents);

    let store = desk.broker.store();
    let can = |name, currency, cash| {
        store
            .can_open(name, currency, money(cash))
            .map_err(|e| e.to_string())
    };
    assert!(can("Second", "CHF", 50_000.0).is_ok());
    assert_eq!(
        can(" main ", "EUR", 1.0).unwrap_err(),
        "there's an account called main already"
    );
    assert!(
        can("Second", "BTC", 1.0)
            .unwrap_err()
            .starts_with("no accounts in BTC")
    );
    assert!(
        can("Second", "SGD", 1.0).is_err(),
        "it has no official rate"
    );
    assert!(can("", "EUR", 1.0).is_err() && can("Second", "EUR", 0.0).is_err());

    let to_bitcoin = desk
        .broker
        .convert(desk.account, ("EUR", "BTC"), money(100.0), desk.now);
    assert_eq!(
        to_bitcoin.unwrap_err().to_string(),
        "An account can't hold BTC"
    );
    let paid = offered("ETH-BTC", AssetClass::Crypto, ("BTC", 8), "Ether");
    assert_eq!(
        paid.unwrap_err(),
        "ETH-BTC is paid in BTC, which an account can't hold"
    );
    assert!(offered("SOL-USDT", AssetClass::Crypto, ("USDT", 4), "Sol").is_ok());
}
