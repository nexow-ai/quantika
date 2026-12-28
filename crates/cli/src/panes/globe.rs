//! The world on a globe: each country the color of its stock market's move today, and over it
//! wars, reports read from the news, disasters, straits and travel warnings as columns as tall as
//! each is serious, with a list of them beside. Enter charts the first market one touches, `n`
//! shows its news, `o` its source and `c` its country's page; `b` asks Claude Code for a brief
//! of it all. It turns only when asked.

use std::collections::HashMap;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, MouseEvent};
use quantika_core::time::{SECOND, now};
use quantika_data::geo::{self, Layer};
use quantika_data::library::Category;
use quantika_data::yahoo;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Cell, Paragraph};
use serde_json::{Value, json};

use super::pictures::{Pictures, ago};
use super::{Action, Cmd, List, Shared, View, keep, kept, kept_line, muted};
use crate::app::Event;
use crate::globe::{self, Camera, Feature, Globe, Map, Shape, Spot, Tiles};
use crate::heat::{self, Scale};
use crate::theme::MUTED;

/// How often it asks again. Each source keeps its own copy as long as it's young enough, so
/// most asks read only that.
const EVERY: Duration = Duration::from_secs(300);

/// The most serious events of each layer shown when all are.
const EACH: usize = 15;

/// A move as far as this, in percent, is the fullest color.
const MOVE: f64 = 2.0;

/// A country with no stock market in the library: as one that didn't move.
const UNMARKED: [u8; 3] = [0x26, 0x2B, 0x36];

/// Its list's width, where there's room for it beside the globe.
const LIST: u16 = 46;

/// What its kept index moves are kept by.
const MOVES: &str = "globe+moves";

const KEYS: &[Action] = &[
    ("↵ Chart", KeyCode::Enter),
    ("n News", KeyCode::Char('n')),
    ("o Source", KeyCode::Char('o')),
    ("c Country", KeyCode::Char('c')),
    ("b Brief", KeyCode::Char('b')),
    ("] Next", KeyCode::Char(']')),
    ("l Layer", KeyCode::Char('l')),
    ("m Map", KeyCode::Char('m')),
    ("+ Zoom", KeyCode::Char('+')),
    ("t Tilt", KeyCode::Char('t')),
    ("r Refresh", KeyCode::Char('r')),
];

/// What came from a thread it started.
enum Came {
    Layer(Layer, Result<Vec<geo::Event>, String>),
    /// Each country's stock market's move today, in percent, by its ISO code.
    Moves(Result<HashMap<String, f64>, String>),
}

pub struct World {
    /// The layer shown, or all.
    layer: Option<Layer>,
    /// Each layer's events as they last came, or why they couldn't: an error never takes the
    /// place of events.
    events: HashMap<Layer, Result<Vec<geo::Event>, String>>,
    moves: HashMap<String, f64>,
    /// When the moves shown were kept, while they're those kept.
    kept: Option<i64>,
    looked: bool,
    asked: Option<Instant>,
    send: Sender<Came>,
    came: Receiver<Came>,
    /// The events shown, in the list's order: the globe's first features.
    shown: Vec<geo::Event>,
    globe: Globe,
    camera: Camera,
    /// Whether it turned to the first event yet.
    turned: bool,
    tiles: Option<Tiles>,
    pictures: Pictures,
    /// Bumped when what's on the globe changes, to draw it again.
    count: u64,
    list: List,
    /// Where its list was drawn, for the mouse.
    listed: Rect,
}

impl World {
    pub fn open(saved: &Value) -> World {
        let (send, came) = channel();
        let mut camera = Camera::default();
        camera.map = (saved["map"].as_str().and_then(Map::named)).unwrap_or(Map::Plain);
        let mut world = World {
            layer: saved["layer"].as_str().and_then(Layer::named),
            events: HashMap::new(),
            moves: HashMap::new(),
            kept: None,
            looked: false,
            asked: None,
            send,
            came,
            shown: Vec::new(),
            globe: Globe::default(),
            camera,
            turned: false,
            tiles: None,
            pictures: Pictures::default(),
            count: 0,
            list: List::default(),
            listed: Rect::default(),
        };
        world.build();
        world
    }

