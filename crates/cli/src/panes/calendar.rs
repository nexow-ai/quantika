//! This week's economic calendar, ForexFactory's: each release by day, with its country's flag,
//! how much it moves markets, its forecast and what it was last time, and a countdown to the next
//! that moves them most. It keeps to a country's, or to those that move markets more, and Enter
//! shows the news of one.

use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind};
use quantika_core::Ts;
use quantika_core::time::{DAY, HOUR, MINUTE, civil_from_days, fmt_ts, now};
use quantika_data::calendar::{self, Event as Release, Impact};
use quantika_data::library;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use serde_json::{Value, json};

use super::{Action, Cmd, Shared, View, hint};
use crate::app::Event;
use crate::theme::{self, FALL, MUTED, NOTE};
use crate::ui::{TabHits, tab_line};

/// The regions it has a tab for, after all of them, if their releases are this week's.
const REGIONS: [&str; 10] = [
    "US", "EU", "GB", "JP", "CN", "AU", "NZ", "CA", "CH", "world",
];

/// The least a release moves markets to be shown, in turn.
const LEAST: [Impact; 3] = [Impact::Holiday, Impact::Medium, Impact::High];

/// How often it asks again: its source keeps a copy for an hour.
const EVERY: Duration = Duration::from_secs(900);

const WAITING: &[Action] = &[];

const SHOWN: &[Action] = &[
    ("↵ News", KeyCode::Enter),
    ("] Country", KeyCode::Char(']')),
    ("i Impact", KeyCode::Char('i')),
    ("r Refresh", KeyCode::Char('r')),
];

/// How much a release moves markets, as a dot's color: what a status would be.
fn color(impact: Impact) -> Color {
    match impact {
        Impact::High => FALL,
        Impact::Medium => NOTE,
        Impact::Low => Color::Gray,
        Impact::Holiday => MUTED,
    }
}

/// A day's heading: `Wed Dec 23`.
fn day(at: Ts) -> String {
    const DAYS: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let days = at.div_euclid(DAY);
    let (_, month, date) = civil_from_days(days);
    format!(
        "{} {} {date}",
        DAYS[days.rem_euclid(7) as usize],
        MONTHS[month as usize - 1]
    )
}

/// How long until `at`: `2d 3h`, `3h 20m`, `12m`.
fn until(at: Ts, now: Ts) -> String {
    let left = (at - now).max(0);
    match (left / DAY, left % DAY / HOUR, left % HOUR / MINUTE) {
        (0, 0, minutes) => format!("{minutes}m"),
        (0, hours, minutes) => format!("{hours}h {minutes}m"),
        (days, hours, _) => format!("{days}d {hours}h"),
    }
}

/// A region's tab.
fn tab(region: &str) -> String {
    match region {
        "all" => "All".into(),
        "world" => "World".into(),
        _ => format!("{} {region}", library::region(region).0),
    }
}

pub struct Calendar {
    /// The region it keeps to, or `all`, and the least impact it shows, an index into `LEAST`.
    region: String,
    least: usize,
    week: Option<Result<Vec<Release>, String>>,
    asked: Option<Receiver<Result<Vec<Release>, String>>>,
    when: Option<Instant>,
    /// The release selected, of those shown, and the first line on the screen.
    row: usize,
    top: usize,
    /// Whether the next release is yet to be selected, once there are some.
    fresh: bool,
    /// The minute it was drawn at, to draw its countdown again a minute on.
    minute: Ts,
    /// Where its releases were drawn, a line each or a day's heading, for clicks.
    list: Rect,
    lines: Vec<Option<usize>>,
    tabs: TabHits,
}

impl Calendar {
    pub fn open(saved: &Value) -> Calendar {
        let least = (LEAST.iter())
            .position(|impact| Some(impact.name()) == saved["impact"].as_str())
            .unwrap_or(0);
        Calendar {
            region: saved["region"].as_str().unwrap_or("all").to_owned(),
            least,
            week: None,
            asked: None,
            when: None,
            row: 0,
            top: 0,
            fresh: true,
            minute: 0,
            list: Rect::default(),
            lines: Vec::new(),
            tabs: TabHits::default(),
        }
    }

    pub fn take(&mut self, week: Result<Vec<Release>, String>) {
        self.week = Some(week);
        self.asked = None;
    }

    /// The regions it has a tab for: all, then each with releases this week.
    fn regions(&self) -> Vec<&'static str> {
        let has = |region: &str| self.all().iter().any(|release| release.region == region);
        let mut regions = vec!["all"];
        regions.extend(REGIONS.into_iter().filter(|region| has(region)));
        regions
    }

    fn all(&self) -> &[Release] {
        match &self.week {
            Some(Ok(week)) => week,
            _ => &[],
        }
    }

    /// The releases it shows: of its region, moving markets as much as it asks, or more.
    fn shown(&self) -> Vec<&Release> {
        (self.all().iter())
            .filter(|release| self.region == "all" || release.region == self.region)
            .filter(|release| release.impact >= LEAST[self.least])
            .collect()
    }

    /// Selects the next release, once it has some, as it opens and as what it shows changes.
    fn settle(&mut self) {
        let shown = self.shown();
        if self.fresh && !shown.is_empty() {
            let today = now();
            let next = shown.iter().position(|release| release.at >= today);
            self.row = next.unwrap_or(shown.len() - 1);
            // Drawn from its day's heading: the rest of the week below it.
            (self.fresh, self.top) = (false, usize::MAX);
        }
    }

    fn keep(&mut self, region: String, least: usize) {
        (self.region, self.least, self.fresh) = (region, least, true);
    }

    fn go(&mut self, by: isize) {
        let last = self.shown().len().saturating_sub(1);
        self.row = (self.row as isize + by).clamp(0, last as isize) as usize;
    }
}

