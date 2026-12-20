//! Dashboard state store — replaces FMeow's Riverpod providers + drift DB
//! for the data the dashboard renders. Meow's WS frames land here; GPUI
//! views observe the entity.

use std::collections::VecDeque;

use crate::meow::models::{ConnectionsFrame, LogFrame, Proxy, TrafficFrame};
use crate::theme::TRAFFIC_SAMPLE_LENGTH;

/// What `maxLogsLength` caps in lib/common/constant.dart.
const MAX_LOGS: usize = crate::theme::MAX_LOGS;
const MAX_REQUESTS: usize = crate::theme::MAX_REQUESTS;

pub struct MeowState {
    /// The `WS /traffic` samples, newest last, capped at the chart's width.
    pub traffic: VecDeque<TrafficFrame>,
    pub connections: ConnectionsFrame,
    pub logs: VecDeque<LogFrame>,
    pub proxies: Vec<Proxy>,
    /// Group name → selected proxy, from `proxies[group].now`.
    pub selections: std::collections::HashMap<String, String>,
    /// The kernel's `GET /version`, shown in settings.
    pub version: String,
}

impl MeowState {
    pub fn new() -> Self {
        Self {
            traffic: VecDeque::with_capacity(TRAFFIC_SAMPLE_LENGTH + 1),
            connections: ConnectionsFrame {
                download_total: 0,
                upload_total: 0,
                connections: None,
            },
            logs: VecDeque::with_capacity(MAX_LOGS + 1),
            proxies: Vec::new(),
            selections: std::collections::HashMap::new(),
            version: String::new(),
        }
    }

    /// One `/traffic` frame; the chart keeps the last
    /// `trafficSampleLength` points.
    pub fn push_traffic(&mut self, frame: TrafficFrame) {
        if self.traffic.len() == TRAFFIC_SAMPLE_LENGTH {
            self.traffic.pop_front();
        }
        self.traffic.push_back(frame);
    }

    /// One `/logs` frame; paused pages may hold twice the cap.
    pub fn push_log(&mut self, frame: LogFrame, paused: bool) {
        let cap = if paused { MAX_LOGS * 2 } else { MAX_LOGS };
        if self.logs.len() == cap {
            self.logs.pop_front();
        }
        self.logs.push_back(frame);
    }

    pub fn push_connections(&mut self, frame: ConnectionsFrame) {
        self.connections = frame;
    }

    /// `PUT /proxies/{group}` then re-read the group's `now` — the write and
    /// the confirmation that replaces `CoreStateSync`'s seq handshake.
    pub fn record_selection(&mut self, group: &str, proxy: &str) {
        self.selections.insert(group.to_string(), proxy.to_string());
    }
}

impl Default for MeowState {
    fn default() -> Self {
        Self::new()
    }
}
