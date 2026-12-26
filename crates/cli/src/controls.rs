//! A panel of settings in tabs, as kwami.io's panels are: sections of sliders, switches, choices,
//! colours, text and actions, drawn from a schema and the values it has. Its owner applies what
//! the keys ask for.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use serde_json::{Map, Value, json};
use unicode_width::UnicodeWidthStr;

use crate::modal::LineInput;
use crate::theme::{self, MUTED};

pub enum Kind {
    Range {
        min: f64,
        max: f64,
        step: f64,
        unit: String,
    },
    Toggle,
    /// One of these. Listed, Enter opens the owner's own list of them; else it takes the next.
    Choice {
        options: Vec<Choice>,
        listed: bool,
    },
    Color,
    Text {
        max: usize,
    },
    /// Something to do, not a value: Enter does it.
    Action,
}

#[derive(Clone)]
pub struct Choice {
    pub value: String,
    pub label: String,
    pub colors: Vec<String>,
}

pub struct Field {
    pub key: String,
    pub label: String,
    pub kind: Kind,
    /// The X, Y and Z of one setting share this: linked, the X moves all three.
    pub link: Option<String>,
    /// Whether randomizing its section changes it.
    pub random: bool,
}

pub struct Section {
    pub title: String,
    pub fields: Vec<Field>,
    /// Whether it offers the quick palettes, for its colours.
    pub palettes: bool,
}

pub struct Tab {
    pub title: String,
    pub sections: Vec<Section>,
}

/// What a key asks of the panel's owner.
#[derive(Debug, PartialEq)]
pub enum Asked {
    Nothing,
    /// These settings, to these values: one, or the three of a linked setting.
    Set(Vec<(String, Value)>),
    /// A section's settings at random, or every section's with none.
    Random(Option<String>),
    /// The colours of a quick palette, by name, for a section, by title.
    Palette(String, String),
    /// An action, by key.
    Do(String),
    /// A listed choice's own list, by key.
    List(String),
    Close,
}

/// What a link's value is kept as.
pub fn linked(link: &str) -> String {
    format!("{link}Linked")
}

enum Row<'a> {
    Title(&'a Section),
    Field(&'a Section, &'a Field),
    Palette(&'a Section),
}

impl Row<'_> {
    fn section(&self) -> &Section {
        match self {
            Row::Title(section) | Row::Field(section, _) | Row::Palette(section) => section,
        }
    }
}

/// The rows of `tab`: a section's title, then its fields, a linked setting's X alone.
fn rows<'a>(tab: &'a Tab, values: &Map<String, Value>) -> Vec<Row<'a>> {
    let mut rows = Vec::new();
    for section in &tab.sections {
        rows.push(Row::Title(section));
        for field in &section.fields {
            let joined = field
                .link
                .as_ref()
                .is_some_and(|link| on(values, &linked(link)));
            if joined && !field.key.ends_with('X') {
                continue;
            }
            rows.push(Row::Field(section, field));
        }
        if section.palettes {
            rows.push(Row::Palette(section));
        }
    }
    rows
}

fn on(values: &Map<String, Value>, key: &str) -> bool {
    values.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn number(values: &Map<String, Value>, key: &str) -> f64 {
    values.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}

fn word<'a>(values: &'a Map<String, Value>, key: &str) -> &'a str {
    values.get(key).and_then(Value::as_str).unwrap_or_default()
}

/// How many decimals `step` takes.
fn decimals(step: f64) -> usize {
    let mut places = 0;
    while places < 6 && (step * 10f64.powi(places as i32)).fract().abs() > 1e-9 {
        places += 1;
    }
    places
}

/// `#ff0066`, `ff0066` or `#F06` as `#ff0066`.
fn color(text: &str) -> Option<String> {
    let digits = text.trim_start_matches('#').to_ascii_lowercase();
    let digits = match digits.len() {
        3 => digits.chars().flat_map(|c| [c, c]).collect(),
        _ => digits,
    };
    (digits.len() == 6 && digits.chars().all(|c| c.is_ascii_hexdigit()))
        .then(|| format!("#{digits}"))
}

