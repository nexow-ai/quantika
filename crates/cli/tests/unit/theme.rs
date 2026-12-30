//! Unit tests for `src/theme.rs`. Compiled as its `tests` module through the `#[path]` there, so
//! they reach private items.

use super::*;

#[test]
fn themes_become_terminal_colors_and_accents_switch() {
    let netrunner = sequence("Netrunner").unwrap();
    let none = user_var("QUANTIKA_GRADIENT", "")
        + &user_var("QUANTIKA_GLOW", "")
        + &user_var("QUANTIKA_FROST", "0.07");
    let netrunner = netrunner.strip_prefix(&none).unwrap();
    assert!(netrunner.starts_with("\x1b]4;0;rgb:1b/1d/27\x07"));
    assert!(netrunner.contains("\x1b]4;15;rgb:ff/ff/ff\x07"));
    assert!(
        netrunner
            .ends_with("\x1b]10;rgb:00/ff/cc\x07\x1b]11;rgb:00/1a/22\x07\x1b]12;rgb:ff/00/55\x07")
    );
    assert_eq!(sequence(OWN), Some(format!("{RESET}{none}")));
    assert!(sequence("Nope").is_none());

    assert!(
        sequence(DEFAULT)
            .unwrap()
            .contains("\x1b]11;rgb:0b/0d/11\x07"),
        "Quantika Pro is a solid theme of its own"
    );
    // The window gets a gradient's colors from the top, its glows and its frost.
    let lights = sequence("Northern Lights").unwrap();
    let colors = "#04211F #0A1430 #1E0B33";
    assert!(lights.starts_with(&user_var("QUANTIKA_GRADIENT", colors)));
    let glows = "#052D22 0.25 0 0.8,#2A0F45 0.85 0.9 0.7";
    assert!(lights.contains(&user_var("QUANTIKA_GLOW", glows)));
    assert!(
        lights.contains("\x1b]11;rgb:0a/14/30\x07"),
        "a terminal gets the middle"
    );
    let ice = sequence("Ice Glass").unwrap();
    assert!(
        ice.contains(&user_var("QUANTIKA_FROST", "0.16")),
        "glass is milkier"
    );

    assert!(!set_accent("Purple"));
    assert!(set_accent("Magenta"));
    assert_eq!(accent(), Color::LightMagenta);
    set_accent("Cyan");
}

#[test]
fn themes_have_their_own_names_and_colors() {
    let mut names: Vec<&str> = THEMES.iter().map(|theme| theme.name).chain([OWN]).collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), THEMES.len() + 1);
    assert_eq!(THEMES[0].name, DEFAULT, "the default leads the list");
    for theme in THEMES {
        let glows = theme.glows.iter().map(|glow| glow.0);
        let colors = [theme.background, theme.foreground, theme.cursor].into_iter();
        let gradient = theme.colors().into_iter().flatten();
        for color in colors.chain(gradient).chain(glows) {
            assert!(
                color.len() == 7 && u32::from_str_radix(&color[1..], 16).is_ok(),
                "{}: {color}",
                theme.name
            );
        }
        if theme.gradient.is_none() {
            assert!(
                theme.glows.is_empty(),
                "{}: glows need a gradient",
                theme.name
            );
        }
    }
    let family = |name| find(name).unwrap().family();
    assert_eq!(
        [
            family("Ice Glass"),
            family("Neon Tokyo"),
            family("Vapor Dusk"),
            family("Netrunner")
        ],
        ["glass", "glow", "gradient", "solid"]
    );
}

#[test]
fn rows_of_the_theme_popover_get_a_swatch_and_a_tag() {
    let (swatch, name, tag) = decor("Theme: Neon Tokyo").unwrap();
    assert_eq!((name, tag), ("Neon Tokyo", "glow"));
    assert_eq!(
        swatch[1].style.fg,
        Some(Color::Rgb(0xF2, 0xE9, 0xFF)),
        "its text color"
    );
    assert_eq!(
        swatch[1].style.bg,
        Some(Color::Rgb(0x0B, 0x07, 0x16)),
        "on its background"
    );
    assert_eq!(decor("Accent: Cyan").unwrap().1, "Cyan");
    assert_eq!(
        decor(&format!("Background: {BUILT_IN}")).unwrap().2,
        "built in"
    );
    assert!(decor("Window opacity: 70%").is_none());
}

