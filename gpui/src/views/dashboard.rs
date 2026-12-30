//! Dashboard — port of `lib/views/dashboard/dashboard.dart`: the desktop
//! grid (four columns fill the window, the tables taking what the rows
//! above leave), the two-column flow and the phone's list, over the cards
//! of `widgets/*`: the status card with its start toggle, the upload and
//! download speed cards, the outbound mode bar, the network takeover
//! tiles, and the slot cards.

use gpui::prelude::FluentBuilder as _;
use gpui::{
    div, canvas, point, px, AnyElement, App, Bounds, Context, Div, Hsla, InteractiveElement,
    IntoElement, ParentElement, PathBuilder, Pixels, StatefulInteractiveElement, Styled, Window,
};

use crate::app::{AppShell, Frame, Page};
use crate::icons::{self, Glyph};
use crate::meow::convert::{dashboard_traffic, traffic};
use crate::meow::snapshot::{Command, Snapshot};
use crate::theme::{self, AppTextStyle, DashboardColors, Density, Theme};
use crate::ui;

/// A slot card, laid out by the dashboard's density.
type Build = fn(&AppShell, Density, &mut Context<AppShell>) -> AnyElement;

/// The dashboard's slots, in `widgetRegistry` order: key and label.
pub const SLOTS: [(&'static str, &'static str); 14] = [
    ("status", "状态"),
    ("upload", "上传速率"),
    ("download", "下载速率"),
    ("mode", "出站"),
    ("proxy", "系统代理"),
    ("tun", "TUN"),
    ("intranet", "内网 IP"),
    ("service", "服务"),
    ("profiles", "配置"),
    ("memory", "内存"),
    ("connections", "连接"),
    ("groups", "代理组"),
    ("stats", "连接统计"),
    ("summary", "组概览"),
    ("usage", "今日流量"),
];

/// The bar's actions: the live status, and the edit toggle.
pub fn actions(shell: &AppShell, _frame: &Frame, cx: &mut Context<AppShell>) -> Vec<AnyElement> {
    let theme = shell.theme;
    let color = theme.text_secondary();
    let hover = theme.sidebar_hover();
    let editing = shell.editing;
    let mut actions = Vec::new();
    if !editing {
        let (dot, label) = if shell.snapshot.connected {
            (theme.scheme.success, "已连接")
        } else {
            (theme.scheme.outline, "未连接")
        };
        actions.push(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(8.0))
                .child(div().flex_none().size(px(8.0)).rounded_full().bg(theme::c(dot)))
                .child(ui::text(label, AppTextStyle::Subheadline, false, color))
                .into_any_element(),
        );
    }
    actions.push(
        ui::icon_button(
            if editing { "dashboard-done" } else { "dashboard-edit" },
            if editing { icons::CHECK } else { icons::EDIT },
            color,
            hover,
            theme::BUTTON_BAR,
            cx,
            |view, cx| {
                view.editing = !view.editing;
                cx.notify();
            },
        )
        .into_any_element(),
    );
    actions
}

pub fn render(shell: &AppShell, frame: &Frame, cx: &mut Context<AppShell>) -> AnyElement {
    let density = Density::of(frame.width, frame.height);
    let content = match density {
        Density::Mobile => phone(shell, frame, cx),
        _ => desktop(shell, frame, density, cx),
    };
    ui::scroll("dashboard-scroll", &shell.scroll)
        .child(content)
        .into_any_element()
}

/// A card with the dashboard's corner, fill and shadow, clipped to it.
fn card(density: Density, theme: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .size_full()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .rounded(px(theme::dashboard_card_radius(density)))
        .bg(theme.card())
        .shadow(ui::shadows(theme, ui::Shadow::E1))
        .overflow_hidden()
}

/// The card's content box, padded as `dashboardCardPadding` says.
fn inset(density: Density) -> Div {
    let (start, top, end, bottom) = theme::dashboard_card_padding(density);
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h(px(0.0))
        .min_w(px(0.0))
        .pl(px(start))
        .pt(px(top))
        .pr(px(end))
        .pb(px(bottom))
}

/// `DashboardCardHeader` — an 18 glyph, a footnote title, then what trails.
fn header(glyph: Glyph, title: &'static str, theme: &Theme, trailing: Vec<AnyElement>) -> Div {
    let color = theme.text_secondary();
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(8.0))
        .h(px(24.0))
        .child(icons::icon(glyph, 18.0, color))
        .child(ui::line(title, AppTextStyle::Footnote, true, color))
        .child(ui::spacer())
        .children(trailing)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tone {
    Idle,
    Ok,
}

impl Tone {
    /// The chip's fill and ink (`DashboardChip`).
    fn colors(self, d: &DashboardColors, theme: &Theme) -> (Hsla, Hsla) {
        match self {
            Tone::Idle => (d.tone, theme.text_secondary()),
            Tone::Ok => (d.ok_fill, d.on_ok_fill),
        }
    }
}

/// `DashboardText.figure` — emphasized and tabular.
fn figure(content: impl IntoElement, style: AppTextStyle, color: Hsla) -> Div {
    ui::line(content, style, true, color)
}

/// One direction of the traffic: speed, total, glyph, name and color.
struct Direction {
    speed: u64,
    total: u64,
    glyph: Glyph,
    name: &'static str,
    color: Hsla,
}

fn direction(upload: bool, shell: &AppShell) -> Direction {
    let theme = shell.theme;
    let snap = &shell.snapshot;
    if upload {
        Direction {
            speed: snap.up,
            total: snap.up_total,
            glyph: icons::ARROW_UP,
            name: "上传",
            color: theme.dashboard().series2,
        }
    } else {
        Direction {
            speed: snap.down,
            total: snap.down_total,
            glyph: icons::ARROW_DOWN,
            name: "下载",
            color: theme.primary(),
        }
    }
}

fn series(upload: bool, snap: &Snapshot) -> Vec<f64> {
    snap.traffic
        .iter()
        .map(|(up, down)| if upload { *up as f64 } else { *down as f64 })
        .collect()
}

