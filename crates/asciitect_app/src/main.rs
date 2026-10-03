//! The Asciitect desktop editor.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Asciitect")
            .with_icon(std::sync::Arc::new(eframe::egui::IconData {
                rgba: asciitect_app::icon::rgba(256),
                width: 256,
                height: 256,
            }))
            .with_inner_size([1240.0, 820.0])
            .with_min_inner_size(asciitect_app::layout::MIN_WINDOW),
        ..Default::default()
    };
    eframe::run_native(
        "Asciitect",
        options,
        Box::new(|cc| {
            asciitect_app::theme::apply(&cc.egui_ctx);
            let app = asciitect_app::App::new();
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
