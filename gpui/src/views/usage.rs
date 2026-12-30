//! Usage — port of `lib/views/usage/*`: the period control, the summary
//! with its ring, the bars of the trend (a bar a day, week or month) and
//! the ranking of hosts, laid out from `/traffic/ledger`.

use gpui::prelude::FluentBuilder as _;
use gpui::{
    div, canvas, point, px, relative, AnyElement, App, Bounds, Context, Div, InteractiveElement, IntoElement, ParentElement,
    PathBuilder, Pixels, StatefulInteractiveElement, Styled, Window,
};

use crate::app::{AppShell, Frame, UsagePeriod};
use crate::icons;
use crate::meow::convert::traffic;
use crate::meow::snapshot::{Rank, Snapshot};
use crate::theme::{self, AppTextStyle, DashboardColors, Theme};
use crate::ui;


/// How many bars each period shows.
fn count(period: UsagePeriod) -> usize {
    match period {
        UsagePeriod::Day => 7,
        UsagePeriod::Week => 7,
        UsagePeriod::Month => 12,
    }
}

/// The samples of a period, oldest first, from the ledger's days.
fn samples(snap: &Snapshot, period: UsagePeriod, offset: usize) -> Vec<Rank> {
    let days = &snap.ledger.days;
    let buckets: Vec<Vec<&Rank>> = match period {
        UsagePeriod::Day => days.rchunks(1).map(|chunk| chunk.iter().collect()).collect(),
        UsagePeriod::Week => days.rchunks(7).map(|chunk| chunk.iter().collect()).collect(),
        UsagePeriod::Month => {
            let mut buckets: Vec<Vec<&Rank>> = Vec::new();
            for day in days.iter().rev() {
                let key = day.name.chars().take(7).collect::<String>();
                match buckets.first_mut() {
                    Some(head) if head[0].name.chars().take(7).collect::<String>() == key => head.push(day),
                    _ => buckets.push(vec![day]),
                }
            }
            buckets
        }
    };
    buckets
        .into_iter()
        .skip(offset)
        .take(count(period))
        .map(|bucket| {
            let mut total = Rank { name: bucket[0].name.clone(), up: 0, down: 0 };
            for day in &bucket {
                total.up += day.up;
                total.down += day.down;
            }
            total
        })
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect()
}

/// A sample's short name under its bar.
fn label(period: UsagePeriod, name: &str) -> String {
    match period {
        UsagePeriod::Month => name.chars().take(7).collect(),
        _ => name.chars().skip(5).take(5).collect(),
    }
}

