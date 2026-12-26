//! Where accounts are kept: a SQLite file of their own, one for the whole computer. What it says
//! of an account is its entries, which nothing changes or removes.

use std::collections::HashMap;
use std::hash::{BuildHasher, Hasher, RandomState};
use std::path::Path;
use std::time::Duration;

use quantika_core::time::DAY;
use quantika_core::{Money, Price, Qty, Side, Ts};
use quantika_data::catalog::wal;
use rusqlite::{
    Connection, OptionalExtension, Params, Row, Transaction, TransactionBehavior, params,
};

use crate::{Book, Entry, Look, Mark, Marks, Order, Posting, Product, Result};

named! {
    /// What an account may do.
    AccountKind {
        /// It borrows: shares on half their price, contracts, and selling what it doesn't have.
        Margin = "margin",
        /// It pays all it buys in full, and only sells what it has.
        Cash = "cash",
        /// A margin one with a [`Challenge`](crate::Challenge): won once it made enough, and lost
        /// once it lost too much.
        Challenge = "challenge",
    }
}

named! {
    /// How a challenge ended.
    Verdict {
        Won = "won",
        LostInADay = "lost-in-a-day",
        Lost = "lost",
    }
}

impl Verdict {
    pub fn text(self) -> &'static str {
        match self {
            Verdict::Won => "won: it made 10%",
            Verdict::LostInADay => "lost: 5% went in a day",
            Verdict::Lost => "lost: 10% went in all",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Account {
    pub id: i64,
    /// As it's shown: `QK-4417-2093`.
    pub number: String,
    pub name: String,
    pub currency: String,
    pub kind: AccountKind,
    pub opened: Ts,
    /// The last midnight that its interest was posted for.
    pub night: Ts,
    /// Whether its owner let commands and agents trade it.
    pub agents: bool,
    /// When it was closed for good, by its owner or with nothing left in it.
    pub ended: Option<Ts>,
    /// How it ended, if it was a challenge and that's why.
    pub verdict: Option<Verdict>,
    /// When it is for it, if it's in the past.
    pub clock: Option<Ts>,
}

/// What an account was worth as a day ended, or is by now, in its currency.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Day {
    pub equity: Money,
    /// The least it was.
    pub low: Money,
    /// What had been paid in by then.
    pub paid_in: Money,
}

const SCHEMA: &str = "
CREATE TABLE accounts (
    id INTEGER PRIMARY KEY,
    number TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    currency TEXT NOT NULL,
    kind TEXT NOT NULL,
    opened_at INTEGER NOT NULL,
    night INTEGER NOT NULL,
    agents INTEGER NOT NULL DEFAULT 0,
    ended_at INTEGER,
    verdict TEXT,
    clock INTEGER
);
CREATE UNIQUE INDEX accounts_open ON accounts (name COLLATE NOCASE) WHERE ended_at IS NULL;
CREATE TABLE products (
    id INTEGER PRIMARY KEY,
    symbol TEXT NOT NULL,
    kind TEXT NOT NULL,
    currency TEXT NOT NULL,
    margin INTEGER NOT NULL,
    decimals INTEGER NOT NULL,
    name TEXT NOT NULL,
    size INTEGER NOT NULL DEFAULT 1000000,
    expires INTEGER,
    underlying TEXT,
    UNIQUE (symbol, kind)
);
CREATE TABLE entries (
    id INTEGER PRIMARY KEY,
    account_id INTEGER NOT NULL REFERENCES accounts (id),
    ts INTEGER NOT NULL,
    what TEXT NOT NULL,
    product_id INTEGER REFERENCES products (id),
    order_id INTEGER,
    price INTEGER,
    key TEXT NOT NULL,
    UNIQUE (account_id, key)
);
CREATE TABLE postings (
    entry_id INTEGER NOT NULL REFERENCES entries (id),
    ledger TEXT NOT NULL,
    product_id INTEGER REFERENCES products (id),
    currency TEXT NOT NULL,
    amount BLOB NOT NULL,
    qty BLOB NOT NULL
);
CREATE INDEX postings_entry ON postings (entry_id);
CREATE TABLE orders (
    id INTEGER PRIMARY KEY,
    account_id INTEGER NOT NULL REFERENCES accounts (id),
    product_id INTEGER NOT NULL REFERENCES products (id),
    buy INTEGER NOT NULL,
    qty BLOB,
    limit_price INTEGER,
    stop_price INTEGER,
    trail INTEGER,
    stop_loss INTEGER,
    take_profit INTEGER,
    reduce INTEGER NOT NULL,
    until INTEGER,
    who TEXT NOT NULL,
    placed_at INTEGER NOT NULL,
    status TEXT NOT NULL,
    reason TEXT NOT NULL,
    price INTEGER,
    done_at INTEGER
);
CREATE INDEX orders_account ON orders (account_id, status);
CREATE TABLE marks (
    symbol TEXT PRIMARY KEY,
    price INTEGER NOT NULL,
    at INTEGER NOT NULL,
    delay INTEGER NOT NULL,
    open INTEGER NOT NULL,
    day_open INTEGER,
    day_high INTEGER,
    day_low INTEGER,
    looked_at INTEGER NOT NULL,
    doubt INTEGER
);
-- What each account was worth as each day ended, and the least it was.
CREATE TABLE days (
    account_id INTEGER NOT NULL REFERENCES accounts (id),
    day INTEGER NOT NULL,
    equity BLOB NOT NULL,
    low BLOB NOT NULL,
    paid_in BLOB NOT NULL,
    PRIMARY KEY (account_id, day)
);
";

pub struct Store {
    conn: Connection,
}

impl Store {
    /// The accounts in `dir`, made there the first time.
    pub fn open(dir: &Path) -> Result<Store> {
        std::fs::create_dir_all(dir)?;
        let conn = Connection::open(dir.join("accounts.db"))?;
        conn.busy_timeout(Duration::from_secs(5))?;
        wal(&conn)?;
        Store::on(conn)
    }

