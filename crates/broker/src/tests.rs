//! What holds of any account, on accounts traded at random, and an account worked by hand.

use std::collections::HashMap;

use quantika_core::time::DAY;
use quantika_core::{
    AssetClass, Fill, Instrument, InstrumentId, Money, OrderId, Price, Qty, Side, Ts,
};
use quantika_engine::portfolio::Portfolio;

use super::*;

mod trading;

/// splitmix64, for the same accounts every time.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let z = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    /// Between -1 and 1.
    fn around(&mut self) -> f64 {
        self.below(2_000_001) as f64 / 1e6 - 1.0
    }
}

fn product(id: i64, symbol: &str, kind: Kind, currency: &str, margin: i64) -> Product {
    Product {
        id,
        symbol: symbol.into(),
        kind,
        currency: currency.into(),
        margin,
        decimals: 2,
        name: symbol.into(),
        size: 1_000_000,
        expires: None,
        underlying: None,
    }
}

/// Shares in dollars and pence, a coin, two CFDs, two pairs, a future and an option, with their
/// prices.
fn world() -> (HashMap<i64, Product>, Marks) {
    let all = [
        (product(1, "AAPL", Kind::Share, "USD", 500_000), 345.67),
        (product(2, "SHEL.L", Kind::Share, "GBp", 500_000), 2741.5),
        (product(3, "7203.T", Kind::Share, "JPY", 500_000), 3540.0),
        (product(4, "BTC-USD", Kind::Coin, "USD", 500_000), 49_181.67),
        (product(5, "^GSPC", Kind::Cfd, "USD", 50_000), 7430.93),
        (product(6, "GC=F", Kind::Cfd, "USD", 50_000), 3646.7),
        (product(7, "EURJPY=X", Kind::Fx, "JPY", 33_333), 172.8),
        (product(8, "EURUSD=X", Kind::Fx, "USD", 33_333), 1.0716),
        (product(9, "AAPL", Kind::Cfd, "USD", 200_000), 345.67),
        (
            Product {
                size: 5_000_000,
                ..product(10, "MESH27.CME", Kind::Future, "USD", 76_000)
            },
            7494.25,
        ),
        (
            Product {
                id: 11,
                ..option("AAPL270219C00345000", "AAPL", "USD").unwrap()
            },
            15.22,
        ),
    ];
    let mut marks = Marks::default();
    for (one, price) in &all {
        marks.put(&one.symbol, Price::from_f64(*price));
    }
    for (rate, price) in [
        ("EUR=X", 1.0 / 1.0716),
        ("GBP=X", 0.79),
        ("JPY=X", 172.8 / 1.0716),
    ] {
        marks.put(rate, Price::from_f64(price));
    }
    (
        all.into_iter().map(|(one, _)| (one.id, one)).collect(),
        marks,
    )
}

/// `amount` of one currency for as much of another as it's worth.
fn conversion(ts: Ts, (from, to): (&str, &str), amount: Money, marks: &Marks) -> Entry {
    let taken = marks.convert(amount, from, to).unwrap();
    Entry::conversion((ts, &ts.to_string()), (from, amount), (to, taken))
}

fn money(amount: f64) -> Money {
    Money::from_f64(amount)
}

fn close(one: Money, other: Money, within: f64, what: &str) {
    let apart = (one - other).to_f64().abs();
    assert!(apart <= within, "{what}: {one} and {other}");
}

/// What a margin account in euros stands at.
fn stands(book: &Book, products: &HashMap<i64, Product>, marks: &Marks) -> Standing {
    standing("EUR", false, book, products, marks).unwrap()
}

