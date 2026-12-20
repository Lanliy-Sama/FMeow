//! Design tokens ported one-to-one from the Flutter sources
//! (`lib/views/dashboard/style.dart`, `lib/common/layout.dart`,
//! `lib/common/constant.dart`). Every constant keeps its Flutter value so the
//! GPUI build renders the same geometry.

use gpui::{hsla, Hsla};

/// `defaultPrimaryColor` / `defaultPrimaryColors` in lib/common/constant.dart.
pub const PRIMARY_COLOR: u32 = 0xFFF44847;
pub const PRIMARY_COLORS: [u32; 8] = [
    0xFFF44847, 0xFF007AFF, 0xFFCB30E0, 0xFFFF2D55, 0xFFFF8D28, 0xFFFFCC00, 0xFF34C759, 0xFF8E8E93,
];

/// `DashboardCorner` — a dashboard card is taller than any other surface and
/// keeps a larger corner than a sheet.
pub mod corner {
    pub const DESKTOP_CARD: f32 = 32.0;
    pub const MOBILE_CARD: f32 = 34.0;
    pub const BLOCK: f32 = 20.0;
    pub const MOBILE_BLOCK: f32 = 22.0;
    pub const TAB: f32 = 16.0;
    pub const TABLE_HEADER: f32 = 12.0;
    pub const BADGE: f32 = 14.0;
}

/// `LargeCardInsets` — what large cards pad their content by.
pub mod large_card_insets {
    pub const NARROW: (f32, f32) = (20.0, 18.0); // horizontal, vertical
    pub const WIDE: (f32, f32) = (22.0, 20.0);
}

/// `DashboardDensity` breakpoints in lib/views/dashboard/layout.dart.
pub mod density {
    pub const MIN_DESKTOP_WIDTH: f32 = 640.0;
    pub const MIN_FOUR_COLUMN_WIDTH: f32 = 860.0;
    pub const MIN_STANDARD_FOUR_COLUMN_WIDTH: f32 = 1040.0;
    pub const MIN_STANDARD_HEIGHT: f32 = 824.0;
    pub const MOBILE_MAX_WIDTH: f32 = 560.0;

    /// `dashboardColumnsOf`
    pub fn columns(width: f32) -> usize {
        if width < MIN_FOUR_COLUMN_WIDTH {
            2
        } else {
            4
        }
    }

    /// `dashboardMobileSideOf`
    pub fn mobile_side(width: f32) -> f32 {
        ((width - MOBILE_MAX_WIDTH) / 2.0).max(16.0)
    }
}

/// `DashboardRowHeights` — the heights the desktop grids give their rows.
#[derive(Clone, Copy)]
pub struct RowHeights {
    pub top: f32,
    pub control: f32,
    pub middle: f32,
    pub summary: f32,
}

impl RowHeights {
    /// `compact` shrinks type, the start button and tiles, and drops subtitles.
    pub fn of(compact: bool, scale: f32) -> Self {
        Self {
            top: (if compact { 176.0 } else { 208.0 }) * scale,
            control: (if compact { 56.0 } else { 64.0 }) * scale,
            middle: (if compact { 152.0 } else { 176.0 }) * scale,
            summary: (if compact { 112.0 } else { 120.0 }) * scale,
        }
    }
}

/// `cardSpacingOf` in lib/common/layout.dart.
pub fn card_spacing(view_mode: ViewMode) -> f32 {
    match view_mode {
        ViewMode::Mobile => 8.0,
        ViewMode::Laptop => 12.0,
        ViewMode::Desktop => 16.0,
    }
}

/// `getViewMode`; the sidebar only expands in the desktop range.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Mobile,
    Laptop,
    Desktop,
}

pub const MAX_MOBILE_WIDTH: f32 = 600.0;
pub const MAX_LAPTOP_WIDTH: f32 = 840.0;

pub fn view_mode(width: f32) -> ViewMode {
    if width <= MAX_MOBILE_WIDTH {
        ViewMode::Mobile
    } else if width <= MAX_LAPTOP_WIDTH {
        ViewMode::Laptop
    } else {
        ViewMode::Desktop
    }
}

/// `getProxiesColumns` — a tight layout adds a column, a loose one drops one.
pub fn proxies_columns(view_width: f32, layout: ProxiesLayout) -> usize {
    let columns = ((view_width / 250.0).ceil() as usize).max(2);
    match layout {
        ProxiesLayout::Tight => columns + 1,
        ProxiesLayout::Standard => columns,
        ProxiesLayout::Loose => columns.saturating_sub(1),
    }
}

#[derive(Clone, Copy)]
pub enum ProxiesLayout {
    Tight,
    Standard,
    Loose,
}

pub const PROFILE_ITEM_MIN_WIDTH: f32 = 300.0;
const PROFILES_MAX_COLUMNS: usize = 3;

/// `getProfilesColumns`
pub fn profiles_columns(view_width: f32, spacing: f32) -> usize {
    let columns = (view_width + spacing) / (PROFILE_ITEM_MIN_WIDTH + spacing);
    (columns.floor() as usize).clamp(1, PROFILES_MAX_COLUMNS)
}

