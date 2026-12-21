//! Monte Carlo: a backtest's trades drawn at random again and again, as a fan of how the paths
//! spread beside the trades as they came.

use crossterm::event::{KeyCode, KeyEvent};
use quantika_engine::stats;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Cell, Paragraph};
use serde_json::{Value, json};

use super::job::Wait;
use super::pictures::{Lines, Pictures};
use super::{Action, Cmd, Shared, View, hint, muted, right};
use crate::chart::{Fill, Series};
use crate::commands;
use crate::theme::{self, FALL, MUTED, NOTE, RISE};
use crate::ui;

/// The trades as they came: apart from the fan, whatever the accent.
const TRADED: Color = Color::White;
/// Fewer trades than this say little, however often they're drawn.
const FEW: u64 = 30;

/// How a metric spread: with the trades as they came, and at each share of the paths.
struct Spread {
    traded: f64,
    shares: Vec<f64>,
}

/// What `quantika-cli mc --json` says.
struct Drawn {
    trades: u64,
    paths: u64,
    seconds: f64,
    /// The shares of the paths that are under each line: 0.05, 0.25, 0.5, 0.75 and 0.95.
    shares: Vec<f64>,
    /// How many trades in each point of the fan is, its lines there, and the trades' as they
    /// came.
    moments: Vec<f64>,
    fan: Vec<Vec<f64>>,
    traded: Vec<f64>,
    total_return: Spread,
    max_drawdown: Spread,
    /// The share of the paths that lost.
    lost: f64,
    notes: Vec<String>,
}

impl Drawn {
    fn read(said: &str) -> Result<Drawn, String> {
        let said: Value = serde_json::from_str(said).map_err(|err| err.to_string())?;
        Drawn::parse(&said).ok_or_else(|| "unreadable Monte Carlo".into())
    }

    fn parse(said: &Value) -> Option<Drawn> {
        let numbers = |list: &Value| -> Option<Vec<f64>> {
            list.as_array()?.iter().map(Value::as_f64).collect()
        };
        let shares = numbers(&said["shares"])?;
        let spread = |name: &str| {
            let spread = Spread {
                traded: said[name]["traded"].as_f64()?,
                shares: numbers(&said[name]["shares"])?,
            };
            (spread.shares.len() == shares.len()).then_some(spread)
        };
        let moments = numbers(&said["moments"])?;
        let fan = (said["fan"].as_array()?.iter())
            .map(|lines| numbers(lines).filter(|lines| lines.len() == shares.len()))
            .collect::<Option<Vec<_>>>()?;
        let traded = numbers(&said["traded"])?;
        let whole = shares.len() == 5
            && moments.len() > 1
            && fan.len() == moments.len()
            && traded.len() == moments.len();
        whole.then_some(())?;
        Some(Drawn {
            trades: said["trades"].as_u64()?,
            paths: said["paths"].as_u64()?,
            seconds: said["seconds"].as_f64()?,
            total_return: spread("total_return")?,
            max_drawdown: spread("max_drawdown")?,
            lost: said["lost"].as_f64()?,
            notes: (said["notes"].as_array().into_iter().flatten())
                .filter_map(|note| note.as_str().map(str::to_owned))
                .collect(),
            shares,
            moments,
            fan,
            traded,
        })
    }

    /// The fan: from the 5th to the 95th percentile, from the 25th to the 75th, the middle, no
    /// gain and no loss, and the trades as they came. In percent.
    fn series(&self) -> Vec<Series> {
        let line = |share: usize| -> Vec<(f64, f64)> {
            (self.moments.iter().zip(&self.fan))
                .map(|(&at, lines)| (at, lines[share] * 100.0))
                .collect()
        };
        // Along the top and back along the bottom.
        let band = |low: usize, high: usize| Series {
            points: line(high)
                .into_iter()
                .chain(line(low).into_iter().rev())
                .collect(),
            color: theme::accent(),
            fill: Fill::Shape,
        };
        let plain = |points, color| Series {
            points,
            color,
            fill: Fill::None,
        };
        let ends = (self.moments[0], self.moments[self.moments.len() - 1]);
        let traded =
            (self.moments.iter().zip(&self.traded)).map(|(&at, total)| (at, total * 100.0));
        vec![
            band(0, 4),
            band(1, 3),
            plain(vec![(ends.0, 0.0), (ends.1, 0.0)], MUTED),
            plain(line(2), theme::accent()),
            plain(traded.collect(), TRADED),
        ]
    }
}