impl View for Calendar {
    fn key(&self) -> &'static str {
        "calendar"
    }

    fn title(&self, _: &Shared) -> String {
        match self.region.as_str() {
            "all" => "Calendar".into(),
            region => format!("Calendar, {}", tab(region)),
        }
    }

    fn actions(&self) -> &'static [Action] {
        match self.all().is_empty() {
            true => WAITING,
            false => SHOWN,
        }
    }

    /// The arrows go through its releases, `[` and `]` through its countries, `i` shows those
    /// that move markets more or all of them, and Enter shows the news of one.
    fn on_key(&mut self, key: KeyEvent, _: &mut Shared) -> Cmd {
        self.settle();
        match key.code {
            KeyCode::Up => self.go(-1),
            KeyCode::Down => self.go(1),
            KeyCode::PageUp => self.go(-10),
            KeyCode::PageDown => self.go(10),
            KeyCode::Home => self.row = 0,
            KeyCode::End => self.go(isize::MAX / 2),
            KeyCode::Char(c @ (']' | '[')) => {
                let regions = self.regions();
                let at = regions.iter().position(|region| *region == self.region);
                let by = if c == ']' { 1 } else { -1 };
                let next = (at.unwrap_or(0) as isize + by).rem_euclid(regions.len() as isize);
                self.keep(regions[next as usize].to_owned(), self.least);
            }
            KeyCode::Char('i') => self.keep(self.region.clone(), (self.least + 1) % LEAST.len()),
            KeyCode::Char('r') => self.when = None,
            KeyCode::Enter => {
                if let Some(release) = self.shown().get(self.row) {
                    let topic = format!("search:{} {}", release.currency, release.title);
                    return Cmd::Show(json!({"pane": "news", "topic": topic}));
                }
            }
            _ => {}
        }
        Cmd::None
    }

    /// A click on a tab keeps to its country, and one on a release selects it.
    fn on_mouse(&mut self, mouse: MouseEvent, _: &mut Shared) -> Cmd {
        self.settle();
        match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                if let Some(at) = self.tabs.at(mouse.column, mouse.row) {
                    if let Some(region) = self.regions().get(at) {
                        self.keep((*region).to_owned(), self.least);
                    }
                } else if (self.list.y..self.list.bottom()).contains(&mouse.row) {
                    let line = self.top + usize::from(mouse.row - self.list.y);
                    if let Some(Some(index)) = self.lines.get(line) {
                        self.row = *index;
                    }
                }
            }
            MouseEventKind::ScrollUp => self.go(-3),
            MouseEventKind::ScrollDown => self.go(3),
            _ => {}
        }
        Cmd::None
    }

    fn tend(&mut self, shared: &mut Shared) -> bool {
        let mut changed = now() / MINUTE != self.minute;
        if let Some(asked) = &self.asked {
            match asked.try_recv() {
                Ok(week) => {
                    self.take(week);
                    changed = true;
                }
                Err(TryRecvError::Disconnected) => self.asked = None,
                Err(TryRecvError::Empty) => {}
            }
        }
        let stale = self.when.is_none_or(|when| when.elapsed() >= EVERY);
        if self.asked.is_none() && stale && !shared.offline {
            let (send, asked) = mpsc::channel();
            let tx = shared.tx.clone();
            thread::spawn(move || {
                if send.send(calendar::week()).is_ok() {
                    let _ = tx.send(Event::Wake);
                }
            });
            (self.asked, self.when) = (Some(asked), Some(Instant::now()));
            changed = true;
        }
        changed
    }

    fn saved(&self, _: &Shared) -> Value {
        json!({"region": self.region, "impact": LEAST[self.least].name()})
    }

    fn shows(&self, saved: &Value) -> bool {
        saved["region"].as_str().unwrap_or("all") == self.region
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, _: bool, shared: &mut Shared) {
        (self.tabs, self.list) = (TabHits::default(), Rect::default());
        if area.height < 4 {
            return;
        }
        self.settle();
        let today = now();
        self.minute = today / MINUTE;
        let muted = Style::new().fg(MUTED);
        let [top, about, body] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Fill(1),
        ])
        .areas(area);
        match &self.week {
            None if shared.offline => {
                let said = "Offline: it asks for the week's calendar once Quantika is online.";
                return hint(frame, body, said);
            }
            None => return hint(frame, body, "Asking ForexFactory for the week's calendar…"),
            Some(Err(err)) => return hint(frame, body, err),
            Some(Ok(_)) => {}
        }
        let regions = self.regions();
        let titles: Vec<String> = regions.iter().map(|region| tab(region)).collect();
        let active = regions.iter().position(|region| *region == self.region);
        let (line, hits) = tab_line(&titles, &[], active.unwrap_or(0), top);
        frame.render_widget(Paragraph::new(line), top);
        self.tabs = hits;

        let shown: Vec<Release> = self.shown().into_iter().cloned().collect();
        let next =
            (shown.iter()).find(|release| release.impact == Impact::High && release.at >= today);
        let mut said = vec![];
        if let Some(next) = next {
            said.extend([
                Span::styled("Next ", muted),
                Span::styled("●", Style::new().fg(FALL)),
                Span::raw(format!(
                    " {} {} in {}",
                    library::region(next.region).0,
                    next.title,
                    until(next.at, today)
                )),
                Span::styled(" · ", muted),
            ]);
        }
        said.push(Span::styled("times UTC · ", muted));
        for impact in [Impact::High, Impact::Medium, Impact::Low] {
            said.push(Span::styled("● ", Style::new().fg(color(impact))));
            said.push(Span::styled(format!("{}  ", impact.name()), muted));
        }
        frame.render_widget(Paragraph::new(Line::from(said)), about);
        if shown.is_empty() {
            return hint(
                frame,
                body,
                "None this week: i shows those that move markets less.",
            );
        }

        // A line for each release, under its day's.
        self.row = self.row.min(shown.len() - 1);
        let mut lines: Vec<(Option<usize>, Line)> = Vec::new();
        let mut last_day = None;
        let wide = usize::from(body.width);
        let figures = wide >= 70;
        let title_room = wide.saturating_sub(if figures { 18 + 24 } else { 18 });
        for (index, release) in shown.iter().enumerate() {
            let on = release.at.div_euclid(DAY);
            if last_day != Some(on) {
                let mut heading = Style::new()
                    .fg(theme::accent())
                    .add_modifier(Modifier::BOLD);
                if on < today.div_euclid(DAY) {
                    heading = muted;
                }
                let mark = if on == today.div_euclid(DAY) {
                    "  today"
                } else {
                    ""
                };
                let line = Line::from(vec![
                    Span::styled(day(release.at), heading),
                    Span::styled(mark, muted),
                ]);
                lines.push((None, line));
                last_day = Some(on);
            }
            let past = release.at < today;
            let mut text = if past { muted } else { Style::new() };
            if index == self.row {
                text = text.add_modifier(Modifier::REVERSED);
            }
            let flag = library::region(release.region).0;
            let title: String = release.title.chars().take(title_room).collect();
            let mut spans = vec![
                Span::styled(format!("  {} ", &fmt_ts(release.at)[11..16]), muted),
                Span::raw(format!("{flag:<2} ")),
                Span::styled(format!("{:<4}", release.currency), muted),
                Span::styled("● ", Style::new().fg(color(release.impact))),
                Span::styled(format!("{title:<title_room$}"), text),
            ];
            if figures {
                let figure = |name: &str, value: &str| match value.is_empty() {
                    true => " ".repeat(12),
                    false => format!("{name} {value:<w$}", w = 11 - name.len()),
                };
                spans.push(Span::styled(figure("est", &release.forecast), muted));
                spans.push(Span::styled(figure("was", &release.previous), muted));
            }
            lines.push((Some(index), Line::from(spans)));
        }
        let visible = usize::from(body.height);
        let at = (lines.iter()).position(|(index, _)| *index == Some(self.row));
        let at = at.unwrap_or(0);
        // The day's heading too, when the first of a day is selected, or any day's as it opens.
        let heading = (lines[..at].iter()).rposition(|(index, _)| index.is_none());
        let want = match heading {
            Some(heading) if heading + 1 == at || self.top == usize::MAX => heading,
            _ => at,
        };
        self.top = self.top.min(want).max((at + 1).saturating_sub(visible));
        self.lines = lines.iter().map(|(index, _)| *index).collect();
        let shown: Vec<Line> = (lines.into_iter().skip(self.top).take(visible))
            .map(|(_, line)| line)
            .collect();
        frame.render_widget(Paragraph::new(shown), body);
        self.list = body;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_reads_as_its_weekday_and_a_wait_in_its_largest_units() {
        // 2026-12-23 was a Wednesday.
        let wednesday = 20_810 * DAY;
        assert_eq!(day(wednesday + 13 * HOUR), "Wed Dec 23");
        assert_eq!(day(wednesday + 4 * DAY), "Sun Dec 27");
        assert_eq!(until(12 * MINUTE, 0), "12m");
        assert_eq!(until(3 * HOUR + 20 * MINUTE, 0), "3h 20m");
        assert_eq!(until(2 * DAY + 3 * HOUR + 5 * MINUTE, 0), "2d 3h");
        assert_eq!(until(0, 5), "0m");
    }
}
