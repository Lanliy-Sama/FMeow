//! Stream pump — feeds `MeowState` from the kernel's WS streams. Replaces
//! the `client.watch` credit machinery: Meow pushes and we store.

use anyhow::Result;

use super::models::{ConnectionsFrame, LogFrame, TrafficFrame};
use super::state::MeowState;
use super::ws::StreamItem;

/// Drain every open stream into the shared state. Each pump owns its
/// receiver; a `Closed` item ends it, and the caller resubscribes.
pub async fn pump_traffic(mut rx: flume::Receiver<StreamItem>, mut on_frame: impl FnMut(TrafficFrame)) {
    while let Ok(item) = rx.recv_async().await {
        match item {
            StreamItem::Message(value) => {
                if let Ok(frame) = serde_json::from_value::<TrafficFrame>(value) {
                    on_frame(frame);
                }
            }
            StreamItem::Closed => break,
        }
    }
}

pub async fn pump_connections(
    mut rx: flume::Receiver<StreamItem>,
    mut on_frame: impl FnMut(ConnectionsFrame),
) {
    while let Ok(item) = rx.recv_async().await {
        match item {
            StreamItem::Message(value) => {
                if let Ok(frame) = serde_json::from_value::<ConnectionsFrame>(value) {
                    on_frame(frame);
                }
            }
            StreamItem::Closed => break,
        }
    }
}

pub async fn pump_logs(mut rx: flume::Receiver<StreamItem>, mut on_frame: impl FnMut(LogFrame)) {
    while let Ok(item) = rx.recv_async().await {
        match item {
            StreamItem::Message(value) => {
                if let Ok(frame) = serde_json::from_value::<LogFrame>(value) {
                    on_frame(frame);
                }
            }
            StreamItem::Closed => break,
        }
    }
}

/// Open the three dashboard streams against a running kernel. Returns the
/// receivers so GPUI's async executor can pump them into `MeowState`.
pub async fn open_streams(
    api: &super::api::MeowApi,
) -> Result<(
    flume::Receiver<StreamItem>,
    flume::Receiver<StreamItem>,
    flume::Receiver<StreamItem>,
)> {
    let traffic = api.watch_traffic().await?;
    let connections = api.watch_connections().await?;
    let logs = api.watch_logs("info").await?;
    Ok((traffic, connections, logs))
}
