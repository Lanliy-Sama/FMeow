//! Application shell — port of `lib/pages/home.dart` over prism_ui's
//! `NavigationSidebar` and `NavigationBar`, with the window chrome metrics
//! of `lib/common/layout.dart`: a 32 tall drag strip with 46 wide caption
//! buttons (traffic lights on macOS), a 48/220 sidebar that only widens in
//! the desktop range, and the docked bar a phone's tabs stand on.

use std::collections::HashSet;
use std::time::Duration;

use gpui::prelude::FluentBuilder as _;
use gpui::{
    div, ease_out_quint, point, px, rgba, size, Animation, AnimationExt, AnyElement, App,
    Application, AppContext, Bounds, Context, Div, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, ScrollHandle, Stateful, StatefulInteractiveElement, Styled, Task,
    Timer, TitlebarOptions, Window, WindowAppearance, WindowBounds, WindowControlArea,
    WindowBackgroundAppearance, WindowDecorations, WindowOptions,
};

use crate::icons::{self, Glyph};
use crate::meow::runtime::{self, Handle};
use crate::meow::snapshot::{Command, Snapshot};
use crate::theme::{self, AppTextStyle, SurfaceLevel, Theme, Typo, ViewMode};
use crate::ui;
use crate::views;

/// A page of the navigation (`PageLabel`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Dashboard,
    Proxies,
    Profiles,
    Requests,
    Usage,
    Tools,
    Resources,
    Logs,
}

/// The desktop sidebar, in the order of `Navigation.getItems` for a desktop
/// with traffic statistics on and the log page closed.
pub const MAIN_PAGES: [Page; 6] = [
    Page::Dashboard,
    Page::Proxies,
    Page::Profiles,
    Page::Requests,
    Page::Usage,
    Page::Tools,
];

/// The pages that live in Tools' first section (`moreToolsSelectorState`).
pub const MORE_PAGES: [Page; 2] = [Page::Resources, Page::Logs];

/// The phone's bar — `NavigationItemMode.mobile`.
pub const MOBILE_PAGES: [Page; 4] = [Page::Dashboard, Page::Proxies, Page::Profiles, Page::Tools];

impl Page {
    pub fn glyph(self) -> Glyph {
        match self {
            Page::Dashboard => icons::DASHBOARD,
            Page::Proxies => icons::PROXIES,
            Page::Profiles => icons::PROFILES,
            Page::Requests => icons::REQUESTS,
            Page::Usage => icons::DATA_USAGE,
            Page::Tools => icons::TOOLS,
            Page::Resources => icons::RESOURCES,
            Page::Logs => icons::LOGS,
        }
    }

    /// `PageLabel` as l10n_zh names it.
    pub fn title(self) -> &'static str {
        match self {
            Page::Dashboard => "仪表盘",
            Page::Proxies => "代理",
            Page::Profiles => "配置",
            Page::Requests => "请求",
            Page::Usage => "流量使用",
            Page::Tools => "工具",
            Page::Resources => "资源",
            Page::Logs => "日志",
        }
    }

    /// A stable ordinal for animation keys.
    pub fn index(self) -> usize {
        match self {
            Page::Dashboard => 0,
            Page::Proxies => 1,
            Page::Profiles => 2,
            Page::Requests => 3,
            Page::Usage => 4,
            Page::Tools => 5,
            Page::Resources => 6,
            Page::Logs => 7,
        }
    }
}

/// `UsagePeriod`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UsagePeriod {
    Day,
    Week,
    Month,
}

impl UsagePeriod {
    pub fn title(self) -> &'static str {
        match self {
            UsagePeriod::Day => "日",
            UsagePeriod::Week => "周",
            UsagePeriod::Month => "月",
        }
    }

    pub fn index(self) -> usize {
        match self {
            UsagePeriod::Day => 0,
            UsagePeriod::Week => 1,
            UsagePeriod::Month => 2,
        }
    }

    pub fn from_index(index: usize) -> Self {
        match index {
            1 => UsagePeriod::Week,
            2 => UsagePeriod::Month,
            _ => UsagePeriod::Day,
        }
    }

    /// How many bars a range holds: 24 hours, 7 days, 30 days.
    pub fn bars(self) -> usize {
        match self {
            UsagePeriod::Day => 24,
            UsagePeriod::Week => 7,
            UsagePeriod::Month => 30,
        }
    }
}

/// The pages Tools opens (`ListItem.open`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ToolsPage {
    General,
    Tun,
    Theme,
    About,
    Disclaimer,
    Developer,
    Advanced,
    Language,
    Backup,
    Hotkey,
}

impl ToolsPage {
    pub fn title(self) -> &'static str {
        match self {
            ToolsPage::General => "常规",
            ToolsPage::Tun => "TUN 模式",
            ToolsPage::Theme => "主题",
            ToolsPage::About => "关于",
            ToolsPage::Disclaimer => "免责声明",
            ToolsPage::Developer => "开发者模式",
            ToolsPage::Advanced => "高级配置",
            ToolsPage::Language => "语言",
            ToolsPage::Backup => "备份与恢复",
            ToolsPage::Hotkey => "快捷键管理",
        }
    }
}

