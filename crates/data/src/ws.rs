//! WebSocket connections for live connectors: each runs on a thread of its own, with a
//! single-threaded tokio runtime, so the engine's thread never waits on the network.

use std::time::Duration;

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

/// Opens `request`, a URL or a request with headers, giving up after 10 seconds. Errors don't
/// repeat the URL, which may hold a key.
pub async fn connect(request: impl IntoClientRequest + Unpin) -> Result<Socket, String> {
    let opened = tokio::time::timeout(
        Duration::from_secs(10),
        tokio_tungstenite::connect_async(request),
    );
    match opened.await {
        Ok(Ok((socket, _))) => Ok(socket),
        Ok(Err(err)) => Err(err.to_string()),
        Err(_) => Err("timed out connecting".into()),
    }
}