fn mode_of(snap: &Snapshot) -> &'static str {
    match snap.mode.as_str() {
        "global" => "global",
        "direct" => "direct",
        _ => "rule",
    }
}

// ---- the desktop grid and the two-column flow -----------------------------

fn desktop(shell: &AppShell, frame: &Frame, density: Density, cx: &mut Context<AppShell>) -> AnyElement {
    let theme = frame.theme;
    let heights = theme::RowHeights::of(density, 1.0);
    let gap = theme::card_spacing(frame.mode);
    let grid = theme::dashboard_columns(frame.width) == theme::GRID_COLUMNS;
    let side = theme::DASHBOARD_PADDING_START + theme::DASHBOARD_PADDING_END;
    let room = (frame.width - side - gap * 3.0).max(0.0);
    let column = (room / 4.0).min(theme::MAX_COLUMN_WIDTH);
    let inset = ((room - column * 4.0) / 2.0).max(0.0);
    let span = |count: usize| column * count as f32 + gap * (count as f32 - 1.0);
    let flow = (frame.width - side).max(0.0);
    let half = ((flow - gap) / 2.0).max(0.0);
    let width = if grid { span(4) } else { flow };
    let editing = shell.editing;
    let slot = |basis: f32, child: AnyElement| {
        div()
            .flex()
            .flex_col()
            .size_full()
            .min_w(px(0.0))
            .flex_grow()
            .flex_basis(px(basis))
            .child(child)
            .into_any_element()
    };
    // Slots the slot sheet has switched off drop out of every row.
    let place = |key: &'static str, basis: f32, card: AnyElement, cx: &mut Context<AppShell>| -> Option<AnyElement> {
        slot_frame(key, shell, editing, card, cx).map(|card| slot(basis, card))
    };
    let row = |height: f32, cards: Vec<AnyElement>| {
        div()
            .flex()
            .flex_row()
            .gap(px(gap))
            .h(px(height))
            .w(px(width))
            .children(cards)
            .into_any_element()
    };

    let used = heights.top + heights.control + heights.middle + gap * 3.0 + 28.0;
    let viewport = (frame.height - frame.window_header() - theme::PAGE_TOOLBAR_HEIGHT - theme::APP_BAR_CONTENT_GAP).max(0.0);
    let takes_rest = |cards: Vec<AnyElement>| {
        div()
            .flex_1()
            .min_h(px(heights.summary))
            .flex()
            .flex_row()
            .gap(px(gap))
            .w(px(width))
            .children(cards)
            .into_any_element()
    };
    // The tables take three fifths of the row, the groups two.
    let unit = ((width - gap * 4.0) / 5.0).max(0.0);
    let tables = unit * 3.0 + gap * 2.0;
    let groups = unit * 2.0 + gap;

    let mut rows: Vec<AnyElement> = Vec::new();
    if grid {
        let mut top: Vec<AnyElement> = Vec::new();
        for (key, basis, card) in [
            ("status", span(2), status_card(shell, density, cx)),
            ("upload", span(1), speed_card(shell, density, true)),
            ("download", span(1), speed_card(shell, density, false)),
        ] {
            if let Some(placed) = place(key, basis, card, cx) {
                top.push(placed);
            }
        }
        if !top.is_empty() {
            rows.push(row(heights.top, top));
        }
        let mut control: Vec<AnyElement> = Vec::new();
        for (key, basis, card) in [
            ("mode", span(2), mode_bar(shell, density, cx)),
            ("proxy", span(1), takeover_tile(shell, density, true, cx)),
            ("tun", span(1), takeover_tile(shell, density, false, cx)),
        ] {
            if let Some(placed) = place(key, basis, card, cx) {
                control.push(placed);
            }
        }
        if !control.is_empty() {
            rows.push(row(heights.control, control));
        }
        let mut middle: Vec<AnyElement> = Vec::new();
        for key in shell.effective_order() {
            if !["intranet", "service", "profiles", "memory", "usage"].contains(&key) {
                continue;
            }
            let card: AnyElement = match key {
                "intranet" => intranet_card(shell, density, cx),
                "service" => service_card(shell, density, cx),
                "profiles" => profiles_card(shell, density, cx),
                "memory" => memory_card(shell, density, cx),
                _ => usage_today_card(shell, density, cx),
            };
            if let Some(placed) = place(key, span(1), card, cx) {
                middle.push(placed);
            }
        }
        if !middle.is_empty() {
            rows.push(row(heights.middle, middle));
        }
        if viewport >= used + 220.0 {
            let mut tables_row: Vec<AnyElement> = Vec::new();
            if let Some(placed) = place("connections", tables, connections_table(shell, density), cx) {
                tables_row.push(placed);
            }
            if let Some(placed) = place("groups", groups, groups_card(shell, density, cx), cx) {
                tables_row.push(placed);
            }
            if !tables_row.is_empty() {
                rows.push(takes_rest(tables_row));
            }
        } else {
            let mut summary: Vec<AnyElement> = Vec::new();
            let pairs: [(&'static str, fn(&AppShell, Density) -> AnyElement); 2] =
                [("stats", stats_card), ("summary", groups_summary)];
            for (key, build) in pairs {
                if let Some(placed) = place(key, span(2), build(shell, density), cx) {
                    summary.push(placed);
                }
            }
            if !summary.is_empty() {
                if viewport >= used + heights.summary {
                    rows.push(takes_rest(summary));
                } else {
                    rows.push(row(heights.summary, summary));
                }
            }
        }
    } else {
        for (key, basis, card) in [
            ("status", flow, status_card(shell, density, cx)),
            ("upload", half, speed_card(shell, density, true)),
            ("download", half, speed_card(shell, density, false)),
        ] {
            if let Some(placed) = place(key, basis, card, cx) {
                rows.push(row(heights.top, vec![placed]));
            }
        }
        for (key, basis, card) in [
            ("mode", flow, mode_bar(shell, density, cx)),
            ("proxy", half, takeover_tile(shell, density, true, cx)),
            ("tun", half, takeover_tile(shell, density, false, cx)),
        ] {
            if let Some(placed) = place(key, basis, card, cx) {
                rows.push(row(heights.control, vec![placed]));
            }
        }
        for key in shell.effective_order() {
            if !["intranet", "service", "profiles", "memory", "usage"].contains(&key) {
                continue;
            }
            let card: AnyElement = match key {
                "intranet" => intranet_card(shell, density, cx),
                "service" => service_card(shell, density, cx),
                "profiles" => profiles_card(shell, density, cx),
                "memory" => memory_card(shell, density, cx),
                _ => usage_today_card(shell, density, cx),
            };
            if let Some(placed) = place(key, half, card, cx) {
                rows.push(row(heights.middle, vec![placed]));
            }
        }
        if let Some(placed) = place("connections", flow, connections_table(shell, density), cx) {
            rows.push(row(260.0, vec![placed]));
        }
        if let Some(placed) = place("groups", flow, groups_card(shell, density, cx), cx) {
            rows.push(row(260.0, vec![placed]));
        }
    }
    if editing {
        rows.push(
            div()
                .id("dashboard-add-slot")
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .gap(px(6.0))
                .h(px(52.0))
                .w(px(width))
                .rounded(px(theme::dash_corner::BLOCK))
                .border_1()
                .border_color(theme.outline_variant())
                .cursor_pointer()
                .on_click(cx.listener(|view, _event, _window, cx| {
                    view.slot_sheet = true;
                    cx.notify();
                }))
                .child(icons::icon(icons::ADD, 16.0, theme.text_secondary()))
                .child(ui::line("添加卡片", AppTextStyle::Subheadline, true, theme.text_secondary()))
                .into_any_element(),
        );
    }
    div()
        .flex()
        .flex_col()
        .w_full()
        .min_h(px(viewport))
        .gap(px(gap))
        .pt(px(4.0))
        .pb(px(theme::DASHBOARD_PADDING_BOTTOM))
        .pl(px(theme::DASHBOARD_PADDING_START + inset))
        .pr(px(theme::DASHBOARD_PADDING_END + inset))
        .children(rows)
        .into_any_element()
}

/// A slot of the dashboard: switched-off slots drop out, and while an edit is
/// under way every card carries a remove button in its corner.
fn slot_frame(key: &'static str, shell: &AppShell, editing: bool, child: AnyElement, cx: &mut Context<AppShell>) -> Option<AnyElement> {
    if shell.hidden_slots.contains(key) {
        return None;
    }
    let theme = shell.theme;
    let mut frame = div()
        .relative()
        .flex()
        .flex_col()
        .size_full()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .child(child);
    if editing {
        let index = SLOTS.iter().position(|(name, _)| *name == key).unwrap_or(0);
        frame = frame.child(
            div()
                .id(("slot-remove", index))
                .absolute()
                .top(px(8.0))
                .right(px(8.0))
                .flex()
                .items_center()
                .justify_center()
                .size(px(24.0))
                .rounded_full()
                .bg(theme.card())
                .shadow(ui::shadows(&theme, ui::Shadow::Mark))
                .cursor_pointer()
                .on_click(cx.listener(move |view, _event, _window, cx| {
                    view.hidden_slots.insert(key);
                    view.slot_sheet = false;
                    view.save_settings();
                    cx.notify();
                }))
                .child(icons::icon(icons::CLOSE, 14.0, theme.text_secondary())),
        );
    }
    Some(frame.into_any_element())
}

// ---- the phone's list -----------------------------------------------------

fn phone(shell: &AppShell, frame: &Frame, cx: &mut Context<AppShell>) -> AnyElement {
    let gap = theme::card_spacing(frame.mode);
    let side = theme::dashboard_mobile_side(frame.width);
    let mobile = Density::Mobile;
    let show = |key: &'static str, card: AnyElement| {
        if shell.hidden_slots.contains(key) {
            None
        } else {
            Some(card)
        }
    };
    let speeds = !shell.hidden_slots.contains("upload") || !shell.hidden_slots.contains("download");
    let mut cards: Vec<Option<AnyElement>> = Vec::new();
    cards.push(show("status", status_card(shell, mobile, cx)));
    if speeds {
        cards.push(Some(speed_pair_card(shell)));
    }
    cards.push(show("mode", mode_bar(shell, mobile, cx)));
    cards.push(show("proxy", takeover_tile(shell, mobile, true, cx)));
    cards.push(show("tun", takeover_tile(shell, mobile, false, cx)));
    cards.push(show("intranet", intranet_card(shell, mobile, cx)));
    cards.push(show("profiles", profiles_card(shell, mobile, cx)));
    if let Some(placed) = place("usage", flow, usage_today_card(shell, mobile, cx), cx) {
        cards.push(Some(placed));
    }
    cards.push(show("summary", groups_summary(shell, mobile)));
    cards.push(show("stats", stats_card(shell, mobile)));
    div()
        .flex()
        .flex_col()
        .gap(px(gap))
        .pl(px(side))
        .pr(px(side))
        .pt(px(4.0))
        .pb(px(16.0))
        .children(cards.into_iter().flatten())
        .into_any_element()
}

