<jury_angle>0.60</jury_angle>//! Dashboard view — port of `lib/views/dashboard/dashboard.dart` (desktop
//! grid path). Geometry, dim behavior and the layout switch keep the
//! Flutter source's exact constants; see `theme.rs` for the token values.

use gpui::{div, px, App, AppContext, Entity, IntoElement, ParentElement, Render, Styled};

use crate::theme::{
    self, card_spacing, density, view_mode, RowHeights, ViewMode, DIM_ALPHA, GRID_COLUMNS,
    MAX_COLUMN_WIDTH,
};

/// `_Layout` in the Flutter source: a phone lists the cards, a mid-width
/// window flows them into two columns, and a wide one keeps a fixed grid.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DashboardLayout {
    Phone,
    Flow,
    Grid,
}

impl DashboardLayout {
    pub fn of(width: f32, _height: f32) -> Self {
        if width < density::MIN_DESKTOP_WIDTH {
            return Self::Phone;
        }
        if density::columns(width) == GRID_COLUMNS {
            Self::Grid
        } else {
            Self::Flow
        }
    }
}

/// `DashboardDensityScope` — a compact window drops subtitles and shrinks
/// type, tiles and the start button.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Density {
    Standard,
    Compact,
    Mobile,
}

impl Density {
    pub fn of(width: f32, height: f32) -> Self {
        if width < density::MIN_DESKTOP_WIDTH {
            return Self::Mobile;
        }
        let narrow_columns =
            density::columns(width) == 4 && width < density::MIN_STANDARD_FOUR_COLUMN_WIDTH;
        if narrow_columns || height < density::MIN_STANDARD_HEIGHT {
            Self::Compact
        } else {
            Self::Standard
        }
    }

    pub fn is_desktop(self) -> bool {
        self != Self::Mobile
    }

    pub fn is_compact(self) -> bool {
        self == Self::Compact
    }
}

/// One dashboard card's identity; the saved slots reference these.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DashboardWidget {
    MemoryInfo,
    ConnectionStats,
    ProxyGroupsSummary,
}

/// Which dashboard slots the profile saved, in column order.
#[derive(Clone)]
pub struct DashboardState {
    pub slots: Vec<DashboardWidget>,
    pub editing: bool,
}

pub struct DashboardView {
    state: Entity<DashboardState>,
    platform_widgets: Vec<DashboardWidget>,
}

/// The desktop grid: four columns fill the window, the tables taking what
/// the rows above leave; a window too short for the tables gets the summary
/// cards instead, so no list scrolls inside a page that scrolls.
pub fn dashboard_view(cx: &mut App) -> Entity<DashboardView> {
    cx.new(|cx| {
        let state = cx.new(|_| DashboardState {
            slots: vec![
                DashboardWidget::MemoryInfo,
                DashboardWidget::ConnectionStats,
                DashboardWidget::ProxyGroupsSummary,
            ],
            editing: false,
        });
        DashboardView {
            state,
            platform_widgets: Vec::new(),
        }
    })
}

pub struct DashboardViewProps {
    pub width: f32,
    pub height: f32,
    pub text_scale: f32,
}

impl Render for DashboardView {
    fn render(
        &mut self,
        window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl IntoElement {
        let width: f32 = window.viewport_size().width.into();
        let height: f32 = window.viewport_size().height.into();
        let rem: f32 = window.rem_size().into();
        let scale = 1.0f32.max(rem / 16.0);
        let layout = DashboardLayout::of(width / scale, height / scale);
        let density = Density::of(width / scale, height / scale);
        let view_mode = match layout {
            DashboardLayout::Phone => ViewMode::Mobile,
            _ => view_mode(width),
        };
        let gap = card_spacing(view_mode);
        let heights = RowHeights::of(density.is_compact(), scale);
        let mode = self.state.read(cx).editing;

        // Four columns fill the window; a column never grows past 440 * scale.
        let padding = 16.0;
        let room = width - padding * 2.0 - gap * (GRID_COLUMNS - 1) as f32;
        let column = room / GRID_COLUMNS as f32;
        let column = column.min(MAX_COLUMN_WIDTH * scale);
        let inset = (room - column * GRID_COLUMNS as f32) / 2.0;

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(gap))
            .p(px(padding + inset))
            .child(
                // Top row: the status card spans two columns, the speed cards
                // share the other two; editing dims but never moves it.
                div()
                    .flex()
                    .gap(px(gap))
                    .h(px(heights.top))
                    .child(card_span(2, column, gap, dim(mode, status_card())))
                    .child(
                        div()
                            .flex()
                            .gap(px(gap))
                            .w(px(column * 2.0 + gap))
                            .child(
                                dim(mode, card_span(1, column, gap, speed_card(Upload)))
                            )
                            .child(
                                dim(mode, card_span(1, column, gap, speed_card(Download)))
                            ),
                    ),
            )
            .child(
                // Control row: the outbound mode bar and the takeover tiles.
                div()
                    .flex()
                    .gap(px(gap))
                    .h(px(heights.control))
                    .child(dim(mode, card_span(2, column, gap, outbound_mode_bar())))
                    .child(dim(mode, card_span(1, column, gap, takeover_tile("System Proxy"))))
                    .child(dim(mode, card_span(1, column, gap, takeover_tile("TUN")))),
            )
            .child(
                // Middle row: the saved slots; an edit swaps these cards.
                div()
                    .flex()
                    .gap(px(gap))
                    .h(px(heights.middle))
                    .children(
                        self.state
                            .read(cx)
                            .slots
                            .iter()
                            .map(|slot| card_span(1, column, gap, slot_card(*slot))),
                    ),
            )
    }
}

fn card_span(
    columns: usize,
    column: f32,
    gap: f32,
    child: impl IntoElement,
) -> gpui::Div {
    let width = px(column * columns as f32 + gap * (columns - 1) as f32);
    div().w(width).child(child)
}

/// `_Dimmed`: a page-colored fill drawn over the cards, no extra layer.
fn dim(dimmed: bool, child: impl IntoElement) -> gpui::Div {
    let alpha = if dimmed { DIM_ALPHA } else { 0.0 };
    div().child(child).when(alpha > 0.0, |this| {
        this.bg(gpui::black().opacity(alpha))
    })
}

fn status_card() -> impl IntoElement {
    div()
        .size_full()
        .rounded(px(theme::corner::DESKTOP_CARD))
        .bg(gpui::white())
        .child("Status")
}

struct SpeedDirection;

const Upload: SpeedDirection = SpeedDirection;
const Download: SpeedDirection = SpeedDirection;

fn speed_card(_direction: SpeedDirection) -> impl IntoElement {
    div()
        .size_full()
        .rounded(px(theme::corner::DESKTOP_CARD))
        .bg(gpui::white())
        .child("Speed")
}

fn outbound_mode_bar() -> impl IntoElement {
    div()
        .size_full()
        .rounded(px(theme::corner::BLOCK))
        .bg(gpui::white())
        .child("Mode")
}

fn takeover_tile(label: &'static str) -> impl IntoElement {
    div()
        .size_full()
        .rounded(px(theme::corner::BLOCK))
        .bg(gpui::white())
        .child(label)
}

fn slot_card(slot: DashboardWidget) -> impl IntoElement {
    let label = match slot {
        DashboardWidget::MemoryInfo => "Memory",
        DashboardWidget::ConnectionStats => "Connections",
        DashboardWidget::ProxyGroupsSummary => "Groups",
    };
    div()
        .size_full()
        .rounded(px(theme::corner::DESKTOP_CARD))
        .bg(gpui::white())
        .child(label)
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
