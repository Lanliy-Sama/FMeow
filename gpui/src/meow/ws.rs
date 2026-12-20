//! WebSocket subscription helper for Meow's streaming endpoints
//! (`/traffic`, `/logs`, `/memory`, `/connections`).

use std::time::Duration;

use anyhow::Result;
use futures::{SinkExt, StreamExt};
use serde_json::Value;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;

const PING_INTERVAL: Duration = Duration::from_secs(30);

/// One message from a Meow stream. `Closed` marks the socket dropping so the
/// consumer can resubscribe.
pub enum StreamItem {
    Message(Value),
    Closed,
}

pub struct WsStream {
    pub url: String,
    pub secret: Option<String>,
}

impl WsStream {
    /// Connect and yield a channel of decoded JSON messages.
    pub async fn connect(self) -> Result<flume::Receiver<StreamItem>> {
        let mut request = self.url.into_client_request()?;
        if let Some(secret) = self.secret.as_deref() {
            request.headers_mut().insert(
                "Authorization",
                format!("Bearer {secret}").parse().expect("valid header"),
            );
        }
        let (ws, _response) = tokio_tungstenite::connect_async(request).await?;
        let (mut sink, mut stream) = ws.split();

        let (tx, rx) = flume::bounded::<StreamItem>(1024);
        tokio::spawn(async move {
            let mut ping = tokio::time::interval(PING_INTERVAL);
            ping.tick().await; // first tick fires immediately
            loop {
                tokio::select! {
                    message = stream.next() => {
                        match message {
                            Some(Ok(msg)) => {
                                let item = match msg {
                                    tokio_tungstenite::tungstenite::Message::Text(text) => {
                                        match serde_json::from_str::<Value>(&text) {
                                            Ok(value) => StreamItem::Message(value),
                                            Err(_) => continue,
                                        }
                                    }
                                    tokio_tungstenite::tungstenite::Message::Ping(_)
                                    | tokio_tungstenite::tungstenite::Message::Pong(_) => continue,
                                    tokio_tungstenite::tungstenite::Message::Close(_) => {
                                        StreamItem::Closed
                                    }
                                    // Binary frames are not part of Meow's
                                    // streaming contract; treat them as a
                                    // lost session rather than garbage data.
                                    _ => StreamItem::Closed,
                                };
                                if tx.send_async(item).await.is_err() {
                                    break;
                                }
                            }
                            _ => {
                                let _ = tx.send_async(StreamItem::Closed).await;
                                break;
                            }
                        }
                    }
                    _ = ping.tick() => {
                        let _ = sink
                            .send(tokio_tungstenite::tungstenite::Message::Ping(Vec::new()))
                            .await;
                    }
                }
            }
        });
        Ok(rx)
    }
}