/// What a page is laid out by for one frame.
pub struct Frame {
    /// The width beside the sidebar.
    pub width: f32,
    pub height: f32,
    pub theme: Theme,
    pub mode: ViewMode,
    pub macos: bool,
}

impl Frame {
    pub fn mobile(&self) -> bool {
        self.mode == ViewMode::Mobile
    }

    /// The drag strip over the page; macOS keeps its traffic lights instead.
    pub fn window_header(&self) -> f32 {
        if self.macos { 0.0 } else { theme::WINDOW_HEADER_HEIGHT }
    }
}

/// The add-subscription dialog (`profiles/add.dart`): two line editors driven
/// by key events — a profile's name and URL are ASCII, so no IME is needed.
#[derive(Clone)]
pub struct AddDialog {
    pub name: String,
    pub url: String,
    /// 0 edits the name, 1 the URL.
    pub field: usize,
    /// When editing, the subscription's original name (removed on confirm).
    pub editing: Option<String>,
    pub name_focus: FocusHandle,
    pub url_focus: FocusHandle,
}

impl AddDialog {
    pub fn new(cx: &Context<AppShell>) -> Self {
        Self {
            name: String::new(),
            url: String::new(),
            field: 0,
            editing: None,
            name_focus: cx.focus_handle(),
            url_focus: cx.focus_handle(),
        }
    }

    /// Prefilled for renaming an existing subscription.
    pub fn edit(cx: &Context<AppShell>, name: &str, url: &str) -> Self {
        Self {
            name: name.to_string(),
            url: url.to_string(),
            field: 0,
            editing: Some(name.to_string()),
            name_focus: cx.focus_handle(),
            url_focus: cx.focus_handle(),
        }
    }
}

pub struct AppShell {
    pub handle: Handle,
    pub snapshot: Snapshot,
    pub page: Page,
    pub seed: u32,
    /// `None` follows the system (`ThemeMode.system`).
    pub theme_dark: Option<bool>,
    pub pure_black: bool,
    pub theme: Theme,
    pub sidebar_expanded: bool,
    /// 0 compact, 1 expanded — the pane animates over 250 ms.
    pub sidebar_progress: f32,
    pub sidebar_animating: bool,
    pub selected_group: usize,
    /// The groups whose members are folded away on the proxies page.
    pub expanded: HashSet<String>,
    /// `delayTestingGroupsProvider`.
    pub testing: HashSet<String>,
    pub log_filter: &'static str,
    pub logs_paused: bool,
    pub usage_period: UsagePeriod,
    pub usage_offset: usize,
    pub usage_selected: Option<usize>,
    /// 0 = hosts, 1 = policies, 2 = interfaces.
    pub usage_dimension: usize,
    /// 0 = default, 1 = delay, 2 = name.
    pub proxy_sort: usize,
    /// 0 = tight, 1 = standard, 2 = loose.
    pub proxy_layout: usize,
    /// Hide timed-out proxy nodes.
    pub hide_timeout_proxies: bool,
    pub tools_page: Option<ToolsPage>,
    /// `networkSettingProvider.systemProxy` — the app's own switch.
    pub system_proxy: bool,
    /// Whether the OS starts the app on login.
    pub autostart: bool,
    /// Liquid glass: blurred window with translucent surfaces.
    pub glass: bool,
    /// 0 = none, 1 = standard, 2 = ultra.
    pub glass_mode: usize,
    /// True for the floating bottom bar, false for docked.
    pub floating_bar: bool,
    /// 0 = slide, 1 = fade.
    pub tab_animation: usize,
    pub sidebar_blur: bool,
    pub filled_icons: bool,
    /// The selected locale code (`zh`, `en`, …).
    pub locale: String,
    pub editing: bool,
    /// The open add-subscription dialog, if any.
    pub dialog: Option<AddDialog>,
    /// The dashboard slots that are switched off (`widgetRegistry`).
    pub hidden_slots: HashSet<&'static str>,
    /// The dashboard's slot order; empty follows `SLOTS`.
    pub slot_order: Vec<&'static str>,
    /// Whether the dashboard's slot sheet is open.
    pub slot_sheet: bool,
    /// Whether the persisted settings blob has been applied this run.
    settings_loaded: bool,
    /// When the kernel was last seen — the status card's run time.
    pub connected_at: Option<std::time::Instant>,
    pub scroll: ScrollHandle,
    _pump: Task<()>,
}

