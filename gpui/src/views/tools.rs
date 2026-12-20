//! Tools view — port of `lib/views/tools.dart`: the settings entry list in
//! sections (设置 / 其他), where every row opens a sub page. The sub pages
//! themselves are Flutter-heavy; this port renders the section skeleton with
//! the real entry labels and the locale value row.

use gpui::{div, px, App, AppContext, Entity, IntoElement, ParentElement, Render, Styled};

/// One `ListItem.open` entry: label + which sub page it opens.
pub struct ToolEntry {
    pub label: &'static str,
    pub destination: ToolDestination,
}

#[derive(Clone, Copy, PartialEq)]
pub enum ToolDestination {
    Locale,
    Theme,
    Hotkey,
    Backup,
    Advanced,
    General,
    Disclaimer,
    Developer,
    About,
}

/// `_getSettingList` order, desktop (hotkey included, no access control).
pub const SETTINGS_ENTRIES: [ToolEntry; 6] = [
    ToolEntry { label: "语言", destination: ToolDestination::Locale },
    ToolEntry { label: "主题", destination: ToolDestination::Theme },
    ToolEntry { label: "热键管理", destination: ToolDestination::Hotkey },
    ToolEntry { label: "备份与恢复", destination: ToolDestination::Backup },
    ToolEntry { label: "高级配置", destination: ToolDestination::Advanced },
    ToolEntry { label: "常规", destination: ToolDestination::General },
];

/// `_getOtherList` order (developer entry only when developer mode is on).
pub const OTHER_ENTRIES: [ToolEntry; 2] = [
    ToolEntry { label: "免责声明", destination: ToolDestination::Disclaimer },
    ToolEntry { label: "关于", destination: ToolDestination::About },
];

pub struct ToolsView {
    /// `developerMode` in the app settings gates the developer entry.
    pub developer_mode: bool,
    /// Chosen locale label; `None` renders as 跟随系统 (`defaultText`).
    pub locale: Option<String>,
    pub selected: Option<ToolDestination>,
}

pub fn tools_view(cx: &mut App) -> Entity<ToolsView> {
    cx.new(|_| ToolsView {
        developer_mode: false,
        locale: None,
        selected: None,
    })
}

/// The locale row's trailing text, `_getLocaleString`.
pub fn locale_label(locale: Option<&str>) -> String {
    match locale {
        Some(label) => label.to_string(),
        None => "跟随系统".to_string(),
    }
}

impl Render for ToolsView {
    fn render(&mut self, _window: &mut gpui::Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .p(px(16.0))
            .child(section("设置", &SETTINGS_ENTRIES, self.selected))
            .children(self.developer_mode.then(|| {
                let dev = [ToolEntry {
                    label: "开发者模式",
                    destination: ToolDestination::Developer,
                }];
                section("其他", &dev, self.selected)
            }))
            .child(section(
                "其他",
                &OTHER_ENTRIES,
                self.selected,
            ))
            // The locale option row, `ListItem.options` — value under label.
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(div().child("语言"))
                    .child(
                        div()
                            .text_color(gpui::black().opacity(0.5))
                            .child(locale_label(self.locale.as_deref())),
                    ),
            )
    }
}

/// `generateSection`: a title above a raised, rounded list of entries.
fn section(
    title: &str,
    entries: &[ToolEntry],
    selected: Option<ToolDestination>,
) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .text_color(gpui::black().opacity(0.5))
                .child(title.to_string()),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .rounded(px(12.0))
                .bg(gpui::black().opacity(0.04))
                .children(entries.iter().map(|entry| {
                    let active = selected == Some(entry.destination);
                    div()
                        .px(px(12.0))
                        .py(px(10.0))
                        .when(active, |row| row.bg(gpui::black().opacity(0.05)))
                        .child(entry.label.to_string())
                })),
        )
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
