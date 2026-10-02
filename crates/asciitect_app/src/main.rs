//! The Asciitect desktop editor.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Asciitect")
            .with_inner_size([1240.0, 820.0])
            .with_min_inner_size([820.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Asciitect",
        options,
        Box::new(|cc| {
            asciitect_app::theme::apply(&cc.egui_ctx);
            Ok(Box::new(asciitect_app::App::new()))
        }),
    )
}

/// The browser build gets its entry point with the web release (lot 5).
#[cfg(target_arch = "wasm32")]
fn main() {}
