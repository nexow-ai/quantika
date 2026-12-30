use std::io::Read;

use serde_json::json;

use super::*;

/// Gives what it holds a few bytes at a time, as a pipe may.
struct Trickle(Vec<u8>, usize);

impl Read for Trickle {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let rest = &self.0[self.1..];
        let n = rest.len().min(buf.len()).min(3);
        buf[..n].copy_from_slice(&rest[..n]);
        self.1 += n;
        Ok(n)
    }
}

#[test]
fn messages_end_at_each_nul_however_the_pipe_splits_them() {
    let said =
        b"{\"id\":1,\"result\":{}}\0not json\0{\"method\":\"Page.loadEventFired\"}\0{\"id\":2}";
    let read: Vec<Value> = messages(Trickle(said.to_vec(), 0)).collect();
    assert_eq!(
        read,
        [
            json!({"id": 1, "result": {}}),
            json!({"method": "Page.loadEventFired"}),
            json!({"id": 2})
        ],
        "one that isn't JSON is skipped, and the last needs no NUL"
    );
}

#[test]
fn a_session_cookie_is_kept_as_it_was_for_as_long_as_said() {
    let host = json!({
        "name": "sid", "value": "abc", "domain": "app.example.com", "path": "/x",
        "expires": -1, "size": 6, "httpOnly": true, "secure": true, "session": true,
        "sameSite": "Lax", "priority": "Medium", "sourceScheme": "Secure", "sourcePort": 443,
    });
    assert_eq!(
        kept(&host, 99.5),
        json!({
            "expires": 99.5, "name": "sid", "value": "abc", "path": "/x", "secure": true,
            "httpOnly": true, "sameSite": "Lax", "priority": "Medium", "sourceScheme": "Secure",
            "sourcePort": 443, "url": "https://app.example.com/x",
        }),
        "a host's own stays its own: set by its URL, not a domain its subdomains share"
    );
    let shared = json!({
        "name": "pref", "value": "1", "domain": ".example.com", "path": "/", "secure": false,
        "session": true,
    });
    let shared = kept(&shared, 1.0);
    assert_eq!(
        (&shared["domain"], shared.get("url")),
        (&json!(".example.com"), None)
    );
    let plain = kept(
        &json!({"name": "a", "value": "b", "domain": "localhost", "path": "/"}),
        1.0,
    );
    assert_eq!(plain["url"], "http://localhost/");
}

#[test]
fn a_frame_s_size_is_read_from_its_png() {
    // The first bytes of a 1200 by 760 PNG, as Chrome sends them.
    let head = Base64::encode_string(
        b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\x04\xb0\0\0\x02\xf8\x08\x02\0\0\0",
    );
    assert_eq!(png_size(&head), Some((1200, 760)));
    assert_eq!(
        png_size(&Base64::encode_string(b"GIF89a, then nothing like a PNG.")),
        None
    );
    assert_eq!(png_size("short"), None);
}

#[test]
fn zoom_steps_as_chrome_s_and_stays_kept() {
    assert_eq!(step(1.0, true), 1.1);
    assert_eq!(step(1.0, false), 0.9);
    assert_eq!(step(3.0, true), 3.0, "no further");
    assert_eq!(step(0.5, false), 0.5);
    assert_eq!(step(1.2, true), 1.25, "from a zoom between steps");
    let root = std::env::temp_dir().join(format!("quantika-zoom-{}", std::process::id()));
    assert_eq!(zoom(&root), 1.0, "none kept");
    set_zoom(&root, 1.5).unwrap();
    assert_eq!(zoom(&root), 1.5);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(profile(&root)).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o700, "only the user opens the profile");
    }
    fs::write(profile(&root).join("zoom"), "40").unwrap();
    assert_eq!(zoom(&root), 1.0, "one out of reach");
    let _ = fs::remove_dir_all(profile(&root));
}

#[test]
fn a_browser_that_can_t_start_says_why_and_tries_again_when_asked() {
    let (tx, rx) = std::sync::mpsc::sync_channel(8);
    let root = std::env::temp_dir();
    let mut browser = Browser::Off;
    let started = browser.get(&root, &tx).map(|chrome| chrome.id);
    assert!(started.is_ok(), "it starts on a thread of its own");
    assert!(
        matches!(rx.recv_timeout(WAIT), Ok(Event::Wake)),
        "and says when it's done"
    );
    let why = browser.get(&root, &tx).err().unwrap();
    assert!(why.contains("No Chrome in the tests"), "{why}");
    assert!(matches!(browser, Browser::Failed(_)));
    browser.retry();
    assert!(matches!(browser, Browser::Off));
}
