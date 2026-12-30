//! The kernel runtime — one OS thread with its own tokio runtime that polls
//! the Meow controller and streams its logs, publishing a `Snapshot` a
//! second for GPUI to render. Commands flow back over a flume channel, so
//! the UI thread never blocks on the kernel.

use std::collections::{HashMap, VecDeque};
use std::net::UdpSocket;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use flume::{Receiver, Sender};
use serde_json::{json, Value};

use super::api::MeowApi;
use super::client::Client;
use super::snapshot::{
    Command, Connection, Group, Ledger, LogLine, ProxyNode, Provider, Rank, Snapshot,
    Subscription,
};
use super::ws::StreamItem;
use crate::theme;

type LogBuffer = Arc<Mutex<VecDeque<LogLine>>>;

/// The runtime's two ends: commands in, snapshots out.
pub struct Handle {
    pub commands: Sender<Command>,
    pub snapshots: Receiver<Snapshot>,
    pub endpoint: String,
}

impl Handle {
    pub fn send(&self, command: Command) {
        let _ = self.commands.send(command);
    }
}

/// `MEOW_ENDPOINT`, else the controller Meow binds by default.
pub fn endpoint() -> String {
    std::env::var("MEOW_ENDPOINT").unwrap_or_else(|_| "http://127.0.0.1:9090".to_string())
}

/// `MEOW_SECRET`, the controller's `secret:`.
pub fn secret() -> Option<String> {
    std::env::var("MEOW_SECRET").ok().filter(|secret| !secret.is_empty())
}

/// Start the runtime thread.
pub fn spawn(endpoint: String, secret: Option<String>) -> Handle {
    let (commands, command_rx) = flume::unbounded::<Command>();
    let (snapshots, snapshot_rx) = flume::unbounded::<Snapshot>();
    let thread_endpoint = endpoint.clone();
    let _ = std::thread::Builder::new()
        .name("meow-runtime".to_string())
        .spawn(move || run(thread_endpoint, secret, command_rx, snapshots));
    Handle { commands, snapshots: snapshot_rx, endpoint }
}

fn run(endpoint: String, secret: Option<String>, commands: Receiver<Command>, snapshots: Sender<Snapshot>) {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build();
    let Ok(runtime) = runtime else { return };
    runtime.block_on(async move {
        let client = match Client::new(endpoint, secret.clone()) {
            Ok(client) => client,
            Err(error) => {
                let mut snap = Snapshot::default();
                snap.error = Some(error.to_string());
                let _ = snapshots.send(snap);
                return;
            }
        };
        let logs: LogBuffer = Arc::new(Mutex::new(VecDeque::new()));
        let memory = Arc::new(AtomicU64::new(0));
        tokio::spawn(pump_logs(client.clone(), Arc::clone(&logs)));
        tokio::spawn(pump_memory(client.clone(), Arc::clone(&memory)));
        let mut state = Runtime::new(client, snapshots, logs, memory);
        state.snap.local_ip = local_ip().unwrap_or_default();
        // The app's persisted settings ride in every snapshot; fetch them once
        // before the loop so the first frame already has them.
        if let Ok(stored) = state.get("storage/fmeow").await {
            if stored.is_object() {
                state.snap.settings = stored;
            }
        }
        // Start the kernel the way the old app bundled its core: when nothing
        // answers the controller yet, launch our own and let the probe loop
        // reconnect every second.
        if state.get("version").await.is_err() {
            state.command(Command::Start).await;
        }
        state.publish();
        loop {
            while let Ok(command) = commands.try_recv() {
                state.command(command).await;
            }
            state.tick().await;
            tokio::time::sleep(Duration::from_millis(1000)).await;
        }
    });
}

struct Runtime {
    client: Client,
    snapshots: Sender<Snapshot>,
    logs: LogBuffer,
    memory: Arc<AtomicU64>,
    snap: Snapshot,
    tick: u64,
    force: bool,
    last_totals: Option<(u64, u64, Instant)>,
    /// The kernel this app launched, if it launched one.
    child: Option<std::process::Child>,
}

impl Runtime {
    fn new(client: Client, snapshots: Sender<Snapshot>, logs: LogBuffer, memory: Arc<AtomicU64>) -> Self {
        Self {
            client,
            snapshots,
            logs,
            memory,
            snap: Snapshot::default(),
            tick: 0,
            force: false,
            last_totals: None,
            child: None,
        }
    }

