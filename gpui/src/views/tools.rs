//! Tools — `lib/views/tools.dart` and its pages: the hub, then 常规 (the
//! kernel's switches), 主题 (appearance, black, seed) and 关于.

use gpui::prelude::FluentBuilder as _;
use gpui::{
    div, px, AnyElement, Context, Div, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
};

use crate::app::{AppShell, Frame, ToolsPage};
use crate::icons::{self, Glyph};
use crate::meow::snapshot::Command;
use crate::theme::{self, AppTextStyle, SurfaceLevel, Theme};
use crate::ui;


/// The bar's actions: back to the hub, when a page is open.
pub fn actions(shell: &AppShell, _frame: &Frame, cx: &mut Context<AppShell>) -> Vec<AnyElement> {
    if shell.tools_page.is_none() {
        return Vec::new();
    }
    let theme = shell.theme;
    vec![ui::icon_button(
        "tools-back",
        icons::ARROW_BACK,
        theme.text(),
        theme.sidebar_hover(),
        theme::BUTTON_BAR,
        cx,
        |view, cx| {
            view.tools_page = None;
            cx.notify();
        },
    )
    .into_any_element()]
}

pub fn render(shell: &AppShell, frame: &Frame, cx: &mut Context<AppShell>) -> AnyElement {
    match shell.tools_page {
        None => hub(shell, frame, cx),
        Some(ToolsPage::General) => general(shell, frame, cx),
        Some(ToolsPage::Tun) => tun_page(shell, frame, cx),
        Some(ToolsPage::Theme) => theme_page(shell, frame, cx),
        Some(ToolsPage::About) => about(shell, frame),
    }
}

/// A page's body: its sections, in a column inside the page's insets.
fn body(id: &'static str, shell: &AppShell, frame: &Frame, sections: Vec<AnyElement>) -> AnyElement {
    let (margin, _) = theme::list_insets(frame.width);
    ui::scroll(id, &shell.scroll).child(
        div()
            .flex()
            .flex_col()
            .w_full()
            .gap(px(theme::INFO_SECTION_SPACING))
            .pl(px(margin))
            .pr(px(margin))
            .pt(px(12.0))
            .pb(px(24.0))
            .children(sections),
    )
    .into_any_element()
}

/// The hub (`_getSettingList` then `_getOtherList`).
fn hub(shell: &AppShell, frame: &Frame, cx: &mut Context<AppShell>) -> AnyElement {
    let theme = shell.theme;
    let rows: Vec<AnyElement> = ToolsPage::ALL
        .iter()
        .enumerate()
        .map(|(index, page)| {
            let (glyph, title, subtitle) = match page {
                ToolsPage::General => (icons::SLIDERS, "常规", "内核开关、出站模式与日志级别"),
                ToolsPage::Tun => (icons::VPN, "TUN 模式", "接管全系统的流量"),
                ToolsPage::Theme => (icons::PAINTBRUSH, "主题", "外观、纯黑、液态玻璃与主题色"),
                ToolsPage::About => (icons::INFO, "关于", "版本、内核与协议"),
            };
            let target = *page;
            div()
                .id(("tools-hub", index))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(theme::LIST_BADGE_TITLE_GAP))
                .min_h(px(theme::LIST_ROW_MIN_HEIGHT + theme::LIST_ROW_VERTICAL_PADDING * 2.0 - 12.0))
                .px(px(theme::BASE_INFO_EDGE_INSETS))
                .cursor_pointer()
                .hover(move |style| style.bg(theme.sidebar_hover()))
                .on_click(cx.listener(move |view, _event, _window, cx| {
                    view.tools_page = Some(target);
                    cx.notify();
                }))
                .child(ui::glyph_badge(glyph, theme.block(), theme.text()))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(ui::line(title.to_string(), AppTextStyle::Subheadline, true, theme.text()))
                        .child(ui::line(subtitle.to_string(), AppTextStyle::Caption1, false, theme.text_secondary())),
                )
                .child(icons::icon(icons::CHEVRON_FORWARD, 18.0, theme.text_secondary()))
                .into_any_element()
        })
        .collect();
    body("tools-hub-scroll", shell, frame, vec![group(&theme, rows)])
}