pub fn app_shell(cx: &mut Context<AppShell>) -> AppShell {
    let handle = runtime::spawn(runtime::endpoint(), runtime::secret());
    let pump = {
        let snapshots = handle.snapshots.clone();
        cx.spawn(async move |this, cx| {
            loop {
                match snapshots.recv_async().await {
                    Ok(snapshot) => {
                        let _ = this.update(cx, |view, cx| view.apply(snapshot, cx));
                    }
                    Err(_) => {
                        Timer::after(Duration::from_secs(1)).await;
                    }
                }
            }
        })
    };
    AppShell {
        handle,
        snapshot: Snapshot::default(),
        page: Page::Dashboard,
        seed: theme::SEEDS[0],
        theme_dark: None,
        pure_black: false,
        theme: Theme::new(theme::SEEDS[0], false, false),
        sidebar_expanded: true,
        sidebar_progress: 1.0,
        sidebar_animating: false,
        selected_group: 0,
        expanded: HashSet::new(),
        testing: HashSet::new(),
        log_filter: "all",
        logs_paused: false,
        usage_period: UsagePeriod::Day,
        usage_offset: 0,
        usage_selected: None,
        usage_dimension: 0,
        proxy_sort: 0,
        proxy_layout: 1,
        hide_timeout_proxies: false,
        tools_page: None,
        system_proxy: false,
        autostart: crate::meow::process::autostart_enabled(),
        glass: true,
        glass_mode: 1,
        floating_bar: true,
        tab_animation: 0,
        sidebar_blur: true,
        filled_icons: false,
        locale: "zh".to_string(),
        editing: false,
        dialog: None,
        hidden_slots: HashSet::new(),
        slot_order: Vec::new(),
        slot_sheet: false,
        settings_loaded: false,
        connected_at: None,
        scroll: ScrollHandle::new(),
        _pump: pump,
    }
}

impl ToolsPage {
    /// `_getSettingList` order, then the pages of `_getOtherList`.
    pub const ALL: [ToolsPage; 10] = [
        ToolsPage::Language,
        ToolsPage::Theme,
        ToolsPage::Hotkey,
        ToolsPage::Backup,
        ToolsPage::Advanced,
        ToolsPage::General,
        ToolsPage::Tun,
        ToolsPage::Disclaimer,
        ToolsPage::Developer,
        ToolsPage::About,
    ];
}

impl AppShell {
    fn apply(&mut self, mut snapshot: Snapshot, cx: &mut Context<Self>) {
        if snapshot.connected && !self.snapshot.connected {
            self.connected_at = Some(std::time::Instant::now());
        } else if !snapshot.connected {
            self.connected_at = None;
        }
        if !self.settings_loaded {
            self.load_settings(&snapshot.settings);
        }
        if self.logs_paused {
            // Frozen while paused: keep what is on screen.
            snapshot.logs = std::mem::take(&mut self.snapshot.logs);
        }
        self.snapshot = snapshot;
        cx.notify();
    }

