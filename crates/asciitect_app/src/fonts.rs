//! Font previews, reusable fonts and local outline-font conversion.

use std::sync::Arc;

use asciitect_core::Font;
use asciitect_io::{FontFileJob, FontImportJob, ImportOptions, Job, Step, builtin_fonts};
use eframe::egui::{self, Ui, vec2};

#[cfg(not(target_arch = "wasm32"))]
use crate::browser::FileKind;
use crate::{
    browser::is_outline_font,
    editor::Editor,
    glyphs::{self, GlyphSheet},
    widgets,
    work::{Pilot, Poll, Runner},
};

pub enum Request {
    /// A font file of any kind: a bitmap font is read as it is, an outline font is converted.
    Open,
    Export,
}

pub struct FontPanel {
    pub is_open: bool,
    preview: Option<Font>,
    label: String,
    builtins: Vec<(&'static str, Font)>,
    sheet: GlyphSheet,
    options: ImportOptions,
    message: Option<String>,
    #[cfg(not(target_arch = "wasm32"))]
    name: String,
    rendered_options: Option<ImportOptions>,
    pending_options: Option<ImportOptions>,
    #[cfg(not(target_arch = "wasm32"))]
    library: Vec<(String, std::path::PathBuf)>,
    /// The folder where the person's fonts are kept, given by whoever builds the window: with
    /// none, the panel reads no folder and offers no way to keep a font there.
    #[cfg(not(target_arch = "wasm32"))]
    library_dir: Option<std::path::PathBuf>,
    /// The outline font being converted, as it arrived.
    bytes: Option<Arc<[u8]>>,
    /// The conversion in progress: dropped when the panel closes or another font is picked.
    job: Option<Runner<FontImportJob>>,
    /// The `.asciifont` being read, dropped as the conversion is, and the name its preview will
    /// have.
    reading: Option<(Runner<FontFileJob>, String)>,
    pilot: Pilot,
    /// Lives in a page: font files come through the browser, and there is no library of fonts
    /// kept on the computer.
    browser: bool,
}

// On the desktop the name of the font to keep starts as "My font", so the impl cannot be derived;
// in a page, where that field does not exist, it could be.
#[cfg_attr(target_arch = "wasm32", allow(clippy::derivable_impls))]
impl Default for FontPanel {
    fn default() -> Self {
        Self {
            is_open: false,
            preview: None,
            label: String::new(),
            builtins: Vec::new(),
            sheet: GlyphSheet::default(),
            options: ImportOptions::default(),
            message: None,
            #[cfg(not(target_arch = "wasm32"))]
            name: "My font".into(),
            rendered_options: None,
            pending_options: None,
            #[cfg(not(target_arch = "wasm32"))]
            library: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            library_dir: None,
            bytes: None,
            job: None,
            reading: None,
            pilot: Pilot::default(),
            browser: false,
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
        self.bytes = None;
        self.job = None;
        self.reading = None;
        #[cfg(not(target_arch = "wasm32"))]
        if !self.browser {
            self.refresh_library();
        }
    }

    /// Makes the panel that of a page: font files come through the browser, and the fonts kept
    /// on the computer are not offered.
    pub fn set_browser(&mut self, browser: bool) {
        self.browser = browser;
    }

    /// Keeps the person's fonts in `dir`. The folder need not exist: it is made when the first
    /// font is kept.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn set_library(&mut self, dir: std::path::PathBuf) {
        self.library_dir = Some(dir);
    }

    /// The panel of a new document: nothing previewed or typed, in the same place as this one (a
    /// page, or a window with its folder of fonts).
    pub fn for_new_document(&self) -> Self {
        Self {
            browser: self.browser,
            #[cfg(not(target_arch = "wasm32"))]
            library_dir: self.library_dir.clone(),
            ..Self::default()
        }
    }

    /// How the next conversions advance. The font never depends on it.
    pub fn set_pilot(&mut self, pilot: Pilot) {
        self.pilot = pilot;
    }

    /// Starts converting an outline font that arrived as `bytes`; `label` names its preview.
    /// The panel must be open: a closed panel does not look at its conversion, and the next
    /// `open` discards it.
    pub fn import(&mut self, label: String, bytes: Arc<[u8]>) {
        self.bytes = Some(bytes);
        self.preview = None;
        self.label = label;
        self.start_import();
    }

