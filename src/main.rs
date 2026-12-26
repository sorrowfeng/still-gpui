extern crate gpui_kit as gpui;

mod app;
mod theme;
mod ui;
mod views;

use app::{
    APP_CONTEXT, GoComponents, GoInsights, GoSettings, GoToday, NewTask, OpenPalette, Quit,
    StillApp, ToggleSidebar, ToggleTheme,
};
use gpui_kit::component::TitleBar;
use gpui_kit::*;

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            theme::install(cx);

            cx.bind_keys([
                KeyBinding::new("cmd-q", Quit, None),
                KeyBinding::new("cmd-k", OpenPalette, Some(APP_CONTEXT)),
                KeyBinding::new("cmd-b", ToggleSidebar, Some(APP_CONTEXT)),
                KeyBinding::new("cmd-shift-t", ToggleTheme, Some(APP_CONTEXT)),
                KeyBinding::new("cmd-1", GoToday, Some(APP_CONTEXT)),
                KeyBinding::new("cmd-2", GoInsights, Some(APP_CONTEXT)),
                KeyBinding::new("cmd-3", GoComponents, Some(APP_CONTEXT)),
                KeyBinding::new("cmd-4", GoSettings, Some(APP_CONTEXT)),
                KeyBinding::new("cmd-,", GoSettings, Some(APP_CONTEXT)),
                KeyBinding::new("cmd-n", NewTask, Some(APP_CONTEXT)),
            ]);

            let window_options = WindowOptions {
                window_bounds: Some(WindowBounds::centered(None, size(px(1320.), px(880.)), cx)),
                window_min_size: Some(size(px(1100.), px(700.))),
                ..TitleBar::window_options()
            };

            gpui_kit::open_window(window_options, cx, |window, cx| {
                window.set_window_title("Still");
                window.activate_window();
                cx.new(|cx| StillApp::new(window, cx))
            })
            .detach_and_log_err(cx);
        });
}