    /// Asks each layer and the stock markets, each on a thread of its own: one that fails takes
    /// no other with it. The layers are asked offline too, for the copies kept.
    fn ask(&mut self, shared: &Shared) {
        self.asked = Some(Instant::now());
        let send = |came: Box<dyn FnOnce() -> Came + Send>| {
            let (send, tx) = (self.send.clone(), shared.tx.clone());
            thread::spawn(move || {
                // Nobody waits for it once the pane is closed.
                if send.send(came()).is_ok() {
                    let _ = tx.send(Event::Wake);
                }
            });
        };
        for layer in Layer::ALL {
            send(Box::new(move || Came::Layer(layer, geo::events(layer))));
        }
        if !shared.offline {
            send(Box::new(|| Came::Moves(moves())));
        }
    }

    /// Takes what came. Returns whether anything did.
    fn take(&mut self, shared: &Shared) -> bool {
        let mut any = false;
        while let Ok(came) = self.came.try_recv() {
            any = true;
            match came {
                Came::Layer(layer, Err(_)) if matches!(self.events.get(&layer), Some(Ok(_))) => {}
                Came::Layer(layer, events) => drop(self.events.insert(layer, events)),
                Came::Moves(Ok(moves)) if !moves.is_empty() => {
                    keep(shared, MOVES, json!(moves));
                    (self.moves, self.kept) = (moves, None);
                }
                Came::Moves(_) => {}
            }
        }
        any
    }

    /// The events to show, and the globe of them, keeping the one selected if it's still there.
    fn build(&mut self) {
        let picked = self
            .selected()
            .map(|event| (event.layer, event.title.clone()));
        let each = if self.layer.is_some() {
            usize::MAX
        } else {
            EACH
        };
        let layers = Layer::ALL
            .into_iter()
            .filter(|layer| self.layer.is_none_or(|l| l == *layer));
        self.shown = layers
            .filter_map(|layer| self.events.get(&layer)?.as_ref().ok())
            .flat_map(|events| events.iter().filter(|event| event.level > 0.0).take(each))
            .cloned()
            .collect();
        let spot = |lat, lon| Spot { lat, lon, up: 0.0 };
        let mut features: Vec<Feature> = (self.shown.iter())
            .map(|event| Feature {
                shapes: vec![Shape::Place(spot(event.lat, event.lon))],
                name: event.title.clone(),
                value: Some(event.level),
                color: Some(color(event.layer)),
                open: None,
            })
            .collect();
        features.extend(geo::countries().iter().map(|country| {
            let rings = country.rings.iter();
            let rings = rings.map(|ring| ring.iter().map(|&(lon, lat)| spot(lat, lon)).collect());
            Feature {
                shapes: vec![Shape::Area(rings.collect())],
                name: country.name.to_owned(),
                value: None,
                color: Some(
                    self.moves
                        .get(country.code)
                        .map_or(UNMARKED, |at| shade(*at)),
                ),
                open: None,
            }
        }));
        self.globe = Globe {
            features,
            ..Globe::default()
        };
        self.camera.selected = picked.and_then(|(layer, title)| {
            (self.shown.iter()).position(|event| event.layer == layer && event.title == title)
        });
        if !self.turned && !self.shown.is_empty() {
            self.turned = true;
            self.camera.select(&self.globe, 0);
        }
        self.count += 1;
    }

    /// The event selected, or else the first: what the list shows selected.
    fn selected(&self) -> Option<&geo::Event> {
        self.shown.get(self.camera.selected.unwrap_or(0))
    }

    /// Charts the event selected, where it's a price of its own, as odds are: else the first
    /// market it touches.
    fn chart(&self) -> Cmd {
        let Some(event) = self.selected() else {
            return none_yet();
        };
        if !event.symbol.is_empty() {
            return Cmd::Chart(event.symbol.clone(), None, true);
        }
        let mut touched = geo::touches(event)
            .into_iter()
            .flat_map(|(_, symbols)| symbols);
        match touched.next() {
            Some(symbol) => Cmd::Chart(symbol.to_owned(), None, true),
            None => Cmd::Say(format!("{} touches no market of the library", place(event))),
        }
    }

    /// The news of where the event selected is.
    fn news(&self) -> Cmd {
        let Some(event) = self.selected() else {
            return none_yet();
        };
        let topic = format!("search:\"{}\"", place(event));
        Cmd::Show(json!({"pane": "news", "topic": topic}))
    }

