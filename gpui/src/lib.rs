//! FMeow — the Flutter client's pages, painted again in GPUI over the Meow
//! kernel. `run()` opens the window; everything else hangs off `app`.

pub mod app;
pub mod icons;
pub mod meow;
pub mod theme;
pub mod ui;
pub mod views;

/// Open the window and run the event loop until it closes.
pub fn run() {
    app::run();
}