#[test]
fn whatever_happens_every_entry_balances_and_the_results_add_up_to_what_it_is_worth() {
    for seed in 0..15 {
        let mut random = Random(seed);
        let (products, mut marks) = world();
        let (mut book, mut journal) = (Book::default(), Vec::new());
        let mut post = |book: &mut Book, entry: Entry| {
            book.apply(&entry).unwrap();
            journal.push(entry);
        };
        post(&mut book, Entry::deposit(0, "EUR", money(100_000.0)));
        for step in 1..300_i64 {
            let id = 1 + random.below(11) as i64;
            let one = &products[&id];
            let before = stands(&book, &products, &marks).equity;
            match random.below(10) {
                0..=5 => {
                    let price = marks.price(one).unwrap();
                    let all = book.position(id).qty;
                    let worth = one.value(Qty::from_f64(1.0), price).to_f64();
                    // Now and then all of it, or the rest and as much again the other way.
                    let qty = match random.below(4) {
                        0 if !all.is_zero() => -all,
                        1 if !all.is_zero() => Qty(-2 * all.0),
                        _ => Qty::from_f64((random.around() * 9_000.0 / worth * 1e4).round() / 1e4),
                    };
                    let held = book.position(id);
                    let fill = Entry::fill((step, format!("fill:{step}")), one, held, qty, price);
                    post(&mut book, fill);
                    let after = stands(&book, &products, &marks).equity;
                    close(
                        before,
                        after,
                        0.03,
                        "a trade at the market's price costs nothing",
                    );
                    let position = book.position(id);
                    assert_eq!(position.qty, held.qty + qty);
                    assert!(
                        !position.qty.is_zero() || position.cost.is_zero(),
                        "nothing left over"
                    );
                }
                6 => {
                    let list = ["EUR", "USD", "GBP", "JPY"];
                    let from = random.below(4) as usize;
                    let to = (from + 1 + random.below(3) as usize) % 4;
                    let amount = money(random.below(500_000) as f64 / 100.0);
                    let entry = conversion(step, (list[from], list[to]), amount, &marks);
                    post(&mut book, entry);
                    let after = stands(&book, &products, &marks).equity;
                    close(before, after, 0.02, "a conversion costs nothing");
                }
                7 if one.kind == Kind::Share => {
                    let split = [(2, 1), (3, 2), (1, 8), (1281, 1000)][random.below(4) as usize];
                    // However it's held.
                    for twin in products.values().filter(|twin| twin.symbol == one.symbol) {
                        let qty = book.position(twin.id).qty;
                        post(
                            &mut book,
                            Entry::split((step, &step.to_string()), twin, qty, split),
                        );
                    }
                    let price = marks.price(one).unwrap();
                    marks.put(&one.symbol, prices::split_price(price, split));
                    let after = stands(&book, &products, &marks).equity;
                    close(before, after, 0.02, "a split changes no value");
                }
                7 | 8 => {
                    let rates = [("USD", 3.875), ("EUR", 2.5), ("JPY", 1.25), ("GBP", 4.0)];
                    let rates = rates
                        .map(|(currency, rate)| (currency.to_owned(), rate))
                        .into();
                    for entry in night(step * DAY, &book, &products, &marks, &rates).unwrap() {
                        post(&mut book, entry);
                    }
                }
                _ => {
                    let mut symbols: Vec<_> = marks.0.keys().cloned().collect();
                    symbols.sort();
                    for symbol in symbols {
                        let price = marks.0[&symbol].look.price.to_f64();
                        marks.put(
                            &symbol,
                            Price::from_f64(price * (1.0 + random.around() * 0.02)),
                        );
                    }
                }
            }
            let now = stands(&book, &products, &marks);
            let made = now.open + now.closed + now.income + now.currency;
            close(now.equity, now.paid_in + made, 1e-4, "the results add up");
            assert_eq!(now.paid_in, money(100_000.0));
        }
        let mut again = Book::default();
        journal.iter().for_each(|entry| again.apply(entry).unwrap());
        assert_eq!(again, book, "the journal says it all");
    }
}