    /// Take the persisted settings once, when the runtime first reports them.
    fn load_settings(&mut self, settings: &serde_json::Value) {
        if !settings.is_object() {
            return;
        }
        self.settings_loaded = true;
        self.theme_dark = match settings.get("theme_dark") {
            Some(serde_json::Value::Bool(value)) => Some(*value),
            _ => None,
        };
        self.pure_black = settings.get("pure_black").and_then(serde_json::Value::as_bool).unwrap_or(false);
        self.glass = settings.get("glass").and_then(serde_json::Value::as_bool).unwrap_or(true);
        self.glass_mode = settings.get("glass_mode").and_then(serde_json::Value::as_u64).map(|v| v as usize).unwrap_or(1);
        self.floating_bar = settings.get("floating_bar").and_then(serde_json::Value::as_bool).unwrap_or(true);
        self.tab_animation = settings.get("tab_animation").and_then(serde_json::Value::as_u64).map(|v| v as usize).unwrap_or(0);
        self.sidebar_blur = settings.get("sidebar_blur").and_then(serde_json::Value::as_bool).unwrap_or(true);
        self.filled_icons = settings.get("filled_icons").and_then(serde_json::Value::as_bool).unwrap_or(false);
        self.usage_dimension = settings.get("usage_dimension").and_then(serde_json::Value::as_u64).map(|v| v as usize).unwrap_or(0);
        self.proxy_sort = settings.get("proxy_sort").and_then(serde_json::Value::as_u64).map(|v| v as usize).unwrap_or(0);
        self.proxy_layout = settings.get("proxy_layout").and_then(serde_json::Value::as_u64).map(|v| v as usize).unwrap_or(1);
        self.hide_timeout_proxies = settings.get("hide_timeout_proxies").and_then(serde_json::Value::as_bool).unwrap_or(false);
        self.locale = settings
            .get("locale")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("zh")
            .to_string();
        self.seed = settings
            .get("seed")
            .and_then(serde_json::Value::as_u64)
            .map(|value| value as u32)
            .unwrap_or(theme::SEEDS[0]);
        if let Some(serde_json::Value::Array(slots)) = settings.get("hidden_slots") {
            self.hidden_slots = slots
                .iter()
                .filter_map(|value| value.as_str())
                // The slot keys are static; leak the handful of small strings.
                .map(|text| -> &'static str { Box::leak(text.to_string().into_boxed_str()) })
                .collect();
        }
        if let Some(serde_json::Value::Array(order)) = settings.get("slot_order") {
            self.slot_order = order
                .iter()
                .filter_map(|value| value.as_str())
                .map(|text| -> &'static str { Box::leak(text.to_string().into_boxed_str()) })
                .collect();
        }
        self.log_filter = match settings.get("log_filter").and_then(serde_json::Value::as_str) {
            Some("debug") => "debug",
            Some("info") => "info",
            Some("warning") => "warning",
            Some("error") => "error",
            _ => "all",
        };
    }

    /// Persist the settings the kernel holds for this dashboard.
    pub fn save_settings(&self) {
        let mut slots: Vec<&str> = self.hidden_slots.iter().copied().collect();
        slots.sort_unstable();
        let value = serde_json::json!({
            "theme_dark": self.theme_dark,
            "pure_black": self.pure_black,
            "seed": self.seed,
            "hidden_slots": slots,
            "slot_order": self.slot_order,
            "glass": self.glass,
            "glass_mode": self.glass_mode,
            "floating_bar": self.floating_bar,
            "tab_animation": self.tab_animation,
            "usage_dimension": self.usage_dimension,
            "proxy_sort": self.proxy_sort,
            "proxy_layout": self.proxy_layout,
            "hide_timeout_proxies": self.hide_timeout_proxies,
            "sidebar_blur": self.sidebar_blur,
            "filled_icons": self.filled_icons,
            "locale": self.locale,
            "log_filter": self.log_filter,
        });
        self.send(Command::StoreSettings(value));
    }

    /// The slots in display order: the saved order, then anything unlisted.
    pub fn effective_order(&self) -> Vec<&'static str> {
        let mut names: Vec<&'static str> = crate::views::dashboard::SLOTS.iter().map(|(key, _)| *key).collect();
        let mut order = Vec::new();
        for key in self.slot_order.iter().copied() {
            if let Some(at) = names.iter().position(|name| *name == key) {
                order.push(names.remove(at));
            }
        }
        order.extend(names);
        order
    }

    /// Swap a slot with its neighbour in the effective order.
    pub fn move_slot(&mut self, index: usize, delta: isize, cx: &mut Context<Self>) {
        let mut order = self.effective_order();
        let target = index as isize + delta;
        if target < 0 || target >= order.len() as isize {
            return;
        }
        order.swap(index, target as usize);
        self.slot_order = order;
        self.save_settings();
        cx.notify();
    }

    pub fn send(&self, command: Command) {
        self.handle.send(command);
    }

    pub fn navigate(&mut self, page: Page, cx: &mut Context<Self>) {
        if self.page != page || self.tools_page.is_some() {
            self.page = page;
            self.tools_page = None;
            self.editing = false;
            self.dialog = None;
            self.slot_sheet = false;
            cx.notify();
        }
    }

    /// `profiles/add.dart`'s confirm: a name and URL must both be present;
    /// an edit removes the original subscription first.
    pub fn confirm_add(&mut self) {
        let Some(dialog) = self.dialog.as_ref() else { return };
        let (name, url) = (dialog.name.trim().to_string(), dialog.url.trim().to_string());
        let original = dialog.editing.clone();
        if name.is_empty() || url.is_empty() {
            return;
        }
        if let Some(original) = original {
            self.send(Command::RemoveSubscription(original));
        }
        self.send(Command::AddSubscription { name, url });
        self.dialog = None;
    }

    fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.sidebar_expanded = !self.sidebar_expanded;
        cx.notify();
        if self.sidebar_animating {
            return;
        }
        self.sidebar_animating = true;
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_millis(16)).await;
                let settled = this
                    .update(cx, |view, cx| {
                        let target = if view.sidebar_expanded { 1.0 } else { 0.0 };
                        let step = if view.sidebar_progress < target { 0.1 } else { -0.1 };
                        view.sidebar_progress = (view.sidebar_progress + step).clamp(0.0, 1.0);
                        cx.notify();
                        view.sidebar_progress == target
                    })
                    .unwrap_or(true);
                if settled {
                    break;
                }
            }
            let _ = this.update(cx, |view, _| view.sidebar_animating = false);
        })
        .detach();
    }
}