/// Dashboard layout switch in lib/views/dashboard/dashboard.dart.
pub const MAX_COLUMN_WIDTH: f32 = 440.0;
pub const DIM_ALPHA: f32 = 0.55;
pub const DIM_DURATION_MS: u64 = 200;

/// `dashboardColumnsOf` decides the grid; below the desktop width the cards
/// flow in one column.
pub const GRID_COLUMNS: usize = 4;

/// Window chrome: Windows 11 draws its caption buttons 46 wide over a 32 tall
/// title bar; macOS traffic lights span 9..69 in a hidden 32 tall bar.
pub const WINDOW_HEADER_HEIGHT: f32 = 32.0;
pub const MACOS_HEADER_HEIGHT: f32 = 28.0;
pub const CAPTION_BUTTON_WIDTH: f32 = 46.0;
pub const MACOS_TRAFFIC_LIGHTS_AREA: (f32, f32) = (78.0, 32.0);

/// Delay test options from lib/common/constant.dart.
pub const DELAY_TEST_TIMEOUT_MS: [u32; 5] = [500, 1000, 2000, 5000, 8000];
pub const DEFAULT_DELAY_TEST_TIMEOUT_MS: u32 = 8000;
pub const DEFAULT_TEST_URL: &str = "https://www.gstatic.com/generate_204";
/// A group's delay test is guarded for 30 s and runs at most 32 proxies
/// concurrently (`delayTestGuardDuration`, `maxConcurrentDelayTests`).
pub const DELAY_TEST_GUARD_SECS: u64 = 30;
pub const MAX_CONCURRENT_DELAY_TESTS: usize = 32;

/// List caps: logs and DNS queries pause-grow while frozen.
pub const MAX_LOGS: usize = 1024;
pub const MAX_REQUESTS: usize = 2000;
pub const MAX_DNS_QUERIES: usize = 1024;

/// `views/logs.dart` table geometry: the desktop log table's rows.
pub const LOG_ROW_HEIGHT: f32 = 40.0;
pub const LOG_CELL_INSET: f32 = 10.0;
pub const LOG_TABLE_CORNER: f32 = 12.0;
/// (time, level, source) fixed widths; content takes the rest.
pub const LOG_COLUMN_WIDTHS: (f32, f32, f32) = (100.0, 104.0, 152.0);

/// `views/proxies/group_tabs.dart`: the chip strip's insets and spacing.
pub const GROUP_STRIP_INSET: f32 = 16.0;
pub const GROUP_TAB_SPACING: f32 = 8.0;
pub const GROUP_TAB_PADDING: f32 = 16.0;
pub const GROUP_TAB_FADE_EXTENT: f32 = 24.0;

/// `views/proxies/list.dart`: the group body's grid.
pub const PROXY_HEADER_INSET: f32 = 10.0;
pub const PROXY_GRID_SPACING: f32 = 8.0;
/// `_lastRowGrowth = _headerInset - proxyGridSpacing` — the extra room the
/// last row gets so the strip's bottom edge lines up.
pub const PROXY_LAST_ROW_GROWTH: f32 = PROXY_HEADER_INSET - PROXY_GRID_SPACING;

/// `views/usage/usage.dart`: the two-column switch and the segmented
/// control's fixed width.
pub const USAGE_TWO_COLUMN_WIDTH: f32 = 840.0;
pub const USAGE_PERIODS_WIDTH: f32 = 300.0;
/// `UsageRankRow`: 4-tall bar, 11 vertical padding, 0.02 min bar fill.
pub const USAGE_RANK_BAR_HEIGHT: f32 = 4.0;
pub const USAGE_RANK_VERTICAL_PADDING: f32 = 11.0;
pub const USAGE_RANK_MIN_FILL: f32 = 0.02;
/// `UsageFigures`: the summary ring is 76 wide.
pub const USAGE_RING_SIZE: f32 = 76.0;
/// `UsageBar`: bar column caps at 28 on phones, 44 on wide layouts; a
/// selected-out bar fades to 0.35; a zero bar still draws 3 px.
pub const USAGE_BAR_MAX_WIDTH: (f32, f32) = (28.0, 44.0);
pub const USAGE_BAR_DIM_ALPHA: f32 = 0.35;
pub const USAGE_BAR_MIN_HEIGHT: f32 = 3.0;
/// `UsageBars.spacingOf`: week bars spread further apart.
pub const USAGE_BAR_SPACING: ((f32, f32), (f32, f32)) = ((3.0, 6.0), (14.0, 28.0));

pub use crate::meow::convert::dashboard_traffic;

/// `trafficSampleLength` — points in the dashboard's speed chart.
pub const TRAFFIC_SAMPLE_LENGTH: usize = 30;

/// The app's red as HSLA for GPUI surfaces that paint it directly.
pub fn primary_color() -> Hsla {
    // 0xFFF44847
    hsla(359.4 / 360.0, 0.89, 0.62, 1.0)
}

/// The dashboard edit dim: cards fade toward the page over 200 ms.
pub fn dim_overlay(page: Hsla) -> Hsla {
    Hsla { a: DIM_ALPHA, ..page }
}
