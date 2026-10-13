//! Font previews, reusable fonts and local outline-font conversion.

use asciitect_core::Font;
#[cfg(not(target_arch = "wasm32"))]
use asciitect_io::ImportOptions;
use asciitect_io::builtin_fonts;
use eframe::egui::{self, Ui, vec2};

use crate::{
    editor::Editor,
    glyphs::{self, GlyphSheet},
};

pub enum Request {
    Open,
    Import,
    Export,
}

pub struct FontPanel {
    pub is_open: bool,
    preview: Option<Font>,
    label: String,
    builtins: Vec<(&'static str, Font)>,
    sheet: GlyphSheet,
    #[cfg(not(target_arch = "wasm32"))]
    options: ImportOptions,
    message: Option<String>,
    #[cfg(not(target_arch = "wasm32"))]
    name: String,
    #[cfg(not(target_arch = "wasm32"))]
    rendered_options: Option<ImportOptions>,
    #[cfg(not(target_arch = "wasm32"))]
    pending_options: Option<ImportOptions>,
    #[cfg(not(target_arch = "wasm32"))]
    library: Vec<(String, std::path::PathBuf)>,
    #[cfg(not(target_arch = "wasm32"))]
    bytes: Option<std::sync::Arc<Vec<u8>>>,
    #[cfg(not(target_arch = "wasm32"))]
    worker: Option<std::sync::mpsc::Receiver<Result<Font, String>>>,
}

// Derivable only in the browser build, where the desktop-only fields are absent.
#[cfg_attr(target_arch = "wasm32", allow(clippy::derivable_impls))]
impl Default for FontPanel {
    fn default() -> Self {
        Self {
            is_open: false,
            preview: None,
            label: String::new(),
            builtins: Vec::new(),
            sheet: GlyphSheet::default(),
            #[cfg(not(target_arch = "wasm32"))]
            options: ImportOptions {
                cell_w: 8,
                cell_h: 16,
                pixel_height: 14.0,
                threshold: 128,
            },
            message: None,
            #[cfg(not(target_arch = "wasm32"))]
            name: "My font".into(),
            #[cfg(not(target_arch = "wasm32"))]
            rendered_options: None,
            #[cfg(not(target_arch = "wasm32"))]
            pending_options: None,
            #[cfg(not(target_arch = "wasm32"))]
            library: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            bytes: None,
            #[cfg(not(target_arch = "wasm32"))]
            worker: None,
        }
    }
}

impl FontPanel {
    pub fn open(&mut self, font: &Font) {
        self.is_open = true;
        self.preview = Some(font.clone());
        self.label = "Document font".into();
        self.builtins = builtin_fonts();
        self.message = None;
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.bytes = None;
            self.worker = None;
            self.refresh_library();
        }
    }