impl gpui::Render for AppShell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let width = f32::from(window.viewport_size().width);
        let height = f32::from(window.viewport_size().height);
        let macos = cfg!(target_os = "macos");
        let dark = self.theme_dark.unwrap_or(matches!(
            window.appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        ));
        let mut theme = Theme::with_glass_level(self.seed, dark, self.pure_black, self.glass_mode);
        theme.sidebar_blur = self.sidebar_blur;
        self.theme = theme;
        let theme = self.theme;
        let mode = theme::view_mode(width);
        let mobile = mode == ViewMode::Mobile;
        let expanded = !mobile && theme::can_expand_sidebar(mode) && self.sidebar_expanded;
        let progress = if expanded { self.sidebar_progress } else { 0.0 };
        let sidebar_width = if mobile { 0.0 } else { 48.0 + 172.0 * progress };
        let frame = Frame {
            width: width - sidebar_width,
            height,
            theme,
            mode,
            macos,
        };
        let tools_title = self.tools_page.map_or(Page::Tools.title(), ToolsPage::title);
        let (page, title, actions): (AnyElement, &str, Vec<AnyElement>) = match self.page {
            Page::Dashboard => (
                views::dashboard::render(self, &frame, cx),
                Page::Dashboard.title(),
                views::dashboard::actions(self, &frame, cx),
            ),
            Page::Proxies => (
                views::proxies::render(self, &frame, cx),
                Page::Proxies.title(),
                views::proxies::actions(self, &frame, cx),
            ),
            Page::Profiles => (
                views::profiles::render(self, &frame, cx),
                Page::Profiles.title(),
                views::profiles::actions(self, &frame, cx),
            ),
            Page::Requests => (
                views::requests::render(self, &frame, cx),
                Page::Requests.title(),
                views::requests::actions(self, &frame, cx),
            ),
            Page::Usage => (views::usage::render(self, &frame, cx), Page::Usage.title(), Vec::new()),
            Page::Tools => (
                views::tools::render(self, &frame, cx),
                tools_title,
                views::tools::actions(self, &frame, cx),
            ),
            Page::Resources => (views::resources::render(self, &frame, cx), Page::Resources.title(), Vec::new()),
            Page::Logs => (
                views::logs::render(self, &frame, cx),
                Page::Logs.title(),
                views::logs::actions(self, &frame, cx),
            ),
        };
        let header = frame.window_header();

        let mut main = div()
            .flex_1()
            .min_w(px(0.0))
            .h_full()
            .flex()
            .flex_col()
            .bg(theme.page())
            .pt(px(header))
            .child({
                let content = ui::page(title, page, actions, &theme, frame.width);
                let key = ("page-transition", self.page.index());
                if self.tab_animation == 1 {
                    content.with_animation(
                        key,
                        Animation::new(Duration::from_millis(180)).with_easing(ease_out_quint()),
                        |page, delta| page.opacity(delta),
                    )
                } else {
                    content.with_animation(
                        key,
                        Animation::new(Duration::from_millis(180)).with_easing(ease_out_quint()),
                        |page, delta| page.opacity(0.55 + 0.45 * delta).pl(px((1.0 - delta) * 14.0)),
                    )
                }
            });
        if mobile {
            main = main.child(self.mobile_bar(&frame, cx));
        }

        let mut root = div()
            .size_full()
            .relative()
            .flex()
            .flex_row()
            .bg(theme.page())
            .text_color(theme.text())
            .typo(AppTextStyle::Subheadline, false, theme.text());
        if !mobile {
            root = root.child(self.sidebar(&frame, progress, cx));
        }
        root = root.child(main);
        if header > 0.0 {
            root = root.child(window_header(&frame));
        }
        if let Some(dialog) = self.dialog.clone() {
            root = root.child(self.add_dialog(&dialog, &frame, window, cx));
        }
        if self.slot_sheet {
            root = root.child(self.slot_sheet(&frame, cx));
        }
        root
    }
}

