//! Design tokens of the FMeow Flutter app, ported one-to-one from prism_ui
//! (`typography.dart`, `shape.dart`, `metrics.dart`, `surface.dart`,
//! `sidebar.dart`, `switch.dart`, `button.dart`, `divider.dart`) and
//! `lib/views/dashboard/style.dart`, `lib/common/layout.dart`,
//! `lib/common/constant.dart`. Every constant keeps its Flutter value.
//!
//! Colors are the exact HCT ramps the Flutter app computes at runtime
//! (`seededColorScheme`, style `vivid`); they were precomputed offline and
//! live in `theme/schemes.rs`.

pub mod schemes;

use gpui::{px, FontWeight, Hsla, rgba, Styled};

pub use schemes::{SCHEMES, SEEDS};

// ---- color helpers --------------------------------------------------------

/// ARGB as GPUI paints it (`rgba` takes 0xRRGGBBAA).
pub fn c(argb: u32) -> Hsla {
    rgba((argb << 8) | (argb >> 24)).into()
}

/// ARGB with its alpha replaced — Flutter's `withValues(alpha:)`.
pub fn ca(argb: u32, alpha: f32) -> Hsla {
    let mut color = c(argb);
    color.a = alpha;
    color
}

fn channel(argb: u32, shift: u32) -> f32 {
    ((argb >> shift) & 0xFF) as f32 / 255.0
}

fn pack(a: f32, r: f32, g: f32, b: f32) -> u32 {
    let byte = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u32;
    byte(a) << 24 | byte(r) << 16 | byte(g) << 8 | byte(b)
}

/// `Color.alphaBlend(foreground, background)` — foreground over background.
pub fn alpha_blend(foreground: u32, background: u32) -> u32 {
    let fa = channel(foreground, 24);
    let ba = channel(background, 24);
    let a = fa + ba * (1.0 - fa);
    if a <= 0.0 {
        return 0;
    }
    let mix = |shift: u32| {
        (channel(foreground, shift) * fa + channel(background, shift) * ba * (1.0 - fa)) / a
    };
    pack(a, mix(16), mix(8), mix(0))
}

/// `Color.lerp(a, b, t)` in sRGB.
pub fn lerp_color(a: u32, b: u32, t: f32) -> u32 {
    let mix = |shift: u32| channel(a, shift) + (channel(b, shift) - channel(a, shift)) * t;
    pack(mix(24), mix(16), mix(8), mix(0))
}

// ---- color scheme ---------------------------------------------------------

/// One seeded scheme; field order matches `schemes::FIELDS`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scheme {
    pub dark: bool,
    pub primary: u32,
    pub on_primary: u32,
    pub primary_container: u32,
    pub on_primary_container: u32,
    pub secondary: u32,
    pub secondary_container: u32,
    pub on_secondary_container: u32,
    pub tertiary: u32,
    pub tertiary_container: u32,
    pub on_tertiary_container: u32,
    pub error: u32,
    pub on_error: u32,
    pub error_container: u32,
    pub on_error_container: u32,
    pub surface: u32,
    pub on_surface: u32,
    pub surface_bright: u32,
    pub surface_lowest: u32,
    pub surface_low: u32,
    pub surface_container: u32,
    pub surface_high: u32,
    pub surface_highest: u32,
    pub on_surface_variant: u32,
    pub outline: u32,
    pub outline_variant: u32,
    pub inverse_surface: u32,
    pub on_inverse_surface: u32,
    pub inverse_primary: u32,
    pub success_fill: u32,
    pub on_success_fill: u32,
    pub warning_fill: u32,
    pub on_warning_fill: u32,
    pub error_fill: u32,
    pub on_error_fill: u32,
    pub success: u32,
    pub warning: u32,
}