    pub fn show(&mut self, ctx: &egui::Context, editor: &mut Editor) -> Option<Request> {
        if !self.is_open {
            return None;
        }
        self.poll(ctx);
        let mut request = None;
        let mut close = false;
        let response = widgets::steady_modal(ctx, egui::Id::new("fonts"), |ui| {
            ui.heading("Fonts");
            // The list keeps all the height the window gives, whatever it holds: the panel
            // keeps its size, so nothing in it moves when a part of it comes or goes. It has
            // that height from the first frame, not from what the dialog had the frame before.
            let height = (ctx.content_rect().height() - AROUND_THE_LIST).max(220.0);
            widgets::fixed_region(ui, vec2(ui.available_width(), height), |ui| {
                egui::ScrollArea::vertical().max_height(height).auto_shrink([false, true]).show(ui, |ui| {
                    ui.label("Built-in library");
                    ui.horizontal_wrapped(|ui| {
                        for (label, font) in &self.builtins {
                            if ui.selectable_label(self.label == *label, *label).clicked() {
                                self.preview = Some(font.clone());
                                self.label = (*label).into();
                                self.message = None;
                                self.bytes = None;
                                self.job = None;
                                self.reading = None;
                            }
                        }
                    });
                    self.file_controls(ui, &mut request);
                    self.import_controls(ui);
                    #[cfg(not(target_arch = "wasm32"))]
                    if !self.browser {
                        self.save_controls(ui, editor, &mut request);
                    }
                    if self.browser {
                        self.export_controls(ui, &mut request);
                    }
                    ui.separator();
                    ui.strong(&self.label);
                    self.preview_controls(ui);
                    ui.weak("Matching characters change throughout the drawing.\nUnmatched glyphs are kept and fitted to the new cell size.");
                });
            });
            ui.separator();
            // Out of the list, so that it is always in view.
            widgets::message_lines(ui, MESSAGE_LINES, self.message.as_deref());
            ui.horizontal(|ui| {
                let ready = self.preview.is_some() && !self.busy() && !self.settings_changed();
                if ui
                    .add_enabled(ready, egui::Button::new("Apply font"))
                    .clicked()
                {
                    match editor
                        .session
                        .use_font(self.preview.as_ref().unwrap().clone())
                    {
                        Ok(()) => {
                            editor.fit_pending = true;
                            close = true;
                        }
                        Err(error) => self.message = Some(error.to_string()),
                    }
                }
                if ui.button("Cancel").clicked() {
                    close = true;
                }
            });
        });
        if close || response.should_close() {
            self.is_open = false;
            self.job = None;
            self.reading = None;
        }
        request
    }

    fn busy(&self) -> bool {
        self.job.is_some() || self.reading.is_some()
    }

    fn settings_changed(&self) -> bool {
        self.bytes.is_some() && self.rendered_options != Some(self.options)
    }

    fn start_import(&mut self) {
        let Some(bytes) = self.bytes.clone() else {
            return;
        };
        self.message = None;
        self.preview = None;
        self.pending_options = Some(self.options);
        self.job = None;
        self.reading = None;
        match FontImportJob::new(bytes, self.options) {
            Ok(job) => match Runner::start(job, self.pilot) {
                Ok(runner) => self.job = Some(runner),
                Err(error) => self.error(format!("Could not start font conversion: {error}")),
            },
            Err(error) => self.error(error.to_string()),
        }
    }

    /// Looks at the conversion or the reading, if one is running, and lets it advance if it runs
    /// in the frames.
    fn poll(&mut self, ctx: &egui::Context) {
        if let Some((reading, label)) = &mut self.reading {
            match reading.poll(ctx) {
                Poll::Running => {}
                Poll::Done(font) => {
                    self.label = std::mem::take(label);
                    self.reading = None;
                    self.preview = Some(font);
                    self.message = None;
                }
                Poll::Failed(error) => {
                    self.reading = None;
                    self.error(error.to_string());
                }
                Poll::Lost => {
                    self.reading = None;
                    self.error("The font file could not be read to the end.".into());
                }
            }
        }
        let Some(job) = &mut self.job else {
            return;
        };
        match job.poll(ctx) {
            Poll::Running => {}
            Poll::Done(font) => {
                self.job = None;
                self.preview = Some(font);
                self.rendered_options = self.pending_options.take();
                self.message = None;
            }
            Poll::Failed(error) => {
                self.job = None;
                self.preview = None;
                self.error(error.to_string());
            }
            Poll::Lost => {
                self.job = None;
                self.preview = None;
                self.error("Font conversion could not finish.".into());
            }
        }
    }

