//! The Asciitect desktop editor.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    use asciitect_app::preferences::{self, DEFAULT_WINDOW_SIZE};
    let file = preferences::file();
    let prefs = file.as_deref().map(preferences::load).unwrap_or_default();
    let placement = prefs.window;
    let document = asciitect_app::startup::document(
        std::env::args_os().skip(1),
        &std::env::current_dir().unwrap_or_default(),
    );
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title("Asciitect")
        .with_icon(std::sync::Arc::new(eframe::egui::IconData {
            rgba: asciitect_app::icon::rgba(256),
            width: 256,
            height: 256,
        }))
        .with_inner_size(placement.map_or(DEFAULT_WINDOW_SIZE, |placement| placement.size))
        .with_min_inner_size(asciitect_app::layout::MIN_WINDOW);
    // The position is recorded but not restored: a screen unplugged since would leave the
    // window out of sight with no visible way back, so the system places it.
    if let Some(placement) = placement {
        viewport = viewport.with_maximized(placement.maximized);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "Asciitect",
        options,
        Box::new(move |cc| {
            asciitect_app::theme::apply(&cc.egui_ctx);
            let app = asciitect_app::App::new().with_preferences(prefs, file);
            // After the preferences: the folder of a drawing opened this way wins.
            let app = match &document {
                Some(path) => app.with_document(path),
                None => app,
            };
            let app = match asciitect_app::recovery::recovery_dir() {
                Some(dir) => app.with_recovery(dir),
                None => app,
            };
            Ok(Box::new(app))
        }),
    )
}

/// The browser build gets its entry point with the web release (lot 5).
#[cfg(target_arch = "wasm32")]
fn main() {}
