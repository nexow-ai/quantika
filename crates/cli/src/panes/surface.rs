//! A surface in 3D: the volatility options imply by strike and expiry, or a country's government
//! bond yields by maturity, a week a row for two years. The arrows or a drag turn it, and space
//! spins it. [`draw`] draws any pane's surface, with its legend and which way its axes run.

use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

use crossterm::event::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind};
use quantika_core::Ts;
use quantika_core::time::{DAY, fmt_date, now};
use quantika_data::curves::{self, Tenor};
use quantika_data::library;
use quantika_data::options::Chain;
use quantika_run::listings;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use serde_json::{Value, json};

use super::pictures::{Pictures, short};
use super::{Action, Cmd, Shared, View, hint};
use crate::app::Event;
use crate::heat::Scale;
use crate::surface::{self, Angle, Mesh, Turning};
use crate::theme::{self, MUTED};
use crate::ui::{TabHits, tab_line};

/// The options whose volatility it has a tab for, before each country's curve.
const OPTIONS: [&str; 4] = ["deribit:BTC", "deribit:ETH", "SPY", "QQQ"];

/// The strikes it shows: from this share of the price to this one, so many.
const STRIKES: (f64, f64, usize) = (0.7, 1.4, 29);

/// The fewest days off an expiry it shows: the wings of sooner ones are noise, and would
/// flatten the rest.
const SOONEST: f64 = 7.0;

/// The years of yields it shows.
const YEARS: i64 = 2;

