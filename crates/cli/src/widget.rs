//! A project's widgets: `widgets/NAME.json` says how to run a program of the project's, which
//! prints what to draw, a frame of JSON a line, and a pane shows the last one.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use quantika_core::time::SECOND;
use quantika_core::{Bar, Price, Qty};
use quantika_run::project::{self, Asked};
use serde_json::Value;

use crate::globe::{Feature, Globe, Map, Shape, Spot, View};
use crate::surface::Mesh;

/// The folder in a project with its widgets.
pub const FOLDER: &str = "widgets";

/// The most lines a chart of lines has, each with a color of its own.
pub const MOST_SERIES: usize = 6;

/// How long `widget check` waits for a first frame.
const CHECK_WAIT: Duration = Duration::from_secs(120);

pub const USAGE: &str = "widget [check NAME | --help]
         The project's widgets, in widgets/: lists them, or runs NAME until its first frame
         and says what's wrong with it. --help tells how to write one.";

pub const HELP: &str = r##"A widget is a pane that shows what a program of the project's draws. widgets/NAME.json,
NAME in letters, digits, - and _, says how to run it:

  {"title": "Crypto returns", "about": "The top 20 by volume, over 7 periods",
   "run": ["python3", "widgets/crypto_returns.py"], "every": 300}

It runs in the project's folder. Each line it prints is a frame, all of what to draw, as JSON,
and the pane shows the last one: a program that keeps printing is live. One that ends is run
again "every" seconds later, or not without it. What it prints to stderr shows in the pane if
it fails. The pane runs it again when its JSON, or a file of the project's that "run" names,
changes, and with r.

A frame:

  {"title": "…", "at": 1798128000, "charts": [CHART, …]}

