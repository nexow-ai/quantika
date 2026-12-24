//! Every project: what each holds, when it was last worked in, and whether another Quantika
//! has it open. Opens, copies, renames and archives them.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, MouseEvent};
use quantika_core::time::{SECOND, now};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::widgets::Cell;

use super::{Action, Cmd, List, Shared, View, hint, muted, right};
use crate::app::Event;
use crate::projects::{self, Project};
use crate::{control, welcome};

/// How often the list is read again: what other Quantikas have open changes.
const EVERY: Duration = Duration::from_secs(30);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Ask {
    Copy,
    Rename,
}

#[derive(Default)]
pub struct Projects {
    list: List,
    shown: Vec<Project>,
    /// The list being read, in a thread, as it asks the other Quantikas what they have open.
    reading: Option<Receiver<Vec<Project>>>,
    read: Option<Instant>,
    /// What the name the user is typing is for, and of which project.
    asked: Option<(Ask, PathBuf)>,
    /// A copy being made, and where.
    copying: Option<(PathBuf, Receiver<Result<(), String>>)>,
    /// What was done last, or why it couldn't be.
    said: Option<String>,
    /// The project to select once it's listed: the one just made or renamed.
    select: Option<PathBuf>,
}

fn name(root: &std::path::Path) -> String {
    root.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

impl Projects {
    /// Lists them at once, from what's on disk: whether other Quantikas have one open comes
    /// after, as they're asked.
    pub fn new(shared: &Shared) -> Projects {
        Projects {
            shown: projects::list(&shared.config, &shared.root, &[]),
            ..Projects::default()
        }
    }

    fn selected(&self) -> Option<&Project> {
        self.list
            .selected(self.shown.len())
            .map(|at| &self.shown[at])
    }

    /// Reads the list again, now: one being read, from before what changed, is let go.
    fn read_again(&mut self) {
        (self.read, self.reading) = (None, None);
    }

    /// Acts on what the user typed, when asked for a name.
    pub fn answer(&mut self, typed: &str, shared: &Shared) -> Result<Cmd, String> {
        let Some((ask, root)) = self.asked.take() else {
            return Ok(Cmd::None);
        };
        let to = projects::beside(&root, typed)?;
        match ask {
            Ask::Copy => {
                let (sender, copied) = channel();
                self.said = Some(format!("Copying {} as {}…", name(&root), name(&to)));
                let (config, into, tx) = (shared.config.clone(), to.clone(), shared.tx.clone());
                thread::spawn(move || {
                    let _ = sender.send(projects::copy(&config, &root, &into));
                    let _ = tx.send(Event::Wake);
                });
                self.copying = Some((to, copied));
            }
            Ask::Rename if root == shared.root => return Ok(Cmd::RenameHere(to)),
            Ask::Rename => {
                if control::open_roots().contains(&root) {
                    return Err(format!(
                        "{} is open in another Quantika: close it there first",
                        name(&root)
                    ));
                }
                projects::rename(&shared.config, &root, &to)?;
                self.said = Some(format!("{} is {} now", name(&root), name(&to)));
                // Before the list is read again, a key acts on it where it is now.
                for project in self.shown.iter_mut().filter(|project| project.root == root) {
                    project.root.clone_from(&to);
                }
                self.select = Some(to);
                self.read_again();
            }
        }
        Ok(Cmd::None)
    }
}

impl View for Projects {
    fn key(&self) -> &'static str {
        "projects"
    }

    fn actions(&self) -> &'static [Action] {
        &[
            ("↵ Open", KeyCode::Enter),
            ("c Copy", KeyCode::Char('c')),
            ("R Rename", KeyCode::Char('R')),
            ("a Archive or back", KeyCode::Char('a')),
        ]
    }

    fn on_key(&mut self, key: KeyEvent, shared: &mut Shared) -> Cmd {
        if self.list.on_key(key.code, self.shown.len()) {
            return Cmd::None;
        }
        let Some(project) = self.selected().cloned() else {
            return Cmd::None;
        };
        let root = project.root.clone();
        match key.code {
            KeyCode::Enter => {
                if project.tag == "archived" {
                    let _ = projects::archive(&shared.config, &root, false);
                }
                return Cmd::OpenProject(root);
            }
            KeyCode::Char('c') => {
                let title = format!("Copy {} as", name(&root));
                let copy = projects::copy_name(&root);
                self.asked = Some((Ask::Copy, root));
                return Cmd::AskLine(title, copy);
            }
            KeyCode::Char('R') if project.open => {
                self.said = Some(format!(
                    "{} is open in another Quantika: close it there first",
                    name(&root)
                ));
            }
            KeyCode::Char('R') => {
                let title = format!("Rename {} to", name(&root));
                self.asked = Some((Ask::Rename, root.clone()));
                return Cmd::AskLine(title, name(&root));
            }
            KeyCode::Char('a') => {
                let on = project.tag != "archived";
                self.said = Some(match projects::archive(&shared.config, &root, on) {
                    Ok(()) if on => format!(
                        "Archived {}: it's out of the welcome's list, a brings it back",
                        name(&root)
                    ),
                    Ok(()) => format!("{} is back in the welcome's list", name(&root)),
                    Err(err) => err,
                });
                self.select = Some(root);
                self.read_again();
            }
            KeyCode::Char('r') => self.read_again(),
            _ => {}
        }
        Cmd::None
    }

    /// A click selects a project, and a click on the one selected opens it.
    fn on_mouse(&mut self, mouse: MouseEvent, shared: &mut Shared) -> Cmd {
        match self.list.on_mouse(mouse, self.shown.len()) {
            Some(true) => self.on_key(KeyCode::Enter.into(), shared),
            _ => Cmd::None,
        }
    }

    fn tend(&mut self, shared: &mut Shared) -> bool {
        let mut changed = false;
        if let Some((to, copied)) = &self.copying
            && let Ok(copied) = copied.try_recv()
        {
            self.said = Some(match copied {
                Ok(()) => format!("Copied as {}: ↵ opens it", name(to)),
                Err(err) => format!("Not copied: {err}"),
            });
            self.select = Some(to.clone());
            self.copying = None;
            self.read_again();
            changed = true;
        }
        if let Some(reading) = &self.reading
            && let Ok(shown) = reading.try_recv()
        {
            self.reading = None;
            let select = self.select.as_ref();
            if let Some(at) =
                select.and_then(|select| shown.iter().position(|project| project.root == *select))
            {
                self.list.state.select(Some(at));
                self.select = None;
            }
            self.shown = shown;
            changed = true;
        }
        if self.reading.is_none() && self.read.is_none_or(|read| read.elapsed() >= EVERY) {
            self.read = Some(Instant::now());
            let (sender, reading) = channel();
            let (config, here, tx) = (
                shared.config.clone(),
                shared.root.clone(),
                shared.tx.clone(),
            );
            thread::spawn(move || {
                let open = control::open_roots();
                let _ = sender.send(projects::list(&config, &here, &open));
                let _ = tx.send(Event::Wake);
            });
            self.reading = Some(reading);
        }
        changed
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, focused: bool, shared: &mut Shared) {
        let [said, area] =
            Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(area);
        let reading = self.shown.is_empty() && self.reading.is_some();
        let about = match &self.said {
            Some(said) => said.clone(),
            None if reading => "Reading the projects…".into(),
            None => format!(
                "{} projects · ↵ opens one, c copies it, R renames it, a archives it",
                self.shown.len()
            ),
        };
        hint(frame, said, &about);
        let home = welcome::home();
        let at = now() / SECOND;
        let rows = (self.shown.iter())
            .map(|project| {
                let state = match project {
                    _ if project.root == shared.root => "here",
                    Project { open: true, .. } => "open",
                    Project { tag, .. } => tag,
                };
                let worked = project
                    .worked
                    .map_or(String::new(), |worked| match at - worked {
                        ..60 => "now".into(),
                        secs => super::pictures::ago(secs as f64) + " ago",
                    });
                let count = |n: usize| if n == 0 { String::new() } else { n.to_string() };
                let title = match (name(&project.root), project.tag) {
                    (title, "archived") => muted(title),
                    (title, _) => Cell::from(title),
                };
                vec![
                    title,
                    muted(state),
                    right(worked),
                    right(
                        project
                            .runs
                            .map_or(String::new(), |runs| count(runs as usize)),
                    ),
                    right(count(project.strategies)),
                    right(count(project.dashboards)),
                    muted(welcome::tilde(&project.root, &home)),
                ]
            })
            .collect();
        let columns = vec![
            (Cell::from("project"), Constraint::Fill(1), 0),
            (Cell::from(""), Constraint::Length(8), 1),
            (right("worked"), Constraint::Length(10), 2),
            (right("runs"), Constraint::Length(5), 3),
            (right("strategies"), Constraint::Length(10), 5),
            (right("dashboards"), Constraint::Length(10), 4),
            (Cell::from("folder"), Constraint::Fill(2), 6),
        ];
        self.list.draw(frame, area, focused, columns, rows);
    }
}