    fn on(conn: Connection) -> Result<Store> {
        conn.pragma_update(None, "foreign_keys", true)?;
        let store = Store { conn };
        store.write(|store| {
            let conn = &store.conn;
            let made: i64 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
            match made {
                0 => {
                    conn.execute_batch(SCHEMA)?;
                    Ok(conn.pragma_update(None, "user_version", 5)?)
                }
                1..=4 => {
                    let added = [
                        "ALTER TABLE products ADD COLUMN size INTEGER NOT NULL DEFAULT 1000000;
                         ALTER TABLE products ADD COLUMN expires INTEGER;",
                        "ALTER TABLE products ADD COLUMN underlying TEXT;",
                        "ALTER TABLE accounts ADD COLUMN verdict TEXT;",
                        "ALTER TABLE accounts ADD COLUMN clock INTEGER;",
                    ];
                    conn.execute_batch(&added[made as usize - 1..].concat())?;
                    Ok(conn.pragma_update(None, "user_version", 5)?)
                }
                5 => Ok(()),
                _ => Err("A newer Quantika keeps these accounts: update this one".into()),
            }
        })?;
        Ok(store)
    }

    /// Accounts that are gone with it, for a test.
    #[cfg(test)]
    pub(crate) fn scratch() -> Store {
        Store::on(Connection::open_in_memory().unwrap()).unwrap()
    }

    /// Does `act` all at once, or if it fails none of it, with no one else writing meanwhile.
    pub fn write<T>(&self, act: impl FnOnce(&Store) -> Result<T>) -> Result<T> {
        let tx = Transaction::new_unchecked(&self.conn, TransactionBehavior::Immediate)?;
        let done = act(self)?;
        tx.commit()?;
        Ok(done)
    }

    /// Reads with `act`, of one moment, whatever others write meanwhile.
    pub fn read<T>(&self, act: impl FnOnce(&Store) -> Result<T>) -> Result<T> {
        let _tx = Transaction::new_unchecked(&self.conn, TransactionBehavior::Deferred)?;
        act(self)
    }

