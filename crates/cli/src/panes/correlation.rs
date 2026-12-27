//! Correlation: how much the watchlist's symbols moved together, day by day, or the first of a
//! library group's, such as Japan's stocks.

use crossterm::event::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind};
use quantika_core::time;
use quantika_core::{Bar, Interval, Ts};
use quantika_data::Watch;
use quantika_data::library::{self, Category};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use serde_json::{Value, json};

use super::bars::Key;
use super::{Action, Cmd, Shared, View, hint};
use crate::heat::{Grid, Placed, Scale, legend};
use crate::theme::{MUTED, NOTE};
use crate::ui;

/// The last how many days in common it looks at, which `d` goes through.
const DAYS: [usize; 3] = [60, 120, 250];
/// The most of a library group it looks at: its most important.
const GROUP: usize = 20;
/// The fewest that say anything.
const LEAST: usize = 20;
/// The most downloads at once: a watchlist is some twenty symbols.
const DOWNLOADS: usize = 4;
/// From 1, always together, to -1, always apart, whatever the least and the most are.
const SCALE: Scale = Scale::Around(1.0);

/// A symbol's close on each day it has one, in order.
type Closes = Vec<(i64, f64)>;

/// How two symbols moved together: their correlation, unless they have too few days in common or
/// one of them never moved, and over how many days.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Pair {
    correlation: Option<f64>,
    days: usize,
}

/// The closes of the market `symbol`'s daily `bars`, each on the day [`time::day`] says, so a
/// move of Tokyo's is set beside the one of New York's it happened with.
fn closes(symbol: &str, bars: &[Bar]) -> Closes {
    let mut closes: Closes = Vec::with_capacity(bars.len());
    for bar in bars.iter().filter(|bar| bar.close.0 > 0) {
        let close = (time::day(symbol, bar.ts), bar.close.to_f64());
        match closes.last_mut() {
            Some(last) if last.0 == close.0 => *last = close,
            _ => closes.push(close),
        }
    }
    closes
}

/// How `a` and `b` moved over the last `days` they have in common. A move is from one such day to
/// the next: where one was closed for a holiday, both moves are over the same days.
fn together(a: &Closes, b: &Closes, days: usize) -> Pair {
    let (mut i, mut j) = (0, 0);
    let mut common = Vec::new();
    while let (Some(x), Some(y)) = (a.get(i), b.get(j)) {
        match x.0.cmp(&y.0) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                common.push((x.1, y.1));
                (i, j) = (i + 1, j + 1);
            }
        }
    }
    let moves: Vec<(f64, f64)> = (common.windows(2))
        .map(|pair| (pair[1].0 / pair[0].0 - 1.0, pair[1].1 / pair[0].1 - 1.0))
        .collect();
    let moves = &moves[moves.len().saturating_sub(days)..];
    Pair {
        correlation: pearson(moves).filter(|_| moves.len() >= LEAST),
        days: moves.len(),
    }
}

/// Pearson's correlation of `moves`, unless one side never moved.
fn pearson(moves: &[(f64, f64)]) -> Option<f64> {
    let count = moves.len() as f64;
    let sum = moves
        .iter()
        .fold((0.0, 0.0), |sum, m| (sum.0 + m.0, sum.1 + m.1));
    let mean = (sum.0 / count, sum.1 / count);
    let (mut both, mut left, mut right) = (0.0, 0.0, 0.0);
    for &(x, y) in moves {
        let (x, y) = (x - mean.0, y - mean.1);
        both += x * y;
        left += x * x;
        right += y * y;
    }
    let correlation = both / (left * right).sqrt();
    correlation
        .is_finite()
        .then(|| correlation.clamp(-1.0, 1.0))
}

fn key(watch: &Watch) -> Key {
    (watch.symbol.clone(), Interval::D1)
}