    /// The settings of a conversion, and the way to apply them.
    fn import_controls(&mut self, ui: &mut Ui) {
        if self.bytes.is_some() {
            widgets::row(ui, |ui| {
                let widest_cell = format!("{} px", asciitect_core::MAX_CELL_SIZE);
                ui.label("Cell");
                widgets::steady_value(
                    ui,
                    egui::DragValue::new(&mut self.options.cell_w)
                        .range(1..=asciitect_core::MAX_CELL_SIZE)
                        .suffix(" px"),
                    &widest_cell,
                );
                ui.label("×");
                widgets::steady_value(
                    ui,
                    egui::DragValue::new(&mut self.options.cell_h)
                        .range(1..=asciitect_core::MAX_CELL_SIZE)
                        .suffix(" px"),
                    &widest_cell,
                );
                ui.label("Type size");
                // A typed size may show two decimals.
                widgets::steady_value(
                    ui,
                    egui::DragValue::new(&mut self.options.pixel_height)
                        .range(1.0..=asciitect_io::MAX_PIXEL_HEIGHT)
                        .suffix(" px"),
                    &format!("{:.2} px", asciitect_io::MAX_PIXEL_HEIGHT),
                );
            });
            ui.add(egui::Slider::new(&mut self.options.threshold, 1..=255).text("Ink threshold"));
            if ui
                .add_enabled(!self.busy(), egui::Button::new("Update preview"))
                .clicked()
            {
                self.start_import();
            }
            let changed = !self.busy() && self.settings_changed();
            widgets::message_slot(
                ui,
                &[UPDATE_THE_PREVIEW],
                changed.then(|| egui::RichText::new(UPDATE_THE_PREVIEW).weak()),
            );
            ui.weak("All supported printable characters are imported. Pixels outside the cell are clipped.");
        }
    }

    /// The font previewed, or the work that makes it: the line that says which, then the
    /// sample, drawn or left empty. Both take the same place whatever they show, so a
    /// conversion that starts or ends moves nothing under them.
    fn preview_controls(&mut self, ui: &mut Ui) {
        let working = if self.job.is_some() {
            Some("Converting font…")
        } else if self.reading.is_some() {
            Some("Reading font…")
        } else {
            None
        };
        let font = self.preview.as_ref().filter(|_| working.is_none());
        let line = vec2(ui.available_width(), ui.spacing().interact_size.y);
        widgets::fixed_region(ui, line, |ui| {
            ui.horizontal(|ui| {
                if let Some(working) = working {
                    ui.spinner();
                    ui.label(working);
                } else if let Some(font) = font {
                    ui.weak(format!(
                        "{} glyphs · {} × {} pixels",
                        font.glyphs().len(),
                        font.cell_w(),
                        font.cell_h()
                    ));
                }
            });
        });
        sample(ui, font, &mut self.sheet);
    }

    pub fn error(&mut self, message: String) {
        self.message = Some(message);
    }

    /// A font file called `name` the browser handed over, read whole: previewed as `accept` does,
    /// and a file that is not a font says why in the panel. A panel that was closed meanwhile
    /// drops it without a word: the person left it, and the next `open` starts afresh.
    pub fn arrived(&mut self, name: &str, bytes: Vec<u8>) {
        if !self.is_open {
            return;
        }
        if let Err(message) = self.accept(name, bytes) {
            self.error(message);
        }
    }

    /// The browser could not hand over the font file asked for (too big, unreadable): said in the
    /// panel. A panel that was closed meanwhile drops it without a word, as `arrived` does.
    pub fn arrival_failed(&mut self, message: String) {
        if self.is_open {
            self.error(message);
        }
    }

    /// Shows a font file called `name` that was read whole: the start of a conversion with the
    /// panel's settings for an outline font (`is_outline_font`), the font itself otherwise. The
    /// preview is named after the file, without its extension. A file that is not a font leaves
    /// the preview as it was. It does not look at whether the panel is open: what comes from
    /// outside goes through `arrived`, which does.
    pub fn accept(&mut self, name: &str, bytes: Vec<u8>) -> Result<(), String> {
        let label = std::path::Path::new(name)
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        if is_outline_font(name) {
            self.import(label, Arc::from(bytes));
        } else {
            // Another font is picked: a reading still going on is given up.
            self.reading = None;
            let text = std::str::from_utf8(&bytes).map_err(|error| error.to_string())?;
            // The first slice is read at once: a small font (most of them) shows now, and a file
            // that is no font says so now. A large one goes on a slice at a time, as a
            // conversion does, and shows once it is read.
            let mut job = FontFileJob::new(Arc::from(text));
            match job.step().map_err(|error| error.to_string())? {
                Step::Done { output, .. } => {
                    self.reading = None;
                    self.preview = Some(output);
                    self.label = label;
                }
                Step::Pending { .. } => {
                    let runner = Runner::start(job, self.pilot)
                        .map_err(|error| format!("Could not start reading the font: {error}"))?;
                    self.reading = Some((runner, label));
                }
            }
            self.bytes = None;
            self.job = None;
            self.message = None;
        }
        Ok(())
    }

