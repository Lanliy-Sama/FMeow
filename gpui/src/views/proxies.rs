//! Proxies — port of `lib/views/proxies/*`: the groups in one to three
//! lanes, each with its 61 tall header (name, kind, test, fold) and the
//! grid of proxy cards with their delay pills.

use std::time::Duration;

use gpui::prelude::FluentBuilder as _;
use gpui::{
    div, px, AnyElement, Context, Div, Hsla, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, Timer,
};

use crate::app::{AppShell, Frame};
use crate::icons;
use crate::meow::snapshot::{Command, Group};
use crate::theme::{self, AppTextStyle, ProxiesLayout, SurfaceLevel, Theme};
use crate::ui;


/// The bar's actions: test every group, and fold or unfold them all.
pub fn actions(shell: &AppShell, _frame: &Frame, cx: &mut Context<AppShell>) -> Vec<AnyElement> {
    let theme = shell.theme;
    let color = theme.text_secondary();
    let hover = theme.sidebar_hover();
    let testing = !shell.testing.is_empty();
    vec![
        ui::icon_button(
            "proxies-fold",
            icons::LAYERS,
            color,
            hover,
            theme::BUTTON_BAR,
            cx,
            |view, cx| {
                let folded = view.snapshot.groups.iter().any(|group| view.expanded.contains(&group.name));
                view.expanded.clear();
                if !folded {
                    for group in &view.snapshot.groups {
                        view.expanded.insert(group.name.clone());
                    }
                }
                cx.notify();
            },
        )
        .into_any_element(),
        ui::icon_button(
            "proxies-sort",
            icons::SORT,
            color,
            hover,
            theme::BUTTON_BAR,
            cx,
            |view, cx| {
                view.proxy_sort = (view.proxy_sort + 1) % 3;
                view.save_settings();
                cx.notify();
            },
        )
        .into_any_element(),
        ui::icon_button(
            "proxies-layout",
            icons::DASHBOARD,
            color,
            hover,
            theme::BUTTON_BAR,
            cx,
            |view, cx| {
                view.proxy_layout = (view.proxy_layout + 1) % 3;
                view.save_settings();
                cx.notify();
            },
        )
        .into_any_element(),
        ui::icon_button(
            "proxies-hide-timeout",
            icons::FILTER,
            if shell.hide_timeout_proxies { theme.primary() } else { color },
            hover,
            theme::BUTTON_BAR,
            cx,
            |view, cx| {
                view.hide_timeout_proxies = !view.hide_timeout_proxies;
                view.save_settings();
                cx.notify();
            },
        )
        .into_any_element(),
        ui::icon_button(
            "proxies-test",
            icons::BOLT,
            if testing { theme.primary() } else { color },
            hover,
            theme::BUTTON_BAR,
            cx,
            |view, cx| {
                let names: Vec<String> = view.snapshot.groups.iter().map(|group| group.name.clone()).collect();
                for name in &names {
                    start_test(view, cx, name);
                }
                cx.notify();
            },
        )
        .into_any_element(),
    ]
}

/// `delayTestingGroupsProvider` — mark the group, and clear it once its
/// delay tests have had time to time out.
fn start_test(view: &mut AppShell, cx: &mut Context<AppShell>, group: &str) {
    view.send(Command::TestGroup { group: group.to_string() });
    view.testing.insert(group.to_string());
    let group = group.to_string();
    cx.spawn(async move |this, cx| {
        Timer::after(Duration::from_secs(10)).await;
        let _ = this.update(cx, |view, cx| {
            view.testing.remove(&group);
            cx.notify();
        });
    })
    .detach();
}