impl Scheme {
    /// `genColorScheme(brightness)` for a seed of `defaultPrimaryColors`.
    /// An unknown seed falls back to the first, `defaultPrimaryColor`.
    pub fn load(seed: u32, dark: bool) -> Self {
        let index = SEEDS.iter().position(|s| *s == seed).unwrap_or(0);
        let row = SCHEMES[if dark { 8 + index } else { index }];
        let [
            primary, on_primary, primary_container, on_primary_container,
            secondary, secondary_container, on_secondary_container,
            tertiary, tertiary_container, on_tertiary_container,
            error, on_error, error_container, on_error_container,
            surface, on_surface, surface_bright, surface_lowest,
            surface_low, surface_container, surface_high, surface_highest,
            on_surface_variant, outline, outline_variant,
            inverse_surface, on_inverse_surface, inverse_primary,
            success_fill, on_success_fill, warning_fill, on_warning_fill,
            error_fill, on_error_fill, success, warning,
        ] = row;
        Self {
            dark,
            primary,
            on_primary,
            primary_container,
            on_primary_container,
            secondary,
            secondary_container,
            on_secondary_container,
            tertiary,
            tertiary_container,
            on_tertiary_container,
            error,
            on_error,
            error_container,
            on_error_container,
            surface,
            on_surface,
            surface_bright,
            surface_lowest,
            surface_low,
            surface_container,
            surface_high,
            surface_highest,
            on_surface_variant,
            outline,
            outline_variant,
            inverse_surface,
            on_inverse_surface,
            inverse_primary,
            success_fill,
            on_success_fill,
            warning_fill,
            on_warning_fill,
            error_fill,
            on_error_fill,
            success,
            warning,
        }
    }
}

/// `SurfaceLevel` — page, card, block, inset; dark mode never steps back down.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SurfaceLevel {
    Page,
    Card,
    Block,
    Inset,
}

impl SurfaceLevel {
    /// `context.raisedSurfaceLevel` — one level under a scope.
    pub fn next(self) -> Self {
        match self {
            SurfaceLevel::Page => SurfaceLevel::Card,
            SurfaceLevel::Card => SurfaceLevel::Block,
            SurfaceLevel::Block | SurfaceLevel::Inset => SurfaceLevel::Inset,
        }
    }

    pub fn color(self, s: &Scheme) -> u32 {
        match self {
            SurfaceLevel::Page => if s.dark { s.surface } else { s.surface_container },
            SurfaceLevel::Card => if s.dark { s.surface_container } else { s.surface_bright },
            SurfaceLevel::Block => if s.dark { s.surface_high } else { s.surface_container },
            SurfaceLevel::Inset => s.surface_highest,
        }
    }

    /// `SurfaceLevel.floatingOf` — a floating layer is a block in the dark.
    pub fn floating_color(self, s: &Scheme) -> u32 {
        if s.dark { SurfaceLevel::Block.color(s) } else { SurfaceLevel::Card.color(s) }
    }
}

/// `chromeSurface` — what the window chrome and the sidebar sit on.
pub fn chrome_surface(s: &Scheme) -> u32 {
    if s.dark { s.surface_low } else { s.surface_highest }
}

// ---- theme ----------------------------------------------------------------

/// The palette one frame is painted with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub scheme: Scheme,
    pub pure_black: bool,
    /// Liquid glass: the window blurs what is behind it and the big surfaces
    /// turn translucent.
    pub glass: bool,
    /// 0 = off, 1 = standard, 2 = ultra.
    pub glass_mode: usize,
    /// The sidebar's own background blur.
    pub sidebar_blur: bool,
}

impl Theme {
    pub fn new(seed: u32, dark: bool, pure_black: bool) -> Self {
        Self::with_glass(seed, dark, pure_black, false)
    }

    pub fn with_glass(seed: u32, dark: bool, pure_black: bool, glass: bool) -> Self {
        Self::with_glass_level(seed, dark, pure_black, if glass { 1 } else { 0 })
    }

    /// `glass_mode`: 0 off, 1 standard, 2 ultra (the thinnest surfaces).
    pub fn with_glass_level(seed: u32, dark: bool, pure_black: bool, glass_mode: usize) -> Self {
        let mut scheme = Scheme::load(seed, dark);
        // `toPureBlack`: the two darkest neutrals go fully black.
        if dark && pure_black {
            scheme.surface = 0xFF000000;
            scheme.surface_lowest = 0xFF000000;
        }
        Self { scheme, pure_black, glass: glass_mode > 0, glass_mode, sidebar_blur: true }
    }

    pub fn dark(&self) -> bool {
        self.scheme.dark
    }

