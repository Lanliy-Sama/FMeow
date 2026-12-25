//! Resources — the kernel's own numbers (`lib/views/resources.dart`):
//! memory, connections and rules as tiles, the providers as a table, and
//! what the kernel says of itself.

use gpui::prelude::FluentBuilder as _;
use gpui::{px, AnyElement, Context, Div, IntoElement, ParentElement, Styled};

use crate::app::{AppShell, Frame};
use crate::icons::{self, Glyph};
use crate::meow::convert::traffic;
use crate::meow::snapshot::Provider;
use crate::theme::{self, AppTextStyle, Theme};
use crate::ui;

type Cx = Context<AppShell>;

pub fn render(shell: &AppShell, frame: &Frame, _cx: &mut Cx) -> AnyElement {
    let theme = shell.theme;
    let (margin, _) = theme::list_insets(frame.width);
    let spacing = theme::card_spacing(frame.mode);
    let snap = &shell.snapshot;
    let (memory, memory_unit) = if snap.memory == 0 { ("—".to_string(), "") } else { traffic(snap.memory as f64) };
    let tiles = [
        (icons::MEMORY, "内存", memory, memory_unit.to_string()),
        (icons::REQUESTS, "连接", snap.connections.len().to_string(), "个".to_string()),
        (icons::RULES, "规则", snap.rules.to_string(), "条".to_string()),
        (icons::NODE_GROUP, "策略组", snap.groups.len().to_string(), "个".to_string()),
    ];
    let tiles = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(px(spacing))
        .children(tiles.into_iter().map(|(glyph, name, value, unit)| tile(glyph, name, value, &unit, &theme)));
    let providers = providers_table(shell, &theme);
    let info = info_card(shell, &theme);
    ui::scroll("resources-scroll", &shell.scroll)
        .child(
            div()
                .flex()
                .flex_col()
                .w_full()
                .gap(px(spacing))
                .pl(px(margin))
                .pr(px(margin))
                .pt(px(12.0))
                .pb(px(24.0))
                .child(tiles)
                .child(providers)
                .child(info),
        )
        .into_any_element()
}

/// A figure on a card: glyph and name, then the number.
fn tile(glyph: Glyph, name: &'static str, value: String, unit: &str, theme: &Theme) -> AnyElement {
    let secondary = theme.text_secondary();
    div()
        .flex_1()
        .min_w(px(150.0))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .p(px(16.0))
        .rounded(px(theme::corner::MD))
        .bg(theme.card())
        .border_1()
        .border_color(theme.outline_variant())
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(icons::icon(glyph, 18.0, secondary))
                .child(ui::line(name.to_string(), AppTextStyle::Footnote, true, secondary)),
        )
        .child(div().flex().flex_row().items_baseline().child(ui::line(value, AppTextStyle::Title1, true, theme.text())).child(ui::text(format!(" {unit}"), AppTextStyle::Subheadline, true, secondary)))
        .into_any_element()
}

/// The providers: name, kind, count, when, and how much of them is used.
fn providers_table(shell: &AppShell, theme: &Theme) -> AnyElement {
    let secondary = theme.text_secondary();
    let providers = &shell.snapshot.providers;
    let label = |name: &str, width: f32| {
        div()
            .flex()
            .flex_none()
            .items_center()
            .h(px(40.0))
            .w(px(width))
            .px(px(theme::LOG_CELL_INSET))
            .child(ui::line(name.to_string(), AppTextStyle::Footnote, true, secondary))
    };
    let mut table = div()
        .flex()
        .flex_col()
        .w_full()
        .rounded(px(theme::LOG_TABLE_CORNER))
        .bg(theme.card())
        .border_1()
        .border_color(theme.outline_variant())
        .overflow_hidden()
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .h(px(40.0))
                .bg(theme.block())
                .border_b_1()
                .border_color(theme.outline_variant())
                .child(label("提供者", 200.0))
                .child(label("类型", 110.0))
                .child(label("节点", 70.0))
                .child(label("更新于", 150.0))
                .child(div().flex_1().min_w(px(0.0)).flex().items_center().h(px(40.0)).px(px(theme::LOG_CELL_INSET)).child(ui::line("用量".to_string(), AppTextStyle::Footnote, true, secondary))),
        );
    if providers.is_empty() {
        table = table.child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .h(px(96.0))
                .child(ui::text("暂无提供者".to_string(), AppTextStyle::Subheadline, false, secondary)),
        );
    }
    for provider in providers {
        table = table.child(provider_row(provider, theme));
    }
    table.into_any_element()
}

