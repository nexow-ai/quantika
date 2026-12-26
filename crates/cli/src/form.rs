//! The form for a backtest, a sweep, a Monte Carlo, a live run or a new account: a field for each
//! part of its command line. It builds the words `quantika-cli backtest`, `sweep`, `mc`, `live` and
//! `account open` take and checks them with the same parser, so a mistake shows under the field
//! it's in, and the form stays open.

use std::iter;

use crossterm::event::{KeyCode, KeyEvent};
use quantika_broker::{CURRENCIES, opening_cash};
use quantika_core::Interval;
use quantika_data::Catalog;
use quantika_run::account;
use quantika_run::project::Info;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::commands;
use crate::modal::{LineInput, draw_frame, popup_block};
use crate::theme::{self, FALL, MUTED};
use crate::ui::TabHits;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Backtest,
    /// A backtest whose parameters take many values each.
    Sweep,
    /// A backtest whose trades are drawn at random.
    MonteCarlo,
    Live,
    /// An account of virtual money to open.
    Account,
}

/// What a field gives the command line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    /// The first word.
    Strategy,
    /// A new account's name, whole, after the command that opens it.
    Name,
    /// The option, then the field's text.
    Option(&'static str),
    /// The option, when the field says yes.
    Switch(&'static str),
    /// `name=value`, unless it's the default.
    Param(&'static str, f64),
    /// A live run's `--paper`, `--mainnet` or `--account NAME`, or none, for the venue's test
    /// account: a testnet, or a paper or practice account.
    Mode,
    /// Any other words, as typed.
    Rest,
}

const YES_NO: [&str; 2] = ["no", "yes"];

pub struct Field {
    pub label: &'static str,
    pub part: Part,
    pub input: LineInput,
    /// What a choice can be, which ←/→ go through. Empty for text.
    pub choices: Vec<String>,
    /// Shown while it's empty: an example, or what empty means.
    pub hint: &'static str,
    /// Folded under More options.
    more: bool,
}

impl Field {
    pub fn text(label: &'static str, part: Part, hint: &'static str) -> Field {
        Field {
            label,
            part,
            input: LineInput::new(""),
            choices: Vec::new(),
            hint,
            more: false,
        }
    }

    pub fn choice(label: &'static str, part: Part, choices: Vec<&'static str>) -> Field {
        Field {
            input: LineInput::new(choices[0]),
            choices: choices.into_iter().map(str::to_owned).collect(),
            ..Field::text(label, part, "")
        }
    }

    fn more(self) -> Field {
        Field { more: true, ..self }
    }

    pub fn value(&self) -> &str {
        self.input.text().trim()
    }

    pub fn set(&mut self, text: &str) {
        self.input = LineInput::new(text);
    }

    /// Edits its text, or picks another of its choices: the next, the one before, or the one that
    /// starts with a letter.
    pub fn on_key(&mut self, key: KeyEvent) {
        if self.choices.is_empty() {
            self.input.edit_key(key);
            return;
        }
        let count = self.choices.len();
        let now = (self.choices.iter()).position(|one| *one == self.value());
        let after = |step: usize| Some((now.unwrap_or(0) + step) % count);
        let at = match key.code {
            KeyCode::Left => after(count - 1),
            KeyCode::Right | KeyCode::Char(' ') => after(1),
            KeyCode::Char(c) => (1..=count)
                .filter_map(after)
                .find(|at| self.choices[*at].starts_with(c)),
            _ => None,
        };
        if let Some(at) = at {
            self.input = LineInput::new(&self.choices[at]);
        }
    }

    /// Whether it can be `value`: any text, or one of its choices.
    pub fn can_be(&self, value: &str) -> bool {
        self.choices.is_empty() || self.choices.iter().any(|one| one == value)
    }

    /// Draws its value on `area`, or its hint while it's empty.
    pub fn draw(&self, frame: &mut Frame, area: Rect, focused: bool) {
        let value = match (focused, self.choices.is_empty()) {
            (true, true) => return self.input.draw(frame, area),
            (true, false) => Paragraph::new(format!("‹ {} ›", self.value())),
            (false, _) if self.value().is_empty() => {
                Paragraph::new(self.hint).style(Style::new().fg(MUTED))
            }
            (false, _) => Paragraph::new(self.input.text()),
        };
        frame.render_widget(value, area);
    }

    /// What names this field in the parser's errors.
    fn named_by(&self) -> Option<String> {
        match self.part {
            Part::Option(flag) | Part::Switch(flag) => Some(flag.to_owned()),
            Part::Param(name, _) => Some(format!("{name}=")),
            Part::Strategy | Part::Name | Part::Mode | Part::Rest => None,
        }
    }
}

/// What a live run's mode in an account of virtual money starts with, before its name.
const ACCOUNT: &str = "Account ";

/// A row of the form: a field, or the one that folds and unfolds the rest.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Row {
    Field(usize),
    More,
}

/// What a key did to the form.
#[derive(Debug, PartialEq)]
pub enum Outcome {
    None,
    Cancel,
    Submit,
}

pub struct Form {
    pub kind: Kind,
    /// The strategies to choose from.
    strategies: Vec<Info>,
    /// The names of the accounts there are, which a new one can't have.
    taken: Vec<String>,
    /// The names and the numbers of those a live run can trade in.
    accounts: Vec<(String, String)>,
    fields: Vec<Field>,
    /// The row with the focus, an index into `rows()`.
    focus: usize,
    more: bool,
    /// The parser's error, and the field it names, if it names one.
    error: Option<(Option<usize>, String)>,
}

impl Form {
    /// The form for `kind`, filled in from `spec`, the words after `backtest`, `sweep`, `mc` or `live`,
    /// to choose from `strategies`, of which there is at least one. What it has no field for goes
    /// in Other. A sweep of a backtest's words tries values around its parameters'.
    pub fn new(kind: Kind, spec: &str, strategies: Vec<Info>) -> Form {
        let words: Vec<&str> = spec.split_whitespace().collect();
        let strategy = (strategies.iter().copied())
            .find(|info| words.first() == Some(&info.name))
            .unwrap_or(strategies[0]);
        let mut interval = Field::choice(
            "Interval",
            Part::Option("--interval"),
            Interval::ALL.iter().map(|i| i.name()).collect(),
        );
        interval.set(match kind {
            Kind::Backtest | Kind::Sweep | Kind::MonteCarlo => "1d",
            Kind::Live => "1m",
            Kind::Account => unreachable!("Form::account makes its own"),
        });
        let mut fields = vec![
            Field::choice(
                "Strategy",
                Part::Strategy,
                strategies.iter().map(|info| info.name).collect(),
            ),
            Field::text(
                "Symbols",
                Part::Option("--symbols"),
                "SPY,QQQ or binance:BTCUSDT",
            ),
            interval,
        ];
        if kind == Kind::Live {
            let modes = vec!["Test account", "Simulator", "Mainnet"];
            fields.push(Field::choice("Mode", Part::Mode, modes));
        }
        fields.push(Field::text("From", Part::Option("--from"), "YYYY-MM-DD"));
        if kind != Kind::Live {
            fields.push(Field::text(
                "To",
                Part::Option("--to"),
                "YYYY-MM-DD, or the last bar",
            ));
        }
        if kind == Kind::MonteCarlo {
            let paths = Field::text("Times drawn", Part::Option("--paths"), "10000");
            fields.push(paths);
        }
        fields.extend([
            Field::text("Cash", Part::Option("--cash"), "100000").more(),
            Field::text("Fees, bps", Part::Option("--fee-bps"), "0").more(),
            Field::text("Slippage, ticks", Part::Option("--slippage"), "0").more(),
            Field::text("Leverage", Part::Option("--leverage"), "1").more(),
            Field::choice("Short", Part::Switch("--short"), YES_NO.to_vec()).more(),
            Field::choice("Fractional", Part::Switch("--fractional"), YES_NO.to_vec()).more(),
            Field::text("Budget", Part::Option("--budget"), "all of the equity").more(),
            Field::text("Max drawdown", Part::Option("--max-drawdown"), "none").more(),
        ]);
        if matches!(kind, Kind::Backtest | Kind::MonteCarlo) {
            fields.extend([
                Field::choice("Ticks", Part::Switch("--ticks"), YES_NO.to_vec()).more(),
                Field::text("Latency, ms", Part::Option("--latency-ms"), "0").more(),
            ]);
        }
        fields.push(Field::text("Other", Part::Rest, "--base USD --fee-unit 0.01 …").more());
        let mut form = Form {
            kind,
            strategies,
            taken: Vec::new(),
            accounts: Vec::new(),
            fields,
            focus: 0,
            more: false,
            error: None,
        };
        form.pick_strategy(strategy);
        form.fill(words.get(1..).unwrap_or_default());
        if kind == Kind::Sweep {
            form.sweep(&words);
        }
        // Something under More options was given: show them.
        form.more = (form.fields.iter()).any(|f| f.more && !matches!(f.value(), "" | "no"));
        form
    }

    /// It with `accounts`, their names and numbers, for a live run to trade in.
    pub fn trading_in(mut self, accounts: Vec<(String, String)>) -> Form {
        if let Some(mode) = self.fields.iter_mut().find(|one| one.part == Part::Mode) {
            let named = |name: &String| format!("{ACCOUNT}{name}");
            let given = mode.value().strip_prefix(ACCOUNT).map(str::to_owned);
            if let Some((name, _)) = accounts.iter().find(|(_, one)| Some(one) == given.as_ref()) {
                mode.set(&named(name));
            }
            mode.choices
                .extend(accounts.iter().map(|(name, _)| named(name)));
        }
        Form { accounts, ..self }
    }

    /// The form for a new account, all filled in: in the currency of where this computer is set to,
    /// and by a name that isn't one of those `taken`.
    pub fn account(taken: Vec<String>) -> Form {
        let free = |name: &String| !taken.iter().any(|one| one.eq_ignore_ascii_case(name));
        let more = (2..).map(|count| format!("Main {count}"));
        let name = iter::once("Main".to_owned()).chain(more).find(free);
        let home = account::home_currency();
        let mut fields = vec![
            Field::text("Name", Part::Name, "what to call it"),
            Field::choice("Currency", Part::Option("--currency"), CURRENCIES.to_vec()),
            Field::text("Starting cash", Part::Option("--cash"), "100000"),
            Field::choice(
                "Kind",
                Part::Option("--kind"),
                vec!["margin", "cash", "challenge"],
            ),
            Field::text(
                "Starts",
                Part::Option("--from"),
                "now, or 2020-02-03 to trade the past",
            ),
        ];
        fields[0].set(&name.unwrap_or_default());
        fields[1].set(home);
        fields[2].set(&opening_cash(home).to_string());
        Form {
            kind: Kind::Account,
            strategies: Vec::new(),
            taken,
            accounts: Vec::new(),
            fields,
            focus: 0,
            more: false,
            error: None,
        }
    }

    /// Takes `strategies` in place of those it had, once the project's are built and their
    /// parameters known. What was filled in stays.
    pub fn learn(&mut self, strategies: Vec<Info>) {
        if strategies == self.strategies || self.kind == Kind::Account {
            return;
        }
        let part = |form: &Form| match form.rows().get(form.focus) {
            Some(Row::Field(at)) => Some(form.fields[*at].part),
            _ => None,
        };
        let form = Form::new(self.kind, &self.words().join(" "), strategies);
        let mut form = form.trading_in(self.accounts.clone());
        // A sweep's as typed, for one value to stay one.
        let same = self.fields[0].value() == form.fields[0].value();
        for field in self.fields.iter().filter(|_| same) {
            if let Part::Param(name, _) = field.part {
                let named = |f: &&mut Field| matches!(f.part, Part::Param(n, _) if n == name);
                if let Some(now) = form.fields.iter_mut().find(named) {
                    now.set(field.value());
                }
            }
        }
        form.more |= self.more;
        let on = part(self);
        let rows = form.rows();
        form.focus = (rows.iter())
            .position(|row| match row {
                Row::Field(at) => Some(form.fields[*at].part) == on,
                Row::More => on.is_none(),
            })
            .unwrap_or(0);
        *self = form;
    }

    fn strategy(&self, name: &str) -> Option<Info> {
        self.strategies.iter().copied().find(|i| i.name == name)
    }

    /// Puts `words` in their fields, and the rest in Other.
    fn fill(&mut self, words: &[&str]) {
        let mut rest = Vec::new();
        let mut words = words.iter().copied().peekable();
        while let Some(word) = words.next() {
            let at = self.fields.iter().position(|field| match field.part {
                Part::Option(flag) | Part::Switch(flag) => flag == word,
                Part::Param(name, _) => word.split_once('=').is_some_and(|(n, _)| n == name),
                _ => false,
            });
            match at.map(|at| (at, self.fields[at].part)) {
                Some((at, Part::Option(_))) => {
                    let value = words.next().unwrap_or_default();
                    let field = &mut self.fields[at];
                    // A choice keeps one it knows.
                    if field.can_be(value) {
                        field.set(value);
                    }
                }
                Some((at, Part::Switch(_))) => self.fields[at].set("yes"),
                Some((at, _)) => self.fields[at].set(word.split_once('=').unwrap_or_default().1),
                None if word == "--paper" => self.set(Part::Mode, "Simulator"),
                None if word == "--mainnet" => self.set(Part::Mode, "Mainnet"),
                None if word == "--account" => {
                    let name = words.next().unwrap_or_default();
                    self.set(Part::Mode, &format!("{ACCOUNT}{name}"));
                }
                None => {
                    rest.push(word);
                    // An option the form has no field for, and its value.
                    if word.starts_with("--")
                        && let Some(value) = words.next_if(|next| !next.starts_with("--"))
                    {
                        rest.push(value);
                    }
                }
            }
        }
        self.set(Part::Rest, &rest.join(" "));
    }

    /// Has each parameter try some values, unless `words` are a sweep's, which say which.
    fn sweep(&mut self, words: &[&str]) {
        let mut rest: Vec<&str> = Vec::new();
        let mut other = (self.fields.iter())
            .find(|field| field.part == Part::Rest)
            .map_or("", Field::value)
            .split_whitespace();
        // It replays bars, not ticks.
        while let Some(word) = other.next() {
            match word {
                "--ticks" => {}
                "--latency-ms" => drop(other.next()),
                word => rest.push(word),
            }
        }
        let rest = rest.join(" ");
        self.set(Part::Rest, &rest);
        let many = |word: &&str| word.contains('=') && (word.contains(',') || word.contains(".."));
        if !words.iter().any(many) {
            self.spread();
        }
    }

    /// Has each parameter try values around the one it has.
    fn spread(&mut self) {
        // The agent pays for each new call it makes, so how many is left to say.
        if self.fields[0].value() == "agent" {
            return;
        }
        for field in &mut self.fields {
            if let Part::Param(..) = field.part
                && let Ok(value) = field.value().parse()
            {
                field.set(&around(value));
            }
        }
    }

    /// How many backtests a sweep is, once its values are right.
    fn count(&self) -> Option<usize> {
        let words = self.words();
        (self.kind == Kind::Sweep)
            .then(|| commands::sweep_spec(&words).ok().map(|(_, count)| count))
            .flatten()
    }

    fn set(&mut self, part: Part, text: &str) {
        if let Some(field) = self.fields.iter_mut().find(|field| field.part == part) {
            field.set(text);
        }
    }

    /// Picks `strategy`, with a field for each of its parameters, at its default.
    fn pick_strategy(&mut self, strategy: Info) {
        self.set(Part::Strategy, strategy.name);
        self.fields
            .retain(|field| !matches!(field.part, Part::Param(..)));
        let at = (self.fields.iter().position(|field| field.more)).unwrap_or(self.fields.len());
        let params = strategy.params.iter().map(|&(name, default)| {
            let mut field = Field::text(name, Part::Param(name, default), "");
            field.set(&default.to_string());
            field
        });
        self.fields.splice(at..at, params);
    }

    /// The rows shown: the fields, the More row, and the fields under it when unfolded.
    fn rows(&self) -> Vec<Row> {
        let shown = |more: bool| {
            (self.fields.iter().enumerate())
                .filter(move |(_, field)| field.more == more)
                .map(|(at, _)| Row::Field(at))
        };
        let mut rows: Vec<Row> = shown(false).collect();
        if self.kind != Kind::Account {
            rows.push(Row::More);
        }
        if self.more {
            rows.extend(shown(true));
        }
        rows
    }

    /// The command line's words, from the strategy on.
    pub fn words(&self) -> Vec<String> {
        let mut words = Vec::new();
        for field in &self.fields {
            let value = field.value();
            match field.part {
                Part::Strategy => words.push(value.to_owned()),
                Part::Name => {
                    words.extend(["account", "open", value].map(str::to_owned));
                }
                Part::Option(flag) if !value.is_empty() => {
                    words.extend([flag.to_owned(), value.replace(' ', "")])
                }
                Part::Switch(flag) if value == "yes" => words.push(flag.to_owned()),
                Part::Param(name, default) if !value.is_empty() && value.parse() != Ok(default) => {
                    words.push(format!("{name}={}", value.replace(' ', "")))
                }
                Part::Mode if value == "Simulator" => words.push("--paper".to_owned()),
                Part::Mode if value == "Mainnet" => words.push("--mainnet".to_owned()),
                Part::Mode if value.starts_with(ACCOUNT) => {
                    let name = &value[ACCOUNT.len()..];
                    // Words are told apart by the spaces between them, and a number has none.
                    let known = self.accounts.iter().find(|(one, _)| one == name);
                    let known = known
                        .filter(|_| name.contains(' '))
                        .map(|(_, number)| number);
                    let name = known.map_or(name, String::as_str);
                    words.extend(["--account".to_owned(), name.to_owned()]);
                }
                Part::Rest => words.extend(value.split_whitespace().map(str::to_owned)),
                _ => {}
            }
        }
        words
    }

    /// The words, if the parser takes them and, for a backtest, the catalog has the symbols'
    /// bars. Otherwise the error goes under the field it names, which gets the focus.
    pub fn check(&mut self, catalog: &Catalog) -> Option<Vec<String>> {
        let words = self.words();
        let stored = |spec: commands::Spec| {
            let found = commands::instruments(catalog, &spec.symbols, spec.interval);
            found.map(drop).map_err(|err| {
                // The command to fetch them is for the command line: here it's Data's n.
                let (missing, _) = err.split_once(": quantika-cli").unwrap_or((&err, ""));
                format!("{missing}: fetch them in Data (n)")
            })
        };
        let checked = match self.kind {
            Kind::Backtest => commands::parse_spec(&words).and_then(stored),
            Kind::Sweep => commands::sweep_spec(&words).and_then(|(spec, _)| stored(spec)),
            Kind::MonteCarlo => commands::mc_spec(&words).and_then(|(spec, _)| stored(spec)),
            Kind::Live => commands::live_spec(&words).map(drop),
            Kind::Account => account::opening(&words[2..]).and_then(|asked| {
                let name = &asked.name;
                match self.taken.iter().any(|one| one.eq_ignore_ascii_case(name)) {
                    true => Err(format!("there's an account called {name} already")),
                    false => Ok(()),
                }
            }),
        };
        let Err(err) = checked else {
            return Some(words);
        };
        let part = |part| self.fields.iter().position(|field| field.part == part);
        let named = match self.kind {
            // Its choices can't be wrong, and a wrong name says so.
            Kind::Account if err.contains("name") || err.contains("called") => part(Part::Name),
            Kind::Account if err.contains("--from") => part(Part::Option("--from")),
            Kind::Account => part(Part::Option("--cash")),
            _ if err.contains(" bars of ") => part(Part::Option("--symbols")),
            _ => (self.fields.iter())
                .position(|f| f.named_by().is_some_and(|name| err.contains(&name))),
        };
        if let Some(at) = named {
            self.more |= self.fields[at].more;
            if let Some(row) = self.rows().iter().position(|row| *row == Row::Field(at)) {
                self.focus = row;
            }
        }
        self.error = Some((named, err));
        None
    }

    pub fn on_key(&mut self, key: KeyEvent) -> Outcome {
        let rows = self.rows();
        let row = rows[self.focus.min(rows.len() - 1)];
        match key.code {
            KeyCode::Esc => return Outcome::Cancel,
            KeyCode::Enter if row == Row::More => self.more = !self.more,
            KeyCode::Enter => return Outcome::Submit,
            KeyCode::Tab | KeyCode::Down => self.focus = (self.focus + 1) % rows.len(),
            KeyCode::BackTab | KeyCode::Up => {
                self.focus = (self.focus + rows.len() - 1) % rows.len()
            }
            _ => {
                let Row::Field(at) = row else {
                    return Outcome::None;
                };
                let field = &mut self.fields[at];
                let was = field.value().to_owned();
                field.on_key(key);
                let (part, next) = (field.part, field.value().to_owned());
                if next == was {
                    return Outcome::None;
                }
                // A round figure of its own for each currency, unless one was typed.
                if part == Part::Option("--currency")
                    && let Some(cash) =
                        (self.fields.iter_mut()).find(|field| field.part == Part::Option("--cash"))
                    && cash.value() == opening_cash(&was).to_string()
                {
                    cash.set(&opening_cash(&next).to_string());
                    return Outcome::None;
                }
                if part == Part::Strategy
                    && let Some(strategy) = self.strategy(&next)
                {
                    self.pick_strategy(strategy);
                    if self.kind == Kind::Sweep {
                        self.spread();
                    }
                }
            }
        }
        Outcome::None
    }

    /// Pasted text, into the field with the focus if it takes text.
    pub fn paste(&mut self, text: &str) {
        if let Some(Row::Field(at)) = self.rows().get(self.focus).copied()
            && self.fields[at].choices.is_empty()
        {
            self.fields[at].input.insert(text);
        }
    }

    /// A click on row `row`, as `draw` returns them: the focus goes there, and More options
    /// fold or unfold.
    pub fn click(&mut self, row: usize) {
        if self.rows().get(row) == Some(&Row::More) {
            self.more = !self.more;
        }
        self.focus = row;
    }
}

/// Values to try around `value`: from half of it to twice it, whole if it is.
fn around(value: f64) -> String {
    let whole = value.fract() == 0.0;
    let mut values: Vec<f64> = ([0.5, 0.75, 1.0, 1.5, 2.0].into_iter())
        .map(|times| match whole {
            true => (value * times).round(),
            false => (value * times * 1e9).round() / 1e9,
        })
        .collect();
    values.sort_by(f64::total_cmp);
    values.dedup();
    let values: Vec<String> = values.iter().map(f64::to_string).collect();
    values.join(",")
}

/// How wide the labels are.
const LABEL: u16 = 19;

/// Draws `form` in the middle of the screen. Returns where it is and where each row is.
pub fn draw(frame: &mut Frame, form: &Form) -> (Rect, TabHits) {
    let screen = frame.area();
    let rows = form.rows();
    // The line about the strategy or the kind, and the error's line, or its blank line and line.
    let extra = 1 + 2 * u16::from(form.error.is_some());
    let height = (rows.len() as u16 + 2 + extra).min(screen.height);
    let width = 90.min(screen.width);
    let area = Rect {
        x: screen.x + (screen.width - width) / 2,
        y: screen.y + (screen.height - height) / 3,
        width,
        height,
    };
    frame
        .buffer_mut()
        .set_style(screen, Style::new().add_modifier(Modifier::DIM));
    let (title, action) = match form.kind {
        Kind::Backtest => ("New backtest".to_owned(), "run"),
        Kind::Sweep => match form.count() {
            Some(count) => (format!("New sweep · {count} backtests"), "run"),
            None => ("New sweep".to_owned(), "run"),
        },
        Kind::MonteCarlo => ("New Monte Carlo".to_owned(), "run"),
        Kind::Live => ("Live run".to_owned(), "start"),
        Kind::Account => ("Open an account of virtual money".to_owned(), "open"),
    };
    let accent = Style::new()
        .fg(theme::accent())
        .add_modifier(Modifier::BOLD);
    let mut hints = vec![Span::raw(" ")];
    for (key, what) in [
        ("Tab", "next"),
        ("←→", "choose"),
        ("Enter", action),
        ("Esc", "cancel"),
    ] {
        hints.push(Span::styled(key, accent));
        hints.push(Span::raw(format!(" {what}  ")));
    }
    let block = popup_block(&title).title_bottom(Line::from(hints).right_aligned());
    let inner = block.inner(area);
    draw_frame(frame, block, area);

    let muted = Style::new().fg(MUTED);
    let failed = Style::new().fg(FALL);
    let mut hits = Vec::new();
    let mut y = inner.y;
    for (index, row) in rows.iter().enumerate() {
        if y >= inner.bottom() {
            break;
        }
        let line = Rect::new(inner.x, y, inner.width, 1);
        hits.push((index, line));
        let focused = index == form.focus;
        let marker = if focused { "› " } else { "  " };
        let style = if focused { accent } else { muted };
        let Row::Field(at) = *row else {
            let fold = if form.more {
                "▾ Fewer options"
            } else {
                "▸ More options"
            };
            frame.render_widget(Paragraph::new(format!("{marker}{fold}")).style(style), line);
            y += 1;
            continue;
        };
        let field = &form.fields[at];
        let label = Paragraph::new(format!("{marker}{}", field.label)).style(style);
        frame.render_widget(
            label,
            Rect {
                width: LABEL,
                ..line
            },
        );
        let value = Rect {
            x: line.x + LABEL,
            width: line.width.saturating_sub(LABEL),
            ..line
        };
        field.draw(frame, value, focused);
        let mut under = |text: String, style: Style| {
            if y + 1 < inner.bottom() {
                y += 1;
                frame.render_widget(Paragraph::new(text).style(style), Rect { y, ..value });
            }
        };
        if field.part == Part::Strategy {
            let about = form.strategy(field.value()).map_or("", |info| info.about);
            under(about.to_owned(), muted);
        }
        if field.part == Part::Option("--kind") {
            let about = match field.value() {
                "margin" => "Borrows to buy more, sells short and trades CFDs and currencies",
                "cash" => "Pays in full for what it buys, and never owes",
                _ => "Win by making 10%. Losing 5% in a day, or 10% in all, ends it",
            };
            under(about.to_owned(), muted);
        }
        if let Some((Some(named), err)) = &form.error
            && *named == at
        {
            under(format!("✗ {err}"), failed);
        }
        y += 1;
    }
    if let Some((None, err)) = &form.error
        && y + 1 < inner.bottom()
    {
        let text = Paragraph::new(format!("✗ {err}")).style(failed);
        frame.render_widget(text, Rect::new(inner.x + 2, y + 1, inner.width - 2, 1));
    }
    (area, TabHits(hits))
}

#[cfg(test)]
#[path = "../tests/unit/form.rs"]
mod tests;