    /// A surface painted over the blurred window: translucent when the glass
    /// is on, opaque otherwise; ultra glass thins the big surfaces further.
    fn frosted(&self, argb: u32, alpha: f32) -> Hsla {
        if !self.glass {
            return c(argb);
        }
        let factor = match self.glass_mode {
            2 => 0.80,
            _ => 1.0,
        };
        ca(argb, alpha * factor)
    }

    pub fn page(&self) -> Hsla { self.frosted(SurfaceLevel::Page.color(&self.scheme), 0.72) }
    pub fn card(&self) -> Hsla { self.frosted(SurfaceLevel::Card.color(&self.scheme), 0.86) }
    pub fn block(&self) -> Hsla { self.frosted(SurfaceLevel::Block.color(&self.scheme), 0.80) }
    pub fn inset(&self) -> Hsla { self.frosted(SurfaceLevel::Inset.color(&self.scheme), 0.72) }
    pub fn floating(&self) -> Hsla { c(SurfaceLevel::Page.floating_color(&self.scheme)) }
    pub fn chrome(&self) -> Hsla { self.frosted(chrome_surface(&self.scheme), if self.sidebar_blur { 0.66 } else { 1.0 }) }

    pub fn primary(&self) -> Hsla { c(self.scheme.primary) }
    pub fn on_primary(&self) -> Hsla { c(self.scheme.on_primary) }
    pub fn primary_container(&self) -> Hsla { c(self.scheme.primary_container) }
    pub fn on_primary_container(&self) -> Hsla { c(self.scheme.on_primary_container) }
    pub fn text(&self) -> Hsla { c(self.scheme.on_surface) }
    pub fn text_secondary(&self) -> Hsla { c(self.scheme.on_surface_variant) }
    pub fn outline(&self) -> Hsla { c(self.scheme.outline) }
    pub fn outline_variant(&self) -> Hsla { c(self.scheme.outline_variant) }
    pub fn inverse_surface(&self) -> Hsla { c(self.scheme.inverse_surface) }
    pub fn on_inverse_surface(&self) -> Hsla { c(self.scheme.on_inverse_surface) }
    pub fn error(&self) -> Hsla { c(self.scheme.error) }
    pub fn error_container(&self) -> Hsla { c(self.scheme.error_container) }
    pub fn on_error_container(&self) -> Hsla { c(self.scheme.on_error_container) }

    /// `Divider.colorOf` — onSurface at 14 %.
    pub fn divider(&self) -> Hsla { ca(self.scheme.on_surface, 0.14) }

    /// The sidebar's press overlays (`_SidebarColors.overlay`).
    pub fn sidebar_hover(&self) -> Hsla { ca(self.scheme.on_surface, 0.04) }
    pub fn sidebar_pressed(&self) -> Hsla { ca(self.scheme.on_surface, 0.06) }
    pub fn sidebar_selected(&self) -> Hsla { ca(self.scheme.on_surface, 0.08) }

    /// A press ink over `surface` — what a card or a list row shades to.
    pub fn ink_over(&self, surface: u32) -> Hsla {
        c(alpha_blend(ca_color(self.scheme.on_surface, 0.08), surface))
    }

    /// `DashboardColors.of` — the dashboard cards' palette.
    pub fn dashboard(&self) -> DashboardColors {
        let s = &self.scheme;
        let card = SurfaceLevel::Card.color(s);
        DashboardColors {
            page: c(SurfaceLevel::Page.color(s)),
            card: c(card),
            tone: c(SurfaceLevel::Block.color(s)),
            tone2: c(SurfaceLevel::Inset.color(s)),
            track: c(s.surface_highest),
            thumb: c(s.outline),
            series2: c(alpha_blend(ca_color(s.primary, 0.45), card)),
            ok: c(s.success),
            ok_fill: c(s.success_fill),
            on_ok_fill: c(s.on_success_fill),
            warn: c(s.warning),
            warn_fill: c(s.warning_fill),
            on_warn_fill: c(s.on_warning_fill),
            error_fill: c(s.error_fill),
            on_error_fill: c(s.on_error_fill),
        }
    }
}

/// ARGB with a new alpha, kept as an integer for blending.
pub fn ca_color(argb: u32, alpha: f32) -> u32 {
    (argb & 0x00FF_FFFF) | (((alpha.clamp(0.0, 1.0) * 255.0).round() as u32) << 24)
}

