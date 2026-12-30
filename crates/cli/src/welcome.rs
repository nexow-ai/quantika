//! The welcome: what quantika-cli shows when the app's icon starts it with no project to reopen,
//! and after Alt+O. It opens a project: a recent one, one in the projects folder, a git repository
//! found in the home folder, or any folder typed in. A new name starts a project in the projects
//! folder, which it asks for the first time, and makes the example projects then. It lists them,
//! and makes one that was deleted again if asked twice. From kalipso's welcome.rs, adapted: no links to
//! kalipso.sh, and a `LineInput` for the field.

use std::env;
use std::fs;
use std::io;
use std::ops::ControlFlow::{self, Break, Continue};
use std::path::{Path, PathBuf, is_separator};
use std::process::Command;
use std::sync::atomic::Ordering;
use std::time::{Duration, SystemTime};

use crossterm::event::{
    self, Event, KeyCode, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind,
};
use crossterm::execute;
use crossterm::style::Print;
use quantika_data::os;
use quantika_run::project;
use ratatui::layout::{Constraint, Layout, Position, Rect, Size};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, BorderType, HighlightSpacing, List, ListItem, ListState, Padding, Paragraph, Wrap,
};
use ratatui::{DefaultTerminal, Frame};
use serde_json::json;
use unicode_width::UnicodeWidthStr;

use crate::media::{self, Shown};
use crate::modal::{self, LineInput};
use crate::{examples, session, theme};

/// Set to show the welcome whatever the folder: how Alt+O reopens quantika-cli.
pub const VAR: &str = "QUANTIKA_WELCOME";
/// What the app says first, once reopened: how a project renamed while open is told of.
pub const SAID: &str = "QUANTIKA_SAID";

/// How many folders deep under the home folder git repositories are looked for.
const DEPTH: usize = 3;
/// The setting with the folder new projects go in.
const PROJECTS: &str = "projects";
/// The most folders listed at once. Typing finds the others.
const FOLDER_ROWS: usize = 14;