pub fn hex(color: &str) -> Color {
    let n = u32::from_str_radix(color.trim_start_matches('#'), 16).unwrap_or(0x80_80_80);
    Color::Rgb((n >> 16) as u8, (n >> 8) as u8, n as u8)
}

/// Where the panel's cursor is, and what's being written.
#[derive(Default)]
pub struct Panel {
    pub tab: usize,
    row: usize,
    scroll: usize,
    /// A colour's or a text's key, what's written, and how long a text may be (none: a colour).
    editing: Option<(String, LineInput, Option<usize>)>,
    palette: usize,
}

impl Panel {
    pub fn editing(&self) -> bool {
        self.editing.is_some()
    }

    /// The rows that take the cursor: not the titles.
    fn takes(rows: &[Row]) -> Vec<usize> {
        (0..rows.len())
            .filter(|&n| !matches!(rows[n], Row::Title(_)))
            .collect()
    }

    pub fn on_key(
        &mut self,
        key: KeyEvent,
        tabs: &[Tab],
        values: &Map<String, Value>,
        palettes: &[String],
    ) -> Asked {
        if let Some((field, input, max)) = &mut self.editing {
            return match key.code {
                KeyCode::Enter => {
                    let text = input.text().trim();
                    let value = match max {
                        Some(max) => text.chars().take(*max).collect(),
                        // A colour as #rrggbb, else it's written again.
                        None => match color(text) {
                            Some(color) => color,
                            None => return Asked::Nothing,
                        },
                    };
                    let field = std::mem::take(field);
                    self.editing = None;
                    Asked::Set(vec![(field, json!(value))])
                }
                KeyCode::Esc => {
                    self.editing = None;
                    Asked::Nothing
                }
                _ => {
                    input.edit_key(key);
                    Asked::Nothing
                }
            };
        }
        let shift = key.modifiers.contains(KeyModifiers::SHIFT);
        match key.code {
            KeyCode::Tab | KeyCode::BackTab if !tabs.is_empty() => {
                let back = key.code == KeyCode::BackTab;
                self.tab = match back {
                    true => (self.tab + tabs.len() - 1) % tabs.len(),
                    false => (self.tab + 1) % tabs.len(),
                };
                (self.row, self.scroll) = (0, 0);
                return Asked::Nothing;
            }
            KeyCode::Esc => return Asked::Close,
            _ => {}
        }
        let Some(tab) = tabs.get(self.tab.min(tabs.len().saturating_sub(1))) else {
            return Asked::Nothing;
        };
        let rows = rows(tab, values);
        let takes = Panel::takes(&rows);
        if takes.is_empty() {
            return Asked::Nothing;
        }
        let at = takes
            .iter()
            .position(|&n| n >= self.row)
            .unwrap_or(takes.len() - 1);
        let to = |n: usize| takes[n.min(takes.len() - 1)];
        match key.code {
            KeyCode::Up => self.row = to(at.saturating_sub(1)),
            KeyCode::Down => self.row = to(at + 1),
            KeyCode::PageUp => self.row = to(at.saturating_sub(10)),
            KeyCode::PageDown => self.row = to(at + 10),
            KeyCode::Home => self.row = to(0),
            KeyCode::End => self.row = to(takes.len() - 1),
            KeyCode::Char('R') => return Asked::Random(None),
            KeyCode::Char('r') => {
                let section = rows[to(at)].section();
                if section.fields.iter().any(|field| field.random) {
                    return Asked::Random(Some(section.title.clone()));
                }
            }
            KeyCode::Char('l') => {
                let section = rows[to(at)].section();
                if let Some(link) = section.fields.iter().find_map(|field| field.link.as_ref()) {
                    let key = linked(link);
                    return Asked::Set(vec![(key.clone(), json!(!on(values, &key)))]);
                }
            }
            _ => return self.change(&rows[to(at)], key.code, shift, values, palettes),
        }
        Asked::Nothing
    }

