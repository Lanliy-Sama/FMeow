//! `MeowApi` — the FMeow `CoreApi` surface re-expressed over the Meow
//! kernel's REST external controller. Grouped to mirror the JSON-RPC method
//! families it replaces (`proxy.*`, `traffic.*`, `connection.*`, `log.*`).

use anyhow::Result;
use serde_json::{json, Value};

use super::client::Client;
use super::ws::{StreamItem, WsStream};

pub struct MeowApi {
    client: Client,
}

impl MeowApi {
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    // -- config.* -----------------------------------------------------------

    /// `GET /configs` — running configuration the dashboard renders.
    pub async fn general(&self) -> Result<Value> {
        self.client.get("configs").await
    }

    /// `PATCH /configs` — replaces `config.patch`; one call per settings page.
    pub async fn patch_config(&self, patch: Value) -> Result<()> {
        self.client
            .send(reqwest::Method::PATCH, "configs", patch)
            .await?;
        Ok(())
    }

    /// `PUT /configs?force=true` with a path — replaces `config.apply`.
    pub async fn apply_config(&self, path: &str) -> Result<()> {
        self.client
            .send(
                reqwest::Method::PUT,
                "configs?force=true",
                json!({ "path": path }),
            )
            .await?;
        Ok(())
    }

    // -- proxy.* ------------------------------------------------------------

    /// `GET /proxies` — replaces `proxy.watch`'s snapshot.
    pub async fn proxies(&self) -> Result<Value> {
        self.client.get("proxies").await
    }

    /// `GET /proxies/{name}` — replaces `proxy.definition`.
    pub async fn proxy(&self, name: &str) -> Result<Value> {
        self.client.get(format!("proxies/{}", urlenc(name)).as_str()).await
    }

    /// `PUT /proxies/{group}` — replaces `proxy.select`.
    pub async fn select_proxy(&self, group: &str, name: &str) -> Result<()> {
        self.client
            .send(
                reqwest::Method::PUT,
                &format!("proxies/{}", urlenc(group)),
                json!({ "name": name }),
            )
            .await?;
        Ok(())
    }

    /// `GET /proxies/{name}/delay?timeout=&url=` — replaces `delay.test`.
    pub async fn test_delay(&self, name: &str, url: &str, timeout_ms: u32) -> Result<Value> {
        self.client
            .get(&format!(
                "proxies/{}/delay?timeout={timeout_ms}&url={}",
                urlenc(name),
                urlenc(url)
            ))
            .await
    }

    // -- providers ----------------------------------------------------------

    /// `GET /providers/proxies` — proxy providers, with `subscriptionInfo`.
    pub async fn proxy_providers(&self) -> Result<Value> {
        self.client.get("providers/proxies").await
    }

    /// `GET /providers/rules` — rule providers, with parsed `format`.
    pub async fn rule_providers(&self) -> Result<Value> {
        self.client.get("providers/rules").await
    }

    /// `PUT /providers/proxies/{name}` — refresh a proxy provider (503 on
    /// fetch failure), replacing `provider.update`.
    pub async fn update_proxy_provider(&self, name: &str) -> Result<()> {
        self.client
            .empty(
                reqwest::Method::PUT,
                &format!("providers/proxies/{}", urlenc(name)),
            )
            .await?;
        Ok(())
    }

    /// `PUT /providers/rules/{name}` — refresh a rule provider.
    pub async fn update_rule_provider(&self, name: &str) -> Result<()> {
        self.client
            .empty(
                reqwest::Method::PUT,
                &format!("providers/rules/{}", urlenc(name)),
            )
            .await?;
        Ok(())
    }

    /// `GET /providers/proxies/{name}/healthcheck` — provider-wide health
    /// check (204).
    pub async fn provider_healthcheck(&self, name: &str) -> Result<()> {
        self.client
            .empty(
                reqwest::Method::GET,
                &format!("providers/proxies/{}/healthcheck", urlenc(name)),
            )
            .await?;
        Ok(())
    }

    // -- rule.* -------------------------------------------------------------

    pub async fn rules(&self) -> Result<Value> {
        self.client.get("rules").await
    }

    // -- connection.* -------------------------------------------------------

    /// `GET /connections` — replaces `connection.watch`'s snapshot.
    pub async fn connections(&self) -> Result<Value> {
        self.client.get("connections").await
    }

    /// `DELETE /connections/{id}` — replaces `connection.close`.
    pub async fn close_connection(&self, id: &str) -> Result<()> {
        self.client
            .empty(
                reqwest::Method::DELETE,
                &format!("connections/{}", urlenc(id)),
            )
            .await?;
        Ok(())
    }

    /// `DELETE /connections` — closes every live connection.
    pub async fn close_all_connections(&self) -> Result<()> {
        self.client
            .empty(reqwest::Method::DELETE, "connections")
            .await?;
        Ok(())
    }

    // -- engine lifecycle ---------------------------------------------------

    /// `PUT /configs` with the committed path — the reload an engine restart
    /// mapped to. Providers and selector persistence survive a reload.
    pub async fn restart_engine(&self, config_path: &str) -> Result<()> {
        self.client
            .send(
                reqwest::Method::PUT,
                "configs?force=true",
                json!({ "path": config_path }),
            )
            .await?;
        Ok(())
    }

    // -- meow extensions ----------------------------------------------------

    /// `GET /statistics` — cumulative totals since start plus per-proxy
    /// bytes (`proxies`), where the usage page reads its session totals.
    pub async fn statistics(&self) -> Result<Value> {
        self.client.get("statistics").await
    }