    /// The page the event selected is from, in a browser pane.
    fn source(&self, offline: bool) -> Cmd {
        match self.selected() {
            None => none_yet(),
            Some(event) if event.link.is_empty() => Cmd::Say("It has no link.".into()),
            Some(_) if offline => Cmd::Say("Offline: its source can't be opened.".into()),
            Some(event) => Cmd::Show(json!({"pane": "browser", "url": event.link})),
        }
    }

    /// The page of the country the event selected is in.
    fn country(&self) -> Cmd {
        match self.selected() {
            None => none_yet(),
            Some(event) if event.country.is_empty() => Cmd::Say(format!(
                "{} is in no country: at sea, or off any border",
                place(event)
            )),
            Some(event) => Cmd::Show(json!({"pane": "country", "code": event.country})),
        }
    }

    /// Claude Code asked for today's brief, starting from the country of the event selected.
    fn brief(&self, offline: bool) -> Cmd {
        if offline {
            return Cmd::Say("Offline: the brief's sources can't be read.".into());
        }
        let at = self.selected().map(|event| event.country);
        crate::brief::open(at.filter(|code| !code.is_empty()))
    }

    /// Shows the next layer alone, or after the last, all.
    fn next_layer(&mut self) {
        let at = self
            .layer
            .and_then(|l| Layer::ALL.iter().position(|x| *x == l));
        self.layer = match at {
            None => Some(Layer::ALL[0]),
            Some(at) => Layer::ALL.get(at + 1).copied(),
        };
        (self.camera.selected, self.turned) = (None, false);
        self.build();
    }
}