#[test]
fn backgrounds_are_none_the_built_in_one_and_the_wallpapers_folder() {
    let home = std::env::temp_dir().join(format!("quantika-walls-{}", std::process::id()));
    let deeper = home.join(WALLPAPERS).join("more");
    fs::create_dir_all(&deeper).unwrap();
    for file in ["kali-dark-4k.png", "quantika-glow-dark-4k.png", "notes.txt"] {
        fs::write(home.join(WALLPAPERS).join(file), b"").unwrap();
    }
    fs::write(deeper.join("Neon_City.PNG"), b"").unwrap();
    let mine = home.join("beach day.jpg");
    fs::write(&mine, b"").unwrap();
    let pictures = [mine.to_string_lossy().into_owned(), "/gone.png".to_owned()];
    let found = backgrounds(&home, &pictures);
    let names: Vec<&str> = found.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        names,
        [
            NO_BACKGROUND,
            BUILT_IN,
            "Beach Day",
            "Kali Dark",
            "Neon City"
        ]
    );
    assert_eq!(found[0].1, "", "none tells the window nothing");
    assert_eq!(found[1].1, BUILT_IN, "the window has the built-in one");
    assert_eq!(found[2].1, pictures[0], "the user's own, while it's there");
    assert!(Path::new(&found[4].1).ends_with("wallpapers/more/Neon_City.PNG"));
    fs::remove_dir_all(&home).unwrap();
    assert!(is_picture(Path::new("a.JPEG")) && !is_picture(Path::new("a.gif")));

    assert_eq!(saved_background(&serde_json::json!({})), "");
    let steel = serde_json::json!({"theme": "Quantika Steel"});
    assert_eq!(saved_background(&steel), BUILT_IN);
    assert_eq!(saved_background(&serde_json::json!({"background": ""})), "");
}

#[test]
fn the_window_hears_of_what_it_draws_around_the_text_once_that_changes() {
    // Outside the window that's nothing: only the first frame says so.
    let names = ["GLASS", "PANES", "LINES", "TYPE", "SHAPES"];
    let nothing = names.map(|name| user_var(&format!("QUANTIKA_{name}"), ""));
    assert_eq!(told(), nothing.concat());
    assert_eq!(told(), "");
    let boxes = [Rect::new(3, 4, 30, 10), Rect::new(1, 1, 5, 5)];
    let [r, g, b] = pixel(accent());
    let accent = format!("#{r:02X}{g:02X}{b:02X}");
    assert_eq!(boxes_said(&boxes), format!("{accent} 3 4 30 10 1 1 5 5"));
    let crosshair = [
        (MUTED, [300, 40, 1, 200]),
        (Color::Rgb(1, 2, 3), [0, 90, 640, 1]),
    ];
    assert_eq!(
        lines_said(&crosshair),
        "#8A90A2 300 40 1 200,#010203 0 90 640 1"
    );
    // In it, a popup's text is the interface's, and what's under it is told apart.
    IN_TEST.set(true);
    begin(Rect::new(0, 0, 80, 24));
    typed(Type::Grid, boxes[0]);
    shape(Shape::Solid, Color::Rgb(1, 2, 3), boxes[1]);
    popup(boxes[0]);
    shape(Shape::Field, Color::Rgb(4, 5, 6), boxes[1]);
    let said = told();
    let typed = "1 0 0 80 24 0 3 4 30 10 1 3 4 30 10";
    assert!(said.contains(&user_var("QUANTIKA_TYPE", typed)), "{said}");
    let shapes = "1,0 #010203 1 1 5 5,2 #040506 1 1 5 5";
    assert!(
        said.contains(&user_var("QUANTIKA_SHAPES", shapes)),
        "{said}"
    );
    // What the mouse comes over or leaves is drawn again, and nothing else.
    begin(Rect::default());
    assert!(!hovers(boxes[1]));
    assert!(point(Position::new(2, 2)) && hovers(boxes[1]));
    assert!(!point(Position::new(3, 3)) && point(Position::new(40, 2)));
    IN_TEST.set(false);
}