impl AppShell {
    /// The modal for adding a subscription: a dimmed plate over a 420 card
    /// with the name and URL line editors, and the cancel/confirm row.
    fn add_dialog(&self, dialog: &AddDialog, frame: &Frame, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = &frame.theme;
        let secondary = theme.text_secondary();
        match dialog.field {
            0 => dialog.name_focus.focus(window),
            _ => dialog.url_focus.focus(window),
        }
        let on_key = |view: &mut AppShell, event: &KeyDownEvent, _window: &mut Window, cx: &mut Context<AppShell>| {
            let Some(dialog) = view.dialog.as_mut() else { return };
            let key = event.keystroke.key.as_str();
            let target = if dialog.field == 0 { &mut dialog.name } else { &mut dialog.url };
            match key {
                "backspace" => {
                    target.pop();
                }
                "enter" => {
                    if dialog.field == 0 {
                        dialog.field = 1;
                    } else {
                        view.confirm_add();
                    }
                }
                "escape" => view.dialog = None,
                "tab" => dialog.field = 1 - dialog.field,
                _ => {
                    if let Some(text) = event.keystroke.key_char.as_deref() {
                        for ch in text.chars().filter(|ch| !ch.is_control()) {
                            target.push(ch);
                        }
                    }
                }
            }
            cx.notify();
        };
        let name_field = dialog_field(
            "dialog-name",
            "名称",
            "我的订阅",
            &dialog.name,
            dialog.field == 0,
            &dialog.name_focus,
            theme,
            cx,
            on_key,
        );
        let url_field = dialog_field(
            "dialog-url",
            "订阅链接",
            "https://example.com/sub?token=…",
            &dialog.url,
            dialog.field == 1,
            &dialog.url_focus,
            theme,
            cx,
            on_key,
        );
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgba(0x00000066))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .w(px(420.0))
                    .p(px(24.0))
                    .gap(px(18.0))
                    .rounded(px(theme::corner::XXL))
                    .bg(theme.card())
                    .shadow(ui::shadows(theme, ui::Shadow::E2))
                    .child(ui::line("添加配置", AppTextStyle::PageTitle, false, theme.text()))
                    .child(ui::line("内核会拉取链接并立即生效", AppTextStyle::Footnote, false, secondary))
                    .child(name_field)
                    .child(url_field)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .justify_end()
                            .gap(px(8.0))
                            .child(ui::button(
                                "dialog-cancel",
                                "取消".to_string(),
                                None,
                                theme.block(),
                                theme.text(),
                                theme.ink_over(SurfaceLevel::Block.color(&theme.scheme)),
                                theme::BUTTON_SECTION,
                                cx,
                                |view, cx| {
                                    view.dialog = None;
                                    cx.notify();
                                },
                            ))
                            .child(ui::button(
                                "dialog-confirm",
                                "添加".to_string(),
                                None,
                                theme.primary(),
                                theme.on_primary(),
                                theme.ink_over(theme.scheme.primary),
                                theme::BUTTON_SECTION,
                                cx,
                                |view, cx| {
                                    view.confirm_add();
                                    cx.notify();
                                },
                            )),
                    ),
            )
            .with_animation(
                "add-dialog-anim",
                Animation::new(Duration::from_millis(200)).with_easing(ease_out_quint()),
                |plate, delta| plate.opacity(delta),
            )
            .into_any_element()
    }

    /// `slot_sheet.dart` — every dashboard slot with its switch, over a dim.
    fn slot_sheet(&self, frame: &Frame, cx: &mut Context<Self>) -> AnyElement {
        let theme = &frame.theme;
        let secondary = theme.text_secondary();
        let rows: Vec<AnyElement> = self
            .effective_order()
            .iter()
            .enumerate()
            .filter_map(|(index, key)| {
                let (key, name) = *crate::views::dashboard::SLOTS.iter().find(|(name, _)| name == key)?;
                let shown = !self.hidden_slots.contains(key);
                Some(
                    div()
                        .id(("slot-row", index))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(12.0))
                        .min_h(px(52.0))
                        .cursor_pointer()
                        .hover(move |style| style.bg(theme.sidebar_hover()))
                        .on_click(cx.listener(move |view, _event, _window, cx| {
                            if !view.hidden_slots.remove(key) {
                                view.hidden_slots.insert(key);
                            }
                            view.save_settings();
                            cx.notify();
                        }))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.0))
                                .flex()
                                .flex_col()
                                .child(ui::line(name, AppTextStyle::Subheadline, false, theme.text()))
                                .child(ui::line(if shown { "显示" } else { "已隐藏" }, AppTextStyle::Caption1, false, secondary)),
                        )
                        .child(ui::switch(theme, shown))
                        .child(
                            div()
                                .flex()
                                .flex_none()
                                .flex_col()
                                .child(
                                    ui::icon_button(
                                        ("slot-up", index),
                                        icons::CHEVRON_UP,
                                        secondary,
                                        theme.sidebar_hover(),
                                        (24.0, 14.0),
                                        cx,
                                        move |view, cx| view.move_slot(index, -1, cx),
                                    )
                                    .on_click(cx.listener(move |_view, _event, _window, cx| cx.stop_propagation())),
                                )
                                .child(
                                    ui::icon_button(
                                        ("slot-down", index),
                                        icons::CHEVRON_DOWN,
                                        secondary,
                                        theme.sidebar_hover(),
                                        (24.0, 14.0),
                                        cx,
                                        move |view, cx| view.move_slot(index, 1, cx),
                                    )
                                    .on_click(cx.listener(move |_view, _event, _window, cx| cx.stop_propagation())),
                                ),
                        )
                        .into_any_element(),
                )
            })
            .collect();
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_end()
            .bg(rgba(0x00000066))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .w(px(340.0))
                    .h_full()
                    .max_h(px(560.0))
                    .my(px(24.0))
                    .mr(px(24.0))
                    .p(px(20.0))
                    .gap(px(6.0))
                    .rounded(px(theme::corner::XXL))
                    .bg(theme.card())
                    .shadow(ui::shadows(theme, ui::Shadow::E2))
                    .overflow_hidden()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .h(px(40.0))
                            .child(ui::line("仪表盘卡片", AppTextStyle::PageTitle, false, theme.text()))
                            .child(ui::spacer())
                            .child(ui::icon_button(
                                "slot-sheet-done",
                                icons::CHECK,
                                theme.text_secondary(),
                                theme.sidebar_hover(),
                                theme::BUTTON_COMPACT,
                                cx,
                                |view, cx| {
                                    view.slot_sheet = false;
                                    cx.notify();
                                },
                            )),
                    )
                    .child(div().id("slot-sheet-list").flex_1().min_h(px(0.0)).overflow_y_scroll().children(rows)),
            )
            .with_animation(
                "slot-sheet-anim",
                Animation::new(Duration::from_millis(200)).with_easing(ease_out_quint()),
                |plate, delta| plate.opacity(delta),
            )
            .into_any_element()
    }
}

