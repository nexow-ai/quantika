//! A project's screens: each is a layout of panes with a name, on the top row in the order the
//! user puts them. One is shown, and the others go on unseen, their programs running.
//!
//! `layout.json` and `quantika-cli app` call them dashboards, as they were before they had a row.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crossterm::event::MouseButton;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use serde_json::{Value, json};
use unicode_width::UnicodeWidthStr;

use super::{App, HOME_KEY, agents_mark, bare, tabs_and_plus};
use crate::examples::{self, HOME};
use crate::keymap::Popover;
use crate::layout::{PaneId, Tree};
use crate::modal::{Modal, Then};
use crate::panes::{Cmd, Pane, Program};
use crate::session;
use crate::theme::MUTED;

/// How many closed screens can be reopened.
const CLOSED: usize = 10;
/// After the names of what the list of screens can add, and its other lines.
const DESK: &str = "  · a desk to add";
const TEMPLATE: &str = "  · your template";
const EMPTY: &str = "+ An empty screen";
const IMPORT: &str = "↧ Open a screen's file";
/// What's said of what Home can't do.
pub(super) const STAYS: &str = "Home stays first in every project: + adds a screen of your own";

/// A screen not shown.
pub(super) enum Parked {
    /// As it was left, its panes' programs running.
    Left(Box<Left>),
    /// As the session saved it, or a desk is, until it's shown: its layout and focus.
    Saved(Value),
}

/// What [`App`] has of the screen it shows, kept as it was.
pub(super) struct Left {
    layout: Tree,
    panes: BTreeMap<PaneId, Pane>,
    focus: PaneId,
    recent: Vec<PaneId>,
    zoom: bool,
}

impl Left {
    /// Takes away the pane of the program `number`, which ended unseen.
    pub(super) fn forget(&mut self, number: u64) {
        let Some(id) = (self.panes.iter())
            .find(|(_, pane)| runs(pane, number))
            .map(|(&id, _)| id)
        else {
            return;
        };
        self.panes.remove(&id);
        match self.layout.close(id) {
            Some(nearest) => {
                self.recent.retain(|&pane| pane != id);
                if self.focus == id {
                    self.focus = nearest;
                }
            }
            None => drop(self.panes.insert(id, Pane::empty())),
        }
    }
}

/// Whether `pane` is the program `number`'s.
fn runs(pane: &Pane, number: u64) -> bool {
    pane.is::<Program>().is_some_and(|p| p.number == number)
}

/// A screen as a session saves it, `pane` giving what reopens each of its panes.
fn saved(layout: &Tree, focus: PaneId, pane: &mut dyn FnMut(PaneId) -> Value) -> Value {
    let at = layout.panes().iter().position(|&id| id == focus);
    json!({"layout": layout.save(pane), "focus": at})
}

impl App {
    /// The project's screens, by name, as the top row has them.
    pub(super) fn screens(&self) -> Vec<String> {
        let mut names: Vec<String> = self.parked.iter().map(|(name, _)| name.clone()).collect();
        names.insert(self.place, self.screen.clone());
        names
    }

    /// What Home asks for that it has no pane for, a chart or an order, goes to the Trade desk, on
    /// the market asked for: Home stays as it is, for every project.
    pub(super) fn on_trade_desk(&mut self, cmd: Cmd) {
        let (kind, symbol) = match &cmd {
            Cmd::Chart(symbol, ..) => ("chart", Some(symbol.clone())),
            _ => ("ticket", self.pane().view.market(&self.shared)),
        };
        if let Err(err) = self.show_screen("Trade", false) {
            return self.message = Some(err);
        }
        let mine = |(id, pane): (&PaneId, &Pane)| (pane.view.key() == kind).then_some(*id);
        let Some(id) = self.panes.iter().find_map(mine) else {
            // A Trade of the user's without one: it opens there.
            return match cmd {
                Cmd::Order => self.open_ticket(),
                cmd => self.run(cmd),
            };
        };
        self.set_focus(id);
        let Some(symbol) = symbol else {
            return;
        };
        let mut saved = self.panes[&id].saved(&self.shared);
        if saved["symbol"] != symbol.as_str() {
            saved["symbol"] = json!(symbol);
            match Pane::open(&mut self.shared, &saved) {
                Ok(pane) => drop(self.panes.insert(id, pane)),
                Err(err) => self.message = Some(err),
            }
        }
        // And what's on its link.
        self.follow_link(&symbol);
    }

