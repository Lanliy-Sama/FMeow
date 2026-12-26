//! Logs — port of `lib/views/logs.dart`: the level filter over a table of
//! time, level, source and content, 40 a row, newest last.

use gpui::prelude::FluentBuilder as _;
use gpui::{div, px, AnyElement, Context, Div, InteractiveElement, IntoElement, ParentElement, Styled};

use crate::app::{AppShell, Frame};
use crate::icons;
use crate::meow::snapshot::{Command, LogLine};
use crate::theme::{self, AppTextStyle, Theme};
use crate::ui;

/// The bar's actions: pause the stream, and drop what is buffered.
pub fn actions(shell: &AppShell, _frame: &Frame, cx: &mut Context<AppShell>) -> Vec<AnyElement> {
    let theme = shell.theme;
    let paused = shell.logs_paused;
    vec![
        ui::icon_button(
            "logs-pause",
            if paused { icons::PLAY } else { icons::PAUSE },
            if paused { theme.primary() } else { theme.text_secondary() },
            theme.sidebar_hover(),
            theme::BUTTON_BAR,
            cx,
            |view, cx| {
                view.logs_paused = !view.logs_paused;
                cx.notify();
            },
        )
        .into_any_element(),
        ui::icon_button(
            "logs-clear",
            icons::DELETE,
            theme.text_secondary(),
            theme.sidebar_hover(),
            theme::BUTTON_BAR,
            cx,
            |view, cx| {
                view.send(Command::ClearLogs);
                cx.notify();
            },
        )
        .into_any_element(),
    ]
}

/// `LogLevel` in the filter's order; `all` shows every line.
const LEVELS: [(&str, &str); 5] = [
    ("all", "全部"),
    ("debug", "调试"),
    ("info", "信息"),
    ("warning", "警告"),
    ("error", "错误"),
];

fn selected(level: &str) -> usize {
    LEVELS.iter().position(|(key, _)| *key == level).unwrap_or(0)
}

/// The level's ink (`_levelColor`).
fn level_color(level: &str, theme: &Theme) -> gpui::Hsla {
    let d = theme.dashboard();
    match level {
        "debug" => theme.text_secondary(),
        "info" => theme.primary(),
        "warning" => d.warn,
        "error" => theme.error(),
        _ => theme.text(),
    }
}

pub fn render(shell: &AppShell, frame: &Frame, cx: &mut Context<AppShell>) -> AnyElement {
    let theme = shell.theme;
    let (margin, _) = theme::list_insets(frame.width);
    let narrow = frame.width < 760.0;
    let level = shell.log_filter;
    let segments: Vec<ui::Segment> = LEVELS
        .iter()
        .map(|(_, label)| ui::Segment::new(*label, None))
        .collect();
    let shown: Vec<&LogLine> = shell
        .snapshot
        .logs
        .iter()
        .filter(|line| level == "all" || line.level.eq_ignore_ascii_case(level))
        .collect();
    let filter = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .pb(px(12.0))
        .child(ui::segmented(
            "logs-level",
            &segments,
            selected(level),
            36.0,
            &theme,
            cx,
            |view, index, cx| {
                view.log_filter = LEVELS[index].0;
                view.save_settings();
                cx.notify();
            },
        ))
        .child(ui::spacer())
        .child(ui::chip(format!("{} 行", shown.len()), theme.block(), theme.text_secondary(), false, false));
    let body: Div = if shown.is_empty() {
        empty(&theme)
    } else {
        div()
            .flex()
            .flex_col()
            .w_full()
            .rounded(px(theme::LOG_TABLE_CORNER))
            .bg(theme.card())
            .border_1()
            .border_color(theme.outline_variant())
            .overflow_hidden()
            .child(head(&theme, narrow))
            .children(shown.iter().map(|line| row(line, &theme, narrow)))
    };
    ui::scroll("logs-scroll", &shell.scroll)
        .child(
            div()
                .flex()
                .flex_col()
                .w_full()
                .pl(px(margin))
                .pr(px(margin))
                .pt(px(12.0))
                .pb(px(24.0))
                .child(filter)
                .child(body),
        )
        .into_any_element()
}

fn head(theme: &Theme, narrow: bool) -> Div {
    let secondary = theme.text_secondary();
    let (time, level, source) = theme::LOG_COLUMN_WIDTHS;
    let label = |name: &str, width: f32| {
        div()
            .flex()
            .flex_none()
            .items_center()
            .h(px(theme::LOG_ROW_HEIGHT))
            .w(px(width))
            .px(px(theme::LOG_CELL_INSET))
            .child(ui::line(name.to_string(), AppTextStyle::Footnote, true, secondary))
    };
    div()
        .flex()
        .flex_row()
        .items_center()
        .h(px(theme::LOG_ROW_HEIGHT))
        .w_full()
        .bg(theme.block())
        .border_b_1()
        .border_color(theme.outline_variant())
        .child(label("时间", time))
        .child(label("级别", level))
        .when(!narrow, |this| this.child(label("来源", source)))
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .items_center()
                .h(px(theme::LOG_ROW_HEIGHT))
                .px(px(theme::LOG_CELL_INSET))
                .child(ui::line("内容".to_string(), AppTextStyle::Footnote, true, secondary)),
        )
}

fn row(line: &LogLine, theme: &Theme, narrow: bool) -> AnyElement {
    let secondary = theme.text_secondary();
    let (time, level, source) = theme::LOG_COLUMN_WIDTHS;
    let ink = level_color(&line.level, theme);
    let payload = if line.payload.is_empty() { "—".to_string() } else { line.payload.clone() };
    let source_text = if line.time.is_empty() { "—".to_string() } else { line.time.clone() };
    let cell = |content: Div, width: f32| {
        div().flex().flex_none().items_center().h(px(theme::LOG_ROW_HEIGHT)).w(px(width)).px(px(theme::LOG_CELL_INSET)).child(content)
    };
    div()
        .flex()
        .flex_row()
        .items_center()
        .h(px(theme::LOG_ROW_HEIGHT))
        .w_full()
        .border_t_1()
        .border_color(theme.divider())
        .child(cell(ui::line(clock(line), AppTextStyle::Caption1, false, secondary), time))
        .child(cell(
            div()
                .flex()
                .flex_none()
                .items_center()
                .h(px(20.0))
                .px(px(8.0))
                .rounded(px(6.0))
                .bg(ink.opacity(0.14))
                .child(ui::text(line.level.to_uppercase(), AppTextStyle::Caption1, true, ink)),
            level,
        ))
        .when(!narrow, |this| this.child(cell(ui::line(source_text, AppTextStyle::Caption1, false, secondary), source)))
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .items_center()
                .h(px(theme::LOG_ROW_HEIGHT))
                .px(px(theme::LOG_CELL_INSET))
                .child(ui::line(payload, AppTextStyle::Subheadline, false, theme.text())),
        )
        .into_any_element()
}

/// The time of day out of the kernel's RFC 3339 stamp.
fn clock(line: &LogLine) -> String {
    let stamp = &line.time;
    match stamp.find('T') {
        Some(at) => stamp[at + 1..].chars().take(12).collect(),
        None => stamp.chars().take(12).collect(),
    }
}

fn empty(theme: &Theme) -> Div {
    let secondary = theme.text_secondary();
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(8.0))
        .w_full()
        .pt(px(64.0))
        .child(crate::icons::icon(crate::icons::LOGS, 40.0, secondary))
        .child(ui::text("暂无日志".to_string(), AppTextStyle::Headline, true, theme.text()))
        .child(ui::text("内核输出会显示在这里".to_string(), AppTextStyle::Caption1, false, secondary))
}