#[derive(Default)]
pub struct MonteCarlo {
    /// The backtest whose trades it draws, as `quantika-cli mc` takes it. Empty before it's
    /// asked.
    spec: String,
    wait: Wait<Drawn>,
    drawn: Option<Drawn>,
    /// How many times it has run, for the picture to be drawn again.
    times: usize,
    pictures: Pictures,
}

impl MonteCarlo {
    /// What `saved` says to draw, which runs only when asked to.
    pub fn open(saved: &Value) -> MonteCarlo {
        MonteCarlo {
            spec: saved["spec"].as_str().unwrap_or_default().to_owned(),
            ..MonteCarlo::default()
        }
    }

    pub fn start(&mut self, shared: &Shared) {
        let words: Vec<&str> = (["mc"].into_iter())
            .chain(self.spec.split_whitespace())
            .chain(["--json"])
            .collect();
        self.drawn = None;
        self.wait.start(shared, &words, Drawn::read);
    }

    /// Other draws of the same trades: the next seed's.
    fn draw_others(&mut self, shared: &Shared) {
        let words: Vec<&str> = self.spec.split_whitespace().collect();
        let at = words.iter().position(|word| *word == "--seed");
        let seed: u64 = at
            .and_then(|at| words.get(at + 1)?.parse().ok())
            .unwrap_or(1);
        let rest = (words.iter().enumerate())
            .filter(|(index, _)| at.is_none_or(|at| *index != at && *index != at + 1))
            .map(|(_, word)| *word);
        let rest: Vec<&str> = rest.collect();
        self.spec = format!("{} --seed {}", rest.join(" "), seed.wrapping_add(1));
        self.start(shared);
    }
}