"at", if you like, is when its data is from, in unix seconds: the pane's title says it, and how
long ago. Its charts share the pane, side by side when it's wide and else stacked. Each has a
"type", a "title" if you like, and a "format" for its numbers: "number" (the default), "percent"
(0.052 shows as +5.20%), "price" (the decimals a price needs: 61,234.50, 0.001846) or "compact"
(12.3K, 4.5M).

  line, area  "series": [{"name": "BTC", "points": [[x, y], …]}, …], at most 6, and
              "x": "time" when x is unix seconds. A null y is a gap.
  candles     "bars": [[unix seconds, open, high, low, close, volume or nothing], …]
  bars        "labels": ["BTC", …], "values": [0.015, …]: a bar each, from zero
  heatmap     "rows": [name, …], "columns": [name, …], "values": [[number or null, …], …], a
              row each; "scale": "diverging" (green over zero, red under) or "sequential"
              (least to most), diverging by default when a value is under zero; "by":
              "column" gives each column a scale of its own, for periods of different lengths
  table       "columns": [name, …], "rows": [[text or number, …], …]; "formats": [format or
              null, …], a column each, else the chart's; "open": [OPEN or null, …], a row each:
              what Enter opens on the row selected
  stat        "items": [{"label": "BTC", "value": 61234.5, "change": 0.012}, …]: big numbers,
              each with its change as a fraction if you like
  text        "lines": ["…", …]
  surface     "x": [number, …], "y": [number, …], "values": [[number or null, …], …], a row for
              each y with a value for each x, both in order from the least: a surface in 3D,
              which the arrows turn and space spins; "names": ["strike", "days"] for its axes
  globe       "geojson": a GeoJSON FeatureCollection, Feature or geometry: Points, LineStrings,
              Polygons and their Multi kinds, at [lon, lat] or [lon, lat, metres up]. A
              feature's "properties" may give its "name", a "value", which stands a point as a
              column as tall as it and colors any feature by it, a "color", as "#ff9933", and
              an "open", an OPEN that Enter opens once ] or [ selects the feature.
              "map": "satellite" (the default), "streets", "terrain", "night" or "plain" (no
              tiles); "view": {"lat": 40.7, "lon": -74, "zoom": 10, "tilt": 45}, the zoom as web
              maps count it, 0 to 19, the whole Earth without one, and the tilt from 0 (straight
              down) to 60. The Earth in 3D, of map tiles: a drag or the arrows move it, the wheel
              and + - zoom, t tips it, m changes the map, ] [ go from feature to feature, 0 goes
              back to its view and space spins it
  svg         "svg": "<svg …>…</svg>": any chart drawn elsewhere, as with matplotlib
  png         "path": "widgets/out.png": a picture, in the project

An OPEN is a symbol, as "binance:BTCUSDT" or "SPY", which Enter charts, or a pane as saved,
which Enter shows: {"pane": "chart", "symbol": "SPY"}, of chart, markets, surface, options,
tape, book, liquidity, footprint, correlation, signals, economy, calendar, globe, country or
widget. No other pane
opens from a frame.

For example, a heatmap of returns:

  {"title": "Returns", "charts": [{"type": "heatmap", "format": "percent",
   "rows": ["BTC", "ETH"], "columns": ["1d", "1w"], "values": [[0.012, -0.034], [0.021, null]]}]}

and a globe of exchanges, each a column of its index's day:

  {"charts": [{"type": "globe", "format": "percent", "view": {"lat": 35, "lon": -20},
   "geojson": {"type": "FeatureCollection", "features": [
    {"type": "Feature", "geometry": {"type": "Point", "coordinates": [-74.01, 40.71]},
     "properties": {"name": "S&P 500", "value": 0.012}},
    {"type": "Feature", "geometry": {"type": "Point", "coordinates": [139.77, 35.68]},
     "properties": {"name": "Nikkei 225", "value": -0.004}}]}}]}

`quantika-cli widget check NAME` runs it until its first frame, and says what's wrong with it.
`quantika-cli bars SYMBOL --json` and `quantika-cli ls --json` give it data, from any venue.
`quantika-cli app open widget '{"widget":"NAME"}'` shows it, in a Quantika terminal. The first
time a project's widgets would run there, Quantika asks the user whether to run them."##;

/// What `widgets/NAME.json` says.
#[derive(Clone, Debug, PartialEq)]
pub struct Spec {
    pub name: String,
    pub title: String,
    pub about: String,
    /// The program and its arguments.
    pub run: Vec<String>,
    /// How long after it ends it's run again.
    pub every: Option<Duration>,
}

/// A widget's file.
pub fn path(root: &Path, name: &str) -> PathBuf {
    root.join(FOLDER).join(format!("{name}.json"))
}

/// Whether `name` can be a widget's: no way out of its folder.
fn named(name: &str) -> bool {
    let allowed = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    !name.is_empty() && name.chars().all(allowed)
}

/// The project's widgets by name, each or why it can't run.
pub fn specs(root: &Path) -> Vec<(String, Result<Spec, String>)> {
    let Ok(entries) = fs::read_dir(root.join(FOLDER)) else {
        return Vec::new();
    };
    let mut names: Vec<String> = (entries.flatten())
        .filter_map(|entry| {
            Some(
                entry
                    .file_name()
                    .to_str()?
                    .strip_suffix(".json")?
                    .to_owned(),
            )
        })
        .filter(|name| named(name))
        .collect();
    names.sort();
    (names.into_iter())
        .map(|name| {
            let spec = spec(root, &name);
            (name, spec)
        })
        .collect()
}

/// The widget `name` of the project in `root`.
pub fn spec(root: &Path, name: &str) -> Result<Spec, String> {
    if !named(name) {
        return Err(format!(
            "{name:?} isn't a widget's name: letters, digits, - and _"
        ));
    }
    let file = format!("{FOLDER}/{name}.json");
    let text = fs::read_to_string(path(root, name)).map_err(|err| format!("{file}: {err}"))?;
    let json: Value = serde_json::from_str(&text).map_err(|err| format!("{file}: {err}"))?;
    let run: Vec<String> = (json["run"].as_array().into_iter().flatten())
        .map(|word| word.as_str().map(str::to_owned))
        .collect::<Option<_>>()
        .unwrap_or_default();
    if run.is_empty() {
        return Err(format!(
            "{file}: \"run\" isn't a program and its arguments, as [\"python3\", \"{FOLDER}/{name}.py\"]"
        ));
    }
    let every = match &json["every"] {
        Value::Null => None,
        every => Some(
            (every.as_f64())
                .filter(|secs| *secs >= 1.0 && secs.is_finite())
                .map(Duration::from_secs_f64)
                .ok_or_else(|| format!("{file}: \"every\" isn't seconds, 1 or more"))?,
        ),
    };
    let text = |key: &str| json[key].as_str().map(str::to_owned);
    Ok(Spec {
        title: text("title").unwrap_or_else(|| name.to_owned()),
        about: text("about").unwrap_or_default(),
        name: name.to_owned(),
        run,
        every,
    })
}

/// Starts `spec`'s program in the project in `root`, in a process group of its own.
pub fn start(root: &Path, spec: &Spec) -> Result<Asked, String> {
    let args: Vec<&str> = spec.run[1..].iter().map(String::as_str).collect();
    // Without the keys the project's connections put in this one's environment.
    project::start_without(Path::new(&spec.run[0]), root, &args, crate::keys::applied())
}

/// The files of the project's that its program reads, as far as `run` names them: they and its
/// JSON changing runs it again.
pub fn files(root: &Path, spec: &Spec) -> Vec<PathBuf> {
    let named = spec.run.iter().map(|word| root.join(word));
    let named = named.filter(|path| path.starts_with(root) && path.is_file());
    std::iter::once(path(root, &spec.name))
        .chain(named)
        .collect()
}

/// All of what to draw.
#[derive(Debug, PartialEq)]
pub struct Frame {
    pub title: Option<String>,
    pub charts: Vec<Chart>,
    /// When its data is from, in unix seconds, if it says.
    pub at: Option<i64>,
}

/// What a table's row, or a place on a globe, opens on Enter: a symbol's chart, or a pane, as
/// saved.
#[derive(Clone, Debug, PartialEq)]
pub enum Open {
    Symbol(String),
    Pane(Value),
}

/// The panes a frame may open: those that only show data. What runs programs, trades, types or
/// signs in, such as a terminal, a live run or the browser, is never opened from a frame.
pub const OPENS: [&str; 17] = [
    "chart",
    "markets",
    "surface",
    "options",
    "tape",
    "book",
    "liquidity",
    "footprint",
    "correlation",
    "basket",
    "charts",
    "signals",
    "economy",
    "calendar",
    "globe",
    "country",
    "widget",
];

#[derive(Debug, PartialEq)]
pub struct Chart {
    pub title: Option<String>,
    pub format: Format,
    pub kind: Kind,
}

/// How a chart's numbers read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Format {
    Number,
    /// A fraction, as a percentage.
    Percent,
    Price,
    Compact,
}