pub struct Correlation {
    /// Which of [`DAYS`].
    days: usize,
    /// A category of the library and a region of it, else the watchlist.
    group: Option<(Category, &'static str)>,
    watch: Vec<Watch>,
    /// Each symbol with each, row by row, and what they were counted from: the days, and each
    /// symbol's bars, by how many there are and the last.
    pairs: Vec<Pair>,
    from: (usize, Vec<(usize, Ts, i64)>),
    /// The pair selected, as a column and a row.
    at: (usize, usize),
    placed: Placed,
}

impl Correlation {
    pub fn open(saved: &Value) -> Correlation {
        let days = saved["days"].as_u64();
        let days = DAYS.iter().position(|&count| Some(count as u64) == days);
        let category = saved["category"].as_str().and_then(Category::from_key);
        let group = category.and_then(|category| {
            let regions = library::regions(category);
            let region = regions.into_iter().find(|r| saved["region"] == *r);
            Some((category, region?))
        });
        Correlation {
            days: days.unwrap_or(1),
            group,
            watch: Vec::new(),
            pairs: Vec::new(),
            from: Default::default(),
            // The first pair of two.
            at: (1, 0),
            placed: Placed::default(),
        }
    }

    /// Reads the watchlist or the group, and counts again what changed.
    fn load(&mut self, shared: &Shared) {
        self.watch = match self.group {
            Some((category, region)) => (library::search(Some(category), Some(region), ""))
                .take(GROUP)
                .map(|market| Watch {
                    symbol: market.symbol.into(),
                    label: market.label.into(),
                    name: market.name.into(),
                })
                .collect(),
            None => shared.catalog.watchlist().unwrap_or_default(),
        };
        let last = self.watch.len().saturating_sub(1);
        self.at = (self.at.0.min(last), self.at.1.min(last));
        let bars = |watch: &Watch| shared.bars.get(&key(watch)).map(|bars| &bars.bars[..]);
        let seen = (self.watch.iter())
            .map(|watch| {
                let bars = bars(watch).unwrap_or_default();
                let last = bars.last().map_or((0, 0), |bar| (bar.ts, bar.close.0));
                (bars.len(), last.0, last.1)
            })
            .collect();
        let from = (DAYS[self.days], seen);
        if from == self.from && self.pairs.len() == self.watch.len().pow(2) {
            return;
        }
        let closes: Vec<Closes> = (self.watch.iter())
            .map(|watch| closes(&watch.symbol, bars(watch).unwrap_or_default()))
            .collect();
        self.pairs = (closes.iter())
            .flat_map(|down| closes.iter().map(move |across| (across, down)))
            .map(|(across, down)| together(across, down, DAYS[self.days]))
            .collect();
        self.from = from;
    }

    fn pair(&self, (column, row): (usize, usize)) -> Pair {
        let at = row * self.watch.len() + column;
        self.pairs.get(at).copied().unwrap_or_default()
    }

    fn step(&mut self, columns: isize, rows: isize) {
        let last = self.watch.len().saturating_sub(1);
        self.at = (
            self.at.0.saturating_add_signed(columns).min(last),
            self.at.1.saturating_add_signed(rows).min(last),
        );
    }

    /// The chart of the row's symbol.
    fn chart(&self) -> Cmd {
        (self.watch.get(self.at.1)).map_or(Cmd::None, |watch| {
            Cmd::Chart(watch.symbol.clone(), None, true)
        })
    }
}

impl View for Correlation {
    fn key(&self) -> &'static str {
        "correlation"
    }

