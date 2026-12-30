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
        Some(ToolsPage::Disclaimer) => disclaimer(shell, frame),
        Some(ToolsPage::Developer) => developer(shell, frame, cx),
        Some(ToolsPage::Advanced) => advanced(shell, frame, cx),
        Some(ToolsPage::Language) => language(shell, frame, cx),
        Some(ToolsPage::Backup) => backup(shell, frame, cx),
        Some(ToolsPage::Hotkey) => hotkey(shell, frame),
    }
}

/// 免责声明 — `views/disclaimer.dart`: the ten terms, then consent.
fn disclaimer(shell: &AppShell, frame: &Frame) -> AnyElement {
    let theme = shell.theme;
    let terms: [(&str, &str); 10] = [
        ("软件性质", "本软件是基于 Meow 内核的开源网络代理客户端，仅提供配置管理、规则分流与流量转发等本地工具功能。\n\n本软件自身不提供任何代理服务器、节点、订阅、机场或网络接入服务，也不与任何此类服务的提供者存在合作、代理或担保关系。"),
        ("使用说明", "任何人基于本软件开展的商业活动，包括付费分发、捆绑销售或作为商业服务的组成部分，均与本软件的开发者无关，开发者不为其提供背书、支持或担保。\n\n你须自行遵守所在国家或地区的法律法规，因违法使用本软件产生的后果由你自行承担。"),
        ("用户责任", "你应自行确认使用本软件在你所在国家或地区是合法的，并对使用本软件的全部行为及其后果独立承担法律责任。\n\n你导入的订阅、节点与配置由你自行选择和判断，其来源是否合法、内容是否安全、服务是否稳定，均由你与相关提供者自行负责。"),
        ("第三方内容", "订阅链接、配置文件、规则集、脚本、外部资源及外部链接均由第三方提供，开发者无法也不会对其合法性、准确性、安全性和可用性进行审查或担保。\n\n因使用第三方内容导致的数据泄露、财产损失、账号封禁或其他任何损失，由你与第三方自行解决，开发者不承担任何责任。"),
        ("无担保声明", "本软件按“现状”和“可用”的原则提供，不附带任何明示或默示的担保，包括但不限于适销性、特定用途适用性、不侵权以及持续可用、无错误、无安全漏洞的担保。\n\n开发者不保证本软件能满足你的需求，也不保证本软件的运行不会中断或不会出现错误。"),
        ("责任限制", "在适用法律允许的最大范围内，开发者及所有贡献者均不对因使用或无法使用本软件而产生的任何直接、间接、偶然、特殊、惩罚性或后果性损害承担责任，包括但不限于数据丢失、设备损坏、网络异常、业务中断、利润损失或因此引起的任何法律纠纷，即使已被告知发生此类损害的可能性。"),
        ("数据收集与隐私", "本软件不会收集或上传你的订阅地址、节点信息、配置内容、访问的网站、连接记录、流量内容和日志，这些数据仅保存在你的设备本地，开发者无法获取。\n\n本软件只会在你使用相应功能时访问外部网络，例如更新订阅时访问你提供的订阅地址、检查更新时访问 GitHub。\n\n本软件在所有平台上均未集成任何数据统计或崩溃上报服务。"),
        ("开源协议", "本软件以 GPL-3.0 协议开源，你可以依该协议运行、研究、修改和分发本软件；分发本软件或其修改版本时，须同样以 GPL-3.0 协议提供源代码并保留原有的版权声明。\n\n本软件包含的第三方组件分别遵循其各自的开源协议。基于本软件修改或分发的版本所产生的任何问题，与原作者无关。"),
        ("声明变更", "本声明可能随版本更新而修订，以每个版本附带的内容为准。"),
        ("与开源协议的关系", "本声明是对软件性质、风险与责任的说明，不是 GPL-3.0 之外的附加条款，也不限制该协议授予你的运行、复制、修改和分发等任何权利；两者不一致时，以 GPL-3.0 为准。"),
    ];
    let rows: Vec<AnyElement> = terms
        .into_iter()
        .map(|(title, content)| {
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .px(px(theme::BASE_INFO_EDGE_INSETS))
                .py(px(14.0))
                .child(ui::line(title.to_string(), AppTextStyle::Subheadline, true, theme.text()))
                .child(ui::text(content.to_string(), AppTextStyle::Caption1, false, theme.text_secondary()))
                .into_any_element()
        })
        .collect();
    let _ = frame.width;
    body(
        "tools-disclaimer-scroll",
        shell,
        frame,
        vec![
            div()
                .flex()
                .flex_col()
                .w_full()
                .rounded(px(theme::corner::LIST_GROUP))
                .bg(theme.card())
                .overflow_hidden()
                .children(rows)
                .into_any_element(),
        ],
    )
}