/// `DashboardColors` in lib/views/dashboard/style.dart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DashboardColors {
    pub page: Hsla,
    pub card: Hsla,
    pub tone: Hsla,
    pub tone2: Hsla,
    pub track: Hsla,
    pub thumb: Hsla,
    pub series2: Hsla,
    pub ok: Hsla,
    pub ok_fill: Hsla,
    pub on_ok_fill: Hsla,
    pub warn: Hsla,
    pub warn_fill: Hsla,
    pub on_warn_fill: Hsla,
    pub error_fill: Hsla,
    pub on_error_fill: Hsla,
}

// ---- typography ----------------------------------------------------------

/// Apple's iOS Dynamic Type scale at its default size, a dp per point, with
/// the two steps prism_ui adds: `display` for a dashboard figure, `pageTitle`
/// for an app bar (`AppTextStyle` in typography.dart).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AppTextStyle {
    Display,
    LargeTitle,
    Title1,
    PageTitle,
    Title2,
    Title3,
    Headline,
    Body,
    Callout,
    Subheadline,
    Footnote,
    Caption1,
    Caption2,
}

impl AppTextStyle {
    /// Font size and line height in dp.
    pub const fn metrics(self) -> (f32, f32) {
        match self {
            AppTextStyle::Display => (40.0, 44.0),
            AppTextStyle::LargeTitle => (34.0, 41.0),
            AppTextStyle::Title1 => (28.0, 34.0),
            AppTextStyle::PageTitle => (24.0, 30.0),
            AppTextStyle::Title2 => (22.0, 28.0),
            AppTextStyle::Title3 => (20.0, 25.0),
            AppTextStyle::Headline => (17.0, 22.0),
            AppTextStyle::Body => (17.0, 22.0),
            AppTextStyle::Callout => (16.0, 21.0),
            AppTextStyle::Subheadline => (15.0, 20.0),
            AppTextStyle::Footnote => (13.0, 18.0),
            AppTextStyle::Caption1 => (12.0, 16.0),
            AppTextStyle::Caption2 => (11.0, 13.0),
        }
    }

    pub const fn size(self) -> f32 {
        self.metrics().0
    }

    /// `measure.textHeight(style)` — a line box is its leading.
    pub const fn leading(self) -> f32 {
        self.metrics().1
    }

    const fn weight(self) -> f32 {
        match self {
            AppTextStyle::PageTitle | AppTextStyle::Headline => 600.0,
            _ => 400.0,
        }
    }

    const fn emphasized_weight(self) -> f32 {
        match self {
            AppTextStyle::Display
            | AppTextStyle::LargeTitle
            | AppTextStyle::Title1
            | AppTextStyle::PageTitle
            | AppTextStyle::Title2 => 700.0,
            _ => 600.0,
        }
    }

    pub const fn font_weight(self, emphasized: bool) -> f32 {
        if emphasized { self.emphasized_weight() } else { self.weight() }
    }
}

/// `AppTextStyle.of(context, emphasized:).copyWith(color:)` on any element.
pub trait Typo: Sized {
    fn typo(self, style: AppTextStyle, emphasized: bool, color: Hsla) -> Self;
}

impl<T: Styled> Typo for T {
    fn typo(self, style: AppTextStyle, emphasized: bool, color: Hsla) -> Self {
        let (size, leading) = style.metrics();
        self.text_size(px(size))
            .line_height(px(leading))
            .font_weight(FontWeight(style.font_weight(emphasized)))
            .text_color(color)
    }
}

/// `DashboardText.figure` — emphasized, tabular, a touch tighter.
pub const FIGURE_LETTER_SPACING: f32 = -0.02;

// ---- shape ---------------------------------------------------------------

/// `AppCorner` scale (shape.dart).
pub mod corner {
    pub const NONE: f32 = 0.0;
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 8.0;
    pub const MD: f32 = 16.0;
    pub const LG: f32 = 20.0;
    pub const XL: f32 = 24.0;
    pub const XXL: f32 = 28.0;
    /// An inset grouped list's section.
    pub const LIST_GROUP: f32 = 26.0;
    pub const ALERT: f32 = 34.0;
    pub const FULL: f32 = 1000.0;