#[derive(Debug, PartialEq)]
pub enum Kind {
    /// Lines, filled under when `area`, over x in unix seconds when `time`.
    Lines {
        series: Vec<Series>,
        area: bool,
        time: bool,
    },
    Candles(Vec<Bar>),
    Bars {
        labels: Vec<String>,
        values: Vec<f64>,
    },
    /// A value a row and a column, NaN for none; sequential, diverging or as the values say,
    /// over all of them or over each column.
    Heatmap {
        rows: Vec<String>,
        columns: Vec<String>,
        values: Vec<Vec<f64>>,
        sequential: Option<bool>,
        by_column: bool,
    },
    /// Rows of cells, each column's numbers in its format, and what each row opens.
    Table {
        columns: Vec<String>,
        rows: Vec<Vec<Cell>>,
        formats: Vec<Format>,
        open: Vec<Option<Open>>,
    },
    Stat(Vec<Stat>),
    Text(Vec<String>),
    Svg(String),
    /// A picture, in the project.
    Png(PathBuf),
    /// A value over x and y, and what x and y are called.
    Surface {
        mesh: Mesh,
        names: [String; 2],
    },
    Globe(Globe),
}

#[derive(Debug, PartialEq)]
pub struct Series {
    pub name: String,
    pub points: Vec<(f64, f64)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    Text(String),
    Number(f64),
}

#[derive(Debug, PartialEq)]
pub struct Stat {
    pub label: String,
    pub value: Cell,
    pub change: Option<f64>,
}

type Read<T> = Result<T, String>;

/// The frame a line says, or what's wrong with it, where.
pub fn frame(line: &str) -> Read<Frame> {
    let json: Value = serde_json::from_str(line).map_err(|err| format!("not JSON: {err}"))?;
    if !json.is_object() {
        return Err("a frame is an object: {\"charts\": [CHART, …]}".into());
    }
    let charts = (list(&json["charts"], "charts")?.iter().enumerate())
        .map(|(at, one)| chart(one).map_err(|why| format!("charts[{at}]: {why}")))
        .collect::<Read<_>>()?;
    let title = json["title"].as_str().map(str::to_owned);
    let at = match &json["at"] {
        Value::Null => None,
        at => match number(at, "at")? {
            // To 2100: one in milliseconds is refused, not shown as the year 57000.
            at if (0.0..4.1e9).contains(&at) => Some(at as i64),
            at => return Err(format!("at {at} isn't unix seconds: in milliseconds?")),
        },
    };
    Ok(Frame { title, charts, at })
}

/// The format `name` says, the default without one.
fn format_named(name: Option<&str>) -> Read<Format> {
    match name {
        None | Some("number") => Ok(Format::Number),
        Some("percent") => Ok(Format::Percent),
        Some("price") => Ok(Format::Price),
        Some("compact") => Ok(Format::Compact),
        Some(other) => Err(format!(
            "no format {other:?}: number, percent, price or compact"
        )),
    }
}