/// A surface to draw: its mesh, what its axes are called with the values at their ends as they
/// read, what its values are, how they read, and their colors.
pub struct Shape<'a> {
    pub mesh: &'a Mesh,
    pub x: [&'a str; 3],
    pub y: [&'a str; 3],
    pub z: &'a str,
    pub read: &'a dyn Fn(f64) -> String,
    pub scale: Scale,
}

/// `shape` in `area` as seen from `angle`: its picture, in `pictures`' `slot` and drawn again
/// only when `key` or the angle changes, its colors from the least to the most under it, and
/// which way its axes run.
pub fn draw(
    frame: &mut Frame,
    area: Rect,
    pictures: &mut Pictures,
    (slot, key): (usize, &str),
    shape: &Shape,
    angle: Angle,
) {
    let muted = Style::new().fg(MUTED);
    let Some((least, most)) = shape.mesh.range() else {
        return hint(frame, area, "It has no values to draw.");
    };
    let [picture, legend, axes] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(area);
    let scale = lifted(shape.scale);
    let color = |value: f64| match scale.style(value).bg {
        Some(Color::Rgb(r, g, b)) => [r, g, b],
        _ => theme::pixel(MUTED),
    };
    let key = format!("{key} {:.1} {:.1} {:.2}", angle.turn, angle.tip, angle.zoom);
    pictures.picture(frame, picture, (slot, key), |width, height| {
        surface::render(shape.mesh, angle, &color, width, height)
    });
    let read = shape.read;
    let mut spans = vec![Span::styled(
        format!("{}  {} ", shape.z, read(least)),
        muted,
    )];
    spans.extend((0..12).map(|step| {
        let value = least + (most - least) * f64::from(step) / 11.0;
        Span::styled(" ", scale.style(value))
    }));
    spans.push(Span::styled(format!(" {}", read(most)), muted));
    frame.render_widget(Paragraph::new(Line::from(spans)), legend);
    let [across, away] = surface::arrows(angle);
    let axis =
        |[name, first, last]: [&str; 3], arrow: char| format!("{name} {arrow} {first} … {last}");
    let text = format!("{}   {}", axis(shape.x, across), axis(shape.y, away));
    frame.render_widget(Paragraph::new(text).style(muted), axes);
}

/// `scale` with room under its worst end, so that its least is a color and not the background's.
fn lifted(scale: Scale) -> Scale {
    match scale {
        Scale::Between(worst, best) => Scale::Between(worst - (best - worst) / 6.0, best),
        around => around,
    }
}

/// A surface made of what a source said, and what's said about it.
pub struct Made {
    pub mesh: Mesh,
    x: [String; 3],
    y: [String; 3],
    /// What each of its columns and rows is, as they read.
    pub columns: Vec<String>,
    pub rows: Vec<String>,
    pub z: &'static str,
    pub decimals: usize,
    pub about: String,
}

pub struct Surface {
    /// What it shows: options, as `quantika-cli options` names them, or `curve:` and a country.
    symbol: String,
    /// What's typed for another, while it's typed.
    typing: Option<String>,
    made: Option<Result<Made, String>>,
    asked: Option<Receiver<Result<Made, String>>>,
    turning: Turning,
    pictures: Pictures,
    tabs: TabHits,
    /// How many it has made, for its picture to be drawn again for a new one.
    count: u64,
}

impl Surface {
    pub fn open(saved: &Value) -> Surface {
        Surface {
            symbol: saved["symbol"].as_str().unwrap_or(OPTIONS[0]).to_owned(),
            typing: None,
            made: None,
            asked: None,
            turning: Turning::default(),
            pictures: Pictures::default(),
            tabs: TabHits::default(),
            count: 0,
        }
    }

    /// Shows what a source made, as it came.
    pub fn take(&mut self, made: Result<Made, String>) {
        self.made = Some(made);
        self.asked = None;
        self.count += 1;
    }

    /// What it has a tab for: options, then each country's curve, then what was typed.
    fn sources(&self) -> Vec<String> {
        let curves = curves::COUNTRIES
            .iter()
            .map(|(code, _)| format!("curve:{code}"));
        let mut sources: Vec<String> = OPTIONS
            .map(str::to_owned)
            .into_iter()
            .chain(curves)
            .collect();
        if !sources.contains(&self.symbol) {
            sources.push(self.symbol.clone());
        }
        sources
    }

    fn show(&mut self, symbol: String) {
        if symbol != self.symbol {
            self.symbol = symbol;
            (self.made, self.asked) = (None, None);
        }
    }

    fn step(&mut self, by: isize) {
        let sources = self.sources();
        let at = sources
            .iter()
            .position(|source| *source == self.symbol)
            .unwrap_or(0);
        let next = (at as isize + by).rem_euclid(sources.len() as isize) as usize;
        self.show(sources[next].clone());
    }

    fn shown(&self) -> bool {
        matches!(self.made, Some(Ok(_)))
    }
}

/// A tab's title.
fn tab(symbol: &str) -> String {
    match symbol.strip_prefix("curve:") {
        Some(country) => match library::region(country).0 {
            flag if flag.is_empty() => format!("{country} yields"),
            flag => format!("{flag} yields"),
        },
        None => format!("{} IV", symbol.rsplit(':').next().unwrap_or(symbol)),
    }
}

/// What a symbol shows, in words.
fn named(symbol: &str) -> String {
    match symbol.strip_prefix("curve:") {
        Some(country) => {
            let (flag, name) = library::region(country);
            format!("{flag} {name} yields")
        }
        None => format!(
            "{} options' volatility",
            symbol.rsplit(':').next().unwrap_or(symbol)
        ),
    }
}

/// A symbol as typed, as it's named: a venue in small letters, the rest in capitals.
fn typed(text: &str) -> String {
    match text.trim().split_once(':') {
        Some((venue, symbol)) => format!("{}:{}", venue.to_lowercase(), symbol.to_uppercase()),
        None => text.trim().to_uppercase(),
    }
}

/// What `symbol` shows, asked for now: its options' or its country's curve.
pub fn make(symbol: &str, now: Ts) -> Result<Made, String> {
    match symbol.strip_prefix("curve:") {
        Some(country) => {
            let tenors = curves::yields(country, now - YEARS * 365 * DAY, None)?;
            curve(country, &tenors).ok_or_else(|| format!("{country}'s curve has too few yields"))
        }
        None => {
            let chain = listings::chain(symbol, None)?;
            smile(symbol, &chain, now)
                .ok_or_else(|| format!("{symbol}'s options say too little of their volatility"))
        }
    }
}

/// The volatility `chain`'s options imply, in percent, by strike and expiry: of each strike the
/// side out of the money, the more traded, and between strikes as if on a line from one to the
/// next. An expiry less than a week away, or with too few strikes, is left out.
pub(super) fn smile(symbol: &str, chain: &Chain, now: Ts) -> Option<Made> {
    let (low, high, count) = STRIKES;
    let share = |at: usize| low + (high - low) * at as f64 / (count - 1) as f64;
    let strikes: Vec<f64> = (0..count).map(|at| chain.price * share(at)).collect();
    let (mut ys, mut zs, mut expiries) = (Vec::new(), Vec::new(), Vec::new());
    for &expiry in &chain.expiries {
        let days = (expiry - now) as f64 / DAY as f64;
        let known: Vec<(f64, f64)> = (chain.expiring(expiry).chunk_by(|a, b| a.strike == b.strike))
            .filter_map(|pair| {
                let iv = |call: bool| {
                    let iv = pair.iter().find(|contract| contract.call == call)?.iv;
                    iv.filter(|iv| (0.01..5.0).contains(iv))
                };
                let out = pair[0].strike >= pair[0].underlying;
                Some((pair[0].strike, iv(out).or_else(|| iv(!out))?))
            })
            .collect();
        let row: Vec<f64> = (strikes.iter())
            .map(|&strike| between(&known, strike) * 100.0)
            .collect();
        if days < SOONEST || row.iter().filter(|iv| iv.is_finite()).count() < 4 {
            continue;
        }
        zs.extend(row);
        ys.push(days.sqrt());
        expiries.push(expiry);
    }
    if expiries.len() < 2 {
        return None;
    }
    let round = |price: f64| short(if price >= 100.0 { price.round() } else { price });
    let name = symbol.rsplit(':').next().unwrap_or(symbol);
    Some(Made {
        x: [
            "strike".into(),
            round(strikes[0]),
            round(strikes[count - 1]),
        ],
        y: [
            "expiry".into(),
            fmt_date(expiries[0]),
            fmt_date(expiries[expiries.len() - 1]),
        ],
        columns: strikes.iter().map(|&strike| round(strike)).collect(),
        rows: expiries.iter().map(|&at| fmt_date(at)).collect(),
        z: "implied volatility",
        decimals: 1,
        about: format!(
            "{name} at {} {}: {} expiries, apart by the square root of their days; of each \
             strike, the side out of the money",
            short(chain.price),
            chain.currency,
            expiries.len()
        ),
        mesh: Mesh {
            xs: strikes,
            ys,
            zs,
        },
    })
}

/// The value at `x` on the lines between `points`, in order of x: none outside them. An x a
/// rounding away from a point's is the point's.
fn between(points: &[(f64, f64)], x: f64) -> f64 {
    let near = |at: f64| (at - x).abs() <= 1e-9 * x.abs().max(1.0);
    let after = points.partition_point(|point| point.0 < x && !near(point.0));
    match (after.checked_sub(1).map(|at| points[at]), points.get(after)) {
        (_, Some(&(at, y))) if near(at) => y,
        (Some((x0, y0)), Some(&(x1, y1))) => y0 + (y1 - y0) * (x - x0) / (x1 - x0),
        _ => f64::NAN,
    }
}

/// `country`'s yields by maturity, the shortest first, a row a week: each maturity's of the last
/// day it had one by then.
pub(super) fn curve(country: &str, tenors: &[Tenor]) -> Option<Made> {
    let tenors: Vec<&Tenor> = tenors
        .iter()
        .filter(|tenor| !tenor.yields.is_empty())
        .collect();
    let first = tenors
        .iter()
        .filter_map(|tenor| tenor.yields.first())
        .map(|(day, _)| *day)
        .min()?;
    let last = tenors
        .iter()
        .filter_map(|tenor| tenor.yields.last())
        .map(|(day, _)| *day)
        .max()?;
    let mut days: Vec<Ts> = (0..)
        .map(|week| last - week * 7 * DAY)
        .take_while(|day| *day >= first)
        .collect();
    days.reverse();
    if tenors.len() < 2 || days.len() < 2 {
        return None;
    }
    let zs = (days.iter())
        .flat_map(|&day| {
            tenors
                .iter()
                .map(move |tenor| tenor.on(day).unwrap_or(f64::NAN))
        })
        .collect();
    let (flag, name) = library::region(country);
    let from = (curves::COUNTRIES.iter())
        .find(|(code, _)| *code == country)
        .map_or("", |(_, source)| source);
    Some(Made {
        x: [
            "maturity".into(),
            tenors[0].name.clone(),
            tenors[tenors.len() - 1].name.clone(),
        ],
        y: [
            "week".into(),
            fmt_date(days[0]),
            fmt_date(days[days.len() - 1]),
        ],
        columns: tenors.iter().map(|tenor| tenor.name.clone()).collect(),
        rows: days.iter().map(|&day| fmt_date(day)).collect(),
        z: "yield",
        decimals: 2,
        about: format!(
            "{flag} {name}: government bond yields by maturity, a week a row, from {from}"
        ),
        mesh: Mesh {
            xs: (0..tenors.len()).map(|at| at as f64).collect(),
            ys: days.iter().map(|&day| day as f64).collect(),
            zs,
        },
    })
}

const SHOWN: &[Action] = &[
    ("← → Turn", KeyCode::Left),
    ("↑ ↓ Tip", KeyCode::Up),
    ("space Spin", KeyCode::Char(' ')),
    ("+ Zoom", KeyCode::Char('+')),
    ("] Next", KeyCode::Char(']')),
    ("/ Symbol", KeyCode::Char('/')),
    ("r Refresh", KeyCode::Char('r')),
];

const WAITING: &[Action] = &[
    ("] Next", KeyCode::Char(']')),
    ("/ Symbol", KeyCode::Char('/')),
];

impl View for Surface {
    fn key(&self) -> &'static str {
        "surface"
    }

    fn title(&self, _: &Shared) -> String {
        format!("Surface, {}", named(&self.symbol))
    }

    fn actions(&self) -> &'static [Action] {
        match self.shown() {
            true => SHOWN,
            false => WAITING,
        }
    }

    fn hints(&self, _: &Shared) -> Option<&'static str> {
        (self.typing.is_some())
            .then_some("a symbol with options, or curve: and a country · ↵ show · Esc back")
    }

    /// `[` and `]` go through its tabs, and `/` types a symbol of another's options. The arrows
    /// turn and tip what it shows, + and - zoom, and space spins it.
    fn on_key(&mut self, key: KeyEvent, shared: &mut Shared) -> Cmd {
        if let Some(text) = &mut self.typing {
            match key.code {
                KeyCode::Enter => {
                    let symbol = typed(text);
                    self.typing = None;
                    if !symbol.is_empty() {
                        self.show(symbol);
                    }
                }
                KeyCode::Esc => self.typing = None,
                KeyCode::Backspace => drop(text.pop()),
                KeyCode::Char(c) => text.push(c),
                _ => {}
            }
            return Cmd::None;
        }
        match key.code {
            KeyCode::Char(']') => self.step(1),
            KeyCode::Char('[') => self.step(-1),
            KeyCode::Char('/') => self.typing = Some(String::new()),
            KeyCode::Char('r') => (self.made, self.asked) = (None, None),
            code if self.shown() => {
                self.turning.on_key(code, &shared.tx);
            }
            _ => {}
        }
        Cmd::None
    }

    /// A click on a tab shows it, and a drag turns what it shows.
    fn on_mouse(&mut self, mouse: MouseEvent, _: &mut Shared) -> Cmd {
        let clicked = matches!(mouse.kind, MouseEventKind::Down(MouseButton::Left));
        if clicked && let Some(at) = self.tabs.at(mouse.column, mouse.row) {
            if let Some(symbol) = self.sources().get(at) {
                self.show(symbol.clone());
            }
        } else if self.shown() {
            self.turning.on_mouse(mouse);
        }
        Cmd::None
    }

    fn tend(&mut self, shared: &mut Shared) -> bool {
        let mut changed = self.turning.tend();
        if let Some(asked) = &self.asked {
            match asked.try_recv() {
                Ok(made) => {
                    self.take(made);
                    changed = true;
                }
                Err(TryRecvError::Disconnected) => self.asked = None,
                Err(TryRecvError::Empty) => {}
            }
        }
        if self.made.is_none() && self.asked.is_none() && !shared.offline {
            let (send, asked) = mpsc::channel();
            let (symbol, tx) = (self.symbol.clone(), shared.tx.clone());
            thread::spawn(move || {
                if send.send(make(&symbol, now())).is_ok() {
                    let _ = tx.send(Event::Wake);
                }
            });
            self.asked = Some(asked);
            changed = true;
        }
        changed
    }

    fn saved(&self, _: &Shared) -> Value {
        json!({"symbol": self.symbol})
    }

    fn shows(&self, saved: &Value) -> bool {
        saved["symbol"].as_str().unwrap_or(OPTIONS[0]) == self.symbol
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, _: bool, shared: &mut Shared) {
        self.tabs = TabHits::default();
        if area.height < 4 {
            return;
        }
        let [top, body] =
            Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(area);
        let muted = Style::new().fg(MUTED);
        match &self.typing {
            Some(text) => {
                let line = Line::from(vec![
                    Span::styled("/ ", Style::new().fg(theme::accent())),
                    Span::raw(format!("{text}▏  ")),
                    Span::styled(
                        "AAPL or deribit:SOL_USDC: their options; curve:JP: Japan's yields",
                        muted,
                    ),
                ]);
                frame.render_widget(Paragraph::new(line), top);
            }
            None => {
                let sources = self.sources();
                let titles: Vec<String> = sources.iter().map(|source| tab(source)).collect();
                let active = sources.iter().position(|source| *source == self.symbol);
                let (line, hits) = tab_line(&titles, &[], active.unwrap_or(0), top);
                frame.render_widget(Paragraph::new(line), top);
                self.tabs = hits;
            }
        }
        match &self.made {
            None if shared.offline => hint(
                frame,
                body,
                "Offline: it asks for its data once Quantika is online.",
            ),
            None => hint(frame, body, &format!("Asking for {}…", named(&self.symbol))),
            Some(Err(err)) => hint(frame, body, err),
            Some(Ok(made)) => {
                let [about, body] =
                    Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(body);
                frame.render_widget(Paragraph::new(made.about.as_str()).style(muted), about);
                let read = |value: f64| format!("{value:.*}%", made.decimals);
                let [x, y] = [&made.x, &made.y]
                    .map(|[name, first, last]| [name.as_str(), first.as_str(), last.as_str()]);
                let shape = Shape {
                    mesh: &made.mesh,
                    x,
                    y,
                    z: made.z,
                    read: &read,
                    scale: Scale::of(made.mesh.zs.iter().copied(), false),
                };
                let key = self.count.to_string();
                draw(
                    frame,
                    body,
                    &mut self.pictures,
                    (0, &key),
                    &shape,
                    self.turning.angle,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use quantika_data::options::Contract;

    use super::*;

    fn contract(expiry: Ts, strike: f64, call: bool, iv: Option<f64>) -> Contract {
        Contract {
            symbol: format!("X-{strike}-{}", if call { "C" } else { "P" }),
            expiry,
            strike,
            call,
            bid: None,
            ask: None,
            last: None,
            mark: None,
            iv,
            volume: None,
            open_interest: None,
            underlying: 100.0,
            greeks: None,
        }
    }

    #[test]
    fn a_smile_is_of_the_side_out_of_the_money_between_strikes_and_nothing_past_them() {
        let now = 0;
        let mut contracts = Vec::new();
        for days in [9, 30, 3] {
            let expiry = days * DAY;
            for strike in [80.0, 90.0, 100.0, 110.0, 120.0] {
                // Puts at 50%, calls at 40%: under the price the puts are out of the money.
                contracts.push(contract(expiry, strike, false, Some(0.5)));
                contracts.push(contract(expiry, strike, true, Some(0.4)));
            }
        }
        // A call whose volatility is nonsense is passed over for its put.
        contracts.push(contract(40 * DAY, 130.0, true, Some(9.0)));
        contracts.push(contract(40 * DAY, 130.0, false, Some(0.45)));
        let chain = Chain::new(100.0, "USD", contracts);
        let made = smile("deribit:BTC", &chain, now).unwrap();
        let mesh = &made.mesh;
        // 9 and 30 days, and 40 with the one strike: too few. Not the one 3 days off.
        assert_eq!(mesh.ys, [3.0, 30f64.sqrt()]);
        let (columns, at) = (mesh.xs.len(), |strike: f64| {
            mesh.xs
                .iter()
                .position(|x| (x - strike).abs() < 1e-9)
                .unwrap()
        });
        assert_eq!(columns, STRIKES.2);
        assert_eq!(mesh.zs[at(80.0)], 50.0);
        assert_eq!(mesh.zs[at(100.0)], 40.0, "at the money, the call");
        assert!(mesh.zs[at(70.0)].is_nan(), "no strike as low");
        assert!(mesh.zs[columns - 1].is_nan(), "nor as high");
        assert_eq!(made.x, ["strike", "70", "140"]);
        assert!(
            made.about.starts_with("BTC at 100 USD: 2 expiries"),
            "{}",
            made.about
        );
        assert_eq!(between(&[(1.0, 10.0), (3.0, 30.0)], 2.5), 25.0);
        assert!(between(&[(1.0, 10.0)], 2.0).is_nan());
    }

    #[test]
    fn a_curve_is_a_row_a_week_of_each_maturity_s_last_yield() {
        let tenor = |name: &str, yields: &[(Ts, f64)]| Tenor {
            name: name.into(),
            yields: yields.to_vec(),
        };
        let tenors = [
            tenor("3M", &[(0, 4.0), (8 * DAY, 4.2), (14 * DAY, 4.1)]),
            tenor("10Y", &[(7 * DAY, 4.5)]),
            tenor("30Y", &[]),
        ];
        let made = curve("US", &tenors).unwrap();
        // Weeks back from the last day: 14, then 7, then 0.
        assert_eq!(made.mesh.xs, [0.0, 1.0]);
        assert_eq!(made.mesh.ys.len(), 3);
        let zs = &made.mesh.zs;
        assert_eq!(zs[0], 4.0);
        assert!(zs[1].is_nan(), "no 10-year yet");
        assert_eq!(zs[2..], [4.0, 4.5, 4.1, 4.5]);
        assert_eq!(made.x, ["maturity", "3M", "10Y"]);
        assert!(
            curve("US", &tenors[1..]).is_none(),
            "one maturity is no surface"
        );
        assert_eq!(typed(" deribit:sol_usdc "), "deribit:SOL_USDC");
        assert_eq!(typed("aapl"), "AAPL");
    }
}