    /// Whether Home is shown.
    pub(super) fn home_shown(&self) -> bool {
        self.place == 0 && self.screen == HOME && self.has_home()
    }

    /// The panes of the screen at `at`, once it's been shown.
    fn panes_of(&self, at: usize) -> Option<&BTreeMap<PaneId, Pane>> {
        if at == self.place {
            return Some(&self.panes);
        }
        match &self.parked.get(at - usize::from(at > self.place))?.1 {
            Parked::Left(left) => Some(&left.panes),
            Parked::Saved(_) => None,
        }
    }

    /// Where the screen that runs the program `number` is.
    pub(super) fn screen_of(&self, number: u64) -> Option<usize> {
        let has = |panes: &BTreeMap<_, Pane>| panes.values().any(|pane| runs(pane, number));
        (0..=self.parked.len()).find(|&at| self.panes_of(at).is_some_and(has))
    }

    /// Takes up the screens that `saved` has, but for what the one it shows has in it, with Home
    /// first, as it's kept for every project.
    pub(super) fn restore_screens(&mut self, saved: &Value) {
        self.screen = saved["dashboard"].as_str().unwrap_or(super::MAIN).into();
        self.parked = (saved["dashboards"].as_array().into_iter().flatten())
            .filter_map(|parked| {
                let name = parked["name"].as_str()?.to_owned();
                Some((name, Parked::Saved(parked.clone())))
            })
            .collect();
        // The one shown was always first before they had places.
        let mut place = saved["place"].as_u64().unwrap_or(0) as usize;
        let mut closed = saved["closed_dashboards"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        if saved[HOME_KEY] != true {
            // From before Home, which goes before them all: one of the user's by its name is
            // another now.
            place += 1;
            for one in &mut closed {
                one["place"] = json!(one["place"].as_u64().unwrap_or(0) + 1);
            }
            let taken: Vec<String> = self.screens();
            let free = (2..)
                .map(|n| format!("{HOME} {n}"))
                .find(|name| !taken.iter().any(|had| had.eq_ignore_ascii_case(name)))
                .expect("they aren't endless");
            let names = (self.parked.iter_mut().map(|(name, _)| name)).chain([&mut self.screen]);
            for name in names.filter(|name| name.eq_ignore_ascii_case(HOME)) {
                name.clone_from(&free);
            }
        }
        self.home_seen = self.read_home();
        self.place = match self.screen == HOME {
            true => 0,
            false => {
                let home = Parked::Saved(self.home_seen.clone());
                self.parked.insert(0, (HOME.to_owned(), home));
                place.clamp(1, self.parked.len())
            }
        };
        self.closed_screens = closed;
    }

    /// Whether the project has Home: it has once its session is restored.
    fn has_home(&self) -> bool {
        self.screens().first().is_some_and(|first| first == HOME)
    }

    /// Where Home is kept for every project: with the user's templates, as one of them.
    fn home_file(&self) -> PathBuf {
        self.templates_folder().join(format!("{HOME}.json"))
    }

    /// Home as the last project to change it left it, or as it is until one does.
    fn read_home(&self) -> Value {
        let read = fs::read(self.home_file()).ok();
        let read = read.and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
        match read.filter(|read| read["quantika"] == "dashboard" && read["layout"].is_object()) {
            Some(read) => json!({"layout": bare(&read["layout"]), "focus": read["focus"]}),
            None => json!({"layout": examples::home(), "focus": 0}),
        }
    }

    /// Takes Home's layout as it opened from its file, as each of its panes keeps it.
    pub(super) fn opened_home(&mut self) {
        if self.home_shown() {
            self.home_was = bare(&self.screen_saved()["layout"]);
        }
    }

    /// Keeps Home for every project, if its layout changed here since it opened.
    pub(super) fn keep_home(&mut self) {
        let now = match (self.has_home(), self.place, self.parked.first()) {
            (false, ..) => return,
            (true, 0, _) => self.screen_saved(),
            (true, _, Some((_, Parked::Left(left)))) => {
                saved(&left.layout, left.focus, &mut |id| {
                    left.panes[&id].saved(&self.shared)
                })
            }
            // Not shown since it was read.
            _ => return,
        };
        let layout = bare(&now["layout"]);
        if self.home_was.is_null() || layout == self.home_was {
            return;
        }
        let now = json!({"layout": layout, "focus": now["focus"]});
        let shared = json!({"quantika": "dashboard", "name": HOME, "layout": now["layout"],
            "focus": now["focus"]});
        let path = self.home_file();
        let written = (path.parent().map_or(Ok(()), fs::create_dir_all))
            .and_then(|()| session::write_atomic(&path, shared.to_string().as_bytes()));
        if let Err(err) = written {
            self.message = Some(format!("Can't keep Home: {err}"));
        }
        // Tried once until it changes again.
        self.home_was = now["layout"].clone();
        self.home_seen = now;
    }

    /// Takes Home as another project left it, unless this one's runs a program, which it would
    /// end.
    pub(super) fn reread_home(&mut self) {
        if !self.has_home() {
            return;
        }
        let read = self.read_home();
        let program =
            |panes: &BTreeMap<PaneId, Pane>| panes.values().any(|p| p.is::<Program>().is_some());
        // ponytail: a Home with a program of its own keeps it, and not the other's; asking first
        // if anyone puts one on Home.
        if read == self.home_seen || self.panes_of(0).is_some_and(program) {
            return;
        }
        (self.home_seen, self.home_was) = (read.clone(), Value::Null);
        let shown = self.place == 0;
        if shown {
            self.park();
        }
        let old = std::mem::replace(&mut self.parked[0].1, Parked::Saved(read));
        if let Parked::Left(mut left) = old {
            for pane in left.panes.values_mut() {
                pane.close(&mut self.shared);
            }
        }
        if shown {
            self.unpark(0);
        }
    }

    /// The screen shown, as a session saves it.
    pub(super) fn screen_saved(&self) -> Value {
        let pane = &mut |id| self.panes[&id].saved(&self.shared);
        saved(&self.layout, self.focus, pane)
    }

    /// Adds to a session, `now`, the screens that aren't shown, but Home, which is kept for every
    /// project.
    pub(super) fn save_screens(&self, now: &mut Value) {
        let home = self.has_home();
        if home {
            now[HOME_KEY] = json!(true);
        }
        if home || self.screen != super::MAIN || !self.parked.is_empty() {
            now["dashboard"] = json!(self.screen);
            now["place"] = json!(self.place);
            now["dashboards"] = (self.parked.iter())
                .filter(|(name, _)| !home || name != HOME)
                .map(|(name, parked)| {
                    let mut saved = match parked {
                        Parked::Saved(saved) => saved.clone(),
                        Parked::Left(left) => saved(&left.layout, left.focus, &mut |id| {
                            left.panes[&id].saved(&self.shared)
                        }),
                    };
                    saved["name"] = json!(name);
                    saved
                })
                .collect();
        }
        if !self.closed_screens.is_empty() {
            now["closed_dashboards"] = json!(self.closed_screens);
        }
    }

    /// Puts the screen shown among the others, in its place: `parked` has all of them, in order,
    /// until [`App::unpark`] shows one.
    fn park(&mut self) {
        let blank = self.next_pane;
        self.next_pane += 1;
        let left = Left {
            layout: std::mem::replace(&mut self.layout, Tree::Pane(blank)),
            panes: std::mem::replace(&mut self.panes, BTreeMap::from([(blank, Pane::empty())])),
            focus: std::mem::replace(&mut self.focus, blank),
            recent: std::mem::replace(&mut self.recent, vec![blank]),
            zoom: std::mem::take(&mut self.zoom),
        };
        let name = std::mem::take(&mut self.screen);
        let left = Parked::Left(Box::new(left));
        self.parked.insert(self.place, (name, left));
        (self.selection, self.moving) = (None, false);
        (self.carrying, self.resizing) = (None, None);
    }

    /// Shows the screen at `at`, all of them being parked.
    fn unpark(&mut self, at: usize) {
        let (name, next) = self.parked.remove(at);
        (self.screen, self.place) = (name, at);
        match next {
            Parked::Left(left) => {
                (self.layout, self.panes) = (left.layout, left.panes);
                (self.recent, self.zoom) = (left.recent, left.zoom);
                self.set_focus(left.focus);
            }
            Parked::Saved(saved) => {
                // Not put back as it was, which changes it.
                let home = at == 0 && saved == self.home_seen;
                self.restore_layout(&saved);
                if home {
                    self.opened_home();
                }
            }
        }
        (self.needs_draw, self.needs_clear) = (true, true);
    }

    /// Shows the screen at `at`, if there's one: the one shown goes on unseen.
    pub(super) fn go_to_screen(&mut self, at: usize) {
        if at == self.place || at > self.parked.len() {
            return;
        }
        self.park();
        self.unpark(at);
    }

    /// Shows the next screen, or the one before, around the ends.
    pub(super) fn cycle_screen(&mut self, by: isize) {
        let count = self.parked.len() as isize + 1;
        self.go_to_screen((self.place as isize + by).rem_euclid(count) as usize);
    }

    /// Adds a screen at `at`, or after them all, and shows it: by `name`, or one like it that no
    /// other has, and after Home. One of an empty pane asks what to show in it.
    fn add_screen(&mut self, name: &str, saved: Value, at: usize) {
        let name = self.unlike(name);
        let at = at.max(usize::from(self.has_home()));
        self.park();
        let at = at.min(self.parked.len());
        self.parked.insert(at, (name, Parked::Saved(saved)));
        self.unpark(at);
        if self.pane().view.key().is_empty() && self.panes.len() == 1 {
            self.ask_kind(true);
        }
    }

    /// `name`, with a number after it if one of the screens has it.
    fn unlike(&self, name: &str) -> String {
        let screens = self.screens();
        let taken = |name: &str| screens.iter().any(|had| had.eq_ignore_ascii_case(name));
        if !taken(name) {
            return name.to_owned();
        }
        let base = name.trim_end_matches(|c: char| c.is_ascii_digit());
        let base = Some(base.trim_end()).filter(|base| !base.is_empty());
        (2..)
            .map(|n| format!("{} {n}", base.unwrap_or(name)))
            .find(|name| !taken(name))
            .expect("they aren't endless")
    }

    /// Home, the gallery's desk, or else the user's template, of this name: what a screen of that
    /// name starts as.
    fn starts_as(&self, name: &str) -> Option<(String, Value)> {
        let same = |had: &str| had.eq_ignore_ascii_case(name);
        if same(HOME) {
            return Some((HOME.to_owned(), json!({"layout": examples::home()})));
        }
        let desk = (examples::DESKS.iter())
            .find(|(desk, _)| same(desk))
            .map(|(desk, layout)| ((*desk).to_owned(), json!({"layout": layout()})));
        desk.or_else(|| self.templates().into_iter().find(|(had, _)| same(had)))
    }

    /// Whether the screen shown can be put back as its desk or template is.
    pub(super) fn can_reset(&self) -> bool {
        self.starts_as(&self.screen).is_some()
    }

    /// Shows the screen `name`: one of the project's, or else a desk or a template added to it,
    /// or with `new`, an empty one.
    pub(super) fn show_screen(&mut self, name: &str, new: bool) -> Result<(), String> {
        let name = name.trim();
        if name.is_empty() {
            return Ok(());
        }
        let screens = self.screens();
        if let Some(at) = screens
            .iter()
            .position(|had| had.eq_ignore_ascii_case(name))
        {
            self.go_to_screen(at);
            return Ok(());
        }
        let (name, saved) = match self.starts_as(name) {
            Some(found) => found,
            None if new => (name.to_owned(), json!({})),
            None => {
                let desks: Vec<&str> = examples::DESKS.iter().map(|(desk, _)| *desk).collect();
                return Err(format!(
                    "no dashboard {name:?}: one of the project's, {}, or a desk: {}",
                    screens.join(", "),
                    desks.join(", ")
                ));
            }
        };
        self.add_screen(&name, saved, usize::MAX);
        Ok(())
    }

    /// Alt+D: the project's screens, to go to one, then what it can add. The + after them on
    /// the top row has only that.
    pub(super) fn ask_screen(&mut self, add: bool) {
        let mine = if add { Vec::new() } else { self.screens() };
        let other = |name: &str| !mine.iter().any(|mine| mine.eq_ignore_ascii_case(name));
        let desks = (examples::DESKS.iter())
            .filter(|(desk, _)| other(desk))
            .map(|(desk, _)| format!("{desk}{DESK}"));
        let templates = (self.templates().into_iter())
            .filter(|(template, _)| other(template))
            .map(|(template, _)| format!("{template}{TEMPLATE}"));
        let mut items = mine.clone();
        items.push(EMPTY.to_owned());
        items.extend(desks.chain(templates));
        items.push(IMPORT.to_owned());
        let title = match add {
            true => "New screen".to_owned(),
            false => format!("Screens: {} is shown", self.screen),
        };
        self.modal = Some(Modal::pick(title, items, Then::Screen));
    }

    /// Does what the line picked in that list says.
    pub(super) fn picked_screen(&mut self, line: &str) -> Result<(), String> {
        let added = line.strip_suffix(DESK).or(line.strip_suffix(TEMPLATE));
        match line {
            EMPTY => self.add_screen("Screen", json!({}), usize::MAX),
            IMPORT => {
                let ask = Modal::input("The screen's file", "~/", Then::ImportScreen);
                self.modal = Some(ask);
            }
            _ => match added.and_then(|name| self.starts_as(name)) {
                Some((name, saved)) => self.add_screen(&name, saved, usize::MAX),
                None => return self.show_screen(line, false),
            },
        }
        Ok(())
    }

    /// Asks the new name of the screen shown.
    pub(super) fn ask_screen_name(&mut self) {
        if self.home_shown() {
            return self.message = Some(STAYS.into());
        }
        let ask = Modal::input("Rename the screen to", &self.screen, Then::RenameScreen);
        self.modal = Some(ask);
    }

    pub(super) fn rename_screen(&mut self, name: &str) -> Result<(), String> {
        let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
        if self.home_shown() {
            return Err(STAYS.into());
        }
        if name.is_empty() {
            return Ok(());
        }
        if (self.parked.iter()).any(|(had, _)| had.eq_ignore_ascii_case(&name)) {
            return Err(format!("There's a screen named {name} already"));
        }
        self.screen = name;
        Ok(())
    }

    /// A screen like the one shown, beside it: its programs are new ones, in the same folders.
    pub(super) fn duplicate_screen(&mut self) {
        let pane = &mut |id| self.panes[&id].copied(&self.shared);
        let copy = saved(&self.layout, self.focus, pane);
        self.add_screen(&self.screen.clone(), copy, self.place + 1);
    }

    /// Moves the screen at `from` to `to`, but Home, and none before it.
    pub(super) fn move_screen(&mut self, from: usize, to: usize) {
        if self.has_home() && from.min(to) == 0 {
            return self.message = Some(STAYS.into());
        }
        let shown = self.screen.clone();
        self.park();
        let one = self.parked.remove(from);
        self.parked.insert(to, one);
        let at = self.parked.iter().position(|(name, _)| *name == shown);
        self.unpark(at.unwrap_or(0));
    }

    /// Asks before `then`, which ends what the screen at `at` runs, if it runs a program. Whether
    /// it asked.
    fn asks_first(&mut self, at: usize, what: &str, then: fn(usize) -> Then) -> bool {
        let program = |pane: &Pane| pane.is::<Program>().is_some();
        let programs = (self.panes_of(at)).is_some_and(|panes| panes.values().any(program));
        if programs {
            let name = &self.screens()[at];
            let title = format!("{what} {name}? Its terminals and agents will be closed");
            self.modal = Some(Modal::Confirm {
                title,
                then: then(at),
            });
        }
        programs
    }

    /// Closes the screen at `at`, asking first if it runs a program. A project keeps one, and
    /// Home.
    pub(super) fn close_screen(&mut self, at: usize) {
        if self.has_home() && at == 0 {
            self.message = Some(STAYS.into());
        } else if self.parked.is_empty() {
            self.message = Some("A project keeps a screen: + adds another".into());
        } else if at <= self.parked.len() && !self.asks_first(at, "Close", Then::CloseScreen) {
            self.end_screen(at);
        }
    }

    /// Closes it, whatever it runs.
    pub(super) fn end_screen(&mut self, at: usize) {
        let place = self.place;
        self.park();
        self.take_screen(at);
        let next = if place > at { place - 1 } else { place };
        self.unpark(next.min(self.parked.len() - 1));
    }

    /// Takes the screen at `at` from among them all, being parked, ending its programs, and keeps
    /// what reopens it. Returns its name.
    fn take_screen(&mut self, at: usize) -> String {
        let (name, parked) = self.parked.remove(at);
        let mut closed = match parked {
            Parked::Saved(saved) => saved,
            Parked::Left(mut left) => {
                let panes: BTreeMap<PaneId, Value> = (left.panes.iter_mut())
                    .map(|(&id, pane)| (id, pane.close(&mut self.shared)))
                    .collect();
                saved(&left.layout, left.focus, &mut |id| panes[&id].clone())
            }
        };
        (closed["name"], closed["place"]) = (json!(name), json!(at));
        self.closed_screens.push(closed);
        let extra = self.closed_screens.len().saturating_sub(CLOSED);
        self.closed_screens.drain(..extra);
        name
    }

    /// Opens again the screen closed last, where it was.
    pub(super) fn reopen_screen(&mut self) {
        let Some(closed) = self.closed_screens.pop() else {
            self.message = Some("No closed screen to reopen".into());
            return;
        };
        let name = closed["name"].as_str().unwrap_or("Screen").to_owned();
        let at = closed["place"].as_u64().unwrap_or(0) as usize;
        self.add_screen(&name, closed, at);
    }

    /// Puts the screen shown back as its desk or template is, asking first if it runs a program.
    pub(super) fn reset_screen(&mut self) {
        if !self.asks_first(self.place, "Put back", |_| Then::ResetScreen) {
            self.put_back();
        }
    }

    /// Puts it back, whatever it runs. As it was, it's the screen closed last.
    pub(super) fn put_back(&mut self) {
        let Some((_, fresh)) = self.starts_as(&self.screen) else {
            self.message = Some(format!("No desk or template is named {}", self.screen));
            return;
        };
        let at = self.place;
        self.park();
        let name = self.take_screen(at);
        self.parked.insert(at, (name, Parked::Saved(fresh)));
        self.unpark(at);
        self.message = Some("Put back: Ctrl+Shift+R has it as you left it".into());
    }

    /// The screen shown, as it's kept for any project or shared.
    fn shared_screen(&self) -> Value {
        let saved = self.screen_saved();
        json!({"quantika": "dashboard", "name": self.screen, "layout": bare(&saved["layout"]),
            "focus": saved["focus"]})
    }

    /// Where the user's templates are kept: beside the settings, for every project.
    fn templates_folder(&self) -> PathBuf {
        self.config_path.with_file_name("dashboards")
    }

    /// The user's templates, by name.
    fn templates(&self) -> Vec<(String, Value)> {
        let files = fs::read_dir(self.templates_folder())
            .into_iter()
            .flatten()
            .flatten();
        let mut found: Vec<(String, Value)> = files
            .filter_map(|file| {
                let saved: Value = serde_json::from_slice(&fs::read(file.path()).ok()?).ok()?;
                Some((saved["name"].as_str()?.to_owned(), saved))
            })
            // Every project has it.
            .filter(|(name, _)| name != HOME)
            .collect();
        found.sort_by(|a, b| a.0.cmp(&b.0));
        found
    }

    /// Keeps the screen shown as a template, by its name, in place of one of the same.
    pub(super) fn keep_template(&mut self) -> Result<(), String> {
        let file = format!("{}.json", crate::tools::escape(&self.screen));
        let path = self.templates_folder().join(file);
        fs::create_dir_all(self.templates_folder()).map_err(|err| err.to_string())?;
        self.write_screen(&path)?;
        let said = format!("{} is a template: + adds it to any project", self.screen);
        self.message = Some(said);
        Ok(())
    }

    /// Asks where to save the screen shown, to share it.
    pub(super) fn ask_export(&mut self) {
        let file = format!("~/{}.dashboard.json", self.screen.replace(['/', ' '], "-"));
        self.modal = Some(Modal::input("Save it to", &file, Then::ExportScreen));
    }

    pub(super) fn export_screen(&mut self, path: &Path) -> Result<(), String> {
        self.write_screen(path)?;
        self.message = Some(format!("Saved {} to {}", self.screen, path.display()));
        Ok(())
    }

    fn write_screen(&self, path: &Path) -> Result<(), String> {
        let shared = self.shared_screen();
        let text = serde_json::to_string_pretty(&shared).map_err(|err| err.to_string())?;
        session::write_atomic(path, text.as_bytes())
            .map_err(|err| format!("{}: {err}", path.display()))
    }

    /// Adds the screen shared in the file at `path`: by its name, or the file's if it has none,
    /// made unlike the project's own. Its panes that run a program of the project's start as new
    /// ones, whatever the file says of them.
    pub(super) fn import_screen(&mut self, path: &Path) -> Result<(), String> {
        let read = |err: &dyn std::fmt::Display| format!("{}: {err}", path.display());
        let text = fs::read(path).map_err(|err| read(&err))?;
        let shared: Value = serde_json::from_slice(&text).map_err(|err| read(&err))?;
        if shared["quantika"] != "dashboard" || !shared["layout"].is_object() {
            return Err(read(&"not a screen Quantika saved"));
        }
        let stem = path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned());
        let named = (shared["name"].as_str().map(str::to_owned))
            .or(stem)
            .unwrap_or_default();
        let named = named.split_whitespace().collect::<Vec<_>>().join(" ");
        let named = Some(named).filter(|named| !named.is_empty());
        let saved = json!({"layout": bare(&shared["layout"]), "focus": shared["focus"]});
        self.add_screen(named.as_deref().unwrap_or("Shared"), saved, usize::MAX);
        Ok(())
    }

