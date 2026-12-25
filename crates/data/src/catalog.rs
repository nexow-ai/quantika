//! The catalog: a SQLite file that says which instruments and bar series there are, and keeps
//! backtest runs and the watchlist. The bars themselves are in [`crate::store`] files.

use std::error::Error;
use std::path::{Path, PathBuf};

use quantika_core::{AssetClass, Bar, Fill, Instrument, InstrumentId, Interval, Price, Qty, Ts};
use rusqlite::types::Value as Sql;
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use serde_json::Value;

use crate::store::{self, Series};

pub type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

/// The folder in a project with its own data: its catalog, bars, layout and live run.
pub const PROJECT_HOME: &str = ".quantika";

/// `$QUANTIKA_HOME`; else the data of the project the current folder is in; else Quantika's
/// own, [`shared_home`].
pub fn default_home() -> PathBuf {
    if let Some(home) = std::env::var_os("QUANTIKA_HOME") {
        return PathBuf::from(home);
    }
    let here = std::env::current_dir().ok();
    (here.as_deref().and_then(project_home)).unwrap_or_else(shared_home)
}

/// Quantika's own data, no project's: `$XDG_DATA_HOME/quantika`, else
/// `~/.local/share/quantika`. What a project's data starts as a copy of, and where its
/// strategies are built.
pub fn shared_home() -> PathBuf {
    let base = std::env::var_os("XDG_DATA_HOME")
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| Path::new(&home).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("quantika")
}

/// The data of the project `dir` is in: the nearest [`PROJECT_HOME`] from it up. The home folder
/// and `/` are no project, so it stops short of them.
pub fn project_home(dir: &Path) -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    project_home_under(dir, home.as_deref())
}

fn project_home_under(dir: &Path, home: Option<&Path>) -> Option<PathBuf> {
    (dir.ancestors())
        .take_while(|dir| Some(*dir) != home && dir.parent().is_some())
        .map(|dir| dir.join(PROJECT_HOME))
        .find(|data| data.is_dir())
}

/// Gives the project in `root` data of its own, unless it has some: a copy of `shared`'s catalog
/// and bars, so it has all there was, recorded ticks linked rather than copied, as they can be
/// large, and a `.gitignore` that has git skip it all. Returns its folder. The alerts stay
/// `shared`'s: copied, each would be told again by every project's Quantika.
pub fn adopt(root: &Path, shared: &Path) -> Result<PathBuf> {
    let home = root.join(PROJECT_HOME);
    if home.is_dir() {
        return Ok(home);
    }
    // Made beside it, then renamed into place whole: another Quantika may be making it too.
    static MAKING: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = MAKING.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let making = root.join(format!("{PROJECT_HOME}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&making);
    std::fs::create_dir_all(&making)?;
    std::fs::write(making.join(".gitignore"), "*\n")?;
    if shared.join("catalog.db").is_file() {
        // As it is now, whole, even while another Quantika writes to it.
        let from = Connection::open(shared.join("catalog.db"))?;
        from.busy_timeout(std::time::Duration::from_secs(5))?;
        let to = making.join("catalog.db");
        from.execute("VACUUM INTO ?1", [to.to_string_lossy()])?;
        Connection::open(&to)?.execute("DELETE FROM alerts", [])?;
    }
    copy(&shared.join("bars"), &making.join("bars"), false)?;
    copy(&shared.join("ticks"), &making.join("ticks"), true)?;
    match std::fs::rename(&making, &home) {
        Ok(()) => Ok(home),
        Err(_) if home.is_dir() => {
            let _ = std::fs::remove_dir_all(&making);
            Ok(home)
        }
        Err(err) => Err(err.into()),
    }
}

/// Copies a project's data, `from`, to `to`, for a copy of the project: its catalog as it is
/// now, but without the alerts, which each would tell, its recorded ticks linked, the rest
/// copied, but no socket of a run going there.
pub fn duplicate(from: &Path, to: &Path) -> Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let (source, target) = (entry.path(), to.join(entry.file_name()));
        match entry.file_name().to_str() {
            Some("catalog.db") => {
                let from = Connection::open(&source)?;
                from.busy_timeout(std::time::Duration::from_secs(5))?;
                from.execute("VACUUM INTO ?1", [target.to_string_lossy()])?;
                let to = Connection::open(&target)?;
                let alerts = "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE name = 'alerts')";
                if to.query_row(alerts, [], |row| row.get(0))? {
                    to.execute("DELETE FROM alerts", [])?;
                }
            }
            // In the copy above.
            Some("catalog.db-wal" | "catalog.db-shm") => {}
            Some("ticks") => copy(&source, &target, true)?,
            _ => copy_one(&entry, &target, false)?,
        }
    }
    Ok(())
}

/// How many backtest runs the catalog in `home` keeps, read without changing it, or `None`
/// without one.
pub fn runs_in(home: &Path) -> Option<i64> {
    let read_only = rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY;
    let conn = Connection::open_with_flags(home.join("catalog.db"), read_only).ok()?;
    conn.busy_timeout(std::time::Duration::from_secs(1)).ok()?;
    conn.query_row("SELECT count(*) FROM runs", [], |row| row.get(0))
        .ok()
}

