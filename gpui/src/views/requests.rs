//! Requests — port of `lib/views/connection/requests_connections.dart`:
//! the live connections as a table — host and process, rule, chains,
//! traffic, since — each row with its close button, newest first.

use gpui::prelude::FluentBuilder as _;
use gpui::{
    div, px, AnyElement, Context, Div, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
};

use crate::app::{AppShell, Frame};
use crate::icons;
use crate::meow::convert::traffic;
use crate::meow::snapshot::{Command, Connection};
use crate::theme::{self, AppTextStyle, Theme};
use crate::ui;


const ROW_HEIGHT: f32 = 56.0;

/// The bar's actions: how many are open, and close them all.
pub fn actions(shell: &AppShell, _frame: &Frame, cx: &mut Context<AppShell>) -> Vec<AnyElement> {
    let theme = shell.theme;
    let count = shell.snapshot.connections.len();
    vec![
        ui::chip(format!("{count} 个连接"), theme.block(), theme.text_secondary(), false, false).into_any_element(),
        ui::icon_button(
            "requests-close-all",
            icons::DELETE,
            theme.text_secondary(),
            theme.sidebar_hover(),
            theme::BUTTON_BAR,
            cx,
            |view, cx| {
                view.send(Command::CloseAllConnections);
                cx.notify();
            },
        )
        .into_any_element(),
    ]
}

pub fn render(shell: &AppShell, frame: &Frame, cx: &mut Context<AppShell>) -> AnyElement {
    let theme = shell.theme;
    let (margin, _) = theme::list_insets(frame.width);
    let narrow = frame.width < 760.0;
    let mut rows: Vec<&Connection> = shell.snapshot.connections.iter().collect();
    rows.sort_by(|a, b| b.start.cmp(&a.start));
    rows.truncate(theme::MAX_REQUESTS);
    let body: Div = if rows.is_empty() {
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
            .children(rows.iter().enumerate().map(|(index, connection)| {
                row(connection, index, &theme, narrow, cx)
            }))
    };
    ui::scroll("requests-scroll", &shell.scroll)
        .child(
            div()
                .flex()
                .flex_col()
                .w_full()
                .pl(px(margin))
                .pr(px(margin))
                .pt(px(12.0))
                .pb(px(24.0))
                .child(body),
        )
        .into_any_element()
}

/// The column widths after the host: rule, chains, traffic, since, close.
fn widths(narrow: bool) -> (f32, f32, f32, f32, f32) {
    if narrow {
        (110.0, 0.0, 96.0, 0.0, 44.0)
    } else {
        (140.0, 190.0, 120.0, 96.0, 44.0)
    }
}

fn head(theme: &Theme, narrow: bool) -> Div {
    let secondary = theme.text_secondary();
    let (rule, chains, traffic_width, since, close) = widths(narrow);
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
    div()
        .flex()
        .flex_row()
        .items_center()
        .h(px(40.0))
        .w_full()
        .bg(theme.block())
        .border_b_1()
        .border_color(theme.outline_variant())
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .items_center()
                .h(px(40.0))
                .px(px(theme::LOG_CELL_INSET))
                .child(ui::line("主机".to_string(), AppTextStyle::Footnote, true, secondary)),
        )
        .child(label("规则", rule))
        .when(!narrow, |this| this.child(label("链路", chains)))
        .child(label("流量", traffic_width))
        .when(!narrow, |this| this.child(label("时间", since)))
        .child(div().flex_none().w(px(close)))
}

fn row(connection: &Connection, index: usize, theme: &Theme, narrow: bool, cx: &mut Context<AppShell>) -> AnyElement {
    let secondary = theme.text_secondary();
    let (rule, chains, traffic_width, since, close) = widths(narrow);
    let network = connection.network.to_uppercase();
    let detail = if connection.process.is_empty() {
        network.clone()
    } else {
        format!("{network} · {}", connection.process)
    };
    let (down, down_unit) = traffic(connection.download as f64);
    let (up, up_unit) = traffic(connection.upload as f64);
    let cell = |content: Div, width: f32| {
        div().flex().flex_none().items_center().h(px(ROW_HEIGHT)).w(px(width)).px(px(theme::LOG_CELL_INSET)).child(content)
    };
    let id = connection.id.clone();
    div()
        .flex()
        .flex_row()
        .items_center()
        .h(px(ROW_HEIGHT))
        .w_full()
        .border_t_1()
        .border_color(theme.divider())
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .flex_col()
                .justify_center()
                .gap(px(2.0))
                .px(px(theme::LOG_CELL_INSET))
                .child(ui::line(connection.host.clone(), AppTextStyle::Subheadline, false, theme.text()))
                .child(ui::line(detail, AppTextStyle::Caption1, false, secondary)),
        )
        .child(cell(ui::line(connection.rule.clone(), AppTextStyle::Subheadline, false, theme.text()), rule))
        .when(!narrow, |this| {
            this.child(cell(
                ui::line(connection.chains.iter().rev().cloned().collect::<Vec<_>>().join(" → "), AppTextStyle::Caption1, false, secondary),
                chains,
            ))
        })
        .child(cell(
            div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(ui::line(format!("↓ {down} {down_unit}"), AppTextStyle::Caption1, false, secondary))
                .child(ui::line(format!("↑ {up} {up_unit}"), AppTextStyle::Caption1, false, secondary)),
            traffic_width,
        ))
        .when(!narrow, |this| {
            this.child(cell(ui::line(clock(&connection.start), AppTextStyle::Caption1, false, secondary), since))
        })
        .child(div().flex().flex_none().items_center().justify_center().h(px(ROW_HEIGHT)).w(px(close)).child(
            ui::icon_button(
                ("connection-close", index),
                icons::CLOSE,
                secondary,
                theme.sidebar_hover(),
                (28.0, 16.0),
                cx,
                move |view, cx| {
                    view.send(Command::CloseConnection(id.clone()));
                    cx.notify();
                },
            ),
        ))
        .into_any_element()
}

/// The time of day out of the kernel's RFC 3339 start.
fn clock(start: &str) -> String {
    match start.find('T') {
        Some(at) => start[at + 1..].chars().take(8).collect(),
        None => start.chars().take(8).collect(),
    }
}

/// What shows with nothing open.
fn empty(theme: &Theme) -> Div {
    let secondary = theme.text_secondary();
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(8.0))
        .w_full()
        .pt(px(64.0))
        .child(icons::icon(icons::REQUESTS, 40.0, secondary))
        .child(ui::text("暂无连接".to_string(), AppTextStyle::Headline, true, theme.text()))
        .child(ui::text("总计流量见流量使用页".to_string(), AppTextStyle::Caption1, false, secondary))
}
