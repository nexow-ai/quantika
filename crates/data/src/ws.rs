//! WebSocket connections for live connectors: each runs on a thread of its own, with a
//! single-threaded tokio runtime, so the engine's thread never waits on the network.

use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use tokio::net::TcpStream;
use tokio::runtime::{Builder, Runtime};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

use tokio_tungstenite::tungstenite::client::IntoClientRequest;
pub use tokio_tungstenite::tungstenite::{self, Message};

pub type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// A runtime for one connector thread.
pub fn runtime() -> Result<Runtime, String> {
    Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|err| format!("couldn't start a network runtime: {err}"))
}

/// After this long without a word, a connection is pinged, which a live server answers.
const ASK: Duration = Duration::from_secs(20);
/// And after this long it counts as dropped: one that died without closing, as a sleeping
/// laptop's or a lost Wi-Fi's does, never ends a read.
pub const QUIET: Duration = Duration::from_secs(60);

/// `socket`'s next message, or None once it drops, or stays silent for [`QUIET`] even when
/// pinged. Quiet streams, an account's with no orders, a market's that is closed, live on.
pub async fn next(socket: &mut Socket) -> Option<Result<Message, tungstenite::Error>> {
    if let Ok(message) = tokio::time::timeout(ASK, socket.next()).await {
        return message;
    }
    socket.send(Message::Ping(Default::default())).await.ok()?;
    tokio::time::timeout(QUIET - ASK, socket.next())
        .await
        .unwrap_or(None)
}

/// When a socket was last heard from, for a loop that waits on more than the socket, where a
/// timeout on each read would start over each time something else comes.
pub struct Heard {
    at: tokio::time::Instant,
    pinged: bool,
}

impl Default for Heard {
    fn default() -> Heard {
        Heard {
            at: tokio::time::Instant::now(),
            pinged: false,
        }
    }
}

impl Heard {
    /// Something came.
    pub fn heard(&mut self) {
        *self = Heard::default();
    }

    /// Done once the socket has been silent too long: true to ping it, false to give it up.
    pub async fn quiet(&mut self) -> bool {
        match self.pinged {
            false => {
                tokio::time::sleep_until(self.at + ASK).await;
                self.pinged = true;
                true
            }
            true => {
                tokio::time::sleep_until(self.at + QUIET).await;
                false
            }
        }
    }
}

/// Opens `request`, a URL or a request with headers, giving up after 10 seconds. Errors don't
/// repeat the URL, which may hold a key. Without Nagle's delay, so the second of two orders sent
/// together doesn't wait for the first's acknowledgement: a round trip to the venue.
pub async fn connect(request: impl IntoClientRequest + Unpin) -> Result<Socket, String> {
    let request = request
        .into_client_request()
        .map_err(|err| err.to_string())?;
    let opened = async {
        match proxy(request.uri()) {
            None => tokio_tungstenite::connect_async_with_config(request, None, true).await,
            Some((proxy, to)) => {
                let tunnel = tokio::task::spawn_blocking(move || tunnel(&proxy, &to));
                let stream = (tunnel.await)
                    .map_err(std::io::Error::other)
                    .flatten()
                    .and_then(TcpStream::from_std)?;
                tokio_tungstenite::client_async_tls_with_config(request, stream, None, None).await
            }
        }
    };
    match tokio::time::timeout(Duration::from_secs(10), opened).await {
        Ok(Ok((socket, _))) => Ok(socket),
        Ok(Err(err)) => Err(err.to_string()),
        Err(_) => Err("timed out connecting".into()),
    }
}

/// The proxy a `wss://` connection to `uri` goes through, as curl's would: `HTTPS_PROXY`'s, if
/// it's an `http://` one, and where it's to. A sandboxed program reaches the network only so.
fn proxy(uri: &tungstenite::http::Uri) -> Option<(String, String)> {
    let host = uri.host().filter(|_| uri.scheme_str() == Some("wss"))?;
    let proxy = ["HTTPS_PROXY", "https_proxy"]
        .iter()
        .find_map(|name| std::env::var(name).ok().filter(|proxy| !proxy.is_empty()))?;
    let proxy = proxy
        .strip_prefix("http://")?
        .trim_end_matches('/')
        .to_owned();
    Some((proxy, format!("{host}:{}", uri.port_u16().unwrap_or(443))))
}