impl View for World {
    fn key(&self) -> &'static str {
        "globe"
    }

    fn title(&self, _: &Shared) -> String {
        match self.layer {
            Some(layer) => format!("Globe, {}", layer.title()),
            None => "Globe".into(),
        }
    }

    fn actions(&self) -> &'static [Action] {
        KEYS
    }

    /// `]` and `[` or `j` and `k` go from event to event, `l` shows one layer or all, Enter, `n`,
    /// `o` and `c` chart what the one selected touches, show its news, its source and its
    /// country, and `b` asks for a brief that starts from it. The rest moves the globe.
    fn on_key(&mut self, key: KeyEvent, shared: &mut Shared) -> Cmd {
        let count = self.shown.len();
        match key.code {
            KeyCode::Char(']' | '[' | 'j' | 'k') if count == 0 => return none_yet(),
            KeyCode::Char(']' | 'j') => self.camera.step(&self.globe, 1, count),
            KeyCode::Char('[' | 'k') => self.camera.step(&self.globe, -1, count),
            KeyCode::Char('l') => self.next_layer(),
            KeyCode::Char('r') => {
                self.asked = None;
                return Cmd::Say("Asking for the world's events again…".into());
            }
            KeyCode::Enter => return self.chart(),
            KeyCode::Char('n') => return self.news(),
            KeyCode::Char('o') => return self.source(shared.offline),
            KeyCode::Char('c') => return self.country(),
            KeyCode::Char('b') => return self.brief(shared.offline),
            code => {
                self.camera.on_key(code, &self.globe, &shared.tx);
            }
        }
        Cmd::None
    }

    /// In the list, a click selects an event and one on the event selected charts it; elsewhere
    /// a drag turns the globe and the wheel zooms it.
    fn on_mouse(&mut self, mouse: MouseEvent, _: &mut Shared) -> Cmd {
        if !self.listed.contains((mouse.column, mouse.row).into()) {
            self.camera.on_mouse(mouse);
            return Cmd::None;
        }
        self.list.state.select(self.camera.selected);
        let again = self.list.on_mouse(mouse, self.shown.len());
        if let Some(at) = self.list.state.selected()
            && Some(at) != self.camera.selected
        {
            self.camera.select(&self.globe, at);
        }
        match again {
            Some(true) => self.chart(),
            _ => Cmd::None,
        }
    }

    fn tend(&mut self, shared: &mut Shared) -> bool {
        let came = self.tiles.as_mut().is_some_and(Tiles::take);
        let mut changed = self.camera.tend() | came;
        let mut build = self.take(shared);
        if !self.looked {
            self.looked = true;
            if let Some((at, kept)) = kept(shared, MOVES)
                && let Ok(moves) = serde_json::from_value::<HashMap<String, f64>>(kept)
                && self.moves.is_empty()
            {
                (self.moves, self.kept, build) = (moves, Some(at), true);
            }
        }
        if build {
            self.build();
            changed = true;
        }
        if self.asked.is_none_or(|at| at.elapsed() >= EVERY) {
            self.ask(shared);
        }
        changed
    }

    fn saved(&self, _: &Shared) -> Value {
        json!({"layer": self.layer.map(Layer::key), "map": self.camera.map.name()})
    }

    fn shows(&self, saved: &Value) -> bool {
        saved["layer"].as_str().and_then(Layer::named) == self.layer
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, focused: bool, shared: &mut Shared) {
        self.listed = Rect::default();
        if area.height < 4 {
            return;
        }
        let [map, list] = match area.width >= LIST * 2 {
            true => Layout::horizontal([Constraint::Fill(1), Constraint::Length(LIST)])
                .spacing(1)
                .areas(area),
            false => [area, Rect::default()],
        };
        let [picture, about, legend, credit] = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .areas(map);

        let view = self.camera.view;
        let key = format!(
            "{} {:.5} {:.5} {:.3} {} {:?} {:?} {}",
            self.count,
            view.lat,
            view.lon,
            self.camera.zoom(),
            view.tilt,
            self.camera.map,
            self.camera.selected,
            self.tiles.as_ref().map_or(0, |tiles| tiles.version),
        );
        let tiles = (self.tiles).get_or_insert_with(|| Tiles::new(shared.tx.clone()));
        let (globe, camera) = (&self.globe, &mut self.camera);
        self.pictures
            .picture(frame, picture, (0, key), |width, height| {
                globe::render(globe, camera, tiles, width, height)
            });

        let event = self.camera.selected.and_then(|at| self.shown.get(at));
        let line = match event {
            Some(event) => about_line(event),
            None => Line::styled(waiting(&self.events, self.shown.len()), MUTED),
        };
        frame.render_widget(Paragraph::new(line), about);
        frame.render_widget(Paragraph::new(legend_line(self.layer)), legend);
        // How old the moves are first, as a narrow pane cuts the end off.
        let kept = self
            .kept
            .map(|at| format!("stock markets {}", kept_line(at, shared.offline)));
        let mut said: Vec<String> = kept.into_iter().collect();
        said.extend(event.map(|event| event.layer.credit().to_owned()));
        said.push(self.camera.map.name().to_owned());
        said.extend(
            Some(self.camera.map.credit())
                .filter(|c| !c.is_empty())
                .map(str::to_owned),
        );
        let said = Paragraph::new(said.join(" · ")).style(Style::new().fg(MUTED));
        frame.render_widget(said, credit);

        if list.is_empty() {
            return;
        }
        let today = now();
        let rows = (self.shown.iter())
            .map(|event| {
                let dot = Span::styled("●", Style::new().fg(rgb(color(event.layer))));
                vec![
                    Cell::from(dot),
                    muted(ago(((today - event.at).max(0) / SECOND) as f64)),
                    Cell::from(event.title.clone()),
                ]
            })
            .collect();
        let columns = vec![
            (Cell::from(""), Constraint::Length(1), 0),
            (Cell::from("when"), Constraint::Length(6), 1),
            (
                Cell::from("what, the most serious first"),
                Constraint::Min(16),
                0,
            ),
        ];
        self.list.state.select(self.camera.selected);
        self.list.draw(frame, list, focused, columns, rows);
        self.listed = list;
    }
}

/// Each country's stock market's move today, in percent, by its ISO code: the first index of
/// the library's of each.
pub fn moves() -> Result<HashMap<String, f64>, String> {
    let indices: Vec<(&str, &str)> = (geo::countries().iter())
        .filter_map(|country| Some((country.code, geo::market(Category::Indices, country.code)?)))
        .collect();
    let symbols: Vec<&str> = indices.iter().map(|(_, symbol)| *symbol).collect();
    let quotes = yahoo::quote(&symbols)?;
    let by_symbol: HashMap<&str, f64> = (quotes.iter())
        .map(|quote| (quote.symbol.as_str(), quote.change))
        .collect();
    let moved = indices.iter().filter_map(|(code, symbol)| {
        let change = by_symbol.get(symbol).filter(|change| change.is_finite())?;
        Some(((*code).to_owned(), *change))
    });
    Ok(moved.collect())
}