/// Copies the folder `from` to `to`, or links its files where `link` and it can: there's
/// nothing to copy when it isn't there.
fn copy(from: &Path, to: &Path, link: bool) -> std::io::Result<()> {
    let Ok(entries) = std::fs::read_dir(from) else {
        return Ok(());
    };
    std::fs::create_dir_all(to)?;
    for entry in entries {
        let entry = entry?;
        copy_one(&entry, &to.join(entry.file_name()), link)?;
    }
    Ok(())
}

/// Copies a folder, a file or a link, whole: a socket or a pipe, made by a program running, is
/// left behind.
pub fn copy_one(entry: &std::fs::DirEntry, to: &Path, link: bool) -> std::io::Result<()> {
    let (kind, from) = (entry.file_type()?, entry.path());
    if kind.is_dir() {
        copy(&from, to, link)
    } else if kind.is_symlink() {
        std::os::unix::fs::symlink(std::fs::read_link(&from)?, to)
    } else if kind.is_file() && !(link && std::fs::hard_link(&from, to).is_ok()) {
        std::fs::copy(&from, to).map(drop)
    } else {
        Ok(())
    }
}

const SCHEMA: &str = "
CREATE TABLE instruments (
    id INTEGER PRIMARY KEY,
    symbol TEXT NOT NULL,
    venue TEXT NOT NULL,
    asset_class TEXT NOT NULL,
    currency TEXT NOT NULL,
    tick INTEGER NOT NULL,
    lot INTEGER NOT NULL,
    multiplier INTEGER NOT NULL,
    name TEXT NOT NULL,
    UNIQUE (symbol, venue)
);
CREATE TABLE series (
    instrument_id INTEGER NOT NULL REFERENCES instruments (id),
    interval TEXT NOT NULL,
    first_ts INTEGER NOT NULL,
    last_ts INTEGER NOT NULL,
    count INTEGER NOT NULL,
    source TEXT NOT NULL,
    updated_at INTEGER NOT NULL,
    PRIMARY KEY (instrument_id, interval)
);
CREATE TABLE runs (
    id INTEGER PRIMARY KEY,
    created_at INTEGER NOT NULL,
    strategy TEXT NOT NULL,
    spec TEXT NOT NULL,
    from_ts INTEGER NOT NULL,
    to_ts INTEGER NOT NULL,
    metrics TEXT NOT NULL,
    equity BLOB NOT NULL
);
CREATE TABLE fills (
    run_id INTEGER NOT NULL REFERENCES runs (id) ON DELETE CASCADE,
    ts INTEGER NOT NULL,
    symbol TEXT NOT NULL,
    side TEXT NOT NULL,
    price INTEGER NOT NULL,
    qty INTEGER NOT NULL,
    fee REAL NOT NULL
);
CREATE INDEX fills_run ON fills (run_id);
CREATE TABLE watchlist (
    symbol TEXT PRIMARY KEY,
    label TEXT NOT NULL,
    name TEXT NOT NULL,
    position INTEGER NOT NULL
);
";

/// What each version after the first adds to the one before it, for a catalog to be brought up to
/// date from whichever it is at. Never changed once released: another version is added.
const UPGRADES: [&str; 2] = [
    "
CREATE TABLE alerts (
    id INTEGER PRIMARY KEY,
    symbol TEXT NOT NULL,
    above INTEGER,
    price REAL NOT NULL,
    created_at INTEGER NOT NULL,
    fired_at INTEGER,
    fired_price REAL
);
",
    // The defaults grew: they go first, in their order, and what was added keeps its own after
    // them. See `Catalog::open`.
    "UPDATE watchlist SET position = position + 1000;",
];
/// The version whose defaults the watchlist has.
const DEFAULTS_VERSION: i64 = 3;

/// A bar series the catalog knows of.
#[derive(Clone, Debug, PartialEq)]
pub struct SeriesInfo {
    /// The instrument's catalog id.
    pub id: i64,
    pub instrument: Instrument,
    pub interval: Interval,
    pub first: Ts,
    pub last: Ts,
    pub count: i64,
    pub updated_at: Ts,
}

/// A symbol on the watchlist.
#[derive(Clone, Debug, PartialEq)]
pub struct Watch {
    pub symbol: String,
    /// What the Markets tab calls it: `SP500`.
    pub label: String,
    pub name: String,
}

/// A price to be told of.
#[derive(Clone, Debug, PartialEq)]
pub struct Alert {
    pub id: i64,
    pub symbol: String,
    /// Whether it waits for the price to come up to it, or down. None until it's known which side
    /// of it the price is on.
    pub above: Option<bool>,
    pub price: f64,
    /// When it fired and the price then, if it has.
    pub fired: Option<(Ts, f64)>,
}

/// A backtest run to keep.
pub struct NewRun<'a> {
    pub strategy: &'a str,
    /// The command that ran it, to run it again.
    pub spec: &'a str,
    pub from: Ts,
    pub to: Ts,
    /// The report's numbers, in its order.
    pub metrics: &'a [(&'a str, f64)],
    pub equity: &'a [(Ts, f64)],
    /// Fills, with the symbol of each one's instrument.
    pub fills: &'a [(Fill, &'a str)],
}

/// A kept backtest run.
#[derive(Clone, Debug, PartialEq)]
pub struct RunInfo {
    pub id: i64,
    pub created_at: Ts,
    pub strategy: String,
    pub spec: String,
    pub from: Ts,
    pub to: Ts,
    pub metrics: Vec<(String, f64)>,
}

