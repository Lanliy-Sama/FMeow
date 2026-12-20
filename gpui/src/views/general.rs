//! General settings — port of `lib/views/config/general.dart` restricted to
//! what the Meow kernel's `PATCH /configs` accepts. FMeow's app-side toggles
//! (startup, notifications, hotkeys) belong to the app settings store and
//! land with it; the inbound/connection sections here write through
//! `MeowApi::patch_config`.

use gpui::{div, px, App, AppContext, Entity, IntoElement, ParentElement, Render, Styled};

/// The kernel config values the page reads and patches. Mirrors the fields
/// of `PATCH /configs` documented in meow-rs: mode, log level, ports,
/// allow-lan, and the external controller.
#[derive(Clone, Default)]
pub struct GeneralConfig {
    pub allow_lan: bool,
    pub external_controller_open: bool,
    pub external_controller_secret: String,
    /// `mixed-port`; 0 means the port form shows unset.
    pub mixed_port: u16,
    pub socks_port: u16,
    pub port: u16,
    /// `log-level` one of silent/error/warning/info/debug.
    pub log_level: &'static str,
    /// `mode` one of rule/global/direct.
    pub mode: &'static str,
    /// `find-process-mode` strict/always/off (`findProcessMode`).
    pub find_process_mode: &'static str,
    /// `unified-delay` — the delay display toggle on the connection section.
    pub unified_delay: bool,
    /// `tcp-concurrent` — connection section.
    pub tcp_concurrent: bool,
}

pub struct GeneralView {
    pub config: GeneralConfig,
    /// Which row the user last touched, for the pressed highlight.
    pub last_patched: Option<&'static str>,
}

pub fn general_view(cx: &mut App) -> Entity<GeneralView> {
    cx.new(|_| GeneralView {
        config: GeneralConfig::default(),
        last_patched: None,
    })
}

/// `_clashToggle` row: a label with a switch; toggles produce a
/// `patch_config` call whose body only carries the touched key.
pub fn patch_of(field: &'static str, config: &GeneralConfig) -> serde_json::Value {
    match field {
        "allow-lan" => serde_json::json!({ "allow-lan": config.allow_lan }),
        "mixed-port" => serde_json::json!({ "mixed-port": config.mixed_port }),
        "port" => serde_json::json!({ "port": config.port }),
        "socks-port" => serde_json::json!({ "socks-port": config.socks_port }),
        "log-level" => serde_json::json!({ "log-level": config.log_level }),
        "mode" => serde_json::json!({ "mode": config.mode }),
        "find-process-mode" => {
            serde_json::json!({ "find-process-mode": config.find_process_mode })
        }
        "unified-delay" => serde_json::json!({ "unified-delay": config.unified_delay }),
        "tcp-concurrent" => serde_json::json!({ "tcp-concurrent": config.tcp_concurrent }),
        _ => serde_json::json!({}),
    }
}

impl Render for GeneralView {
    fn render(&mut self, _window: &mut gpui::Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .p(px(16.0))
            // Inbound section: PortItem + allow-lan + external controller.
            .child(toggle_section("入站", &[
                ("混合端口", self.config.mixed_port != 0, "mixed-port"),
                ("允许局域网", self.config.allow_lan, "allow-lan"),
                (
                    "外部控制器",
                    self.config.external_controller_open,
                    "external-controller",
                ),
            ], self.last_patched))
            // Connection section: delay timeout, unified delay, concurrency.
            .child(toggle_section("连接", &[
                ("统一延迟", self.config.unified_delay, "unified-delay"),
                ("TCP 并发", self.config.tcp_concurrent, "tcp-concurrent"),
            ], self.last_patched))
            // Core section: mode + find process (the fields Meow patches).
            .child(value_section("内核", &[
                ("模式", self.config.mode),
                ("查找进程", self.config.find_process_mode),
                ("日志级别", self.config.log_level),
            ]))
    }
}

/// `generateSection` with switch rows — label left, state right.
fn toggle_section(
    title: &str,
    rows: &[(&'static str, bool, &'static str)],
    last_patched: Option<&'static str>,
) -> gpui::Div {
    let rows: Vec<gpui::Div> = rows
        .iter()
        .map(|(label, on, field)| {
            let active = last_patched == Some(*field);
            div()
                .flex()
                .flex_row()
                .justify_between()
                .px(px(12.0))
                .py(px(10.0))
                .when(active, |row| row.bg(gpui::black().opacity(0.05)))
                .child(div().child((*label).to_string()))
                .child(
                    div()
                        .text_color(if *on {
                            crate::theme::primary_color()
                        } else {
                            gpui::black().opacity(0.4)
                        })
                        .child(if *on { "开" } else { "关" }.to_string()),
                )
        })
        .collect();
    section_shell(title, rows)
}

/// `generateSection` with read-only value rows (内核 section).
fn value_section(title: &str, rows: &[(&str, &str)]) -> gpui::Div {
    let rows: Vec<gpui::Div> = rows
        .iter()
        .map(|(label, value)| {
            div()
                .flex()
                .flex_row()
                .justify_between()
                .px(px(12.0))
                .py(px(10.0))
                .child(div().child((*label).to_string()))
                .child(
                    div()
                        .text_color(gpui::black().opacity(0.5))
                        .child((*value).to_string()),
                )
        })
        .collect();
    section_shell(title, rows)
}

fn section_shell(title: &str, rows: Vec<gpui::Div>) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .text_color(gpui::black().opacity(0.5))
                .child(title.to_string()),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .rounded(px(12.0))
                .bg(gpui::black().opacity(0.04))
                .children(rows),
        )
}

trait WhenExt {
    fn when(self, condition: bool, then: impl FnOnce(Self) -> Self) -> Self
    where
        Self: Sized,
    {
        if condition {
            then(self)
        } else {
            self
        }
    }
}

impl<E> WhenExt for E {}