/// A list group: a card the rows sit in, hairlines between them.
fn group(theme: &Theme, rows: Vec<AnyElement>) -> AnyElement {
    let mut stack = div().flex().flex_col().w_full().rounded(px(theme::corner::LIST_GROUP)).bg(theme.card()).overflow_hidden();
    for (index, row) in rows.into_iter().enumerate() {
        if index > 0 {
            stack = stack.child(ui::divider(theme));
        }
        stack = stack.child(row);
    }
    stack.into_any_element()
}

/// A section: its footnote name over a group.
fn section(name: &str, theme: &Theme, rows: Vec<AnyElement>) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .w_full()
        .gap(px(theme::LIST_HEADER_GAP))
        .child(div().flex().flex_row().items_center().h(px(24.0)).pl(px(theme::BASE_INFO_EDGE_INSETS)).child(ui::line(name.to_string(), AppTextStyle::Footnote, true, theme.text_secondary())))
        .child(group(theme, rows))
        .into_any_element()
}

/// `DashboardSwitchRow` as a list row: a glyph, a title, a subtitle, a switch.
fn switch_row(
    id: &'static str,
    glyph: Glyph,
    title: &'static str,
    subtitle: String,
    on: bool,
    theme: &Theme,
    cx: &mut Context<AppShell>,
    action: impl Fn(&mut AppShell, &mut Context<AppShell>) + 'static,
) -> AnyElement {
    let secondary = theme.text_secondary();
    let hover = theme.sidebar_hover();
    div()
        .id(id)
        .flex()
        .flex_row()
        .items_center()
        .gap(px(theme::LIST_BADGE_TITLE_GAP))
        .min_h(px(64.0))
        .px(px(theme::BASE_INFO_EDGE_INSETS))
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .on_click(cx.listener(move |view, _event, _window, cx| action(view, cx)))
        .child(ui::glyph_badge(glyph, theme.block(), if on { theme.primary() } else { theme.text() }))
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(ui::line(title.to_string(), AppTextStyle::Subheadline, true, theme.text()))
                .child(ui::line(subtitle, AppTextStyle::Caption1, false, secondary)),
        )
        .child(ui::switch(theme, on))
        .into_any_element()
}

/// A row that holds a segmented control at its end.
fn pick_row(
    id: &'static str,
    title: &'static str,
    control: gpui::Stateful<Div>,
    theme: &Theme,
) -> AnyElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(theme::LIST_BADGE_TITLE_GAP))
        .min_h(px(64.0))
        .px(px(theme::BASE_INFO_EDGE_INSETS))
        .child(div().flex_1().min_w(px(0.0)).child(ui::line(title.to_string(), AppTextStyle::Subheadline, true, theme.text())))
        .child(control)
        .into_any_element()
}

/// A row that holds a button at its end.
fn action_row(id: &'static str, glyph: Glyph, title: &'static str, button: gpui::Stateful<Div>, theme: &Theme) -> AnyElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(theme::LIST_BADGE_TITLE_GAP))
        .min_h(px(64.0))
        .px(px(theme::BASE_INFO_EDGE_INSETS))
        .child(ui::glyph_badge(glyph, theme.block(), theme.text()))
        .child(div().flex_1().min_w(px(0.0)).child(ui::line(title.to_string(), AppTextStyle::Subheadline, true, theme.text())))
        .child(button)
        .into_any_element()
}

fn on_text(on: bool) -> String {
    if on { "已启用".to_string() } else { "已禁用".to_string() }
}

