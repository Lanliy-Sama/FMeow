<jury_angle>0.60</jury_angle>//! Proxies view — port of `lib/views/proxies/` (the group/proxy grid). The
//! column math is `getProxiesColumns` from lib/common/layout.dart; delay
//! colors come from lib/ui/delay_color.dart's thresholds.

use gpui::{div, px, App, AppContext, Entity, IntoElement, ParentElement, Render, Styled};

use crate::meow::convert::{delay_tone, DelayTone};
use crate::theme::{
    proxies_columns, GROUP_STRIP_INSET, GROUP_TAB_PADDING, GROUP_TAB_SPACING, PROXY_GRID_SPACING,
    PROXY_HEADER_INSET, ProxiesLayout,
};

pub struct ProxiesView {
    pub layout: ProxiesLayout,
    /// Group chip strip, `GroupTabs`: one selected group; its chips scroll
    /// with 16 inset / 8 spacing / 16 padding from `group_tabs.dart`.
    pub groups: Vec<GroupTab>,
    pub selected_group: usize,
    /// The selected group's member cards, from `member_cards`.
    pub members: Vec<ProxyCard>,
    /// `delayTestGuardDuration`: a group tested within the guard window
    /// re-uses its readings instead of re-probing.
    pub last_group_test: std::collections::HashMap<String, std::time::Instant>,
}

/// Whether `group_delay` may re-probe now — the 30 s guard from
/// `constant.dart`.
pub fn group_test_allowed(last: Option<std::time::Instant>) -> bool {
    match last {
        None => true,
        Some(at) => at.elapsed() > std::time::Duration::from_secs(
            crate::theme::DELAY_TEST_GUARD_SECS,
        ),
    }
}

/// One chip of the strip.
pub struct GroupTab {
    pub name: String,
}

/// `delayColor` thresholds rendered as the app's semantic colors. The exact
/// RGB values resolve through the Material scheme at theme-build time; the
/// tone mapping is fixed here.
pub fn delay_label(delay: i32) -> &'static str {
    match delay_tone(Some(delay)) {
        Some(DelayTone::Error) => "error",
        Some(DelayTone::Success) => "success",
        Some(DelayTone::Warning) => "warning",
        None => "none",
    }
}

/// Format a delay reading the proxies page shows: `123 ms` or `---` when
/// timed out (negative), nothing when never tested.
pub fn delay_text(delay: Option<i32>) -> String {
    match delay {
        None => String::new(),
        Some(d) if d < 0 => "---".to_string(),
        Some(d) => format!("{d} ms"),
    }
}

pub fn proxies_view(cx: &mut App) -> Entity<ProxiesView> {
    cx.new(|_| ProxiesView {
        layout: ProxiesLayout::Standard,
        groups: Vec::new(),
        selected_group: 0,
        members: Vec::new(),
        last_group_test: std::collections::HashMap::new(),
    })
}

/// One proxy card in the grid: name plus its delay reading, the pair
/// `card.dart` paints.
pub struct ProxyCard {
    pub name: String,
    pub delay: Option<i32>,
}

/// The members of the selected group, or the group itself when it is a
/// single proxy.
pub fn member_cards(group: &crate::meow::models::Proxy) -> Vec<ProxyCard> {
    match group.all.as_ref() {
        Some(members) => members
            .iter()
            .map(|name| ProxyCard {
                name: name.clone(),
                delay: None,
            })
            .collect(),
        None => vec![ProxyCard {
            name: group.name.clone(),
            delay: group.last_delay(),
        }],
    }
}

impl Render for ProxiesView {
    fn render(
        &mut self,
        window: &mut gpui::Window,
        _cx: &mut gpui::Context<Self>,
    ) -> impl IntoElement {
        let width: f32 = window.viewport_size().width.into();
        let columns = proxies_columns(width, self.layout);
        div()
            .flex()
            .flex_col()
            .size_full()
            // Group chip strip (`GroupTabs`).
            .child(
                div()
                    .flex()
                    .flex_row()
                    .px(px(GROUP_STRIP_INSET))
                    .gap(px(GROUP_TAB_SPACING))
                    .children(self.groups.iter().enumerate().map(|(index, group)| {
                        div()
                            .px(px(GROUP_TAB_PADDING))
                            .child(group.name.clone())
                            .when(index == self.selected_group, |chip| {
                                chip.border_b_2().border_color(crate::theme::primary_color())
                            })
                    })),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .px(px(PROXY_HEADER_INSET))
                    .gap(px(PROXY_GRID_SPACING))
                    .children(self.members.iter().map(|card| {
                        div()
                            .w(px(
                                (width - PROXY_GRID_SPACING * (columns as f32 - 1.0))
                                    / columns as f32,
                            ))
                            .rounded(px(crate::theme::corner::BLOCK))
                            .bg(gpui::black().opacity(0.04))
                            .px(px(12.0))
                            .py(px(10.0))
                            .flex()
                            .flex_col()
                            .child(div().child(card.name.clone()))
                            .child(
                                div()
                                    .text_color(gpui::black().opacity(0.5))
                                    .child(delay_text(card.delay)),
                            )
                    })),
            )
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