/// What `json`, found at `what`, opens: a symbol, as `binance:BTCUSDT`, or a pane that only
/// shows data, as `{"pane": "chart", "symbol": "SPY"}`.
fn open(json: &Value, what: &str) -> Read<Option<Open>> {
    match json {
        Value::Null => Ok(None),
        Value::String(symbol) if quantika_run::commands::symbol_like(symbol) => {
            Ok(Some(Open::Symbol(symbol.clone())))
        }
        Value::Object(state) => match state.get("pane").and_then(Value::as_str) {
            Some(kind) if OPENS.contains(&kind) => Ok(Some(Open::Pane(json.clone()))),
            kind => Err(format!(
                "{what} opens no pane a frame may: \"pane\" is {}, not {}",
                OPENS.join(", "),
                kind.map_or("missing".into(), |kind| format!("{kind:?}"))
            )),
        },
        _ => Err(format!(
            "{what} is a symbol, as \"binance:BTCUSDT\", or a pane, as {{\"pane\": \"chart\", …}}"
        )),
    }
}

const TYPES: &str =
    "line, area, candles, bars, heatmap, surface, globe, table, stat, text, svg or png";

fn chart(json: &Value) -> Read<Chart> {
    let format = format_named(json["format"].as_str())?;
    let kind = match json["type"].as_str() {
        Some(kind @ ("line" | "area")) => lines(json, kind == "area")?,
        Some("candles") => {
            let bars = list(&json["bars"], "bars")?.iter().enumerate();
            Kind::Candles(bars.map(|(at, bar)| candle(bar, at)).collect::<Read<_>>()?)
        }
        Some("bars") => {
            let labels = strings(&json["labels"], "labels")?;
            let values = numbers(&json["values"], "values", false)?;
            if labels.len() != values.len() {
                let (labels, values) = (labels.len(), values.len());
                return Err(format!("{labels} labels but {values} values"));
            }
            Kind::Bars { labels, values }
        }
        Some("heatmap") => heatmap(json)?,
        Some("surface") => surface(json)?,
        Some("globe") => Kind::Globe(globe_of(json)?),
        Some("table") => {
            let columns = strings(&json["columns"], "columns")?;
            let rows = (list(&json["rows"], "rows")?.iter().enumerate())
                .map(|(at, row)| {
                    let what = format!("rows[{at}]");
                    let cells = list(row, &what)?;
                    if cells.len() != columns.len() {
                        let (cells, columns) = (cells.len(), columns.len());
                        return Err(format!("{what} has {cells} cells, for {columns} columns"));
                    }
                    Ok(cells.iter().map(cell).collect())
                })
                .collect::<Read<Vec<_>>>()?;
            let formats = match &json["formats"] {
                Value::Null => vec![format; columns.len()],
                formats => {
                    let names = list(formats, "formats")?;
                    if names.len() != columns.len() {
                        let (names, columns) = (names.len(), columns.len());
                        return Err(format!("{names} formats, for {columns} columns"));
                    }
                    (names.iter().enumerate())
                        .map(|(at, name)| match name {
                            Value::Null => Ok(format),
                            name => format_named(Some(name.as_str().unwrap_or("?")))
                                .map_err(|why| format!("formats[{at}]: {why}")),
                        })
                        .collect::<Read<_>>()?
                }
            };
            let open = match &json["open"] {
                Value::Null => vec![None; rows.len()],
                opens => {
                    let opens = list(opens, "open")?;
                    if opens.len() != rows.len() {
                        let (opens, rows) = (opens.len(), rows.len());
                        return Err(format!("{opens} in \"open\", for {rows} rows"));
                    }
                    (opens.iter().enumerate())
                        .map(|(at, one)| open(one, &format!("open[{at}]")))
                        .collect::<Read<_>>()?
                }
            };
            Kind::Table {
                columns,
                rows,
                formats,
                open,
            }
        }
        Some("stat") => {
            let items = (list(&json["items"], "items")?.iter().enumerate())
                .map(|(at, item)| {
                    let what = format!("items[{at}]");
                    let change = match &item["change"] {
                        Value::Null => None,
                        change => Some(number(change, &format!("{what}.change"))?),
                    };
                    Ok(Stat {
                        label: item["label"].as_str().unwrap_or_default().to_owned(),
                        value: cell(&item["value"]),
                        change,
                    })
                })
                .collect::<Read<_>>()?;
            Kind::Stat(items)
        }
        Some("text") => Kind::Text(strings(&json["lines"], "lines")?),
        Some("svg") => match json["svg"].as_str() {
            Some(svg) if svg.trim_start().starts_with('<') => Kind::Svg(svg.to_owned()),
            _ => return Err("\"svg\" isn't an SVG document: \"<svg …>…</svg>\"".into()),
        },
        Some("png") => match json["path"].as_str() {
            Some(path) if !path.is_empty() => Kind::Png(PathBuf::from(path)),
            _ => return Err("\"path\" isn't a picture's file, in the project".into()),
        },
        Some(other) => return Err(format!("no type {other:?}: {TYPES}")),
        None => return Err(format!("no \"type\": {TYPES}")),
    };
    let title = json["title"].as_str().map(str::to_owned);
    Ok(Chart {
        title,
        format,
        kind,
    })
}