/// 常规 — the kernel's switches, its outbound mode and its log level.
fn general(shell: &AppShell, frame: &Frame, cx: &mut Context<AppShell>) -> AnyElement {
    let theme = shell.theme;
    let snap = &shell.snapshot;
    let mode = match snap.mode.as_str() {
        "global" => 1,
        "direct" => 2,
        _ => 0,
    };
    let level = match snap.log_level.to_lowercase().as_str() {
        "debug" => 0,
        "warning" => 2,
        "error" => 3,
        _ => 1,
    };
    let kernel = vec![
        switch_row("tools-tun", icons::VPN, "TUN 模式", on_text(snap.tun), snap.tun, &theme, cx, |view, cx| {
            view.send(Command::SetTun(!view.snapshot.tun));
            cx.notify();
        }),
        switch_row("tools-tcp-concurrent", icons::BOLT, "并发连接", on_text(snap.tcp_concurrent), snap.tcp_concurrent, &theme, cx, |view, cx| {
            view.send(Command::SetTcpConcurrent(!view.snapshot.tcp_concurrent));
            cx.notify();
        }),
        pick_row(
            "tools-find-process",
            "进程匹配",
            ui::segmented(
                "tools-find-process-control",
                &[ui::Segment::new("常开", None), ui::Segment::new("严格", None), ui::Segment::new("关闭", None)],
                match snap.find_process_mode.as_str() {
                    "off" => 2,
                    "strict" => 1,
                    _ => 0,
                },
                36.0,
                &theme,
                cx,
                |view, index, cx| {
                    view.send(Command::SetFindProcessMode(["always", "strict", "off"][index].to_string()));
                    cx.notify();
                },
            ),
            &theme,
        ),
        pick_row(
            "tools-mode",
            "出站模式",
            ui::segmented(
                "tools-mode-control",
                &[ui::Segment::new("规则", None), ui::Segment::new("全局", None), ui::Segment::new("直连", None)],
                mode,
                36.0,
                &theme,
                cx,
                |view, index, cx| {
                    view.send(Command::SetMode(["rule", "global", "direct"][index].to_string()));
                    cx.notify();
                },
            ),
            &theme,
        ),
        pick_row(
            "tools-level",
            "日志级别",
            ui::segmented(
                "tools-level-control",
                &[ui::Segment::new("调试", None), ui::Segment::new("信息", None), ui::Segment::new("警告", None), ui::Segment::new("错误", None)],
                level,
                36.0,
                &theme,
                cx,
                |view, index, cx| {
                    view.send(Command::SetLogLevel(["debug", "info", "warning", "error"][index].to_string()));
                    cx.notify();
                },
            ),
            &theme,
        ),
        action_row(
            "tools-flush-dns",
            icons::REFRESH,
            "清空 DNS 缓存",
            ui::button("tools-flush-dns-button", "清空".to_string(), None, theme.block(), theme.text(), theme.ink_over(SurfaceLevel::Block.color(&theme.scheme)), theme::BUTTON_SECTION, cx, |view, cx| {
                view.send(Command::FlushDns);
                cx.notify();
            }),
            &theme,
        ),
        action_row(
            "tools-save-config",
            icons::CODE,
            "保存内核配置",
            ui::button("tools-save-config-button", "保存".to_string(), None, theme.block(), theme.text(), theme.ink_over(SurfaceLevel::Block.color(&theme.scheme)), theme::BUTTON_SECTION, cx, |view, cx| {
                view.send(Command::SaveConfig);
                cx.notify();
            }),
            &theme,
        ),
    ];
    let app = vec![
        switch_row("tools-system-proxy", icons::SHUFFLE, "系统代理", on_text(shell.system_proxy), shell.system_proxy, &theme, cx, |view, cx| {
            view.system_proxy = !view.system_proxy;
            view.send(Command::SetSystemProxy(view.system_proxy));
            cx.notify();
        }),
        switch_row("tools-autostart", icons::POWER, "开机自启", on_text(shell.autostart), shell.autostart, &theme, cx, |view, cx| {
            view.autostart = !view.autostart;
            let _ = crate::meow::process::set_autostart(view.autostart);
            cx.notify();
        }),
    ];
    body(
        "tools-general-scroll",
        shell,
        frame,
        vec![section("内核", &theme, kernel), section("应用", &theme, app)],
    )
}

/// TUN 模式 — the live TUN knobs Meow merges over its config.
fn tun_page(shell: &AppShell, frame: &Frame, cx: &mut Context<AppShell>) -> AnyElement {
    let theme = shell.theme;
    let snap = &shell.snapshot;
    let rows = vec![
        switch_row("tun-enable", icons::VPN, "启用 TUN", on_text(snap.tun), snap.tun, &theme, cx, |view, cx| {
            view.send(Command::SetTun(!view.snapshot.tun));
            cx.notify();
        }),
        switch_row(
            "tun-auto-route",
            icons::SPLIT,
            "自动路由",
            "让内核接管默认路由".to_string(),
            snap.tun_auto_route,
            &theme,
            cx,
            |view, cx| {
                view.send(Command::SetTunAutoRoute(!view.snapshot.tun_auto_route));
                cx.notify();
            },
        ),
        switch_row(
            "tun-dns-hijack",
            icons::WIFI,
            "DNS 劫持",
            "把所有 DNS 查询引到内核".to_string(),
            snap.tun_dns_hijack,
            &theme,
            cx,
            |view, cx| {
                view.send(Command::SetTunDnsHijack(!view.snapshot.tun_dns_hijack));
                cx.notify();
            },
        ),
    ];
    body(
        "tools-tun-scroll",
        shell,
        frame,
        vec![section("TUN", &theme, rows)],
    )
}

