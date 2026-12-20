//! Async client for the Meow kernel's Clash-compatible REST/WS external
//! controller (`127.0.0.1:9090`).

use std::time::Duration;

use anyhow::{anyhow, Result};
use serde::de::DeserializeOwned;
use serde_json::Value;

const HTTP_TIMEOUT: Duration = Duration::from_secs(10);

/// REST client shared by every `MeowApi` call. Reads of structs go through
/// [`Client::get`]; everything else is [`Client::send`].
#[derive(Clone)]
pub struct Client {
    endpoint: String,
    secret: Option<String>,
    http: reqwest::Client,
}

impl Client {
    pub fn new(endpoint: String, secret: Option<String>) -> Result<Self> {
        let mut builder = reqwest::Client::builder().timeout(HTTP_TIMEOUT);
        if let Some(secret) = secret.as_deref() {
            builder = builder.default_headers({
                let mut headers = reqwest::header::HeaderMap::new();
                let value = format!("Bearer {secret}")
                    .parse()
                    .map_err(|e| anyhow!("invalid secret header: {e}"))?;
                headers.insert(reqwest::header::AUTHORIZATION, value);
                headers
            });
        }
        Ok(Self {
            endpoint,
            secret,
            http: builder.build()?,
        })
    }

    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }

    pub fn secret(&self) -> Option<&str> {
        self.secret.as_deref()
    }

    /// GET and decode a JSON body. An `Unauthorized` body decodes as an
    /// error — the controller returns `{"message":"Unauthorized"}` with a
    /// 401, which `error_for_status` alone would show bare.
    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let response = self.http.get(self.url(path)?).send().await?;
        let response = self.check(response).await?;
        Ok(response.json().await?)
    }

    async fn check(
        &self,
        response: reqwest::Response,
    ) -> Result<reqwest::Response> {
        if !response.status().is_success() {
            let status = response.status();
            let message = response.text().await.unwrap_or_default();
            if message.contains("Unauthorized") {
                anyhow::bail!("controller rejected the secret (401): check `secret` in the config");
            }
            anyhow::bail!("controller returned {status}: {message}");
        }
        Ok(response)
    }

    /// Send a method with a JSON body, returning any response body as `Value`.
    pub async fn send(&self, method: reqwest::Method, path: &str, body: Value) -> Result<Value> {
        let mut request = self.http.request(method, self.url(path)?);
        if !body.is_null() {
            request = request.json(&body);
        }
        let response = self.check(request.send().await?).await?;
        let bytes = response.bytes().await?;
        if bytes.is_empty() {
            Ok(Value::Null)
        } else {
            Ok(serde_json::from_slice(&bytes)?)
        }
    }

    /// Send a method with an empty body.
    pub async fn empty(&self, method: reqwest::Method, path: &str) -> Result<Value> {
        let response = self
            .check(self.http.request(method, self.url(path)?).send().await?)
            .await?;
        let bytes = response.bytes().await?;
        if bytes.is_empty() {
            Ok(Value::Null)
        } else {
            Ok(serde_json::from_slice(&bytes)?)
        }
    }

    fn url(&self, path: &str) -> Result<reqwest::Url> {
        Ok(reqwest::Url::parse(&format!("{}/{}", self.endpoint, path.trim_start_matches('/')))?)
    }
}
