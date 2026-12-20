<jury_angle>0.60</jury_angle>//! Application shell — port of `lib/app.dart` + `lib/ui/scaffold/scaffold.dart`
//! navigation: sidebar (desktop) / bottom bar (mobile view) with the five
//! pages, over the window chrome metrics from lib/common/layout.dart.

use gpui::{div, px, App, AppContext, Entity, IntoElement, ParentElement, Render, Styled};

use crate::theme::{view_mode, MAX_MOBILE_WIDTH};
use crate::views::dashboard;

pub enum NavDestination {
    Dashboard,
    Proxies,
    Requests,
    Profiles,
    Tools,
}

pub struct AppShell {
    pub destination: NavDestination,
}

/// Window header height: Windows draws 32, macOS 28 (traffic lights live in
/// a hidden 32 bar and this app keeps its own header instead).
pub fn header_height(macos: bool) -> f32 {
    if macos {
        crate::theme::MACOS_HEADER_HEIGHT
    } else {
        crate::theme::WINDOW_HEADER_HEIGHT
    }
}

pub fn app_shell(cx: &mut App) -> Entity<AppShell> {
    cx.new(|_| AppShell {
        destination: NavDestination::Dashboard,
    })
}

impl Render for AppShell {
    fn render(&mut self, window: &mut gpui::Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let width: f32 = window.viewport_size().width.into();
        let mobile = width <= MAX_MOBILE_WIDTH;
        let sidebar_label = view_mode(width) == crate::theme::ViewMode::Desktop;

        let page: gpui::AnyElement = match self.destination {
            NavDestination::Dashboard => dashboard::dashboard_view(cx).into_any_element(),
            NavDestination::Proxies => crate::views::proxies::proxies_view(cx).into_any_element(),
            NavDestination::Requests => {
                crate::views::connections::connections_view(cx).into_any_element()
            }
            NavDestination::Profiles => crate::views::profiles::profiles_view(cx).into_any_element(),
            NavDestination::Tools => crate::views::tools::tools_view(cx).into_any_element(),
        };

        div()
            .flex()
            .flex_row()
            .size_full()
            .when(!mobile, |this| {
                this.child(
                    div()
                        .w(px(if sidebar_label { 260.0 } else { 72.0 }))
                        .flex()
                        .flex_col()
                        .p(px(8.0))
                        .child("sidebar"),
                )
            })
            .child(div().flex_1().child(page))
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

impl<T> WhenExt for T {}