    async fn get(&self, path: &str) -> anyhow::Result<Value> {
        self.client.get(path).await
    }

    fn failed(&mut self, error: anyhow::Error) {
        self.snap.connected = false;
        self.snap.error = Some(self.startup_message(error));
    }

    /// A probe failed while down. While the kernel we launched is still
    /// coming up, say so instead of surfacing the raw connect error; once
    /// the process is gone, show what actually happened.
    fn startup_message(&mut self, error: anyhow::Error) -> String {
        let alive = match self.child.as_mut() {
            Some(child) => matches!(child.try_wait(), Ok(None)),
            None => false,
        };
        if alive {
            return "内核启动中…".to_string();
        }
        error.to_string().chars().take(160).collect()
    }

    fn publish(&self) {
        let _ = self.snapshots.send(self.snap.clone());
    }

    /// One second of the kernel: probe, then poll on each endpoint's cadence.
    async fn tick(&mut self) {
        self.tick += 1;
        if !self.snap.connected {
            match self.get("version").await {
                Ok(value) => {
                    self.snap.connected = true;
                    self.snap.error = None;
                    self.snap.version = text(&value, "version").unwrap_or_default();
                    self.last_totals = None;
                    self.force = true;
                }
                Err(error) => {
                    self.snap.connected = false;
                    let message = self.startup_message(error);
                    if self.snap.error.as_deref() != Some(message.as_str()) {
                        self.snap.error = Some(message);
                        self.publish();
                    }
                    return;
                }
            }
        }
        let tick = self.tick;
        let force = self.force;
        self.force = false;
        if force || tick % 2 == 1 {
            self.poll_configs().await;
        }
        if force || tick % 30 == 1 {
            if let Ok(value) = self.get("version").await {
                self.snap.version = text(&value, "version").unwrap_or_default();
            }
        }
        if force || tick % 2 == 0 {
            self.poll_proxies().await;
        }
        self.poll_connections().await;
        self.poll_statistics().await;
        if force || tick % 15 == 3 {
            if let Ok(value) = self.get("rules").await {
                self.snap.rules = value
                    .get("rules")
                    .and_then(Value::as_array)
                    .map(Vec::len)
                    .unwrap_or(0);
            }
        }
        if force || tick % 30 == 5 {
            self.poll_providers().await;
        }
        if force || tick % 60 == 7 {
            self.poll_subscriptions().await;
            self.poll_ledger().await;
        }
        self.snap.memory = self.memory.load(Ordering::Relaxed);
        self.pull_logs();
        self.publish();
    }

    async fn poll_configs(&mut self) {
        let value = match self.get("configs").await {
            Ok(value) => value,
            Err(error) => return self.failed(error),
        };
        self.snap.mode = text(&value, "mode").unwrap_or_default();
        self.snap.log_level = text(&value, "log-level").unwrap_or_default();
        self.snap.mixed_port = number(&value, &["mixed-port"]).unwrap_or(0) as u16;
        self.snap.allow_lan = flag(&value, "allow-lan").unwrap_or(false);
        self.snap.tcp_concurrent = flag(&value, "tcp-concurrent").unwrap_or(false);
        self.snap.find_process_mode = text(&value, "find-process-mode").unwrap_or_default();
        self.snap.disable_keep_alive = flag(&value, "disable-keep-alive").unwrap_or(false);
        let tun = value.get("tun").cloned().unwrap_or_default();
        self.snap.tun = tun.get("enable").and_then(Value::as_bool).unwrap_or(false);
        self.snap.tun_auto_route = tun.get("auto-route").and_then(Value::as_bool).unwrap_or(false);
        self.snap.tun_dns_hijack = tun
            .get("dns-hijack")
            .and_then(Value::as_array)
            .map(|hijacks| !hijacks.is_empty())
            .unwrap_or(false);
    }

    async fn poll_proxies(&mut self) {
        let value = match self.get("proxies").await {
            Ok(value) => value,
            Err(error) => return self.failed(error),
        };
        let mut groups = Vec::new();
        let mut proxies = HashMap::new();
        parse_proxies(&value, &mut groups, &mut proxies);
        self.snap.groups = groups;
        self.snap.proxies = proxies;
    }