/// A kept fill.
#[derive(Clone, Debug, PartialEq)]
pub struct FillRow {
    pub ts: Ts,
    pub symbol: String,
    pub side: String,
    pub price: Price,
    pub qty: Qty,
    pub fee: f64,
}

pub struct Catalog {
    conn: Connection,
    home: PathBuf,
}

impl Catalog {
    /// The catalog in `home`, made with the default watchlist the first time.
    pub fn open(home: &Path) -> Result<Catalog> {
        std::fs::create_dir_all(home)?;
        let conn = Connection::open(home.join("catalog.db"))?;
        conn.busy_timeout(std::time::Duration::from_secs(5))?;
        wal(&conn)?;
        conn.pragma_update(None, "foreign_keys", true)?;
        let newest = 1 + UPGRADES.len() as i64;
        let version = |conn: &Connection| -> rusqlite::Result<i64> {
            conn.query_row("PRAGMA user_version", [], |row| row.get(0))
        };
        if version(&conn)? < newest {
            // Locked before it's read again: another Quantika may be at it too.
            let tx = Transaction::new_unchecked(&conn, TransactionBehavior::Immediate)?;
            let was = version(&tx)?;
            let mut at = was;
            if at == 0 {
                tx.execute_batch(SCHEMA)?;
                at = 1;
            }
            for upgrade in UPGRADES.iter().skip(at as usize - 1) {
                tx.execute_batch(upgrade)?;
            }
            // Once: one removed after this isn't put back.
            if was < DEFAULTS_VERSION {
                for (position, (label, symbol, name)) in crate::yahoo::defaults().enumerate() {
                    tx.execute(
                        "INSERT INTO watchlist VALUES (?1, ?2, ?3, ?4)
                         ON CONFLICT (symbol) DO UPDATE SET label = ?2, name = ?3, position = ?4",
                        params![symbol, label, name, position as i64],
                    )?;
                }
            }
            // One made by a later Quantika is left as it is: it has all this one needs.
            tx.pragma_update(None, "user_version", at.max(newest))?;
            tx.commit()?;
        }
        Ok(Catalog {
            conn,
            home: home.to_owned(),
        })
    }

    pub fn home(&self) -> &Path {
        &self.home
    }

    /// Adds `instrument`, or updates the one with its symbol and venue. Returns its id.
    pub fn put_instrument(&self, instrument: &Instrument) -> Result<i64> {
        let id = self.conn.query_row(
            "INSERT INTO instruments (symbol, venue, asset_class, currency, tick, lot, multiplier, name)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT (symbol, venue) DO UPDATE SET asset_class = ?3, currency = ?4, tick = ?5,
                 lot = ?6, multiplier = ?7, name = ?8
             RETURNING id",
            params![
                instrument.symbol,
                instrument.venue,
                instrument.asset_class.name(),
                instrument.currency,
                instrument.tick.0,
                kept(instrument.lot),
                instrument.multiplier,
                instrument.name,
            ],
            |row| row.get(0),
        )?;
        Ok(id)
    }

    /// The instrument `symbol` at `venue`, and its id.
    pub fn instrument(&self, symbol: &str, venue: &str) -> Result<Option<(i64, Instrument)>> {
        let found = self
            .conn
            .query_row(
                "SELECT id, symbol, venue, asset_class, currency, tick, lot, multiplier, name
                 FROM instruments WHERE symbol = ?1 AND venue = ?2",
                params![symbol, venue],
                |row| Ok((row.get(0)?, instrument_from(row, 1)?)),
            )
            .optional()?;
        Ok(found)
    }

    /// Every series, by symbol and then interval.
    pub fn series(&self) -> Result<Vec<SeriesInfo>> {
        self.series_where("1", params![])
    }

    /// Instrument `id`'s series of `interval`, if there is one.
    pub fn series_of(&self, id: i64, interval: Interval) -> Result<Option<SeriesInfo>> {
        let found = self.series_where(
            "s.instrument_id = ?1 AND s.interval = ?2",
            params![id, interval.name()],
        )?;
        Ok(found.into_iter().next())
    }

    fn series_where(&self, filter: &str, args: &[&dyn rusqlite::ToSql]) -> Result<Vec<SeriesInfo>> {
        let sql = format!(
            "SELECT i.id, i.symbol, i.venue, i.asset_class, i.currency, i.tick, i.lot, i.multiplier,
                    i.name, s.interval, s.first_ts, s.last_ts, s.count, s.updated_at
             FROM series s JOIN instruments i ON i.id = s.instrument_id
             WHERE {filter} ORDER BY i.symbol, s.interval"
        );
        let mut statement = self.conn.prepare(&sql)?;
        let rows = statement.query_map(args, |row| {
            let interval: String = row.get(9)?;
            Ok((
                row.get(0)?,
                instrument_from(row, 1)?,
                interval,
                row.get(10)?,
                row.get(11)?,
                row.get(12)?,
                row.get(13)?,
            ))
        })?;
        let mut all = Vec::new();
        for row in rows {
            let (id, instrument, interval, first, last, count, updated_at) = row?;
            // An interval this build doesn't know is left out rather than failing the list.
            if let Some(interval) = Interval::parse(&interval) {
                all.push(SeriesInfo {
                    id,
                    instrument,
                    interval,
                    first,
                    last,
                    count,
                    updated_at,
                });
            }
        }
        Ok(all)
    }