/// `NetworkSpeedCard` — the phone's single card: both directions as tiles.
fn speed_pair_card(shell: &AppShell) -> AnyElement {
    let theme = shell.theme;
    let d = theme.dashboard();
    let mut row = div().flex().flex_row().gap(px(10.0));
    for upload in [true, false] {
        let way = direction(upload, shell);
        let (value, unit) = traffic(way.speed as f64);
        row = row.child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .relative()
                .overflow_hidden()
                .rounded(px(theme::dash_corner::MOBILE_BLOCK))
                .bg(d.tone)
                .child(speed_chart(series(upload, &shell.snapshot), way.color, 96.0))
                .child(
                    div()
                        .relative()
                        .flex()
                        .flex_col()
                        .p(px(14.0))
                        .gap(px(4.0))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(4.0))
                                .child(icons::icon(way.glyph, 16.0, theme.text_secondary()))
                                .child(ui::line(way.name, AppTextStyle::Footnote, true, theme.text_secondary())),
                        )
                        .child(figure(format!("{value} {unit}/s"), AppTextStyle::Title1, theme.text()))
                        .child(ui::line(
                            format!("累计 {}", dashboard_traffic(way.total as f64)),
                            AppTextStyle::Caption1,
                            false,
                            theme.text_secondary(),
                        )),
                ),
        );
    }
    row.into_any_element()
}