    async fn poll_connections(&mut self) {
        let value = match self.get("connections").await {
            Ok(value) => value,
            Err(error) => return self.failed(error),
        };
        let mut rows: Vec<Connection> = value
            .get("connections")
            .and_then(Value::as_array)
            .map(|items| items.iter().map(parse_connection).collect())
            .unwrap_or_default();
        rows.truncate(theme::MAX_REQUESTS);
        self.snap.connections = rows;
    }

    /// Speeds come from the difference between two `/statistics` readings.
    async fn poll_statistics(&mut self) {
        let value = match self.get("statistics").await {
            Ok(value) => value,
            Err(error) => return self.failed(error),
        };
        let up_total = number(&value, &["uploadTotal", "upload", "upTotal", "up"]).unwrap_or(0);
        let down_total = number(&value, &["downloadTotal", "download", "downTotal", "down"]).unwrap_or(0);
        let now = Instant::now();
        if let Some((last_up, last_down, at)) = self.last_totals {
            let elapsed = now.duration_since(at).as_secs_f64().max(0.25);
            let up = (up_total.saturating_sub(last_up) as f64 / elapsed) as u64;
            let down = (down_total.saturating_sub(last_down) as f64 / elapsed) as u64;
            self.snap.up = up;
            self.snap.down = down;
            self.snap.traffic.push((up, down));
            let excess = self.snap.traffic.len().saturating_sub(theme::TRAFFIC_SAMPLE_LENGTH);
            if excess > 0 {
                self.snap.traffic.drain(..excess);
            }
        }
        self.snap.up_total = up_total;
        self.snap.down_total = down_total;
        self.last_totals = Some((up_total, down_total, now));
    }

    async fn poll_providers(&mut self) {
        let value = match self.get("providers/proxies").await {
            Ok(value) => value,
            Err(_) => return,
        };
        let mut providers = Vec::new();
        if let Some(map) = value.get("providers").and_then(Value::as_object) {
            for (name, entry) in map {
                let info = entry.get("subscriptionInfo");
                providers.push(Provider {
                    name: name.clone(),
                    kind: text(entry, "vehicleType").or_else(|| text(entry, "type")).unwrap_or_default(),
                    count: entry.get("proxies").and_then(Value::as_array).map(Vec::len).unwrap_or(0),
                    updated: text(entry, "updatedAt").unwrap_or_default(),
                    used: info.and_then(|i| number(i, &["Upload", "upload"])).unwrap_or(0)
                        + info.and_then(|i| number(i, &["Download", "download"])).unwrap_or(0),
                    total: info.and_then(|i| number(i, &["Total", "total"])).unwrap_or(0),
                });
            }
        }
        self.snap.providers = providers;
    }

    async fn poll_subscriptions(&mut self) {
        let value = match self.get("api/subscriptions").await {
            Ok(value) => value,
            Err(_) => match self.get("subscriptions").await {
                Ok(value) => value,
                Err(_) => return,
            },
        };
        let items = value.as_array().cloned().unwrap_or_default();
        self.snap.subscriptions = items.iter().map(parse_subscription).collect();
    }

    /// `GET /traffic/ledger` per dimension; day totals are summed off the
    /// host rows.
    async fn poll_ledger(&mut self) {
        let (from, to) = (day_string(-61), day_string(0));
        let mut ledger = Ledger::default();
        let mut days: HashMap<String, (u64, u64)> = HashMap::new();
        for (by, into) in [
            ("host", 0usize),
            ("policy", 1usize),
            ("interface", 2usize),
        ] {
            let path = format!("traffic/ledger?by={by}&from={from}&to={to}");
            let Ok(value) = self.get(&path).await else { continue };
            let rows = parse_ledger(&value);
            if into == 0 {
                for (day, up, down) in parse_ledger_days(&value) {
                    let entry = days.entry(day).or_insert((0, 0));
                    entry.0 += up;
                    entry.1 += down;
                }
            }
            match into {
                0 => ledger.hosts = rows,
                1 => ledger.policies = rows,
                _ => ledger.interfaces = rows,
            }
        }
        let mut keys: Vec<String> = days.keys().cloned().collect();
        keys.sort();
        ledger.days = keys
            .into_iter()
            .map(|day| Rank { name: day.clone(), up: days[&day].0, down: days[&day].1 })
            .collect();
        self.snap.ledger = ledger;
    }