pub fn render(shell: &AppShell, frame: &Frame, cx: &mut Context<AppShell>) -> AnyElement {
    let theme = shell.theme;
    let (margin, _) = theme::list_insets(frame.width);
    let period = shell.usage_period;
    let wide = frame.width >= theme::USAGE_TWO_COLUMN_WIDTH;
    let bars = samples(&shell.snapshot, period, shell.usage_offset);
    let segments = vec![
        ui::Segment::new("日", None),
        ui::Segment::new("周", None),
        ui::Segment::new("月", None),
    ];
    let period_index = period.index();
    let offset = shell.usage_offset;
    let control = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .pb(px(12.0))
        .child(ui::segmented(
            "usage-period",
            &segments,
            period_index,
            36.0,
            &theme,
            cx,
            |view, index, cx| {
                view.usage_period = UsagePeriod::from_index(index);
                view.usage_offset = 0;
                view.usage_selected = None;
                cx.notify();
            },
        ))
        .child(ui::spacer())
        .child(ui::icon_button(
            "usage-newer",
            icons::CHEVRON_FORWARD,
            if offset > 0 { theme.text() } else { theme.outline() },
            theme.sidebar_hover(),
            theme::BUTTON_COMPACT,
            cx,
            |view, cx| {
                view.usage_offset = view.usage_offset.saturating_sub(1);
                view.usage_selected = None;
                cx.notify();
            },
        ))
        .child(ui::icon_button(
            "usage-older",
            icons::CHEVRON_BACK,
            theme.text(),
            theme.sidebar_hover(),
            theme::BUTTON_COMPACT,
            cx,
            |view, cx| {
                view.usage_offset = (view.usage_offset + 1).min(52);
                view.usage_selected = None;
                cx.notify();
            },
        ))
        .child(ui::segmented(
            "usage-dimension",
            &[
                ui::Segment::new("主机", None),
                ui::Segment::new("策略", None),
                ui::Segment::new("接口", None),
            ],
            shell.usage_dimension,
            36.0,
            &theme,
            cx,
            |view, index, cx| {
                view.usage_dimension = index;
                cx.notify();
            },
        ));
    let summary = summary_card(shell, &bars, &theme);
    let trend = trend_card(shell, &bars, wide, &theme, cx);
    let ranking = ranking_card(shell, &theme, shell.usage_dimension);
    let body: Div = if wide {
        div()
            .flex()
            .flex_row()
            .items_start()
            .gap(px(theme::card_spacing(frame.mode)))
            .child(div().flex_1().min_w(px(0.0)).flex().flex_col().gap(px(theme::card_spacing(frame.mode))).child(summary).child(trend))
            .child(div().flex_none().w(px(theme::USAGE_SIDE_WIDTH)).child(ranking))
    } else {
        div()
            .flex()
            .flex_col()
            .gap(px(theme::card_spacing(frame.mode)))
            .child(summary)
            .child(trend)
            .child(ranking)
    };
    ui::scroll("usage-scroll", &shell.scroll)
        .child(
            div()
                .flex()
                .flex_col()
                .w_full()
                .pl(px(margin))
                .pr(px(margin))
                .pt(px(12.0))
                .pb(px(24.0))
                .child(control)
                .child(body),
        )
        .into_any_element()
}

/// A card of the usage page.
fn card(theme: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .w_full()
        .min_w(px(0.0))
        .rounded(px(theme::corner::MD))
        .bg(theme.card())
        .border_1()
        .border_color(theme.outline_variant())
        .p(px(theme::USAGE_BLOCK_SPACING + 6.0))
}

/// A card's title row: its name in a footnote, then what trails.
fn head(title: &str, theme: &Theme, trailing: Vec<AnyElement>) -> Div {
    let secondary = theme.text_secondary();
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .child(ui::line(title.to_string(), AppTextStyle::Footnote, true, secondary))
        .child(ui::spacer())
        .children(trailing)
}

/// The figures of what was moved: upload, download, total.
fn totals(bars: &[Rank]) -> (u64, u64) {
    bars.iter().fold((0u64, 0u64), |(up, down), bar| (up + bar.up, down + bar.down))
}

fn summary_card(shell: &AppShell, bars: &[Rank], theme: &Theme) -> AnyElement {
    let d = theme.dashboard();
    let (up, down) = if let Some(index) = shell.usage_selected {
        bars.get(index).map(|bar| (bar.up, bar.down)).unwrap_or((0, 0))
    } else {
        totals(bars)
    };
    let (up_value, up_unit) = traffic(up as f64);
    let (down_value, down_unit) = traffic(down as f64);
    let (sum_value, sum_unit) = traffic((up + down) as f64);
    let secondary = theme.text_secondary();
    let figure = |name: &str, value: String, unit: &str, ink: gpui::Hsla, theme: &Theme| {
        div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(div().flex().flex_row().items_center().gap(px(6.0)).child(div().flex_none().size(px(8.0)).rounded_full().bg(ink)).child(ui::line(name.to_string(), AppTextStyle::Caption1, false, secondary)))
            .child(div().flex().flex_row().items_baseline().child(ui::line(value, AppTextStyle::Title1, true, theme.text())).child(ui::text(format!(" {unit}"), AppTextStyle::Subheadline, true, secondary)))
    };
    card(theme)
        .child(head("总计", theme, Vec::new()))
        .child(ui::gap_h(14.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(20.0))
                .child(ring(theme::USAGE_RING_SIZE, 8.0, &d, up as f64, down as f64))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .flex()
                        .flex_row()
                        .gap(px(20.0))
                        .child(div().flex_1().min_w(px(0.0)).flex().flex_col().gap(px(10.0)).child(figure("上传", up_value, up_unit, d.series2, theme)).child(figure("下载", down_value, down_unit, theme.primary(), theme)))
                        .child(div().flex_1().min_w(px(0.0)).flex().flex_col().justify_center().child(figure("合计", sum_value, sum_unit, secondary, theme))),
                ),
        )
        .into_any_element()
}