    fn actions(&self) -> &'static [Action] {
        use KeyCode::{Char, Enter};
        &[
            ("↵ Chart", Enter),
            ("d Days", Char('d')),
            ("r Refresh", Char('r')),
        ]
    }

    /// The arrows select a pair, Enter charts its row's symbol, `d` looks at more days or fewer
    /// and `r` gets the bars again.
    fn on_key(&mut self, key_event: KeyEvent, shared: &mut Shared) -> Cmd {
        match key_event.code {
            KeyCode::Enter => return self.chart(),
            KeyCode::Char('d') => self.days = (self.days + 1) % DAYS.len(),
            KeyCode::Char('r') => {
                for watch in &self.watch {
                    shared.bars.refresh(&key(watch));
                }
            }
            KeyCode::Left => self.step(-1, 0),
            KeyCode::Right => self.step(1, 0),
            KeyCode::Up => self.step(0, -1),
            KeyCode::Down => self.step(0, 1),
            KeyCode::Home => self.step(isize::MIN, 0),
            KeyCode::End => self.step(isize::MAX, 0),
            _ => {}
        }
        Cmd::None
    }

    /// A click selects a pair, and a click on the one selected charts its row's symbol.
    fn on_mouse(&mut self, mouse: MouseEvent, _: &mut Shared) -> Cmd {
        match mouse.kind {
            MouseEventKind::ScrollUp => self.step(0, -1),
            MouseEventKind::ScrollDown => self.step(0, 1),
            MouseEventKind::Down(MouseButton::Left) => {
                if let Some(at) = self.placed.at(mouse) {
                    if at == self.at {
                        return self.chart();
                    }
                    self.at = at;
                }
            }
            _ => {}
        }
        Cmd::None
    }

    fn tend(&mut self, shared: &mut Shared) -> bool {
        self.load(shared);
        let keys: Vec<Key> = self.watch.iter().map(key).collect();
        (shared.bars).tend_some(keys, DOWNLOADS, &shared.catalog, &shared.tx)
    }

    fn title(&self, _: &Shared) -> String {
        let Some((category, region)) = self.group else {
            return "Correlation".into();
        };
        let ((icon, of), (flag, name)) = (category.title(), library::region(region));
        format!("Correlation, {icon} {of}, {flag} {name}")
    }

    fn saved(&self, _: &Shared) -> Value {
        match self.group {
            Some((category, region)) => {
                json!({"days": DAYS[self.days], "category": category.key(), "region": region})
            }
            None => json!({"days": DAYS[self.days]}),
        }
    }

    fn shows(&self, saved: &Value) -> bool {
        let group = self
            .group
            .map(|(category, region)| (category.key(), region));
        (saved["category"].as_str()).zip(saved["region"].as_str()) == group
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, focused: bool, shared: &mut Shared) {
        self.load(shared);
        self.placed = Placed::default();
        if self.watch.len() < 2 {
            return hint(
                frame,
                area,
                "It takes two symbols: a in the Watchlist adds one.",
            );
        }
        let gray = Style::new().fg(MUTED);
        let bold = Style::new().add_modifier(Modifier::BOLD);
        let (column, row) = self.at;
        let pair = self.pair(self.at);
        let name = |at: usize| self.watch[at].label.clone();

        // The pair selected, in words.
        let says = match pair.correlation {
            _ if column == row => Span::styled("the same symbol", gray),
            Some(correlation) => Span::styled(tell(correlation), gray),
            None if pair.days < LEAST => {
                let text = format!("{} days in common, too few to say", pair.days);
                Span::styled(text, gray)
            }
            None => Span::styled("one of them never moved", gray),
        };
        let mut picked = vec![
            Line::styled(format!("{} with {}", name(row), name(column)), bold),
            Line::from(says),
        ];
        if let Some(correlation) = pair.correlation.filter(|_| column != row) {
            picked.insert(1, Line::styled(number(correlation), bold));
            picked.push(Line::styled(format!("over {} days", pair.days), gray));
        }
        let mut picked = ui::pack(picked, area.width);
        picked.truncate(usize::from(area.height / 4).max(1));

        // What's still on its way, or what couldn't come.
        // On its way, or about to be.
        let stale = |watch: &Watch| {
            let bars = shared.bars.get(&key(watch));
            bars.is_some_and(|bars| bars.at.is_none()) || shared.bars.is_pending(&key(watch))
        };
        let missing = |watch: &&Watch| shared.bars.get(&key(watch)).is_none();
        let failed: Vec<&str> = (self.watch.iter())
            .filter(missing)
            .filter(|watch| shared.bars.error(&key(watch)).is_some())
            .map(|watch| watch.label.as_str())
            .collect();
        let coming = (self.watch.iter()).filter(missing).count() - failed.len();
        let state = match (coming, failed.len()) {
            (0, 0) => (self.watch.iter().any(stale)).then(|| Span::styled("updating", gray)),
            (0, _) => {
                let text = format!("no bars of {}", failed.join(", "));
                Some(Span::styled(text, Style::new().fg(NOTE)))
            }
            (coming, _) => {
                let all = self.watch.len();
                Some(Span::styled(format!("{} of {all} in", all - coming), gray))
            }
        };
        let offline = (shared.offline)
            .then(|| shared.bars.offline(self.watch.iter().map(key)))
            .flatten();
        let state = offline.map(|said| Span::styled(said, gray)).or(state);
        let labels: Vec<String> = (0..self.watch.len()).map(name).collect();
        let widest = labels.iter().map(|label| label.chars().count()).max();
        let cell = |(column, row): (usize, usize)| {
            let pair = self.pair((column, row));
            match pair.correlation {
                // It says nothing, so it isn't the brightest.
                _ if column == row => ("1".to_owned(), Style::new().fg(MUTED)),
                Some(correlation) => (number(correlation), SCALE.style(correlation)),
                None => ("·".to_owned(), Style::new().fg(MUTED)),
            }
        };
        let grid = Grid {
            across: &labels,
            down: &labels,
            at: self.at,
            focused,
            names: widest.unwrap_or(0) as u16 + 1,
            // As -0.12, with its marks when it's selected.
            least: 7,
            cell: &cell,
        };
        // The colors, and what there's to say, on as many rows as it takes.
        let mut scale = vec![Span::styled("apart -1 ", gray)];
        scale.extend(legend(SCALE));
        scale.push(Span::styled(" 1 together", gray));
        let mut notes = vec![
            Line::styled(format!("last {} days", DAYS[self.days]), gray),
            Line::from(scale),
        ];
        notes.extend(state.map(Line::from));
        // How many there's room for across, whatever the rows.
        let across = grid.place(area).map_or(0, |placed| placed.shown.0);
        if across < labels.len() {
            let text = format!("{across} of {} across", labels.len());
            notes.push(Line::styled(text, gray));
        }
        let mut notes = ui::pack(notes, area.width);
        notes.truncate(usize::from(area.height / 4).max(1));
        let [head, says, body] = Layout::vertical([
            Constraint::Length(picked.len() as u16),
            Constraint::Length(notes.len() as u16),
            Constraint::Min(0),
        ])
        .areas(area);
        frame.render_widget(Paragraph::new(picked), head);
        frame.render_widget(Paragraph::new(notes), says);
        if let Some(placed) = grid.place(body) {
            grid.draw(frame, placed);
            self.placed = placed;
        }
    }
}

