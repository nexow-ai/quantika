//! Where accounts are kept: a SQLite file of their own, one for the whole computer. What it says
//! of an account is its entries, which nothing changes or removes.

use std::collections::HashMap;
use std::hash::{BuildHasher, Hasher, RandomState};
use std::path::Path;
use std::time::Duration;

use quantika_core::{Money, Price, Qty, Ts};
use quantika_data::catalog::wal;
use rusqlite::{Connection, OptionalExtension, Row, Transaction, TransactionBehavior, params};

use crate::{Book, CURRENCIES, Entry, Posting, Product, Result};

named! {
    /// What an account may do.
    AccountKind {
        /// It borrows: shares on half their price, contracts, and selling what it doesn't have.
        Margin = "margin",
        /// It pays all it buys in full, and only sells what it has.
        Cash = "cash",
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
    /// When it was closed for good, by its owner or with nothing left in it.
    pub ended: Option<Ts>,
}

const SCHEMA: &str = "
CREATE TABLE accounts (
    id INTEGER PRIMARY KEY,
    number TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    currency TEXT NOT NULL,
    kind TEXT NOT NULL,
    opened_at INTEGER NOT NULL,
    ended_at INTEGER
);
CREATE UNIQUE INDEX accounts_open ON accounts (name COLLATE NOCASE) WHERE ended_at IS NULL;
CREATE TABLE products (
    id INTEGER PRIMARY KEY,
    symbol TEXT NOT NULL,
    kind TEXT NOT NULL,
    currency TEXT NOT NULL,
    margin INTEGER NOT NULL,
    name TEXT NOT NULL,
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
        conn.pragma_update(None, "foreign_keys", true)?;
        let store = Store { conn };
        store.write(|store| {
            let conn = &store.conn;
            let made: i64 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
            if made == 0 {
                conn.execute_batch(SCHEMA)?;
                conn.pragma_update(None, "user_version", 1)?;
            }
            Ok(())
        })?;
        Ok(store)
    }

    /// Does `act` all at once, or if it fails none of it, with no one else writing meanwhile.
    pub fn write<T>(&self, act: impl FnOnce(&Store) -> Result<T>) -> Result<T> {
        let tx = Transaction::new_unchecked(&self.conn, TransactionBehavior::Immediate)?;
        let done = act(self)?;
        tx.commit()?;
        Ok(done)
    }

    /// Opens an account called `name` with `cash` in it.
    pub fn open_account(
        &self,
        name: &str,
        currency: &str,
        kind: AccountKind,
        cash: Money,
        now: Ts,
    ) -> Result<Account> {
        let name = name.trim();
        if name.is_empty() {
            return Err("an account needs a name".into());
        }
        if !CURRENCIES.contains(&currency) {
            return Err(format!("no accounts in {currency}: {}", CURRENCIES.join(", ")).into());
        }
        if cash <= Money::ZERO {
            return Err("an account opens with some money in it".into());
        }
        self.write(|store| {
            if store.account(name)?.is_some() {
                return Err(format!("there's an account called {name} already").into());
            }
            let random = RandomState::new().build_hasher().finish();
            let number = format!("QK-{:04}-{:04}", random % 10_000, random / 10_000 % 10_000);
            store.conn.execute(
                "INSERT INTO accounts (number, name, currency, kind, opened_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![number, name, currency, kind, now],
            )?;
            let account = Account {
                id: store.conn.last_insert_rowid(),
                number,
                name: name.to_owned(),
                currency: currency.to_owned(),
                kind,
                opened: now,
                ended: None,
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
            "SELECT id, number, name, currency, kind, opened_at, ended_at, ?1 FROM accounts
             WHERE {filter}"
        ))?;
        let rows = statement.query_map([given], |row| {
            Ok(Account {
                id: row.get(0)?,
                number: row.get(1)?,
                name: row.get(2)?,
                currency: row.get(3)?,
                kind: row.get(4)?,
                opened: row.get(5)?,
                ended: row.get(6)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Ends `account` for good: it can be read, and that's all.
    pub fn end(&self, account: i64, now: Ts) -> Result<()> {
        self.conn.execute(
            "UPDATE accounts SET ended_at = ?2 WHERE id = ?1 AND ended_at IS NULL",
            params![account, now],
        )?;
        Ok(())
    }

    /// Notes `product`, or what's new of the one with its symbol and kind. Returns its id.
    pub fn put_product(&self, product: &Product) -> Result<i64> {
        Ok(self.conn.query_row(
            "INSERT INTO products (symbol, kind, currency, margin, name)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT (symbol, kind) DO UPDATE SET margin = ?4, name = ?5
             RETURNING id",
            params![
                product.symbol,
                product.kind,
                product.currency,
                product.margin,
                product.name
            ],
            |row| row.get(0),
        )?)
    }

    /// Every product an account ever held or ordered, by its id.
    pub fn products(&self) -> Result<HashMap<i64, Product>> {
        let mut statement = (self.conn)
            .prepare_cached("SELECT id, symbol, kind, currency, margin, name FROM products")?;
        let rows = statement.query_map([], |row| {
            Ok(Product {
                id: row.get(0)?,
                symbol: row.get(1)?,
                kind: row.get(2)?,
                currency: row.get(3)?,
                margin: row.get(4)?,
                name: row.get(5)?,
            })
        })?;
        (rows.map(|product| product.map(|product| (product.id, product))))
            .collect::<rusqlite::Result<_>>()
            .map_err(Into::into)
    }

    /// Adds `entry` to `account` and to its `book`. Returns whether it did: one with the key of
    /// another that's there already is that one, and changes nothing.
    pub fn post(&self, account: i64, book: &mut Book, entry: &Entry) -> Result<bool> {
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
            return Ok(false);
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
        Ok(true)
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

    /// What `account`'s entries add up to.
    pub fn book(&self, account: i64) -> Result<Book> {
        let mut book = Book::default();
        for (_, entry) in self.entries(account, 0)? {
            book.apply(&entry)?;
        }
        Ok(book)
    }
}

fn entry_from(row: &Row) -> rusqlite::Result<Entry> {
    Ok(Entry {
        ts: row.get(1)?,
        what: row.get(2)?,
        product: row.get(3)?,
        order: row.get(4)?,
        price: row.get::<_, Option<i64>>(5)?.map(Price),
        key: row.get(6)?,
        postings: Vec::new(),
    })
}