    pub fn show(&mut self, ctx: &egui::Context, editor: &mut Editor) -> Option<Request> {
        if !self.is_open {
            return None;
        }
        #[cfg(not(target_arch = "wasm32"))]
        self.poll(ctx);
        #[allow(unused_mut)]
        let mut request = None;
        let mut close = false;
        let response = egui::Modal::new(egui::Id::new("fonts")).show(ctx, |ui| {
            ui.set_width(460.0);
            ui.heading("Fonts");
            egui::ScrollArea::vertical().max_height((ctx.content_rect().height() - 110.0).max(220.0)).show(ui, |ui| {
                ui.label("Built-in library");
                ui.horizontal_wrapped(|ui| {
                    for (label, font) in &self.builtins {
                        if ui.selectable_label(self.label == *label, *label).clicked() {
                            self.preview = Some(font.clone());
                            self.label = (*label).into();
                            self.message = None;
                            #[cfg(not(target_arch = "wasm32"))]
                            { self.bytes = None; self.worker = None; }
                        }
                    }
                });
                #[cfg(not(target_arch = "wasm32"))]
                self.local_controls(ui, editor, &mut request);
                ui.separator();
                ui.strong(&self.label);
                if let Some(font) = &self.preview {
                    ui.weak(format!("{} glyphs · {} × {} pixels", font.glyphs().len(), font.cell_w(), font.cell_h()));
                    sample(ui, font, &mut self.sheet);
                }
                ui.weak("Matching characters change throughout the drawing.\nUnmatched glyphs are kept and fitted to the new cell size.");
                if let Some(message) = &self.message { ui.label(message); }
            });
            ui.separator();
            ui.horizontal(|ui| {
                let ready = self.preview.is_some() && !self.busy() && !self.settings_changed();
                if ui.add_enabled(ready, egui::Button::new("Apply font")).clicked() {
                    match editor.session.use_font(self.preview.as_ref().unwrap().clone()) {
                        Ok(()) => { editor.fit_pending = true; close = true; }
                        Err(error) => self.message = Some(error.to_string()),
                    }
                }
                if ui.button("Cancel").clicked() { close = true; }
            });
        });
        if close || response.should_close() {
            self.is_open = false;
            #[cfg(not(target_arch = "wasm32"))]
            {
                self.worker = None;
            }
        }
        request
    }

    fn busy(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.worker.is_some()
        }
        #[cfg(target_arch = "wasm32")]
        {
            false
        }
    }

    fn settings_changed(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.bytes.is_some() && self.rendered_options != Some(self.options)
        }
        #[cfg(target_arch = "wasm32")]
        {
            false
        }
    }

    pub fn error(&mut self, message: String) {
        self.message = Some(message);
    }
}