    /// Adds `bars` to instrument `id`'s series of `interval`, as [`store::append`] does, or
    /// with `replace` makes them all it holds, as [`store::replace`] does. Notes what the series
    /// holds now, and returns how many bars that is.
    pub fn save_bars(
        &self,
        id: i64,
        interval: Interval,
        bars: &[Bar],
        source: &str,
        replace: bool,
    ) -> Result<u64> {
        let path = store::path(&self.home, interval, id);
        let count = match replace {
            true => store::replace(&path, interval, bars)?,
            false => store::append(&path, interval, bars)?,
        };
        let series = Series::open(&path, interval)?;
        let (Some(first), Some(last)) = (series.bars().first(), series.bars().last()) else {
            return Ok(0);
        };
        self.conn.execute(
            "INSERT INTO series VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT (instrument_id, interval) DO UPDATE SET first_ts = ?3, last_ts = ?4,
                 count = ?5, source = ?6, updated_at = ?7",
            params![
                id,
                interval.name(),
                first.ts,
                last.ts,
                count as i64,
                source,
                quantika_core::time::now()
            ],
        )?;
        Ok(count)
    }

    /// Instrument `id`'s bars of `interval`, mapped into memory.
    pub fn open_series(&self, id: i64, interval: Interval) -> Result<Series> {
        Ok(Series::open(
            &store::path(&self.home, interval, id),
            interval,
        )?)
    }