    /// `AppCorner.fit(shortestSide)`.
    pub fn fit(shortest_side: f32) -> f32 {
        let limit = shortest_side / 3.0;
        if limit >= XXL {
            XXL
        } else if limit >= XL {
            XL
        } else if limit >= LG {
            LG
        } else if limit >= MD {
            MD
        } else if limit >= SM {
            SM
        } else if limit >= XS {
            XS
        } else {
            NONE
        }
    }
}

/// `DashboardCorner` — off the AppCorner scale: a dashboard card is taller
/// than any other surface and keeps a larger corner than a sheet.
pub mod dash_corner {
    pub const DESKTOP_CARD: f32 = 32.0;
    pub const MOBILE_CARD: f32 = 34.0;
    pub const BLOCK: f32 = 20.0;
    pub const MOBILE_BLOCK: f32 = 22.0;
    pub const TAB: f32 = 16.0;
    pub const TABLE_HEADER: f32 = 12.0;
    pub const BADGE: f32 = 14.0;
}

// ---- metrics -------------------------------------------------------------

/// `getWindowHeaderHeight` — the strip the caption buttons stand on.
pub const WINDOW_HEADER_HEIGHT: f32 = 32.0;
pub const MACOS_HEADER_HEIGHT: f32 = 28.0;
pub fn header_height(macos: bool) -> f32 {
    if macos { MACOS_HEADER_HEIGHT } else { WINDOW_HEADER_HEIGHT }
}

/// Windows 11 draws its caption buttons 46 wide over the title bar.
pub const CAPTION_BUTTON_WIDTH: f32 = 46.0;
/// The traffic lights span 9 to 69 of the hidden 32 tall bar on macOS.
pub const MACOS_TRAFFIC_LIGHTS_AREA: (f32, f32) = (78.0, 32.0);

/// `defaultWindowSize` — four dashboard columns beside the expanded sidebar.
pub const DEFAULT_WINDOW_SIZE: (f32, f32) = (1280.0, 880.0);
pub const MIN_WINDOW_SIZE: (f32, f32) = (380.0, 400.0);

/// `pageToolbarHeight` — a page's app bar; `appBarContentGap` follows it.
pub const PAGE_TOOLBAR_HEIGHT: f32 = 72.0;
pub const APP_BAR_CONTENT_GAP: f32 = 12.0;

/// prism_ui `NavigationSidebar` (sidebar.dart).
pub const SIDEBAR_COMPACT_WIDTH: f32 = 48.0;
pub const SIDEBAR_EXPANDED_WIDTH: f32 = 220.0;
pub const SIDEBAR_ITEM_SIZE: f32 = 40.0;
pub const SIDEBAR_ITEM_GAP: f32 = 4.0;
pub const SIDEBAR_TOGGLE_GAP: f32 = 8.0;
pub const SIDEBAR_VERTICAL_INSET: f32 = 4.0;
pub const SIDEBAR_MAX_SIDE_INSET: f32 = 12.0;
pub const SIDEBAR_ICON_SIZE: f32 = 24.0;
pub const SIDEBAR_LABEL_GAP: f32 = 12.0;
pub const SIDEBAR_INDICATOR_WIDTH: f32 = 3.0;
pub const SIDEBAR_INDICATOR_HEIGHT: f32 = 16.0;
pub const SIDEBAR_ITEM_RADIUS: f32 = 10.0;

/// `NavigationBar` — the docked bar a window's tabs stand on.
pub const NAV_BAR_HEIGHT: f32 = 80.0;
pub const NAV_INDICATOR: (f32, f32) = (64.0, 32.0);

/// `ListInsets.forWidth` — iOS sets these by the width of the view.
pub fn list_insets(width: f32) -> (f32, f32) {
    // (margin, leading)
    if width > 402.0 {
        (20.0, 20.0)
    } else if width >= 400.0 {
        (20.0, 16.0)
    } else {
        (16.0, 16.0)
    }
}

