# Widgets

A widget is a pane that shows what a program of the project's draws. `widgets/NAME.json` says how
to run the program; each line the program prints is a frame, all of what to draw, as JSON, and
the pane shows the last one. A program that keeps printing is live. This page is for whoever
writes one, you or a coding agent: `quantika-cli widget --help` prints the same format, shorter.

## The widget file

`widgets/NAME.json`, its `NAME` in letters, digits, `-` and `_`:

```json
{"title": "Crypto returns", "about": "The top 20 by volume, over 7 periods",
 "run": ["python3", "widgets/crypto_returns.py"], "every": 300}
```

| Field | What it is |
|---|---|
| `run` | The program and its arguments; the only field it needs |
| `title` | The pane's title, unless a frame gives one; `NAME` without it |
| `about` | What it shows, in the grid that asks what a pane shows |
| `every` | Seconds, 1 or more: a program that ends is run again this long after. Without it, it isn't |

## Its program

The program runs in the project's folder, in a process group of its own, with nothing on its
input and none of the keys the project's connections name. It runs when its pane shows it:

- Each line it prints is a frame, and the pane shows the last one. A line over 8 MiB is skipped,
  and said as an error.
- One that ends is run again `every` seconds later, or never without `every`.
- It runs again when its JSON changes, or a file of the project's that `run` names, such as
  `widgets/crypto_returns.py`, and with `r` in its pane.
- What it prints to stderr shows in the pane while it waits for a first frame, and when it fails:
  its last four lines.
- A line that isn't a frame says why over the last frame that was, which stays.

The first time a project's widgets would run, Quantika asks you: "This project's widgets run its
programs, in widgets/. Run them?". Until you say yes, its widget panes say so, and `Enter` in one
asks again. The answer is kept in the app's settings, outside the project, so a project you clone
can't answer for you, and nor can an agent.

`quantika-cli bars SYMBOL --json` gives a program a year of a symbol's daily bars from any venue,
as `{"symbol": "SPY", "interval": "1d", "bars": [[unix seconds, open, high, low, close, volume],
…]}`, `--interval`, `--from` and `--to` other ones, and `quantika-cli ls --json` lists what the
catalog holds. Neither needs a key. A small widget of SPY's candles, run again every hour:

```json
{"title": "SPY", "about": "A year of daily bars", "run": ["python3", "widgets/spy.py"], "every": 3600}
```

```python
# widgets/spy.py
import json, subprocess

said = subprocess.run(["quantika-cli", "bars", "SPY", "--json"],
                      capture_output=True, text=True, check=True)
bars = json.loads(said.stdout)["bars"]
print(json.dumps({"charts": [{"type": "candles", "format": "price", "bars": bars}]}), flush=True)
```

## Trying one

```sh
quantika-cli widget                     # the project's widgets, or why each can't run
quantika-cli widget check NAME          # runs it until its first frame, and says what it holds
quantika-cli app open widget '{"widget":"NAME"}'   # shows it, from a Quantika terminal pane
```

`widget check` waits up to two minutes for a first frame, then stops the program and prints what
each chart holds, as `heatmap: 2 rows by 2 columns (Returns)`, or what's wrong and where, as
`its first frame: charts[0]: series[1].points[3] isn't [x, y]`. What the program prints to stderr
shows as it runs. A `png` chart's picture must be there.

In the app, the grid that asks what a pane shows has a card for each of the project's widgets,
with its title and its `about`; the plain Widget card shows only while the project has none.

## A frame

```text
{"title": "…", "charts": [CHART, …]}
```

A frame is an object, with its `charts` and, if you like, a `title` for the pane. Its charts share
the pane, side by side when it's wide and else stacked. Each chart has a `type`, a `title` if you
like, and a `format` for its numbers:

| `format` | Shows |
|---|---|
| `number` | As it is: the default |
| `percent` | A fraction as a percentage: `0.052` as `+5.20%` |
| `price` | Two decimals |
| `compact` | Short: `12.3K`, `4.5M` |

Every number must be finite. Where a list of names is asked for (`labels`, `rows`, `columns`,
`names`), numbers are taken as text.

## Charts