    /// The project's screens on a row of their own, each with what its agents are doing, then
    /// a +.
    pub(super) fn draw_screens(&mut self, frame: &mut Frame, area: Rect) {
        let titles = self.screens();
        let marks: Vec<Span<'static>> = (0..titles.len())
            .map(|at| {
                let panes = self.panes_of(at);
                let here = |number| {
                    panes.is_some_and(|panes| panes.values().any(|pane| runs(pane, number)))
                };
                agents_mark(self.shared.terms.statuses(here))
            })
            .collect();
        let (line, hits) = tabs_and_plus(&titles, &marks, self.place, area);
        // The project's name at the right, if there's room and the bar beside hasn't got it whole.
        let name = format!("{} ", self.project_name());
        if !self.bar.names() && line.width() + name.width() < area.width.into() {
            let name = Line::styled(name, Style::new().fg(MUTED));
            frame.render_widget(name.right_aligned(), area);
        }
        frame.render_widget(line, area);
        self.screen_hits = hits;
    }

    /// A click on the tab of the screen at `at`, drawn at `on`, or on the + after them. The left
    /// button shows it, or drags it to another place, the middle one closes it, and the right one
    /// shows it and opens its menu.
    pub(super) fn on_screen_tab(&mut self, at: usize, button: MouseButton, on: Rect) {
        if at > self.parked.len() {
            return self.ask_screen(true);
        }
        match button {
            // It's shown when the button comes up, unless that's on another's.
            MouseButton::Left => self.screen_drag = Some(at),
            MouseButton::Middle => self.close_screen(at),
            MouseButton::Right => {
                self.go_to_screen(at);
                if self.modal.is_none() {
                    self.anchor = Some(on);
                    self.open_popover(Popover::Screen);
                }
            }
        }
    }

    /// The left button, down on the tab of the screen at `from`, came up on that at `to`, if on
    /// one.
    pub(super) fn drop_screen_tab(&mut self, from: usize, to: Option<usize>) {
        match to.filter(|&to| to <= self.parked.len() && from <= self.parked.len()) {
            Some(to) if to == from => self.go_to_screen(to),
            Some(to) => self.move_screen(from, to),
            None => {}
        }
    }
}
