//! Engine lifecycle over the Meow kernel — replaces FMeow's
//! `engine.start/stop/state` JSON-RPC family. Meow is launched as a child
//! process (`meow -f config.yaml -d home`); its external controller is the
//! state channel. The kernel's exit becomes the crash signal.

use std::process::Child;

use anyhow::Result;
use serde_json::Value;

use super::client::Client;

/// One running Meow kernel. `kill` on drop, so a GPUI crash takes the kernel
/// with it instead of leaving a system proxy pointing nowhere.
pub struct Engine {
    process: Child,
    client: Client,
}

impl Engine {
    /// Spawn `meow -f config -d home` and wait for its external controller.
    /// `wait_ready` polls `GET /version` until the kernel answers.
    pub fn spawn(process: Child, client: Client) -> Self {
        Self { process, client }
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// `GET /version` — the readiness probe and the version the dashboard
    /// shows in its settings page.
    pub async fn version(&self) -> Result<Value> {
        self.client.get("version").await
    }

    /// `GET /configs` — the engine state snapshot (mode, log level,
    /// tun, ports) that `engine.state` used to carry.
    pub async fn state(&self) -> Result<Value> {
        self.client.get("configs").await
    }

    /// Stop: the kernel removes its system proxy on a clean stop. A hard kill
    /// is accepted on every platform: Meow restores the system proxy on its
    /// next launch when the controller socket it owned has gone away.
    pub fn shutdown(&mut self) -> Result<()> {
        self.process.kill()?;
        self.process.wait()?;
        Ok(())
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}