| `type` | Draws |
|---|---|
| [`line`, `area`](#line-and-area) | Lines over x, filled under for `area` |
| [`candles`](#candles) | Bars of prices, with their volume |
| [`bars`](#bars) | A bar for each label, from zero |
| [`heatmap`](#heatmap) | A grid of cells, each the color of its number |
| [`table`](#table) | Rows of text and numbers |
| [`stat`](#stat) | Big numbers, with their changes |
| [`text`](#text) | Lines of text |
| [`surface`](#surface) | A value over x and y, in 3D |
| [`globe`](#globe) | GeoJSON on the Earth, in 3D |
| [`svg`](#svg) | Any SVG document |
| [`png`](#png) | A picture file in the project |

Lines, candles, surfaces, globes, SVGs and pictures are drawn in pixels where the terminal draws
pictures (the Quantika window, kitty, iTerm2, sixel terminals), and in half blocks elsewhere; the
rest is text. Each example below is one chart, an item of a frame's `charts`.

### Line and area

`series` is a list of at most 6 lines, each a `name` and its `points`, `[x, y]` each. A null `y`
is a gap. With `"x": "time"`, x is unix seconds; else it's a number. Each line has a color of its
own, never green or red, which say up and down; when there are several, each is named in its
color.

```json
{"type": "line", "format": "percent", "x": "time", "series": [
  {"name": "BTC", "points": [[1735689600, 0], [1735776000, 0.021], [1735862400, 0.034]]},
  {"name": "ETH", "points": [[1735689600, 0], [1735776000, -0.012], [1735862400, null]]}]}
```

### Candles

`bars` is a list of `[unix seconds, open, high, low, close]`, with the volume after them if you
have it: what `quantika-cli bars SYMBOL --json` prints. Over them are the last close, its change
since the first open, the high and the low.

```json
{"type": "candles", "format": "price", "bars": [
  [1735689600, 585.0, 590.2, 583.1, 589.5, 41200000],
  [1735776000, 589.5, 592.0, 586.4, 587.3, 38700000]]}
```

### Bars

`labels` and `values`, as many of each: a row each, its bar from zero and its value after it. The
bars are green and red when some values are under zero, else in the accent's color.

```json
{"type": "bars", "format": "percent", "labels": ["BTC", "ETH", "SOL"], "values": [0.015, -0.008, 0.042]}
```

### Heatmap

`rows` and `columns` name them, and `values` has a list for each row, with a number or null for
each column. A cell's number is written in it, so its color is never all that says it.

- `"scale": "diverging"` colors over zero green and under it red, `"sequential"` from least to most;
  without one it's diverging when a value is under zero.
- `"by": "column"` gives each column a scale of its own, for periods of different lengths; `"all"`,
  the default, one for every value.

```json
{"type": "heatmap", "format": "percent", "by": "column",
 "rows": ["BTC", "ETH"], "columns": ["1d", "1w"], "values": [[0.012, -0.034], [0.021, null]]}
```

The arrows move a selected cell over the frame's first heat map, and the others follow its row and
column.

### Table

`columns` names them, and `rows` has a list for each row, as many cells as columns: text or
numbers. Numbers show as `format` says, to the right; with `percent`, green or red.

```json
{"type": "table", "format": "price", "columns": ["Symbol", "Last", "Bid", "Ask"],
 "rows": [["BTCUSDT", 97012.5, 97012.4, 97012.5], ["ETHUSDT", 3401.2, 3401.1, 3401.3]]}
```

### Stat

`items`, each a `label`, a `value` (a number or text) and, if you like, its `change` as a
fraction, shown as `▲1.20%` in green or `▼` in red.

```json
{"type": "stat", "format": "price", "items": [
  {"label": "BTC", "value": 61234.5, "change": 0.012},
  {"label": "ETH", "value": 3401.2, "change": -0.004}]}
```

### Text

`lines`, wrapped to the chart's width.

```json
{"type": "text", "lines": ["Funding is positive on 18 of the top 20.", "Updated every 5 minutes."]}
```

### Surface

`x` and `y` are two numbers or more each, in order from the least, and `values` has a list for
each `y` with a number or null for each `x`. `names` names the axes, `["x", "y"]` without it. It
is drawn in 3D, each patch the color of its value.

```json
{"type": "surface", "format": "percent", "names": ["strike", "days"],
 "x": [90, 100, 110], "y": [30, 60],
 "values": [[0.24, 0.20, 0.22], [0.23, 0.21, 0.22]]}
```

The arrows, or a drag, turn and tip it, `+` and `-` or the wheel zoom, and `Space` spins it; but
in a frame with a heat map, the arrows are the heat map's.

### Globe

The Earth in 3D, of map tiles, and over it `geojson`: a GeoJSON
FeatureCollection, a Feature, or a geometry alone.

- Geometries are `Point`, `LineString`, `Polygon`, their `Multi` kinds, and `GeometryCollection`.
  Positions are `[lon, lat]`, or `[lon, lat, metres up]`. Paths and areas' edges run along great
  circles, their heights going evenly from one position to the next.
- A Feature's `properties` may give its `name` (or `label`, or `title`); a `value`, which stands a
  point as a column as tall as it and colors any feature by it; and a `color`, as `"#ff9933"`,
  which wins over its value's. With neither, a feature is the accent's color. Values are colored
  from the least to the most, or around zero when some are under it, and a key under the globe
  says how.
- `map` is `satellite`, the default, `streets`, `terrain`, `night` or `plain`, which has no tiles:
  the sea, and lines of latitude and longitude every 30°.
- `view` says where it's seen from: `{"lat": 40.7, "lon": -74, "zoom": 10, "tilt": 45}`. The zoom
  is as web maps count it, 0 to 19, and without one the whole Earth shows. The tilt is from 0,
  straight down, to 60. Without `view`, it looks at the whole Earth from over 20° north.

A globe of exchanges, each a column of its index's day:

```json
{"type": "globe", "format": "percent", "view": {"lat": 35, "lon": -20},
 "geojson": {"type": "FeatureCollection", "features": [
  {"type": "Feature", "geometry": {"type": "Point", "coordinates": [-74.01, 40.71]},
   "properties": {"name": "S&P 500", "value": 0.012}},
  {"type": "Feature", "geometry": {"type": "Point", "coordinates": [139.77, 35.68]},
   "properties": {"name": "Nikkei 225", "value": -0.004}}]}}
```

and a route on the streets map, tipped toward the horizon:

```json
{"type": "globe", "map": "streets", "view": {"lat": 51.507, "lon": -0.1, "zoom": 13, "tilt": 35},
 "geojson": {"type": "Feature", "properties": {"name": "Along the Thames", "color": "#ff9933"},
  "geometry": {"type": "LineString", "coordinates": [[-0.1276, 51.5034], [-0.0877, 51.5055], [-0.0761, 51.5081]]}}}
```

In its pane:

| Keys | What they do |
|---|---|
| `←` `→` `↑` `↓`, or a drag | Move over the Earth |
| `+` `-`, or the wheel | Zoom in or out |
| `t` | Tips it toward the horizon: 0°, 35°, 60°, and back |
| `m` | The next map: satellite, streets, terrain, night, plain |
| `]` `[` | The next or the previous feature, outlined, with its name and value under the globe |
| `Space` | Spins it, or stops; slower the nearer it is |
| `0` | Back to the view the frame says |

The keys move the frame's first globe, unless the frame has a heat map, which the arrows are for.
A new frame moves it only when it says another view or map than the last did, so where you've
moved it stays while the frames say the same.

The tiles come from [EOX::Maps](https://maps.eox.at), which needs no key: Sentinel-2 cloudless
2016 with labels and borders for the satellite map, OpenStreetMap for the streets and terrain, and
NASA's Black Marble at night. Each map has detail up to a zoom (14 for the satellite, 16 the
streets, 15 the terrain, 8 the night) and past it shows the same pixels larger. Tiles are kept for
good under the shared data's `tiles/`, `~/.local/share/quantika/tiles`, so a place seen once shows
again offline; until a tile comes, a coarser one of the same place stands in. The line under the
globe names the map, the zoom and who made it.

### SVG

`svg` is an SVG document, as a string: any chart drawn elsewhere, such as with matplotlib. It's
drawn as large as fits, transparent where it is.

```json
{"type": "svg", "svg": "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"100\" height=\"40\"><rect width=\"60\" height=\"40\" fill=\"#5BE9F5\"/></svg>"}
```

### PNG

`path` is a picture's file, in the project. It's drawn as large as fits, again for each new frame.

```json
{"type": "png", "path": "widgets/out.png"}
```

## Keys

| Keys | What they do |
|---|---|
| `r` | Runs its program again |
| `Enter` | Asks whether the project's widgets may run, until they may |
| The arrows | Move over the first heat map, else move the first globe, else turn the surfaces |
| [The globe's](#globe) | Move, zoom, tip, change the map, go from feature to feature, spin |
