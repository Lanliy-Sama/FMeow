//! Typed views over Meow's JSON responses — the shapes the dashboard reads.
//! Kept tolerant: unknown fields are ignored, absent ones fall back, so a
//! kernel upgrade never hard-crashes the UI.

use serde::Deserialize;

/// `GET /version`
#[derive(Deserialize)]
pub struct Version {
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub meta: bool,
}

/// `GET /configs` — the fields the dashboard and settings read.
#[derive(Deserialize)]
pub struct Configs {
    #[serde(default)]
    pub port: u16,
    #[serde(default)]
    pub socks_port: u16,
    #[serde(default, rename = "mixed-port")]
    pub mixed_port: u16,
    #[serde(default, rename = "allow-lan")]
    pub allow_lan: bool,
    #[serde(default)]
    pub mode: String,
    #[serde(default, rename = "log-level")]
    pub log_level: String,
    #[serde(default)]
    pub tun: Option<TunState>,
}

/// `configs.tun` — the settings page's TUN switch reads `enable`.
#[derive(Deserialize)]
pub struct TunState {
    #[serde(default)]
    pub enable: bool,
    #[serde(default)]
    pub stack: Option<String>,
}

/// `GET /proxies` — keyed by name.
#[derive(Deserialize)]
pub struct ProxiesSnapshot {
    #[serde(default)]
    pub proxies: std::collections::HashMap<String, Proxy>,
}

/// One proxy or group in `/proxies`.
#[derive(Deserialize)]
pub struct Proxy {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub now: Option<String>,
    #[serde(default)]
    pub all: Option<Vec<String>>,
    #[serde(default)]
    pub history: Vec<DelayEntry>,
}

impl Proxy {
    /// The latest delay reading, as the proxies page colors it.
    pub fn last_delay(&self) -> Option<i32> {
        self.history.last().map(|entry| entry.delay)
    }
}

/// `history[]` in a proxy.
#[derive(Deserialize)]
pub struct DelayEntry {
    #[serde(default)]
    pub delay: i32,
    #[serde(default)]
    #[serde(rename = "meanDelay")]
    pub mean_delay: Option<u32>,
}

/// `GET /rules`
#[derive(Deserialize)]
pub struct RulesSnapshot {
    #[serde(default)]
    pub rules: Vec<Rule>,
}

#[derive(Deserialize)]
pub struct Rule {
    #[serde(default)]
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub payload: String,
    #[serde(default)]
    pub proxy: String,
}

/// One `WS /traffic` frame: `up`/`down` are instant rates, `*Total` counters.
#[derive(Deserialize)]
pub struct TrafficFrame {
    #[serde(default)]
    pub up: u64,
    #[serde(default)]
    pub down: u64,
    #[serde(default, rename = "upTotal")]
    pub up_total: u64,
    #[serde(default, rename = "downTotal")]
    pub down_total: u64,
}

/// `GET /connections` and `WS /connections` frames share this shape.
#[derive(Deserialize)]
pub struct ConnectionsFrame {
    #[serde(default, rename = "downloadTotal")]
    pub download_total: u64,
    #[serde(default, rename = "uploadTotal")]
    pub upload_total: u64,
    #[serde(default)]
    pub connections: Option<Vec<Connection>>,
}

#[derive(Deserialize)]
pub struct Connection {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub upload: u64,
    #[serde(default)]
    pub download: u64,
    #[serde(default)]
    pub start: String,
    #[serde(default)]
    pub chains: Vec<String>,
    #[serde(default)]
    pub rule: Option<String>,
    #[serde(default)]
    pub metadata: ConnectionMetadata,
}

#[derive(Deserialize, Default)]
pub struct ConnectionMetadata {
    #[serde(default)]
    #[serde(rename = "network")]
    pub network: String,
    #[serde(default, rename = "host")]
    pub host: String,
    #[serde(default, rename = "destinationIP")]
    pub destination_ip: String,
    #[serde(default, rename = "destinationPort")]
    pub destination_port: String,
    #[serde(default, rename = "sourceIP")]
    pub source_ip: String,
    #[serde(default, rename = "sourcePort")]
    pub source_port: String,
}

/// One `WS /logs` frame.
#[derive(Deserialize)]
pub struct LogFrame {
    #[serde(default)]
    #[serde(rename = "type")]
    pub level: String,
    #[serde(default)]
    pub payload: String,
}

/// `GET /statistics` — meow's cumulative counters plus per-proxy bytes; the
/// usage page's session totals and FMeow's `UsageSum` both read from here.
#[derive(Deserialize)]
pub struct Statistics {
    #[serde(default, rename = "uploadTotal")]
    pub upload_total: u64,
    #[serde(default, rename = "downloadTotal")]
    pub download_total: u64,
    #[serde(default)]
    pub proxies: std::collections::HashMap<String, ProxyTraffic>,
}

/// `statistics.proxies[name]`
#[derive(Deserialize)]
pub struct ProxyTraffic {
    #[serde(default)]
    pub up: u64,
    #[serde(default)]
    pub down: u64,
}

/// One row of `GET /traffic/ledger?by=host|app|policy|interface` — meow's
/// persistent per-day table (62 days) standing in for FMeow's drift `usage`.
#[derive(Deserialize)]
pub struct LedgerRow {
    #[serde(default)]
    pub day: String,
    #[serde(default, rename = "key")]
    pub name: String,
    #[serde(default)]
    pub up: u64,
    #[serde(default)]
    pub down: u64,
}

impl LedgerRow {
    pub fn total(&self) -> u64 {
        self.up + self.down
    }
}

/// `GET /traffic/ledger` response: either a bare array or `{ rows: [...] }`.
#[derive(Deserialize)]
pub struct LedgerSnapshot {
    #[serde(default)]
    pub rows: Vec<LedgerRow>,
}
