//! Price alerts: those that wait, and how far their prices are, and those that fired.

use crossterm::event::{KeyCode, KeyEvent, MouseEvent};
use quantika_core::time::fmt_ts;
use quantika_data::Alert;
use quantika_data::yahoo::format_price;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::Span;
use ratatui::widgets::Cell;

use super::{Action, Cmd, List, Shared, View, hint, muted, right};
use crate::alerts::target;
use crate::theme::{self, MUTED, NOTE};

#[derive(Default)]
pub struct Alerts {
    list: List,
    alerts: Vec<Alert>,
}

impl Alerts {
    fn load(&mut self, shared: &Shared) {
        // What another Quantika did to them too.
        if let Ok(alerts) = shared.catalog.alerts() {
            self.alerts = alerts;
        }
    }

    fn selected(&self) -> Option<&Alert> {
        self.list
            .selected(self.alerts.len())
            .map(|at| &self.alerts[at])
    }

    fn chart(&self) -> Cmd {
        self.selected().map_or(Cmd::None, |alert| {
            Cmd::Chart(alert.symbol.clone(), None, true)
        })
    }

    /// With none yet, the suggestion selected, to add.
    fn suggested(&self, shared: &Shared) -> Cmd {
        let suggestions = suggestions(shared);
        let selected = self.list.selected(suggestions.len());
        selected.map_or(Cmd::None, |at| Cmd::AskAlert(Some(suggestions[at].text())))
    }
}

/// An alert to suggest: a round price about 3% over or under a watched one.
struct Suggestion {
    symbol: String,
    above: bool,
    level: f64,
    decimals: usize,
    now: f64,
}

impl Suggestion {
    /// As the alert prompt takes it.
    fn text(&self) -> String {
        let side = if self.above { '>' } else { '<' };
        format!(
            "{} {side} {}",
            self.symbol,
            format_price(self.level, self.decimals)
        )
    }
}

/// A level over and one under each of the first watched prices, for an alerts pane with none.
fn suggestions(shared: &Shared) -> Vec<Suggestion> {
    let priced = shared
        .quotes
        .iter()
        .filter(|quote| quote.price.is_finite() && quote.price > 0.0);
    (priced.take(8))
        .flat_map(|quote| {
            [true, false].map(|above| Suggestion {
                symbol: quote.symbol.clone(),
                above,
                level: level(quote.price, above),
                decimals: quote.decimals,
                now: quote.price,
            })
        })
        .collect()
}

/// A round price about 3% over `price`, or under it: 736 gives 760 and 710.
fn level(price: f64, above: bool) -> f64 {
    let step = 10f64.powf((price * 0.03).log10().floor());
    match above {
        true => (price * 1.03 / step).ceil() * step,
        false => (price * 0.97 / step).floor() * step,
    }
}