    /// The button that opens a font file of any kind, and the fonts kept on this computer when
    /// there are any. One font at a time: the button waits for a reading or a conversion to end.
    fn file_controls(&mut self, ui: &mut Ui, request: &mut Option<Request>) {
        #[cfg(not(target_arch = "wasm32"))]
        self.library_controls(ui);
        ui.horizontal(|ui| {
            if ui
                .add_enabled(!self.busy(), egui::Button::new("Open font…"))
                .clicked()
            {
                *request = Some(Request::Open);
            }
            ui.weak(".asciifont, .ttf, .otf");
        });
    }

    /// The only way out of a page for the document's font: a download.
    fn export_controls(&mut self, ui: &mut Ui, request: &mut Option<Request>) {
        if ui.button("Export .asciifont…").clicked() {
            *request = Some(Request::Export);
        }
    }
}

/// The height the font panel leaves around its scrolling list, in points: its title, its
/// message, its buttons and its frame, and a margin to the edges of the window.
const AROUND_THE_LIST: f32 = 220.0;

/// The lines kept for the message of the font panel, an error most of the time.
const MESSAGE_LINES: usize = 2;

/// What the panel says when the settings of a conversion are not those of its preview.
const UPDATE_THE_PREVIEW: &str = "Update the preview to apply these settings.";

/// The lines of characters a font is previewed with.
const SAMPLE: [&str; 3] = [
    "ABCDEFGHIJKLMNOPQRSTUVWXYZ",
    "abcdefghijklmnopqrstuvwxyz",
    "0123456789 !?@#$%&+-=()[]",
];

/// The place of one character of the preview, in points.
const SAMPLE_CELL: egui::Vec2 = vec2(16.0, 32.0);

/// The sample lines in `font`; their place alone without one.
fn sample(ui: &mut Ui, font: Option<&Font>, sheet: &mut GlyphSheet) {
    for line in SAMPLE {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 1.0;
            for ch in line.chars() {
                let (rect, _) = ui.allocate_exact_size(SAMPLE_CELL, egui::Sense::hover());
                if let Some(font) = font
                    && let Some(id) = font.by_char(ch)
                {
                    glyphs::paint_glyph(ui, sheet, font, id, rect, crate::theme::TEXT);
                }
            }
        });
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl FontPanel {
    /// The fonts kept on this computer, wherever fonts can be kept. The list keeps its height
    /// while it is empty or short: the first font kept moves nothing.
    fn library_controls(&mut self, ui: &mut Ui) {
        if !self.browser && self.library_dir.is_some() {
            ui.label("Your fonts");
            let mut chosen = None;
            let height = 90.0;
            widgets::fixed_region(ui, vec2(ui.available_width(), height), |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("font_library")
                    .max_height(height)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        if self.library.is_empty() {
                            ui.weak("None yet.");
                        }
                        for (name, path) in &self.library {
                            if ui.selectable_label(self.label == *name, name).clicked() {
                                chosen = Some(path.clone());
                            }
                        }
                    });
            });
            if let Some(path) = chosen
                && let Err(error) = self.load(&path)
            {
                self.error(error);
            }
        }
    }

    /// The ways to keep the document's font, always open: opening them would push down all
    /// that follows. The library is one of them only where the window was given a folder for it.
    fn save_controls(&mut self, ui: &mut Ui, editor: &mut Editor, request: &mut Option<Request>) {
        ui.label("Save document font");
        let has_library = self.library_dir.is_some();
        if has_library {
            ui.horizontal(|ui| {
                ui.label("Name");
                ui.text_edit_singleline(&mut self.name);
            });
        }
        ui.horizontal(|ui| {
            if has_library && ui.button("Add to library").clicked() {
                self.add_to_library(editor);
            }
            if ui.button("Export .asciifont…").clicked() {
                *request = Some(Request::Export);
            }
        });
    }

    /// Keeps the document's font in the library under the name typed, and lists it.
    fn add_to_library(&mut self, editor: &mut Editor) {
        let Some(dir) = &self.library_dir else {
            return;
        };
        editor.session.finish_glyph_stroke();
        match save_library_font(dir, &self.name, &editor.session.doc().font) {
            Ok(()) => {
                self.refresh_library();
                self.message = None;
            }
            Err(error) => self.error(error),
        }
    }

    fn refresh_library(&mut self) {
        self.library.clear();
        let Some(dir) = self.library_dir.clone() else {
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
                    if path.extension().is_some_and(|ext| {
                        ext.eq_ignore_ascii_case(crate::exchange::FONT_EXTENSION)
                    }) && path.is_file()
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

    /// Previews the font file at `path`, as `accept` does with what the browser hands over.
    pub fn load(&mut self, path: &std::path::Path) -> Result<(), String> {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let bytes =
            read_bounded(path, &name).map_err(|error| format!("{}: {error}", path.display()))?;
        self.accept(&name, bytes)
    }
}

/// The bytes of the font file at `path`, called `name`, refused above the limit of its kind.
#[cfg(not(target_arch = "wasm32"))]
fn read_bounded(path: &std::path::Path, name: &str) -> Result<Vec<u8>, String> {
    let kind = FileKind::Font;
    read_up_to(path, kind.limit(name))?.ok_or_else(|| kind.too_large(name))
}

/// The bytes of the file at `path`, or `None` when it holds more than `limit`.
#[cfg(not(target_arch = "wasm32"))]
fn read_up_to(path: &std::path::Path, limit: u64) -> Result<Option<Vec<u8>>, String> {
    use std::io::Read;
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    file.take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    Ok((bytes.len() as u64 <= limit).then_some(bytes))
}

/// Where this computer keeps the fonts of its person, for the program to give to its window
/// (`App::with_font_library`); `None` where the system names no folder for the program's files.
#[cfg(not(target_arch = "wasm32"))]
pub fn default_library_dir() -> Option<std::path::PathBuf> {
    crate::recovery::data_dir(|key| std::env::var(key).ok()).map(|dir| dir.join("fonts"))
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
    // The font file is named after the font, and a file can travel to Windows.
    if crate::exchange::reserved_on_windows(name) {
        return Err(crate::exchange::RESERVED_ON_WINDOWS.into());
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

    /// What the font panel converts with until the person changes it: the values it always had.
    #[test]
    fn the_font_panel_opens_on_cells_of_8_by_16_at_14_pixels_and_threshold_128() {
        assert_eq!(
            FontPanel::default().options,
            ImportOptions {
                cell_w: 8,
                cell_h: 16,
                pixel_height: 14.0,
                threshold: 128,
            }
        );
    }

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
    fn a_name_whose_every_version_is_taken_asks_for_another_name() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("Full.asciifont"), "").unwrap();
        for index in 2..=10000 {
            std::fs::write(dir.path().join(format!("Full {index}.asciifont")), "").unwrap();
        }
        let font = asciitect_io::default_font();
        assert_eq!(
            save_library_font(dir.path(), "Full", &font),
            Err("Choose a different name for this font.".into())
        );
        assert!(save_library_font(dir.path(), "Other", &font).is_ok());
    }

    #[test]
    fn a_reserved_font_name_is_refused_and_nothing_is_written() {
        let dir = tempfile::tempdir().unwrap();
        let font = asciitect_io::default_font();
        // Windows cannot create a file under these names; `COM¹` passes the letters-and-numbers
        // rule, since `¹` is a digit for `char::is_alphanumeric`.
        for reserved in ["CON", "nul", " Aux ", "LPT3", "COM¹"] {
            assert_eq!(
                save_library_font(dir.path(), reserved, &font),
                Err(crate::exchange::RESERVED_ON_WINDOWS.into()),
                "{reserved:?}"
            );
        }
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
        assert!(save_library_font(dir.path(), "Console", &font).is_ok());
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
        assert!(panel.load(&path).is_err());
        assert_eq!(panel.preview, Some(font));
        assert_eq!(read_up_to(&path, 2), Ok(None));
        assert_eq!(
            read_up_to(&path, 10).map(|bytes| bytes.map(|b| b.len())),
            Ok(Some(10))
        );
    }

    fn abel() -> Arc<[u8]> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../asciitect_io/assets/Abel-Regular.ttf");
        Arc::from(std::fs::read(path).unwrap())
    }

    /// Interface frames until the conversion is over; the pace is the only thing that decides.
    fn frames_until_idle(panel: &mut FontPanel, limit: usize) -> usize {
        let ctx = egui::Context::default();
        for frame in 1..=limit {
            panel.poll(&ctx);
            if !panel.busy() {
                return frame;
            }
        }
        panic!("the conversion did not finish in {limit} frames");
    }

    #[test]
    fn an_import_finishes_in_the_background_and_changed_settings_need_a_new_preview() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../asciitect_io/assets/Abel-Regular.ttf");
        let mut panel = FontPanel::default();
        panel.load(&path).unwrap();
        assert!(panel.busy());
        assert!(panel.preview.is_none());
        panel.options.cell_w = 9;
        let started = std::time::Instant::now();
        let ctx = egui::Context::default();
        // Far above any machine; only a failure waits that long.
        while panel.busy() && started.elapsed() < std::time::Duration::from_secs(20) {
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

    #[test]
    fn in_frames_an_import_advances_between_displays_and_changed_settings_need_a_new_preview() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../asciitect_io/assets/Abel-Regular.ttf");
        let mut panel = FontPanel::default();
        panel.set_pilot(Pilot::InFrame {
            budget: crate::work::FRAME_BUDGET,
        });
        panel.load(&path).unwrap();
        assert!(panel.busy());
        assert!(panel.preview.is_none());
        panel.options.cell_w = 9;
        frames_until_idle(&mut panel, 1000);
        let font = panel.preview.as_ref().expect("valid fixture imports");
        assert_eq!(font.cell_w(), 8);
        assert!(font.by_char('A').is_some());
        assert!(panel.settings_changed(), "Apply must not use old settings");
        panel.options.cell_w = 8;
        assert!(!panel.settings_changed());
    }

    #[test]
    fn the_pace_in_frames_sets_the_number_of_frames_never_the_font() {
        let options = FontPanel::default().options;
        let direct = asciitect_io::import_ttf(&abel(), options).unwrap();
        let mut frames = Vec::new();
        for budget in [1, crate::work::FRAME_BUDGET, u64::MAX] {
            let mut panel = FontPanel::default();
            panel.set_pilot(Pilot::InFrame { budget });
            panel.import("Abel".into(), abel());
            frames.push(frames_until_idle(&mut panel, 1000));
            assert_eq!(panel.preview.as_ref(), Some(&direct), "budget {budget}");
            assert_eq!(panel.rendered_options, Some(options));
            assert!(!panel.settings_changed());
        }
        assert!(frames[0] > frames[1] && frames[1] > frames[2], "{frames:?}");
        assert_eq!(
            frames[2], 1,
            "a budget nothing can exceed finishes in one frame"
        );
    }

    /// One interface frame of the panel, with `events` as the input of that frame.
    fn frame(
        ctx: &egui::Context,
        panel: &mut FontPanel,
        editor: &mut Editor,
        events: Vec<egui::Event>,
    ) {
        let input = egui::RawInput {
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            panel.show(ui.ctx(), editor);
        });
        // Nothing paints these frames: the texture changes are not needed.
        output.textures_delta.clear();
    }

    fn escape() -> egui::Event {
        egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: Some(egui::Key::Escape),
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }
    }

    #[test]
    fn opening_the_panel_again_drops_the_conversion_and_nothing_lands_later() {
        let ctx = egui::Context::default();
        let mut panel = FontPanel::default();
        panel.set_pilot(Pilot::InFrame { budget: 1 });
        panel.import("Abel".into(), abel());
        for _ in 0..3 {
            panel.poll(&ctx);
        }
        assert!(panel.busy());
        let opened = asciitect_io::default_font();
        panel.open(&opened);
        assert!(!panel.busy(), "opening the panel starts from nothing");
        // Frames enough for the conversion to have ended had it been kept.
        for _ in 0..2000 {
            panel.poll(&ctx);
        }
        assert!(!panel.busy());
        assert_eq!(panel.preview.as_ref(), Some(&opened));
        assert_eq!(panel.label, "Document font");
    }

    #[test]
    fn closing_the_panel_in_the_middle_drops_the_conversion_and_nothing_lands_later() {
        let ctx = egui::Context::default();
        let mut editor = Editor::blank(16, 8).unwrap();
        let mut panel = FontPanel::default();
        panel.set_pilot(Pilot::InFrame { budget: 1 });
        panel.open(&editor.session.doc().font);
        panel.import("Abel".into(), abel());
        for _ in 0..4 {
            frame(&ctx, &mut panel, &mut editor, Vec::new());
        }
        assert!(panel.is_open && panel.busy(), "the conversion is under way");
        frame(&ctx, &mut panel, &mut editor, vec![escape()]);
        assert!(!panel.is_open, "Escape closes the panel");
        assert!(!panel.busy(), "closing drops the conversion");
        // Frames enough for the conversion to have ended had it been kept, with the panel
        // closed and, last, looked at again as the next frames would.
        for _ in 0..2000 {
            frame(&ctx, &mut panel, &mut editor, Vec::new());
            panel.poll(&ctx);
        }
        assert!(!panel.busy());
        assert!(panel.preview.is_none(), "no preview landed after closing");
        assert_eq!(panel.rendered_options, None);
    }

    #[test]
    fn a_font_the_importer_refuses_is_reported_and_starts_nothing() {
        let mut panel = FontPanel {
            preview: Some(asciitect_io::default_font()),
            ..Default::default()
        };
        panel.import("junk".into(), Arc::from(&b"not a font"[..]));
        assert!(!panel.busy());
        assert!(panel.preview.is_none());
        assert_eq!(
            panel.message.as_deref(),
            Some("This file is not a valid supported outline font.")
        );
        let mut panel = FontPanel {
            options: ImportOptions {
                threshold: 0,
                ..FontPanel::default().options
            },
            ..Default::default()
        };
        panel.import("Abel".into(), abel());
        assert!(!panel.busy() && panel.message.is_some());
    }

    /// Whether the panel shows the list of fonts kept on the computer, with one font listed.
    fn shows_your_fonts(browser: bool) -> bool {
        use egui_kittest::kittest::Queryable;
        let mut panel = FontPanel {
            is_open: true,
            preview: Some(asciitect_io::default_font()),
            library_dir: Some(std::path::PathBuf::from("fonts")),
            ..Default::default()
        };
        panel.set_browser(browser);
        panel
            .library
            .push(("Mine".into(), std::path::PathBuf::from("Mine.asciifont")));
        let editor = Editor::blank(8, 4).unwrap();
        let mut harness = egui_kittest::Harness::builder()
            .with_size(vec2(800.0, 700.0))
            .build_ui_state(
                |ui, (panel, editor): &mut (FontPanel, Editor)| {
                    panel.show(ui.ctx(), editor);
                },
                (panel, editor),
            );
        harness.run();
        harness.query_by_label("Your fonts").is_some()
    }

    #[test]
    fn a_page_offers_no_list_of_fonts_kept_on_the_computer_even_when_one_is_known() {
        assert!(shows_your_fonts(false), "the desktop panel lists them");
        assert!(!shows_your_fonts(true), "the page's panel does not");
    }

    #[test]
    fn a_panel_lists_the_fonts_of_the_folder_it_was_given_and_of_no_other() {
        let data = tempfile::tempdir().unwrap();
        let font = Font::new(2, 2).unwrap();
        save_library_font(data.path(), "Mine", &font).unwrap();
        let mut given = FontPanel::default();
        given.set_library(data.path().to_owned());
        given.open(&font);
        assert_eq!(
            given
                .library
                .iter()
                .map(|(name, _)| name.as_str())
                .collect::<Vec<_>>(),
            ["Mine"]
        );
        let mut alone = FontPanel::default();
        alone.open(&font);
        assert!(alone.library.is_empty());
        assert!(alone.message.is_none());
    }

    #[test]
    fn the_panel_of_a_new_document_keeps_its_place_and_forgets_the_rest() {
        let mut panel = FontPanel::default();
        panel.set_library("fonts".into());
        panel.set_browser(false);
        panel.open(&Font::new(2, 2).unwrap());
        panel.name = "Typed".into();
        let fresh = panel.for_new_document();
        assert_eq!(fresh.library_dir, Some(std::path::PathBuf::from("fonts")));
        assert!(!fresh.is_open && fresh.preview.is_none());
        assert_eq!(fresh.name, FontPanel::default().name);
        let mut page = FontPanel::default();
        page.set_browser(true);
        assert!(page.for_new_document().browser);
        assert!(!FontPanel::default().for_new_document().browser);
    }

    #[test]
    fn an_outline_font_that_arrives_is_converted_with_the_settings_of_the_panel() {
        let mut panel = FontPanel::default();
        panel.set_pilot(Pilot::InFrame { budget: u64::MAX });
        panel.options.cell_w = 9;
        panel.options.threshold = 100;
        panel.accept("Abel.ttf", abel().to_vec()).unwrap();
        assert!(panel.busy());
        frames_until_idle(&mut panel, 1000);
        let expected = asciitect_io::import_ttf(&abel(), panel.options).unwrap();
        assert_eq!(panel.preview.as_ref(), Some(&expected));
        assert_eq!(panel.label, "Abel");
        assert!(!panel.settings_changed());
        let by_default = asciitect_io::import_ttf(&abel(), FontPanel::default().options).unwrap();
        assert_ne!(
            expected, by_default,
            "the test settings are not the defaults"
        );
    }

    #[test]
    fn the_name_of_a_font_file_decides_whether_it_is_read_or_converted() {
        let mut panel = FontPanel {
            pilot: Pilot::InFrame { budget: u64::MAX },
            ..Default::default()
        };
        panel.accept("Abel.OTF", abel().to_vec()).unwrap();
        assert!(panel.job.is_some(), "an outline font is converted");
        assert_eq!(panel.label, "Abel");
        frames_until_idle(&mut panel, 1000);
        let mut tiny = Font::new(2, 2).unwrap();
        tiny.push(Some('#'), vec![true, false, false, true])
            .unwrap();
        let bytes = asciitect_io::write_font_file(&tiny).into_bytes();
        panel.accept("tiny.asciifont", bytes).unwrap();
        assert!(panel.job.is_none(), "a bitmap font is read as it is");
        assert_eq!(panel.label, "tiny");
        assert_eq!(panel.preview, Some(tiny.clone()));
        // The name decides, not the content: an outline font named as a bitmap font is read as
        // one, and refused.
        assert!(panel.accept("Abel.asciifont", abel().to_vec()).is_err());
        assert!(!panel.busy());
        assert_eq!(panel.preview, Some(tiny));
    }

    #[test]
    fn bytes_that_are_not_a_font_give_the_message_the_desktop_gives_and_keep_the_preview() {
        let font = asciitect_io::default_font();
        let mut panel = FontPanel {
            preview: Some(font.clone()),
            ..Default::default()
        };
        for junk in [&b"not a font"[..], &[0xff, 0xfe, 0x00][..]] {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("junk.asciifont");
            std::fs::write(&path, junk).unwrap();
            let from_disk = panel.load(&path).unwrap_err();
            let from_bytes = panel.accept("junk.asciifont", junk.to_vec()).unwrap_err();
            assert_eq!(from_bytes, from_disk);
            assert_eq!(panel.preview, Some(font.clone()));
        }
    }

    #[test]
    fn what_arrives_for_a_closed_panel_is_dropped_without_a_word_and_for_an_open_one_is_taken() {
        let font = asciitect_io::default_font();
        let mut panel = FontPanel {
            preview: Some(font.clone()),
            message: Some("earlier".into()),
            ..Default::default()
        };
        assert!(!panel.is_open);
        panel.arrived("Abel.ttf", abel().to_vec());
        panel.arrived("junk.asciifont", b"not a font".to_vec());
        panel.arrival_failed("huge.ttf: Font file exceeds the 16 MiB limit.".into());
        assert!(!panel.busy(), "no conversion was started");
        assert_eq!(panel.preview, Some(font.clone()));
        assert_eq!(panel.message.as_deref(), Some("earlier"));
        assert_eq!(panel.label, FontPanel::default().label);
        // The same calls on an open panel are taken.
        panel.is_open = true;
        panel.arrival_failed("huge.ttf: Font file exceeds the 16 MiB limit.".into());
        assert_eq!(
            panel.message.as_deref(),
            Some("huge.ttf: Font file exceeds the 16 MiB limit.")
        );
        panel.arrived("junk.asciifont", b"not a font".to_vec());
        assert_eq!(
            panel.preview,
            Some(font),
            "a file that is no font changes nothing"
        );
        assert!(panel.message.is_some());
        panel.arrived("Abel.ttf", abel().to_vec());
        assert!(panel.busy());
        assert_eq!(panel.label, "Abel");
    }

    #[test]
    fn picking_another_font_gives_up_a_reading_still_going_on() {
        let mut font = Font::new(16, 16).unwrap();
        for n in 0..6000u32 {
            font.push(char::from_u32(0x4E00 + n), vec![n % 2 == 0; 256])
                .unwrap();
        }
        let large = asciitect_io::write_font_file(&font).into_bytes();
        let mut panel = FontPanel {
            is_open: true,
            pilot: Pilot::InFrame { budget: 1 },
            ..Default::default()
        };
        panel.accept("large.asciifont", large.clone()).unwrap();
        assert!(
            panel.reading.is_some(),
            "a large font is read a slice at a time"
        );
        assert!(
            panel
                .accept("junk.asciifont", b"not a font".to_vec())
                .is_err()
        );
        assert!(panel.reading.is_none(), "the earlier reading is given up");
        panel.accept("large.asciifont", large).unwrap();
        panel.import("Abel".into(), abel());
        assert!(panel.reading.is_none(), "a conversion replaces it");
    }
}