    /// Why no account called `name` can be opened in `currency` with `cash`, if none can.
    pub fn can_open(&self, name: &str, currency: &str, cash: Money) -> Result<()> {
        crate::can_open(name, currency, cash)?;
        let name = name.trim();
        match self.account(name)? {
            Some(_) => Err(format!("there's an account called {name} already").into()),
            None => Ok(()),
        }
    }

    /// Opens an account called `name` with `cash` in it, `now` or, with `past`, when that is for
    /// it. What the markets were at is forgotten then: the last one's can be of later days.
    pub fn open_account(
        &self,
        name: &str,
        currency: &str,
        kind: AccountKind,
        cash: Money,
        (now, past): (Ts, bool),
    ) -> Result<Account> {
        let name = name.trim();
        self.write(|store| {
            store.can_open(name, currency, cash)?;
            if past {
                store.conn.execute("DELETE FROM marks", [])?;
            }
            let clock = past.then_some(now);
            let night = now.div_euclid(DAY) * DAY;
            let random = RandomState::new().build_hasher().finish();
            let number = format!("QK-{:04}-{:04}", random % 10_000, random / 10_000 % 10_000);
            store.conn.execute(
                "INSERT INTO accounts (number, name, currency, kind, opened_at, night, clock)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![number, name, currency, kind, now, night, clock],
            )?;
            let account = Account {
                id: store.conn.last_insert_rowid(),
                number,
                name: name.to_owned(),
                currency: currency.to_owned(),
                kind,
                opened: now,
                night,
                agents: false,
                ended: None,
                verdict: None,
                clock,
            };
            let deposit = Entry::deposit(now, currency, cash);
            store.post(account.id, &mut Book::default(), &deposit)?;
            Ok(account)
        })
    }

    /// Every account, the open ones first, then the last that ended.
    pub fn accounts(&self) -> Result<Vec<Account>> {
        self.accounts_where("1 ORDER BY ended_at IS NOT NULL, ended_at DESC, id", "")
    }

    /// The open account called `name`, or with that number.
    pub fn account(&self, name: &str) -> Result<Option<Account>> {
        let named = "ended_at IS NULL AND (name = ?1 COLLATE NOCASE OR number = ?1)";
        Ok(self.accounts_where(named, name)?.into_iter().next())
    }

