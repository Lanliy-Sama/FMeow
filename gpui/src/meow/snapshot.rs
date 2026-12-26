//! The kernel state the UI renders — one immutable snapshot per poll, built
//! by the runtime thread from Meow's REST and WS surface and handed to GPUI.
//! It stands in for FMeow's Riverpod providers (`groupsProvider`,
//! `trafficsProvider`, `requestsProvider`, `logsProvider`, ...).

use std::collections::HashMap;

use serde_json::Value;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProxyNode {
    pub name: String,
    pub kind: String,
    pub alive: Option<bool>,
    pub udp: bool,
    /// The latest delay reading, `history.last().delay`; negative = timed out.
    pub delay: Option<i32>,
}

/// A proxy group — a `/proxies` entry with an `all` list.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Group {
    pub name: String,
    pub kind: String,
    pub now: Option<String>,
    pub icon: String,
    pub hidden: bool,
    pub all: Vec<String>,
}

impl Group {
    /// Whether a member can be picked by hand.
    pub fn selectable(&self) -> bool {
        matches!(
            self.kind.as_str(),
            "Selector" | "URLTest" | "Fallback" | "LoadBalance" | "Relay"
        )
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Connection {
    pub id: String,
    pub host: String,
    pub network: String,
    pub rule: String,
    pub rule_payload: String,
    pub chains: Vec<String>,
    pub upload: u64,
    pub download: u64,
    pub start: String,
    pub process: String,
}

impl Connection {
    pub fn total(&self) -> u64 {
        self.upload + self.download
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LogLine {
    pub level: String,
    pub payload: String,
    pub time: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rank {
    pub name: String,
    pub up: u64,
    pub down: u64,
}

impl Rank {
    pub fn total(&self) -> u64 {
        self.up + self.down
    }
}

/// `GET /traffic/ledger` — per-day traffic by dimension.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ledger {
    /// name = `YYYY-MM-DD`, oldest first.
    pub days: Vec<Rank>,
    pub hosts: Vec<Rank>,
    pub policies: Vec<Rank>,
    pub interfaces: Vec<Rank>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Provider {
    pub name: String,
    pub kind: String,
    pub count: usize,
    pub updated: String,
    pub used: u64,
    pub total: u64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Subscription {
    pub name: String,
    pub url: String,
    pub proxies: usize,
    pub groups: usize,
    pub rules: usize,
    pub updated: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapshot {
    pub connected: bool,
    pub error: Option<String>,
    pub version: String,
    pub mode: String,
    pub log_level: String,
    pub mixed_port: u16,
    pub allow_lan: bool,
    pub tcp_concurrent: bool,
    pub find_process_mode: String,
    pub tun: bool,
    pub tun_auto_route: bool,
    pub tun_dns_hijack: bool,
    pub disable_keep_alive: bool,
    /// Instant rates in bytes per second.
    pub up: u64,
    pub down: u64,
    pub up_total: u64,
    pub down_total: u64,
    /// The chart's samples, oldest first, capped at `trafficSampleLength`.
    pub traffic: Vec<(u64, u64)>,
    pub groups: Vec<Group>,
    pub proxies: HashMap<String, ProxyNode>,
    /// The latest group delay tests, by member name.
    pub delays: HashMap<String, i32>,
    pub connections: Vec<Connection>,
    pub logs: Vec<LogLine>,
    /// Kernel RSS in bytes; 0 until `/memory` reports.
    pub memory: u64,
    pub rules: usize,
    pub providers: Vec<Provider>,
    pub subscriptions: Vec<Subscription>,
    pub ledger: Ledger,
    pub local_ip: String,
    /// `GET /storage/fmeow` — the app's persisted settings blob, `Null` until
    /// the runtime has fetched it.
    pub settings: Value,
}

impl Snapshot {
    pub fn group(&self, name: &str) -> Option<&Group> {
        self.groups.iter().find(|group| group.name == name)
    }

    pub fn delay_of(&self, name: &str) -> Option<i32> {
        if let Some(delay) = self.delays.get(name) {
            return Some(*delay);
        }
        self.proxies.get(name).and_then(|proxy| proxy.delay)
    }

    pub fn tcp_count(&self) -> usize {
        self.connections.iter().filter(|c| c.network.eq_ignore_ascii_case("tcp")).count()
    }

    pub fn udp_count(&self) -> usize {
        self.connections.iter().filter(|c| c.network.eq_ignore_ascii_case("udp")).count()
    }
}

/// What the UI asks the runtime to do; every call is one Meow request.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    /// Launch the kernel (`MEOW_BIN`, `MEOW_CONFIG`, `MEOW_HOME`) and connect.
    Start,
    /// Stop the kernel this app launched, or just let go of a foreign one.
    Stop,
    SetMode(String),
    SelectProxy { group: String, name: String },
    TestGroup { group: String },
    SetTcpConcurrent(bool),
    SetFindProcessMode(String),
    SetTun(bool),
    SetTunAutoRoute(bool),
    SetTunDnsHijack(bool),
    SetDisableKeepAlive(bool),
    /// `POST /api/config/save` — persist the kernel's live config.
    SaveConfig,
    SetLogLevel(String),
    CloseConnection(String),
    CloseAllConnections,
    FlushDns,
    RefreshSubscription(String),
    RefreshAll,
    /// `POST /api/subscriptions {name, url}` — add a subscription.
    AddSubscription { name: String, url: String },
    /// `DELETE /api/subscriptions/{name}` — remove a subscription.
    RemoveSubscription(String),
    /// The app's system-proxy switch, applied to the OS settings.
    SetSystemProxy(bool),
    /// Drop every buffered log line.
    ClearLogs,
    /// `PUT /storage/fmeow` — persist the app's settings blob.
    StoreSettings(Value),
}