/// What a key that acts on an event says while none is shown.
fn none_yet() -> Cmd {
    Cmd::Say("No event is shown yet.".into())
}

/// Where `event` is, by name: its strait or coast, else its country, else its title.
fn place(event: &geo::Event) -> &str {
    match (event.place, geo::country(event.country)) {
        ("", Some(country)) => country.name,
        ("", None) => &event.title,
        (place, _) => place,
    }
}

/// A layer's color, on the globe and in the list.
fn color(layer: Layer) -> [u8; 3] {
    match layer {
        Layer::War => [0xFF, 0x5C, 0x39],
        Layer::Reports => [0xFF, 0xB0, 0x3B],
        Layer::Disasters => [0xFF, 0xE8, 0x6E],
        Layer::Straits => [0x5E, 0xD6, 0xF0],
        Layer::Warnings => [0xC3, 0x8E, 0xFF],
        Layer::Odds => [0x7C, 0xF2, 0xA6],
    }
}

/// A layer's name in the legend.
fn short(layer: Layer) -> &'static str {
    match layer {
        Layer::War => "wars",
        Layer::Reports => "reports",
        Layer::Disasters => "disasters",
        Layer::Straits => "straits",
        Layer::Warnings => "warnings",
        Layer::Odds => "odds",
    }
}

/// A country's color for its stock market's move.
fn shade(change: f64) -> [u8; 3] {
    match Scale::Around(MOVE).style(change).bg {
        Some(Color::Rgb(r, g, b)) => [r, g, b],
        _ => UNMARKED,
    }
}

fn rgb([r, g, b]: [u8; 3]) -> Color {
    Color::Rgb(r, g, b)
}

/// The event selected: what, when, and the markets it touches.
fn about_line(event: &geo::Event) -> Line<'static> {
    let since = ago(((now() - event.at).max(0) / SECOND) as f64);
    let symbols: Vec<&str> = (geo::touches(event).into_iter())
        .flat_map(|(_, symbols)| symbols)
        .collect();
    let touches = match symbols.is_empty() {
        true => "touches no market of the library".to_owned(),
        false => format!("touches {}", symbols.join(" ")),
    };
    Line::from(vec![
        Span::styled("▸ ", Style::new().fg(rgb(color(event.layer)))),
        Span::raw(event.title.clone()),
        Span::styled(
            format!(" · {since} ago · {touches}"),
            Style::new().fg(MUTED),
        ),
    ])
}

/// Says what it waits for, or why there's nothing, or how to go through what there is.
fn waiting(events: &HashMap<Layer, Result<Vec<geo::Event>, String>>, shown: usize) -> String {
    if shown > 0 {
        return format!("] [ go through its {shown} events · ↵ charts what one touches");
    }
    let failed: Vec<String> = (Layer::ALL.iter())
        .filter_map(|layer| {
            Some(format!(
                "{}: {}",
                short(*layer),
                events.get(layer)?.as_ref().err()?
            ))
        })
        .collect();
    match (events.len(), failed.is_empty()) {
        (0, _) => "Asking for the world's events…".into(),
        (_, true) => "Nothing serious happening.".into(),
        (_, false) => format!("Couldn't be had: {}", failed.join("; ")),
    }
}