pub const LIST_SECTION_GAP: f32 = 35.0;
pub const LIST_HEADER_GAP: f32 = 6.0;
pub const INFO_SECTION_SPACING: f32 = 16.0;
pub const INFO_SECTION_CONTENT_GAP: f32 = 8.0;
pub const LIST_ROW_MIN_HEIGHT: f32 = 44.0;
pub const LIST_ROW_VERTICAL_PADDING: f32 = 15.5;
pub const LIST_TWO_LINE_ROW_VERTICAL_PADDING: f32 = 10.0;
pub const LIST_BADGE_SIZE: f32 = 30.0;
pub const LIST_BADGE_GLYPH_SIZE: f32 = 20.0;
pub const LIST_BADGE_TITLE_GAP: f32 = 12.0;
pub const BASE_INFO_EDGE_INSETS: f32 = 16.0;
pub const VIEW_SWITCHER_HEIGHT: f32 = 44.0;
pub const FOOTNOTE_GLYPH_SIZE: f32 = 14.0;

/// `listRowExtent` — a row stands its title, an optional subtitle and padding.
pub fn list_row_extent(title: f32, subtitle: Option<f32>) -> f32 {
    let padding = match subtitle {
        Some(_) => LIST_TWO_LINE_ROW_VERTICAL_PADDING,
        None => LIST_ROW_VERTICAL_PADDING,
    };
    LIST_ROW_MIN_HEIGHT.max(title + subtitle.unwrap_or(0.0) + 2.0 * padding)
}

/// `TonalButtonSize` (button.dart): (button, icon).
pub const BUTTON_BAR: (f32, f32) = (44.0, 24.0);
pub const BUTTON_SECTION: (f32, f32) = (36.0, 20.0);
pub const BUTTON_COMPACT: (f32, f32) = (32.0, 20.0);

/// `Switch` — the M3 track and thumb (switch.dart).
pub const SWITCH_TRACK: (f32, f32) = (52.0, 32.0);
pub const SWITCH_THUMB: f32 = 24.0;
pub const SWITCH_EDGE_INSET: f32 = 4.0;

/// `Card.minimumSize` and its default corner.
pub const CARD_MIN_SIZE: (f32, f32) = (64.0, 40.0);
pub const COMMON_CARD_ICON_SIZE: f32 = 20.0;

// ---- layout --------------------------------------------------------------

pub const MAX_MOBILE_WIDTH: f32 = 600.0;
pub const MAX_LAPTOP_WIDTH: f32 = 840.0;

/// `getViewMode`; the sidebar only expands in the desktop range.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ViewMode {
    Mobile,
    Laptop,
    Desktop,
}

pub fn view_mode(width: f32) -> ViewMode {
    if width <= MAX_MOBILE_WIDTH {
        ViewMode::Mobile
    } else if width <= MAX_LAPTOP_WIDTH {
        ViewMode::Laptop
    } else {
        ViewMode::Desktop
    }
}

/// `canExpandSidebar` — labels wait for the desktop range.
pub fn can_expand_sidebar(mode: ViewMode) -> bool {
    mode == ViewMode::Desktop
}

/// `cardSpacingOf`
pub fn card_spacing(mode: ViewMode) -> f32 {
    match mode {
        ViewMode::Mobile => 8.0,
        ViewMode::Laptop => 12.0,
        ViewMode::Desktop => 16.0,
    }
}

/// `DashboardDensity` breakpoints (lib/views/dashboard/layout.dart).
pub const DENSITY_MIN_DESKTOP_WIDTH: f32 = 640.0;
pub const DENSITY_MIN_FOUR_COLUMN_WIDTH: f32 = 860.0;
pub const DENSITY_MIN_STANDARD_FOUR_COLUMN_WIDTH: f32 = 1040.0;
pub const DENSITY_MIN_STANDARD_HEIGHT: f32 = 824.0;
pub const DENSITY_MOBILE_MAX_WIDTH: f32 = 560.0;

/// `dashboardColumnsOf`
pub fn dashboard_columns(width: f32) -> usize {
    if width < DENSITY_MIN_FOUR_COLUMN_WIDTH { 2 } else { 4 }
}

/// `dashboardMobileSideOf`
pub fn dashboard_mobile_side(width: f32) -> f32 {
    ((width - DENSITY_MOBILE_MAX_WIDTH) / 2.0).max(16.0)
}

/// `DashboardDensity` — compact shrinks type, tiles and the start button.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Density {
    Standard,
    Compact,
    Mobile,
}