fn lines(json: &Value, area: bool) -> Read<Kind> {
    let series = list(&json["series"], "series")?;
    if series.len() > MOST_SERIES {
        let count = series.len();
        return Err(format!(
            "{count} series: at most {MOST_SERIES}, for each to keep a color of its own"
        ));
    }
    let series = (series.iter().enumerate())
        .map(|(at, one)| {
            let what = format!("series[{at}].points");
            let points = (list(&one["points"], &what)?.iter().enumerate())
                .filter_map(|(at, point)| match point.as_array().map(Vec::as_slice) {
                    Some([_, y]) if y.is_null() => None,
                    Some([x, y]) => {
                        let what = format!("{what}[{at}]");
                        Some(number(x, &what).and_then(|x| Ok((x, number(y, &what)?))))
                    }
                    _ => Some(Err(format!("{what}[{at}] isn't [x, y]"))),
                })
                .collect::<Read<_>>()?;
            let name = one["name"].as_str().unwrap_or_default().to_owned();
            Ok(Series { name, points })
        })
        .collect::<Read<_>>()?;
    let time = match json["x"].as_str() {
        None | Some("number") => false,
        Some("time") => true,
        Some(other) => return Err(format!("no \"x\" {other:?}: time or number")),
    };
    Ok(Kind::Lines { series, area, time })
}

fn candle(bar: &Value, at: usize) -> Read<Bar> {
    let what = format!("bars[{at}]");
    let parts = list(bar, &what)?;
    if !(5..=6).contains(&parts.len()) {
        return Err(format!(
            "{what} isn't [unix seconds, open, high, low, close, volume or nothing]"
        ));
    }
    let value = |index: usize| number(&parts[index], &format!("{what}[{index}]"));
    let price = |index: usize| value(index).map(Price::from_f64);
    Ok(Bar {
        ts: (value(0)? * SECOND as f64) as i64,
        open: price(1)?,
        high: price(2)?,
        low: price(3)?,
        close: price(4)?,
        volume: Qty::from_f64(match parts.get(5) {
            Some(Value::Null) | None => 0.0,
            Some(_) => value(5)?,
        }),
    })
}

fn heatmap(json: &Value) -> Read<Kind> {
    let rows = strings(&json["rows"], "rows")?;
    let columns = strings(&json["columns"], "columns")?;
    let values = list(&json["values"], "values")?;
    if values.len() != rows.len() {
        let (values, rows) = (values.len(), rows.len());
        return Err(format!("{values} rows of values, for {rows} rows"));
    }
    let values = (values.iter().enumerate())
        .map(|(at, row)| {
            let what = format!("values[{at}]");
            let row = numbers(row, &what, true)?;
            match row.len() == columns.len() {
                true => Ok(row),
                false => Err(format!(
                    "{what} has {} values, for {} columns",
                    row.len(),
                    columns.len()
                )),
            }
        })
        .collect::<Read<_>>()?;
    let sequential = match json["scale"].as_str() {
        None => None,
        Some("sequential") => Some(true),
        Some("diverging") => Some(false),
        Some(other) => {
            return Err(format!("no scale {other:?}: diverging or sequential"));
        }
    };
    let by_column = match json["by"].as_str() {
        None | Some("all") => false,
        Some("column") => true,
        Some(other) => return Err(format!("no \"by\" {other:?}: column or all")),
    };
    Ok(Kind::Heatmap {
        rows,
        columns,
        values,
        sequential,
        by_column,
    })
}