fn provider_row(provider: &Provider, theme: &Theme) -> Div {
    let secondary = theme.text_secondary();
    let cell = |content: Div, width: f32| {
        div().flex().flex_none().items_center().h(px(44.0)).w(px(width)).px(px(theme::LOG_CELL_INSET)).child(content)
    };
    let share = if provider.total > 0 { (provider.used as f32 / provider.total as f32).clamp(0.0, 1.0) } else { 0.0 };
    let (used, used_unit) = traffic(provider.used as f64);
    let (total, total_unit) = traffic(provider.total as f64);
    let updated = if provider.updated.is_empty() { "—".to_string() } else { provider.updated.clone() };
    div()
        .flex()
        .flex_row()
        .items_center()
        .h(px(44.0))
        .border_t_1()
        .border_color(theme.divider())
        .child(cell(ui::line(provider.name.clone(), AppTextStyle::Subheadline, false, theme.text()), 200.0))
        .child(cell(ui::line(provider.kind.clone(), AppTextStyle::Caption1, false, secondary), 110.0))
        .child(cell(ui::line(provider.count.to_string(), AppTextStyle::Caption1, false, secondary), 70.0))
        .child(cell(ui::line(updated, AppTextStyle::Caption1, false, secondary), 150.0))
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .h(px(44.0))
                .px(px(theme::LOG_CELL_INSET))
                .child(div().flex_1().min_w(px(0.0)).h(px(6.0)).rounded_full().bg(theme.block()).child(div().flex_none().h_full().rounded_full().bg(theme.primary()).w(gpui::relative(share))))
                .child(ui::line(format!("{used} {used_unit} / {total} {total_unit}"), AppTextStyle::Caption1, false, secondary)),
        )
}

/// About the kernel: its version, address, port and mode.
fn info_card(shell: &AppShell, theme: &Theme) -> AnyElement {
    let secondary = theme.text_secondary();
    let snap = &shell.snapshot;
    let rows: Vec<(&str, String)> = vec![
        ("内核版本", if snap.version.is_empty() { "—".to_string() } else { snap.version.clone() }),
        ("内核地址", shell.handle.endpoint.clone()),
        ("混合端口", if snap.mixed_port == 0 { "—".to_string() } else { snap.mixed_port.to_string() }),
        ("出站模式", snap.mode.clone()),
        ("出口地址", if snap.local_ip.is_empty() { "—".to_string() } else { snap.local_ip.clone() }),
    ];
    let list = div().flex().flex_col().children(rows.into_iter().enumerate().map(|(index, (name, value))| {
        div()
            .flex()
            .flex_row()
            .items_center()
            .h(px(theme::LIST_ROW_MIN_HEIGHT))
            .when(index > 0, |this| this.border_t_1().border_color(theme.divider()))
            .child(ui::line(name.to_string(), AppTextStyle::Subheadline, false, secondary))
            .child(ui::spacer())
            .child(ui::line(value, AppTextStyle::Subheadline, true, theme.text()))
    }));
    div()
        .flex()
        .flex_col()
        .w_full()
        .p(px(16.0))
        .gap(px(theme::INFO_SECTION_CONTENT_GAP))
        .rounded(px(theme::corner::MD))
        .bg(theme.card())
        .border_1()
        .border_color(theme.outline_variant())
        .child(ui::line("内核".to_string(), AppTextStyle::Footnote, true, secondary))
        .child(list)
        .into_any_element()
}