    /// What a key does to the row under the cursor.
    fn change(
        &mut self,
        row: &Row,
        code: KeyCode,
        shift: bool,
        values: &Map<String, Value>,
        palettes: &[String],
    ) -> Asked {
        let by = match code {
            KeyCode::Left => -1,
            KeyCode::Right => 1,
            KeyCode::Enter | KeyCode::Char(' ') => 0,
            _ => return Asked::Nothing,
        };
        let field = match row {
            Row::Title(_) => return Asked::Nothing,
            Row::Palette(_) if palettes.is_empty() => return Asked::Nothing,
            Row::Palette(section) if by == 0 => {
                let name = palettes[self.palette % palettes.len()].clone();
                return Asked::Palette(name, section.title.clone());
            }
            Row::Palette(_) => {
                let len = palettes.len() as isize;
                self.palette = (self.palette as isize + by).rem_euclid(len) as usize;
                return Asked::Nothing;
            }
            Row::Field(_, field) => field,
        };
        let set = |value: Value| {
            let keys = match (
                &field.link,
                field.link.as_ref().is_some_and(|l| on(values, &linked(l))),
            ) {
                (Some(link), true) => ["X", "Y", "Z"].map(|axis| format!("{link}{axis}")).to_vec(),
                _ => vec![field.key.clone()],
            };
            Asked::Set(keys.into_iter().map(|key| (key, value.clone())).collect())
        };
        match &field.kind {
            Kind::Range { min, max, step, .. } if by != 0 => {
                let steps = if shift { 10.0 } else { 1.0 };
                let now = number(values, &field.key);
                let next = ((now + by as f64 * step * steps) / step).round() * step;
                let places = 10f64.powi(decimals(*step) as i32);
                set(json!(((next * places).round() / places).clamp(*min, *max)))
            }
            Kind::Toggle => set(json!(!on(values, &field.key))),
            Kind::Choice { listed: true, .. } if by == 0 => Asked::List(field.key.clone()),
            Kind::Choice { options, .. } if !options.is_empty() => {
                let now = word(values, &field.key);
                let at = options.iter().position(|option| option.value == now);
                let len = options.len() as isize;
                let next = match at {
                    Some(at) => (at as isize + if by == 0 { 1 } else { by }).rem_euclid(len),
                    None => 0,
                };
                set(json!(options[next as usize].value))
            }
            Kind::Color | Kind::Text { .. } if by == 0 => {
                let now = word(values, &field.key).to_owned();
                let max = match field.kind {
                    Kind::Text { max } => Some(max),
                    _ => None,
                };
                self.editing = Some((field.key.clone(), LineInput::selected(&now), max));
                Asked::Nothing
            }
            Kind::Action if by == 0 => Asked::Do(field.key.clone()),
            _ => Asked::Nothing,
        }
    }