    fn accounts_where(&self, filter: &str, given: &str) -> Result<Vec<Account>> {
        let mut statement = self.conn.prepare(&format!(
            "SELECT id, number, name, currency, kind, opened_at, night, agents, ended_at,
                    verdict, clock, ?1
             FROM accounts WHERE {filter}"
        ))?;
        let rows = statement.query_map([given], |row| {
            Ok(Account {
                id: row.get(0)?,
                number: row.get(1)?,
                name: row.get(2)?,
                currency: row.get(3)?,
                kind: row.get(4)?,
                opened: row.get(5)?,
                night: row.get(6)?,
                agents: row.get(7)?,
                ended: row.get(8)?,
                verdict: row.get(9)?,
                clock: row.get(10)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Lets commands and agents trade `account`, or no longer.
    pub(crate) fn let_agents(&self, account: i64, may: bool) -> Result<()> {
        let sql = "UPDATE accounts SET agents = ?2 WHERE id = ?1";
        self.conn.execute(sql, params![account, may])?;
        Ok(())
    }

    /// Ends `account` for good: it can be read, and that's all.
    pub fn end(&self, account: i64, now: Ts) -> Result<()> {
        self.conn.execute(
            "UPDATE accounts SET ended_at = ?2 WHERE id = ?1 AND ended_at IS NULL",
            params![account, now],
        )?;
        Ok(())
    }

    /// Notes when it is for `account`, which is in the past.
    pub(crate) fn set_clock(&self, account: i64, ts: Ts) -> Result<()> {
        let sql = "UPDATE accounts SET clock = ?2 WHERE id = ?1";
        self.conn.execute(sql, params![account, ts])?;
        Ok(())
    }

    /// Notes how the challenge `account` ended.
    pub(crate) fn judge(&self, account: i64, verdict: Verdict) -> Result<()> {
        let sql = "UPDATE accounts SET verdict = ?2 WHERE id = ?1";
        self.conn.execute(sql, params![account, verdict])?;
        Ok(())
    }

    /// What `account` was worth as the day before that of `ts` ended.
    pub(crate) fn worth_before(&self, account: i64, ts: Ts) -> Result<Option<Money>> {
        let mut statement = self.conn.prepare_cached(
            "SELECT equity FROM days WHERE account_id = ?1 AND day < ?2 ORDER BY day DESC LIMIT 1",
        )?;
        let worth = statement.query_row(params![account, ts.div_euclid(DAY)], |row| row.get(0));
        Ok(worth.optional()?.map(Money))
    }

    /// Notes `product`, or what's new of the one with its symbol and kind: not its size, which
    /// what's held of it was bought by. Returns its id.
    pub fn put_product(&self, product: &Product) -> Result<i64> {
        Ok(self.conn.query_row(
            "INSERT INTO products (symbol, kind, currency, margin, decimals, name, size, expires,
                                   underlying)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT (symbol, kind) DO UPDATE
             SET margin = ?4, decimals = ?5, name = ?6, expires = ?8
             RETURNING id",
            params![
                product.symbol,
                product.kind,
                product.currency,
                product.margin,
                product.decimals as i64,
                product.name,
                product.size,
                product.expires,
                product.underlying
            ],
            |row| row.get(0),
        )?)
    }

    /// Every product an account ever held or ordered, by its id.
    pub fn products(&self) -> Result<HashMap<i64, Product>> {
        let mut statement = (self.conn).prepare_cached(
            "SELECT id, symbol, kind, currency, margin, decimals, name, size, expires, underlying
             FROM products",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(Product {
                id: row.get(0)?,
                symbol: row.get(1)?,
                kind: row.get(2)?,
                currency: row.get(3)?,
                margin: row.get(4)?,
                decimals: row.get::<_, i64>(5)? as usize,
                name: row.get(6)?,
                size: row.get(7)?,
                expires: row.get(8)?,
                underlying: row.get(9)?,
            })
        })?;
        (rows.map(|product| product.map(|product| (product.id, product))))
            .collect::<rusqlite::Result<_>>()
            .map_err(Into::into)
    }

    /// Adds `entry` to `account` and to its `book`, and returns its id. None if one with its key is
    /// there already: it's that one, and changes nothing.
    pub fn post(&self, account: i64, book: &mut Book, entry: &Entry) -> Result<Option<i64>> {
        let id: Option<i64> = (self.conn)
            .prepare_cached(
                "INSERT INTO entries (account_id, ts, what, product_id, order_id, price, key)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT (account_id, key) DO NOTHING RETURNING id",
            )?
            .query_row(
                params![
                    account,
                    entry.ts,
                    entry.what,
                    entry.product,
                    entry.order,
                    entry.price.map(|price| price.0),
                    entry.key
                ],
                |row| row.get(0),
            )
            .optional()?;
        let Some(id) = id else {
            return Ok(None);
        };
        book.apply(entry)?;
        let mut insert =
            (self.conn).prepare_cached("INSERT INTO postings VALUES (?1, ?2, ?3, ?4, ?5, ?6)")?;
        for posting in &entry.postings {
            insert.execute(params![
                id,
                posting.ledger,
                posting.product,
                posting.currency,
                posting.amount.0,
                { posting.qty.0 }
            ])?;
        }
        Ok(Some(id))
    }

    /// `account`'s entries after the one with the id `after`, in the order they were posted, each
    /// with its id.
    pub fn entries(&self, account: i64, after: i64) -> Result<Vec<(i64, Entry)>> {
        let mut statement = self.conn.prepare_cached(
            "SELECT e.id, e.ts, e.what, e.product_id, e.order_id, e.price, e.key,
                    p.ledger, p.product_id, p.currency, p.amount, p.qty
             FROM entries e LEFT JOIN postings p ON p.entry_id = e.id
             WHERE e.account_id = ?1 AND e.id > ?2 ORDER BY e.id, p.rowid",
        )?;
        let mut rows = statement.query(params![account, after])?;
        let mut entries: Vec<(i64, Entry)> = Vec::new();
        while let Some(row) = rows.next()? {
            let id = row.get(0)?;
            if entries.last().is_none_or(|(last, _)| *last != id) {
                entries.push((id, entry_from(row)?));
            }
            if let (Some((_, entry)), Some(ledger)) = (entries.last_mut(), row.get(7)?) {
                entry.postings.push(Posting {
                    ledger,
                    product: row.get(8)?,
                    currency: row.get(9)?,
                    amount: Money(row.get(10)?),
                    qty: Qty(row.get(11)?),
                });
            }
        }
        Ok(entries)
    }

    /// How much of `product` was held in `account` before `ts`.
    pub(crate) fn held(&self, account: i64, product: i64, ts: Ts) -> Result<Qty> {
        let mut statement = self.conn.prepare_cached(
            "SELECT p.qty FROM postings p JOIN entries e ON e.id = p.entry_id
             WHERE e.account_id = ?1 AND p.product_id = ?2 AND e.ts < ?3",
        )?;
        let rows = statement.query_map([account, product, ts], |row| row.get(0))?;
        let mut held = Qty::ZERO;
        for qty in rows {
            held += Qty(qty?);
        }
        Ok(held)
    }

    /// Keeps `order`, as a new one if it has no id yet.
    pub(crate) fn save_order(&self, order: &mut Order) -> Result<()> {
        let raw = |price: Option<Price>| price.map(|price| price.0);
        let id: i64 = (self.conn)
            .prepare_cached(
                "INSERT OR REPLACE INTO orders VALUES (nullif(?1, 0), ?2, ?3, ?4, ?5, ?6, ?7, ?8,
                 ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18) RETURNING id",
            )?
            .query_row(
                params![
                    order.id,
                    order.account,
                    order.product,
                    order.side == Side::Buy,
                    order.qty.map(|qty| qty.0),
                    raw(order.limit),
                    raw(order.stop),
                    raw(order.trail),
                    raw(order.stop_loss),
                    raw(order.take_profit),
                    order.reduce,
                    order.until,
                    order.who,
                    order.placed,
                    order.status,
                    order.reason,
                    raw(order.price),
                    order.done
                ],
                |row| row.get(0),
            )?;
        order.id = id;
        Ok(())
    }

