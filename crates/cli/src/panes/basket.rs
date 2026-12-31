//! Basket: a basket's index, and what each of its members did: its weight, how far it drifted
//! from it, how much it moved, how much of the basket's move it made, and how closely it went
//! with it.

use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, MouseEvent};
use quantika_core::time::{DAY, fmt_date};
use quantika_run::basket::{self, Basket, Day, Member};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Cell, Paragraph};
use serde_json::{Value, json};

use super::{Action, Chart, Cmd, Event, List, Shared, View, hint, muted, right};
use crate::theme::MUTED;
use crate::ui;

/// The last how many days it tells of, which `d` goes through: none for all. Days of the
/// calendar: a basket has bars on more days than any market opens.
const WINDOWS: [(&str, &str, i64); 4] = [
    ("1m", "the last month", 30),
    ("3m", "the last three months", 91),
    ("1y", "the last year", 365),
    ("all", "all its days", 0),
];
/// How often it works it out again while it's on the screen.
const REFRESH: Duration = Duration::from_secs(30 * 60);

pub type Worked = Result<(Basket, Vec<Day>), String>;

pub struct BasketPane {
    name: String,
    window: usize,
    chart: Chart,
    list: List,
    /// Where the chart was drawn, for its clicks.
    charted: Rect,
    asked: Option<Receiver<Worked>>,
    worked: Option<(Instant, Worked)>,
}

impl BasketPane {
    pub fn open(saved: &Value) -> BasketPane {
        let name = saved["basket"].as_str().unwrap_or_default().to_owned();
        let mut chart = saved["chart"].clone();
        chart["symbol"] = json!(symbol(&name));
        BasketPane {
            window: (WINDOWS.iter())
                .position(|(window, ..)| saved["window"] == *window)
                .unwrap_or(2),
            chart: Chart::open(&chart),
            list: List::default(),
            charted: Rect::default(),
            asked: None,
            worked: None,
            name,
        }
    }

    /// Shows the basket `name`.
    pub fn set_basket(&mut self, name: String) {
        self.chart.set_symbol(symbol(&name));
        (self.name, self.asked, self.worked) = (name, None, None);
    }

    /// Shows `worked` as if it had just worked it out.
    #[cfg(all(test, unix))]
    pub fn worked(&mut self, worked: Worked) {
        self.worked = Some((Instant::now(), worked));
    }

    /// The members over the days it tells of, and the basket's move over them.
    fn members(&self) -> Option<(Vec<Member>, f64, &[Day])> {
        let Some((_, Ok((basket, days)))) = &self.worked else {
            return None;
        };
        // From the last close before the window.
        let from = match (WINDOWS[self.window].2, days.last()) {
            (0, _) | (_, None) => 0,
            (count, Some(last)) => {
                let after = days.partition_point(|day| day.bar.ts <= last.bar.ts - count * DAY);
                after.saturating_sub(1)
            }
        };
        let days = &days[from..];
        let level = |day: Option<&Day>| day.map_or(f64::NAN, |day| day.bar.close.to_f64());
        let moved = level(days.last()) / level(days.first()) - 1.0;
        Some((basket::members(basket, days), moved, days))
    }
}

fn symbol(name: &str) -> String {
    format!("{}:{name}", basket::VENUE)
}

fn percent(value: f64) -> String {
    match value.is_finite() {
        true => format!("{:+.2}%", value * 100.0),
        false => "–".into(),
    }
}