#[test]
fn a_long_and_the_short_that_mirrors_it_make_opposite_amounts() {
    for (id, one) in world().0 {
        let mut random = Random(id as u64);
        let (mut long, mut short) = (Book::default(), Book::default());
        for step in 0..60 {
            let price = Price::from_f64(100.0 + random.around() * 20.0);
            let qty = Qty::from_f64((random.around() * 50.0).round());
            for (book, qty) in [(&mut long, qty), (&mut short, -qty)] {
                let key = (step, format!("fill:{step}"));
                let entry = Entry::fill(key, &one, book.position(id), qty, price);
                book.apply(&entry).unwrap();
            }
            for ledger in Ledger::ALL {
                let both = long.of(*ledger).zip(short.of(*ledger));
                assert!(
                    both.into_iter().all(|(one, other)| one.2 == -other.2),
                    "{ledger:?}"
                );
            }
        }
    }
}

#[test]
fn owned_things_trade_as_in_a_backtest() {
    let shares = product(1, "SPY", Kind::Share, "USD", 500_000);
    let instrument = Instrument {
        id: InstrumentId(0),
        symbol: "SPY".into(),
        venue: "yahoo".into(),
        asset_class: AssetClass::Etf,
        currency: "USD".into(),
        tick: Price::from_f64(0.01),
        lot: Qty::from_f64(1.0),
        multiplier: 1,
        name: String::new(),
    };
    let first = Price::from_f64(700.0);
    let cash = money(1e6);
    let mut backtest = Portfolio::new(&[instrument], "USD", cash, &[], &[first]).unwrap();
    let (mut book, mut random) = (Book::default(), Random(7));
    book.apply(&Entry::deposit(0, "USD", cash)).unwrap();
    for step in 1..500 {
        // In whole cents and shares, so that neither has anything to round.
        let price = Price((700.0 + random.around() * 50.0).round() as i64 * 1_000_000_000);
        let qty = Qty::from_f64((random.around() * 200.0).round());
        if qty.is_zero() {
            continue;
        }
        let entry = Entry::fill(
            (step, format!("fill:{step}")),
            &shares,
            book.position(1),
            qty,
            price,
        );
        book.apply(&entry).unwrap();
        backtest.mark(InstrumentId(0), price);
        backtest.apply(&Fill {
            order: OrderId(0),
            inst: InstrumentId(0),
            ts: step,
            side: if qty > Qty::ZERO {
                Side::Buy
            } else {
                Side::Sell
            },
            price,
            qty: qty.abs(),
            fee: Money::ZERO,
        });
        assert_eq!(book.cash("USD"), backtest.cash("USD"));
        assert_eq!(book.position(1).qty, backtest.position(InstrumentId(0)).qty);
    }
}

/// Four positions of an account of 10,000 euros, less the option sold, which is still to come.
#[test]
fn an_account_worked_by_hand_ties_up_what_a_broker_would() {
    let (products, marks) = world();
    let mut book = Book::default();
    book.apply(&Entry::deposit(0, "EUR", money(10_000.0)))
        .unwrap();
    for (id, qty) in [(5, 3.0), (1, 10.0), (7, -10_000.0)] {
        let key = (id, format!("fill:{id}"));
        let (qty, price) = (Qty::from_f64(qty), marks.price(&products[&id]).unwrap());
        let entry = Entry::fill(key, &products[&id], Position::default(), qty, price);
        book.apply(&entry).unwrap();
    }
    let now = stands(&book, &products, &marks);
    assert_eq!(
        book.cash("USD"),
        money(-3456.70),
        "the shares are bought on dollars borrowed"
    );
    close(now.equity, money(10_000.0), 0.001, "nothing is made yet");
    let margin = |id| {
        now.lines
            .iter()
            .find(|line| line.product == id)
            .unwrap()
            .margin
    };
    close(margin(5), money(1040.16), 0.006, "the index at 5%");
    close(margin(1), money(1612.87), 0.006, "the shares at half");
    close(margin(7), money(333.33), 0.006, "the pair at a thirtieth");
    close(now.free(), money(7013.64), 0.01, "what's left");
    assert_eq!(
        now.borrowed.0,
        Money::ZERO,
        "the shares cover the dollars owed"
    );
    assert_eq!(now.worst(|_| true), None, "no close-out");

    // In a cash account all of it would be tied up.
    let whole = standing("EUR", true, &book, &products, &marks).unwrap();
    close(
        whole.lines[0].margin,
        whole.lines[0].value,
        0.0,
        "paid in full",
    );
}