/// The colors of the countries' moves, and of the layers shown.
fn legend_line(layer: Option<Layer>) -> Line<'static> {
    let muted = Style::new().fg(MUTED);
    let mut spans = vec![Span::styled(format!("stock market today −{MOVE}% "), muted)];
    spans.extend(heat::legend(Scale::Around(MOVE)));
    spans.push(Span::styled(format!(" +{MOVE}%  "), muted));
    for shown in Layer::ALL
        .into_iter()
        .filter(|l| layer.is_none_or(|x| x == *l))
    {
        spans.push(Span::styled(" ●", Style::new().fg(rgb(color(shown)))));
        spans.push(Span::styled(format!(" {}", short(shown)), muted));
    }
    Line::from(spans)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(layer: Layer, title: &str, level: f64) -> geo::Event {
        geo::Event {
            layer,
            at: now(),
            lat: 26.3,
            lon: 56.9,
            country: "",
            place: "Strait of Hormuz",
            title: title.into(),
            level,
            link: "https://example.com/hormuz".into(),
            symbol: String::new(),
        }
    }

    fn came(world: &mut World, layer: Layer, events: Vec<geo::Event>) {
        world.events.insert(layer, Ok(events));
        world.build();
    }

    #[test]
    fn events_come_first_and_the_selected_one_stays_when_more_come() {
        let mut world = World::open(&json!({}));
        assert_eq!(world.globe.features.len(), geo::countries().len());
        came(
            &mut world,
            Layer::Straits,
            vec![event(Layer::Straits, "Hormuz", 0.9)],
        );
        assert_eq!(world.camera.selected, Some(0), "it turns to the first");
        let war = vec![
            event(Layer::War, "Ukraine", 1.0),
            event(Layer::War, "calm", 0.0),
        ];
        came(&mut world, Layer::War, war);
        let titles: Vec<&str> = world.shown.iter().map(|e| e.title.as_str()).collect();
        assert_eq!(
            titles,
            ["Ukraine", "Hormuz"],
            "by layer, and nothing of no level"
        );
        assert_eq!(
            world.camera.selected,
            Some(1),
            "Hormuz is still the one selected"
        );
        assert_eq!(world.globe.features[1].name, "Hormuz");
        assert!(matches!(world.globe.features[2].shapes[0], Shape::Area(_)));
    }

    #[test]
    fn it_charts_what_an_event_touches_and_shows_its_news_and_source() {
        let mut world = World::open(&json!({"layer": "straits", "map": "night"}));
        assert!(matches!(world.chart(), Cmd::Say(_)), "nothing yet");
        came(
            &mut world,
            Layer::Straits,
            vec![event(Layer::Straits, "Hormuz", 0.9)],
        );
        assert!(matches!(world.chart(), Cmd::Chart(symbol, None, true) if symbol == "BZ=F"));
        let Cmd::Show(news) = world.news() else {
            panic!("no news")
        };
        assert_eq!(
            news,
            json!({"pane": "news", "topic": "search:\"Strait of Hormuz\""})
        );
        let Cmd::Show(source) = world.source(false) else {
            panic!("no source")
        };
        assert_eq!(
            source,
            json!({"pane": "browser", "url": "https://example.com/hormuz"})
        );
        assert!(matches!(world.source(true), Cmd::Say(_)), "not offline");
        assert!(matches!(world.country(), Cmd::Say(_)), "Hormuz is at sea");
        world.next_layer();
        assert_eq!(world.layer, Some(Layer::Warnings));
        assert!(world.shown.is_empty(), "no warnings came");
        world.next_layer();
        assert_eq!(world.layer, Some(Layer::Odds));
        let odds = geo::Event {
            symbol: "odds:KXCANAL-29".into(),
            country: "PA",
            ..event(Layer::Odds, "Canal", 0.5)
        };
        came(&mut world, Layer::Odds, vec![odds]);
        let charted =
            |cmd: Cmd| matches!(cmd, Cmd::Chart(symbol, None, true) if symbol == "odds:KXCANAL-29");
        assert!(charted(world.chart()), "odds chart themselves");
        let page = json!({"pane": "country", "code": "PA"});
        assert!(matches!(world.country(), Cmd::Show(shown) if shown == page));
        let Cmd::Show(brief) = world.brief(false) else {
            panic!("no brief")
        };
        assert_eq!(brief["pane"], "claude");
        assert!(
            brief["prompt"]
                .as_str()
                .unwrap()
                .contains("Start from 🇵🇦 Panama (PA)")
        );
        assert!(matches!(world.brief(true), Cmd::Say(_)), "not offline");
        world.next_layer();
        assert_eq!(world.layer, None, "after the last, all");
        assert_eq!(world.shown.len(), 2);
    }

    #[test]
    fn a_country_is_the_color_of_its_market_s_move() {
        assert_eq!(
            shade(MOVE * 3.0),
            shade(MOVE),
            "as far as MOVE is the fullest"
        );
        assert_ne!(shade(1.0), shade(-1.0));
        let mut world = World::open(&json!({}));
        world.moves = HashMap::from([("JP".to_owned(), 1.5)]);
        world.build();
        let japan = (world.globe.features.iter())
            .find(|f| f.name == "Japan")
            .unwrap();
        assert_eq!(japan.color, Some(shade(1.5)));
        let chad = (world.globe.features.iter())
            .find(|f| f.name == "Chad")
            .unwrap();
        assert_eq!(chad.color, Some(UNMARKED));
    }
}
