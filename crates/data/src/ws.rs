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
    let opened = tokio::time::timeout(
        Duration::from_secs(10),
        tokio_tungstenite::connect_async_with_config(request, None, true),
    );
    match opened.await {
        Ok(Ok((socket, _))) => Ok(socket),
        Ok(Err(err)) => Err(err.to_string()),
        Err(_) => Err("timed out connecting".into()),
    }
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
}