/// One line editor of the dialog: a caption label over the value, underlined
/// in the focus color, keyed through `on_key`.
fn dialog_field(
    id: &'static str,
    label: &'static str,
    placeholder: &'static str,
    value: &str,
    focused: bool,
    handle: &FocusHandle,
    theme: &Theme,
    cx: &mut Context<AppShell>,
    on_key: impl Fn(&mut AppShell, &KeyDownEvent, &mut Window, &mut Context<AppShell>) + Copy + 'static,
) -> Stateful<Div> {
    let ink = if focused { theme.primary() } else { theme.outline_variant() };
    let (content, color) = if value.is_empty() {
        (placeholder.to_string(), theme.text_secondary())
    } else {
        (value.to_string(), theme.text())
    };
    div()
        .id(id)
        .flex()
        .flex_col()
        .gap(px(4.0))
        .min_h(px(56.0))
        .justify_center()
        .border_b_1()
        .border_color(ink)
        .track_focus(handle)
        .on_key_down(cx.listener(on_key))
        .child(ui::line(label, AppTextStyle::Caption1, false, theme.text_secondary()))
        .child(ui::line(content, AppTextStyle::Subheadline, false, color))
}

/// The 32 tall strip over everything: a drag area with the caption buttons
/// at its end (`WindowHeaderContainer`).
fn window_header(frame: &Frame) -> AnyElement {
    let theme = &frame.theme;
    let color = theme.text();
    let hover = theme.sidebar_hover();
    let close_hover = theme.error_container();
    let (width, height) = (theme::CAPTION_BUTTON_WIDTH, theme::WINDOW_HEADER_HEIGHT);
    let button = |id: &'static str, area: WindowControlArea, glyph: AnyElement, hover: gpui::Hsla| {
        div()
            .id(id)
            .window_control_area(area)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .w(px(width))
            .h(px(height))
            .cursor_pointer()
            .hover(move |style| style.bg(hover))
            .child(glyph)
    };
    let minimize = div().w(px(10.0)).h(px(1.0)).bg(color).into_any_element();
    let maximize = div()
        .size(px(10.0))
        .rounded(px(2.0))
        .border_1()
        .border_color(color)
        .into_any_element();
    let close = icons::icon(icons::CLOSE, 20.0, color).into_any_element();
    div()
        .absolute()
        .top(px(0.0))
        .left(px(0.0))
        .w_full()
        .h(px(height))
        .flex()
        .flex_row()
        .items_center()
        .justify_end()
        .window_control_area(WindowControlArea::Drag)
        .child(button("window-min", WindowControlArea::Min, minimize, hover))
        .child(button("window-max", WindowControlArea::Max, maximize, hover))
        .child(button("window-close", WindowControlArea::Close, close, close_hover))
        .into_any_element()
}