// ---- the cards -----------------------------------------------------------

/// `StatusCard` — the start button, the exit address and the run time.
fn status_card(shell: &AppShell, density: Density, cx: &mut Context<AppShell>) -> AnyElement {
    let theme = shell.theme;
    let d = theme.dashboard();
    let running = shell.snapshot.connected;
    let mobile = !density.is_desktop();
    let (hero_top, cell_gap, badge, ip_style, button, slot, button_end) = match density {
        Density::Standard => (10.0, 28.0, 48.0, AppTextStyle::Title1, 104.0, 120.0, 22.0),
        Density::Compact => (8.0, 22.0, 40.0, AppTextStyle::Title2, 84.0, 100.0, 20.0),
        Density::Mobile => (12.0, 24.0, 48.0, AppTextStyle::Title2, 88.0, 88.0, 16.0),
    };
    // The status card pads its own end: the toggle's slot supplies it.
    let (start, top, end, bottom) = theme::dashboard_card_padding(density);
    let (chip_bg, chip_fg) = Tone::from(running).colors(&d, &theme);
    let (title_style, title_color) = if mobile {
        (AppTextStyle::Subheadline, theme.text())
    } else {
        (AppTextStyle::Footnote, theme.text_secondary())
    };
    let header = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .child(icons::icon(icons::STATUS, 18.0, theme.text_secondary()))
        .child(ui::line("状态", title_style, true, title_color))
        .child(ui::chip(if running { "运行中" } else { "未运行" }, chip_bg, chip_fg, running, false));
    // What the figure shows: the exit label when up, else the kernel's own
    // complaint so a cold start explains itself.
    let (address, address_color) = if running {
        ("出口地址".to_string(), theme.text())
    } else if let Some(error) = shell.snapshot.error.clone() {
        (error.chars().take(64).collect(), theme.error())
    } else {
        ("未连接内核".to_string(), theme.text_secondary())
    };
    let exit = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(badge))
                .rounded_full()
                .bg(d.tone2)
                .child(icons::icon(icons::PROXIES, badge * 0.5, theme.text_secondary())),
        )
        .child(figure(address, ip_style, address_color));
    let cells = div()
        .flex()
        .flex_row()
        .gap(px(cell_gap))
        .child(cell("运行时间", uptime_text(shell.connected_at, running), &theme))
        .child(cell("出口归属", "—".to_string(), &theme));
    let content = div()
        .flex_1()
        .min_w(px(0.0))
        .flex()
        .flex_col()
        .gap(px(hero_top))
        .pl(px(start))
        .pt(px(top))
        .pr(px(end))
        .pb(px(bottom))
        .child(header)
        .child(exit);
    let content = if mobile {
        content.child(ui::gap_h(16.0)).child(cells)
    } else {
        content.child(ui::spacer()).child(cells)
    };
    let start_button = div()
        .id("dashboard-start")
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(button))
        .rounded_full()
        .bg(theme.primary())
        .shadow(ui::start_shadow(&theme))
        .cursor_pointer()
        .on_click(cx.listener(|view, _event, _window, cx| {
            view.send(if view.snapshot.connected { Command::Stop } else { Command::Start });
            cx.notify();
        }))
        .child(icons::icon_fill(
            if running { icons::PAUSE } else { icons::PLAY },
            button * 0.34,
            theme.on_primary(),
            1.0,
            theme.primary(),
        ));
    card(density, &theme)
        .flex_row()
        .child(content)
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .pr(px(button_end))
                .w(px(slot))
                .child(start_button),
        )
        .into_any_element()
}

impl Tone {
    fn from(running: bool) -> Tone {
        if running { Tone::Ok } else { Tone::Idle }
    }
}

fn cell(name: &'static str, value: String, theme: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(ui::line(name, AppTextStyle::Caption1, false, theme.text_secondary()))
        .child(ui::line(value, AppTextStyle::Subheadline, true, theme.text()))
}

/// `getTimeText` — `HH:MM:SS`.
fn uptime_text(since: Option<std::time::Instant>, running: bool) -> String {
    match (since, running) {
        (Some(since), true) => {
            let seconds = since.elapsed().as_secs();
            format!("{:02}:{:02}:{:02}", seconds / 3600, (seconds % 3600) / 60, seconds % 60)
        }
        _ => "—".to_string(),
    }
}

/// `SpeedCard` — one direction on its own desktop card.
fn speed_card(shell: &AppShell, density: Density, upload: bool) -> AnyElement {
    let theme = shell.theme;
    let snap = &shell.snapshot;
    let way = direction(upload, shell);
    let peak = snap.traffic.iter().fold(0u64, |peak, (up, down)| {
        peak.max(if upload { *up } else { *down })
    });
    let (value, unit) = traffic(way.speed as f64);
    let (peak_value, peak_unit) = traffic(peak as f64);
    let compact = density.is_compact();
    let style = if compact { AppTextStyle::LargeTitle } else { AppTextStyle::Display };
    let chart_height = if compact { theme::SPEED_CHART_HEIGHT.0 } else { theme::SPEED_CHART_HEIGHT.1 };
    let secondary = theme.text_secondary();
    let glyph_color = if upload { secondary } else { theme.primary() };
    card(density, &theme)
        .relative()
        .child(speed_chart(series(upload, snap), way.color, chart_height))
        .child(
            inset(density)
                .relative()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .h(px(24.0))
                        .child(icons::icon(way.glyph, 18.0, glyph_color))
                        .child(ui::line(way.name, AppTextStyle::Footnote, true, secondary))
                        .child(ui::spacer())
                        .child(ui::line(
                            format!("峰值 {peak_value} {peak_unit}/s"),
                            AppTextStyle::Caption1,
                            false,
                            secondary,
                        )),
                )
                .child(ui::gap_h(if compact { 6.0 } else { 10.0 }))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_baseline()
                        .child(figure(value, style, theme.text()))
                        .child(ui::text(format!(" {unit}/s"), AppTextStyle::Subheadline, true, secondary)),
                )
                .child(ui::gap_h(2.0))
                .child(ui::line(
                    format!("累计 {}", dashboard_traffic(way.total as f64)),
                    AppTextStyle::Caption1,
                    false,
                    secondary,
                )),
        )
        .into_any_element()
}