fn surface(json: &Value) -> Read<Kind> {
    let ordered = |what: &str| {
        let values = numbers(&json[what], what, false)?;
        match values.len() >= 2 && values.windows(2).all(|pair| pair[0] < pair[1]) {
            true => Ok(values),
            false => Err(format!(
                "{what} isn't two numbers or more, from the least up"
            )),
        }
    };
    let (xs, ys) = (ordered("x")?, ordered("y")?);
    let rows = list(&json["values"], "values")?;
    if rows.len() != ys.len() {
        let (rows, ys) = (rows.len(), ys.len());
        return Err(format!("{rows} rows of values, for {ys} values of y"));
    }
    let mut zs = Vec::with_capacity(xs.len() * ys.len());
    for (at, row) in rows.iter().enumerate() {
        let what = format!("values[{at}]");
        let row = numbers(row, &what, true)?;
        if row.len() != xs.len() {
            let (row, xs) = (row.len(), xs.len());
            return Err(format!("{what} has {row} values, for {xs} values of x"));
        }
        zs.extend(row);
    }
    let names = match &json["names"] {
        Value::Null => ["x".to_owned(), "y".to_owned()],
        names => match &strings(names, "names")?[..] {
            [x, y] => [x.clone(), y.clone()],
            _ => return Err("names isn't two: [x's, y's]".into()),
        },
    };
    let mesh = Mesh { xs, ys, zs };
    Ok(Kind::Surface { mesh, names })
}

fn globe_of(json: &Value) -> Read<Globe> {
    let map = match json["map"].as_str() {
        None => Map::default(),
        Some(name) => Map::named(name).ok_or_else(|| {
            format!("no map {name:?}: satellite, streets, terrain, night or plain")
        })?,
    };
    let view = match &json["view"] {
        Value::Null => None,
        view => {
            let at = |key: &str| match &view[key] {
                Value::Null => Ok(None),
                value => number(value, &format!("view.{key}")).map(Some),
            };
            let (lat, lon) = (at("lat")?.unwrap_or(0.0), at("lon")?.unwrap_or(0.0));
            if lat.abs() > 90.0 {
                return Err(format!("view.lat {lat} isn't from -90 to 90"));
            }
            Some(View {
                lat,
                lon,
                zoom: at("zoom")?.map(|zoom| zoom.clamp(0.0, 19.0)),
                tilt: at("tilt")?.unwrap_or(0.0).clamp(0.0, 60.0),
            })
        }
    };
    let mut features = Vec::new();
    if !json["geojson"].is_null() {
        geojson(&json["geojson"], "geojson", &mut features)?;
    }
    Ok(Globe {
        features,
        map,
        view,
    })
}

/// The features of a GeoJSON object `json`, found at `what`: a FeatureCollection's, a
/// Feature, or a geometry alone.
fn geojson(json: &Value, what: &str, features: &mut Vec<Feature>) -> Read<()> {
    match json["type"].as_str() {
        Some("FeatureCollection") => {
            let all = list(&json["features"], &format!("{what}.features"))?;
            for (at, one) in all.iter().enumerate() {
                geojson(one, &format!("{what}.features[{at}]"), features)?;
            }
        }
        Some("Feature") => {
            let said = &json["properties"];
            let name = ["name", "label", "title"]
                .iter()
                .find_map(|key| match &said[key] {
                    Value::String(text) => Some(text.clone()),
                    Value::Number(number) => Some(number.to_string()),
                    _ => None,
                })
                .unwrap_or_default();
            let value = match &said["value"] {
                Value::Null => None,
                value => Some(number(value, &format!("{what}.properties.value"))?),
            };
            let color = match &said["color"] {
                Value::Null => None,
                color => Some(rgb(color).ok_or_else(|| {
                    format!("{what}.properties.color isn't a color, as \"#ff9933\"")
                })?),
            };
            let open = open(&said["open"], &format!("{what}.properties.open"))?;
            let mut shapes = Vec::new();
            if !json["geometry"].is_null() {
                geometry(&json["geometry"], &format!("{what}.geometry"), &mut shapes)?;
            }
            features.push(Feature {
                shapes,
                name,
                value,
                color,
                open,
            });
        }
        _ => {
            let mut shapes = Vec::new();
            geometry(json, what, &mut shapes)?;
            features.push(Feature {
                shapes,
                ..Feature::default()
            });
        }
    }
    Ok(())
}