/// SPY's options on 24 December 2026, eight weeks before they expire, at the middle of Yahoo's
/// bids and asks: next to each, what FINRA's rules ask, less the option's price, which equity
/// here has off already.
#[test]
fn options_sold_tie_up_about_what_a_broker_asks() {
    let day = quantika_core::time::parse_rfc3339("2026-12-24T18:14:00Z").unwrap();
    let mut products = HashMap::from([(1, product(1, "SPY", Kind::Share, "USD", 500_000))]);
    let mut marks = Marks::default();
    let mut put = |symbol: &str, price: f64| {
        marks.put(symbol, Price::from_f64(price));
        marks.0.get_mut(symbol).unwrap().look.at = day;
    };
    put("SPY", 740.23);
    let quotes = [
        ("P00690000", 4.485),
        ("P00700000", 5.50),
        ("P00740000", 13.805),
        ("C00775000", 3.17),
        ("C00785000", 1.675),
    ];
    for (id, (end, price)) in (2..).zip(quotes) {
        let symbol = format!("SPY270219{end}");
        put(&symbol, price);
        let option = option(&symbol, "SPY", "USD").unwrap();
        products.insert(id, Product { id, ..option });
    }
    let used = |held: &[(i64, f64)]| {
        let mut book = Book::default();
        for (id, qty) in held {
            let (one, qty) = (&products[id], Qty::from_f64(*qty));
            let price = marks.price(one).unwrap();
            let key = (0, id.to_string());
            let entry = Entry::fill(key, one, Position::default(), qty, price);
            book.apply(&entry).unwrap();
        }
        let now = standing("USD", false, &book, &products, &marks).unwrap();
        let sum = now
            .lines
            .iter()
            .map(|line| line.margin.to_f64())
            .sum::<f64>();
        assert!((sum - (now.used - now.borrowed.1).to_f64()).abs() < 0.01);
        sum.round()
    };
    for (held, asks, rule) in [
        (&[(3, -1.0)][..], 7_000.0, 7_080.0),
        (&[(4, -1.0)], 9_698.0, 11_080.0),
        (&[(5, -1.0)], 7_402.0, 7_626.0),
        (&[(3, -1.0), (2, 1.0)], 898.0, 898.0),
        (&[(2, 1.0), (3, -1.0), (5, -1.0), (6, 1.0)], 749.0, 749.0),
        (&[(3, -1.0), (5, -1.0)], 7_402.0, 7_626.0),
        // A hundred shares cover a call sold, and a put bought is paid for.
        (&[(1, 100.0), (5, -1.0)], 37_012.0, 37_012.0),
        (&[(1, 100.0), (3, 1.0)], 37_562.0, 37_562.0),
        (&[(3, 2.0)], 1_100.0, 1_100.0),
        // Twice as many need twice as much, but for the one that's covered.
        (&[(5, -2.0)], 14_805.0, 15_252.0),
        (&[(1, 100.0), (5, -2.0)], 44_414.0, 44_638.0),
    ] {
        let got = used(held);
        assert!((got - asks).abs() <= 5.0, "{held:?}: {got}, not {asks}");
        assert!(
            (got - rule).abs() <= 0.13 * rule,
            "{held:?}: {got}, by the rule {rule}"
        );
    }
}