/// One line of the list. `More` is never selected.
#[derive(Debug, PartialEq)]
enum Row {
    /// A folder to open, and what it is: "recent", "project", "example", "git" or "". Or an
    /// example that was deleted, "removed", to make again.
    Folder(PathBuf, &'static str),
    /// A project to start, in a folder that isn't there yet.
    New(PathBuf),
    /// No folder to open: none matches what's typed, or there are none yet.
    Nothing,
    /// How many more folders there are than `FOLDER_ROWS`.
    More(usize),
}

struct Welcome {
    home: PathBuf,
    /// The settings file.
    config: PathBuf,
    /// Where new projects go, once chosen.
    folder: Option<PathBuf>,
    /// Whether the field is asking for `folder`.
    asking: bool,
    /// What went wrong, until the next key.
    message: Option<String>,
    /// The removed example Enter was pressed on, to make again if it's pressed again.
    confirm: Option<PathBuf>,
    /// Recent projects, then those in `folder`, then the repositories found in `home`.
    projects: Vec<(PathBuf, &'static str)>,
    input: LineInput,
    rows: Vec<Row>,
    list: ListState,
    /// Where the list was drawn, for clicks.
    list_area: Rect,
    /// The logo in pixels, drawn for the room it had, or `None` where it can't be.
    logo: Option<(Size, Shown)>,
}

/// The cube and the wordmark, as on quantika.trade.
const LOGO: &str = include_str!("../../../assets/brand/logo-dark.svg");
/// The logo's height in rows, when the screen is tall enough for it.
const LOGO_ROWS: u16 = 4;

/// Shows the welcome until a folder is picked, or `None` to quit. Reads the terminal's events
/// itself, so it runs before anything else does.
pub fn run(terminal: &mut DefaultTerminal, config: &Path) -> io::Result<Option<PathBuf>> {
    let settings = session::load_config(config);
    if let Some(accent) = settings["accent"].as_str() {
        theme::set_accent(accent);
    }
    // The saved theme and window opacity, as the app has them. `main` puts the terminal's own
    // colors back on the way out.
    let mut look = String::new();
    let name = settings["theme"].as_str().unwrap_or(theme::DEFAULT);
    if name != theme::OWN
        && let Some(colors) = theme::sequence(name)
    {
        look += &colors;
        theme::THEMED.store(true, Ordering::Relaxed);
    }
    if let Some(percent) = theme::saved_opacity(&settings) {
        look += &theme::opacity(percent);
    }
    look += &theme::wallpaper(&theme::saved_background(&settings));
    // No project, so the Quantika window draws its tabs itself.
    look += &theme::user_var("QUANTIKA_ROOT", "");
    execute!(io::stdout(), Print(look))?;
    let folder = settings[PROJECTS].as_str().map(PathBuf::from);
    let mut welcome = Welcome::new(home(), config.to_owned(), folder);
    loop {
        terminal.draw(|frame| welcome.draw(frame))?;
        execute!(io::stdout(), Print(theme::told()))?;
        // Drawn again each second for the clock.
        if !event::poll(Duration::from_secs(1))? {
            continue;
        }
        let event = event::read()?;
        if matches!(event, Event::Resize(..)) {
            crate::forget(terminal)?;
        }
        if let Break(choice) = welcome.handle(event) {
            return Ok(choice);
        }
    }
}

/// The time of day in UTC, as `13:52:07`.
fn clock() -> String {
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
    let seconds = now.map_or(0, |since| since.as_secs()) % 86_400;
    format!(
        "{:02}:{:02}:{:02}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}

/// Starts quantika-cli again in this terminal, in `folder`, or else on the welcome. Returns only
/// if that fails.
pub fn reexec(folder: Option<&Path>, said: Option<&str>) -> io::Error {
    // By the name it was started with, so PATH finds a newer quantika-cli if one was installed.
    let program = env::args_os()
        .next()
        .unwrap_or_else(|| "quantika-cli".into());
    let mut command = Command::new(program);
    match folder {
        Some(folder) => command.arg(folder).current_dir(folder),
        None => command.env(VAR, "1"),
    };
    if let Some(said) = said {
        command.env(SAID, said);
    }
    os::replace(&mut command)
}

/// The home folder, as `canonicalize` gives it, so the projects' paths start with it.
pub fn home() -> PathBuf {
    let home = env::home_dir().unwrap_or_default();
    os::real(&home).unwrap_or(home)
}

/// Git repositories in `dir`, down to `depth` folders deep, skipping hidden folders and those
/// inside another repository. Symlinks aren't followed, so it can't loop.
// ponytail: runs before the first frame; move it to a thread if a big home folder makes that slow.
fn find_repos(dir: &Path, depth: usize, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let hidden = entry.file_name().to_string_lossy().starts_with('.');
        if hidden || !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            continue;
        }
        let path = entry.path();
        if path.join(".git").exists() {
            found.push(path);
        } else if depth > 1 {
            find_repos(&path, depth - 1, found);
        }
    }
}

/// What a new project tells the coding agents that work in it: where its code goes.
const AGENTS: &str = include_str!("agents.md");

/// Creates the project `path`, with a folder for its strategies, and the rules its agents read:
/// `AGENTS.md`, which Claude Code gets to through `CLAUDE.md`.
pub fn start_project(path: &Path) -> io::Result<()> {
    fs::create_dir_all(path.join(project::FOLDER))?;
    let source = project::source().display().to_string();
    fs::write(path.join("AGENTS.md"), AGENTS.replace("{SOURCE}", &source))?;
    // What those rules point to, where it isn't there yet: without it, they do with the help.
    std::thread::spawn(|| project::fetch(false).map(drop));
    fs::write(path.join("CLAUDE.md"), "@AGENTS.md\n")
}

/// The projects to list: the recent ones, then those in `folder`, then with `repos`, the
/// repositories in `home`. None archived.
pub fn find_projects(
    home: &Path,
    config: &Path,
    folder: Option<&Path>,
    repos: bool,
) -> Vec<(PathBuf, &'static str)> {
    let mut inside: Vec<PathBuf> = (folder.and_then(|folder| fs::read_dir(folder).ok()))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| !entry.file_name().to_string_lossy().starts_with('.'))
        .filter(|entry| entry.file_name() != examples::FOLDER)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    inside.sort();
    let shown = (folder.into_iter()).flat_map(|folder| {
        (examples::EXAMPLES.iter()).map(move |example| examples::path(folder, example))
    });
    let (kept, removed): (Vec<PathBuf>, Vec<PathBuf>) = shown.partition(|path| path.is_dir());
    let repos = match repos {
        true => {
            let mut repos = Vec::new();
            find_repos(home, DEPTH, &mut repos);
            repos.sort();
            repos
        }
        false => Vec::new(),
    };
    let archived = crate::projects::archived(config);
    let recent = session::recent(config);
    let mut projects: Vec<(PathBuf, &'static str)> = Vec::new();
    let found = [
        ("recent", recent),
        ("project", inside),
        ("example", kept),
        ("removed", removed),
        ("git", repos),
    ];
    for (tag, found) in found {
        for path in found {
            if !projects.iter().any(|(root, _)| *root == path) && !archived.contains(&path) {
                projects.push((path, tag));
            }
        }
    }
    projects
}

/// The folder suggested for projects: `quantika` in the user's documents, which desktops name in
/// the user's language.
pub fn suggested(home: &Path) -> PathBuf {
    let dirs = fs::read_to_string(home.join(".config/user-dirs.dirs")).unwrap_or_default();
    let documents = (dirs.lines())
        .find_map(|line| line.strip_prefix("XDG_DOCUMENTS_DIR=\"$HOME/"))
        .map(|rest| rest.trim_end().trim_end_matches('"'))
        .filter(|name| !name.is_empty());
    home.join(documents.unwrap_or("Documents")).join("quantika")
}

/// The path `text` is, with `~` as the home folder, which one that starts from nowhere is in.
pub fn expand(text: &str, home: &Path) -> PathBuf {
    match text.strip_prefix('~') {
        Some("") => home.to_path_buf(),
        Some(rest) if rest.starts_with(is_separator) => {
            home.join(rest.trim_start_matches(is_separator))
        }
        _ => home.join(text),
    }
}

/// `path` with `/` between its folders, as they're written and typed here on Windows too.
fn slashes(path: &str) -> String {
    match cfg!(windows) {
        true => path.replace('\\', "/"),
        false => path.to_owned(),
    }
}

/// `path` with the home folder as `~`.
pub fn tilde(path: &Path, home: &Path) -> String {
    match path.strip_prefix(home) {
        Ok(rest) if rest.as_os_str().is_empty() => "~".to_owned(),
        Ok(rest) => format!("~/{}", slashes(&rest.to_string_lossy())),
        Err(_) => path.display().to_string(),
    }
}

/// The folders `text` points at. A path (from `/` or `~/`) gives the subfolders that start with
/// its last part, after the folder itself when it ends in `/`. Other text filters `projects`.
fn candidates(
    text: &str,
    projects: &[(PathBuf, &'static str)],
    home: &Path,
) -> Vec<(PathBuf, &'static str)> {
    if text.is_empty() {
        return projects.to_vec();
    }
    let text = &*slashes(text);
    if !(Path::new(text).is_absolute() || text == "~" || text.starts_with("~/")) {
        // An example by its name: their folders' path would match most of what's typed.
        let name = |(path, _): &(PathBuf, &str)| match examples::of(path) {
            Some(example) => example.name.to_owned(),
            None => tilde(path, home),
        };
        let names: Vec<String> = projects.iter().map(name).collect();
        // Words in order, as "aurea web" for aurea-web: the letters only have to come in order.
        return (modal::rank(&names, &text.replace(' ', "")).into_iter())
            .map(|index| projects[index].clone())
            .collect();
    }
    let expanded = match text.strip_prefix('~') {
        Some(rest) => format!("{}{rest}", home.display()),
        None => text.to_owned(),
    };
    let (dir, prefix) = expanded.rsplit_once('/').unwrap_or(("", &expanded));
    // The top one needs its slash, and no other has one.
    let dir: PathBuf = Path::new(&format!("{dir}/")).components().collect();
    let dir = &*dir;
    let tag = |path: &Path| {
        (projects.iter())
            .find(|(root, _)| root == path)
            .map_or("", |p| p.1)
    };
    let mut found = Vec::new();
    if prefix.is_empty() && dir.is_dir() {
        found.push((dir.to_path_buf(), tag(dir)));
    }
    let mut subfolders: Vec<PathBuf> = (fs::read_dir(dir).into_iter().flatten().flatten())
        .filter(|entry| {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            name.starts_with(prefix) && (prefix.starts_with('.') || !name.starts_with('.'))
        })
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    subfolders.sort();
    found.extend(subfolders.into_iter().map(|path| {
        let tag = tag(&path);
        (path, tag)
    }));
    found
}

impl Welcome {
    fn new(home: PathBuf, config: PathBuf, folder: Option<PathBuf>) -> Welcome {
        let mut welcome = Welcome {
            projects: find_projects(&home, &config, folder.as_deref(), true),
            home,
            config,
            asking: false,
            message: None,
            confirm: None,
            folder,
            input: LineInput::default(),
            rows: Vec::new(),
            list: ListState::default(),
            list_area: Rect::default(),
            logo: None,
        };
        welcome.refilter();
        if welcome.folder.is_none() {
            welcome.ask();
        }
        welcome
    }

    /// Asks where projects go, with where they do now, or a suggestion, to take with Enter.
    fn ask(&mut self) {
        let folder = self.folder.clone();
        let folder = folder.unwrap_or_else(|| suggested(&self.home));
        self.input = LineInput::new(&tilde(&folder, &self.home));
        self.asking = true;
        self.rows.clear();
    }

    /// Takes the answer: creates the folder, saves it, and goes on to the projects. The first
    /// time, it makes the examples there too, and returns the first, to open.
    fn answer(&mut self) -> Result<Option<PathBuf>, String> {
        let text = self.input.text().trim();
        if text.is_empty() {
            return Err("Type the folder your projects go in".into());
        }
        let folder = expand(text, &self.home);
        let wrong = |err: io::Error| format!("{}: {err}", tilde(&folder, &self.home));
        fs::create_dir_all(&folder).map_err(wrong)?;
        let folder = os::real(&folder).map_err(wrong)?;
        let mut settings = session::load_config(&self.config);
        settings[PROJECTS] = json!(folder);
        session::save_config(&self.config, &settings)?;
        let first = examples::create_all(&self.config, &folder)
            .map_err(|err| format!("The example projects couldn't be made: {err}"));
        self.projects = find_projects(&self.home, &self.config, Some(&folder), true);
        self.folder = Some(folder);
        self.start_over();
        first
    }

    /// Back to an empty field, and every project.
    fn start_over(&mut self) {
        self.asking = false;
        self.input = LineInput::default();
        self.refilter();
    }

    /// The project what's typed would start, if it's a name that isn't one already.
    fn new_project(&self) -> Option<PathBuf> {
        let name = self.input.text().trim();
        if name.is_empty() || name.contains('/') || name.starts_with(['.', '~']) {
            return None;
        }
        let path = self.folder.as_ref()?.join(name);
        (!path.exists()).then_some(path)
    }

    /// The rows for what's typed now, with the first selected.
    fn refilter(&mut self) {
        let folders = candidates(self.input.text(), &self.projects, &self.home);
        let more = folders.len().saturating_sub(FOLDER_ROWS);
        self.rows = (folders.into_iter().take(FOLDER_ROWS))
            .map(|(path, tag)| Row::Folder(path, tag))
            .collect();
        self.rows.extend(self.new_project().map(Row::New));
        if self.rows.is_empty() {
            self.rows.push(Row::Nothing);
        }
        if more > 0 {
            self.rows.push(Row::More(more));
        }
        self.list.select(Some(0));
    }

    fn handle(&mut self, event: Event) -> ControlFlow<Option<PathBuf>> {
        match event {
            Event::Key(key) if key.kind != KeyEventKind::Release => {
                self.message = None;
                if key.code != KeyCode::Enter {
                    self.confirm = None;
                }
                let page = self.list_area.height.max(2) as isize - 1;
                match key.code {
                    KeyCode::Esc if self.asking && self.folder.is_some() => self.start_over(),
                    KeyCode::Esc if !self.asking && !self.input.text().is_empty() => {
                        self.start_over();
                    }
                    KeyCode::Esc => return Break(None),
                    KeyCode::Char('q' | 'c') if key.modifiers == KeyModifiers::CONTROL => {
                        return Break(None);
                    }
                    KeyCode::Enter if self.asking => match self.answer() {
                        Ok(Some(first)) => return Break(Some(first)),
                        Ok(None) => {}
                        Err(err) => self.message = Some(err),
                    },
                    KeyCode::Enter => return self.open(),
                    KeyCode::Char('p') if key.modifiers == KeyModifiers::CONTROL => self.ask(),
                    // The rest of the keys but the field's are the list's, which isn't there.
                    _ if self.asking => drop(self.input.edit_key(key)),
                    KeyCode::Tab => self.complete(),
                    KeyCode::Up => self.step(-1),
                    KeyCode::Down => self.step(1),
                    KeyCode::PageUp => self.step(-page),
                    KeyCode::PageDown => self.step(page),
                    _ => {
                        if self.input.edit_key(key) {
                            self.refilter();
                        }
                    }
                }
            }
            Event::Paste(text) => {
                self.input.insert(&text);
                if !self.asking {
                    self.refilter();
                }
            }
            Event::Mouse(mouse) if !self.asking => match mouse.kind {
                MouseEventKind::ScrollUp => self.step(-1),
                MouseEventKind::ScrollDown => self.step(1),
                MouseEventKind::Down(MouseButton::Left) => {
                    if let Some(row) = self.row_at(mouse.column, mouse.row) {
                        self.list.select(Some(row));
                        return self.open();
                    }
                }
                _ => {}
            },
            _ => {}
        }
        Continue(())
    }

    /// Moves the selection `by` rows, short of the `More` row, which is always last.
    fn step(&mut self, by: isize) {
        let last = (self.rows.iter())
            .rposition(|row| !matches!(row, Row::More(_)))
            .unwrap_or(0) as isize;
        let at = (self.list.selected().unwrap_or(0) as isize + by).clamp(0, last);
        self.list.select(Some(at as usize));
    }

    /// The row at a screen position, unless it's the `More` row.
    fn row_at(&self, column: u16, row: u16) -> Option<usize> {
        if !self.list_area.contains(Position::new(column, row)) {
            return None;
        }
        let index = self.list.offset() + (row - self.list_area.y) as usize;
        (self.rows.get(index)).filter(|row| !matches!(row, Row::More(_)))?;
        Some(index)
    }

    /// Opens the selected row: a folder, or a new project's or a removed example's once it's
    /// made, ends the welcome.
    fn open(&mut self) -> ControlFlow<Option<PathBuf>> {
        let made = match &self.rows[self.list.selected().unwrap_or(0)] {
            Row::Folder(path, "removed") => {
                let path = path.clone();
                if self.confirm.replace(path.clone()).as_ref() != Some(&path) {
                    let name = path.file_name().unwrap_or_default().to_string_lossy();
                    self.message = Some(format!("{name} was deleted: Enter makes it again"));
                    return Continue(());
                }
                let made = (self.folder.as_deref()).zip(examples::of(&path));
                let made =
                    made.map(|(folder, example)| examples::create(&self.config, folder, example));
                (
                    path,
                    made.unwrap_or_else(|| Err(io::ErrorKind::NotFound.into()))
                        .map(drop),
                )
            }
            Row::Folder(path, _) => return Break(Some(path.clone())),
            Row::New(path) => {
                let started = start_project(path).and_then(|()| {
                    // Not one empty pane: Home, and the desks to trade.
                    let root = os::real(path)?;
                    let screens = examples::new_session(&root);
                    session::save(&self.config, &root, &screens)
                });
                (path.clone(), started)
            }
            Row::Nothing | Row::More(_) => return Continue(()),
        };
        match made {
            (path, Ok(())) => Break(Some(path)),
            (path, Err(err)) => {
                self.message = Some(format!("{}: {err}", tilde(&path, &self.home)));
                Continue(())
            }
        }
    }

    /// Tab: the selected folder's path in the field, to go on into its subfolders.
    fn complete(&mut self) {
        let Some(Row::Folder(path, _)) = self.list.selected().map(|index| &self.rows[index]) else {
            return;
        };
        let mut text = tilde(path, &self.home);
        if !text.ends_with('/') {
            text.push('/');
        }
        self.input = LineInput::new(&text);
        self.refilter();
    }

    fn draw(&mut self, frame: &mut Frame) {
        let screen = frame.area();
        // The logo in pixels where the terminal draws them and there's room, else a line of text.
        let logo = media::pixels() && screen.height >= 20;
        let heading = if logo { LOGO_ROWS + 3 } else { 3 };
        // A card in the middle, glass in the Quantika window: the heading, the field, the most rows
        // the list has and the footer, in a border with two columns of room on each side.
        let tall = heading + 2 + FOLDER_ROWS as u16 + 1 + 1 + 2;
        let (width, height) = (screen.width.min(100), screen.height.min(tall));
        let card = Rect::new(
            screen.x + (screen.width - width) / 2,
            screen.y + (screen.height - height) / 2,
            width,
            height,
        );
        let accent = Style::new().fg(theme::accent());
        let muted = Style::new().fg(theme::MUTED);
        let bold = accent.add_modifier(Modifier::BOLD);
        let version = concat!("v", env!("CARGO_PKG_VERSION"));
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(accent)
            .title(Span::styled(" ◢ QUANTIKA // LAUNCHPAD ", bold))
            .title(Line::styled(format!(" {version} "), muted).right_aligned())
            .title_bottom(Line::styled(format!(" UTC {} ", clock()), muted).right_aligned())
            .padding(Padding::horizontal(2));
        let area = block.inner(card);
        frame.render_widget(block, card);
        theme::popup(card);
        let [title, field, list, footer] = Layout::vertical([
            Constraint::Length(heading),
            Constraint::Length(2),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .areas(area);

        // The logo, or its name, with a readout beside it, the tagline and a rule.
        let [top, tagline, rule] = Layout::vertical([
            Constraint::Length(heading - 2),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .areas(title);
        let [mark, readout] =
            Layout::horizontal([Constraint::Min(1), Constraint::Length(30)]).areas(top);
        if logo {
            let room = Rect::new(mark.x, mark.y + 1, mark.width, LOGO_ROWS);
            let size = room.as_size();
            if self.logo.as_ref().is_none_or(|(drawn, _)| *drawn != size) {
                self.logo = media::svg(LOGO, size).ok().map(|shown| (size, shown));
            }
            if let Some((_, shown)) = &mut self.logo {
                media::draw(frame, room, shown);
            }
        } else {
            let name = Span::styled("◆ QUANTIKA", bold);
            frame.render_widget(Paragraph::new(vec![Line::default(), name.into()]), mark);
        }
        let count = |tag: &str| self.projects.iter().filter(|(_, of)| *of == tag).count();
        let reading = |label: &'static str, value: String, style: Style| {
            Line::from(vec![
                Span::styled(format!("{label:<6}"), muted),
                Span::styled(value, style),
            ])
            .right_aligned()
        };
        let lines = vec![
            Line::default(),
            reading("SYS", "● ONLINE".to_owned(), accent),
            reading(
                "LINK",
                format!("{} recent · {} projects", count("recent"), count("project")),
                accent,
            ),
            reading("SCAN", format!("{} git repositories", count("git")), accent),
        ];
        frame.render_widget(Paragraph::new(lines), readout);
        let spaced = "A L G O R I T H M I C   ·   A G E N T I C   ·   T R A D I N G";
        frame.render_widget(Paragraph::new(Span::styled(spaced, muted)), tagline);
        let long = usize::from(rule.width).saturating_sub(13);
        let line = Line::from(vec![
            Span::styled("━━━━━━━━━━━━", accent),
            Span::styled("─".repeat(long), Style::new().fg(Color::DarkGray)),
            Span::styled("◆", accent),
        ]);
        frame.render_widget(Paragraph::new(line), rule);

        let label = match self.asking {
            true => "❱ PROJECTS FOLDER  ",
            false => "❱ OPEN  ",
        };
        let [label_area, input_area] =
            Layout::horizontal([Constraint::Length(label.width() as u16), Constraint::Min(1)])
                .areas(Rect { height: 1, ..field });
        frame.render_widget(Paragraph::new(Span::styled(label, bold)), label_area);
        self.input.draw(frame, input_area);
        if self.input.text().is_empty() && !self.asking {
            let hint = "a word to find one, a name for a new one, or a path like ~/code";
            frame.render_widget(Paragraph::new(Span::styled(hint, muted)), input_area);
        }

        if self.asking {
            let what = "Where your projects are saved: each new one gets a folder of its own in it, and seven examples full of data go in its Examples folder. It's created if it isn't there.";
            let what = Paragraph::new(Span::styled(what, muted)).wrap(Wrap { trim: true });
            frame.render_widget(what, list);
        }
        let width = list.width.saturating_sub(2) as usize;
        let items: Vec<ListItem> = (self.rows.iter())
            .map(|row| ListItem::new(self.row_line(row, width)))
            .collect();
        let highlight = Style::new().fg(Color::Black).bg(theme::accent());
        let rows = List::new(items)
            .highlight_style(highlight)
            .highlight_symbol("▶ ")
            .highlight_spacing(HighlightSpacing::Always);
        frame.render_stateful_widget(rows, list, &mut self.list);
        self.list_area = list;

        if let Some(message) = &self.message {
            let message = Span::styled(message.as_str(), Style::new().fg(theme::NOTE));
            return frame.render_widget(Paragraph::new(message), footer);
        }
        let mut spans = Vec::new();
        let keys: &[(&str, &str)] = match (self.asking, &self.folder) {
            (true, None) => &[("Enter", "save"), ("Esc", "quit")],
            (true, Some(_)) => &[("Enter", "save"), ("Esc", "back")],
            (false, _) => &[
                ("↑↓", "move"),
                ("Enter", "open"),
                ("Tab", "complete"),
                ("Ctrl+P", "projects folder"),
                ("Esc", "quit"),
            ],
        };
        let cap = Style::new().fg(Color::White).bg(Color::DarkGray);
        for &(key, what) in keys {
            spans.push(Span::styled(format!(" {key} "), cap));
            spans.push(Span::styled(format!(" {what}   "), muted));
        }
        frame.render_widget(Paragraph::new(Line::from(spans)), footer);
    }

    fn row_line(&self, row: &Row, width: usize) -> Line<'static> {
        let muted = Style::new().fg(theme::MUTED);
        let (left, right) = match row {
            Row::Folder(path, tag) => match examples::of(path) {
                // An example by its name and what it shows, as much as fits.
                Some(example) => {
                    let room = width.saturating_sub(example.name.width() + 3 + tag.width() + 2);
                    let mut about: String = example.about.chars().take(room).collect();
                    if about.len() < example.about.len() {
                        about.pop();
                        about.push('…');
                    }
                    let text = format!("{} · {about}", example.name);
                    let style = if *tag == "removed" {
                        muted
                    } else {
                        Style::new()
                    };
                    (Span::styled(text, style), *tag)
                }
                None => (Span::raw(tilde(path, &self.home)), *tag),
            },
            Row::New(path) => (
                Span::raw(format!("New project: {}", tilde(path, &self.home))),
                "new",
            ),
            Row::Nothing => {
                let text = if self.input.text().is_empty() {
                    "No projects yet: type a name to start one, or a folder's path to open it"
                } else {
                    "No folder matches"
                };
                (Span::styled(text, muted), "")
            }
            Row::More(more) => {
                let text = format!("… and {more} more: type to find them");
                (Span::styled(text, muted), "")
            }
        };
        // Its kind as a tag on the right, in capitals, colored by what it is.
        let color = match right {
            "recent" => theme::accent(),
            "git" => theme::BRANCH,
            "new" => Color::Gray,
            "example" => theme::NOTE,
            _ => theme::MUTED,
        };
        let tag = right.to_uppercase();
        let gap = width.saturating_sub(left.width() + tag.width() + 1).max(2);
        Line::from(vec![
            left,
            Span::raw(" ".repeat(gap)),
            Span::styled(tag, Style::new().fg(color).add_modifier(Modifier::BOLD)),
        ])
    }
}

#[cfg(test)]
#[path = "../tests/unit/welcome.rs"]
mod tests;