fn sample(ui: &mut Ui, font: &Font, sheet: &mut GlyphSheet) {
    for line in [
        "ABCDEFGHIJKLMNOPQRSTUVWXYZ",
        "abcdefghijklmnopqrstuvwxyz",
        "0123456789 !?@#$%&+-=()[]",
    ] {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 1.0;
            for ch in line.chars() {
                let (rect, _) = ui.allocate_exact_size(vec2(16.0, 32.0), egui::Sense::hover());
                if let Some(id) = font.by_char(ch) {
                    glyphs::paint_glyph(ui, sheet, font, id, rect, crate::theme::TEXT);
                }
            }
        });
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl FontPanel {
    fn local_controls(&mut self, ui: &mut Ui, editor: &mut Editor, request: &mut Option<Request>) {
        if !self.library.is_empty() {
            ui.label("Your fonts");
            let mut chosen = None;
            egui::ScrollArea::vertical()
                .id_salt("font_library")
                .max_height(90.0)
                .show(ui, |ui| {
                    for (name, path) in &self.library {
                        if ui.selectable_label(self.label == *name, name).clicked() {
                            chosen = Some(path.clone());
                        }
                    }
                });
            if let Some(path) = chosen
                && let Err(error) = self.load(&path, false)
            {
                self.error(error);
            }
        }
        ui.horizontal(|ui| {
            if ui.button("Open .asciifont…").clicked() {
                *request = Some(Request::Open);
            }
            if ui
                .add_enabled(!self.busy(), egui::Button::new("Import TTF / OTF…"))
                .clicked()
            {
                *request = Some(Request::Import);
            }
        });
        if self.bytes.is_some() {
            ui.horizontal(|ui| {
                ui.label("Cell");
                ui.add(
                    egui::DragValue::new(&mut self.options.cell_w)
                        .range(1..=64)
                        .suffix(" px"),
                );
                ui.label("×");
                ui.add(
                    egui::DragValue::new(&mut self.options.cell_h)
                        .range(1..=64)
                        .suffix(" px"),
                );
                ui.label("Type size");
                ui.add(
                    egui::DragValue::new(&mut self.options.pixel_height)
                        .range(1.0..=asciitect_io::MAX_PIXEL_HEIGHT)
                        .suffix(" px"),
                );
            });
            ui.add(egui::Slider::new(&mut self.options.threshold, 1..=255).text("Ink threshold"));
            if ui
                .add_enabled(!self.busy(), egui::Button::new("Update preview"))
                .clicked()
            {
                self.start_import();
            }
            if !self.busy() && self.settings_changed() {
                ui.weak("Update the preview to apply these settings.");
            }
            ui.weak("All supported printable characters are imported. Pixels outside the cell are clipped.");
        }
        if self.busy() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Converting font…");
            });
        }
        ui.collapsing("Save document font", |ui| {
            ui.horizontal(|ui| {
                ui.label("Name");
                ui.text_edit_singleline(&mut self.name);
            });
            ui.horizontal(|ui| {
                if ui.button("Add to library").clicked() {
                    editor.session.finish_glyph_stroke();
                    match add_to_library(&self.name, &editor.session.doc().font) {
                        Ok(()) => {
                            self.refresh_library();
                            self.message = None;
                        }
                        Err(error) => self.error(error),
                    }
                }
                if ui.button("Export .asciifont…").clicked() {
                    *request = Some(Request::Export);
                }
            });
        });
    }

    fn refresh_library(&mut self) {
        self.library.clear();
        let Some(dir) = library_dir() else {
            return;
        };
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
            Err(error) => {
                self.error(format!("{}: {error}", dir.display()));
                return;
            }
        };
        for entry in entries {
            match entry {
                Ok(entry) => {
                    let path = entry.path();
                    if path
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("asciifont"))
                        && path.is_file()
                    {
                        let name = path
                            .file_stem()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .into_owned();
                        self.library.push((name, path));
                    }
                }
                Err(error) => self.error(format!("Could not read the font library: {error}")),
            }
        }
        self.library.sort_by(|a, b| a.0.cmp(&b.0));
    }

    pub fn load(&mut self, path: &std::path::Path, outline: bool) -> Result<(), String> {
        let limit = if outline {
            asciitect_io::MAX_IMPORT_BYTES as u64
        } else {
            64 * 1024 * 1024
        };
        let bytes =
            read_bounded(path, limit).map_err(|error| format!("{}: {error}", path.display()))?;
        if outline {
            self.bytes = Some(std::sync::Arc::new(bytes));
            self.preview = None;
            self.label = path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            self.start_import();
        } else {
            let text = std::str::from_utf8(&bytes).map_err(|error| error.to_string())?;
            let font = asciitect_io::read_font_file(text).map_err(|error| error.to_string())?;
            self.bytes = None;
            self.worker = None;
            self.preview = Some(font);
            self.label = path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            self.message = None;
        }
        Ok(())
    }

    fn start_import(&mut self) {
        let Some(bytes) = self.bytes.clone() else {
            return;
        };
        let options = self.options;
        let (tx, rx) = std::sync::mpsc::channel();
        self.message = None;
        self.preview = None;
        self.pending_options = Some(options);
        match std::thread::Builder::new()
            .name("font-import".into())
            .spawn(move || {
                let result =
                    asciitect_io::import_ttf(&bytes, options).map_err(|error| error.to_string());
                let _ = tx.send(result);
            }) {
            Ok(_) => self.worker = Some(rx),
            Err(error) => self.error(format!("Could not start font conversion: {error}")),
        }
    }

    fn poll(&mut self, ctx: &egui::Context) {
        let Some(worker) = &self.worker else {
            return;
        };
        match worker.try_recv() {
            Ok(result) => {
                self.worker = None;
                match result {
                    Ok(font) => {
                        self.preview = Some(font);
                        self.rendered_options = self.pending_options.take();
                        self.message = None;
                    }
                    Err(error) => {
                        self.preview = None;
                        self.error(error);
                    }
                }
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(80))
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.worker = None;
                self.preview = None;
                self.error("Font conversion could not finish.".into());
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn read_bounded(path: &std::path::Path, limit: u64) -> Result<Vec<u8>, String> {
    use std::io::Read;
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    file.take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > limit {
        return Err(format!(
            "Font file exceeds the {} MiB limit.",
            limit / 1024 / 1024
        ));
    }
    Ok(bytes)
}

#[cfg(not(target_arch = "wasm32"))]
fn library_dir() -> Option<std::path::PathBuf> {
    crate::recovery::data_dir(|key| std::env::var(key).ok()).map(|dir| dir.join("fonts"))
}

#[cfg(not(target_arch = "wasm32"))]
fn add_to_library(name: &str, font: &Font) -> Result<(), String> {
    let dir = library_dir().ok_or("The user font folder is unavailable.")?;
    save_library_font(&dir, name, font)
}

#[cfg(not(target_arch = "wasm32"))]
fn save_library_font(dir: &std::path::Path, name: &str, font: &Font) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty()
        || name.len() > 100
        || !name
            .chars()
            .all(|ch| ch.is_alphanumeric() || matches!(ch, ' ' | '-' | '_'))
    {
        return Err(
            "Use a short font name with letters, numbers, spaces, dashes or underscores.".into(),
        );
    }
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let text = asciitect_io::write_font_file(font);
    // Keep earlier variants. Reserving the name also handles simultaneous windows.
    for index in 1..=10000 {
        let filename = if index == 1 {
            format!("{name}.asciifont")
        } else {
            format!("{name} {index}.asciifont")
        };
        let path = dir.join(filename);
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(file) => {
                drop(file);
                if let Err(error) = asciitect_io::save_atomic(&path, &text) {
                    let _ = std::fs::remove_file(&path);
                    return Err(error.to_string());
                }
                return Ok(());
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error.to_string()),
        }
    }
    Err("Choose a different name for this font.".into())
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn library_versions_never_overwrite_an_earlier_font() {
        let dir = tempfile::tempdir().unwrap();
        let font = asciitect_io::default_font();
        save_library_font(dir.path(), "My font", &font).unwrap();
        save_library_font(dir.path(), "My font", &Font::new(1, 1).unwrap()).unwrap();
        let first = std::fs::read_to_string(dir.path().join("My font.asciifont")).unwrap();
        assert_eq!(asciitect_io::read_font_file(&first).unwrap(), font);
        assert!(dir.path().join("My font 2.asciifont").exists());
        assert!(save_library_font(dir.path(), "../outside", &font).is_err());
    }

    #[test]
    fn invalid_files_do_not_replace_a_font_preview() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bad.asciifont");
        std::fs::write(&path, "not a font").unwrap();
        let font = asciitect_io::default_font();
        let mut panel = FontPanel {
            preview: Some(font.clone()),
            ..Default::default()
        };
        assert!(panel.load(&path, false).is_err());
        assert_eq!(panel.preview, Some(font));
        assert!(read_bounded(&path, 2).is_err());
    }

    #[test]
    fn an_import_finishes_in_the_background_and_changed_settings_need_a_new_preview() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../asciitect_io/assets/Abel-Regular.ttf");
        let mut panel = FontPanel::default();
        panel.load(&path, true).unwrap();
        assert!(panel.busy());
        assert!(panel.preview.is_none());
        panel.options.cell_w = 9;
        let started = std::time::Instant::now();
        let ctx = egui::Context::default();
        while panel.busy() && started.elapsed() < std::time::Duration::from_secs(10) {
            panel.poll(&ctx);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(!panel.busy(), "the bounded fixture must finish importing");
        let font = panel.preview.as_ref().expect("valid fixture imports");
        assert_eq!(font.cell_w(), 8);
        assert!(font.by_char('A').is_some());
        assert!(panel.settings_changed(), "Apply must not use old settings");
        panel.options.cell_w = 8;
        assert!(!panel.settings_changed());
    }
}
