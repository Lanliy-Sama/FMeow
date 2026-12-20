<jury_angle>0.60</jury_angle>//! Usage view — port of `lib/views/usage/usage.dart`: a day/week/month
//! segmented control, a bar summary over the ledger, and per-dimension
//! rankings (app / domain / node) with the 4-tall proportional bars.
//! Data source: meow's `GET /traffic/ledger` (62-day retention), standing
//! in for FMeow's drift usage DB.

use std::collections::HashMap;

use gpui::{
    div, px, relative, App, AppContext, Entity, IntoElement, ParentElement, Render, Styled,
};

use crate::meow::models::LedgerRow;
use crate::theme::{
    card_spacing, dashboard_traffic, view_mode, USAGE_BAR_MAX_WIDTH, USAGE_BAR_MIN_HEIGHT,
    USAGE_PERIODS_WIDTH, USAGE_TWO_COLUMN_WIDTH,
};

/// `UsageDimension` — ledger `by=` values; `app` maps to `interface`, the
/// closest per-process breakdown meow's ledger exposes.
#[derive(Clone, Copy, PartialEq)]
pub enum Dimension {
    App,
    Domain,
    Node,
}

impl Dimension {
    pub fn ledger_by(self) -> &'static str {
        match self {
            Dimension::App => "interface",
            Dimension::Domain => "host",
            Dimension::Node => "policy",
        }
    }

    /// `usageDimensionTitle`
    pub fn title(self) -> &'static str {
        match self {
            Dimension::App => "应用",
            Dimension::Domain => "域名",
            Dimension::Node => "节点",
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Period {
    Day,
    Week,
    Month,
}

impl Period {
    pub fn title(self) -> &'static str {
        match self {
            Period::Day => "日",
            Period::Week => "周",
            Period::Month => "月",
        }
    }
}

/// One ranking row: name, total, and its share of the largest row.
pub struct RankRow {
    pub name: String,
    pub up: u64,
    pub down: u64,
}

impl RankRow {
    pub fn total(&self) -> u64 {
        self.up + self.down
    }
}

/// Aggregate ledger rows by the grouping meow returns them under, ranking by
/// `usageLargest` semantics — total up+down, largest first.
pub fn rank(rows: &[LedgerRow]) -> Vec<RankRow> {
    let mut totals: HashMap<String, (u64, u64)> = HashMap::new();
    for row in rows {
        let entry = totals.entry(row.name.clone()).or_insert((0, 0));
        entry.0 += row.up;
        entry.1 += row.down;
    }
    let mut ranked: Vec<RankRow> = totals
        .into_iter()
        .filter(|(name, _)| !name.is_empty())
        .map(|(name, (up, down))| RankRow { name, up, down })
        .collect();
    ranked.sort_by(|a, b| b.total().cmp(&a.total()));
    ranked
}

pub fn largest(rows: &[RankRow]) -> u64 {
    rows.iter().map(RankRow::total).max().unwrap_or(1).max(1)
}

pub struct UsageView {
    pub period: Period,
    pub offset: usize,
    /// Bars across the range, oldest first — day buckets of the ledger.
    pub bars: Vec<LedgerRow>,
    /// Top rows per dimension, aligned with `Dimension`.
    pub top_app: Vec<RankRow>,
    pub top_domain: Vec<RankRow>,
    pub top_node: Vec<RankRow>,
    /// Selected bar index, `None` shows the whole range.
    pub selected: Option<usize>,
}

pub fn usage_view(cx: &mut App) -> Entity<UsageView> {
    cx.new(|_| UsageView {
        period: Period::Day,
        offset: 0,
        bars: Vec::new(),
        top_app: Vec::new(),
        top_domain: Vec::new(),
        top_node: Vec::new(),
        selected: None,
    })
}

/// One ranking section — the `_Ranking` rows with proportional bars.
fn ranking(rows: &[RankRow], title: &'static str) -> gpui::AnyElement {
    if rows.is_empty() {
        return div().into_any_element();
    }
    let max = largest(rows);
    div()
        .flex()
        .flex_col()
        .child(div().child(title))
        .children(rows.iter().map(|row| {
            let fill = (row.total() as f64 / max as f64).clamp(0.02, 1.0) as f32;
            div()
                .flex()
                .flex_col()
                .py(px(crate::theme::USAGE_RANK_VERTICAL_PADDING))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .child(div().flex_1().child(row.name.clone()))
                        .child(div().child(dashboard_traffic(row.total() as f64))),
                )
                .child(
                    div()
                        .h(px(crate::theme::USAGE_RANK_BAR_HEIGHT))
                        .child(div().w(relative(fill))),
                )
        }))
        .into_any_element()
}

/// `UsageBars` — stacked proxy/direct columns, capped width, dimmed when
/// another bar is selected, 3 px floor for any traffic-bearing bar.
fn bars(rows: &[LedgerRow], selected: Option<usize>, wide: bool) -> gpui::AnyElement {
    let peak = rows.iter().map(LedgerRow::total).max().unwrap_or(1).max(1);
    let max_width = if wide {
        USAGE_BAR_MAX_WIDTH.1
    } else {
        USAGE_BAR_MAX_WIDTH.0
    };
    div()
        .flex()
        .flex_row()
        .items_end()
        .children(rows.iter().enumerate().map(|(index, row)| {
            let alpha = if selected.is_none_or(|sel| sel == index) {
                1.0
            } else {
                crate::theme::USAGE_BAR_DIM_ALPHA
            };
            let height = if row.total() == 0 {
                0.0
            } else {
                (row.total() as f32 / peak as f32 * 100.0).max(USAGE_BAR_MIN_HEIGHT)
            };
            let proxy_share = if row.up == 0 {
                0.0
            } else {
                (row.up as f64 / row.total() as f64).min(1.0) as f32
            };
            div()
                .flex_1()
                .flex()
                .flex_col()
                .items_end()
                .max_w(px(max_width))
                .child(
                    div()
                        .w_full()
                        .h(px(height))
                        .opacity(alpha)
                        .flex()
                        .flex_col()
                        .child(div().w_full().flex_basis(px((1.0 - proxy_share) * height)))
                        .child(div().w_full().flex_basis(px(proxy_share * height))),
                )
        }))
        .into_any_element()
}

impl Render for UsageView {
    fn render(
        &mut self,
        window: &mut gpui::Window,
        _cx: &mut gpui::Context<Self>,
    ) -> impl IntoElement {
        let width: f32 = window.viewport_size().width.into();
        let wide = width >= USAGE_TWO_COLUMN_WIDTH;
        let spacing = card_spacing(view_mode(width));
        let scope = div()
            .flex()
            .flex_col()
            .gap(px(spacing))
            // Segmented control: fixed width on desktop layouts.
            .child(
                div()
                    .flex()
                    .flex_row()
                    .when(wide, |this| this.w(px(USAGE_PERIODS_WIDTH)))
                    .children(
                        [Period::Day, Period::Week, Period::Month]
                            .iter()
                            .map(|period| div().flex_1().child(period.title())),
                    ),
            )
            .child(bars(&self.bars, self.selected, wide))
            .child(ranking(&self.top_app, Dimension::App.title()))
            .child(ranking(&self.top_domain, Dimension::Domain.title()))
            .child(ranking(&self.top_node, Dimension::Node.title()));
        if wide {
            div().flex().flex_row().gap(px(16.0)).child(scope)
        } else {
            scope
        }
    }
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