#[test]
fn an_account_out_of_margin_closes_what_lost_the_most_then_the_next() {
    let (products, mut marks) = world();
    let mut book = Book::default();
    book.apply(&Entry::deposit(0, "EUR", money(10_000.0)))
        .unwrap();
    for (id, qty) in [(5, 20.0), (8, 40_000.0)] {
        let (key, price) = (
            (id, format!("fill:{id}")),
            marks.price(&products[&id]).unwrap(),
        );
        let qty = Qty::from_f64(qty);
        let entry = Entry::fill(key, &products[&id], Position::default(), qty, price);
        book.apply(&entry).unwrap();
    }
    let mut at = |fall: f64| {
        marks.put("^GSPC", Price::from_f64(7430.93 * (1.0 - fall)));
        stands(&book, &products, &marks)
    };
    assert!(at(0.0).level().unwrap() > 1.0);
    let call = at(0.03);
    let level = call.level().unwrap();
    assert!(
        call.free() < Money::ZERO && level > 0.5,
        "a margin call at {level}"
    );
    assert_eq!(call.worst(|_| true), None);
    let out = at(0.06);
    assert!(out.level().unwrap() < 0.5);
    assert_eq!(out.worst(|_| true), Some(Worst::Positions(vec![5])));
    assert_eq!(
        out.worst(|id| id != 5),
        Some(Worst::Positions(vec![8])),
        "its market is shut"
    );
}

#[test]
fn a_currency_owed_to_hold_another_ties_up_margin_as_a_pair_does() {
    let (products, mut marks) = world();
    let mut book = Book::default();
    book.apply(&Entry::deposit(0, "EUR", money(10_000.0)))
        .unwrap();
    let convert = conversion(1, ("EUR", "USD"), money(210_000.0), &marks);
    book.apply(&convert).unwrap();
    let now = stands(&book, &products, &marks);
    close(now.borrowed.0, money(200_000.0), 0.01, "200,000 euros owed");
    close(
        now.used,
        money(200_000.0 / 30.0),
        0.1,
        "a thirtieth of them",
    );
    // The dollar falls 4%.
    marks.put("EUR=X", Price::from_f64(0.96 / 1.0716));
    let now = stands(&book, &products, &marks);
    assert!(now.currency < money(-8000.0), "{}", now.currency);
    assert_eq!(now.worst(|_| true), Some(Worst::Currencies));
}

#[test]
fn a_night_pays_each_balance_its_rate_and_charges_what_is_on_margin() {
    let (products, marks) = world();
    let mut book = Book::default();
    book.apply(&Entry::deposit(0, "EUR", money(36_500.0)))
        .unwrap();
    // A share on dollars borrowed; an index; gold, whose future has it in its price; a pair.
    for (id, qty) in [(1, 10.0), (5, 1.0), (6, 1.0), (8, -36_500.0)] {
        let (key, price) = (
            (id, format!("fill:{id}")),
            marks.price(&products[&id]).unwrap(),
        );
        let held = Position::default();
        let entry = Entry::fill(key, &products[&id], held, Qty::from_f64(qty), price);
        book.apply(&entry).unwrap();
    }
    let rates = [("USD", 3.65), ("EUR", 2.0)]
        .map(|(c, rate)| (c.to_owned(), rate))
        .into();
    let nights = night(DAY, &book, &products, &marks, &rates).unwrap();
    let cash = |entry: &Entry| (entry.key.clone(), entry.postings[0].amount.to_f64());
    let paid: Vec<_> = nights.iter().map(cash).collect();
    assert_eq!(
        paid,
        [
            ("interest:EUR:1970-01-02".to_owned(), 2.0),
            ("interest:USD:1970-01-02".to_owned(), -0.35),
            ("interest:5:1970-01-02".to_owned(), -0.74),
            // Short 36,500 euros worth 39,113.40 dollars: 3.91 earned on them, 2.14 paid.
            ("interest:8:1970-01-02".to_owned(), 1.77),
        ]
    );
}

#[test]
fn a_dividend_is_paid_to_who_holds_and_by_who_is_short() {
    let (products, _) = world();
    let paid = |qty: f64| {
        let entry = Entry::dividend((0, "2026-11-12"), &products[&2], Qty::from_f64(qty), 30.07);
        entry.postings[0].clone()
    };
    assert_eq!(
        (paid(100.0).amount, paid(100.0).currency),
        (money(30.07), "GBP".into())
    );
    assert_eq!(paid(-100.0).amount, money(-30.07));
}