/// `color` as the themes' palette has it.
fn hex(color: Color) -> String {
    let [r, g, b] = pixel(color);
    format!("#{r:02X}{g:02X}{b:02X}")
}

/// WCAG's contrast ratio, from 1 (none) to 21 (black on white).
fn contrast(a: &str, b: &str) -> f64 {
    let luminance = |hex: &str| {
        let channel = |i: usize| {
            let c = u8::from_str_radix(&hex[i..i + 2], 16).unwrap() as f64 / 255.0;
            if c <= 0.03928 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(1) + 0.7152 * channel(3) + 0.0722 * channel(5)
    };
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[test]
fn footer_colors_read_on_every_themes_background() {
    // 4.5 is WCAG's minimum for text. Popovers are on the palette's black, and a gradient
    // theme's text can be anywhere on its gradient.
    // Glows too, at their middles, where they're brightest.
    let lights = THEMES.iter().flat_map(|theme| {
        let colors = theme.colors().unwrap_or([theme.background; 3]);
        let glows = theme.glows.iter().map(|glow| glow.0);
        colors
            .into_iter()
            .chain(glows)
            .map(|color| (theme.name, color))
    });
    let backgrounds = lights.chain([("popover", PALETTE[0])]);
    let text = [MUTED, RISE, FALL, BRANCH, NOTE].into_iter();
    let accents = ACCENTS.iter().map(|&(_, accent)| accent);
    for (theme, background) in backgrounds {
        for color in text.clone().chain(accents.clone()) {
            let ratio = contrast(&hex(color), background);
            assert!(ratio >= 4.5, "{color:?} on {theme}: {ratio:.2}");
        }
    }
    for theme in THEMES {
        let colors = theme.colors().unwrap_or([theme.background; 3]);
        for background in colors
            .into_iter()
            .chain(theme.glows.iter().map(|glow| glow.0))
        {
            let ratio = contrast(theme.foreground, background);
            assert!(
                ratio >= 4.5,
                "{}'s own text on {background}: {ratio:.2}",
                theme.name
            );
        }
    }
    // A selected row's prices, whose own colors stay, and its text: 3 is the least for a mark.
    for theme in THEMES {
        let selected = hex(theme.ground(None, SELECTED));
        for color in [MUTED, RISE, FALL, NOTE] {
            let ratio = contrast(&hex(color), &selected);
            assert!(
                ratio >= 3.0,
                "{color:?} selected on {}: {ratio:.2}",
                theme.name
            );
        }
        let ratio = contrast(theme.foreground, &selected);
        assert!(
            ratio >= 4.5,
            "{}'s own text selected: {ratio:.2}",
            theme.name
        );
        for (name, accent) in ACCENTS {
            let picked = hex(theme.ground(Some(accent), PICKED));
            let ratio = contrast(theme.foreground, &picked);
            assert!(ratio >= 3.0, "{}'s on {name}: {ratio:.2}", theme.name);
        }
    }
    // Chips: black text on the accent, and the palette's black.
    for (name, accent) in ACCENTS {
        let ratio = contrast(&hex(Color::Black), &hex(accent));
        assert!(ratio >= 4.5, "black on {name}: {ratio:.2}");
    }
    assert!(
        contrast(&hex(MUTED), "#FFFFFF") >= 3.0,
        "muted reads on a light terminal"
    );
    assert!(
        contrast(&hex(Color::DarkGray), THEMES[0].background) < 2.0,
        "why MUTED exists"
    );
}

#[test]
fn base64_pads_like_the_standard() {
    assert_eq!(base64(b"1"), "MQ==");
    assert_eq!(base64(b"12"), "MTI=");
    assert_eq!(base64(b"123"), "MTIz");
}