impl View for MonteCarlo {
    fn key(&self) -> &'static str {
        "monte-carlo"
    }

    fn title(&self, _: &Shared) -> String {
        match self.spec.split_whitespace().next() {
            Some(strategy) => format!("{strategy} Monte Carlo"),
            None => "Monte Carlo".into(),
        }
    }

    fn actions(&self) -> &'static [Action] {
        use KeyCode::{Char, Enter};
        match (self.wait.is_running(), &self.drawn) {
            (true, _) => &[("s Stop", Char('s'))],
            (false, Some(_)) => &[("↵ Draw others", Enter), ("e Edit", Char('e'))],
            (false, None) if self.spec.is_empty() => &[("↵ New", Enter)],
            (false, None) => &[("↵ Run", Enter), ("e Edit", Char('e'))],
        }
    }

    fn opened(&self) -> Cmd {
        match self.spec.is_empty() {
            true => Cmd::AskMonteCarlo(None),
            false => Cmd::None,
        }
    }

    fn on_key(&mut self, key: KeyEvent, shared: &mut Shared) -> Cmd {
        match (key.code, self.wait.is_running()) {
            (KeyCode::Char('s'), true) => self.wait.stop(),
            (_, true) => {}
            (KeyCode::Enter | KeyCode::Char('e'), _) if self.spec.is_empty() => {
                return Cmd::AskMonteCarlo(None);
            }
            (KeyCode::Char('e'), _) => return Cmd::AskMonteCarlo(Some(self.spec.clone())),
            (KeyCode::Enter, _) if self.drawn.is_some() => self.draw_others(shared),
            (KeyCode::Enter, _) => self.start(shared),
            _ => {}
        }
        Cmd::None
    }

    fn tend(&mut self, _: &mut Shared) -> bool {
        let running = self.wait.is_running();
        if let Some(drawn) = self.wait.poll() {
            self.drawn = Some(drawn);
            self.times += 1;
        }
        running // It shows for how long, else what came of it.
    }

    fn saved(&self, _: &Shared) -> Value {
        json!({"spec": self.spec})
    }

    fn shows(&self, saved: &Value) -> bool {
        saved["spec"] == self.spec.as_str()
    }

    /// The chance of a loss, how return and drawdown spread, and the fan.
    fn draw(&mut self, frame: &mut Frame, area: Rect, _: bool, shared: &mut Shared) {
        if self.spec.is_empty() {
            let text = "Enter asks for a backtest, and draws its trades at random thousands of \
                        times to show how much of its result was luck.";
            return hint(frame, area, text);
        }
        let Some(drawn) = &self.drawn else {
            let words: Vec<String> = self.spec.split_whitespace().map(str::to_owned).collect();
            let what = match commands::mc_spec(&words) {
                Ok((_, paths)) => format!("a backtest and draws its trades {paths} times"),
                Err(_) => "it".to_owned(),
            };
            return self
                .wait
                .draw(frame, area, (&self.spec, &what), &shared.root);
        };
        let gray = Style::new().fg(MUTED);
        let bold = Style::new().add_modifier(Modifier::BOLD);
        let percent = |value: f64| stats::format("total_return", value);
        // Red when a loss is likelier than not, as a lost run is.
        let color = if drawn.lost > 0.5 { FALL } else { RISE };
        let mut top = ui::pack(
            [
                Line::from(vec![
                    Span::styled("Chance of a loss ", gray),
                    Span::styled(percent(drawn.lost), bold.fg(color)),
                ]),
                Line::from(vec![
                    Span::styled("As traded ", gray),
                    Span::styled(percent(drawn.total_return.traded), bold),
                ]),
                Line::from(vec![
                    Span::styled("Middle path ", gray),
                    Span::styled(percent(drawn.total_return.shares[2]), bold),
                ]),
            ],
            area.width,
        );
        let mut about = format!(
            "{} trades drawn {} times in {:.2} s",
            drawn.trades, drawn.paths, drawn.seconds
        );
        // Else a run's own drawdown, which counts what happens within a trade, seems off.
        about += " · drawdowns from trade to trade";
        for note in &drawn.notes {
            about += &format!(" · {note}");
        }
        top.push(Line::styled(about, gray));
        if drawn.trades < FEW {
            let text = "So few trades say little about the next ones, however often they're drawn.";
            top.push(Line::styled(text, Style::new().fg(NOTE)));
        }

        // The table only if the fan keeps enough rows to read.
        let head = top.len() as u16;
        let rows = if area.height >= head + 4 + 8 { 4 } else { 0 };
        let [says, table, fan] = Layout::vertical([
            Constraint::Length(head),
            Constraint::Length(rows),
            Constraint::Min(0),
        ])
        .areas(area);
        frame.render_widget(Paragraph::new(top), says);
        if rows > 0 {
            // The worst, the middle and the best before the two between.
            let mut columns = vec![
                (muted(""), Constraint::Length(12), 0),
                (right("as traded"), Constraint::Length(9), 1),
            ];
            for (share, rank) in drawn.shares.iter().zip([2, 4, 1, 4, 3]) {
                let name = right(format!("{:.0}%", share * 100.0));
                columns.push((name, Constraint::Length(9), rank));
            }
            let row = |name: &'static str, metric: &str, spread: &Spread| -> Vec<Cell> {
                let numbers = [spread.traded]
                    .into_iter()
                    .chain(spread.shares.iter().copied());
                let numbers = numbers.map(|value| right(stats::format(metric, value)));
                [muted(name)].into_iter().chain(numbers).collect()
            };
            let rows = vec![
                row("return", "total_return", &drawn.total_return),
                row("max drawdown", "max_drawdown", &drawn.max_drawdown),
            ];
            frame.render_widget(ui::table(table.width, columns, rows), table);
        }
        let accent = Style::new().fg(theme::accent());
        let title = Line::from(vec![
            Span::styled("━", Style::new().fg(TRADED)),
            Span::raw(" as traded  "),
            Span::styled("━", accent),
            Span::raw(" middle path  "),
            Span::styled("▓", accent),
            Span::raw(" half of them  "),
            Span::styled("░", accent),
            Span::raw(" nine in ten"),
        ]);
        let lines = Lines {
            title: Some(title),
            series: drawn.series(),
            marks: Vec::new(),
            label: &|value| format!("{value:+.0}%"),
            along: Some(&|trades| format!("{trades:.0} trades")),
            slot: 0,
            // The accent too, as the fan wears it.
            key: format!("{} {} {:?}", self.spec, self.times, theme::accent()),
        };
        self.pictures.lines(frame, fan, lines);
    }
}