    fn pull_logs(&mut self) {
        let mut buffer = match self.logs.lock() {
            Ok(buffer) => buffer,
            Err(poisoned) => poisoned.into_inner(),
        };
        let fresh: Vec<LogLine> = buffer.drain(..).collect();
        drop(buffer);
        if fresh.is_empty() {
            return;
        }
        self.snap.logs.extend(fresh);
        let excess = self.snap.logs.len().saturating_sub(theme::MAX_LOGS);
        if excess > 0 {
            self.snap.logs.drain(..excess);
        }
    }

    async fn command(&mut self, command: Command) {
        let api = MeowApi::new(self.client.clone());
        let result: anyhow::Result<()> = match command {
            Command::SetMode(mode) => api.patch_config(json!({ "mode": mode })).await,
            Command::SelectProxy { group, name } => api.select_proxy(&group, &name).await,
            Command::SetTcpConcurrent(value) => api.patch_config(json!({ "tcp-concurrent": value })).await,
            Command::SetFindProcessMode(mode) => api.patch_config(json!({ "find-process-mode": mode })).await,
            Command::SetTunAutoRoute(value) => api.patch_config(json!({ "tun": { "auto-route": value } })).await,
            Command::SetTunDnsHijack(value) => {
                let hijack = if value { json!(["any"]) } else { json!([]) };
                api.patch_config(json!({ "tun": { "dns-hijack": hijack } })).await
            }
            Command::SetDisableKeepAlive(value) => api.patch_config(json!({ "disable-keep-alive": value })).await,
            Command::SaveConfig => api.save_config().await,
            Command::SetTun(value) => api.patch_config(json!({ "tun": { "enable": value } })).await,
            Command::SetLogLevel(level) => api.patch_config(json!({ "log-level": level })).await,
            Command::CloseConnection(id) => api.close_connection(&id).await,
            Command::CloseAllConnections => api.close_all_connections().await,
            Command::FlushDns => api.flush_dns().await,
            Command::TestGroup { group } => {
                let probe = api
                    .group_delay(&group, theme::DEFAULT_TEST_URL, theme::DEFAULT_DELAY_TEST_TIMEOUT_MS)
                    .await;
                match probe {
                    Ok(value) => {
                        if let Some(delays) = value.as_object() {
                            for (name, delay) in delays {
                                if let Some(delay) = delay.as_i64() {
                                    self.snap.delays.insert(name.clone(), delay as i32);
                                }
                            }
                        }
                        self.publish();
                        return;
                    }
                    Err(error) => Err(error),
                }
            }
            Command::RefreshSubscription(name) => {
                self.client
                    .empty(
                        reqwest::Method::POST,
                        &format!("api/subscriptions/{}/refresh", url_encode(&name)),
                    )
                    .await
                    .map(|_| ())
            }
            Command::RefreshAll => {
                self.force = true;
                return;
            }
            Command::AddSubscription { name, url } => api.add_subscription(&name, &url).await,
            Command::RemoveSubscription(name) => api.remove_subscription(&name).await,
            Command::StoreSettings(value) => {
                let stored = api.store("fmeow", value.clone()).await;
                if stored.is_ok() {
                    self.snap.settings = value;
                }
                stored
            }
            Command::SetSystemProxy(value) => {
                super::process::set_system_proxy(value, self.snap.mixed_port);
                Ok(())
            }
            Command::ClearLogs => {
                match self.logs.lock() {
                    Ok(mut buffer) => buffer.clear(),
                    Err(poisoned) => poisoned.into_inner().clear(),
                }
                self.snap.logs.clear();
                Ok(())
            }
            Command::Start => {
                if self.child.is_none() {
                    self.launch();
                }
                self.snap.connected = false;
                self.snap.traffic.clear();
                self.last_totals = None;
                self.force = true;
                return;
            }
            Command::Stop => {
                if let Some(mut child) = self.child.take() {
                    let _ = child.kill();
                    let _ = child.wait();
                }
                self.snap.connected = false;
                self.snap.traffic.clear();
                self.snap.up = 0;
                self.snap.down = 0;
                self.snap.connections.clear();
                self.force = true;
                return;
            }
        };
        self.force = true;
        if let Err(error) = result {
            if !self.client_online().await {
                self.failed(error);
            }
        }
    }

    async fn client_online(&self) -> bool {
        self.get("version").await.is_ok()
    }