impl View for BasketPane {
    fn key(&self) -> &'static str {
        "basket"
    }

    fn title(&self, _: &Shared) -> String {
        match self.name.is_empty() {
            true => "Basket".into(),
            false => format!("Basket {}", self.name),
        }
    }

    fn actions(&self) -> &'static [Action] {
        if self.name.is_empty() {
            return &[("o Pick a basket", KeyCode::Char('o'))];
        }
        &[
            ("↵ Chart", KeyCode::Enter),
            ("o Another", KeyCode::Char('o')),
            ("d Days", KeyCode::Char('d')),
            ("] Timeframe", KeyCode::Char(']')),
            ("r Refresh", KeyCode::Char('r')),
        ]
    }

    fn opened(&self) -> Cmd {
        match self.name.is_empty() {
            true => Cmd::AskBasket,
            false => Cmd::None,
        }
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, focused: bool, shared: &mut Shared) {
        if self.name.is_empty() {
            return hint(
                frame,
                area,
                "o picks a basket: Quantika's, or a project's baskets/NAME.json.",
            );
        }
        let [chart, about, table] = Layout::vertical([
            Constraint::Percentage(55),
            Constraint::Length(1),
            Constraint::Min(0),
        ])
        .areas(area);
        self.charted = chart;
        self.chart.draw(frame, chart, false, shared);
        let muted_style = Style::new().fg(MUTED);
        let said = match &self.worked {
            Some((_, Err(err))) => format!("Can't work {} out: {err}", self.name),
            _ => format!(
                "Working {} out from its members, to tell of {}…",
                self.name, WINDOWS[self.window].1
            ),
        };
        let (Some((_, Ok((basket, _)))), Some((members, moved, days))) =
            (&self.worked, self.members())
        else {
            return frame.render_widget(Paragraph::new(said).style(muted_style), about);
        };
        let rebalanced = match basket.geometric {
            true => "geometric".to_owned(),
            false => format!("rebalanced {:?}", basket.rebalance).to_lowercase(),
        };
        let since = days
            .first()
            .map_or(String::new(), |day| fmt_date(day.bar.ts));
        let text = Line::from(vec![
            Span::raw(format!(
                "{} · {} · {rebalanced} · ",
                basket.title, basket.currency
            )),
            Span::styled(percent(moved), Style::new().fg(ui::direction_color(moved))),
            Span::styled(format!(" since {since}"), muted_style),
        ]);
        frame.render_widget(Paragraph::new(text), about);
        let geometric = basket.geometric;
        let rows = (members.iter())
            .map(|member| {
                let drift = match geometric {
                    true => muted("–"),
                    false => right(percent(member.now - member.weight)),
                };
                let colored = |value: f64| {
                    right(Line::styled(
                        percent(value),
                        Style::new().fg(ui::direction_color(value)),
                    ))
                };
                let together = member.together.map_or("–".into(), |it| format!("{it:.2}"));
                vec![
                    Cell::from(member.symbol.clone()),
                    right(format!("{:.1}%", member.weight * 100.0)),
                    drift,
                    colored(member.moved),
                    colored(member.made),
                    right(together),
                ]
            })
            .collect();
        let window = WINDOWS[self.window].0;
        let columns = vec![
            (Cell::from("member"), Constraint::Min(10), 0),
            (right("weight"), Constraint::Length(7), 0),
            (right("drift"), Constraint::Length(8), 2),
            (right(window), Constraint::Length(9), 1),
            (right("made"), Constraint::Length(9), 1),
            (right("together"), Constraint::Length(8), 3),
        ];
        self.list.draw(frame, table, focused, columns, rows);
    }

    fn on_key(&mut self, key: KeyEvent, shared: &mut Shared) -> Cmd {
        let len = self.members().map_or(0, |(members, ..)| members.len());
        if self.list.on_key(key.code, len) {
            return Cmd::None;
        }
        match key.code {
            KeyCode::Enter => {
                let at = self.list.selected(len);
                let member =
                    (self.members()).and_then(|(members, ..)| members.into_iter().nth(at?));
                // Or the basket, till it knows its members.
                let symbol = member.map_or_else(|| symbol(&self.name), |member| member.symbol);
                return Cmd::Chart(symbol, None, true);
            }
            KeyCode::Char('o') => return Cmd::AskBasket,
            KeyCode::Char('d') => self.window = (self.window + 1) % WINDOWS.len(),
            KeyCode::Char('r') => {
                (self.asked, self.worked) = (None, None);
                return self.chart.on_key(key, shared);
            }
            // Its chart's own view.
            KeyCode::Char('[' | ']' | '+' | '-' | 'c' | 'g') => {
                return self.chart.on_key(key, shared);
            }
            _ => {}
        }
        Cmd::None
    }

    fn on_mouse(&mut self, mouse: MouseEvent, shared: &mut Shared) -> Cmd {
        if self.charted.contains((mouse.column, mouse.row).into()) {
            return self.chart.on_mouse(mouse, shared);
        }
        let len = self.members().map_or(0, |(members, ..)| members.len());
        match self.list.on_mouse(mouse, len) {
            Some(true) => self.on_key(KeyCode::Enter.into(), shared),
            _ => Cmd::None,
        }
    }

    fn tend(&mut self, shared: &mut Shared) -> bool {
        if self.name.is_empty() {
            return false;
        }
        let mut changed = self.chart.tend(shared);
        if let Some(worked) = self.asked.as_ref().and_then(|asked| asked.try_recv().ok()) {
            (self.asked, self.worked) = (None, Some((Instant::now(), worked)));
            changed = true;
        }
        let due = self
            .worked
            .as_ref()
            .is_none_or(|(at, _)| at.elapsed() > REFRESH);
        if due && self.asked.is_none() && !shared.offline {
            let (send, asked) = mpsc::channel();
            let (name, tx) = (self.name.clone(), shared.tx.clone());
            thread::spawn(move || {
                if send.send(basket::breakdown(&name)).is_ok() {
                    let _ = tx.send(Event::Wake);
                }
            });
            self.asked = Some(asked);
        }
        changed
    }

    fn saved(&self, shared: &Shared) -> Value {
        json!({
            "basket": self.name,
            "window": WINDOWS[self.window].0,
            "chart": self.chart.saved(shared),
        })
    }
}