    pub fn draw(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        tabs: &[Tab],
        values: &Map<String, Value>,
        palettes: &[String],
    ) {
        if area.height < 2 || tabs.is_empty() {
            return;
        }
        self.tab = self.tab.min(tabs.len() - 1);
        let accent = theme::accent();
        let mut strip = Vec::new();
        for (n, tab) in tabs.iter().enumerate() {
            let style = match n == self.tab {
                true => Style::new()
                    .fg(accent)
                    .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
                false => Style::new().fg(MUTED),
            };
            if n > 0 {
                strip.push(Span::styled(" · ", Style::new().fg(MUTED)));
            }
            strip.push(Span::styled(tab.title.clone(), style));
        }
        frame.render_widget(Line::from(strip), Rect { height: 1, ..area });
        let body = Rect {
            y: area.y + 2,
            height: area.height.saturating_sub(2),
            ..area
        };
        let tab = &tabs[self.tab];
        let rows = rows(tab, values);
        let takes = Panel::takes(&rows);
        if let Some(&first) = takes.iter().find(|&&n| n >= self.row).or(takes.last()) {
            self.row = first;
        }
        let room = usize::from(body.height);
        // The cursor's row in sight, with its section's title when there's room.
        if self.row < self.scroll + 1 {
            self.scroll = self.row.saturating_sub(1);
        } else if self.row >= self.scroll + room {
            self.scroll = self.row + 1 - room;
        }
        let width = usize::from(body.width);
        let label_width = (width / 3).clamp(10, 22);
        let mut lines = Vec::new();
        for (n, row) in rows.iter().enumerate().skip(self.scroll).take(room) {
            let chosen = n == self.row && !takes.is_empty();
            lines.push(self.line(row, chosen, values, palettes, width, label_width, accent));
        }
        frame.render_widget(Paragraph::new(lines), body);
        if let Some((key, input, _)) = &mut self.editing
            && let Some(at) = rows
                .iter()
                .position(|row| matches!(row, Row::Field(_, f) if &f.key == key))
            && at >= self.scroll
            && at < self.scroll + room
        {
            let x = body.x + 2 + label_width as u16;
            let line = Rect {
                x,
                y: body.y + (at - self.scroll) as u16,
                width: body.width.saturating_sub(x - body.x),
                height: 1,
            };
            frame.render_widget(ratatui::widgets::Clear, line);
            input.draw(frame, line);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn line(
        &self,
        row: &Row,
        chosen: bool,
        values: &Map<String, Value>,
        palettes: &[String],
        width: usize,
        label_width: usize,
        accent: Color,
    ) -> Line<'static> {
        let mark = Span::styled(if chosen { "› " } else { "  " }, Style::new().fg(accent));
        let bold = |style: Style| match chosen {
            true => style.add_modifier(Modifier::BOLD),
            false => style,
        };
        let label = |text: &str| {
            let mut text = text.to_owned();
            while text.width() > label_width.saturating_sub(1) {
                text.pop();
            }
            Span::styled(format!("{text:<label_width$}"), bold(Style::new()))
        };
        match row {
            Row::Title(section) => {
                let mut hints = Vec::new();
                if section.fields.iter().any(|field| field.random) {
                    hints.push("r ⟳".to_owned());
                }
                if let Some(link) = section.fields.iter().find_map(|field| field.link.as_ref()) {
                    let state = if on(values, &linked(link)) {
                        "linked"
                    } else {
                        "unlinked"
                    };
                    hints.push(format!("l {state}"));
                }
                let hints = hints.join("  ");
                let title = section.title.clone();
                let gap = width.saturating_sub(title.width() + hints.width()).max(1);
                Line::from(vec![
                    Span::styled(title, Style::new().fg(accent).add_modifier(Modifier::BOLD)),
                    Span::raw(" ".repeat(gap)),
                    Span::styled(hints, Style::new().fg(MUTED)),
                ])
            }
            Row::Palette(_) => {
                let name = palettes
                    .get(self.palette % palettes.len().max(1))
                    .cloned()
                    .unwrap_or_default();
                Line::from(vec![
                    mark,
                    label("Quick palette"),
                    Span::styled(format!("‹ {name} ›"), bold(Style::new())),
                    Span::styled("  ↵ apply", Style::new().fg(MUTED)),
                ])
            }
            Row::Field(_, field) => {
                let room = width.saturating_sub(label_width + 2);
                let shown_label = match (
                    &field.link,
                    on(values, &linked(field.link.as_deref().unwrap_or(""))),
                ) {
                    (Some(_), true) => field.label.trim_end_matches(" X").to_owned(),
                    _ => field.label.clone(),
                };
                let mut spans = vec![mark];
                if !matches!(field.kind, Kind::Action) {
                    spans.push(label(&shown_label));
                }
                spans.extend(control(field, values, room, chosen, accent));
                Line::from(spans)
            }
        }
    }
}

/// How a field's value shows, in `room` cells.
fn control(
    field: &Field,
    values: &Map<String, Value>,
    room: usize,
    chosen: bool,
    accent: Color,
) -> Vec<Span<'static>> {
    let bold = |style: Style| match chosen {
        true => style.add_modifier(Modifier::BOLD),
        false => style,
    };
    match &field.kind {
        Kind::Range {
            min,
            max,
            step,
            unit,
        } => {
            let now = number(values, &field.key);
            let shown = format!(" {:.*}{unit}", decimals(*step), now);
            let bar = room.saturating_sub(shown.width() + 1).clamp(4, 40);
            let part = if max > min {
                ((now - min) / (max - min)).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let knob = ((bar - 1) as f64 * part).round() as usize;
            vec![
                Span::styled("━".repeat(knob), Style::new().fg(accent)),
                Span::styled("●", bold(Style::new().fg(accent))),
                Span::styled("─".repeat(bar - 1 - knob), Style::new().fg(MUTED)),
                Span::styled(shown, bold(Style::new())),
            ]
        }
        Kind::Toggle => match on(values, &field.key) {
            true => vec![Span::styled("● On", bold(Style::new().fg(accent)))],
            false => vec![Span::styled("○ Off", bold(Style::new().fg(MUTED)))],
        },
        Kind::Choice { options, listed } => {
            let now = word(values, &field.key);
            let option = options.iter().find(|option| option.value == now);
            let mut spans: Vec<Span> = option
                .map(|option| {
                    option
                        .colors
                        .iter()
                        .map(|c| Span::styled("●", Style::new().fg(hex(c))))
                        .collect()
                })
                .unwrap_or_default();
            if !spans.is_empty() {
                spans.push(Span::raw(" "));
            }
            // One its owner lists but the schema doesn't: by the name the owner gives it.
            let named = word(values, &format!("{}Label", field.key));
            let named = if named.is_empty() { now } else { named };
            let label = option.map_or(named.to_owned(), |option| option.label.clone());
            spans.push(Span::styled(format!("‹ {label} ›"), bold(Style::new())));
            if *listed && chosen {
                spans.push(Span::styled("  ↵ all", Style::new().fg(MUTED)));
            }
            spans
        }
        Kind::Color => {
            let now = word(values, &field.key).to_owned();
            vec![
                Span::styled("██", Style::new().fg(hex(&now))),
                Span::styled(format!(" {now}"), bold(Style::new())),
            ]
        }
        Kind::Text { .. } => vec![Span::styled(
            word(values, &field.key).to_owned(),
            bold(Style::new()),
        )],
        Kind::Action => vec![Span::styled(
            format!("[ {} ]", field.label),
            bold(Style::new().fg(accent)),
        )],
    }
}

/// Sections from a schema's JSON: `[{title, palettes, fields: [{key, label, kind, …}]}]`.
pub fn sections(json: &Value) -> Vec<Section> {
    let all = json.as_array().into_iter().flatten();
    all.map(|section| Section {
        title: section["title"].as_str().unwrap_or_default().to_owned(),
        palettes: section["palettes"].as_bool().unwrap_or(false),
        fields: (section["fields"].as_array().into_iter().flatten())
            .filter_map(field)
            .collect(),
    })
    .collect()
}

fn field(json: &Value) -> Option<Field> {
    let text = |key: &str| json[key].as_str().unwrap_or_default().to_owned();
    let kind = match json["kind"].as_str()? {
        "range" => Kind::Range {
            min: json["min"].as_f64()?,
            max: json["max"].as_f64()?,
            step: json["step"].as_f64().filter(|step| *step > 0.0)?,
            unit: text("unit"),
        },
        "toggle" => Kind::Toggle,
        "choice" => Kind::Choice {
            options: (json["options"].as_array().into_iter().flatten())
                .filter_map(|option| {
                    Some(Choice {
                        value: option[0].as_str()?.to_owned(),
                        label: option[1].as_str()?.to_owned(),
                        colors: Vec::new(),
                    })
                })
                .collect(),
            listed: json["listed"].as_bool().unwrap_or(false),
        },
        "color" => Kind::Color,
        "text" => Kind::Text {
            max: json["max"].as_u64().unwrap_or(40) as usize,
        },
        "action" => Kind::Action,
        _ => return None,
    };
    Some(Field {
        key: json["key"].as_str()?.to_owned(),
        label: text("label"),
        kind,
        link: json["link"].as_str().map(str::to_owned),
        random: json["random"].as_bool().unwrap_or(true)
            && !matches!(json["kind"].as_str(), Some("text" | "action")),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn tabs() -> Vec<Tab> {
        let schema = json!([
            {"title": "Spikes", "palettes": false, "fields": [
                {"key": "spikesX", "label": "Spikes X", "kind": "range", "min": 0, "max": 8, "step": 0.05, "value": 3.1, "link": "spikes"},
                {"key": "spikesY", "label": "Spikes Y", "kind": "range", "min": 0, "max": 8, "step": 0.05, "value": 3.6, "link": "spikes"},
                {"key": "spikesZ", "label": "Spikes Z", "kind": "range", "min": 0, "max": 8, "step": 0.05, "value": 2.8, "link": "spikes"}
            ]},
            {"title": "Material", "palettes": true, "fields": [
                {"key": "wireframe", "label": "Wireframe", "kind": "toggle", "value": false},
                {"key": "skin", "label": "Skin", "kind": "choice", "options": [["radial", "Radial"], ["banded", "Banded"]], "value": "radial"},
                {"key": "title", "label": "Title", "kind": "text", "max": 24, "value": "KWAMI"},
                {"key": "broken", "kind": "nothing"}
            ]}
        ]);
        vec![Tab {
            title: "Avatar".into(),
            sections: sections(&schema),
        }]
    }

    #[test]
    fn keys_move_along_the_rows_and_change_what_s_under_the_cursor() {
        let tabs = tabs();
        assert_eq!(
            tabs[0].sections[1].fields.len(),
            3,
            "a field of no kind it knows is left out"
        );
        let mut values: Map<String, Value> = serde_json::from_value(json!({
            "spikesX": 3.1, "spikesY": 3.6, "spikesZ": 2.8, "wireframe": false, "skin": "radial", "title": "KWAMI",
        }))
        .unwrap();
        let mut panel = Panel::default();
        let palettes = ["triadic".to_owned(), "ocean".to_owned()];
        let press = |panel: &mut Panel, values: &Map<String, Value>, code| {
            panel.on_key(key(code), &tabs, values, &palettes)
        };
        assert_eq!(
            press(&mut panel, &values, KeyCode::Right),
            Asked::Set(vec![("spikesX".into(), json!(3.15))])
        );
        // Linked, the X moves all three, and Y and Z aren't shown.
        assert_eq!(
            press(&mut panel, &values, KeyCode::Char('l')),
            Asked::Set(vec![("spikesLinked".into(), json!(true))])
        );
        values.insert("spikesLinked".into(), json!(true));
        let Asked::Set(set) = press(&mut panel, &values, KeyCode::Left) else {
            panic!("no change")
        };
        assert_eq!(
            set.iter().map(|(key, _)| key.as_str()).collect::<Vec<_>>(),
            ["spikesX", "spikesY", "spikesZ"]
        );
        assert_eq!(press(&mut panel, &values, KeyCode::Down), Asked::Nothing);
        assert_eq!(
            press(&mut panel, &values, KeyCode::Enter),
            Asked::Set(vec![("wireframe".into(), json!(true))])
        );
        press(&mut panel, &values, KeyCode::Down);
        assert_eq!(
            press(&mut panel, &values, KeyCode::Right),
            Asked::Set(vec![("skin".into(), json!("banded"))])
        );
        assert_eq!(
            press(&mut panel, &values, KeyCode::Char('r')),
            Asked::Random(Some("Material".into()))
        );
        press(&mut panel, &values, KeyCode::Down);
        press(&mut panel, &values, KeyCode::Enter);
        assert!(panel.editing());
        press(&mut panel, &values, KeyCode::Char('Q'));
        assert_eq!(
            press(&mut panel, &values, KeyCode::Enter),
            Asked::Set(vec![("title".into(), json!("Q"))])
        );
        press(&mut panel, &values, KeyCode::Down);
        press(&mut panel, &values, KeyCode::Right);
        assert_eq!(
            press(&mut panel, &values, KeyCode::Enter),
            Asked::Palette("ocean".into(), "Material".into())
        );
        assert_eq!(press(&mut panel, &values, KeyCode::Esc), Asked::Close);
    }

    #[test]
    fn a_range_keeps_within_its_bounds_and_to_its_step() {
        assert_eq!(decimals(0.005), 3);
        assert_eq!(color("#F06").as_deref(), Some("#ff0066"));
        assert_eq!(color("00ff66").as_deref(), Some("#00ff66"));
        assert_eq!(color("#ff00"), None);
        assert_eq!(color("nothing"), None);
        assert_eq!(decimals(1.0), 0);
        let tabs = tabs();
        let values: Map<String, Value> = serde_json::from_value(json!({"spikesX": 7.98})).unwrap();
        let mut panel = Panel::default();
        let shift = KeyEvent::new(KeyCode::Right, KeyModifiers::SHIFT);
        assert_eq!(
            panel.on_key(shift, &tabs, &values, &[]),
            Asked::Set(vec![("spikesX".into(), json!(8.0))])
        );
    }
}
