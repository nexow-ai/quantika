use super::*;
use crossterm::event::KeyModifiers;

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_owned).collect()
}

fn catalog(name: &str) -> (std::path::PathBuf, Catalog) {
    let home = std::env::temp_dir().join(format!("quantika-form-{name}-{}", std::process::id()));
    let catalog = Catalog::open(&home).unwrap();
    (home, catalog)
}

/// Clears the field with the focus and types `text`.
fn retype(form: &mut Form, text: &str) {
    form.on_key(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL));
    for c in text.chars() {
        form.on_key(key(KeyCode::Char(c)));
    }
}

fn screen(form: &Form) -> String {
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 30)).unwrap();
    terminal.draw(|frame| drop(draw(frame, form))).unwrap();
    let buffer = terminal.backend().buffer();
    (buffer.content.chunks(100))
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn a_spec_goes_into_its_fields_and_comes_back_as_the_same_words() {
    let spec = "sma_cross --symbols SPY,QQQ --interval 1h --from 2024-01-02 --cash 5000 \
                --short fast=5 --fee-unit 0.01";
    let form = Form::new(Kind::Backtest, spec, commands::infos());
    assert!(
        form.more,
        "cash and short are under More options, which open"
    );
    let made = form.words();
    assert_eq!(
        made,
        words(
            "sma_cross --symbols SPY,QQQ --interval 1h --from 2024-01-02 fast=5 --cash 5000 \
             --short --fee-unit 0.01"
        )
    );
    assert!(commands::parse_spec(&made).is_ok());
    // Neither --paper nor --mainnet: the venue's test account.
    let test = Form::new(
        Kind::Live,
        "sma_cross --symbols binance:BTCUSDT",
        commands::infos(),
    );
    let mode = test.fields.iter().find(|field| field.part == Part::Mode);
    assert_eq!(mode.map(Field::value), Some("Test account"));
    assert_eq!(
        test.words(),
        words("sma_cross --symbols binance:BTCUSDT --interval 1m")
    );
    // --paper: Quantika's own simulator.
    let live = Form::new(
        Kind::Live,
        "sma_cross --symbols binance:BTCUSDT --paper",
        commands::infos(),
    );
    let mode = live.fields.iter().find(|field| field.part == Part::Mode);
    assert_eq!(mode.map(Field::value), Some("Simulator"));
    assert!(!live.more);
    assert_eq!(
        live.words(),
        words("sma_cross --symbols binance:BTCUSDT --interval 1m --paper")
    );
}

#[test]
fn a_live_run_trades_in_an_account_by_its_name_or_its_number_if_that_has_a_space() {
    let accounts = [("Main", "QK-1111-1111"), ("Main 2", "QK-2222-2222")];
    let accounts = accounts.map(|(name, number)| (name.to_owned(), number.to_owned()));
    let made = |mode: &str| {
        let spec = format!("sma_cross --symbols SPY {mode}");
        Form::new(Kind::Live, &spec, commands::infos()).trading_in(accounts.to_vec())
    };
    let mode = |form: &Form| {
        let mode = form.fields.iter().find(|field| field.part == Part::Mode);
        mode.unwrap().value().to_owned()
    };
    let spec = |mode: &str| words(&format!("sma_cross --symbols SPY --interval 1m {mode}"));
    let mut form = made("--account Main");
    assert_eq!(
        (mode(&form).as_str(), form.words()),
        ("Account Main", spec("--account Main"))
    );
    let at = form
        .fields
        .iter()
        .position(|field| field.part == Part::Mode)
        .unwrap();
    form.fields[at].on_key(key(KeyCode::Right));
    let second = spec("--account QK-2222-2222");
    assert_eq!(
        (mode(&form).as_str(), form.words()),
        ("Account Main 2", second.clone())
    );
    // As it's kept, and once the project's strategies are known.
    let mut form = made("--account QK-2222-2222");
    form.learn(commands::infos()[..1].to_vec());
    assert_eq!(
        (mode(&form).as_str(), form.words()[3..].to_vec()),
        ("Account Main 2", second[3..].to_vec())
    );
}