/// The ring of the upload share: track, then download, then upload.
fn ring(size: f32, thickness: f32, d: &DashboardColors, up: f64, down: f64) -> impl IntoElement {
    let track = d.tone2;
    let download = d.series2;
    let upload = d.thumb;
    canvas(
        |_bounds: Bounds<Pixels>, _window: &mut Window, _cx: &mut App| (),
        move |bounds: Bounds<Pixels>, (): (), window: &mut Window, _cx: &mut App| {
            let center_x = f32::from(bounds.origin.x) + size / 2.0;
            let center_y = f32::from(bounds.origin.y) + size / 2.0;
            let radius = size / 2.0 - thickness / 2.0;
            let total = up + down;
            let share = if total > 0.0 { (up / total) as f32 } else { 0.0 };
            arc(window, center_x, center_y, radius, thickness, 0.0, 1.0, track);
            arc(window, center_x, center_y, radius, thickness, 0.0, 1.0 - share, download);
            arc(window, center_x, center_y, radius, thickness, 1.0 - share, 1.0, upload);
        },
    )
    .flex_none()
    .size(px(size))
}

/// A stroke along a share of a circle, from twelve o'clock, clockwise.
fn arc(window: &mut Window, cx: f32, cy: f32, radius: f32, thickness: f32, from: f32, to: f32, color: gpui::Hsla) {
    if to <= from {
        return;
    }
    let mut path = PathBuilder::stroke(px(thickness));
    let steps = ((to - from) * 72.0).ceil().max(1.0) as usize;
    for step in 0..=steps {
        let angle = (from + (to - from) * step as f32 / steps as f32) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
        let at = point(px(cx + angle.cos() * radius), px(cy + angle.sin() * radius));
        if step == 0 {
            path.move_to(at);
        } else {
            path.line_to(at);
        }
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

/// `UsageBars` — a bar a sample, download under upload, clickable.
fn trend_card(shell: &AppShell, bars: &[Rank], wide: bool, theme: &Theme, cx: &mut Context<AppShell>) -> AnyElement {
    let d = theme.dashboard();
    let secondary = theme.text_secondary();
    let peak = bars.iter().map(Rank::total).fold(1u64, u64::max) as f32;
    let height = if wide { theme::USAGE_BARS_HEIGHT.1 } else { theme::USAGE_BARS_HEIGHT.0 };
    let (tight, roomy) = theme::USAGE_BAR_SPACING;
    let gap = if wide { roomy.1 } else { tight.1 };
    let bar_width = if wide { theme::USAGE_BAR_MAX_WIDTH.1 } else { theme::USAGE_BAR_MAX_WIDTH.0 };
    let legend = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .child(legend_item("上传", d.thumb, secondary))
        .child(legend_item("下载", d.series2, secondary));
    let mut row = div().flex().flex_row().items_end().justify_center().gap(px(gap)).h(px(height)).w_full();
    for (index, bar) in bars.iter().enumerate() {
        let chosen = shell.usage_selected.map_or(true, |selected| selected == index);
        let alpha = if chosen { 1.0 } else { theme::USAGE_BAR_DIM_ALPHA };
        let up_height = ((bar.up as f32 / peak) * height).max(if bar.up > 0 { theme::USAGE_BAR_MIN_HEIGHT } else { 0.0 });
        let down_height = ((bar.down as f32 / peak) * height).max(if bar.down > 0 { theme::USAGE_BAR_MIN_HEIGHT } else { 0.0 });
        row = row.child(
            div()
                .id(("usage-bar", index))
                .flex()
                .flex_none()
                .flex_col()
                .justify_end()
                .w(px(bar_width))
                .h_full()
                .gap(px(2.0))
                .cursor_pointer()
                .on_click(cx.listener(move |view, _event, _window, cx| {
                    view.usage_selected = if view.usage_selected == Some(index) { None } else { Some(index) };
                    cx.notify();
                }))
                .child(div().flex_none().w_full().h(px(up_height)).rounded_t(px(3.0)).bg(d.thumb.opacity(alpha)))
                .child(div().flex_none().w_full().h(px(down_height)).rounded_b(px(3.0)).bg(d.series2.opacity(alpha))),
        );
    }
    let (first, last) = (bars.first().map(|bar| label(shell.usage_period, &bar.name)), bars.last().map(|bar| label(shell.usage_period, &bar.name)));
    card(theme)
        .child(head("趋势", theme, vec![legend.into_any_element()]))
        .child(ui::gap_h(14.0))
        .child(row)
        .child(ui::gap_h(8.0))
        .child(
            div()
                .flex()
                .flex_row()
                .child(ui::line(first.unwrap_or_default(), AppTextStyle::Caption1, false, secondary))
                .child(ui::spacer())
                .child(ui::line(last.unwrap_or_default(), AppTextStyle::Caption1, false, secondary)),
        )
        .into_any_element()
}

fn legend_item(name: &str, ink: gpui::Hsla, secondary: gpui::Hsla) -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .child(div().flex_none().size(px(8.0)).rounded_full().bg(ink))
        .child(ui::line(name.to_string(), AppTextStyle::Caption1, false, secondary))
}

/// `UsageRank` — the hosts that moved the most, each with its share.
fn ranking_card(shell: &AppShell, theme: &Theme, dimension: usize) -> AnyElement {
    let d = theme.dashboard();
    let secondary = theme.text_secondary();
    let rows = match dimension {
        1 => &shell.snapshot.ledger.policies,
        2 => &shell.snapshot.ledger.interfaces,
        _ => &shell.snapshot.ledger.hosts,
    };
    let title = match dimension {
        1 => "策略排行",
        2 => "接口排行",
        _ => "主机排行",
    };
    let mut ranked: Vec<&Rank> = rows.iter().collect();
    ranked.sort_by(|a, b| b.total().cmp(&a.total()));
    ranked.truncate(12);
    let peak = ranked.first().map(|host| host.total()).unwrap_or(1).max(1) as f32;
    let list = div().flex().flex_col().children(ranked.into_iter().enumerate().map(|(index, host)| {
        let share = (host.total() as f32 / peak).clamp(0.0, 1.0);
        let (value, unit) = traffic(host.total() as f64);
        div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .py(px(theme::USAGE_RANK_VERTICAL_PADDING))
            .when(index > 0, |this| this.border_t_1().border_color(theme.divider()))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .child(div().flex_1().min_w(px(0.0)).child(ui::line(host.name.clone(), AppTextStyle::Subheadline, false, theme.text())))
                    .child(ui::line(format!("{value} {unit}"), AppTextStyle::Caption1, true, secondary)),
            )
            .child(div().flex().w_full().h(px(theme::USAGE_RANK_BAR_HEIGHT)).rounded_full().bg(d.tone2).child(div().flex_none().h_full().rounded_full().bg(theme.primary()).w(relative(share))))
    }));
    card(theme)
        .child(head(title, theme, Vec::new()))
        .child(ui::gap_h(2.0))
        .child(list)
        .into_any_element()
}