impl Density {
    pub fn of(width: f32, height: f32) -> Self {
        if width < DENSITY_MIN_DESKTOP_WIDTH {
            return Density::Mobile;
        }
        let narrow_columns = dashboard_columns(width) == 4
            && width < DENSITY_MIN_STANDARD_FOUR_COLUMN_WIDTH;
        if narrow_columns || height < DENSITY_MIN_STANDARD_HEIGHT {
            Density::Compact
        } else {
            Density::Standard
        }
    }

    pub fn is_desktop(self) -> bool {
        self != Density::Mobile
    }

    pub fn is_compact(self) -> bool {
        self == Density::Compact
    }
}

/// `DashboardRowHeights` — the heights the desktop grids give their rows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RowHeights {
    pub top: f32,
    pub control: f32,
    pub middle: f32,
    pub summary: f32,
}

impl RowHeights {
    pub fn of(density: Density, scale: f32) -> Self {
        let compact = density.is_compact();
        Self {
            top: (if compact { 176.0 } else { 208.0 }) * scale,
            control: (if compact { 56.0 } else { 64.0 }) * scale,
            middle: (if compact { 152.0 } else { 176.0 }) * scale,
            summary: (if compact { 112.0 } else { 120.0 }) * scale,
        }
    }
}

/// `dashboardCardPadding(density)` as (start, top, end, bottom).
pub fn dashboard_card_padding(density: Density) -> (f32, f32, f32, f32) {
    match density {
        Density::Standard => (22.0, 20.0, 22.0, 20.0),
        Density::Compact => (20.0, 16.0, 20.0, 16.0),
        Density::Mobile => (20.0, 18.0, 20.0, 18.0),
    }
}

pub fn dashboard_card_radius(density: Density) -> f32 {
    if density.is_desktop() {
        dash_corner::DESKTOP_CARD
    } else {
        dash_corner::MOBILE_CARD
    }
}

/// The dashboard grid (lib/views/dashboard/dashboard.dart).
pub const MAX_COLUMN_WIDTH: f32 = 440.0;
pub const GRID_COLUMNS: usize = 4;
pub const DIM_ALPHA: f32 = 0.55;
/// `_desktopPaddingOf` less its top, which a page's app bar sets.
pub const DASHBOARD_PADDING_START: f32 = 16.0;
pub const DASHBOARD_PADDING_END: f32 = 24.0;
pub const DASHBOARD_PADDING_BOTTOM: f32 = 24.0;

/// `getProxiesColumns` — a tight layout adds a column, a loose one drops one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProxiesLayout {
    Tight,
    Standard,
    Loose,
}

pub fn proxies_columns(view_width: f32, layout: ProxiesLayout) -> usize {
    let columns = ((view_width / 250.0).ceil() as usize).max(2);
    match layout {
        ProxiesLayout::Tight => columns + 1,
        ProxiesLayout::Standard => columns,
        ProxiesLayout::Loose => columns.saturating_sub(1),
    }
}

/// `getGroupColumns` — groups sit one, two or three across (proxies/common.dart).
pub fn group_columns(mode: ViewMode, width: f32, gap: f32) -> usize {
    if mode == ViewMode::Mobile {
        return 1;
    }
    (((width + gap) / (360.0 + gap)).floor() as usize).clamp(1, 3)
}

pub const PROXY_GRID_SPACING: f32 = 8.0;
/// The height a proxy card's row takes, by `ProxyCardType`.
pub const PROXY_ROW_EXTENT: f32 = 92.0;
/// `listHeaderHeight` — a group header's callout, caption and 20 of air.
pub const LIST_HEADER_HEIGHT: f32 = 61.0;

pub const PROFILE_ITEM_MIN_WIDTH: f32 = 300.0;
pub const PROFILES_MAX_COLUMNS: usize = 3;

/// `getProfilesColumns`
pub fn profiles_columns(view_width: f32, spacing: f32) -> usize {
    let columns = (view_width + spacing) / (PROFILE_ITEM_MIN_WIDTH + spacing);
    (columns.floor() as usize).clamp(1, PROFILES_MAX_COLUMNS)
}

// ---- lists, logs, usage --------------------------------------------------

