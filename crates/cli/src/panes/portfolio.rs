//! The Portfolio: what the accounts the project connects hold, each venue's balances and
//! positions, and totals per currency. Read only, from `quantika-cli portfolio`, every 30 s while
//! it shows.

use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Wrap};
use serde_json::{Value, json};

use super::job::Wait;
use super::{Action, Cmd, Shared, View};
use quantika_exec::portfolio::Holding;

use crate::portfolio::{Read, amount, owned, parse, totals};
use crate::theme::{FALL, MUTED, RISE};

/// How long what it read is shown before it's read again.
const AGAIN: Duration = Duration::from_secs(30);

#[derive(Default)]
pub struct Portfolio {
    /// The live accounts', or the test ones'.
    live: bool,
    wait: Wait<Read>,
    read: Option<(Read, Instant)>,
    /// When it was last read, or tried: a failure, no venue connected, waits its turn too.
    asked: Option<Instant>,
}

impl Portfolio {
    pub fn open(saved: &Value) -> Portfolio {
        Portfolio {
            live: saved["live"] == true,
            ..Portfolio::default()
        }
    }

    fn start(&mut self, shared: &Shared) {
        let mut words = vec!["portfolio", "--json"];
        if self.live {
            words.push("--live");
        }
        self.asked = Some(Instant::now());
        self.wait.start(shared, &words, parse);
    }
}

impl View for Portfolio {
    fn key(&self) -> &'static str {
        "portfolio"
    }

    fn title(&self, _: &Shared) -> String {
        match self.live {
            true => "Portfolio, live accounts".into(),
            false => "Portfolio, test accounts".into(),
        }
    }

    fn actions(&self) -> &'static [Action] {
        use KeyCode::Char;
        match self.live {
            true => &[("m Test accounts", Char('m')), ("r Read again", Char('r'))],
            false => &[("m Live accounts", Char('m')), ("r Read again", Char('r'))],
        }
    }

    fn on_key(&mut self, key: KeyEvent, shared: &mut Shared) -> Cmd {
        match key.code {
            KeyCode::Char('m') => {
                self.live = !self.live;
                self.read = None;
                self.start(shared);
            }
            KeyCode::Char('r') => self.start(shared),
            _ => {}
        }
        Cmd::None
    }

    fn tend(&mut self, shared: &mut Shared) -> bool {
        if let Some(read) = self.wait.poll() {
            self.read = Some((read, Instant::now()));
            return true;
        }
        let due = self.asked.is_none_or(|at| at.elapsed() >= AGAIN);
        if due && !self.wait.is_running() {
            self.start(shared);
            return true;
        }
        false
    }

    fn saved(&self, _: &Shared) -> Value {
        json!({"live": self.live})
    }

    fn shows(&self, saved: &Value) -> bool {
        (saved["live"] == true) == self.live
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, _: bool, shared: &mut Shared) {
        // Accounts of virtual money are as good as test ones, and there with no venue connected.
        let own = match (&shared.accounts.seen, self.live) {
            (Some(seen), false) => owned(seen),
            _ => Read::new(),
        };
        if self.read.is_none() && own.is_empty() {
            let what = if self.live {
                "the live accounts"
            } else {
                "the test accounts"
            };
            return self
                .wait
                .draw(frame, area, ("portfolio", what), &shared.root);
        }
        let muted = Style::new().fg(MUTED);
        let bold = Style::new().add_modifier(Modifier::BOLD);
        let ago = match (&self.read, self.wait.said()) {
            (Some((_, at)), _) => format!("Read {} s ago, read only", at.elapsed().as_secs()),
            (None, Some(why)) => why.to_owned(),
            (None, None) => "Reading the venues' test accounts…".to_owned(),
        };
        let mut lines = vec![Line::styled(ago, muted)];
        let venues = self.read.iter().flat_map(|(read, _)| read.iter().cloned());
        let read = &own.into_iter().chain(venues).collect::<Read>();
        // Each column as wide as what it holds, so rows fit a narrow pane; a gain only where
        // a venue has one.
        let all = || {
            read.iter()
                .flat_map(|(_, holdings)| holdings.iter().flat_map(|h| &h.rows))
        };
        let widest = |text: &dyn Fn(&Holding) -> String, least: usize| {
            all()
                .map(|row| text(row).chars().count())
                .max()
                .unwrap_or(0)
                .max(least)
        };
        let name = widest(&|row| row.name.clone(), 4).min(28);
        let qty = widest(&|row| amount(row.qty), 8);
        let value = widest(&|row| row.value.map(amount).unwrap_or_default(), 5);
        let gains = all().any(|row| row.gain.is_some());
        let gain = widest(&|row| row.gain.map(amount).unwrap_or_default(), 4);
        let mut header = format!("{:<name$} {:>qty$} {:>value$} ", "", "quantity", "value");
        if gains {
            header += &format!("{:>gain$} ", "gain");
        }
        lines.push(Line::styled(header, muted));
        for (venue, holdings) in read {
            lines.push(Line::raw(""));
            lines.push(Line::styled(venue.clone(), bold));
            match holdings {
                Err(why) => lines.push(Line::styled(why.clone(), Style::new().fg(FALL))),
                Ok(holdings) => {
                    for row in &holdings.rows {
                        let label: String = row.name.chars().take(name).collect();
                        let worth = row.value.map(amount).unwrap_or_default();
                        let mut line = vec![Span::raw(format!(
                            "{label:<name$} {:>qty$} {worth:>value$} ",
                            amount(row.qty)
                        ))];
                        match row.gain {
                            Some(won) if gains => {
                                let color = if won < 0.0 { FALL } else { RISE };
                                let won = format!("{:>gain$} ", amount(won));
                                line.push(Span::styled(won, Style::new().fg(color)));
                            }
                            _ if gains => line.push(Span::raw(" ".repeat(gain + 1))),
                            _ => {}
                        }
                        line.push(Span::styled(row.currency.clone(), muted));
                        lines.push(Line::from(line));
                    }
                    if holdings.rows.is_empty() {
                        lines.push(Line::styled("Nothing held", muted));
                    }
                    if let Some(note) = &holdings.note {
                        lines.push(Line::styled(note.clone(), muted));
                    }
                }
            }
        }
        let mut total = vec![Span::styled("Totals  ", bold)];
        for (currency, sum) in totals(read) {
            total.push(Span::raw(format!("{} ", amount(sum))));
            total.push(Span::styled(format!("{currency}   "), muted));
        }
        let total = Line::from(total);
        // As many rows as its totals take, wrapped, up to a few.
        let rows = (total.width() as u16)
            .div_ceil(area.width.max(1))
            .clamp(1, 4);
        let [list, foot] =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(rows + 1)]).areas(area);
        frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), list);
        let said = vec![
            Line::styled("Each currency's own; none converted", muted),
            total,
        ];
        frame.render_widget(Paragraph::new(said).wrap(Wrap { trim: true }), foot);
    }
}