/// 开发者模式 — `views/developer.dart`: diagnostics and the config path.
fn developer(shell: &AppShell, frame: &Frame, _cx: &mut Context<AppShell>) -> AnyElement {
    let theme = shell.theme;
    let snap = &shell.snapshot;
    let rows: Vec<(&str, String)> = vec![
        ("内核版本", if snap.version.is_empty() { "—".to_string() } else { snap.version.clone() }),
        ("内核地址", shell.handle.endpoint.clone()),
        ("运行时间", if snap.connected { "运行中".to_string() } else { "未运行".to_string() }),
        ("配置目录", crate::meow::process::default_home().display().to_string()),
        ("配置文件", crate::meow::process::default_config().display().to_string()),
        ("连接数", snap.connections.len().to_string()),
        ("日志数", snap.logs.len().to_string()),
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
                .child(ui::line(value, AppTextStyle::Caption1, true, theme.text()))
                .into_any_element()
        })
        .collect();
    body("tools-developer-scroll", shell, frame, vec![group(&theme, list)])
}

/// 高级配置 — `views/config/advanced.dart`: the sections Meow's REST exposes.
fn advanced(shell: &AppShell, frame: &Frame, cx: &mut Context<AppShell>) -> AnyElement {
    let theme = shell.theme;
    let snap = &shell.snapshot;
    let kernel = vec![
        switch_row("adv-tun", icons::VPN, "TUN 模式", on_text(snap.tun), snap.tun, &theme, cx, |view, cx| {
            view.send(Command::SetTun(!view.snapshot.tun));
            cx.notify();
        }),
        switch_row("adv-tcp", icons::BOLT, "并发连接", on_text(snap.tcp_concurrent), snap.tcp_concurrent, &theme, cx, |view, cx| {
            view.send(Command::SetTcpConcurrent(!view.snapshot.tcp_concurrent));
            cx.notify();
        }),
        switch_row("adv-keepalive", icons::CLOCK, "禁用长连接", on_text(snap.disable_keep_alive), snap.disable_keep_alive, &theme, cx, |view, cx| {
            view.send(Command::SetDisableKeepAlive(!view.snapshot.disable_keep_alive));
            cx.notify();
        }),
        action_row(
            "adv-flush-dns",
            icons::REFRESH,
            "清空 DNS 缓存",
            ui::button("adv-flush-dns-button", "清空".to_string(), None, theme.block(), theme.text(), theme.ink_over(SurfaceLevel::Block.color(&theme.scheme)), theme::BUTTON_SECTION, cx, |view, cx| {
                view.send(Command::FlushDns);
                cx.notify();
            }),
            &theme,
        ),
    ];
    body("tools-advanced-scroll", shell, frame, vec![section("内核高级选项", &theme, kernel)])
}

/// 语言 — `views/tools.dart`'s `_LocaleItem`: the shipped locales.
fn language(shell: &AppShell, frame: &Frame, cx: &mut Context<AppShell>) -> AnyElement {
    let theme = shell.theme;
    const LOCALES: [(&str, &str); 7] = [
        ("zh", "简体中文"),
        ("en", "English"),
        ("ja", "日本語"),
        ("ko", "한국어"),
        ("es", "Español"),
        ("fr", "Français"),
        ("ru", "Русский"),
    ];
    let rows: Vec<AnyElement> = LOCALES
        .iter()
        .enumerate()
        .map(|(index, (code, name))| {
            let code = *code;
            div()
                .id(("locale-row", index))
                .flex()
                .flex_row()
                .items_center()
                .min_h(px(theme::LIST_ROW_MIN_HEIGHT))
                .px(px(theme::BASE_INFO_EDGE_INSETS))
                .cursor_pointer()
                .hover(move |style| style.bg(theme.sidebar_hover()))
                .on_click(cx.listener(move |view, _event, _window, cx| {
                    view.locale = code.to_string();
                    view.save_settings();
                    cx.notify();
                }))
                .child(ui::line(*name, AppTextStyle::Subheadline, false, theme.text()))
                .child(ui::spacer())
                .when(shell.locale == code, |this| this.child(icons::icon(icons::CHECK, 18.0, theme.primary())))
                .into_any_element()
        })
        .collect();
    body("tools-language-scroll", shell, frame, vec![group(&theme, rows)])
}

/// 备份与恢复 — `views/backup_and_restore.dart`: export the settings blob.
fn backup(shell: &AppShell, frame: &Frame, cx: &mut Context<AppShell>) -> AnyElement {
    let theme = shell.theme;
    let mut rows: Vec<AnyElement> = Vec::new();
    rows.push(action_row(
        "backup-export",
        icons::BACKUP_RESTORE,
        "导出设置",
        ui::button("backup-export-button", "导出".to_string(), None, theme.block(), theme.text(), theme.ink_over(SurfaceLevel::Block.color(&theme.scheme)), theme::BUTTON_SECTION, cx, |view, cx| {
            view.send(Command::SaveConfig);
            cx.notify();
        }),
        &theme,
    ));
    rows.push(action_row(
        "backup-import",
        icons::BACKUP_RESTORE,
        "导入设置",
        ui::button("backup-import-button", "导入".to_string(), None, theme.block(), theme.text(), theme.ink_over(SurfaceLevel::Block.color(&theme.scheme)), theme::BUTTON_SECTION, cx, |_view, cx| cx.notify()),
        &theme,
    ));
    body("tools-backup-scroll", shell, frame, vec![section("备份", &theme, rows)])
}

