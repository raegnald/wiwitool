//! Wiwitool GPUI user interface and component showcase.

mod app;
mod components;
mod shell;
mod showcase;
mod theme;

use gpui_kit::{
    App, AppContext as _, KeyBinding, WindowBounds, WindowOptions, actions,
    bounds, component::TitleBar, point, px, size,
};

use app::{WiwitoolApp, init_app_theme};

actions!(wiwitool_ui, [Quit, CloseWindow, Undo, Redo]);

/// Launches the Wiwitool UI window on desktop platforms.
#[cfg(not(target_family = "wasm"))]
pub fn run_app() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(|cx| {
            start_ui(cx);
        });
}

/// Initializes GPUI Kit, applies the Wiwitool theme, and opens the main window.
pub fn start_ui(cx: &mut App) {
    gpui_kit::init(cx);
    init_app_theme(cx);
    register_shortcuts(cx);

    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds(
            point(px(80.0), px(80.0)),
            size(px(1280.0), px(760.0)),
        ))),
        titlebar: Some(TitleBar::title_bar_options()),
        ..Default::default()
    };

    let _ = gpui_kit::open_window(options, cx, |window, cx| {
        cx.new(|cx| WiwitoolApp::new(window, cx))
    });
    cx.activate(true);
}

fn register_shortcuts(cx: &mut App) {
    #[cfg(target_os = "macos")]
    cx.bind_keys([
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("cmd-w", CloseWindow, None),
        KeyBinding::new("cmd-z", Undo, None),
        KeyBinding::new("cmd-shift-z", Redo, None),
    ]);

    #[cfg(not(target_os = "macos"))]
    cx.bind_keys([
        KeyBinding::new("ctrl-q", Quit, None),
        KeyBinding::new("ctrl-w", CloseWindow, None),
        KeyBinding::new("alt-f4", CloseWindow, None),
        KeyBinding::new("ctrl-z", Undo, None),
        KeyBinding::new("ctrl-shift-z", Redo, None),
        KeyBinding::new("ctrl-y", Redo, None),
    ]);

    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.on_action(|_: &CloseWindow, cx| cx.quit());
    cx.on_window_closed(|cx, _| {
        if cx.windows().is_empty() {
            cx.quit();
        }
    })
    .detach();
}

/// Web/WASM entry point when compiled for `wasm32`.
#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn wasm_main() {
    console_error_panic_hook::set_once();
    gpui_kit::web::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(|cx| {
            start_ui(cx);
        });
}