impl View for Alerts {
    fn key(&self) -> &'static str {
        "alerts"
    }

    fn actions(&self) -> &'static [Action] {
        use KeyCode::{Char, Enter};
        &[
            ("a Add", Char('a')),
            ("d Remove", Char('d')),
            ("r Again", Char('r')),
            ("↵ Chart", Enter),
        ]
    }

    /// `a` adds one, `d` removes the selected one, `r` has it wait again once it has fired, and
    /// Enter charts its symbol.
    fn on_key(&mut self, key: KeyEvent, shared: &mut Shared) -> Cmd {
        self.load(shared);
        // With none yet, the list is of suggestions.
        let rows = match self.alerts.len() {
            0 => suggestions(shared).len(),
            len => len,
        };
        if self.list.on_key(key.code, rows) {
            return Cmd::None;
        }
        if self.alerts.is_empty() && key.code == KeyCode::Enter {
            return self.suggested(shared);
        }
        let selected = self
            .selected()
            .map(|alert| (alert.id, alert.fired.is_some()));
        let done = match (key.code, selected) {
            (KeyCode::Char('a'), _) => return Cmd::AskAlert(None),
            (KeyCode::Enter, None) => return Cmd::AskAlert(None),
            (KeyCode::Enter, _) => return self.chart(),
            (KeyCode::Char('d') | KeyCode::Delete, Some((id, _))) => {
                shared.catalog.remove_alert(id)
            }
            (KeyCode::Char('r'), Some((id, true))) => shared.catalog.renew_alert(id),
            _ => return Cmd::None,
        };
        self.load(shared);
        match done {
            Ok(()) => Cmd::AlertsChanged,
            Err(err) => Cmd::Say(err.to_string()),
        }
    }

    /// A click selects an alert, and a click on the one selected charts its symbol, or with none
    /// yet, asks for the suggestion clicked twice.
    fn on_mouse(&mut self, mouse: MouseEvent, shared: &mut Shared) -> Cmd {
        if self.alerts.is_empty() {
            return match self.list.on_mouse(mouse, suggestions(shared).len()) {
                Some(true) => self.suggested(shared),
                _ => Cmd::None,
            };
        }
        match self.list.on_mouse(mouse, self.alerts.len()) {
            Some(true) => self.chart(),
            _ => Cmd::None,
        }
    }

    fn tend(&mut self, shared: &mut Shared) -> bool {
        let before = std::mem::take(&mut self.alerts);
        self.load(shared);
        before != self.alerts
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, focused: bool, shared: &mut Shared) {
        self.load(shared);
        if self.alerts.is_empty() {
            let text = "a adds an alert, such as SPY 700 or BTC-USD < 40000, or Enter one of these. \
                        Prices are looked at once a minute, while a Quantika is open.";
            let suggestions = suggestions(shared);
            if suggestions.is_empty() {
                return hint(frame, area, text);
            }
            let [top, area] =
                Layout::vertical([Constraint::Length(3), Constraint::Fill(1)]).areas(area);
            hint(frame, top, text);
            let rows = (suggestions.iter())
                .map(|suggestion| {
                    let price = |value| format_price(value, suggestion.decimals);
                    let away = (suggestion.level / suggestion.now - 1.0) * 100.0;
                    vec![
                        Cell::from(suggestion.symbol.clone()),
                        muted(if suggestion.above { "over" } else { "under" }),
                        right(price(suggestion.level)),
                        right(price(suggestion.now)),
                        muted(format!("{away:+.2}% away")),
                    ]
                })
                .collect();
            let columns = vec![
                (Cell::from("suggested"), Constraint::Length(10), 0),
                (Cell::from(""), Constraint::Length(5), 1),
                (right("price"), Constraint::Length(12), 2),
                (right("now"), Constraint::Length(12), 3),
                (Cell::from(""), Constraint::Min(14), 4),
            ];
            return self.list.draw(frame, area, focused, columns, rows);
        }
        let gray = Style::new().fg(MUTED);
        let rows = (self.alerts.iter())
            .map(|alert| {
                let last = shared.prices.get(&alert.symbol);
                let decimals = last.map_or(2, |last| last.decimals);
                let price = |value: f64| format_price(value, decimals);
                let side = match alert.above {
                    Some(true) => "over",
                    Some(false) => "under",
                    None => "at",
                };
                let (mark, state) = match (alert.fired, last) {
                    (Some((at, was)), _) => (
                        Span::styled("✓", gray),
                        Span::styled(format!("{} at {}", fmt_ts(at), price(was)), gray),
                    ),
                    (None, Some(last)) => {
                        let away = (alert.price / last.price - 1.0) * 100.0;
                        let away = match away.is_finite() {
                            true => format!("{away:+.2}% away"),
                            false => String::new(),
                        };
                        let bold = Style::new()
                            .fg(theme::accent())
                            .add_modifier(Modifier::BOLD);
                        (Span::styled("●", bold), Span::raw(away))
                    }
                    // Once others have come, it isn't one that Yahoo knows.
                    (None, None) if shared.prices.is_empty() => {
                        (Span::styled("●", gray), Span::styled("no price yet", gray))
                    }
                    (None, None) => {
                        let note = Style::new().fg(NOTE);
                        (
                            Span::styled("?", note),
                            Span::styled("Yahoo has no price", note),
                        )
                    }
                };
                vec![
                    Cell::from(mark),
                    Cell::from(alert.symbol.clone()),
                    muted(side),
                    right(target(alert, decimals)),
                    right(last.map_or("—".into(), |last| price(last.price))),
                    Cell::from(state),
                ]
            })
            .collect();
        let columns = vec![
            (Cell::from(""), Constraint::Length(1), 0),
            (Cell::from("symbol"), Constraint::Length(10), 0),
            (Cell::from(""), Constraint::Length(5), 1),
            (right("price"), Constraint::Length(12), 2),
            (right("now"), Constraint::Length(12), 3),
            (Cell::from(""), Constraint::Min(14), 4),
        ];
        self.list.draw(frame, area, focused, columns, rows);
    }
}

#[cfg(test)]
mod tests {
    use super::level;

    #[test]
    fn a_suggested_level_is_a_round_price_about_three_percent_away() {
        for (price, over, under) in [
            (736.0, 760.0, 710.0),
            (46_861.0, 49_000.0, 45_000.0),
            (100.0, 103.0, 97.0),
        ] {
            assert_eq!(
                (level(price, true), level(price, false)),
                (over, under),
                "{price}"
            );
        }
        let (over, under) = (level(1.17, true), level(1.17, false));
        assert!(
            (over - 1.21).abs() < 1e-9 && (under - 1.13).abs() < 1e-9,
            "{over} {under}"
        );
    }
}