    /// `GET /traffic/ledger?by=host|app|policy|interface` — the persistent
    /// per-day traffic table (62-day retention), replacing FMeow's drift
    /// `usage` DB. `from`/`to` are `YYYY-MM-DD` day bounds.
    pub async fn traffic_ledger(&self, by: &str, from: &str, to: &str) -> Result<Value> {
        self.client
            .get(&format!(
                "traffic/ledger?by={}&from={}&to={}"
                , urlenc(by), urlenc(from), urlenc(to))
            )
            .await
    }

    /// `GET /logbook?level=&kind=&subject=` — persistent engine events
    /// (7 days), replacing `events.watch` for the settings page's history
    /// view. Filters left empty are dropped from the query.
    pub async fn logbook(
        &self,
        level: Option<&str>,
        kind: Option<&str>,
        subject: Option<&str>,
    ) -> Result<Value> {
        let mut query = String::new();
        for (key, value) in [("level", level), ("kind", kind), ("subject", subject)] {
            if let Some(value) = value {
                let sep = if query.is_empty() { '?' } else { '&' };
                query.push_str(&format!("{sep}{key}={}", urlenc(value)));
            }
        }
        self.client.get(&format!("logbook{query}")).await
    }

    /// `POST /cache/dns/flush` — replaces `dns.clearCache`.
    pub async fn flush_dns(&self) -> Result<()> {
        self.client
            .empty(reqwest::Method::POST, "cache/dns/flush")
            .await?;
        Ok(())
    }

    /// `POST /api/config/save` — persist the kernel's live config to disk.
    pub async fn save_config(&self) -> Result<()> {
        self.client
            .empty(reqwest::Method::POST, "api/config/save")
            .await?;
        Ok(())
    }

    /// `POST /api/subscriptions` — add a subscription and apply it.
    pub async fn add_subscription(&self, name: &str, url: &str) -> Result<()> {
        self.client
            .send(
                reqwest::Method::POST,
                "api/subscriptions",
                json!({ "name": name, "url": url }),
            )
            .await?;
        Ok(())
    }

    /// `DELETE /api/subscriptions/{name}` — remove a subscription and what it
    /// contributed.
    pub async fn remove_subscription(&self, name: &str) -> Result<()> {
        self.client
            .empty(
                reqwest::Method::DELETE,
                &format!("api/subscriptions/{}", urlenc(name)),
            )
            .await?;
        Ok(())
    }

    // -- storage.* ----------------------------------------------------------

    /// `GET /storage/{key}` — a stored JSON value, `Value::Null` when unset.
    pub async fn stored(&self, key: &str) -> Result<Value> {
        self.client.get(&format!("storage/{}", urlenc(key))).await
    }

    /// `PUT /storage/{key}` — persist a JSON value (at most 1 MB).
    pub async fn store(&self, key: &str, value: Value) -> Result<()> {
        self.client
            .send(reqwest::Method::PUT, &format!("storage/{}", urlenc(key)), value)
            .await?;
        Ok(())
    }

    /// `GET /group/{name}/delay` — batch probe of a group's members;
    /// `{ "member": delay }` for those that passed.
    pub async fn group_delay(&self, name: &str, url: &str, timeout_ms: u32) -> Result<Value> {
        self.client
            .get(&format!(
                "group/{}/delay?timeout={timeout_ms}&url={}"
                , urlenc(name), urlenc(url))
            )
            .await
    }

    /// `DELETE /proxies/{name}` — unfix a pinned member of URLTest/Fallback.
    pub async fn unfix_proxy(&self, name: &str) -> Result<()> {
        self.client
            .empty(
                reqwest::Method::DELETE,
                &format!("proxies/{}", urlenc(name)),
            )
            .await?;
        Ok(())
    }

    // -- streams ------------------------------------------------------------

    fn ws_url(&self, path: &str) -> String {
        let base = self.client.endpoint().replacen("http", "ws", 1);
        let mut url = format!("{}/{}", base, path.trim_start_matches('/'));
        if let Some(secret) = self.client.secret() {
            // WebSocket upgrades take the bearer header or `?token=`; the
            // query form survives redirectors better than a stripped header.
            let sep = if url.contains('?') { '&' } else { '?' };
            url.push_str(&format!("{sep}token={secret}"));
        }
        url
    }

    /// `WS /traffic` — periodic `{ up, down }` deltas, replacing
    /// `traffic.watch`; session totals come from `GET /statistics`.
    pub async fn watch_traffic(&self) -> Result<flume::Receiver<StreamItem>> {
        WsStream {
            url: self.ws_url("traffic"),
            secret: self.client.secret().map(str::to_string),
        }
        .connect()
        .await
    }

    /// `WS /connections` — streamed connection table.
    pub async fn watch_connections(&self) -> Result<flume::Receiver<StreamItem>> {
        WsStream {
            url: self.ws_url("connections"),
            secret: self.client.secret().map(str::to_string),
        }
        .connect()
        .await
    }

    /// `WS /logs?level=` — replaces `log.watch`.
    pub async fn watch_logs(&self, level: &str) -> Result<flume::Receiver<StreamItem>> {
        WsStream {
            url: self.ws_url(&format!("logs?level={level}")),
            secret: self.client.secret().map(str::to_string),
        }
        .connect()
        .await
    }

    /// `WS /memory` — memory/RSS telemetry stream.
    pub async fn watch_memory(&self) -> Result<flume::Receiver<StreamItem>> {
        WsStream {
            url: self.ws_url("memory"),
            secret: self.client.secret().map(str::to_string),
        }
        .connect()
        .await
    }
}

fn urlenc(s: &str) -> String {
    // Group and proxy names are arbitrary profile strings; percent-encode
    // everything outside the unreserved set to keep the path form intact.
    let mut out = String::with_capacity(s.len());
    for byte in s.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}