/// 快捷键 — `views/hotkey.dart`: the desktop shortcuts list.
fn hotkey(shell: &AppShell, frame: &Frame) -> AnyElement {
    let theme = shell.theme;
    let rows: Vec<(&str, &str)> = vec![
        ("显示/隐藏窗口", "未绑定"),
        ("切换系统代理", "未绑定"),
        ("切换 TUN", "未绑定"),
        ("打开配置目录", "未绑定"),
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
                .child(ui::line(name.to_string(), AppTextStyle::Subheadline, false, theme.text()))
                .child(ui::spacer())
                .child(ui::line(value.to_string(), AppTextStyle::Caption1, false, theme.text_secondary()))
                .into_any_element()
        })
        .collect();
    body("tools-hotkey-scroll", shell, frame, vec![group(&theme, list)])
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
        .filter(|(_, page)| **page != ToolsPage::Tun)
        .collect::<Vec<_>>()
        .into_iter()
        .map(|(index, page)| {
            let (glyph, title, subtitle) = match page {
                ToolsPage::General => (icons::SLIDERS, "常规", "内核开关、出站模式与日志级别"),
                ToolsPage::Tun => (icons::VPN, "TUN 模式", "接管全系统的流量"),
                ToolsPage::Theme => (icons::PAINTBRUSH, "主题", "外观、纯黑、液态玻璃与主题色"),
                ToolsPage::About => (icons::INFO, "关于", "版本、内核与协议"),
                ToolsPage::Disclaimer => (icons::GAVEL, "免责声明", "软件性质、用户责任与开源协议"),
                ToolsPage::Developer => (icons::CPU, "开发者模式", "内核诊断与配置路径"),
                ToolsPage::Advanced => (icons::CODE, "高级配置", "内核高级选项与 DNS 缓存"),
                ToolsPage::Language => (icons::LANGUAGE, "语言", "跟随系统或选择界面语言"),
                ToolsPage::Backup => (icons::BACKUP_RESTORE, "备份与恢复", "导出与导入设置"),
                ToolsPage::Hotkey => (icons::KEYBOARD, "快捷键管理", "桌面快捷键"),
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
    let outbound = vec![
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
        vec![
            section("启动与后台", &theme, app),
            section("内核", &theme, kernel),
            section("出站与日志", &theme, outbound),
        ],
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
    let glass = pick_row(
        "theme-glass",
        "液态玻璃",
        ui::segmented(
            "theme-glass-control",
            &[ui::Segment::new("关闭", None), ui::Segment::new("标准", None), ui::Segment::new("极致", None)],
            shell.glass_mode,
            36.0,
            &theme,
            cx,
            |view, index, cx| {
                view.glass_mode = index;
                view.glass = index > 0;
                view.save_settings();
                cx.notify();
            },
        ),
        &theme,
    );
    let nav_bar = pick_row(
        "theme-nav-bar",
        "导航栏样式",
        ui::segmented(
            "theme-nav-bar-control",
            &[ui::Segment::new("悬浮", None), ui::Segment::new("停靠", None)],
            shell.floating_bar as usize,
            36.0,
            &theme,
            cx,
            |view, index, cx| {
                view.floating_bar = index == 0;
                view.save_settings();
                cx.notify();
            },
        ),
        &theme,
    );
    let tab_anim = pick_row(
        "theme-tab-anim",
        "标签动画",
        ui::segmented(
            "theme-tab-anim-control",
            &[ui::Segment::new("滑动", None), ui::Segment::new("淡入", None)],
            shell.tab_animation,
            36.0,
            &theme,
            cx,
            |view, index, cx| {
                view.tab_animation = index;
                view.save_settings();
                cx.notify();
            },
        ),
        &theme,
    );
    let sidebar_blur = switch_row("theme-sidebar-blur", icons::LAYERS, "侧栏背景模糊", on_text(shell.sidebar_blur), shell.sidebar_blur, &theme, cx, |view, cx| {
        view.sidebar_blur = !view.sidebar_blur;
        view.save_settings();
        cx.notify();
    });
    let filled_icons = switch_row("theme-filled-icons", icons::NODE_GROUP, "列表实心图标", on_text(shell.filled_icons), shell.filled_icons, &theme, cx, |view, cx| {
        view.filled_icons = !view.filled_icons;
        view.save_settings();
        cx.notify();
    });
    body(
        "tools-theme-scroll",
        shell,
        frame,
        vec![
            section("外观", &theme, vec![appearance, black, nav_bar, tab_anim, glass]),
            section("主题色", &theme, vec![swatches.into_any_element()]),
            section("细节", &theme, vec![sidebar_blur, filled_icons]),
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
