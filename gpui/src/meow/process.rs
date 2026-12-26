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

/// The kernel's data directory: beside the app when writable (portable
/// installs), else the OS per-user data directory, or `MEOW_HOME`.
pub fn default_home() -> PathBuf {
    if let Some(home) = std::env::var_os("MEOW_HOME") {
        return PathBuf::from(home);
    }
    if let Some(exe_dir) = std::env::current_exe().ok().and_then(|exe| exe.parent().map(|dir| dir.to_path_buf())) {
        if writable(&exe_dir) {
            return exe_dir;
        }
    }
    data_dir()
}

fn writable(dir: &Path) -> bool {
    let probe = dir.join(".fmeow-write-probe");
    match std::fs::write(&probe, b"") {
        Ok(()) => {
            let _ = std::fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

/// The per-user data directory the installer installs fall back to.
fn data_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA")
            .map(|base| PathBuf::from(base).join("fmeow"))
            .unwrap_or_else(std::env::temp_dir)
    }
    #[cfg(target_os = "macos")]
    {
        dirs_home().join("Library/Application Support/fmeow")
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| dirs_home().join(".local/share"))
            .join("fmeow")
    }
}

/// The kernel's config file: `MEOW_CONFIG`, else `<home>/config.yaml`.
pub fn default_config() -> PathBuf {
    std::env::var_os("MEOW_CONFIG")
        .map(PathBuf::from)
        .unwrap_or_else(|| default_home().join("config.yaml"))
}

/// The starter config a plain install runs with: a mixed port and the
/// controller this app talks to, written once when the file is missing.
pub fn ensure_config(path: &Path) -> std::io::Result<()> {
    if path.exists() {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::write(path, DEFAULT_CONFIG)
}

const DEFAULT_CONFIG: &str = "\
mixed-port: 7890
external-controller: 127.0.0.1:9090
mode: rule
log-level: info
unified-delay: true
tcp-concurrent: true
";

/// Whether the app is registered to start with the OS.
pub fn autostart_enabled() -> bool {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
        std::process::Command::new("reg")
            .args(["query", key, "/v", "FMeow"])
            .creation_flags(0x0800_0000)
            .output()
            .map(|output| output.status.success())
            .unwrap_or(false)
    }
    #[cfg(target_os = "macos")]
    {
        launch_agent_path().exists()
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        autostart_path().exists()
    }
}

/// Register or unregister the app as an OS startup entry, best effort.
pub fn set_autostart(on: bool) -> std::io::Result<()> {
    let exe = std::env::current_exe()?;
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const NO_WINDOW: u32 = 0x0800_0000;
        let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
        if on {
            let quoted = format!("\"{}\"", exe.display());
            Command::new("reg")
                .args(["add", key, "/v", "FMeow", "/t", "REG_SZ", "/d", &quoted, "/f"])
                .creation_flags(NO_WINDOW)
                .status()
                .map(|_| ())
        } else {
            Command::new("reg")
                .args(["delete", key, "/v", "FMeow", "/f"])
                .creation_flags(NO_WINDOW)
                .status()
                .map(|_| ())
        }
    }
    #[cfg(target_os = "macos")]
    {
        let plist = launch_agent_path();
        if on {
            if let Some(parent) = plist.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let body = format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
                 <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \
                 \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
                 <plist version=\"1.0\"><dict>\n\
                 \x20 <key>Label</key><string>app.fmeow</string>\n\
                 \x20 <key>ProgramArguments</key><array><string>{}</string></array>\n\
                 \x20 <key>RunAtLoad</key><true/>\n\
                 </dict></plist>\n",
                exe.display()
            );
            std::fs::write(plist, body)
        } else if plist.exists() {
            std::fs::remove_file(plist)
        } else {
            Ok(())
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let desktop = autostart_path();
        if on {
            if let Some(parent) = desktop.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let body = format!(
                "[Desktop Entry]\nType=Application\nName=FMeow\nExec=\"{}\"\nX-GNOME-Autostart-enabled=true\n",
                exe.display()
            );
            std::fs::write(desktop, body)
        } else if desktop.exists() {
            std::fs::remove_file(desktop)
        } else {
            Ok(())
        }
    }
}

#[cfg(target_os = "macos")]
fn launch_agent_path() -> PathBuf {
    dirs_home().join("Library/LaunchAgents/app.fmeow.plist")
}

#[cfg(all(unix, not(target_os = "macos")))]
fn autostart_path() -> PathBuf {
    dirs_home().join(".config/autostart/fmeow-gpui.desktop")
}

#[cfg(unix)]
fn dirs_home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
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