    /// Keeps a backtest run. Returns its id.
    pub fn save_run(&self, run: &NewRun) -> Result<i64> {
        let metrics = Value::Array(
            (run.metrics.iter())
                .map(|(name, value)| serde_json::json!([name, value]))
                .collect(),
        );
        let mut equity = Vec::with_capacity(run.equity.len() * 16);
        for (ts, value) in run.equity {
            equity.extend_from_slice(&ts.to_le_bytes());
            equity.extend_from_slice(&value.to_le_bytes());
        }
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO runs (created_at, strategy, spec, from_ts, to_ts, metrics, equity)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                quantika_core::time::now(),
                run.strategy,
                run.spec,
                run.from,
                run.to,
                metrics.to_string(),
                equity
            ],
        )?;
        let id = tx.last_insert_rowid();
        {
            let mut insert = tx.prepare("INSERT INTO fills VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)")?;
            for (fill, symbol) in run.fills {
                insert.execute(params![
                    id,
                    fill.ts,
                    symbol,
                    fill.side.name(),
                    fill.price.0,
                    kept(fill.qty),
                    fill.fee.to_f64()
                ])?;
            }
        }
        tx.commit()?;
        Ok(id)
    }

    /// Kept runs, newest first.
    pub fn runs(&self) -> Result<Vec<RunInfo>> {
        let mut statement = self.conn.prepare(
            "SELECT id, created_at, strategy, spec, from_ts, to_ts, metrics FROM runs ORDER BY id DESC",
        )?;
        let rows = statement.query_map([], |row| {
            let metrics: String = row.get(6)?;
            Ok(RunInfo {
                id: row.get(0)?,
                created_at: row.get(1)?,
                strategy: row.get(2)?,
                spec: row.get(3)?,
                from: row.get(4)?,
                to: row.get(5)?,
                metrics: parse_metrics(&metrics),
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Run `id`'s equity curve.
    pub fn run_equity(&self, id: i64) -> Result<Vec<(Ts, f64)>> {
        let blob: Vec<u8> =
            self.conn
                .query_row("SELECT equity FROM runs WHERE id = ?1", [id], |row| {
                    row.get(0)
                })?;
        Ok(blob
            .as_chunks::<16>()
            .0
            .iter()
            .map(|point| {
                let (ts, value) = point.split_at(8);
                let ts = i64::from_le_bytes(ts.try_into().expect("8 of 16 bytes"));
                let value = f64::from_le_bytes(value.try_into().expect("8 of 16 bytes"));
                (ts, value)
            })
            .collect())
    }

    /// Run `id`'s fills, in time order.
    pub fn run_fills(&self, id: i64) -> Result<Vec<FillRow>> {
        let mut statement = self.conn.prepare(
            "SELECT ts, symbol, side, price, qty, fee FROM fills WHERE run_id = ?1 ORDER BY rowid",
        )?;
        let rows = statement.query_map([id], |row| {
            Ok(FillRow {
                ts: row.get(0)?,
                symbol: row.get(1)?,
                side: row.get(2)?,
                price: Price(row.get(3)?),
                qty: quantity(row, 4)?,
                fee: row.get(5)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn delete_run(&self, id: i64) -> Result<()> {
        self.conn.execute("DELETE FROM runs WHERE id = ?1", [id])?;
        Ok(())
    }

    /// The watchlist, group by group, in its order within each.
    pub fn watchlist(&self) -> Result<Vec<Watch>> {
        let mut statement = self
            .conn
            .prepare("SELECT symbol, label, name FROM watchlist ORDER BY position")?;
        let rows = statement.query_map([], |row| {
            Ok(Watch {
                symbol: row.get(0)?,
                label: row.get(1)?,
                name: row.get(2)?,
            })
        })?;
        let mut watchlist: Vec<Watch> = rows.collect::<rusqlite::Result<_>>()?;
        watchlist.sort_by_key(|watch| crate::yahoo::group(&watch.symbol));
        Ok(watchlist)
    }

    /// Puts `watch` at the end of its group of the watchlist, or renames it if it is on it already.
    pub fn add_watch(&self, watch: &Watch) -> Result<()> {
        self.conn.execute(
            "INSERT INTO watchlist VALUES (?1, ?2, ?3, (SELECT COALESCE(MAX(position), -1) + 1 FROM watchlist))
             ON CONFLICT (symbol) DO UPDATE SET label = ?2, name = ?3",
            params![watch.symbol, watch.label, watch.name],
        )?;
        Ok(())
    }

    /// The alerts, those waiting first and then those that fired, the latest first of each.
    pub fn alerts(&self) -> Result<Vec<Alert>> {
        let mut statement = self.conn.prepare(
            "SELECT id, symbol, above, price, fired_at, fired_price FROM alerts
             ORDER BY fired_at IS NOT NULL, fired_at DESC, id DESC",
        )?;
        let rows = statement.query_map([], |row| {
            let fired: Option<Ts> = row.get(4)?;
            Ok(Alert {
                id: row.get(0)?,
                symbol: row.get(1)?,
                above: row.get(2)?,
                price: row.get(3)?,
                fired: match fired {
                    Some(at) => Some((at, row.get(5)?)),
                    None => None,
                },
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Adds an alert for when `symbol` gets to `price`: from below if it's `above`, from above if
    /// it isn't, or from wherever it turns out to be. Returns its id.
    pub fn add_alert(&self, symbol: &str, above: Option<bool>, price: f64) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO alerts (symbol, above, price, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![symbol, above, price, quantika_core::time::now()],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Which way alert `id` waits for its price, once that's known.
    pub fn aim_alert(&self, id: i64, above: bool) -> Result<()> {
        self.conn.execute(
            "UPDATE alerts SET above = ?2 WHERE id = ?1 AND above IS NULL",
            params![id, above],
        )?;
        Ok(())
    }

    /// Notes that alert `id` fired at `price`. Returns whether it was this that did it: of more
    /// than one Quantika that see its price, one tells.
    pub fn fire_alert(&self, id: i64, price: f64) -> Result<bool> {
        let fired = self.conn.execute(
            "UPDATE alerts SET fired_at = ?2, fired_price = ?3 WHERE id = ?1 AND fired_at IS NULL",
            params![id, quantika_core::time::now(), price],
        )?;
        Ok(fired == 1)
    }

    /// Has alert `id` wait again, for its price from wherever it is now.
    pub fn renew_alert(&self, id: i64) -> Result<()> {
        self.conn.execute(
            "UPDATE alerts SET above = NULL, fired_at = NULL, fired_price = NULL WHERE id = ?1",
            [id],
        )?;
        Ok(())
    }

    pub fn remove_alert(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM alerts WHERE id = ?1", [id])?;
        Ok(())
    }

    pub fn remove_watch(&self, symbol: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM watchlist WHERE symbol = ?1", [symbol])?;
        Ok(())
    }
}

/// `qty` as the database keeps it: an integer, or a real past what 64 bits hold, which is exact to
/// 15 digits.
fn kept(qty: Qty) -> Sql {
    i64::try_from(qty.0).map_or(Sql::Real(qty.0 as f64), Sql::Integer)
}

/// The quantity in column `at`, as [`kept`] wrote it.
fn quantity(row: &rusqlite::Row, at: usize) -> rusqlite::Result<Qty> {
    Ok(Qty(match row.get(at)? {
        Sql::Real(raw) => raw as i128,
        _ => row.get::<_, i64>(at)?.into(),
    }))
}

fn instrument_from(row: &rusqlite::Row, at: usize) -> rusqlite::Result<Instrument> {
    let class: String = row.get(at + 2)?;
    Ok(Instrument {
        id: InstrumentId::default(),
        symbol: row.get(at)?,
        venue: row.get(at + 1)?,
        asset_class: AssetClass::parse(&class),
        currency: row.get(at + 3)?,
        tick: Price(row.get(at + 4)?),
        lot: quantity(row, at + 5)?,
        multiplier: row.get(at + 6)?,
        name: row.get(at + 7)?,
    })
}

/// `[["sharpe", 1.2], …]`, as [`Catalog::save_run`] writes them.
fn parse_metrics(json: &str) -> Vec<(String, f64)> {
    let parsed: Value = serde_json::from_str(json).unwrap_or(Value::Null);
    (parsed.as_array().map_or(&[][..], |all| all))
        .iter()
        .filter_map(|pair| Some((pair[0].as_str()?.to_owned(), pair[1].as_f64()?)))
        .collect()
}

/// Switches `conn`'s database to WAL, which it then stays in. Two Quantikas opening a new catalog
/// at once both switch it, and SQLite tells one it's locked without waiting, so that one tries
/// again, for as long as the busy timeout.
pub fn wal(conn: &Connection) -> rusqlite::Result<()> {
    let mut tries = 0;
    loop {
        match conn.pragma_update(None, "journal_mode", "WAL") {
            Err(rusqlite::Error::SqliteFailure(err, _))
                if err.code == rusqlite::ErrorCode::DatabaseBusy && tries < 100 =>
            {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            done => return done,
        }
    }
}

#[cfg(test)]
mod tests {
    use quantika_core::{Money, OrderId, Side};

    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("quantika-catalog-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn spy() -> Instrument {
        Instrument {
            id: InstrumentId::default(),
            symbol: "SPY".into(),
            venue: "yahoo".into(),
            asset_class: AssetClass::Etf,
            currency: "USD".into(),
            tick: Price::from_f64(0.01),
            lot: Qty::from_f64(1.0),
            multiplier: 1,
            name: "SPDR S&P 500".into(),
        }
    }

    #[test]
    fn instruments_and_series_round_trip() {
        let home = temp("series");
        let catalog = Catalog::open(&home).unwrap();
        let id = catalog.put_instrument(&spy()).unwrap();
        let mut renamed = spy();
        renamed.name = "SPDR S&P 500 ETF Trust".into();
        assert_eq!(
            catalog.put_instrument(&renamed).unwrap(),
            id,
            "same symbol, same id"
        );
        assert_eq!(
            catalog.instrument("SPY", "yahoo").unwrap(),
            Some((id, renamed.clone()))
        );
        assert_eq!(catalog.instrument("SPY", "binance").unwrap(), None);

        let bars: Vec<Bar> = (1..=3)
            .map(|ts| Bar {
                ts,
                ..Bar::default()
            })
            .collect();
        assert_eq!(
            catalog
                .save_bars(id, Interval::D1, &bars, "yahoo", false)
                .unwrap(),
            3
        );
        let all = catalog.series().unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!((all[0].first, all[0].last, all[0].count), (1, 3, 3));
        assert_eq!(all[0].instrument, renamed);
        assert_eq!(catalog.series_of(id, Interval::H1).unwrap(), None);
        assert_eq!(
            catalog.open_series(id, Interval::D1).unwrap().bars(),
            &bars[..]
        );
    }

    #[test]
    fn runs_keep_their_metrics_equity_and_fills() {
        let catalog = Catalog::open(&temp("runs")).unwrap();
        let fill = Fill {
            order: OrderId(1),
            inst: InstrumentId(0),
            ts: 5,
            side: Side::Buy,
            price: Price::from_f64(10.5),
            qty: Qty::from_f64(3.0),
            fee: Money::from_f64(0.25),
        };
        let huge = Qty::from_f64(5e10); // Past 64 bits of 1e-9.
        let id = catalog
            .save_run(&NewRun {
                strategy: "buy_hold",
                spec: "buy_hold --symbols SPY",
                from: 1,
                to: 9,
                metrics: &[("total_return", 0.5), ("sharpe", 1.25)],
                equity: &[(1, 100.0), (9, 150.0)],
                fills: &[(fill, "SPY"), (Fill { qty: huge, ..fill }, "PEPE")],
            })
            .unwrap();
        let runs = catalog.runs().unwrap();
        assert_eq!(runs[0].id, id);
        assert_eq!(
            runs[0].metrics,
            [("total_return".into(), 0.5), ("sharpe".into(), 1.25)]
        );
        assert_eq!(catalog.run_equity(id).unwrap(), [(1, 100.0), (9, 150.0)]);
        let fills = catalog.run_fills(id).unwrap();
        assert_eq!(
            (fills[0].symbol.as_str(), fills[0].price, fills[0].fee),
            ("SPY", fill.price, 0.25)
        );
        assert_eq!([fills[0].qty, fills[1].qty], [fill.qty, huge]);
        catalog.delete_run(id).unwrap();
        assert!(catalog.runs().unwrap().is_empty());
        assert!(
            catalog.run_fills(id).unwrap().is_empty(),
            "fills go with their run"
        );
    }

    #[test]
    fn the_watchlist_starts_with_the_defaults() {
        let home = temp("watch");
        let catalog = Catalog::open(&home).unwrap();
        let first = catalog.watchlist().unwrap();
        let symbols = |list: &[Watch]| -> Vec<String> {
            list.iter().map(|watch| watch.symbol.clone()).collect()
        };
        let defaults = crate::yahoo::defaults().map(|market| market.1.to_owned());
        assert_eq!(symbols(&first), defaults.collect::<Vec<_>>());
        catalog.remove_watch(&first[0].symbol).unwrap();
        let watch = |symbol: &str| Watch {
            symbol: symbol.into(),
            label: symbol.into(),
            name: symbol.into(),
        };
        catalog.add_watch(&watch("SAN.MC")).unwrap();
        catalog.add_watch(&watch("EURNOK=X")).unwrap();
        drop(catalog);
        let again = Catalog::open(&home).unwrap().watchlist().unwrap();
        assert_eq!(again.len(), first.len() + 1, "not seeded twice");
        assert_eq!(
            again.last(),
            Some(&watch("SAN.MC")),
            "a stock, after the stocks"
        );
        let after = |symbol: &str| symbols(&again).iter().position(|s| s == symbol).unwrap() + 1;
        assert_eq!(
            again[after("MXN=X")],
            watch("EURNOK=X"),
            "after the currencies"
        );
    }

    #[test]
    fn a_project_s_data_is_the_nearest_up_short_of_the_home_folder() {
        let home = temp("homes");
        let project = home.join("work/fx");
        std::fs::create_dir_all(project.join("strategies/old")).unwrap();
        std::fs::create_dir_all(home.join(PROJECT_HOME)).unwrap();
        let deep = project.join("strategies/old");
        // The home folder's own is no project's.
        assert_eq!(project_home_under(&deep, Some(&home)), None);
        std::fs::create_dir_all(project.join(PROJECT_HOME)).unwrap();
        let data = Some(project.join(PROJECT_HOME));
        assert_eq!(project_home_under(&deep, Some(&home)), data);
        assert_eq!(project_home_under(&project, Some(&home)), data);
        assert_eq!(project_home_under(&home.join("work"), Some(&home)), None);
        std::fs::remove_dir_all(&home).unwrap();
    }

    #[test]
    fn a_project_starts_with_a_copy_of_the_shared_data_and_keeps_its_own() {
        let shared = temp("shared");
        let root = temp("project");
        std::fs::create_dir_all(&root).unwrap();
        let catalog = Catalog::open(&shared).unwrap();
        catalog.add_alert("SPY", Some(true), 700.0).unwrap();
        // Open, with its last changes still in the write-ahead log.
        std::fs::create_dir_all(shared.join("bars/yahoo")).unwrap();
        std::fs::write(shared.join("bars/yahoo/SPY-1d.bin"), "bars").unwrap();
        std::fs::create_dir_all(shared.join("ticks/binance/BTCUSDT")).unwrap();
        std::fs::write(shared.join("ticks/binance/BTCUSDT/2026-12-21.bin"), "ticks").unwrap();

        let home = adopt(&root, &shared).unwrap();
        assert_eq!(home, root.join(PROJECT_HOME));
        assert_eq!(
            std::fs::read_to_string(home.join(".gitignore")).unwrap(),
            "*\n"
        );
        let own = Catalog::open(&home).unwrap();
        assert!(
            own.alerts().unwrap().is_empty(),
            "the shared alerts, told once"
        );
        let bars = std::fs::read_to_string(home.join("bars/yahoo/SPY-1d.bin")).unwrap();
        assert_eq!(bars, "bars");
        let ticks = home.join("ticks/binance/BTCUSDT/2026-12-21.bin");
        assert_eq!(std::fs::read_to_string(&ticks).unwrap(), "ticks");
        // Each its own from then on, and adopting again changes nothing.
        own.add_alert("QQQ", None, 500.0).unwrap();
        assert_eq!(catalog.alerts().unwrap().len(), 1);
        assert_eq!(adopt(&root, &shared).unwrap(), home);
        assert_eq!(Catalog::open(&home).unwrap().alerts().unwrap().len(), 1);
        // Nothing left of the making.
        let names: Vec<String> = (std::fs::read_dir(&root).unwrap().flatten())
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, [PROJECT_HOME]);
        // With no shared data yet, it starts empty.
        let fresh = temp("fresh");
        std::fs::create_dir_all(&fresh).unwrap();
        let home = adopt(&fresh, &temp("none")).unwrap();
        assert!(home.join(".gitignore").is_file() && !home.join("catalog.db").exists());
        for dir in [shared, root, fresh] {
            std::fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn a_copy_of_a_project_s_data_has_its_runs_but_not_its_alerts_nor_a_run_s_socket() {
        let (from, to) = (temp("copied"), temp("copy"));
        let catalog = Catalog::open(&from).unwrap();
        catalog.add_alert("SPY", Some(true), 700.0).unwrap();
        std::fs::create_dir_all(from.join("ticks/binance")).unwrap();
        std::fs::write(from.join("ticks/binance/BTCUSDT.bin"), "ticks").unwrap();
        std::fs::write(from.join("layout.json"), "{}").unwrap();
        std::os::unix::fs::symlink("layout.json", from.join("linked")).unwrap();
        let socket = std::os::unix::net::UnixListener::bind(from.join("live.sock")).unwrap();
        assert_eq!(runs_in(&from), Some(0));
        assert_eq!(runs_in(&to), None, "nothing made where none was");
        assert!(!to.exists());

        duplicate(&from, &to).unwrap();
        let copy = Catalog::open(&to).unwrap();
        assert!(copy.alerts().unwrap().is_empty());
        assert_eq!(
            catalog.alerts().unwrap().len(),
            1,
            "the project copied keeps its own"
        );
        assert_eq!(std::fs::read_to_string(to.join("linked")).unwrap(), "{}");
        let ticks = to.join("ticks/binance/BTCUSDT.bin");
        assert_eq!(std::fs::read_to_string(ticks).unwrap(), "ticks");
        assert!(!to.join("live.sock").exists());
        drop(socket);
        for dir in [from, to] {
            std::fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn projects_adopted_at_once_end_with_one_copy() {
        let shared = temp("shared-at-once");
        Catalog::open(&shared).unwrap();
        let root = temp("at-once");
        std::fs::create_dir_all(&root).unwrap();
        let adopting = |_| {
            let (root, shared) = (root.clone(), shared.clone());
            std::thread::spawn(move || adopt(&root, &shared).map_err(|err| err.to_string()))
        };
        let homes: Vec<_> = (0..4).map(adopting).collect();
        let homes: Vec<_> = homes
            .into_iter()
            .map(|thread| thread.join().unwrap())
            .collect();
        assert!(
            homes
                .iter()
                .all(|home| home == &Ok(root.join(PROJECT_HOME))),
            "{homes:?}"
        );
        assert_eq!(std::fs::read_dir(&root).unwrap().count(), 1);
        std::fs::remove_dir_all(&root).unwrap();
        std::fs::remove_dir_all(&shared).unwrap();
    }

    #[test]
    fn new_catalogs_opened_at_once_all_open() {
        // SQLite tells one of two switching to WAL at once that it's locked, now and then.
        for round in 0..100 {
            let home = temp(&format!("at-once-{round}"));
            std::fs::create_dir_all(&home).unwrap();
            drop(Connection::open(home.join("catalog.db")).unwrap());
            let open = |home: PathBuf| std::thread::spawn(move || Catalog::open(&home).map(drop));
            let opened = [open(home.clone()), open(home.clone()), open(home.clone())];
            let opened = opened.map(|thread| thread.join().unwrap());
            assert!(opened.iter().all(std::result::Result::is_ok), "{opened:?}");
            std::fs::remove_dir_all(&home).unwrap();
        }
    }

    #[test]
    fn a_version_1_catalog_gains_alerts_and_the_defaults_and_loses_nothing() {
        let home = temp("upgrade");
        // As v0.22.0 and before made it, with a series, a run and a watchlist of its owner's.
        std::fs::create_dir_all(&home).unwrap();
        let old = Connection::open(home.join("catalog.db")).unwrap();
        old.execute_batch(SCHEMA).unwrap();
        old.execute_batch(
            "INSERT INTO instruments VALUES (7, 'SPY', 'yahoo', 'etf', 'USD', 10000000, 1000000000, 1, 'SPDR');
             INSERT INTO series VALUES (7, '1d', 1, 2, 3, 'yahoo', 4);
             INSERT INTO runs VALUES (9, 1, 'sma_cross', 'sma_cross --symbols SPY', 1, 2, '[]', x'');
             INSERT INTO watchlist VALUES ('QQQ', 'Nasdaq', 'Invesco QQQ', 0);
             PRAGMA user_version = 1;",
        )
        .unwrap();
        drop(old);
        // Two at once, as two tabs reopened together: one upgrades it and the other waits.
        let open = |home: PathBuf| std::thread::spawn(move || Catalog::open(&home).map(drop));
        let opened = [open(home.clone()), open(home.clone())].map(|thread| thread.join().unwrap());
        assert!(opened.iter().all(std::result::Result::is_ok), "{opened:?}");
        let catalog = Catalog::open(&home).unwrap();
        assert_eq!(catalog.instrument("SPY", "yahoo").unwrap().unwrap().0, 7);
        assert_eq!(catalog.series().unwrap()[0].count, 3);
        assert_eq!(catalog.runs().unwrap()[0].id, 9);
        let watched: Vec<String> = (catalog.watchlist().unwrap().into_iter())
            .map(|watch| watch.symbol)
            .collect();
        let mut defaults: Vec<_> = crate::yahoo::defaults().map(|m| m.1.to_owned()).collect();
        defaults.push("QQQ".into());
        assert_eq!(
            watched, defaults,
            "the defaults, then its own, in its group"
        );
        assert_eq!(catalog.alerts().unwrap(), []);
        let version = |catalog: &Catalog| -> i64 {
            let ask = |row: &rusqlite::Row| row.get(0);
            catalog
                .conn
                .query_row("PRAGMA user_version", [], ask)
                .unwrap()
        };
        assert_eq!(version(&catalog), DEFAULTS_VERSION);
        // A later Quantika's is left at its version.
        catalog.conn.pragma_update(None, "user_version", 5).unwrap();
        drop(catalog);
        assert_eq!(version(&Catalog::open(&home).unwrap()), 5);
        std::fs::remove_dir_all(&home).unwrap();
    }

    #[test]
    fn an_alert_fires_once_whoever_sees_its_price() {
        let home = temp("alerts");
        let (one, other) = (Catalog::open(&home).unwrap(), Catalog::open(&home).unwrap());
        let id = one.add_alert("SPY", Some(true), 700.0).unwrap();
        let later = one.add_alert("BTC-USD", None, 40_000.0).unwrap();
        let ids = |catalog: &Catalog| -> Vec<i64> {
            catalog
                .alerts()
                .unwrap()
                .iter()
                .map(|alert| alert.id)
                .collect()
        };
        assert_eq!(ids(&other), [later, id], "the latest first");
        other.aim_alert(later, false).unwrap();
        one.aim_alert(later, true).unwrap();
        assert_eq!(one.alerts().unwrap()[0].above, Some(false), "aimed once");

        assert_eq!(
            [&one, &other, &one].map(|catalog| catalog.fire_alert(id, 700.5).unwrap()),
            [true, false, false]
        );
        let alerts = Catalog::open(&home).unwrap().alerts().unwrap();
        assert_eq!(
            (alerts[1].id, alerts[1].fired.unwrap().1),
            (id, 700.5),
            "after the waiting"
        );
        // It waits again only when asked to, and an alert there isn't doesn't fire.
        other.renew_alert(id).unwrap();
        let renewed = one
            .alerts()
            .unwrap()
            .into_iter()
            .find(|alert| alert.id == id)
            .unwrap();
        assert_eq!((renewed.fired, renewed.above), (None, None));
        assert!(other.fire_alert(id, 701.0).unwrap());
        one.remove_alert(id).unwrap();
        assert!(!other.fire_alert(id, 702.0).unwrap());
        assert_eq!(ids(&other), [later]);
        std::fs::remove_dir_all(&home).unwrap();
    }
}