pub fn render(shell: &AppShell, frame: &Frame, cx: &mut Context<AppShell>) -> AnyElement {
    let spacing = theme::card_spacing(frame.mode);
    let columns = theme::group_columns(frame.mode, frame.width, spacing);
    let (margin, _) = theme::list_insets(frame.width);
    let lane = ((frame.width - margin * 2.0 - spacing * (columns - 1) as f32) / columns as f32).max(0.0);
    let groups: Vec<&Group> = shell
        .snapshot
        .groups
        .iter()
        .filter(|group| !group.hidden && !group.all.is_empty())
        .collect();
    let mut lanes: Vec<Vec<AnyElement>> = (0..columns).map(|_| Vec::new()).collect();
    let mut serial = 0usize;
    for (index, group) in groups.iter().enumerate() {
        lanes[index % columns].push(section(shell, group, index, lane, serial, cx));
        serial += group.all.len();
    }
    ui::scroll("proxies-scroll", &shell.scroll)
        .child(
            div()
                .flex()
                .flex_row()
                .items_start()
                .gap(px(spacing))
                .w_full()
                .pl(px(margin))
                .pr(px(margin))
                .pt(px(12.0))
                .pb(px(24.0))
                .children(
                    lanes
                        .into_iter()
                        .map(|lane| div().flex_1().min_w(px(0.0)).flex().flex_col().gap(px(theme::LIST_SECTION_GAP)).children(lane)),
                ),
        )
        .into_any_element()
}

/// `ProxyGroup` — the header over the members, when they are unfolded.
fn section(shell: &AppShell, group: &Group, index: usize, lane: f32, serial: usize, cx: &mut Context<AppShell>) -> AnyElement {
    let theme = shell.theme;
    let secondary = theme.text_secondary();
    let folded = shell.expanded.contains(&group.name);
    let kind = kind_label(&group.kind);
    let mut header = div()
        .flex()
        .flex_row()
        .items_center()
        .h(px(theme::LIST_HEADER_HEIGHT))
        .w_full()
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(ui::line(group.name.clone(), AppTextStyle::Headline, true, theme.text()))
                .child(ui::line(format!("{kind} · {} 个节点", group.all.len()), AppTextStyle::Caption1, false, secondary)),
        )
        .child(group_now(group, &theme));
    if group.selectable() {
        let testing = shell.testing.contains(&group.name);
        let (fill, foreground) = if testing {
            (theme.primary_container(), theme.on_primary_container())
        } else {
            (theme.block(), theme.text())
        };
        let name = group.name.clone();
        header = header.child(ui::button(
            ("group-test", index),
            if testing { "测试中".to_string() } else { "测试".to_string() },
            Some(icons::BOLT),
            fill,
            foreground,
            theme.ink_over(SurfaceLevel::Block.color(&theme.scheme)),
            theme::BUTTON_SECTION,
            cx,
            move |view, cx| start_test(view, cx, &name),
        ));
    }
    let name = group.name.clone();
    header = header.child(ui::icon_button(
        ("group-fold", index),
        if folded { icons::CHEVRON_DOWN } else { icons::CHEVRON_UP },
        secondary,
        theme.sidebar_hover(),
        theme::BUTTON_SECTION,
        cx,
        move |view, cx| {
            if !view.expanded.remove(&name) {
                view.expanded.insert(name.clone());
            }
            cx.notify();
        },
    ));
    let mut stack = div().flex().flex_col().w_full().child(header);
    if !folded {
        stack = stack.child(members(shell, group, lane, serial, cx));
    }
    stack.into_any_element()
}

/// The group's current pick, as a pill after its name.
fn group_now(group: &Group, theme: &Theme) -> Div {
    let now = group.now.clone().unwrap_or_else(|| "—".to_string());
    let color = theme.text_secondary();
    div()
        .flex()
        .flex_none()
        .items_center()
        .h(px(24.0))
        .px(px(10.0))
        .rounded_full()
        .bg(theme.block())
        .child(ui::line(now, AppTextStyle::Caption1, true, color))
}

fn kind_label(kind: &str) -> &'static str {
    match kind {
        "Selector" => "手动选择",
        "URLTest" => "自动测速",
        "Fallback" => "故障转移",
        "LoadBalance" => "负载均衡",
        "Relay" => "链式代理",
        _ => "策略组",
    }
}