pub const DELAY_TEST_GUARD_SECS: u64 = 30;
pub const MAX_CONCURRENT_DELAY_TESTS: usize = 32;
pub const DEFAULT_TEST_URL: &str = "https://www.gstatic.com/generate_204";
pub const DEFAULT_DELAY_TEST_TIMEOUT_MS: u32 = 8000;

pub const MAX_LOGS: usize = 1024;
pub const MAX_REQUESTS: usize = 2000;

/// `views/logs.dart` table geometry.
pub const LOG_ROW_HEIGHT: f32 = 40.0;
pub const LOG_CELL_INSET: f32 = 10.0;
pub const LOG_TABLE_CORNER: f32 = 12.0;
/// (time, level, source); content takes what is left.
pub const LOG_COLUMN_WIDTHS: (f32, f32, f32) = (100.0, 104.0, 152.0);

/// `views/usage/usage.dart` and `usage_summary.dart`.
pub const USAGE_TWO_COLUMN_WIDTH: f32 = 840.0;
pub const USAGE_PERIODS_WIDTH: f32 = 300.0;
pub const USAGE_RING_SIZE: f32 = 76.0;
pub const USAGE_BAR_MAX_WIDTH: (f32, f32) = (28.0, 44.0);
pub const USAGE_BAR_DIM_ALPHA: f32 = 0.35;
pub const USAGE_BAR_MIN_HEIGHT: f32 = 3.0;
pub const USAGE_BAR_SPACING: ((f32, f32), (f32, f32)) = ((3.0, 6.0), (14.0, 28.0));
pub const USAGE_BARS_HEIGHT: (f32, f32) = (132.0, 202.0);
pub const USAGE_RANK_BAR_HEIGHT: f32 = 4.0;
pub const USAGE_RANK_VERTICAL_PADDING: f32 = 11.0;
pub const USAGE_SIDE_WIDTH: f32 = 280.0;
pub const USAGE_BLOCK_SPACING: f32 = 14.0;

/// `trafficSampleLength` — points in the dashboard's speed chart.
pub const TRAFFIC_SAMPLE_LENGTH: usize = 30;
/// `_minSpeedScale` — the chart never scales below 8 KB/s.
pub const MIN_SPEED_SCALE: f64 = 8.0 * 1024.0;
pub const SPEED_CHART_HEIGHT: (f32, f32) = (62.0, 88.0);

// ---- shadows -------------------------------------------------------------

/// A CSS blur is twice its sigma, while a blur radius `r` is a sigma of
/// `0.577 r + 0.5`; each shadow goes through this so it renders true.
pub fn css_blur(css_blur: f32) -> f32 {
    if css_blur <= 1.0 {
        0.0
    } else {
        (css_blur / 2.0 - 0.5) / 0.57735
    }
}

/// The dashboard's shadows: `e1` a card, `e2` a raised sheet, `mark` a badge.
/// Each entry is (alpha, y, css blur, spread).
pub const SHADOW_E1_LIGHT: [(u32, f32, f32, f32); 3] = [(0x0D, 0.5, 1.0, 0.0), (0x0A, 2.0, 6.0, 0.0), (0x17, 12.0, 32.0, -6.0)];
pub const SHADOW_E1_DARK: [(u32, f32, f32, f32); 2] = [(0x80, 1.0, 2.0, 0.0), (0x8C, 10.0, 28.0, -6.0)];
pub const SHADOW_E2_LIGHT: [(u32, f32, f32, f32); 3] = [(0x0F, 1.0, 3.0, 0.0), (0x14, 10.0, 24.0, 0.0), (0x38, 32.0, 64.0, -12.0)];
pub const SHADOW_E2_DARK: [(u32, f32, f32, f32); 2] = [(0x80, 2.0, 6.0, 0.0), (0xB3, 32.0, 64.0, -12.0)];
pub const SHADOW_MARK_LIGHT: [(u32, f32, f32, f32); 2] = [(0x14, 1.0, 2.0, 0.0), (0x24, 4.0, 10.0, 0.0)];
pub const SHADOW_MARK_DARK: [(u32, f32, f32, f32); 2] = [(0x36, 1.0, 2.0, 0.0), (0x5C, 4.0, 10.0, 0.0)];

/// The start button's shadow (`_MorphPainter`).
pub const SHADOW_START: (f32, f32, f32) = (0.3, 6.0, 14.0);