/// `_SpeedChart` — the last thirty seconds as a line over its fill.
fn speed_chart(values: Vec<f64>, color: Hsla, height: f32) -> impl IntoElement {
    canvas(
        |_bounds: Bounds<Pixels>, _window: &mut Window, _cx: &mut App| (),
        move |bounds: Bounds<Pixels>, (): (), window: &mut Window, _cx: &mut App| {
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            let (origin_x, origin_y) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
            let count = values.len();
            if count < 2 || width <= 0.0 {
                return;
            }
            let peak = values.iter().cloned().fold(theme::MIN_SPEED_SCALE, f64::max);
            let x = |index: usize| origin_x + width * index as f32 / (count - 1) as f32;
            let y = |index: usize| origin_y + height - (values[index] as f32 / peak as f32 * height).min(height);
            let at = |x: f32, y: f32| point(px(x), px(y));
            let mut area = PathBuilder::fill();
            area.move_to(at(x(0), y(0)));
            for index in 1..count {
                area.line_to(at(x(index), y(index)));
            }
            area.line_to(at(x(count - 1), origin_y + height));
            area.line_to(at(x(0), origin_y + height));
            area.close();
            if let Ok(path) = area.build() {
                window.paint_path(path, color.opacity(0.18));
            }
            let mut line = PathBuilder::stroke(px(2.0));
            line.move_to(at(x(0), y(0)));
            for index in 1..count {
                line.line_to(at(x(index), y(index)));
            }
            if let Ok(path) = line.build() {
                window.paint_path(path, color);
            }
        },
    )
    .absolute()
    .left(px(-3.0))
    .right(px(-3.0))
    .bottom(px(-3.0))
    .h(px(height))
}

const MODES: [(&str, &str, Glyph); 3] = [
    ("rule", "规则", icons::RULES),
    ("global", "全局", icons::PROXIES),
    ("direct", "直连", icons::TARGET),
];

/// One of the three connected buttons of the outbound mode bar.
fn mode_button(density: Density, mobile_key: bool, index: usize, mode: &'static str, name: &'static str, glyph: Glyph, chosen: bool, theme: &Theme, cx: &mut Context<AppShell>) -> AnyElement {
    let color = if chosen { theme.primary() } else { theme.text_secondary() };
    let thumb = theme.card();
    let shadow = ui::shadows(theme, ui::Shadow::Mark);
    let (height, radius) = match density {
        Density::Mobile => (52.0, 12.0),
        Density::Compact => (36.0, 10.0),
        _ => (40.0, 10.0),
    };
    div()
        .id(if mobile_key { ("mode-m", index) } else { ("mode", index) })
        .flex_1()
        .min_w(px(0.0))
        .h(px(height))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .rounded(px(radius))
        .cursor_pointer()
        .when(chosen, |this| this.bg(thumb).shadow(shadow))
        .on_click(cx.listener(move |view, _event, _window, cx| {
            view.send(Command::SetMode(mode.to_string()));
            cx.notify();
        }))
        .child(icons::icon(glyph, 18.0, color))
        .child(ui::line(name, AppTextStyle::Subheadline, true, color))
        .into_any_element()
}

/// `OutboundModeBar` and `OutboundModeCard` — rule, global, direct.
fn mode_bar(shell: &AppShell, density: Density, cx: &mut Context<AppShell>) -> AnyElement {
    let theme = shell.theme;
    let d = theme.dashboard();
    let current = mode_of(&shell.snapshot);
    let secondary = theme.text_secondary();
    let outer = theme::dash_corner::BLOCK - 4.0;
    let title = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .child(icons::icon(icons::SPLIT, 18.0, secondary))
        .child(ui::line("出站", AppTextStyle::Footnote, true, secondary));
    let mobile = !density.is_desktop();
    let group = div()
        .flex()
        .flex_row()
        .gap(px(3.0))
        .h(px(if mobile { 52.0 } else { 40.0 }))
        .p(px(3.0))
        .rounded(px(if mobile { 16.0 } else { outer }))
        .bg(d.tone)
        .children(MODES.iter().enumerate().map(|(index, &(mode, name, glyph))| {
            mode_button(density, mobile, index, mode, name, glyph, mode == current, &theme, cx)
        }));
    let body = if mobile {
        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .flex_1()
            .min_h(px(0.0))
            .pl(px(20.0))
            .pt(px(18.0))
            .pr(px(20.0))
            .pb(px(18.0))
            .child(header(icons::SPLIT, "出站", &theme, Vec::new()))
            .child(group)
    } else {
        let (start, _, _, _) = theme::dashboard_card_padding(density);
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(16.0))
            .flex_1()
            .min_h(px(0.0))
            .pl(px(start))
            .pt(px(8.0))
            .pr(px(8.0))
            .pb(px(8.0))
            .child(div().flex().flex_none().max_w(px(160.0)).min_w(px(0.0)).child(title))
            .child(div().flex_1().min_w(px(0.0)).child(group))
    };
    card(density, &theme).child(body).into_any_element()
}

