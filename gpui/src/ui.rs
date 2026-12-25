//! Shared widgets — the pieces every page is built from, with the shapes and
//! sizes of prism_ui (`Card`, `Switch`, `TonalButton`, `GlyphBadge`,
//! `SegmentedControl`, `Divider`).

use gpui::prelude::FluentBuilder as _;
use gpui::{
    div, point, px, AnyElement, Context, Div, ElementId, Hsla, InteractiveElement, IntoElement,
    ParentElement, ScrollHandle, Stateful, StatefulInteractiveElement, Styled,
};

use crate::icons::{self, Glyph};
use crate::theme::{self, AppTextStyle, SurfaceLevel, Theme, Typo};

/// A label in one of the app's text roles.
pub fn text(content: impl IntoElement, style: AppTextStyle, emphasized: bool, color: Hsla) -> Div {
    div().typo(style, emphasized, color).child(content)
}

/// A single-line label that ends in an ellipsis.
pub fn line(content: impl IntoElement, style: AppTextStyle, emphasized: bool, color: Hsla) -> Div {
    div().typo(style, emphasized, color).truncate().child(content)
}

/// Flutter's `Spacer()` — what is left of a row.
pub fn spacer() -> Div {
    div().flex_1().min_w(px(0.0))
}

/// A fixed gap.
pub fn gap(width: f32) -> Div {
    div().flex_none().w(px(width))
}

/// A vertical gap.
pub fn gap_h(height: f32) -> Div {
    div().flex_none().h(px(height))
}

/// A `Surface` at a level.
pub fn surface(level: SurfaceLevel, radius: f32, theme: &Theme) -> Div {
    div().rounded(px(radius)).bg(theme::c(level.color(&theme.scheme)))
}

/// `DashboardCard`'s shadow — `e1` a card, `e2` a raised sheet, `mark` a badge.
pub fn shadows(theme: &Theme, kind: Shadow) -> Vec<gpui::BoxShadow> {
    let dark = theme.dark();
    let list: &[(u32, f32, f32, f32)] = match (kind, dark) {
        (Shadow::E1, false) => &theme::SHADOW_E1_LIGHT,
        (Shadow::E1, true) => &theme::SHADOW_E1_DARK,
        (Shadow::E2, false) => &theme::SHADOW_E2_LIGHT,
        (Shadow::E2, true) => &theme::SHADOW_E2_DARK,
        (Shadow::Mark, false) => &theme::SHADOW_MARK_LIGHT,
        (Shadow::Mark, true) => &theme::SHADOW_MARK_DARK,
    };
    list.iter()
        .map(|(alpha, y, blur, spread)| gpui::BoxShadow {
            color: theme::ca(0xFF000000, *alpha as f32 / 255.0),
            offset: point(px(0.0), px(*y)),
            blur_radius: px(theme::css_blur(*blur)),
            spread_radius: px(*spread),
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Shadow {
    E1,
    E2,
    Mark,
}

/// The start button's shadow: primary at 30 %, 6 down, blurred 14.
pub fn start_shadow(theme: &Theme) -> Vec<gpui::BoxShadow> {
    let (alpha, y, blur) = theme::SHADOW_START;
    vec![gpui::BoxShadow {
        color: theme::ca(theme.scheme.primary, alpha),
        offset: point(px(0.0), px(y)),
        blur_radius: px(theme::css_blur(blur)),
        spread_radius: px(0.0),
    }]
}

/// `Switch` — the M3 track 52x32 with its thumb.
pub fn switch(theme: &Theme, on: bool) -> Div {
    let scheme = &theme.scheme;
    let (track, thumb, thumb_size, lead) = if on {
        (scheme.primary, scheme.on_primary, theme::SWITCH_THUMB, theme::SWITCH_TRACK.0 - theme::SWITCH_EDGE_INSET - theme::SWITCH_THUMB)
    } else {
        (scheme.surface_highest, scheme.outline, 16.0, 6.0)
    };
    let track_color = theme::c(track);
    let thumb_color = theme::c(thumb);
    let outline = theme.outline();
    div()
        .flex()
        .flex_none()
        .items_center()
        .w(px(theme::SWITCH_TRACK.0))
        .h(px(theme::SWITCH_TRACK.1))
        .pl(px(lead))
        .rounded_full()
        .bg(track_color)
        .when(!on, |this| this.border_2().border_color(outline))
        .child(div().flex_none().size(px(thumb_size)).rounded_full().bg(thumb_color))
}

/// `DashboardChip` — a label on a full pill, with a leading dot.
pub fn chip(label: impl IntoElement, background: Hsla, foreground: Hsla, dot: bool, large: bool) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.0))
        .h(px(if large { 28.0 } else { 24.0 }))
        .px(px(if large { 12.0 } else { 10.0 }))
        .rounded_full()
        .bg(background)
        .when(dot, |this| this.child(div().flex_none().size(px(6.0)).rounded_full().bg(foreground)))
        .child(line(label, AppTextStyle::Caption1, true, foreground))
}

