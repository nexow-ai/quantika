use serde_json::json;

use super::*;

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("quantika-keys-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[cfg(unix)]
fn mode(path: &Path) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

#[test]
fn keys_are_kept_where_only_the_user_reads_them_and_never_listed_whole() {
    let keys = temp("kept").join("keys");
    set(
        &keys,
        "main",
        "binance",
        "AbCdEfGh123",
        b"-----BEGIN PRIVATE KEY-----\n",
    )
    .unwrap();
    set(&keys, "practice", "oanda", "101-004-1", b"token-secret").unwrap();
    #[cfg(unix)]
    assert_eq!(mode(&keys.join("main")), 0o700);
    #[cfg(unix)]
    for file in ["venue", "key", "secret"] {
        assert_eq!(mode(&keys.join("main").join(file)), 0o600, "{file}");
    }
    let listed = list(&keys);
    assert_eq!(
        listed,
        "main                 binance      AbCd…\npractice             oanda        101-…\n"
    );
    assert!(!listed.contains("token-secret") && !listed.contains("PRIVATE"));
    let key = read(&keys, "main").unwrap();
    assert_eq!(
        (key.venue.as_str(), key.key.as_str()),
        ("binance", "AbCdEfGh123")
    );
    assert_eq!(
        fs::read(&key.secret).unwrap(),
        b"-----BEGIN PRIVATE KEY-----\n"
    );

    for (name, venue, why) in [
        ("../main", "binance", "isn't a key's name"),
        ("main", "kraken", "no venue \"kraken\""),
    ] {
        let said = set(&keys, name, venue, "", b"").unwrap_err();
        assert!(said.contains(why), "{said}");
    }
    assert!(
        read(&keys, "gone")
            .unwrap_err()
            .contains("keys set gone --venue")
    );
    assert!(list(&temp("none")).starts_with("No keys yet"));
    fs::remove_dir_all(keys.parent().unwrap()).unwrap();
}

#[test]
fn a_project_s_connections_give_its_venues_the_keys_they_name() {
    let dir = temp("connections");
    let keys = dir.join("keys");
    set(&keys, "bn-test", "binance", "TESTKEY", b"test pem").unwrap();
    set(&keys, "bn-main", "binance", "MAINKEY", b"main pem").unwrap();
    set(&keys, "practice", "oanda", "101-1", b" practice-token\n").unwrap();
    set(&keys, "hl", "hyperliquid", "0xabc", b"0xsecret").unwrap();
    let root = dir.join("fx");
    fs::create_dir_all(root.join("strategies")).unwrap();
    let connections = json!({"connections": {
        "binance": {"test": "bn-test", "live": "bn-main"},
        "oanda": {"test": "practice"},
        "hyperliquid": {"live": "hl"},
        "alpaca": {"test": "bn-test"},
        "ibkr": {"address": "127.0.0.1:4002", "account": "DU1"},
    }});
    fs::write(root.join(FILE), connections.to_string()).unwrap();
    let secret = |name: &str| {
        keys.join(name)
            .join("secret")
            .to_string_lossy()
            .into_owned()
    };
    let pair = |var: &'static str, value: &str| (var, value.to_owned());

    let test = values(&root, &keys, &ALL, false);
    assert_eq!(
        test,
        [
            pair("QUANTIKA_BINANCE_KEY", "TESTKEY"),
            pair("QUANTIKA_BINANCE_SECRET_FILE", &secret("bn-test")),
            // An OANDA token is the variable's value, read and trimmed.
            pair("QUANTIKA_OANDA_PRACTICE_TOKEN", "practice-token"),
            pair("QUANTIKA_OANDA_PRACTICE_ACCOUNT", "101-1"),
            pair("QUANTIKA_IBKR_ADDRESS", "127.0.0.1:4002"),
            pair("QUANTIKA_IBKR_ACCOUNT", "DU1"),
        ],
        "alpaca's names a binance key, so it's skipped; hyperliquid has no test key"
    );
    let live = values(&root, &keys, &["binance", "hyperliquid"], true);
    assert_eq!(
        live,
        [
            pair("QUANTIKA_BINANCE_KEY", "MAINKEY"),
            pair("QUANTIKA_BINANCE_SECRET_FILE", &secret("bn-main")),
            pair("QUANTIKA_HYPERLIQUID_SECRET_FILE", &secret("hl")),
            pair("QUANTIKA_HYPERLIQUID_ACCOUNT", "0xabc"),
        ]
    );
    // Only those asked for, and nothing from a file that isn't JSON.
    assert_eq!(values(&root, &keys, &["oanda"], false).len(), 2);
    fs::write(root.join(FILE), "{").unwrap();
    assert!(values(&root, &keys, &ALL, false).is_empty());

    // The project is found from a folder in it, or by data of its own.
    assert_eq!(project(&root.join("strategies")), Some(root.clone()));
    let other = dir.join("other");
    fs::create_dir_all(other.join(".quantika")).unwrap();
    assert_eq!(project(&other), Some(other.clone()));
    assert_eq!(project(&dir), None);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_key_is_named_in_the_project_with_the_rest_of_its_file_kept() {
    let root = std::env::temp_dir().join(format!("quantika-keys-use-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let read = || -> Value { serde_json::from_slice(&fs::read(root.join(FILE)).unwrap()).unwrap() };
    uses(&root, "binance", "test", "binance-test").unwrap();
    uses(&root, "binance", "live", "mine").unwrap();
    uses(&root, "oanda", "test", "oanda-test").unwrap();
    let connections = json!({"binance": {"test": "binance-test", "live": "mine"},
        "oanda": {"test": "oanda-test"}});
    assert_eq!(read(), json!({"connections": connections}));

    fs::write(
        root.join(FILE),
        r#"{"name": "tides", "connections": {"ibkr": {"account": "DU1"}}}"#,
    )
    .unwrap();
    uses(&root, "alpaca", "test", "paper").unwrap();
    assert_eq!(read()["name"], "tides");
    assert_eq!(read()["connections"]["ibkr"]["account"], "DU1");
    assert_eq!(read()["connections"]["alpaca"]["test"], "paper");

    // One it can't read is left as it is.
    fs::write(root.join(FILE), "{").unwrap();
    assert!(uses(&root, "alpaca", "test", "paper").is_err());
    assert_eq!(fs::read_to_string(root.join(FILE)).unwrap(), "{");
    fs::remove_dir_all(&root).unwrap();
}