    /// `meow -f <config> -d <home>` — where FMeow's `engine.start` spawned
    /// its core. The binary is the one beside the app or on PATH, the config
    /// and data directory default beside the app; a kernel the user runs
    /// elsewhere (env override) is left alone.
    fn launch(&mut self) {
        let binary = std::env::var("MEOW_BIN").ok().or_else(|| {
            super::process::find_binary().map(|path| path.display().to_string())
        }).unwrap_or_else(|| "meow".to_string());
        let home = std::env::var("MEOW_HOME")
            .unwrap_or_else(|_| super::process::default_home().display().to_string());
        let config = std::env::var("MEOW_CONFIG")
            .unwrap_or_else(|_| super::process::default_config().display().to_string());
        if let Err(error) = super::process::ensure_config(std::path::Path::new(&config)) {
            self.snap.error = Some(error.to_string().chars().take(160).collect());
            return;
        }
        let mut command = std::process::Command::new(binary);
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        let launched = command
            .arg("-f")
            .arg(config)
            .arg("-d")
            .arg(home)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
        match launched {
            Ok(child) => self.child = Some(child),
            Err(error) => self.snap.error = Some(error.to_string().chars().take(160).collect()),
        }
    }
}

async fn pump_logs(client: Client, logs: LogBuffer) {
    let api = MeowApi::new(client);
    loop {
        if let Ok(rx) = api.watch_logs("info").await {
            loop {
                match rx.recv_async().await {
                    Ok(StreamItem::Message(value)) => {
                        let line = LogLine {
                            level: text(&value, "type").unwrap_or_else(|| "info".to_string()),
                            payload: text(&value, "payload").unwrap_or_default(),
                            time: text(&value, "time").unwrap_or_default(),
                        };
                        let mut buffer = match logs.lock() {
                            Ok(buffer) => buffer,
                            Err(poisoned) => poisoned.into_inner(),
                        };
                        if buffer.len() >= 512 {
                            buffer.pop_front();
                        }
                        buffer.push_back(line);
                    }
                    Ok(StreamItem::Closed) | Err(_) => break,
                }
            }
        }
        tokio::time::sleep(Duration::from_secs(3)).await;
    }
}

async fn pump_memory(client: Client, memory: Arc<AtomicU64>) {
    let api = MeowApi::new(client);
    loop {
        if let Ok(rx) = api.watch_memory().await {
            loop {
                match rx.recv_async().await {
                    Ok(StreamItem::Message(value)) => {
                        if let Some(rss) = number(&value, &["rss", "RSS", "inuse", "memory", "mem"]) {
                            memory.store(rss, Ordering::Relaxed);
                        }
                    }
                    Ok(StreamItem::Closed) | Err(_) => break,
                }
            }
        }
        tokio::time::sleep(Duration::from_secs(5)).await;
    }
}

// ---- parsing --------------------------------------------------------------

fn text(value: &Value, key: &str) -> Option<String> {
    value.get(key)?.as_str().map(str::to_string)
}

fn number(value: &Value, keys: &[&str]) -> Option<u64> {
    for key in keys {
        if let Some(number) = value.get(*key).and_then(Value::as_u64) {
            return Some(number);
        }
    }
    None
}

fn flag(value: &Value, key: &str) -> Option<bool> {
    value.get(key).and_then(Value::as_bool)
}

fn parse_proxies(value: &Value, groups: &mut Vec<Group>, proxies: &mut HashMap<String, ProxyNode>) {
    let Some(map) = value.get("proxies").and_then(Value::as_object) else {
        return;
    };
    for (name, entry) in map {
        let kind = text(entry, "type").unwrap_or_default();
        let delay = entry
            .get("history")
            .and_then(Value::as_array)
            .and_then(|history| history.last())
            .and_then(|reading| reading.get("delay"))
            .and_then(Value::as_i64)
            .map(|delay| delay as i32);
        let all: Vec<String> = entry
            .get("all")
            .and_then(Value::as_array)
            .map(|members| members.iter().filter_map(Value::as_str).map(str::to_string).collect())
            .unwrap_or_default();
        if !all.is_empty() {
            groups.push(Group {
                name: name.clone(),
                kind: kind.clone(),
                now: text(entry, "now"),
                icon: text(entry, "icon").unwrap_or_default(),
                hidden: flag(entry, "hidden").unwrap_or(false),
                all,
            });
        }
        proxies.insert(
            name.clone(),
            ProxyNode {
                name: name.clone(),
                kind,
                alive: flag(entry, "alive"),
                udp: flag(entry, "udp").unwrap_or(false),
                delay,
            },
        );
    }
}

