//! Bars on disk: one append-only file per instrument and interval, read zero-copy through a
//! memory map.
//!
//! A file is a 64-byte header, then 56-byte [`Bar`]s sorted by time with no duplicates. The
//! header is checked on every open: files are input like any other. Version 1 files, whose
//! volumes had 64 bits, are read too, and rewritten once bars are added to them.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use bytemuck::{Pod, Zeroable};
use memmap2::Mmap;
use quantika_core::{Bar, Interval, Price, Qty, Ts};

const MAGIC: &[u8; 8] = b"QKBARS01";
const VERSION: u32 = 2;
const HEADER: u64 = 64;
const RECORD: u64 = size_of::<Bar>() as u64;

/// A bar as version 1 files hold it.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct OldBar {
    ts: Ts,
    prices: [Price; 4],
    volume: i64,
}

impl From<OldBar> for Bar {
    fn from(old: OldBar) -> Bar {
        let [open, high, low, close] = old.prices;
        Bar {
            ts: old.ts,
            open,
            high,
            low,
            close,
            volume: Qty(old.volume.into()),
        }
    }
}

/// Where an instrument's bars of one interval are kept under `home`.
pub fn path(home: &Path, interval: Interval, id: i64) -> PathBuf {
    home.join("bars")
        .join(interval.name())
        .join(format!("{id}.bin"))
}

fn header(interval: Interval) -> [u8; HEADER as usize] {
    header_of(VERSION, RECORD as u32, interval)
}

fn header_of(version: u32, record: u32, interval: Interval) -> [u8; HEADER as usize] {
    let mut header = [0; HEADER as usize];
    header[..8].copy_from_slice(MAGIC);
    header[8..12].copy_from_slice(&version.to_le_bytes());
    header[12..16].copy_from_slice(&record.to_le_bytes());
    header[16..24].copy_from_slice(&interval.nanos().to_le_bytes());
    header
}

fn invalid(message: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

/// Whether the file at `path`, which starts with `bytes`, holds [`OldBar`]s.
fn check_header(bytes: &[u8], interval: Interval, path: &Path) -> io::Result<bool> {
    let old = header_of(1, size_of::<OldBar>() as u32, interval);
    match bytes.get(..HEADER as usize) {
        Some(head) if head == header(interval) => Ok(false),
        Some(head) if head == old => Ok(true),
        _ => Err(invalid(format!(
            "{} isn't a quantika {} bar file",
            path.display(),
            interval.name()
        ))),
    }
}

/// The whole records after a file's header. The map is page-aligned and the header is 64 bytes,
/// so they are 8-byte aligned.
pub(crate) fn records<T: Pod>(map: &Mmap) -> &[T] {
    let records = &map[HEADER as usize..];
    let whole = records.len() - records.len() % size_of::<T>();
    bytemuck::cast_slice(&records[..whole])
}

/// A file's bars, mapped into memory, or read from it where it's an old one.
pub struct Series(Records);

enum Records {
    Map(Mmap),
    Read(Vec<Bar>),
}

impl Series {
    /// The bars at `path`, which must hold bars of `interval`. A missing file has none. A torn
    /// last record, from a crash mid-append, is left out.
    pub fn open(path: &Path, interval: Interval) -> io::Result<Series> {
        let file = match File::open(path) {
            Ok(file) => file,
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                return Ok(Series(Records::Read(Vec::new())));
            }
            Err(err) => return Err(err),
        };
        // SAFETY: the map is read-only. [`replace`] swaps in a new file, which leaves this map
        // on the old one. [`append`] only adds bars, or rewrites the last when a refetch
        // replaces it: a reader mapped meanwhile sees the old last bar or the new one.
        // ponytail: or that one bar half-written, if an intraday fetch and a backtest overlap.
        let map = unsafe { Mmap::map(&file)? };
        Ok(Series(match check_header(&map, interval, path)? {
            true => Records::Read(
                (records::<OldBar>(&map).iter())
                    .map(|&bar| bar.into())
                    .collect(),
            ),
            false => Records::Map(map),
        }))
    }

    pub fn bars(&self) -> &[Bar] {
        match &self.0 {
            Records::Map(map) => records(map),
            Records::Read(bars) => bars,
        }
    }
}