    /// `account`'s orders, the oldest first: those that wait, or with `all` every one it had.
    pub fn orders(&self, account: i64, all: bool) -> Result<Vec<Order>> {
        self.orders_where(
            "account_id = ?1 AND (?2 OR status = 'working')",
            [account, all as i64],
        )
    }

    pub fn order(&self, id: i64) -> Result<Option<Order>> {
        Ok(self.orders_where("id = ?1", [id])?.pop())
    }

    fn orders_where(&self, filter: &str, given: impl Params) -> Result<Vec<Order>> {
        let sql = format!("SELECT * FROM orders WHERE {filter} ORDER BY id");
        let mut statement = self.conn.prepare_cached(&sql)?;
        let rows = statement.query_map(given, |row| {
            Ok(Order {
                id: row.get(0)?,
                account: row.get(1)?,
                product: row.get(2)?,
                side: if row.get(3)? { Side::Buy } else { Side::Sell },
                qty: row.get::<_, Option<i128>>(4)?.map(Qty),
                limit: price(row, 5)?,
                stop: price(row, 6)?,
                trail: price(row, 7)?,
                stop_loss: price(row, 8)?,
                take_profit: price(row, 9)?,
                reduce: row.get(10)?,
                until: row.get(11)?,
                who: row.get(12)?,
                placed: row.get(13)?,
                status: row.get(14)?,
                reason: row.get(15)?,
                price: price(row, 16)?,
                done: row.get(17)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub(crate) fn save_mark(&self, symbol: &str, mark: &Mark) -> Result<()> {
        let look = &mark.look;
        let day = |at: usize| look.day.map(|day| day[at].0);
        (self.conn)
            .prepare_cached(
                "INSERT OR REPLACE INTO marks VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            )?
            .execute(params![
                symbol,
                look.price.0,
                look.at,
                look.delay,
                look.open,
                day(0),
                day(1),
                day(2),
                mark.looked,
                mark.doubt.map(|price| price.0)
            ])?;
        Ok(())
    }

    pub fn marks(&self) -> Result<Marks> {
        let mut statement = self.conn.prepare_cached("SELECT * FROM marks")?;
        let rows = statement.query_map([], |row| {
            let day = [price(row, 5)?, price(row, 6)?, price(row, 7)?];
            let look = Look {
                price: Price(row.get(1)?),
                at: row.get(2)?,
                delay: row.get(3)?,
                open: row.get(4)?,
                day: match day {
                    [Some(open), Some(high), Some(low)] => Some([open, high, low]),
                    _ => None,
                },
            };
            let mark = Mark {
                look,
                looked: row.get(8)?,
                doubt: price(row, 9)?,
            };
            Ok((row.get(0)?, mark))
        })?;
        Ok(Marks(rows.collect::<rusqlite::Result<_>>()?))
    }

    /// Notes that `account`'s interest is posted up to the midnight `night`.
    pub(crate) fn save_night(&self, account: i64, night: Ts) -> Result<()> {
        let sql = "UPDATE accounts SET night = ?2 WHERE id = ?1";
        self.conn.prepare_cached(sql)?.execute([account, night])?;
        Ok(())
    }

    /// Notes what `account` was worth on the day of `ts`, and the least it was since last noted.
    pub(crate) fn save_day(&self, account: i64, ts: Ts, day: &Day) -> Result<()> {
        (self.conn)
            .prepare_cached(
                "INSERT INTO days VALUES (?1, ?2, ?3, ?4, ?5) ON CONFLICT DO UPDATE
                 SET equity = excluded.equity, paid_in = excluded.paid_in,
                     low = min(low, excluded.low)",
            )?
            .execute(params![
                account,
                ts.div_euclid(DAY),
                day.equity.0,
                day.low.0,
                day.paid_in.0
            ])?;
        Ok(())
    }

    /// What `account` was worth each day, the first one first, by the midnight it started at.
    pub fn days(&self, account: i64) -> Result<Vec<(Ts, Day)>> {
        let mut statement = self.conn.prepare_cached(
            "SELECT day, equity, low, paid_in FROM days WHERE account_id = ?1 ORDER BY day",
        )?;
        let rows = statement.query_map([account], |row| {
            let day = Day {
                equity: Money(row.get(1)?),
                low: Money(row.get(2)?),
                paid_in: Money(row.get(3)?),
            };
            Ok((row.get::<_, i64>(0)? * DAY, day))
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// What `account`'s entries add up to.
    pub fn book(&self, account: i64) -> Result<Book> {
        let mut book = Book::default();
        for (_, entry) in self.entries(account, 0)? {
            book.apply(&entry)?;
        }
        Ok(book)
    }
}

fn price(row: &Row, at: usize) -> rusqlite::Result<Option<Price>> {
    Ok(row.get::<_, Option<i64>>(at)?.map(Price))
}

fn entry_from(row: &Row) -> rusqlite::Result<Entry> {
    Ok(Entry {
        ts: row.get(1)?,
        what: row.get(2)?,
        product: row.get(3)?,
        order: row.get(4)?,
        price: price(row, 5)?,
        key: row.get(6)?,
        postings: Vec::new(),
    })
}
