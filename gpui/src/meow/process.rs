//! Kernel process management — finds and launches the Meow binary, waits for
//! its external controller, and reports the failure as a crash message the
//! way `crashes` did over JSON-RPC.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};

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

/// Point the OS proxy stack at Meow's mixed port — `networkSettingProvider`
/// systemProxy, applied per platform, best effort and silent.
pub fn set_system_proxy(on: bool, port: u16) {
    let server = format!("127.0.0.1:{port}");
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const NO_WINDOW: u32 = 0x0800_0000;
        let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings";
        let enable = if on { "1" } else { "0" };
        let _ = std::process::Command::new("reg")
            .args(["add", key, "/v", "ProxyEnable", "/t", "REG_DWORD", "/d", enable, "/f"])
            .creation_flags(NO_WINDOW)
            .status();
        if on {
            let _ = std::process::Command::new("reg")
                .args(["add", key, "/v", "ProxyServer", "/t", "REG_SZ", "/d", &server, "/f"])
                .creation_flags(NO_WINDOW)
                .status();
        }
    }
    #[cfg(target_os = "macos")]
    {
        let service = "Wi-Fi";
        let _ = std::process::Command::new("networksetup")
            .args(["-setwebproxy", service, "127.0.0.1", &port.to_string()])
            .status();
        let _ = std::process::Command::new("networksetup")
            .args(["-setsecurewebproxy", service, "127.0.0.1", &port.to_string()])
            .status();
        let _ = std::process::Command::new("networksetup")
            .args(["-setsocksfirewallproxy", service, "127.0.0.1", &port.to_string()])
            .status();
        if !on {
            let _ = std::process::Command::new("networksetup")
                .args(["-setwebproxystate", service, "off"])
                .status();
            let _ = std::process::Command::new("networksetup")
                .args(["-setsecurewebproxystate", service, "off"])
                .status();
            let _ = std::process::Command::new("networksetup")
                .args(["-setsocksfirewallproxystate", service, "off"])
                .status();
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let mode = if on { "manual" } else { "none" };
        let _ = std::process::Command::new("gsettings")
            .args(["set", "org.gnome.system.proxy", "mode", mode])
            .status();
        if on {
            for scheme in ["http", "https", "socks"] {
                let _ = std::process::Command::new("gsettings")
                    .args(["set", &format!("org.gnome.system.proxy.{scheme}"), "host", "127.0.0.1"])
                    .status();
                let _ = std::process::Command::new("gsettings")
                    .args(["set", &format!("org.gnome.system.proxy.{scheme}"), "port", &port.to_string()])
                    .status();
            }
        }
    }
    let _ = server;
}