/// The grid of cards — `getProxiesColumns` across the lane, with the sort,
/// density and hide-timeout options of `views/proxies/proxies.dart`.
fn members(shell: &AppShell, group: &Group, lane: f32, serial: usize, cx: &mut Context<AppShell>) -> AnyElement {
    let spacing = theme::PROXY_GRID_SPACING;
    let layout = match shell.proxy_layout {
        0 => ProxiesLayout::Tight,
        2 => ProxiesLayout::Loose,
        _ => ProxiesLayout::Standard,
    };
    let columns = theme::proxies_columns(lane, layout);
    let width = ((lane - spacing * (columns - 1) as f32) / columns as f32).max(0.0);
    let mut names = group.all.clone();
    match shell.proxy_sort {
        1 => names.sort_by_key(|name| shell.snapshot.delay_of(name).unwrap_or(i32::MAX)),
        2 => names.sort(),
        _ => {}
    }
    if shell.hide_timeout_proxies {
        names.retain(|name| shell.snapshot.delay_of(name).is_some_and(|delay| delay >= 0));
    }
    div()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(px(spacing))
        .w_full()
        .children(names.iter().enumerate().map(|(offset, name)| {
            proxy_card(shell, group, name, serial + offset, width, cx)
        }))
        .into_any_element()
}

/// `ProxyCard` — 84 tall: the name and delay, then the kind and UDP tags.
fn proxy_card(shell: &AppShell, group: &Group, name: &str, serial: usize, width: f32, cx: &mut Context<AppShell>) -> AnyElement {
    let theme = shell.theme;
    let snap = &shell.snapshot;
    let node = snap.proxies.get(name);
    let selected = group.now.as_deref() == Some(name);
    let fill = if selected { theme::ca(theme.scheme.primary, 0.08) } else { theme.card() };
    let border = if selected { theme.primary() } else { theme.outline_variant() };
    let hover = theme.ink_over(SurfaceLevel::Card.color(&theme.scheme));
    let (kind, udp) = match node {
        Some(node) => (node.kind.clone(), node.udp),
        None => (String::from("—"), false),
    };
    let top = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .child(div().flex_1().min_w(px(0.0)).child(ui::line(name.to_string(), AppTextStyle::Subheadline, true, theme.text())))
        .child(delay_pill(snap.delay_of(name), &theme));
    let bottom = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .child(tag(&kind, &theme))
        .when(udp, |this| this.child(tag("UDP", &theme)));
    let picked = name.to_string();
    let group_name = group.name.clone();
    div()
        .id(("proxy", serial))
        .flex_none()
        .w(px(width))
        .h(px(84.0))
        .flex()
        .flex_col()
        .justify_between()
        .pl(px(12.0))
        .pr(px(12.0))
        .pt(px(10.0))
        .pb(px(10.0))
        .rounded(px(theme::corner::MD))
        .bg(fill)
        .border_1()
        .border_color(border)
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .on_click(cx.listener(move |view, _event, _window, cx| {
            view.send(Command::SelectProxy { group: group_name.clone(), name: picked.clone() });
            cx.notify();
        }))
        .child(top)
        .child(bottom)
        .into_any_element()
}

/// A small pill of a node's kind or capability.
fn tag(label: &str, theme: &Theme) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .h(px(20.0))
        .px(px(8.0))
        .rounded(px(6.0))
        .bg(theme.block())
        .child(ui::text(label.to_string(), AppTextStyle::Caption1, false, theme.text_secondary()))
}

/// `DelayNum` — the latency in its tone: quick, fair, slow or timed out.
fn delay_pill(delay: Option<i32>, theme: &Theme) -> Div {
    let d = theme.dashboard();
    let (label, ink): (String, Hsla) = match delay {
        Some(value) if value >= 0 => {
            let tone = if value <= 200 {
                d.ok
            } else if value <= 500 {
                d.warn
            } else {
                theme.error()
            };
            (format!("{value} ms"), tone)
        }
        _ => ("超时".to_string(), theme.text_secondary()),
    };
    let tinted = matches!(delay, Some(value) if value >= 0);
    let background = if tinted { ink.opacity(0.14) } else { d.tone };
    div()
        .flex()
        .flex_none()
        .items_center()
        .h(px(22.0))
        .px(px(8.0))
        .rounded(px(8.0))
        .bg(background)
        .child(ui::text(label, AppTextStyle::Caption1, true, ink))
}