/// `NetworkTakeoverTile` — the system proxy or TUN switch as its own card.
fn takeover_tile(shell: &AppShell, density: Density, system_proxy: bool, cx: &mut Context<AppShell>) -> AnyElement {
    let theme = shell.theme;
    let on = if system_proxy { shell.system_proxy } else { shell.snapshot.tun };
    let mobile = !density.is_desktop();
    let (icon_size, subtitle, lead, end) = match density {
        Density::Mobile => (40.0, true, 12.0, 16.0),
        Density::Compact => (36.0, false, 10.0, 12.0),
        Density::Standard => (40.0, true, 12.0, 16.0),
    };
    let (title, glyph) = if system_proxy { ("系统代理", icons::SHUFFLE) } else { ("TUN", icons::VPN) };
    let value = match (on, system_proxy) {
        (true, true) => format!("端口 {}", shell.snapshot.mixed_port),
        (true, false) => "已启用".to_string(),
        (false, _) => "已禁用".to_string(),
    };
    let start = if mobile { theme::dashboard_card_padding(density).0 } else { lead };
    let body = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .flex_1()
        .min_h(px(0.0))
        .pl(px(start))
        .pr(px(end))
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(icon_size))
                .rounded_full()
                .bg(if on { theme.primary() } else { theme.card() })
                .child(icons::icon_fill(
                    glyph,
                    icon_size * 0.5,
                    if on { theme.on_primary() } else { theme.text_secondary() },
                    1.0,
                    theme.card(),
                )),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .flex_col()
                .justify_center()
                .child(ui::line(title, AppTextStyle::Subheadline, true, theme.text()))
                .when(subtitle, |this| this.child(ui::line(value, AppTextStyle::Caption1, false, theme.text_secondary()))),
        )
        .child(ui::switch(&theme, on));
    card(density, &theme)
        .id(if system_proxy { "takeover-proxy" } else { "takeover-tun" })
        .cursor_pointer()
        .on_click(cx.listener(move |view, _event, _window, cx| {
            if system_proxy {
                view.system_proxy = !view.system_proxy;
                view.send(Command::SetSystemProxy(view.system_proxy));
            } else {
                view.send(Command::SetTun(!view.snapshot.tun));
            }
            cx.notify();
        }))
        .child(body)
        .into_any_element()
}

/// `DashboardSwitchRow` — an icon, a title, a subtitle and a switch.
fn switch_row(glyph: Glyph, title: &'static str, subtitle: Option<String>, on: bool, theme: &Theme) -> Div {
    let secondary = theme.text_secondary();
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(38.0))
                .rounded_full()
                .bg(if on { theme.primary() } else { theme.block() })
                .child(icons::icon_fill(
                    glyph,
                    19.0,
                    if on { theme.on_primary() } else { secondary },
                    1.0,
                    theme.block(),
                )),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .flex_col()
                .justify_center()
                .child(ui::line(title, AppTextStyle::Subheadline, true, theme.text()))
                .children(subtitle.map(|value| ui::line(value, AppTextStyle::Caption1, false, secondary))),
        )
        .child(ui::switch(theme, on))
}

/// `IntranetIpCard` — the LAN address and the allow-LAN switch.
fn intranet_card(shell: &AppShell, density: Density, cx: &mut Context<AppShell>) -> AnyElement {
    let theme = shell.theme;
    let mobile = !density.is_desktop();
    let ip = shell.snapshot.local_ip.clone();
    let allow = shell.snapshot.allow_lan;
    let port = shell.snapshot.mixed_port;
    let address = if ip.is_empty() {
        "无网络".to_string()
    } else if allow {
        format!("{ip}:{port}")
    } else {
        ip
    };
    let (style, top) = match density {
        Density::Standard => (AppTextStyle::Title2, 10.0),
        Density::Compact => (AppTextStyle::Title2, 8.0),
        Density::Mobile => (AppTextStyle::Title1, 12.0),
    };
    let color = if address == "无网络" { theme.text_secondary() } else { theme.text() };
    let copy = ui::icon_button("ip-copy", icons::COPY, theme.text_secondary(), theme.sidebar_hover(), (32.0, 18.0), cx, |_, cx| cx.notify());
    let stack = inset(density)
        .child(header(icons::DEVICES, "内网 IP", &theme, vec![copy.into_any_element()]))
        .child(ui::gap_h(top))
        .child(figure(address, style, color));
    let stack = if mobile {
        stack.child(ui::gap_h(14.0))
    } else {
        stack.child(ui::spacer())
    };
    // Meow's live config has no allow-lan knob; report what the config runs.
    let subtitle = if allow { format!("端口 {port}") } else { "未开放".to_string() };
    let row = switch_row(icons::WIFI, "允许局域网", Some(subtitle), allow, &theme);
    card(density, &theme).child(stack.child(row)).into_any_element()
}

/// `UsageTodayCard` — today's total with a small seven-day bar sparkline.
fn usage_today_card(shell: &AppShell, density: Density, cx: &mut Context<AppShell>) -> AnyElement {
    let theme = shell.theme;
    let d = theme.dashboard();
    let days = &shell.snapshot.ledger.days;
    let today = days.last().map(|day| day.total()).unwrap_or(0);
    let (value, unit) = dashboard_traffic(today as f64);
    let open = ui::icon_button("usage-open", icons::CHEVRON_FORWARD, theme.text_secondary(), theme.sidebar_hover(), (32.0, 18.0), cx, |view, cx| {
        view.navigate(Page::Usage, cx);
    });
    let bars = days.iter().rev().take(7).collect::<Vec<_>>();
    let peak = bars.iter().map(|day| day.total()).fold(1u64, u64::max) as f32;
    let spark = bars.iter().rev().map(|day| {
        let share = (day.total() as f32 / peak).clamp(0.0, 1.0);
        div()
            .flex_1()
            .min_w(px(0.0))
            .h_full()
            .flex()
            .items_end()
            .child(
                div()
                    .w_full()
                    .h(relative(share.max(0.03)))
                    .rounded_t(px(3.0))
                    .bg(theme.primary()),
            )
    });
    let head = header(icons::DATA_USAGE, "流量使用", &theme, vec![open.into_any_element()]);
    let figure_row = div()
        .flex()
        .flex_row()
        .items_baseline()
        .gap(px(6.0))
        .child(figure(value, AppTextStyle::Title2, theme.text()))
        .child(ui::text(format!(" {unit}"), AppTextStyle::Footnote, true, theme.text_secondary()))
        .child(
            div()
                .flex_none()
                .px(px(7.0))
                .py(px(2.0))
                .rounded_full()
                .bg(d.tone)
                .child(ui::text("今日", AppTextStyle::Caption2, true, theme.text_secondary())),
        );
    let body = inset(density)
        .gap(px(12.0))
        .child(head)
        .child(figure_row)
        .child(div().flex_1().min_h(px(0.0)).flex().flex_row().items_end().gap(px(6.0)).children(spark));
    card(density, &theme).child(body).into_any_element()
}