/// The shapes of a GeoJSON geometry `json`, found at `what`.
fn geometry(json: &Value, what: &str, shapes: &mut Vec<Shape>) -> Read<()> {
    let coordinates = &json["coordinates"];
    let at = format!("{what}.coordinates");
    // A list of what `each` reads, each where it is.
    fn each<T>(json: &Value, what: &str, read: impl Fn(&Value, &str) -> Read<T>) -> Read<Vec<T>> {
        (list(json, what)?.iter().enumerate())
            .map(|(at, one)| read(one, &format!("{what}[{at}]")))
            .collect()
    }
    let ring = |json: &Value, what: &str| each(json, what, spot);
    let area = |json: &Value, what: &str| each(json, what, ring);
    match json["type"].as_str() {
        Some("Point") => shapes.push(Shape::Place(spot(coordinates, &at)?)),
        Some("MultiPoint") => {
            shapes.extend(each(coordinates, &at, spot)?.into_iter().map(Shape::Place))
        }
        Some("LineString") => shapes.push(Shape::Path(ring(coordinates, &at)?)),
        Some("MultiLineString") => {
            shapes.extend(each(coordinates, &at, ring)?.into_iter().map(Shape::Path))
        }
        Some("Polygon") => shapes.push(Shape::Area(area(coordinates, &at)?)),
        Some("MultiPolygon") => {
            shapes.extend(each(coordinates, &at, area)?.into_iter().map(Shape::Area))
        }
        Some("GeometryCollection") => {
            let all = list(&json["geometries"], &format!("{what}.geometries"))?;
            for (at, one) in all.iter().enumerate() {
                geometry(one, &format!("{what}.geometries[{at}]"), shapes)?;
            }
        }
        Some(other) => {
            return Err(format!(
                "{what}: no GeoJSON type {other:?}: FeatureCollection, Feature, Point, \
                 LineString, Polygon, their Multi kinds or GeometryCollection"
            ));
        }
        None => return Err(format!("{what}: no GeoJSON \"type\"")),
    }
    Ok(())
}

/// A GeoJSON position: [lon, lat] or [lon, lat, metres up].
fn spot(json: &Value, what: &str) -> Read<Spot> {
    let parts = list(json, what)?;
    if !(2..=3).contains(&parts.len()) {
        return Err(format!("{what} isn't [lon, lat] or [lon, lat, metres up]"));
    }
    let lon = number(&parts[0], &format!("{what}[0]"))?;
    let lat = number(&parts[1], &format!("{what}[1]"))?;
    if lat.abs() > 90.0 || lon.abs() > 360.0 {
        return Err(format!("{what}: [{lon}, {lat}] isn't [lon, lat]"));
    }
    let up = match parts.get(2) {
        Some(up) => number(up, &format!("{what}[2]"))?,
        None => 0.0,
    };
    Ok(Spot { lat, lon, up })
}

/// A color written `#rrggbb`.
fn rgb(json: &Value) -> Option<[u8; 3]> {
    let hex = json
        .as_str()?
        .strip_prefix('#')
        .filter(|hex| hex.len() == 6)?;
    let channel = |at: usize| u8::from_str_radix(hex.get(at..at + 2)?, 16).ok();
    Some([channel(0)?, channel(2)?, channel(4)?])
}

fn list<'a>(value: &'a Value, what: &str) -> Read<&'a Vec<Value>> {
    value
        .as_array()
        .ok_or_else(|| format!("{what} isn't a list"))
}

/// Text, or numbers as text, for names.
fn strings(value: &Value, what: &str) -> Read<Vec<String>> {
    (list(value, what)?.iter().enumerate())
        .map(|(at, item)| match item {
            Value::String(text) => Ok(text.clone()),
            Value::Number(number) => Ok(number.to_string()),
            _ => Err(format!("{what}[{at}] isn't text")),
        })
        .collect()
}

/// Numbers, nulls among them NaN when `gaps`.
fn numbers(value: &Value, what: &str, gaps: bool) -> Read<Vec<f64>> {
    (list(value, what)?.iter().enumerate())
        .map(|(at, item)| match item {
            Value::Null if gaps => Ok(f64::NAN),
            item => number(item, &format!("{what}[{at}]")),
        })
        .collect()
}

fn number(value: &Value, what: &str) -> Read<f64> {
    (value.as_f64())
        .filter(|number| number.is_finite())
        .ok_or_else(|| format!("{what} isn't a number"))
}

fn cell(value: &Value) -> Cell {
    match value {
        Value::Number(_) => value
            .as_f64()
            .map_or(Cell::Text(String::new()), Cell::Number),
        Value::String(text) => Cell::Text(text.clone()),
        Value::Null => Cell::Text(String::new()),
        other => Cell::Text(other.to_string()),
    }
}

