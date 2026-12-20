//! FMeow desktop frontend on GPUI.

pub mod app;
pub mod meow;
pub mod theme;
pub mod views;

use gpui::{div, px, App, Application, Bounds, ParentElement, Styled, WindowBounds, WindowOptions};

/// The startup window size; FMeow's desktop default is 1200×800.
const WINDOW_SIZE: gpui::Size<f32> = gpui::Size {
    width: 1200.0,
    height: 800.0,
};

/// GPUI application entry: one window mounting [`app::app_shell`], the port
/// of `lib/app.dart`'s five-page navigation.
pub fn run() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds {
            origin: Default::default(),
            size: gpui::Size {
                width: px(WINDOW_SIZE.width),
                height: px(WINDOW_SIZE.height),
            },
        };
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: None,
            ..Default::default()
        };
        cx.open_window(options, |_, cx| {
            let shell = app::app_shell(cx);
            div().size_full().child(shell)
        })
        .expect("failed to open the FMeow window");
        cx.activate(true);
    });
}