/// `ProfilesCard` — the profile in use.
fn profiles_card(shell: &AppShell, density: Density, cx: &mut Context<AppShell>) -> AnyElement {
    let theme = shell.theme;
    let mobile = !density.is_desktop();
    let compact = density.is_compact();
    let name_style = if mobile || !compact { AppTextStyle::Headline } else { AppTextStyle::Callout };
    let profile = shell.snapshot.subscriptions.first();
    let name = profile.map(|s| s.name.clone()).unwrap_or_else(|| "添加配置".to_string());
    let open = ui::icon_button("profile-open", icons::CHEVRON_FORWARD, theme.text_secondary(), theme.sidebar_hover(), (32.0, 18.0), cx, |view, cx| {
        view.navigate(Page::Profiles, cx);
    });
    let stack = inset(density)
        .child(header(icons::PROFILES, "配置", &theme, vec![open.into_any_element()]))
        .child(ui::gap_h(10.0))
        .child(ui::line(name, name_style, true, theme.text()))
        .children(profile.map(|_| ui::line("远程", AppTextStyle::Caption1, false, theme.text_secondary())));
    let stack = if mobile { stack } else { stack.child(ui::spacer()) };
    card(density, &theme).child(stack).into_any_element()
}

/// `ServiceStatusCard` — the kernel and what it is doing.
fn service_card(shell: &AppShell, density: Density, _cx: &mut Context<AppShell>) -> AnyElement {
    let theme = shell.theme;
    let d = theme.dashboard();
    let snap = &shell.snapshot;
    let running = snap.connected;
    let (chip_bg, chip_fg) = Tone::from(running).colors(&d, &theme);
    let version = if snap.version.is_empty() { "—".to_string() } else { snap.version.clone() };
    let rows: Vec<(&str, String)> = vec![
        ("内核", version),
        ("规则", format!("{} 条", snap.rules)),
        ("日志级别", if snap.log_level.is_empty() { "—".to_string() } else { snap.log_level.clone() }),
    ];
    let list = div().flex().flex_col().gap(px(6.0)).children(rows.into_iter().map(|(name, value)| {
        div()
            .flex()
            .flex_row()
            .items_center()
            .child(ui::line(name, AppTextStyle::Caption1, false, theme.text_secondary()))
            .child(ui::spacer())
            .child(ui::line(value, AppTextStyle::Subheadline, true, theme.text()))
    }));
    let stack = inset(density)
        .child(header(
            icons::CPU,
            "服务",
            &theme,
            vec![ui::chip(if running { "已连接" } else { "未连接" }, chip_bg, chip_fg, running, false).into_any_element()],
        ))
        .child(ui::gap_h(10.0))
        .child(list);
    let stack = if density.is_desktop() { stack.child(ui::spacer()) } else { stack };
    card(density, &theme).child(stack).into_any_element()
}

/// `MemoryInfo` — what the kernel holds.
fn memory_card(shell: &AppShell, density: Density, _cx: &mut Context<AppShell>) -> AnyElement {
    let theme = shell.theme;
    let rss = shell.snapshot.memory;
    let (value, unit) = if rss == 0 { ("—".to_string(), "") } else { traffic(rss as f64) };
    let style = if density == Density::Standard { AppTextStyle::LargeTitle } else { AppTextStyle::Title1 };
    let stack = inset(density)
        .child(header(icons::MEMORY, "内存", &theme, Vec::new()))
        .child(ui::spacer())
        .child(
            div()
                .flex()
                .flex_row()
                .items_baseline()
                .child(figure(value, style, theme.text()))
                .child(ui::text(format!(" {unit}"), AppTextStyle::Subheadline, true, theme.text_secondary())),
        )
        .child(ui::gap_h(2.0))
        .child(ui::line("内核占用", AppTextStyle::Caption1, false, theme.text_secondary()));
    card(density, &theme).child(stack).into_any_element()
}

/// `ConnectionStatsCard` — what is open right now.
fn stats_card(shell: &AppShell, density: Density) -> AnyElement {
    let theme = shell.theme;
    let d = theme.dashboard();
    let snap = &shell.snapshot;
    let style = if density.is_compact() { AppTextStyle::LargeTitle } else { AppTextStyle::Display };
    let (tcp, udp) = (snap.tcp_count(), snap.udp_count());
    let count = div()
        .flex()
        .flex_row()
        .items_center()
        .child(figure(format!("{}", snap.connections.len()), style, theme.text()))
        .child(ui::line("个连接", AppTextStyle::Subheadline, true, theme.text_secondary()))
        .child(ui::spacer())
        .child(
            div()
                .flex()
                .flex_row()
                .gap(px(4.0))
                .child(ui::chip(format!("TCP {tcp}"), d.tone, theme.text_secondary(), false, false))
                .child(ui::chip(format!("UDP {udp}"), d.tone, theme.text_secondary(), false, false)),
        );
    let stack = inset(density)
        .child(header(icons::REQUESTS, "连接", &theme, Vec::new()))
        .child(ui::spacer())
        .child(count)
        .child(ui::spacer());
    card(density, &theme).child(stack).into_any_element()
}

