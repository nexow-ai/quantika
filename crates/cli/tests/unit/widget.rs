use serde_json::json;

use super::*;

/// A project of its own, with a widgets folder.
fn project(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("quantika-widget-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join(FOLDER)).unwrap();
    root
}

/// Widget `name` in `root`, whose program is the shell script `script`.
fn widget(root: &Path, name: &str, script: &str) {
    let run = json!({"title": name, "run": ["sh", format!("{FOLDER}/{name}.sh")]});
    fs::write(path(root, name), run.to_string()).unwrap();
    fs::write(root.join(FOLDER).join(format!("{name}.sh")), script).unwrap();
}

#[test]
fn a_frame_of_every_type_reads() {
    let line = json!({"title": "All", "charts": [
        {"type": "line", "x": "time", "series": [{"name": "BTC", "points": [[1, 2.5], [2, null], [3, 4]]}]},
        {"type": "area", "format": "percent", "series": [{"points": [[0, 0.1]]}]},
        {"type": "candles", "format": "price", "bars": [[1_766_300_000, 1, 2, 0.5, 1.5], [1_766_303_600, 1.5, 3, 1, 2, 100]]},
        {"type": "bars", "format": "compact", "labels": ["a", 2], "values": [1, -2]},
        {"type": "heatmap", "scale": "sequential", "by": "column", "rows": ["BTC"], "columns": ["1d", "1w"], "values": [[0.1, null]]},
        {"type": "table", "title": "Prices", "columns": ["symbol", "price"], "rows": [["BTC", 61234.5], [null, true]]},
        {"type": "stat", "items": [{"label": "BTC", "value": 1, "change": -0.01}, {"label": "note", "value": "up"}]},
        {"type": "text", "lines": ["hello"]},
        {"type": "svg", "svg": "<svg xmlns='http://www.w3.org/2000/svg' width='4' height='4'/>"},
        {"type": "png", "path": "widgets/out.png"},
        {"type": "surface", "x": [1, 2, 3], "y": [10, 20], "values": [[1, 2, null], [3, 4, 5]], "names": ["strike", "days"]},
    ]});
    let frame = frame(&line.to_string()).unwrap();
    assert_eq!(frame.title.as_deref(), Some("All"));
    let said: Vec<String> = frame.charts.iter().map(describe).collect();
    assert_eq!(
        said[..8],
        [
            "line: 1 series, 2 points",
            "area: 1 series, 1 points",
            "candles: 2 bars",
            "bars: 2",
            "heatmap: 1 rows by 2 columns",
            "table: 2 rows of 2 columns (Prices)",
            "stat: 2 items",
            "text: 1 lines",
        ]
    );
    assert_eq!(said[10], "surface: 3 by 2");
    let Kind::Surface { mesh, names } = &frame.charts[10].kind else {
        panic!("surface");
    };
    assert_eq!(mesh.zs[..2], [1.0, 2.0]);
    assert!(mesh.zs[2].is_nan());
    assert_eq!(names, &["strike", "days"]);
    let formats: Vec<Format> = frame.charts.iter().map(|chart| chart.format).collect();
    assert_eq!(
        formats[..4],
        [
            Format::Number,
            Format::Percent,
            Format::Price,
            Format::Compact
        ]
    );
    let Kind::Lines { series, area, time } = &frame.charts[0].kind else {
        panic!("lines");
    };
    // A null is a gap.
    assert_eq!(
        (series[0].points.as_slice(), *area, *time),
        (&[(1.0, 2.5), (3.0, 4.0)][..], false, true)
    );
    assert_eq!(series[0].name, "BTC");
    let Kind::Candles(bars) = &frame.charts[2].kind else {
        panic!("candles");
    };
    assert_eq!(bars[0].ts, 1_766_300_000 * SECOND);
    assert_eq!(
        (bars[0].volume.to_f64(), bars[1].volume.to_f64()),
        (0.0, 100.0)
    );
    assert_eq!((bars[1].low.to_f64(), bars[1].close.to_f64()), (1.0, 2.0));
    let Kind::Bars { labels, .. } = &frame.charts[3].kind else {
        panic!("bars");
    };
    assert_eq!(labels, &["a", "2"]);
    let Kind::Heatmap {
        values,
        sequential,
        by_column,
        ..
    } = &frame.charts[4].kind
    else {
        panic!("heatmap");
    };
    assert!(values[0][0] == 0.1 && values[0][1].is_nan() && *sequential == Some(true));
    assert!(*by_column);
    let Kind::Table { rows, .. } = &frame.charts[5].kind else {
        panic!("table");
    };
    assert_eq!(
        rows[1],
        [Cell::Text(String::new()), Cell::Text("true".into())]
    );
    let Kind::Stat(items) = &frame.charts[6].kind else {
        panic!("stat");
    };
    assert_eq!(
        (&items[0].value, items[0].change),
        (&Cell::Number(1.0), Some(-0.01))
    );
    assert_eq!(
        (&items[1].value, items[1].change),
        (&Cell::Text("up".into()), None)
    );
    assert!(matches!(&frame.charts[8].kind, Kind::Svg(svg) if svg.starts_with("<svg")));
    assert_eq!(frame.charts[9].kind, Kind::Png("widgets/out.png".into()));
}

#[test]
fn a_wrong_frame_says_what_is_wrong_and_where() {
    let seven: Vec<_> = (0..7).map(|_| json!({"points": []})).collect();
    let seven = json!({"charts": [{"type": "line", "series": seven}]}).to_string();
    for (line, why) in [
        ("nope", "not JSON"),
        ("[1]", "a frame is an object"),
        (r#"{"title": "x"}"#, "charts isn't a list"),
        (r#"{"charts": [{}]}"#, "charts[0]: no \"type\": line, area"),
        (
            r#"{"charts": [{"type": "text", "lines": []}, {"type": "pie"}]}"#,
            "charts[1]: no type \"pie\"",
        ),
        (
            r#"{"charts": [{"type": "line", "format": "bp", "series": []}]}"#,
            "no format \"bp\"",
        ),
        (
            r#"{"charts": [{"type": "line", "series": [{"points": [[1]]}]}]}"#,
            "series[0].points[0] isn't [x, y]",
        ),
        (
            r#"{"charts": [{"type": "area", "series": [{"points": [[1, "a"]]}]}]}"#,
            "series[0].points[0] isn't a number",
        ),
        (seven.as_str(), "7 series: at most 6"),
        (
            r#"{"charts": [{"type": "line", "series": [], "x": "date"}]}"#,
            "no \"x\" \"date\"",
        ),
        (
            r#"{"charts": [{"type": "bars", "labels": ["a"], "values": [1, 2]}]}"#,
            "1 labels but 2 values",
        ),
        (
            r#"{"charts": [{"type": "bars", "labels": ["a"], "values": [null]}]}"#,
            "values[0] isn't a number",
        ),
        (
            r#"{"charts": [{"type": "heatmap", "rows": ["a"], "columns": ["x", "y"], "values": [[1]]}]}"#,
            "values[0] has 1 values, for 2 columns",
        ),
        (
            r#"{"charts": [{"type": "heatmap", "rows": ["a", "b"], "columns": ["x"], "values": [[1]]}]}"#,
            "1 rows of values, for 2 rows",
        ),
        (
            r#"{"charts": [{"type": "heatmap", "rows": [], "columns": [], "values": [], "scale": "log"}]}"#,
            "no scale \"log\"",
        ),
        (
            r#"{"charts": [{"type": "heatmap", "rows": [], "columns": [], "values": [], "by": "row"}]}"#,
            "no \"by\" \"row\": column or all",
        ),
        (
            r#"{"charts": [{"type": "surface", "x": [2, 1], "y": [1, 2], "values": []}]}"#,
            "x isn't two numbers or more, from the least up",
        ),
        (
            r#"{"charts": [{"type": "surface", "x": [1, 2], "y": [1, 2], "values": [[1, 2], [3]]}]}"#,
            "values[1] has 1 values, for 2 values of x",
        ),
        (
            r#"{"charts": [{"type": "table", "columns": ["a"], "rows": [[1, 2]]}]}"#,
            "rows[0] has 2 cells, for 1 columns",
        ),
        (
            r#"{"charts": [{"type": "candles", "bars": [[1, 2, 3]]}]}"#,
            "bars[0] isn't [unix seconds",
        ),
        (
            r#"{"charts": [{"type": "candles", "bars": [[1, 2, 3, 4, "5"]]}]}"#,
            "bars[0][4] isn't a number",
        ),
        (
            r#"{"charts": [{"type": "stat", "items": [{"label": "a", "change": "up"}]}]}"#,
            "items[0].change isn't a number",
        ),
        (
            r#"{"charts": [{"type": "svg", "svg": "plain"}]}"#,
            "isn't an SVG document",
        ),
        (r#"{"charts": [{"type": "png"}]}"#, "isn't a picture's file"),
        (
            r#"{"charts": [{"type": "text", "lines": "one"}]}"#,
            "lines isn't a list",
        ),
    ] {
        let said = frame(line).unwrap_err();
        assert!(said.contains(why), "{line}: {said}");
    }
}

#[test]
fn widgets_are_read_from_the_project_s_folder_by_name() {
    let root = project("specs");
    let heat =
        r#"{"title": "Heat", "about": "Returns", "run": ["sh", "widgets/heat.sh"], "every": 60}"#;
    fs::write(path(&root, "heat"), heat).unwrap();
    fs::write(root.join("widgets/heat.sh"), "").unwrap();
    fs::write(path(&root, "broken"), r#"{"run": "python3 x.py"}"#).unwrap();
    fs::write(path(&root, "slow"), r#"{"run": ["sh"], "every": 0.5}"#).unwrap();
    fs::write(root.join("widgets/notes.txt"), "").unwrap();
    fs::write(root.join("widgets/bad name.json"), "{}").unwrap();

    let specs = specs(&root);
    let names: Vec<&str> = specs.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["broken", "heat", "slow"]);
    let heat = Spec {
        name: "heat".into(),
        title: "Heat".into(),
        about: "Returns".into(),
        run: vec!["sh".into(), "widgets/heat.sh".into()],
        every: Some(Duration::from_secs(60)),
    };
    assert_eq!(specs[1].1, Ok(heat.clone()));
    let broken = specs[0].1.as_ref().unwrap_err();
    assert!(
        broken.starts_with("widgets/broken.json: \"run\" isn't a program"),
        "{broken}"
    );
    assert!(
        specs[2]
            .1
            .as_ref()
            .unwrap_err()
            .contains("\"every\" isn't seconds, 1 or more")
    );
    // Its JSON and the script it runs: "sh" isn't one of the project's.
    let files = files(&root, &heat);
    assert_eq!(files, [path(&root, "heat"), root.join("widgets/heat.sh")]);
    assert!(
        spec(&root, "../heat")
            .unwrap_err()
            .contains("isn't a widget's name")
    );
    assert!(
        spec(&root, "gone")
            .unwrap_err()
            .starts_with("widgets/gone.json: ")
    );
    // A spec without a title goes by its name.
    fs::write(path(&root, "plain"), r#"{"run": ["true"]}"#).unwrap();
    assert_eq!(spec(&root, "plain").unwrap().title, "plain");
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn checking_runs_a_widget_until_its_first_frame_and_says_what_is_wrong() {
    let root = project("check");
    let text = r#"{"charts": [{"type": "text", "lines": ["hi"]}]}"#;
    widget(
        &root,
        "good",
        &format!("echo warming >&2\necho '{text}'\nexec sleep 60\n"),
    );
    widget(&root, "bad", "echo '{}'\n");
    widget(&root, "failing", "echo 'no data for BTC' >&2\nexit 3\n");
    widget(&root, "silent", "exit 0\n");
    let png = r#"{"charts": [{"type": "png", "path": "widgets/gone.png"}]}"#;
    widget(&root, "picture", &format!("echo '{png}'\n"));

    let started = Instant::now();
    assert_eq!(check(&root, "good"), Ok(()));
    assert!(
        started.elapsed() < Duration::from_secs(30),
        "it ends its program at the frame"
    );
    for (name, why) in [
        ("bad", "its first frame: charts isn't a list"),
        ("failing", "failing failed: no data for BTC"),
        ("silent", "silent ended without printing a frame"),
        ("picture", "its first frame: no picture widgets/gone.png"),
        ("gone", "widgets/gone.json: "),
    ] {
        let said = check(&root, name).unwrap_err();
        assert!(said.contains(why), "{name}: {said}");
    }
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_globe_reads_any_geojson_and_says_where_it_is_wrong() {
    let line = json!({"charts": [{"type": "globe", "map": "night",
    "view": {"lat": 40, "lon": -74, "zoom": 25, "tilt": 80},
    "geojson": {"type": "FeatureCollection", "features": [
        {"type": "Feature", "geometry": {"type": "Point", "coordinates": [-74.0, 40.7, 120]},
         "properties": {"name": "NYSE", "value": 0.012, "color": "#ff9933"}},
        {"type": "Feature", "properties": {"title": 7}, "geometry": {"type": "MultiLineString",
         "coordinates": [[[0, 0], [10, 10]], [[1, 1], [2, 2, 3000]]]}},
        {"type": "Feature", "properties": null, "geometry": {"type": "MultiPolygon",
         "coordinates": [[[[0, 0], [1, 0], [1, 1], [0, 0]]]]}},
        {"type": "Feature", "geometry": null, "properties": {"name": "nowhere"}},
        {"type": "GeometryCollection", "geometries": [
            {"type": "MultiPoint", "coordinates": [[1, 2], [3, 4]]}]},
    ]}}]});
    let read = frame(&line.to_string()).unwrap();
    assert_eq!(
        describe(&read.charts[0]),
        "globe: 3 points, 2 lines, 1 areas, night map"
    );
    let Kind::Globe(globe) = &read.charts[0].kind else {
        panic!("globe");
    };
    // Past the most zoom and tilt, it's at the most.
    let view = View {
        lat: 40.0,
        lon: -74.0,
        zoom: Some(19.0),
        tilt: 60.0,
    };
    assert_eq!((globe.view, globe.map), (Some(view), Map::Night));
    let nyse = &globe.features[0];
    assert_eq!(
        (nyse.name.as_str(), nyse.value, nyse.color),
        ("NYSE", Some(0.012), Some([255, 153, 51]))
    );
    let spot = |lon: f64, lat: f64, up: f64| Spot { lat, lon, up };
    assert_eq!(nyse.shapes, [Shape::Place(spot(-74.0, 40.7, 120.0))]);
    assert_eq!(globe.features[1].name, "7");
    assert_eq!(
        globe.features[1].shapes[1],
        Shape::Path(vec![spot(1.0, 1.0, 0.0), spot(2.0, 2.0, 3000.0)])
    );
    assert!(globe.features[3].shapes.is_empty() && globe.features.len() == 5);
    // A globe of nothing: the whole Earth from satellites.
    let bare = frame(r#"{"charts": [{"type": "globe"}]}"#).unwrap();
    assert_eq!(bare.charts[0].kind, Kind::Globe(Globe::default()));

    let globe = |rest: &str| format!(r#"{{"charts": [{{"type": "globe", {rest}}}]}}"#);
    for (line, why) in [
        (
            globe(r#""map": "moon""#),
            "no map \"moon\": satellite, streets",
        ),
        (
            globe(r#""view": {"lat": 91}"#),
            "view.lat 91 isn't from -90 to 90",
        ),
        (
            globe(r#""view": {"zoom": "far"}"#),
            "view.zoom isn't a number",
        ),
        (
            globe(r#""geojson": {"type": "Point", "coordinates": [1]}"#),
            "geojson.coordinates isn't [lon, lat] or [lon, lat, metres up]",
        ),
        (
            globe(
                r#""geojson": {"type": "FeatureCollection", "features": [{"type": "Feature",
                "geometry": {"type": "LineString", "coordinates": [[0, 0], [10, 95]]}}]}"#,
            ),
            "geojson.features[0].geometry.coordinates[1]: [10, 95] isn't [lon, lat]",
        ),
        (
            globe(r#""geojson": {"type": "Circle"}"#),
            "geojson: no GeoJSON type \"Circle\"",
        ),
        (
            globe(r#""geojson": {"coordinates": []}"#),
            "geojson: no GeoJSON \"type\"",
        ),
        (
            globe(r#""geojson": {"type": "Feature", "properties": {"color": "red"}}"#),
            "geojson.properties.color isn't a color",
        ),
        (
            globe(r#""geojson": {"type": "Feature", "properties": {"value": "big"}}"#),
            "geojson.properties.value isn't a number",
        ),
    ] {
        let said = frame(&line.replace('\n', " ")).unwrap_err();
        assert!(said.contains(why), "{line}: {said}");
    }
}

#[test]
fn a_frame_says_when_its_data_is_from_what_its_rows_open_and_each_column_s_format() {
    let line = json!({"at": 1_798_128_000, "charts": [{"type": "table", "format": "percent",
        "columns": ["symbol", "price", "day"], "formats": [null, "price", null],
        "rows": [["BTC", 61234.5, 0.012], ["SPX", 7378.4, -0.004], ["X", 1, 0]],
        "open": ["binance:BTCUSDT", {"pane": "options", "symbol": "BTC"}, null]}]})
    .to_string();
    let read = frame(&line).unwrap();
    assert_eq!(read.at, Some(1_798_128_000));
    let Kind::Table { formats, open, .. } = &read.charts[0].kind else {
        panic!("a table");
    };
    assert_eq!(formats, &[Format::Percent, Format::Price, Format::Percent]);
    assert_eq!(
        open,
        &[
            Some(Open::Symbol("binance:BTCUSDT".into())),
            Some(Open::Pane(json!({"pane": "options", "symbol": "BTC"}))),
            None
        ]
    );
    let table = |extra: Value| {
        let mut chart = json!({"type": "table", "columns": ["a"], "rows": [[1]]});
        chart
            .as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        json!({"charts": [chart]}).to_string()
    };
    for (line, why) in [
        (
            json!({"at": 1_798_128_000_000_i64, "charts": []}).to_string(),
            "in milliseconds?",
        ),
        (
            json!({"at": "noon", "charts": []}).to_string(),
            "at isn't a number",
        ),
        (
            table(json!({"formats": ["price", "price"]})),
            "2 formats, for 1 columns",
        ),
        (
            table(json!({"formats": ["bp"]})),
            "formats[0]: no format \"bp\"",
        ),
        (
            table(json!({"open": ["SPY", "QQQ"]})),
            "2 in \"open\", for 1 rows",
        ),
        (table(json!({"open": ["-rf"]})), "open[0] is a symbol"),
        (
            table(json!({"open": ["SPY; rm -rf ~"]})),
            "open[0] is a symbol",
        ),
        (
            table(json!({"open": [{"pane": "terminal"}]})),
            "\"pane\" is chart, markets",
        ),
        (table(json!({"open": [{"symbol": "SPY"}]})), "not missing"),
    ] {
        let err = frame(&line).unwrap_err();
        assert!(err.contains(why), "{line}: {err}");
    }
    // A place on a globe opens what it says.
    let globe = json!({"charts": [{"type": "globe", "geojson": {"type": "Feature",
        "geometry": {"type": "Point", "coordinates": [-74.0, 40.7]},
        "properties": {"name": "NYSE", "open": "^GSPC"}}}]});
    let Kind::Globe(globe) = &frame(&globe.to_string()).unwrap().charts[0].kind else {
        panic!("a globe");
    };
    assert_eq!(globe.features[0].open, Some(Open::Symbol("^GSPC".into())));
}

#[test]
fn every_pane_is_one_a_frame_opens_or_one_it_never_does() {
    // Those that run programs, trade, type or sign in, and those not needed from a frame yet.
    const NEVER: [&str; 25] = [
        "vpn",
        "email",
        "world",
        "ticket",
        "watchlist",
        "news",
        "strategies",
        "data",
        "backtest",
        "replay",
        "sweep",
        "monte-carlo",
        "runs",
        "live",
        "alerts",
        "account",
        "portfolio",
        "whatsapp",
        "browser",
        "terminal",
        "claude",
        "agent",
        "kwami",
        "projects",
        "system",
    ];
    for kind in crate::panes::KINDS {
        let (opens, never) = (OPENS.contains(&kind.key), NEVER.contains(&kind.key));
        assert!(
            opens != never,
            "{}: say whether a frame may open it",
            kind.key
        );
    }
    // `claude` too, which opens an agent's pane on a prompt but is no kind of its own.
    assert!(NEVER.iter().all(|kind| !OPENS.contains(kind)));
}