#[test]
fn another_strategy_brings_its_parameters_and_a_changed_one_is_said() {
    let mut form = Form::new(Kind::Backtest, "buy_hold --symbols SPY", commands::infos());
    assert_eq!(form.words(), words("buy_hold --symbols SPY --interval 1d"));
    form.on_key(key(KeyCode::Right));
    assert_eq!(form.words(), words("sma_cross --symbols SPY --interval 1d"));
    let fast = (form.rows().iter())
        .position(|row| matches!(row, Row::Field(at) if form.fields[*at].label == "fast"))
        .unwrap();
    form.click(fast);
    retype(&mut form, "5");
    assert_eq!(
        form.words(),
        words("sma_cross --symbols SPY --interval 1d fast=5")
    );
    assert_eq!(form.on_key(key(KeyCode::Enter)), Outcome::Submit);
    assert_eq!(form.on_key(key(KeyCode::Esc)), Outcome::Cancel);
}

#[test]
fn a_mistake_stays_in_the_form_under_its_field() {
    let (home, catalog) = catalog("mistake");
    let mut form = Form::new(
        Kind::Backtest,
        "sma_cross --symbols SPY --from 2024-13-01",
        commands::infos(),
    );
    assert_eq!(form.check(&catalog), None);
    let at = |form: &Form| form.error.as_ref().and_then(|(at, _)| *at).unwrap();
    assert_eq!(form.fields[at(&form)].label, "From");
    assert_eq!(form.rows()[form.focus], Row::Field(at(&form)));
    assert!(screen(&form).contains("✗ --from: 2024-13-01 isn't a YYYY-MM-DD date"));

    // The focus is on From, to fix it. Then it's the bars that are missing, under Symbols.
    retype(&mut form, "2024-01-02");
    assert_eq!(form.check(&catalog), None);
    assert_eq!(form.fields[at(&form)].label, "Symbols");
    assert!(screen(&form).contains("✗ no 1d bars of SPY: fetch them in Data (n)"));

    // A mainnet run without its limits unfolds More options, to the budget.
    let mut live = Form::new(
        Kind::Live,
        "sma_cross --symbols binance:BTCUSDT --mainnet",
        commands::infos(),
    );
    assert!(!live.more);
    assert_eq!(live.check(&catalog), None);
    assert!(live.more);
    assert_eq!(live.fields[at(&live)].label, "Budget");
    retype(&mut live, "1000");
    live.on_key(key(KeyCode::Down));
    retype(&mut live, "100");
    assert_eq!(
        live.check(&catalog),
        Some(words(
            "sma_cross --symbols binance:BTCUSDT --interval 1m --mainnet --budget 1000 \
             --max-drawdown 100"
        ))
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn an_account_s_mistakes_show_under_their_fields() {
    let (home, catalog) = catalog("account");
    for (row, typed, why) in [
        (0, "", "name"),
        (2, "0", "0 isn't over 0"),
        (4, "2020-13-45", "--from is a day in the past"),
    ] {
        let mut form = Form::account(Vec::new());
        let label = form.fields[row].label;
        form.click(row);
        retype(&mut form, typed);
        assert_eq!(form.check(&catalog), None);
        let shown = screen(&form);
        let mut under = shown.lines().skip_while(|line| !line.contains(label));
        let under = under.nth(1).unwrap();
        assert!(under.contains('✗') && under.contains(why), "{shown}");
    }
    let mut form = Form::account(Vec::new());
    form.click(4);
    retype(&mut form, "2020-02-14");
    let words = form.check(&catalog).unwrap().join(" ");
    assert!(words.ends_with("--from 2020-02-14"), "{words}");
    std::fs::remove_dir_all(home).unwrap();
}

#[test]
fn a_projects_strategies_show_their_parameters_once_built() {
    let info = |params| Info {
        name: "zscore",
        about: "far from its mean",
        params,
    };
    let with = |params| {
        let mut all = commands::infos();
        all.push(info(params));
        all
    };
    // Unbuilt, its parameters are unknown: one given goes in Other.
    let spec = "zscore --symbols SPY --interval 1d window=50";
    let mut form = Form::new(Kind::Backtest, spec, with(&[]));
    assert_eq!(form.words(), words(spec));
    form.on_key(key(KeyCode::Down));
    retype(&mut form, "QQQ");
    form.learn(with(&[("window", 100.0), ("z", 2.0)]));
    assert_eq!(
        form.words(),
        words("zscore --symbols QQQ --interval 1d window=50")
    );
    let shown = screen(&form);
    assert!(shown.contains("window") && shown.contains("far from its mean"));
    let Row::Field(at) = form.rows()[form.focus] else {
        panic!("the focus left its field");
    };
    assert_eq!(form.fields[at].label, "Symbols");
}

#[test]
fn a_sweep_tries_values_around_a_backtests_and_keeps_those_of_a_sweep() {
    let swept = |spec: &str| Form::new(Kind::Sweep, spec, commands::infos()).words();
    // A backtest's words: each parameter around what it was, and nothing about ticks.
    assert_eq!(
        swept("sma_cross --symbols SPY fast=10 --ticks --latency-ms 5"),
        words("sma_cross --symbols SPY --interval 1d fast=5,8,10,15,20 slow=50,75,100,150,200")
    );
    // A sweep's are left alone, and a parameter it leaves out stays at its default.
    let own = "sma_cross --symbols SPY --interval 1d fast=5..20:5";
    assert_eq!(swept(own), words(own));
    // Each of the agent's backtests can cost money, so it isn't given any to try.
    assert!(
        !swept("agent --symbols SPY")
            .iter()
            .any(|word| word.contains(','))
    );
    assert_eq!(around(0.1), "0.05,0.075,0.1,0.15,0.2");
    assert_eq!((around(1.0), around(0.0)), ("1,2".into(), "0".into()));

    let mut form = Form::new(Kind::Sweep, own, commands::infos());
    assert!(screen(&form).contains("New sweep · 4 backtests"));
    let row = (form.rows().iter())
        .position(|row| matches!(row, Row::Field(at) if form.fields[*at].label == "slow"));
    form.click(row.unwrap());
    retype(&mut form, "50, 100");
    assert!(screen(&form).contains("New sweep · 8 backtests"));
    assert_eq!(form.words().last().unwrap(), "slow=50,100");
    // Learning the same strategies again keeps what was typed, one value too.
    retype(&mut form, "60");
    form.learn(commands::infos().into_iter().rev().collect());
    assert_eq!(form.words().last().unwrap(), "slow=60");

    // A mistake in its values goes under them.
    let (home, catalog) = catalog("sweep");
    retype(&mut form, "50..10");
    assert_eq!(form.check(&catalog), None);
    let shown = screen(&form);
    let under = shown
        .lines()
        .skip_while(|line| !line.contains("50..10"))
        .nth(1);
    assert!(under.unwrap().contains("✗ slow="), "{shown}");
    std::fs::remove_dir_all(home).unwrap();
}

#[test]
fn a_monte_carlo_is_a_backtest_and_how_often_its_trades_are_drawn() {
    let spec = "sma_cross --symbols SPY --interval 1d --paths 500 fast=5 --seed 3";
    let form = Form::new(Kind::MonteCarlo, spec, commands::infos());
    assert!(form.more, "the seed is under More options");
    assert_eq!(form.words(), words(spec));
    let shown = screen(&form);
    assert!(
        shown.contains("New Monte Carlo") && shown.contains("Times drawn"),
        "{shown}"
    );
    let (home, catalog) = catalog("monte-carlo");
    let mut form = Form::new(
        Kind::MonteCarlo,
        "sma_cross --symbols SPY",
        commands::infos(),
    );
    let row = (form.rows().iter())
        .position(|row| matches!(row, Row::Field(at) if form.fields[*at].label == "Times drawn"));
    form.click(row.unwrap());
    retype(&mut form, "0");
    assert_eq!(form.check(&catalog), None);
    let shown = screen(&form);
    let under = shown
        .lines()
        .skip_while(|line| !line.contains("Times drawn"))
        .nth(1);
    assert!(
        under.unwrap().contains("✗ --paths is a number from 1"),
        "{shown}"
    );
    std::fs::remove_dir_all(home).unwrap();
}