/// `ProxyGroupsSummaryCard` — how many groups, and their marks in a stack.
fn groups_summary(shell: &AppShell, density: Density) -> AnyElement {
    let theme = shell.theme;
    let d = theme.dashboard();
    let groups = &shell.snapshot.groups;
    let style = if density.is_compact() { AppTextStyle::LargeTitle } else { AppTextStyle::Display };
    let icon = if density.is_compact() { 34.0 } else { 40.0 };
    let shown = groups.len().min(4);
    let rest = groups.len().saturating_sub(shown);
    let mut stack = div().flex().flex_row().items_center();
    for group in groups.iter().take(shown) {
        let mark: String = group.name.chars().next().map(String::from).unwrap_or_default();
        stack = stack.child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(icon))
                .mr(px(-8.0))
                .rounded(px(theme::dash_corner::BADGE))
                .bg(d.tone2)
                .child(ui::text(mark, AppTextStyle::Caption1, true, theme.text_secondary())),
        );
    }
    if rest > 0 {
        stack = stack.child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(icon))
                .rounded(px(theme::dash_corner::BADGE))
                .bg(d.tone)
                .child(ui::text(format!("+{rest}"), AppTextStyle::Caption1, true, theme.text_secondary())),
        );
    }
    let count = div()
        .flex()
        .flex_row()
        .items_center()
        .child(figure(format!("{}", groups.len()), style, theme.text()))
        .child(ui::line(" 个组", AppTextStyle::Subheadline, true, theme.text_secondary()))
        .child(ui::spacer())
        .child(stack);
    let stack = inset(density)
        .child(header(icons::NODE_GROUP, "代理组", &theme, Vec::new()))
        .child(ui::spacer())
        .child(count)
        .child(ui::spacer());
    card(density, &theme).child(stack).into_any_element()
}

/// `ConnectionsTableCard` — the live connections, newest first.
fn connections_table(shell: &AppShell, density: Density) -> AnyElement {
    let theme = shell.theme;
    let d = theme.dashboard();
    let snap = &shell.snapshot;
    let row_height = if density.is_compact() { 32.0 } else { 34.0 };
    let inset_cell = 8.0;
    let secondary = theme.text_secondary();
    let mut rows: Vec<_> = snap.connections.iter().collect();
    rows.sort_by(|a, b| b.start.cmp(&a.start));
    rows.truncate(32);
    let columns: [(&str, f32); 4] = [("主机", 0.0), ("规则", 120.0), ("链路", 160.0), ("流量", 120.0)];
    let head = div().flex().flex_row().items_center().h(px(32.0)).children(columns.iter().map(|(name, width)| {
        let cell = div().flex().items_center().h_full().px(px(inset_cell)).child(ui::line(name.to_string(), AppTextStyle::Footnote, true, secondary));
        if *width == 0.0 {
            cell.flex_1().min_w(px(0.0))
        } else {
            cell.flex_none().w(px(*width))
        }
    }));
    let list = div().flex().flex_col().children(rows.into_iter().map(|connection| {
        let chain = connection.chains.first().cloned().unwrap_or_default();
        div()
            .flex()
            .flex_row()
            .items_center()
            .h(px(row_height))
            .child(div().flex_1().min_w(px(0.0)).flex().items_center().px(px(inset_cell)).child(ui::line(connection.host.clone(), AppTextStyle::Subheadline, false, theme.text())))
            .child(div().flex_none().w(px(120.0)).flex().items_center().px(px(inset_cell)).child(ui::line(connection.rule.clone(), AppTextStyle::Caption1, false, secondary)))
            .child(div().flex_none().w(px(160.0)).flex().items_center().px(px(inset_cell)).child(ui::line(chain, AppTextStyle::Caption1, false, secondary)))
            .child(div().flex_none().w(px(120.0)).flex().items_center().px(px(inset_cell)).child(ui::line(dashboard_traffic(connection.total() as f64), AppTextStyle::Caption1, false, secondary)))
    }));
    let count = ui::chip(format!("{}", snap.connections.len()), d.tone, secondary, false, false).into_any_element();
    let stack = inset(density)
        .pb(px(0.0))
        .child(header(icons::REQUESTS, "连接", &theme, vec![count]))
        .child(ui::gap_h(12.0))
        .child(head)
        .child(list);
    card(density, &theme).child(stack).into_any_element()
}

/// `ProxyGroupsCard` — a tile per group: its mark, name and selection.
fn groups_card(shell: &AppShell, density: Density, cx: &mut Context<AppShell>) -> AnyElement {
    let theme = shell.theme;
    let d = theme.dashboard();
    let (tile_height, tile_gap) = if density.is_compact() { (52.0, 6.0) } else { (60.0, 8.0) };
    let icon = tile_height - 20.0;
    let secondary = theme.text_secondary();
    let groups = &shell.snapshot.groups;
    let count = ui::chip(format!("{}", groups.len()), d.tone, secondary, false, false).into_any_element();
    let mut grid = div().flex().flex_col().gap(px(tile_gap));
    for (pair_index, pair) in groups.chunks(2).enumerate() {
        let mut row = div().flex().flex_row().gap(px(tile_gap)).h(px(tile_height));
        for (offset, group) in pair.iter().enumerate() {
            let index = pair_index * 2 + offset;
            let (name, now) = (group.name.clone(), group.now.clone().unwrap_or_else(|| "—".to_string()));
            let mark: String = name.chars().next().map(String::from).unwrap_or_default();
            let chosen = name.clone();
            row = row.child(
                div()
                    .id(("group-tile", index))
                    .flex_1()
                    .min_w(px(0.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(12.0))
                    .pl(px(10.0))
                    .pr(px(14.0))
                    .rounded(px(theme::dash_corner::BLOCK))
                    .bg(d.tone)
                    .cursor_pointer()
                    .on_click(cx.listener(move |view, _event, _window, cx| {
                        if let Some(index) = view.snapshot.groups.iter().position(|group| group.name == chosen) {
                            view.selected_group = index;
                        }
                        view.navigate(Page::Proxies, cx);
                    }))
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(icon))
                            .rounded(px(theme::dash_corner::BLOCK - 10.0))
                            .bg(d.tone2)
                            .child(ui::text(mark, AppTextStyle::Caption1, true, secondary)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .flex()
                            .flex_col()
                            .justify_center()
                            .child(ui::line(name, AppTextStyle::Subheadline, true, theme.text()))
                            .child(ui::line(now, AppTextStyle::Caption1, false, secondary)),
                    ),
            );
        }
        if pair.len() == 1 {
            row = row.child(div().flex_1().min_w(px(0.0)));
        }
        grid = grid.child(row);
    }
    let stack = inset(density)
        .pb(px(0.0))
        .child(header(icons::NODE_GROUP, "代理组", &theme, vec![count]))
        .child(ui::gap_h(12.0))
        .child(div().flex_1().min_h(px(0.0)).overflow_hidden().child(grid));
    card(density, &theme).child(stack).into_any_element()
}