impl AppShell {
    /// prism_ui `NavigationSidebar` — compact 48, expanded 220.
    fn sidebar(&self, frame: &Frame, progress: f32, cx: &mut Context<AppShell>) -> AnyElement {
        let theme = &frame.theme;
        let compact = if frame.macos { theme::MACOS_TRAFFIC_LIGHTS_AREA.0 } else { theme::SIDEBAR_COMPACT_WIDTH };
        let side_inset = theme::SIDEBAR_MAX_SIDE_INSET.min((compact - theme::SIDEBAR_ITEM_SIZE) / 2.0);
        let item_width = compact - side_inset * 2.0;
        let icon_inset = (item_width - theme::SIDEBAR_ICON_SIZE) / 2.0;
        let row_width = theme::SIDEBAR_EXPANDED_WIDTH - side_inset * 2.0;
        let stride = theme::SIDEBAR_ITEM_SIZE + theme::SIDEBAR_ITEM_GAP;
        let top = if frame.macos {
            theme::MACOS_TRAFFIC_LIGHTS_AREA.1 + theme::SIDEBAR_VERTICAL_INSET
        } else {
            theme::SIDEBAR_VERTICAL_INSET
        };
        let label_opacity = ((progress - 0.4) / 0.6).clamp(0.0, 1.0);
        let icon_color = theme.text_secondary();
        let label_color = theme.text();
        let selected_fill = theme.sidebar_selected();
        let hover_fill = theme.sidebar_hover();
        let primary = theme.primary();
        let chrome = theme.chrome();
        let current = self.page;
        let width = compact + (theme::SIDEBAR_EXPANDED_WIDTH - compact) * progress;
        let toggle_fill = hover_fill;

        let toggle = div()
            .id("sidebar-toggle")
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .w(px(theme::SIDEBAR_ITEM_SIZE))
            .h(px(theme::SIDEBAR_ITEM_SIZE))
            .rounded(px(theme::SIDEBAR_ITEM_RADIUS))
            .cursor_pointer()
            .hover(move |style| style.bg(toggle_fill))
            .on_click(cx.listener(|view, _event, _window, cx| view.toggle_sidebar(cx)))
            .child(icons::icon(icons::sidebar(progress > 0.5), theme::SIDEBAR_ICON_SIZE, icon_color));

        let items: Vec<AnyElement> = MAIN_PAGES
            .iter()
            .enumerate()
            .map(|(index, page)| {
                let page = *page;
                let selected = page == current;
                let item_fill = if selected { selected_fill } else { hover_fill };
                let item = div()
                    .id(("nav", index))
                    .flex()
                    .flex_none()
                    .items_center()
                    .h(px(theme::SIDEBAR_ITEM_SIZE))
                    .w(px(item_width + (row_width - item_width) * progress))
                    .rounded(px(theme::SIDEBAR_ITEM_RADIUS))
                    .overflow_hidden()
                    .cursor_pointer()
                    .when(selected, |this| this.bg(selected_fill))
                    .hover(move |style| style.bg(item_fill))
                    .on_click(cx.listener(move |view, _event, _window, cx| {
                        view.navigate(page, cx);
                    }))
                    .child(div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .w(px(theme::SIDEBAR_ICON_SIZE + icon_inset * 2.0))
                        .child(icons::icon_fill(
                            page.glyph(),
                            theme::SIDEBAR_ICON_SIZE,
                            if selected { primary } else { icon_color },
                            if selected { 1.0 } else { 0.0 },
                            chrome,
                        )))
                    .when(progress > 0.0, |this| {
                        this.child(ui::gap(theme::SIDEBAR_LABEL_GAP))
                            .child(div().flex_1().min_w(px(0.0)).opacity(label_opacity).child(ui::line(
                                page.title().to_string(),
                                AppTextStyle::Subheadline,
                                false,
                                label_color,
                            )))
                    });
                div().flex().flex_none().items_center().h(px(stride)).px(px(side_inset)).child(item).into_any_element()
            })
            .collect();
        let selected_index = MAIN_PAGES.iter().position(|page| *page == current).unwrap_or(0);
        let indicator_top = selected_index as f32 * stride + (stride - theme::SIDEBAR_INDICATOR_HEIGHT) / 2.0;

        div()
            .flex()
            .flex_none()
            .flex_col()
            .w(px(width))
            .h_full()
            .bg(chrome)
            .border_r_1()
            .border_color(theme.divider())
            .pt(px(top))
            .child(div().flex_none().pl(px(side_inset)).child(toggle))
            .child(ui::gap_h(theme::SIDEBAR_TOGGLE_GAP))
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .children(items)
                    .child(
                        div()
                            .absolute()
                            .left(px(side_inset))
                            .top(px(indicator_top))
                            .w(px(theme::SIDEBAR_INDICATOR_WIDTH))
                            .h(px(theme::SIDEBAR_INDICATOR_HEIGHT))
                            .rounded_full()
                            .bg(primary),
                    ),
            )
            .into_any_element()
    }

    /// `NavigationBar` — the docked 80 tall bar of the mobile view.
    fn mobile_bar(&self, frame: &Frame, cx: &mut Context<AppShell>) -> AnyElement {
        let theme = &frame.theme;
        let current = self.page;
        let shown = MOBILE_PAGES.iter().position(|page| *page == current).unwrap_or(0);
        let (indicator_w, indicator_h) = theme::NAV_INDICATOR;
        let primary = theme.primary();
        let secondary = theme.text_secondary();
        let text_color = theme.text();
        let pill = theme.inset();
        div()
            .flex()
            .flex_none()
            .h(px(theme::NAV_BAR_HEIGHT))
            .bg(theme.floating())
            .children(MOBILE_PAGES.iter().enumerate().map(|(index, page)| {
                let page = *page;
                let selected = index == shown;
                let icon_color = if selected { primary } else { secondary };
                let label_color = if selected { text_color } else { secondary };
                div()
                    .id(("mobile-nav", index))
                    .flex_1()
                    .min_w(px(0.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(4.0))
                    .cursor_pointer()
                    .on_click(cx.listener(move |view, _event, _window, cx| {
                        view.navigate(page, cx);
                    }))
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .w(px(indicator_w))
                            .h(px(indicator_h))
                            .rounded_full()
                            .when(selected, |this| this.bg(pill))
                            .child(icons::icon(page.glyph(), theme::SIDEBAR_ICON_SIZE, icon_color)),
                    )
                    .child(ui::text(page.title().to_string(), AppTextStyle::Caption1, true, label_color))
            }))
            .into_any_element()
    }
}

/// Open the FMeow window at `defaultWindowSize` over the hidden title bar.
pub fn run() {
    Application::new().run(|cx: &mut App| {
        let (width, height) = theme::DEFAULT_WINDOW_SIZE;
        let bounds = Bounds {
            origin: point(px(0.0), px(0.0)),
            size: size(px(width), px(height)),
        };
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(theme::MIN_WINDOW_SIZE.0), px(theme::MIN_WINDOW_SIZE.1))),
            titlebar: Some(TitlebarOptions {
                title: Some("FMeow".into()),
                appears_transparent: true,
                traffic_light_position: None,
            }),
            // Liquid glass: the window blurs whatever is behind it; the theme
            // decides how translucent each surface sits over it.
            window_background: WindowBackgroundAppearance::Blurred,
            window_decorations: if cfg!(target_os = "macos") {
                None
            } else {
                Some(WindowDecorations::Client)
            },
            ..Default::default()
        };
        cx.open_window(options, |_, cx| cx.new(|cx| app_shell(cx)))
            .expect("failed to open the FMeow window");
        cx.activate(true);
    });
}