fn parse_connection(entry: &Value) -> Connection {
    let metadata = entry.get("metadata");
    let field = |key: &str| metadata.and_then(|m| text(m, key)).unwrap_or_default();
    let host = {
        let host = field("host");
        if host.is_empty() { field("destinationIP") } else { host }
    };
    Connection {
        id: text(entry, "id").unwrap_or_default(),
        host,
        network: field("network"),
        rule: text(entry, "rule").unwrap_or_default(),
        rule_payload: text(entry, "rulePayload").unwrap_or_default(),
        chains: entry
            .get("chains")
            .and_then(Value::as_array)
            .map(|chains| chains.iter().filter_map(Value::as_str).map(str::to_string).collect())
            .unwrap_or_default(),
        upload: number(entry, &["upload"]).unwrap_or(0),
        download: number(entry, &["download"]).unwrap_or(0),
        start: text(entry, "start").unwrap_or_default(),
        process: field("processPath"),
    }
}

fn parse_subscription(entry: &Value) -> Subscription {
    Subscription {
        name: text(entry, "name").unwrap_or_default(),
        url: text(entry, "url").unwrap_or_default(),
        proxies: number(entry, &["proxy_count", "proxyCount"]).unwrap_or(0) as usize,
        groups: number(entry, &["group_count", "groupCount"]).unwrap_or(0) as usize,
        rules: number(entry, &["rule_count", "ruleCount"]).unwrap_or(0) as usize,
        updated: text(entry, "last-updated")
            .or_else(|| text(entry, "lastUpdated"))
            .or_else(|| text(entry, "updatedAt"))
            .unwrap_or_default(),
    }
}

fn ledger_rows(value: &Value) -> Vec<&Value> {
    if let Some(rows) = value.as_array() {
        return rows.iter().collect();
    }
    value
        .get("rows")
        .or_else(|| value.get("items"))
        .or_else(|| value.get("ledger"))
        .and_then(Value::as_array)
        .map(|rows| rows.iter().collect())
        .unwrap_or_default()
}

fn parse_ledger(value: &Value) -> Vec<Rank> {
    let mut totals: HashMap<String, (u64, u64)> = HashMap::new();
    for row in ledger_rows(value) {
        let name = ["key", "name", "host", "policy", "interface"]
            .iter()
            .find_map(|key| text(row, key))
            .unwrap_or_default();
        if name.is_empty() {
            continue;
        }
        let entry = totals.entry(name).or_insert((0, 0));
        entry.0 += number(row, &["up", "upload"]).unwrap_or(0);
        entry.1 += number(row, &["down", "download"]).unwrap_or(0);
    }
    let mut rows: Vec<Rank> = totals
        .into_iter()
        .map(|(name, (up, down))| Rank { name, up, down })
        .collect();
    rows.sort_by(|a, b| b.total().cmp(&a.total()));
    rows
}

fn parse_ledger_days(value: &Value) -> Vec<(String, u64, u64)> {
    let mut days: HashMap<String, (u64, u64)> = HashMap::new();
    for row in ledger_rows(value) {
        let Some(day) = ["day", "date"].iter().find_map(|key| text(row, key)) else {
            continue;
        };
        let entry = days.entry(day).or_insert((0, 0));
        entry.0 += number(row, &["up", "upload"]).unwrap_or(0);
        entry.1 += number(row, &["down", "download"]).unwrap_or(0);
    }
    days.into_iter().map(|(day, (up, down))| (day, up, down)).collect()
}

// ---- small helpers --------------------------------------------------------

/// Percent-encode a path segment (group and subscription names are free text).
fn url_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => out.push(byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// The LAN address the machine routes out by; no packet leaves the socket.
fn local_ip() -> Option<String> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    let address = socket.local_addr().ok()?;
    Some(address.ip().to_string())
}

/// `YYYY-MM-DD` for today plus `offset` days, by the UTC calendar.
fn day_string(offset: i64) -> String {
    let days = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs() as i64 / 86_400)
        .unwrap_or(0)
        + offset;
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Days since the Unix epoch to a proleptic Gregorian date (Hinnant).
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let day_of_era = (z - era * 146_097) as u64;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era as i64 + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_pointer = (5 * day_of_year + 2) / 153;
    let day = (day_of_year - (153 * month_pointer + 2) / 5 + 1) as u32;
    let month = if month_pointer < 10 { month_pointer + 3 } else { month_pointer - 9 } as u32;
    (if month <= 2 { year + 1 } else { year }, month, day)
}