/// What a chart holds, in a few words.
pub fn describe(chart: &Chart) -> String {
    let what = match &chart.kind {
        Kind::Lines { series, area, .. } => {
            let points: usize = series.iter().map(|series| series.points.len()).sum();
            let kind = if *area { "area" } else { "line" };
            format!("{kind}: {} series, {points} points", series.len())
        }
        Kind::Candles(bars) => format!("candles: {} bars", bars.len()),
        Kind::Bars { values, .. } => format!("bars: {}", values.len()),
        Kind::Heatmap { rows, columns, .. } => {
            format!("heatmap: {} rows by {} columns", rows.len(), columns.len())
        }
        Kind::Table { columns, rows, .. } => {
            format!("table: {} rows of {} columns", rows.len(), columns.len())
        }
        Kind::Stat(items) => format!("stat: {} items", items.len()),
        Kind::Text(lines) => format!("text: {} lines", lines.len()),
        Kind::Svg(svg) => format!("svg: {} bytes", svg.len()),
        Kind::Png(path) => format!("png: {}", path.display()),
        Kind::Surface { mesh, .. } => format!("surface: {} by {}", mesh.xs.len(), mesh.ys.len()),
        Kind::Globe(globe) => {
            let count = |kind: fn(&Shape) -> bool| {
                (globe.features.iter().flat_map(|feature| &feature.shapes))
                    .filter(|shape| kind(shape))
                    .count()
            };
            format!(
                "globe: {} points, {} lines, {} areas, {} map",
                count(|shape| matches!(shape, Shape::Place(_))),
                count(|shape| matches!(shape, Shape::Path(_))),
                count(|shape| matches!(shape, Shape::Area(_))),
                globe.map.name()
            )
        }
    };
    match &chart.title {
        Some(title) => format!("{what} ({title})"),
        None => what,
    }
}

/// `quantika-cli widget …`, in the project that's the current folder.
pub fn command(args: &[String]) -> Result<(), String> {
    let root = std::env::current_dir().map_err(|err| err.to_string())?;
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        [] => {
            let specs = specs(&root);
            if specs.is_empty() {
                println!("No widgets yet: quantika-cli widget --help tells how to write one.");
            }
            for (name, spec) in specs {
                match spec {
                    Ok(spec) => {
                        let every = (spec.every)
                            .map(|every| format!(", every {} s", every.as_secs()))
                            .unwrap_or_default();
                        println!("{name}  {}{every}: {}", spec.title, spec.run.join(" "));
                    }
                    Err(why) => println!("{name}  can't run: {why}"),
                }
            }
            Ok(())
        }
        ["-h" | "--help" | "help"] => {
            println!("{HELP}");
            Ok(())
        }
        ["check", name] => check(&root, name),
        _ => Err(format!("usage: quantika-cli {USAGE}")),
    }
}

/// Runs widget `name` until its first frame, and says what it holds or what's wrong with it.
fn check(root: &Path, name: &str) -> Result<(), String> {
    let spec = spec(root, name)?;
    let started = Instant::now();
    let asked = start(root, &spec)?;
    let running = asked.running();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let said = tx.clone();
        let ended = asked.follow(|line, trouble| drop(said.send(Ok((line.to_owned(), trouble)))));
        let _ = tx.send(Err(ended));
    });
    loop {
        match rx.recv_timeout(CHECK_WAIT.saturating_sub(started.elapsed())) {
            Ok(Ok((line, false))) => {
                running.cancel();
                let frame = self::frame(&line).map_err(|why| format!("its first frame: {why}"))?;
                for chart in &frame.charts {
                    if let Kind::Png(path) = &chart.kind
                        && !root.join(path).is_file()
                    {
                        return Err(format!("its first frame: no picture {}", path.display()));
                    }
                }
                let secs = started.elapsed().as_secs_f64();
                let title = frame.title.as_deref().unwrap_or(&spec.title);
                println!("{name}: a frame in {secs:.1} s, {title}");
                for chart in &frame.charts {
                    println!("  {}", describe(chart));
                }
                return Ok(());
            }
            // Its errors, as it says them.
            Ok(Ok((line, true))) => eprintln!("{line}"),
            Ok(Err(Ok(()))) => return Err(format!("{name} ended without printing a frame")),
            Ok(Err(Err(why))) => return Err(format!("{name} failed: {why}")),
            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => {
                running.cancel();
                let secs = CHECK_WAIT.as_secs();
                return Err(format!("{name} printed no frame in {secs} s"));
            }
        }
    }
}

#[cfg(test)]
#[path = "../tests/unit/widget.rs"]
mod tests;