#[test]
fn an_account_is_kept_with_all_that_happened_and_nothing_happens_twice() {
    let dir = std::env::temp_dir().join(format!("quantika-accounts-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let store = Store::open(&dir).unwrap();
    let open = |name: &str, currency: &str, cash: f64| {
        store.open_account(name, currency, AccountKind::Margin, money(cash), (5, false))
    };
    let account = open("Main", "EUR", 100_000.0).unwrap();
    for (name, currency, cash, why) in [
        ("main", "USD", 1.0, "already"),
        ("  ", "USD", 1.0, "needs a name"),
        ("B", "BTC", 1.0, "no accounts in BTC"),
        ("B", "USD", 0.0, "some money"),
    ] {
        let said = open(name, currency, cash).unwrap_err().to_string();
        assert!(said.contains(why), "{said}");
    }
    let (products, marks) = world();
    let mut book = store.book(account.id).unwrap();
    assert_eq!(book.cash("EUR"), money(100_000.0));
    let id = store.put_product(&products[&2]).unwrap();
    assert_eq!(
        store.put_product(&products[&2]).unwrap(),
        id,
        "the same one"
    );
    let shell = store.products().unwrap().remove(&id).unwrap();
    assert_eq!(
        shell,
        Product {
            id,
            ..products[&2].clone()
        }
    );

    let key = (6, "fill:1".to_owned());
    let (qty, price) = (Qty::from_f64(1234.5), marks.price(&shell).unwrap());
    let fill = Entry::fill(key, &shell, Position::default(), qty, price);
    assert!(store.post(account.id, &mut book, &fill).unwrap().is_some());
    assert_eq!(
        store.post(account.id, &mut book, &fill).unwrap(),
        None,
        "it's there already"
    );
    // A file from before contracts had a size and a day to expire is brought up to date.
    let old = rusqlite::Connection::open(dir.join("accounts.db")).unwrap();
    old.execute_batch(
        "ALTER TABLE products DROP COLUMN size; ALTER TABLE products DROP COLUMN expires;
         ALTER TABLE products DROP COLUMN underlying;
         ALTER TABLE accounts DROP COLUMN verdict;
         ALTER TABLE accounts DROP COLUMN clock; PRAGMA user_version = 1;",
    )
    .unwrap();
    // Another window reads the same.
    let other = Store::open(&dir).unwrap();
    assert_eq!(other.products().unwrap()[&id], shell);
    assert_eq!(other.book(account.id).unwrap(), book);
    assert_eq!(other.account("MAIN").unwrap().as_ref(), Some(&account));
    assert_eq!(
        other.account(&account.number).unwrap(),
        Some(account.clone())
    );
    let entries = other.entries(account.id, 0).unwrap();
    assert_eq!(entries[1].1, fill);
    assert_eq!(other.entries(account.id, entries[0].0).unwrap().len(), 1);

    // What fails is undone whole.
    let failed: Result<()> = store.write(|store| {
        let mut book = store.book(account.id)?;
        store.post(account.id, &mut book, &Entry::deposit(9, "EUR", money(1.0)))?;
        Err("no".into())
    });
    assert!(failed.is_err());
    assert_eq!(store.book(account.id).unwrap(), book);

    store.end(account.id, 10).unwrap();
    assert_eq!(store.account("Main").unwrap(), None);
    let again = open("Main", "CHF", 1.0).unwrap();
    let all: Vec<_> = store
        .accounts()
        .unwrap()
        .iter()
        .map(|a| (a.id, a.ended))
        .collect();
    assert_eq!(all, [(again.id, None), (account.id, Some(10))]);
    drop(store); // Windows keeps a file that's open.
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn amounts_round_to_their_currency_s_smallest_coin() {
    let to = |amount: f64, currency| book::rounded(money(amount), currency).to_f64();
    assert_eq!((to(1.005, "EUR"), to(-1.005, "EUR")), (1.01, -1.01));
    assert_eq!((to(1.5, "JPY"), to(-1.4, "JPY")), (2.0, -1.0));
    assert_eq!(to(0.0005, "KWD"), 0.001);
}