/// A connection to `to` through the HTTP proxy at `proxy`, `[user:password@]host:port`, which
/// answers CONNECT with 200 before passing bytes both ways.
fn tunnel(proxy: &str, to: &str) -> std::io::Result<std::net::TcpStream> {
    use std::io::{Error, Read, Write};
    // ponytail: the user and password as they're written, not percent-decoded: a sandbox's are
    // letters and digits.
    let (login, at) = match proxy.rsplit_once('@') {
        Some((login, at)) => (Some(login), at),
        None => (None, proxy),
    };
    let mut stream = std::net::TcpStream::connect(at)?;
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    stream.set_nodelay(true)?;
    let mut ask = format!("CONNECT {to} HTTP/1.1\r\nHost: {to}\r\n");
    if let Some(login) = login {
        use base64ct::Encoding;
        let login = base64ct::Base64::encode_string(login.as_bytes());
        ask += &format!("Proxy-Authorization: Basic {login}\r\n");
    }
    stream.write_all(format!("{ask}\r\n").as_bytes())?;
    // Its answer's head: nothing follows it until the TLS this end starts.
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        let mut byte = [0];
        if stream.read(&mut byte)? == 0 || head.len() > 8192 {
            return Err(Error::other("the proxy closed the connection"));
        }
        head.push(byte[0]);
    }
    let status = head.split(|&byte| byte == b' ').nth(1).unwrap_or_default();
    if status != b"200" {
        let line = String::from_utf8_lossy(&head);
        let line = line.lines().next().unwrap_or_default().to_owned();
        return Err(Error::other(format!("the proxy refused: {line}")));
    }
    stream.set_read_timeout(None)?;
    stream.set_nonblocking(true)?;
    Ok(stream)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::TcpListener;

    /// A server on this machine that takes one connection; `answers` whether it reads, and so
    /// answers pings, as tungstenite does while it reads.
    async fn server(answers: bool) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let mut socket = tokio_tungstenite::accept_async(stream).await.unwrap();
            match answers {
                true => while socket.next().await.is_some() {},
                false => std::future::pending().await,
            }
        });
        format!("ws://{address}")
    }

    #[tokio::test(start_paused = true)]
    #[cfg_attr(
        not(target_os = "linux"),
        ignore = "the paused clock runs on while an answer is on its way, which only Linux gives at once"
    )]
    async fn a_quiet_socket_is_pinged_and_a_dead_one_given_up() {
        let mut socket = connect(server(true).await).await.unwrap();
        let MaybeTlsStream::Plain(stream) = socket.get_ref() else {
            panic!("a plain connection");
        };
        assert!(stream.nodelay().unwrap(), "no Nagle delay");
        // Silent, but alive: the ping's answer comes.
        let started = tokio::time::Instant::now();
        assert!(matches!(
            next(&mut socket).await,
            Some(Ok(Message::Pong(_)))
        ));
        assert_eq!(started.elapsed(), ASK);

        let mut socket = connect(server(false).await).await.unwrap();
        let started = tokio::time::Instant::now();
        assert!(next(&mut socket).await.is_none());
        assert_eq!(started.elapsed(), QUIET);

        let mut heard = Heard::default();
        let started = tokio::time::Instant::now();
        assert!(heard.quiet().await, "first, a ping");
        assert!(!heard.quiet().await, "then, given up");
        assert_eq!(started.elapsed(), QUIET);
        heard.heard();
        assert!(heard.quiet().await);
    }

    #[test]
    fn a_tunnel_through_a_proxy_logs_in_and_says_why_it_was_refused() {
        use std::io::{Read, Write};
        // A proxy that lets the first CONNECT through, and echoes what follows, but not the second.
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let at = listener.local_addr().unwrap();
        let proxy = std::thread::spawn(move || {
            let mut asked = Vec::new();
            for answer in [
                "200 Connection established",
                "407 Proxy Authentication Required",
            ] {
                let (mut stream, _) = listener.accept().unwrap();
                let mut head = Vec::new();
                while !head.ends_with(b"\r\n\r\n") {
                    let mut byte = [0];
                    stream.read_exact(&mut byte).unwrap();
                    head.push(byte[0]);
                }
                asked.push(String::from_utf8(head).unwrap());
                write!(stream, "HTTP/1.1 {answer}\r\n\r\n").unwrap();
                let mut byte = [0];
                if stream.read_exact(&mut byte).is_ok() {
                    stream.write_all(&byte).unwrap();
                }
            }
            asked
        });
        let mut stream = tunnel(&format!("u:p@{at}"), "stream.example:9443").unwrap();
        stream.set_nonblocking(false).unwrap();
        stream.write_all(b"x").unwrap();
        let mut echoed = [0];
        stream.read_exact(&mut echoed).unwrap();
        assert_eq!(&echoed, b"x", "bytes pass once it's open");
        let refused = tunnel(&at.to_string(), "stream.example:9443").unwrap_err();
        assert!(refused.to_string().contains("407"), "{refused}");
        let asked = proxy.join().unwrap();
        // "dTpw" is "u:p" in base64.
        assert_eq!(
            asked[0],
            "CONNECT stream.example:9443 HTTP/1.1\r\nHost: stream.example:9443\r\n\
             Proxy-Authorization: Basic dTpw\r\n\r\n"
        );
        assert!(
            !asked[1].contains("Proxy-Authorization"),
            "no login, none sent"
        );
    }
}