/// 主题 — appearance, black, and the seed the palette grows from.
fn theme_page(shell: &AppShell, frame: &Frame, cx: &mut Context<AppShell>) -> AnyElement {
    let theme = shell.theme;
    let appearance = match shell.theme_dark {
        Some(false) => 1,
        Some(true) => 2,
        None => 0,
    };
    let seeds: Vec<AnyElement> = theme::SEEDS
        .iter()
        .enumerate()
        .map(|(index, seed)| {
            let seed = *seed;
            let row = if theme.dark() { 8 } else { 0 };
            let ink = theme::c(theme::SCHEMES[row + index][0]);
            let chosen = seed == shell.seed;
            div()
                .id(("theme-seed", index))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(40.0))
                .rounded_full()
                .cursor_pointer()
                .border_2()
                .border_color(if chosen { theme.text() } else { ink })
                .child(
                    div()
                        .flex_none()
                        .size(px(30.0))
                        .rounded_full()
                        .bg(ink)
                        .when(chosen, |this| this.child(icons::icon(icons::CHECK, 16.0, theme.card()))),
                )
                .on_click(cx.listener(move |view, _event, _window, cx| {
                    view.seed = seed;
                    view.save_settings();
                    cx.notify();
                }))
                .into_any_element()
        })
        .collect();
    let swatches = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(12.0))
        .min_h(px(64.0))
        .px(px(theme::BASE_INFO_EDGE_INSETS))
        .children(seeds);
    let appearance = pick_row(
        "theme-appearance",
        "外观",
        ui::segmented(
            "theme-appearance-control",
            &[ui::Segment::new("跟随系统", None), ui::Segment::new("浅色", None), ui::Segment::new("深色", None)],
            appearance,
            36.0,
            &theme,
            cx,
            |view, index, cx| {
                view.theme_dark = match index {
                    1 => Some(false),
                    2 => Some(true),
                    _ => None,
                };
                view.save_settings();
                cx.notify();
            },
        ),
        &theme,
    );
    let black = switch_row("theme-black", icons::SUN, "纯黑", "深色下使用纯黑背景".to_string(), shell.pure_black, &theme, cx, |view, cx| {
        view.pure_black = !view.pure_black;
        view.save_settings();
        cx.notify();
    });
    let glass = switch_row("theme-glass", icons::LAYERS, "液态玻璃", "窗口背景模糊与半透明表面".to_string(), shell.glass, &theme, cx, |view, cx| {
        view.glass = !view.glass;
        view.save_settings();
        cx.notify();
    });
    body(
        "tools-theme-scroll",
        shell,
        frame,
        vec![
            section("外观", &theme, vec![appearance, black, glass]),
            section("主题色", &theme, vec![swatches.into_any_element()]),
        ],
    )
}

/// 关于 — the app, the kernel, the licence.
fn about(shell: &AppShell, frame: &Frame) -> AnyElement {
    let theme = shell.theme;
    let snap = &shell.snapshot;
    let rows: Vec<(&str, String)> = vec![
        ("应用", "FMeow GPUI".to_string()),
        ("内核", if snap.version.is_empty() { "Meow".to_string() } else { format!("Meow {}", snap.version) }),
        ("内核地址", shell.handle.endpoint.clone()),
        ("协议", "GPL-3.0".to_string()),
        ("项目", "Lanliy-Sama/FMeow".to_string()),
    ];
    let list: Vec<AnyElement> = rows
        .into_iter()
        .map(|(name, value)| {
            div()
                .flex()
                .flex_row()
                .items_center()
                .min_h(px(theme::LIST_ROW_MIN_HEIGHT))
                .px(px(theme::BASE_INFO_EDGE_INSETS))
                .child(ui::line(name.to_string(), AppTextStyle::Subheadline, false, theme.text_secondary()))
                .child(ui::spacer())
                .child(ui::line(value, AppTextStyle::Subheadline, true, theme.text()))
                .into_any_element()
        })
        .collect();
    body("tools-about-scroll", shell, frame, vec![group(&theme, list)])
}