/// `GlyphBadge` — a glyph filled on a rounded plate.
pub fn glyph_badge(glyph: Glyph, plate: Hsla, ink: Hsla) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(theme::LIST_BADGE_SIZE))
        .rounded(px(theme::corner::SM))
        .bg(plate)
        .child(icons::icon_fill(glyph, theme::LIST_BADGE_GLYPH_SIZE, ink, 1.0, plate))
}

/// A pressable circular glyph button — `IconButton`, 44 in a bar, 36 in a
/// section, 32 compact.
pub fn icon_button<T: 'static>(
    id: impl Into<ElementId>,
    glyph: Glyph,
    color: Hsla,
    hover: Hsla,
    size: (f32, f32),
    cx: &mut Context<T>,
    action: impl Fn(&mut T, &mut Context<T>) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(size.0))
        .rounded_full()
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .on_click(cx.listener(move |view, _event, _window, cx| action(view, cx)))
        .child(icons::icon(glyph, size.1, color))
}

/// A pressable pill — `TonalButton`, with an optional leading glyph.
pub fn button<T: 'static>(
    id: impl Into<ElementId>,
    label: String,
    glyph: Option<Glyph>,
    fill: Hsla,
    foreground: Hsla,
    hover: Hsla,
    size: (f32, f32),
    cx: &mut Context<T>,
    action: impl Fn(&mut T, &mut Context<T>) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .h(px(size.0))
        .px(px(14.0))
        .rounded_full()
        .bg(fill)
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .on_click(cx.listener(move |view, _event, _window, cx| action(view, cx)))
        .children(glyph.map(|glyph| icons::icon(glyph, size.1, foreground)))
        .child(text(label, AppTextStyle::Subheadline, true, foreground))
}

/// One segment of a `SegmentedControl`.
#[derive(Clone, PartialEq)]
pub struct Segment {
    pub label: String,
    pub glyph: Option<Glyph>,
}

impl Segment {
    pub fn new(label: impl Into<String>, glyph: Option<Glyph>) -> Self {
        Self { label: label.into(), glyph }
    }
}

/// `SegmentedControl` — a sunken track with a raised thumb behind the choice.
pub fn segmented<T: 'static>(
    id: &'static str,
    segments: &[Segment],
    selected: usize,
    height: f32,
    theme: &Theme,
    cx: &mut Context<T>,
    action: impl Fn(&mut T, usize, &mut Context<T>) + Clone + 'static,
) -> Stateful<Div> {
    let track = theme.inset();
    let thumb = theme.card();
    let chosen_color = theme.text();
    let plain_color = theme.text_secondary();
    let thumb_height = height - 8.0;
    let thumb_shadow = shadows(theme, Shadow::Mark);
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .h(px(height))
        .p(px(4.0))
        .rounded_full()
        .bg(track)
        .children(segments.iter().enumerate().map(|(index, segment)| {
            let chosen = index == selected;
            let color = if chosen { chosen_color } else { plain_color };
            let action = action.clone();
            div()
                .id((id, index))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .gap(px(6.0))
                .h(px(thumb_height))
                .px(px(14.0))
                .rounded_full()
                .cursor_pointer()
                .when(chosen, |this| this.bg(thumb).shadow(thumb_shadow.clone()))
                .on_click(cx.listener(move |view, _event, _window, cx| action(view, index, cx)))
                .children(segment.glyph.map(|glyph| icons::icon(glyph, 20.0, color)))
                .child(text(segment.label.clone(), AppTextStyle::Subheadline, true, color))
        }))
}

/// The scroll container a page's body lives in.
pub fn scroll(id: &'static str, handle: &ScrollHandle) -> Stateful<Div> {
    div()
        .id(id)
        .flex_1()
        .min_h(px(0.0))
        .w_full()
        .overflow_y_scroll()
        .track_scroll(handle)
}

/// A page: its app bar (`ScaffoldBar`, 72 tall) over its body.
pub fn page(
    title: &str,
    body: impl IntoElement,
    actions: Vec<AnyElement>,
    theme: &Theme,
    width: f32,
) -> Div {
    let margin = theme::list_insets(width).0;
    div()
        .flex_1()
        .min_h(px(0.0))
        .w_full()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .flex_none()
                .flex_row()
                .items_center()
                .h(px(theme::PAGE_TOOLBAR_HEIGHT))
                .w_full()
                .pl(px(margin + 4.0))
                .pr(px(margin))
                .child(text(title.to_string(), AppTextStyle::PageTitle, false, theme.text()))
                .child(spacer())
                .children(actions),
        )
        .child(gap_h(theme::APP_BAR_CONTENT_GAP))
        .child(body)
}

/// `Divider.colorOf` — the hairline between what sits on one surface.
pub fn divider(theme: &Theme) -> Div {
    div().flex_none().h(px(1.0)).w_full().bg(theme.divider())
}
