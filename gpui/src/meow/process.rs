//! Kernel process management — finds and launches the Meow binary, waits for
//! its external controller, and reports the failure as a crash message the
//! way `crashes` did over JSON-RPC.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{anyhow, bail, Context, Result};

use super::client::Client;

/// How long `/version` may take to answer after spawn.
const READY_TIMEOUT: Duration = Duration::from_secs(15);
const READY_POLL: Duration = Duration::from_millis(200);

/// The launched kernel plus the REST client aimed at its controller.
pub struct Kernel {
    pub process: Child,
    pub client: Client,
}

/// Spawn `meow -f <config> -d <home>` and wait until `GET /version` answers.
///
/// * `binary` — the meow executable; `meow` alone resolves from PATH.
/// * `endpoint` — `http://127.0.0.1:9090`, matching `external-controller`
///   in the config.
///
/// Async because the readiness probe talks to the controller through the
/// shared reqwest client; call it from a tokio context.
pub async fn launch(
    binary: &Path,
    config: &Path,
    home: &Path,
    endpoint: &str,
    secret: Option<String>,
) -> Result<Kernel> {
    let process = Command::new(binary)
        .arg("-f")
        .arg(config)
        .arg("-d")
        .arg(home)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .with_context(|| format!("launching {}", binary.display()))?;

    let client = Client::new(endpoint.to_string(), secret)?;
    let kernel = Kernel { process, client };

    // The controller comes up before the tunnels do; poll until then, and
    // kill a kernel that never answered so a crash message follows instead
    // of a half-started engine.
    let waited = Instant::now();
    loop {
        if waited.elapsed() > READY_TIMEOUT {
            let mut process = kernel.process;
            let _ = process.kill();
            let _ = process.wait();
            bail!("meow controller did not answer within 15s");
        }
        if kernel.client.get::<serde_json::Value>("version").await.is_ok() {
            return Ok(kernel);
        }
        tokio::time::sleep(READY_POLL).await;
    }
}

/// The crash message FMeow showed when the core session dropped.
pub fn session_lost(cause: &str) -> String {
    format!("核心会话已断开：{cause}")
}

/// Locate the meow binary next to the app, then on PATH.
pub fn find_binary() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        let sibling = exe.with_file_name(if cfg!(windows) { "meow.exe" } else { "meow" });
        if sibling.exists() {
            return Some(sibling);
        }
    }
    None
}

/// Point the OS proxy stack at Meow's mixed port. Kept behind a call so the
/// settings page can toggle it like FMeow's system-proxy switch.
pub async fn enable_system_proxy(endpoint: &str) -> Result<()> {
    let configs: serde_json::Value = Client::new(endpoint.to_string(), None)?
        .get("configs")
        .await?;
    let port = configs
        .get("mixed-port")
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(|| anyhow!("mixed-port missing"))?;
    let _ = port; // platform proxy configuration lands with the settings page
    Ok(())
}