/// When the first of `bars` opened whose volume was past what a version 1 file could hold, and so
/// was cut to that: only fetching it again tells what it was.
pub fn cut(bars: &[Bar]) -> Option<Ts> {
    let most = Qty(i64::MAX.into());
    let cut = bars.iter().find(|bar| bar.volume == most);
    cut.map(|bar| bar.ts)
}

fn check_sorted(bars: &[Bar]) -> io::Result<()> {
    if bars.windows(2).any(|pair| pair[0].ts >= pair[1].ts) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "bars must be sorted by time, with no duplicates",
        ));
    }
    Ok(())
}

/// Makes the file at `path` hold `bars`, sorted by time, and nothing else. A new file is
/// renamed over the old one, so readers never see it half-written.
pub fn replace(path: &Path, interval: Interval, bars: &[Bar]) -> io::Result<u64> {
    check_sorted(bars)?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let temp = path.with_extension("tmp");
    let mut file = File::create(&temp)?;
    file.write_all(&header(interval))?;
    file.write_all(bytemuck::cast_slice(bars))?;
    file.sync_data()?;
    fs::rename(&temp, path)?;
    Ok(bars.len() as u64)
}

/// Appends `bars`, sorted by time, to the file at `path`, making it if need be. Bars older than
/// the file's last are skipped; one at the same time replaces it, as a refetch of a bar that was
/// still forming would. Returns the bars the file holds now.
pub fn append(path: &Path, interval: Interval, bars: &[Bar]) -> io::Result<u64> {
    check_sorted(bars)?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?;
    let len = file.metadata()?.len();
    if len == 0 {
        file.write_all(&header(interval))?;
    } else {
        let mut head = [0; HEADER as usize];
        file.read_exact(&mut head)
            .map_err(|_| invalid(format!("{} is too short", path.display())))?;
        if check_header(&head, interval, path)? {
            replace(path, interval, Series::open(path, interval)?.bars())?;
            return append(path, interval, bars);
        }
    }
    let mut count = len.saturating_sub(HEADER) / RECORD;
    if len > HEADER && len != HEADER + count * RECORD {
        file.set_len(HEADER + count * RECORD)?; // A torn last record.
    }
    let last: Option<Ts> = match count {
        0 => None,
        _ => {
            let mut record = [0; RECORD as usize];
            file.seek(SeekFrom::Start(HEADER + (count - 1) * RECORD))?;
            file.read_exact(&mut record)?;
            Some(bytemuck::pod_read_unaligned::<Bar>(&record).ts)
        }
    };
    let start = match last {
        Some(last) => bars.partition_point(|bar| bar.ts < last),
        None => 0,
    };
    let new = &bars[start..];
    if new.is_empty() {
        return Ok(count);
    }
    if Some(new[0].ts) == last {
        count -= 1; // Rewritten in place.
    }
    file.seek(SeekFrom::Start(HEADER + count * RECORD))?;
    file.write_all(bytemuck::cast_slice(new))?;
    file.sync_data()?;
    Ok(count + new.len() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bar(ts: Ts, close: f64) -> Bar {
        let price = Price::from_f64(close);
        Bar {
            ts,
            open: price,
            high: price,
            low: price,
            close: price,
            ..Bar::default()
        }
    }

    fn temp(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("quantika-store-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir.join("bars.bin")
    }

    fn closes(path: &Path) -> Vec<(Ts, f64)> {
        let series = Series::open(path, Interval::D1).unwrap();
        (series.bars().iter())
            .map(|bar| (bar.ts, bar.close.to_f64()))
            .collect()
    }

    #[test]
    fn appends_skip_old_bars_and_replace_the_last() {
        let path = temp("append");
        assert!(closes(&path).is_empty(), "no file, no bars");
        assert_eq!(
            append(&path, Interval::D1, &[bar(1, 1.0), bar(2, 2.0)]).unwrap(),
            2
        );
        let refetch = [bar(1, 9.0), bar(2, 2.5), bar(3, 3.0)];
        assert_eq!(append(&path, Interval::D1, &refetch).unwrap(), 3);
        assert_eq!(closes(&path), [(1, 1.0), (2, 2.5), (3, 3.0)]);
        assert_eq!(append(&path, Interval::D1, &[]).unwrap(), 3);
        assert!(append(&path, Interval::D1, &[bar(5, 1.0), bar(4, 1.0)]).is_err());
        assert!(append(&path, Interval::D1, &[bar(5, 1.0), bar(5, 1.0)]).is_err());
    }

    #[test]
    fn a_torn_record_is_left_out_and_then_overwritten() {
        let path = temp("torn");
        append(&path, Interval::D1, &[bar(1, 1.0), bar(2, 2.0)]).unwrap();
        let file = OpenOptions::new().append(true).open(&path).unwrap();
        (&file).write_all(&[7; 20]).unwrap();
        assert_eq!(closes(&path), [(1, 1.0), (2, 2.0)]);
        assert_eq!(append(&path, Interval::D1, &[bar(3, 3.0)]).unwrap(), 3);
        assert_eq!(closes(&path), [(1, 1.0), (2, 2.0), (3, 3.0)]);
    }

    #[test]
    fn replacing_leaves_open_maps_on_the_old_bars() {
        let path = temp("replace");
        append(&path, Interval::D1, &[bar(1, 1.0), bar(2, 2.0)]).unwrap();
        let old = Series::open(&path, Interval::D1).unwrap();
        assert_eq!(
            replace(
                &path,
                Interval::D1,
                &[bar(1, 0.5), bar(2, 1.5), bar(3, 2.5)]
            )
            .unwrap(),
            3
        );
        assert_eq!(closes(&path), [(1, 0.5), (2, 1.5), (3, 2.5)]);
        assert_eq!(old.bars().len(), 2);
        assert_eq!(old.bars()[1].close.to_f64(), 2.0);
        assert!(replace(&path, Interval::D1, &[bar(2, 1.0), bar(1, 1.0)]).is_err());
    }

    #[test]
    fn a_version_1_file_reads_and_is_rewritten_once_bars_are_added() {
        let path = temp("old");
        let old = |ts, close, volume| OldBar {
            ts,
            prices: [Price::from_f64(close); 4],
            volume,
        };
        let bars = [old(1, 1.0, 5_000_000_000), old(2, 2.0, i64::MAX)];
        let mut file = header_of(1, 48, Interval::D1).to_vec();
        file.extend_from_slice(bytemuck::cast_slice(&bars));
        file.extend_from_slice(&[7; 20]); // Torn.
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, &file).unwrap();

        let series = Series::open(&path, Interval::D1).unwrap();
        assert_eq!(series.bars()[0].volume, Qty::from_f64(5.0));
        assert_eq!(cut(series.bars()), Some(2));
        assert_eq!(closes(&path), [(1, 1.0), (2, 2.0)]);
        assert_eq!(
            fs::read(&path).unwrap(),
            file,
            "reading leaves it as it was"
        );
        assert!(Series::open(&path, Interval::H1).is_err());

        let day = Bar {
            volume: Qty::from_f64(3e13),
            ..bar(2, 2.5)
        };
        assert_eq!(append(&path, Interval::D1, &[day, bar(3, 3.0)]).unwrap(), 3);
        let series = Series::open(&path, Interval::D1).unwrap();
        assert_eq!(series.bars()[0].volume, Qty::from_f64(5.0));
        assert_eq!(series.bars()[1].volume.to_f64(), 3e13);
        assert_eq!(cut(series.bars()), None);
        assert_eq!(closes(&path), [(1, 1.0), (2, 2.5), (3, 3.0)]);
        assert_eq!(fs::metadata(&path).unwrap().len(), HEADER + 3 * RECORD);
    }

    #[test]
    fn foreign_files_are_refused() {
        let path = temp("foreign");
        append(&path, Interval::D1, &[bar(1, 1.0)]).unwrap();
        assert!(
            Series::open(&path, Interval::H1).is_err(),
            "another interval"
        );
        assert!(append(&path, Interval::H1, &[bar(2, 1.0)]).is_err());
        fs::write(&path, b"not bars at all").unwrap();
        assert!(Series::open(&path, Interval::D1).is_err());
        assert!(append(&path, Interval::D1, &[bar(2, 1.0)]).is_err());
    }
}