/// `0.42`, and never `-0.00`.
fn number(correlation: f64) -> String {
    let rounded = (correlation * 100.0).round() / 100.0 + 0.0;
    format!("{rounded:.2}")
}

/// What a correlation means, in words.
fn tell(correlation: f64) -> &'static str {
    match correlation {
        c if c >= 0.7 => "moved closely together",
        c if c >= 0.3 => "leaned the same way",
        c if c > -0.3 => "went their own ways",
        c if c > -0.7 => "leaned opposite ways",
        _ => "moved opposite each other",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quantika_core::time::{DAY, HOUR};
    use quantika_core::{Price, Qty};

    /// Closes on the days from `from`, one after another but for those `closed`.
    fn series(from: i64, closed: &[i64], prices: &[f64]) -> Closes {
        let days = (from..).filter(|day| !closed.contains(day));
        days.zip(prices.iter().copied()).collect()
    }

    /// Prices that go up and down by `moves`, each a share of the last.
    fn walk(moves: impl IntoIterator<Item = f64>) -> Vec<f64> {
        let mut price = 100.0;
        let steps = moves.into_iter().map(|share| {
            price *= 1.0 + share;
            price
        });
        [100.0].into_iter().chain(steps).collect()
    }

    fn moves(count: usize) -> impl Iterator<Item = f64> + Clone {
        (0..count).map(|n| ((n * 7919) % 13) as f64 / 400.0 - 0.015)
    }

    #[test]
    fn a_symbol_is_1_with_itself_and_minus_1_with_its_mirror() {
        let up = series(0, &[], &walk(moves(80)));
        let down = series(0, &[], &walk(moves(80).map(|share| -share)));
        let with = |other: &Closes| together(&up, other, 60);
        assert_eq!(with(&up).days, 60);
        assert!((with(&up).correlation.unwrap() - 1.0).abs() < 1e-12);
        assert!((with(&down).correlation.unwrap() + 1.0).abs() < 1e-12);
        assert_eq!(together(&up, &down, 60), together(&down, &up, 60));
        let flat = series(0, &[], &[100.0; 81]);
        assert_eq!(
            with(&flat),
            Pair {
                correlation: None,
                days: 60
            },
            "it never moved"
        );
    }

    #[test]
    fn it_is_pearson_s() {
        // By hand: means 2 and 3; both 1·2 + 0·(-1) + (-1)·(-1) = 3 over the root of 2 times 6.
        let moves = [(3.0, 5.0), (2.0, 2.0), (1.0, 2.0)];
        assert!((pearson(&moves).unwrap() - 3.0 / 12.0_f64.sqrt()).abs() < 1e-12);
        assert_eq!(pearson(&[]), None);
        assert_eq!(pearson(&[(1.0, 1.0)]), None);
    }

    #[test]
    fn where_one_was_closed_both_moves_are_over_the_same_days() {
        // The same prices each day, but the second was closed on days 5, 6 and 30. Its move over
        // those days is all of theirs at once, as is what the first is taken to have made.
        let prices = walk(moves(60));
        let open = series(0, &[], &prices);
        let closed: Closes = (open.iter().copied())
            .filter(|(day, _)| ![5, 6, 30].contains(day))
            .collect();
        let pair = together(&open, &closed, 250);
        assert_eq!(pair.days, 57, "58 days in common");
        assert!((pair.correlation.unwrap() - 1.0).abs() < 1e-12);
        // By place rather than by day, they'd be a day apart from the first holiday on.
        let shifted: Closes = (closed.iter().zip(&open))
            .map(|(close, (day, _))| (*day, close.1))
            .collect();
        assert!(together(&open, &shifted, 250).correlation.unwrap() < 0.9);
    }

    #[test]
    fn too_few_days_in_common_say_nothing() {
        let first = series(0, &[], &walk(moves(40)));
        for (from, days, says) in [(20, 20, true), (21, 19, false), (41, 0, false)] {
            let pair = together(&first, &series(from, &[], &walk(moves(40))), 60);
            assert_eq!(
                (pair.days, pair.correlation.is_some()),
                (days, says),
                "{from}"
            );
        }
    }

    #[test]
    fn a_bar_counts_as_the_american_day_it_overlaps_the_most() {
        let bar = |hour: i64, close: f64| Bar {
            ts: 10 * DAY + hour * HOUR,
            open: Price::from_f64(1.0),
            high: Price::from_f64(1.0),
            low: Price::from_f64(1.0),
            close: Price::from_f64(close),
            volume: Qty::from_f64(1.0),
        };
        // New York's stocks, Frankfurt's and bitcoin are of their own day; summer's currencies,
        // from 23:00, of the next; Tokyo's and Auckland's, over before New York opens, of the one
        // before.
        let opens = [
            ("SPY", 14, 10),
            ("^GDAXI", 7, 10),
            ("BTC-USD", 0, 10),
            ("EURUSD=X", -1, 10),
            ("^N225", 0, 9),
            ("^NZ50", -3, 9),
        ];
        for (symbol, hour, expected) in opens {
            let closes = closes(symbol, &[bar(hour, 1.0)]);
            assert_eq!(closes, [(expected, 1.0)], "{symbol} at {hour}:00");
        }
        // Two of a day are its last, and a price of nothing isn't one.
        let bars = [bar(1, 1.0), bar(9, 2.0), bar(30, 0.0)];
        assert_eq!(closes("BTC-USD", &bars), [(10, 2.0)]);
    }

    #[test]
    fn numbers_read_right() {
        assert_eq!(
            [0.424, -0.001, 1.0, -0.876].map(number),
            ["0.42", "0.00", "1.00", "-0.88"]
        );
        assert_eq!(tell(0.9), "moved closely together");
        assert_eq!(tell(-0.1), "went their own ways");
        assert_eq!(tell(-0.7), "moved opposite each other");
    }
}
