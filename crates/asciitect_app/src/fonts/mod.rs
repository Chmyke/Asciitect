//! Font previews, reusable fonts and local outline-font conversion.

use std::borrow::Cow;
use std::sync::Arc;

use asciitect_core::Font;
use asciitect_io::{
    BuiltinFont, FontFileJob, FontImportJob, ImportOptions, Job, Step, builtin_fonts,
};
use asciitect_text::{CommonText, FontsText, Phrase};
use eframe::egui::{
    self, Align2, CursorIcon, Rect, StrokeKind, TextStyle, Ui, Vec2, WidgetInfo, WidgetType,
    emath::GuiRounding, pos2, vec2,
};

#[cfg(not(target_arch = "wasm32"))]
use crate::browser::FileKind;
use crate::{
    browser::is_outline_font,
    editor::Editor,
    glyphs::{self, GlyphSheet},
    view::View,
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
    /// The font last shown on the drawing: the preview is tried on it once it changes.
    on_drawing: Option<Font>,
    /// The row chosen with the arrow keys is scrolled into view in the next frame.
    scroll_to_choice: bool,
    builtins: &'static [BuiltinFont],
    /// One sheet per font of the library: each name is written with its own font, and a sheet
    /// holds one font only.
    names: Vec<GlyphSheet>,
    sheet: GlyphSheet,
    /// The view and the cell of the drawing when the panel opened: Cancel puts the view back, and
    /// so does Apply when the cells keep their size.
    opened_on: Option<(View, (u32, u32))>,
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
            on_drawing: None,
            scroll_to_choice: false,
            builtins: &[],
            names: Vec::new(),
            sheet: GlyphSheet::default(),
            opened_on: None,
            options: ImportOptions::default(),
            message: None,
            #[cfg(not(target_arch = "wasm32"))]
            name: FontsText::DefaultFontName.to_string(),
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

/// The width of what the panel holds, and its margin and border, in points. The panel lies on the
/// left edge of the window: its right edge is known before it is first drawn.
pub(crate) const PANEL_WIDTH: f32 = 460.0;
pub(crate) const PANEL_MARGIN: f32 = 8.0;
pub(crate) const PANEL_BORDER: f32 = 1.0;
pub(crate) const PANEL_RIGHT: f32 = PANEL_WIDTH + 2.0 * (PANEL_MARGIN + PANEL_BORDER);

impl FontPanel {
    /// Opens the panel on the drawing's own font; every font previewed from now on is tried on
    /// the drawing until the panel closes.
    pub fn open(&mut self, editor: &mut Editor) {
        editor.session.begin_font_trial();
        let font = editor.session.drawing_font().clone();
        // The whole drawing is shown beside the panel.
        self.opened_on = Some((editor.view, cell_of(&font)));
        editor.overlay_right = Some(PANEL_RIGHT);
        editor.fit_pending = true;
        self.is_open = true;
        self.on_drawing = Some(font.clone());
        self.preview = Some(font);
        self.label = FontsText::DocumentFont.to_string();
        self.scroll_to_choice = false;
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
        // A save settles the drawing, which gives it its own font back: the trial goes on.
        if !editor.session.font_trial() {
            editor.session.begin_font_trial();
            self.on_drawing = None;
        }
        self.poll(ctx);
        self.names
            .resize_with(self.builtins.len(), GlyphSheet::default);
        self.walk_with_keys(ctx, editor);
        let mut request = None;
        let mut close = false;
        let mut kept = false;
        // On the left edge, over the tools, without darkening the drawing beside it. It still
        // holds the keys and the pointer: nothing is drawn while a font is tried.
        let id = egui::Id::new("fonts");
        let style = ctx.global_style();
        let visuals = &style.visuals;
        let frame = egui::Frame::new()
            .fill(visuals.window_fill())
            .stroke(egui::Stroke::new(
                PANEL_BORDER,
                visuals.window_stroke().color,
            ))
            .shadow(visuals.popup_shadow)
            .inner_margin(PANEL_MARGIN);
        let modal = egui::Modal::new(id)
            .area(egui::Modal::default_area(id).anchor(Align2::LEFT_TOP, Vec2::ZERO))
            .backdrop_color(egui::Color32::TRANSPARENT)
            .frame(frame);
        let response = modal.show(ctx, |ui| {
            ui.set_width(PANEL_WIDTH);
            ui.set_min_height(ctx.content_rect().height() - 2.0 * (PANEL_MARGIN + PANEL_BORDER));
            ui.heading(FontsText::Fonts.to_string());
            // The list keeps all the height the window gives, whatever it holds: the panel
            // keeps its size, so nothing in it moves when a part of it comes or goes. It has
            // that height from the first frame, not from what the dialog had the frame before.
            let height = (ctx.content_rect().height() - AROUND_THE_LIST).max(220.0);
            widgets::fixed_region(ui, vec2(ui.available_width(), height), |ui| {
                egui::ScrollArea::vertical()
                    .max_height(height)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        self.library_list(ui, editor);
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
                        ui.weak(FontsText::MatchingNote.to_string());
                        self.lacking_controls(ui, editor);
                    });
            });
            ui.separator();
            // Out of the list, so that it is always in view.
            widgets::message_lines(ui, MESSAGE_LINES, self.message.as_deref());
            ui.horizontal(|ui| {
                let ready = self.preview.is_some() && !self.busy() && !self.settings_changed();
                if ui
                    .add_enabled(ready, egui::Button::new(FontsText::ApplyFont.to_string()))
                    .clicked()
                {
                    match editor.session.finish_font_trial() {
                        Ok(()) => kept = true,
                        Err(error) => {
                            // The drawing has its own font back: the trial starts again.
                            editor.session.begin_font_trial();
                            self.on_drawing = None;
                            self.message = Some(error.to_string());
                        }
                    }
                }
                if ui.button(CommonText::Cancel.to_string()).clicked() {
                    close = true;
                }
            });
        });
        editor.overlay_right = Some(response.response.rect.right());
        // A click beside the panel closes nothing: the drawing shown there invites one.
        let escape = response.is_top_modal
            && !response.any_popup_open
            && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        if !kept && !close && !escape {
            self.show_on_drawing(editor);
        }
        if kept || close || escape {
            // Whatever closes the panel without keeping a font gives the drawing its own back.
            if !kept {
                editor.session.cancel_font_trial();
            }
            editor.overlay_right = None;
            match self.opened_on.take() {
                Some((view, cell)) if cell == cell_of(&editor.session.doc().font) => {
                    editor.view = view;
                    editor.fit_pending = false;
                }
                _ => editor.fit_pending = true,
            }
            self.is_open = false;
            self.on_drawing = None;
            self.job = None;
            self.reading = None;
        }
        request
    }

    /// Tries the preview on the drawing once it changes. The drawing is fitted to the window
    /// again only when its cells change size: otherwise nothing moves.
    fn show_on_drawing(&mut self, editor: &mut Editor) {
        let Some(font) = &self.preview else {
            return;
        };
        if self.on_drawing.as_ref() == Some(font) {
            return;
        }
        let before = cell_of(&editor.session.doc().font);
        match editor.session.try_font(font) {
            Ok(()) => {
                self.on_drawing = Some(font.clone());
                editor.fit_pending |= cell_of(&editor.session.doc().font) != before;
            }
            Err(error) => self.error(error.to_string()),
        }
    }

    /// What the font shown lacks of the drawing, dotted on it, and the choice to take the
    /// closest characters instead. Both lines are always there: nothing below them moves.
    fn lacking_controls(&mut self, ui: &mut Ui, editor: &mut Editor) {
        let lacking = editor.session.lacking_glyphs();
        let (characters, cells) = lacking.map_or((0, 0), |lacking| {
            (lacking.len(), lacking.values().sum::<usize>())
        });
        if characters == 0 {
            ui.label(FontsText::AllCharactersPresent.to_string());
        } else {
            ui.label(FontsText::LacksCharacters { characters, cells }.to_string());
        }
        let mut replace = editor.session.replaces_lacking();
        if ui
            .add_enabled(
                characters > 0,
                egui::Checkbox::new(&mut replace, FontsText::ReplaceLacking.to_string()),
            )
            .changed()
            && let Err(error) = editor.session.set_replace_lacking(replace)
        {
            self.error(error.to_string());
        }
    }

    /// The rows of the list, in order: the drawing's own font, then the library.
    fn row_names(&self) -> impl Iterator<Item = Cow<'static, str>> {
        std::iter::once(FontsText::DocumentFont.show())
            .chain(self.builtins.iter().map(|entry| Cow::Borrowed(entry.name)))
    }

    /// Down and up arrows pick the next and the previous row, unless a field takes the keys.
    /// From a font that is not in the list, both go to the first row.
    fn walk_with_keys(&mut self, ctx: &egui::Context, editor: &Editor) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        let (down, up) = ctx.input_mut(|input| {
            (
                input.count_and_consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown),
                input.count_and_consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp),
            )
        });
        if down == up {
            return;
        }
        let last = self.builtins.len();
        let index = match self.row_names().position(|name| name == self.label) {
            Some(index) => (index + down).saturating_sub(up).min(last),
            None => 0,
        };
        self.choose(index, editor);
        self.scroll_to_choice = true;
    }

    /// Previews the row at `index` of `row_names`.
    fn choose(&mut self, index: usize, editor: &Editor) {
        let (font, label) = match index.checked_sub(1) {
            None => (
                editor.session.drawing_font().clone(),
                FontsText::DocumentFont.show(),
            ),
            Some(index) => (
                self.builtins[index].font.clone(),
                Cow::Borrowed(self.builtins[index].name),
            ),
        };
        self.preview = Some(font);
        self.label = label.into_owned();
        self.message = None;
        self.bytes = None;
        self.job = None;
        self.reading = None;
    }

    /// The drawing's own font, then the fonts of the library, a row each; clicking one shows it.
    fn library_list(&mut self, ui: &mut Ui, editor: &Editor) {
        ui.label(FontsText::BuiltInLibrary.to_string());
        let mut chosen = None;
        let scroll = std::mem::take(&mut self.scroll_to_choice);
        egui::Frame::group(ui.style())
            .fill(ui.visuals().extreme_bg_color)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 2.0;
                let own = editor.session.drawing_font();
                let rows = std::iter::once((FontsText::DocumentFont.show(), own, None)).chain(
                    self.builtins
                        .iter()
                        .zip(&mut self.names)
                        .map(|(entry, sheet)| {
                            (Cow::Borrowed(entry.name), &entry.font, Some(sheet))
                        }),
                );
                for (index, (name, font, sheet)) in rows.enumerate() {
                    let selected = self.label == name;
                    let response = library_row(ui, &name, font, sheet, selected);
                    if selected && scroll {
                        response.scroll_to_me(None);
                    }
                    if response.clicked() {
                        chosen = Some(index);
                    }
                }
            });
        if let Some(index) = chosen {
            self.choose(index, editor);
        }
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
                Err(error) => self.error(
                    FontsText::CouldNotStartConversion {
                        error: error.to_string(),
                    }
                    .to_string(),
                ),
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
                    self.error(FontsText::FontFileUnreadable.to_string());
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
                self.error(FontsText::ConversionUnfinished.to_string());
            }
        }
    }

    /// The settings of a conversion, and the way to apply them.
    fn import_controls(&mut self, ui: &mut Ui) {
        if self.bytes.is_some() {
            widgets::row(ui, |ui| {
                let widest_cell = FontsText::Pixels {
                    value: asciitect_core::MAX_CELL_SIZE,
                }
                .to_string();
                ui.label(FontsText::Cell.to_string());
                widgets::steady_value(
                    ui,
                    egui::DragValue::new(&mut self.options.cell_w)
                        .range(1..=asciitect_core::MAX_CELL_SIZE)
                        .suffix(FontsText::PixelsSuffix.to_string()),
                    &widest_cell,
                );
                ui.label("×");
                widgets::steady_value(
                    ui,
                    egui::DragValue::new(&mut self.options.cell_h)
                        .range(1..=asciitect_core::MAX_CELL_SIZE)
                        .suffix(FontsText::PixelsSuffix.to_string()),
                    &widest_cell,
                );
                ui.label(FontsText::TypeSize.to_string());
                // A typed size may show two decimals.
                widgets::steady_value(
                    ui,
                    egui::DragValue::new(&mut self.options.pixel_height)
                        .range(1.0..=asciitect_io::MAX_PIXEL_HEIGHT)
                        .suffix(FontsText::PixelsSuffix.to_string()),
                    &FontsText::TypeSizePixels {
                        value: asciitect_io::MAX_PIXEL_HEIGHT,
                    }
                    .to_string(),
                );
            });
            ui.add(
                egui::Slider::new(&mut self.options.threshold, 1..=255)
                    .text(FontsText::InkThreshold.to_string()),
            );
            if ui
                .add_enabled(
                    !self.busy(),
                    egui::Button::new(FontsText::UpdatePreview.to_string()),
                )
                .clicked()
            {
                self.start_import();
            }
            let changed = !self.busy() && self.settings_changed();
            let hint = FontsText::UpdatePreviewHint.to_string();
            widgets::message_slot(
                ui,
                &[&hint],
                changed.then(|| egui::RichText::new(hint.clone()).weak()),
            );
            ui.weak(FontsText::ImportNote.to_string());
        }
    }

    /// The font previewed, or the work that makes it: the line that says which, then the
    /// sample, drawn or left empty. Both take the same place whatever they show, so a
    /// conversion that starts or ends moves nothing under them.
    fn preview_controls(&mut self, ui: &mut Ui) {
        let working = if self.job.is_some() {
            Some(FontsText::ConvertingFont)
        } else if self.reading.is_some() {
            Some(FontsText::ReadingFont)
        } else {
            None
        };
        let font = self.preview.as_ref().filter(|_| working.is_none());
        let line = vec2(ui.available_width(), ui.spacing().interact_size.y);
        widgets::fixed_region(ui, line, |ui| {
            ui.horizontal(|ui| {
                if let Some(working) = working {
                    ui.spinner();
                    ui.label(working.to_string());
                } else if let Some(font) = font {
                    ui.weak(
                        FontsText::PreviewSummary {
                            glyphs: font.glyphs().len(),
                            width: font.cell_w(),
                            height: font.cell_h(),
                        }
                        .to_string(),
                    );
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
                    let runner = Runner::start(job, self.pilot).map_err(|error| {
                        FontsText::CouldNotStartReading {
                            error: error.to_string(),
                        }
                        .to_string()
                    })?;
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
                .add_enabled(
                    !self.busy(),
                    egui::Button::new(FontsText::OpenFont.to_string()),
                )
                .clicked()
            {
                *request = Some(Request::Open);
            }
            ui.weak(".asciifont, .ttf, .otf"); // text-ok: file extensions, spelled alike in every language
        });
    }

    /// The only way out of a page for the document's font: a download.
    fn export_controls(&mut self, ui: &mut Ui, request: &mut Option<Request>) {
        if ui.button(FontsText::ExportAsciifont.to_string()).clicked() {
            *request = Some(Request::Export);
        }
    }
}

/// The height the font panel leaves around its scrolling list, in points: its title, its
/// message, its buttons and its frame, and a few points to spare. The panel is as tall as the
/// window, so what it holds must not be taller.
const AROUND_THE_LIST: f32 = 160.0;

/// The lines kept for the message of the font panel, an error most of the time.
const MESSAGE_LINES: usize = 2;

/// The size of a font's cell, in its pixels.
fn cell_of(font: &Font) -> (u32, u32) {
    (font.cell_w(), font.cell_h())
}

/// What the preview writes: letters, digits and signs, then what a font for drawing may lack:
/// frames of every kind, blocks, shades, quarters, a few accents.
const SAMPLE: [&str; 4] = [
    "ABCDEFGHIJKLMNOPQRSTUVWXYZ", // text-ok: a specimen of characters, not a sentence
    "abcdefghijklmnopqrstuvwxyz", // text-ok
    "0123456789 !?@#$%&+-=()[]",
    "┌─┐╔═╗╭━╮░▒▓█▀▄▌▐▖▗▘▝ éàçü", // text-ok
];

/// The place of one character of the preview, in points.
const SAMPLE_CELL: egui::Vec2 = vec2(16.0, 32.0);

/// The characters of `SAMPLE`, in order, that `font` has no glyph for.
fn absent(font: &Font) -> Vec<char> {
    SAMPLE
        .iter()
        .flat_map(|line| line.chars())
        .filter(|&ch| font.by_char(ch).is_none())
        .collect()
}

/// The sample lines in `font`, with a dotted place for each character it lacks; their place
/// alone without one.
fn sample(ui: &mut Ui, font: Option<&Font>, sheet: &mut GlyphSheet) {
    let missing = font.map(absent).unwrap_or_default();
    for line in SAMPLE {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 1.0;
            for ch in line.chars() {
                let (rect, _) = ui.allocate_exact_size(SAMPLE_CELL, egui::Sense::hover());
                let Some(font) = font else {
                    continue;
                };
                if missing.contains(&ch) {
                    dotted_cell(ui, rect);
                } else if let Some(id) = font.by_char(ch) {
                    glyphs::paint_glyph(ui, sheet, font, id, rect, crate::theme::TEXT);
                }
            }
        });
    }
}

/// The place of a character the font lacks: a dotted outline in the grey of secondary text, so
/// that it is not mistaken for a space.
fn dotted_cell(ui: &Ui, rect: Rect) {
    dotted_outline(ui.painter(), rect.shrink(2.0), crate::theme::DIM);
}

/// A dotted outline in `color`: in the grey of secondary text, it marks a character a font
/// lacks, in the panel as on the drawing; in blue, the path of a lasso.
pub(crate) fn dotted_outline(painter: &egui::Painter, rect: Rect, color: egui::Color32) {
    let outline = [
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
        rect.left_top(),
    ];
    let dashes = egui::Shape::dashed_line(&outline, (1.0, color), 2.0, 2.0);
    painter.extend(dashes);
}

/// The height, in points, a font's name is written at: each pixel of the font is drawn with the
/// largest whole number of screen pixels that keeps its cells within it, so that the pixels stay
/// square and sharp. A cell taller than this is written with one screen pixel per font pixel.
const NAME_HEIGHT: u32 = 20;
/// Between the edge of a row and what it holds, in points.
const ROW_PADDING: f32 = 4.0;

/// The size, in points, of one letter of a font's name on a screen of `pixels_per_point`. It is
/// counted in screen pixels, as `glyphs::drawn_size` draws, so the letter fills its box and the
/// step to the next one is its width: at 125 % or 150 % the letters still touch.
fn name_cell(font: &Font, pixels_per_point: f32) -> Vec2 {
    let scale = (NAME_HEIGHT as f32 * pixels_per_point / font.cell_h() as f32)
        .floor()
        .max(1.0);
    vec2(font.cell_w() as f32, font.cell_h() as f32) * scale / pixels_per_point
}

/// The box of each letter of `name`, left to right from `left`, centered on `center_y`. The first
/// box starts on a whole screen pixel and the others follow by whole pixels.
fn name_boxes(
    font: &Font,
    name: &str,
    left: f32,
    center_y: f32,
    pixels_per_point: f32,
) -> Vec<Rect> {
    let cell = name_cell(font, pixels_per_point);
    let start = pos2(left, center_y - cell.y / 2.0).round_to_pixels(pixels_per_point);
    (0..name.chars().count())
        .map(|index| {
            let origin = pos2(start.x + cell.x * index as f32, start.y);
            Rect::from_min_size(origin, cell)
        })
        .collect()
}

/// A row of the list: the name on the left, written with the font's own glyphs when there is a
/// `sheet` to draw them and in the interface's letters otherwise, what the font holds in grey on
/// the right, highlighted when it is the one shown.
fn library_row(
    ui: &mut Ui,
    name: &str,
    font: &Font,
    sheet: Option<&mut GlyphSheet>,
    selected: bool,
) -> egui::Response {
    let pixels_per_point = ui.ctx().pixels_per_point();
    let height = name_cell(font, pixels_per_point).y.max(NAME_HEIGHT as f32) + 2.0 * ROW_PADDING;
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), egui::Sense::click());
    // The name is drawn, not written: this is what a screen reader and a test read.
    response
        .widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, true, selected, name));
    if ui.is_rect_visible(rect) {
        let visuals = ui.visuals();
        let radius = visuals.widgets.inactive.corner_radius;
        if selected {
            ui.painter().rect(
                rect,
                radius,
                visuals.selection.bg_fill,
                visuals.selection.stroke,
                StrokeKind::Inside,
            );
        } else if response.hovered() || response.has_focus() {
            ui.painter()
                .rect_filled(rect, radius, visuals.widgets.hovered.weak_bg_fill);
        }
        // The keyboard focus has an outline of its own: on the row shown, the highlight alone
        // would not change when Tab reaches it.
        if response.has_focus() {
            ui.painter().rect_stroke(
                rect.shrink(1.0),
                radius,
                egui::Stroke::new(1.0, crate::theme::TEXT),
                StrokeKind::Inside,
            );
        }
        let left = rect.left() + 2.0 * ROW_PADDING;
        if let Some(sheet) = sheet {
            let boxes = name_boxes(font, name, left, rect.center().y, pixels_per_point);
            for (ch, at) in name.chars().zip(boxes) {
                if let Some(id) = font.by_char(ch) {
                    glyphs::paint_glyph(ui, sheet, font, id, at, crate::theme::TEXT);
                }
            }
        } else {
            ui.painter().text(
                pos2(left, rect.center().y),
                Align2::LEFT_CENTER,
                name,
                TextStyle::Body.resolve(ui.style()),
                crate::theme::TEXT,
            );
        }
        ui.painter().text(
            pos2(rect.right() - 2.0 * ROW_PADDING, rect.center().y),
            Align2::RIGHT_CENTER,
            FontsText::LibraryRowSummary {
                width: font.cell_w(),
                height: font.cell_h(),
                glyphs: font.glyphs().len(),
            }
            .to_string(),
            TextStyle::Body.resolve(ui.style()),
            crate::theme::DIM,
        );
    }
    response.on_hover_cursor(CursorIcon::PointingHand)
}

#[cfg(not(target_arch = "wasm32"))]
impl FontPanel {
    /// The fonts kept on this computer, wherever fonts can be kept. The list keeps its height
    /// while it is empty or short: the first font kept moves nothing.
    fn library_controls(&mut self, ui: &mut Ui) {
        if !self.browser && self.library_dir.is_some() {
            ui.label(FontsText::YourFonts.to_string());
            let mut chosen = None;
            let height = 90.0;
            widgets::fixed_region(ui, vec2(ui.available_width(), height), |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("font_library")
                    .max_height(height)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        if self.library.is_empty() {
                            ui.weak(FontsText::NoneYet.to_string());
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
        ui.label(FontsText::SaveDocumentFont.to_string());
        let has_library = self.library_dir.is_some();
        if has_library {
            ui.horizontal(|ui| {
                ui.label(CommonText::Name.to_string());
                ui.text_edit_singleline(&mut self.name);
            });
        }
        ui.horizontal(|ui| {
            if has_library && ui.button(FontsText::AddToLibrary.to_string()).clicked() {
                self.add_to_library(editor);
            }
            if ui.button(FontsText::ExportAsciifont.to_string()).clicked() {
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
        match save_library_font(dir, &self.name, editor.session.drawing_font()) {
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
                Err(error) => self.error(
                    FontsText::CouldNotReadLibrary {
                        error: error.to_string(),
                    }
                    .to_string(),
                ),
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
pub(crate) fn read_up_to(path: &std::path::Path, limit: u64) -> Result<Option<Vec<u8>>, String> {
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
    crate::recovery::data_dir(|key| std::env::var(key).ok()).map(|dir| dir.join("fonts")) // text-ok: a folder name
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
        return Err(FontsText::BadFontName.to_string());
    }
    // The font file is named after the font, and a file can travel to Windows.
    if crate::exchange::reserved_on_windows(name) {
        return Err(asciitect_text::FileText::NameReservedByWindows.to_string());
    }
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let text = asciitect_io::write_font_file(font);
    // Keep earlier variants. Reserving the name also handles simultaneous windows.
    for index in 1..=10000 {
        let filename = if index == 1 {
            format!("{name}.asciifont") // text-ok: a file name
        } else {
            format!("{name} {index}.asciifont") // text-ok: a file name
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
    Err(FontsText::ChooseDifferentName.to_string())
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
                Err(asciitect_text::FileText::NameReservedByWindows.to_string()),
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
        let mut editor = Editor::blank(8, 4).unwrap();
        let opened = editor.session.doc().font.clone();
        panel.open(&mut editor);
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
        panel.open(&mut editor);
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
        let mut editor = Editor::blank(8, 4).unwrap();
        let mut given = FontPanel::default();
        given.set_library(data.path().to_owned());
        given.open(&mut editor);
        assert_eq!(
            given
                .library
                .iter()
                .map(|(name, _)| name.as_str())
                .collect::<Vec<_>>(),
            ["Mine"]
        );
        let mut alone = FontPanel::default();
        alone.open(&mut editor);
        assert!(alone.library.is_empty());
        assert!(alone.message.is_none());
    }

    #[test]
    fn the_panel_of_a_new_document_keeps_its_place_and_forgets_the_rest() {
        // A folder that does not exist, in a folder of the test's own: opening the panel lists it,
        // and a relative name would list whatever the folder the tests run in holds.
        let dir = tempfile::tempdir().unwrap();
        let library = dir.path().join("fonts");
        let mut panel = FontPanel::default();
        panel.set_library(library.clone());
        panel.set_browser(false);
        panel.open(&mut Editor::blank(8, 4).unwrap());
        panel.name = "Typed".into();
        let fresh = panel.for_new_document();
        assert_eq!(fresh.library_dir, Some(library));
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

    fn library_font(name: &str) -> &'static Font {
        &builtin_fonts()
            .iter()
            .find(|entry| entry.name == name)
            .unwrap_or_else(|| panic!("no built-in font called {name}"))
            .font
    }

    /// The open panel in a window of `size`, as the application dresses it. What a person keeps
    /// on this computer is left out: the tests do not depend on the machine they run on.
    fn open_panel(size: egui::Vec2) -> egui_kittest::Harness<'static, (FontPanel, Editor)> {
        let mut editor = Editor::blank(8, 4).unwrap();
        let mut panel = FontPanel::default();
        panel.open(&mut editor);
        panel.library.clear();
        let harness = egui_kittest::Harness::builder()
            .with_size(size)
            .build_ui_state(
                |ui, (panel, editor): &mut (FontPanel, Editor)| {
                    panel.show(ui.ctx(), editor);
                },
                (panel, editor),
            );
        crate::theme::apply(&harness.ctx);
        harness
    }

    #[test]
    fn the_preview_finds_exactly_the_rounded_heavy_and_quarter_characters_missing_from_a_pc_font() {
        for pc in ["CGA Thin 8×8", "EGA 8×14", "VGA 8×16", "VGA 9×16"] {
            assert_eq!(
                absent(library_font(pc)),
                ['╭', '━', '╮', '▖', '▗', '▘', '▝'],
                "{pc}"
            );
        }
        for full in [
            "Font8x8",
            "Fixed 5×8",
            "Unscii 8",
            "Cozette",
            "Unscii 16",
            "Spleen 12×24",
        ] {
            assert!(absent(library_font(full)).is_empty(), "{full}");
        }
    }

    #[test]
    fn what_a_font_lacks_is_drawn_as_dotted_cells_and_a_font_that_lacks_nothing_has_none() {
        /// The dashes `sample` draws in the grey of a missing character.
        fn dashes(font: &Font) -> usize {
            let ctx = egui::Context::default();
            let mut sheet = GlyphSheet::default();
            let output = ctx.run_ui(egui::RawInput::default(), |ui| {
                sample(ui, Some(font), &mut sheet)
            });
            let count = output
                .shapes
                .iter()
                .filter(|clipped| {
                    matches!(&clipped.shape, egui::Shape::LineSegment { stroke, .. }
                        if stroke.color == crate::theme::DIM)
                })
                .count();
            output.drop_without_applying_deltas();
            count
        }
        assert_eq!(dashes(library_font("Unscii 16")), 0);
        let pc = library_font("VGA 8×16");
        let missing = absent(pc).len();
        // Each missing character is an outline of its own, with at least a dash on each side.
        assert!(
            dashes(pc) >= 4 * missing,
            "{} dashes for {missing} missing",
            dashes(pc)
        );
    }

    #[test]
    fn every_built_in_font_can_write_its_own_name() {
        for entry in builtin_fonts() {
            let missing: Vec<char> = entry
                .name
                .chars()
                .filter(|&ch| entry.font.by_char(ch).is_none())
                .collect();
            assert!(missing.is_empty(), "{} lacks {missing:?}", entry.name);
        }
    }

    /// The display scales of Windows (100 %, 125 %, 150 %, 175 %, 200 %, 300 %).
    const SCALES: [f32; 6] = [1.0, 1.25, 1.5, 1.75, 2.0, 3.0];

    #[test]
    fn the_boxes_of_a_name_touch_and_are_the_size_the_glyphs_are_drawn_at_any_display_scale() {
        for entry in builtin_fonts() {
            let font = &entry.font;
            for ppp in SCALES {
                let boxes = name_boxes(font, entry.name, 10.3, 40.7, ppp);
                let context = format!("{} at {ppp}", entry.name);
                assert_eq!(boxes.len(), entry.name.chars().count(), "{context}");
                let on_a_pixel = |points: f32| (points * ppp - (points * ppp).round()).abs() < 1e-3;
                assert!(
                    on_a_pixel(boxes[0].min.x) && on_a_pixel(boxes[0].min.y),
                    "{context}"
                );
                for pair in boxes.windows(2) {
                    assert!(
                        (pair[1].min.x - pair[0].max.x).abs() < 1e-3,
                        "{context}: {pair:?}"
                    );
                    assert_eq!(pair[0].min.y, pair[1].min.y, "{context}");
                }
                for at in &boxes {
                    // The size `paint_glyph` gives a glyph in this box is the box: no gap, no overlap.
                    let drawn = glyphs::drawn_size(font, at.size(), ppp);
                    assert!((drawn - at.size()).abs().max_elem() < 1e-3, "{context}");
                    // And it is a whole number of screen pixels per pixel of the font.
                    let scale = at.height() * ppp / font.cell_h() as f32;
                    assert!(
                        scale.round() >= 1.0 && (scale - scale.round()).abs() < 1e-3,
                        "{context}: {scale}"
                    );
                }
            }
        }
    }

    /// What a row really paints, not only what it plans: the letters at 125 % and 150 %.
    #[test]
    fn a_row_paints_the_letters_of_its_name_side_by_side_on_a_scaled_screen() {
        for name in ["Unscii 8", "VGA 8×16", "Cozette", "Spleen 12×24"] {
            let entry = builtin_fonts()
                .iter()
                .find(|entry| entry.name == name)
                .unwrap();
            for ppp in [1.25, 1.5] {
                let ctx = egui::Context::default();
                let mut input = egui::RawInput::default();
                input.viewports.insert(
                    input.viewport_id,
                    egui::ViewportInfo {
                        native_pixels_per_point: Some(ppp),
                        ..Default::default()
                    },
                );
                let mut sheet = GlyphSheet::default();
                let output = ctx.run_ui(input, |ui| {
                    assert_eq!(ui.ctx().pixels_per_point(), ppp);
                    library_row(ui, entry.name, &entry.font, Some(&mut sheet), false);
                });
                let mut letters: Vec<Rect> = output
                    .shapes
                    .iter()
                    .filter_map(|clipped| match &clipped.shape {
                        egui::Shape::Mesh(mesh)
                            if mesh.texture_id != egui::TextureId::default() =>
                        {
                            Some(mesh.calc_bounds())
                        }
                        _ => None,
                    })
                    .collect();
                output.drop_without_applying_deltas();
                letters.sort_by(|a, b| a.min.x.total_cmp(&b.min.x));
                let context = format!("{name} at {ppp}");
                assert_eq!(letters.len(), name.chars().count(), "{context}");
                let cell = name_cell(&entry.font, ppp);
                for letter in &letters {
                    assert!((letter.size() - cell).abs().max_elem() < 1e-3, "{context}");
                }
                for pair in letters.windows(2) {
                    assert!(
                        (pair[1].min.x - pair[0].max.x).abs() < 1e-3,
                        "{context}: {pair:?}"
                    );
                }
            }
        }
    }

    /// The keyboard reaches the rows with Tab: the one it is on must show it, the row shown on
    /// the drawing included, or Tab would seem to do nothing.
    #[test]
    fn the_row_with_the_keyboard_focus_is_outlined_even_when_it_is_the_one_shown() {
        let entry = &builtin_fonts()[0];
        let outlines = |selected: bool, focused: bool| {
            let ctx = egui::Context::default();
            let mut sheet = GlyphSheet::default();
            let mut count = 0;
            // The first frame gives the row the focus, the second paints it.
            for frame in 0..2 {
                let output = ctx.run_ui(egui::RawInput::default(), |ui| {
                    let response =
                        library_row(ui, entry.name, &entry.font, Some(&mut sheet), selected);
                    if focused && frame == 0 {
                        response.request_focus();
                    }
                });
                count = output
                    .shapes
                    .iter()
                    .filter(|clipped| {
                        matches!(&clipped.shape, egui::Shape::Rect(rect)
                            if rect.stroke.color == crate::theme::TEXT)
                    })
                    .count();
                output.drop_without_applying_deltas();
            }
            count
        };
        assert_eq!(outlines(true, false), 0);
        assert_eq!(outlines(true, true), 1, "the row shown, with the focus");
        assert_eq!(outlines(false, true), 1, "another row, with the focus");
    }

    #[test]
    fn the_library_lists_every_built_in_font_by_name() {
        use egui_kittest::kittest::Queryable;
        let mut harness = open_panel(vec2(800.0, 900.0));
        harness.run();
        harness.get_by_label("Built-in library");
        let tops: Vec<f32> = builtin_fonts()
            .iter()
            .map(|entry| {
                harness
                    .get_by_role_and_label(egui::accesskit::Role::Button, entry.name)
                    .rect()
                    .top()
            })
            .collect();
        assert_eq!(tops.len(), 10);
        assert!(
            tops.windows(2).all(|pair| pair[0] < pair[1]),
            "one row under the other, in the order of the library: {tops:?}"
        );
    }

    /// A dialog that moves after the window is idle puts the rows under the pointer out of place:
    /// a click aimed at one lands on another.
    #[test]
    fn the_dialog_stands_still_once_the_window_is_idle() {
        use egui::accesskit::Role;
        use egui_kittest::kittest::Queryable;
        for size in [vec2(1240.0, 820.0), vec2(820.0, 560.0), vec2(800.0, 2000.0)] {
            let mut harness = open_panel(size);
            harness.run();
            let places = |harness: &egui_kittest::Harness<'static, (FontPanel, Editor)>| {
                ["Font8x8", "Spleen 12×24", "Apply font", "Cancel"]
                    .map(|name| harness.get_by_role_and_label(Role::Button, name).rect())
            };
            let idle = places(&harness);
            harness.run_steps(8);
            assert_eq!(places(&harness), idle, "{size:?}");
        }
    }

    #[test]
    fn clicking_a_row_previews_that_font() {
        use egui::accesskit::{Role, Toggled};
        use egui_kittest::kittest::{NodeT, Queryable};
        let mut harness = open_panel(vec2(800.0, 900.0));
        harness.run();
        let vga = library_font("VGA 8×16");
        let row = |harness: &egui_kittest::Harness<'static, (FontPanel, Editor)>, name: &str| {
            harness
                .get_by_role_and_label(Role::Button, name)
                .accesskit_node()
                .toggled()
        };
        assert_eq!(row(&harness, "VGA 8×16"), Some(Toggled::False));
        harness
            .get_by_role_and_label(Role::Button, "VGA 8×16")
            .click();
        harness.run();
        harness.get_by_label(&format!("{} glyphs · 8 × 16 pixels", vga.glyphs().len()));
        assert_eq!(row(&harness, "VGA 8×16"), Some(Toggled::True));
        assert_eq!(row(&harness, "Font8x8"), Some(Toggled::False));
        assert_eq!(harness.state().0.preview.as_ref(), Some(vga));
        assert_eq!(harness.state().0.label, "VGA 8×16");
    }

    #[test]
    fn apply_stays_reachable_in_the_smallest_window() {
        use egui::accesskit::Role;
        use egui_kittest::kittest::Queryable;
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(820.0, 560.0));
        let mut harness = open_panel(screen.size());
        {
            let (panel, _) = harness.state_mut();
            panel.set_pilot(Pilot::InFrame { budget: u64::MAX });
            panel.import("Abel".into(), abel());
        }
        harness.run();
        harness.get_by_role_and_label(Role::Button, "Update preview");
        for button in ["Apply font", "Cancel"] {
            let rect = harness.get_by_role_and_label(Role::Button, button).rect();
            assert!(screen.contains_rect(rect), "{button} at {rect:?}");
        }
    }

    type PanelHarness = egui_kittest::Harness<'static, (FontPanel, Editor)>;

    /// The cell of the font the drawing is shown with.
    fn shown_cell(harness: &PanelHarness) -> (u32, u32) {
        let font = &harness.state().1.session.doc().font;
        (font.cell_w(), font.cell_h())
    }

    fn click(harness: &mut PanelHarness, name: &str) {
        use egui_kittest::kittest::Queryable;
        harness
            .get_by_role_and_label(egui::accesskit::Role::Button, name)
            .click();
        harness.run();
    }

    fn press(harness: &mut PanelHarness, key: egui::Key) {
        harness.key_press(key);
        harness.run();
    }

    #[test]
    fn a_row_picked_shows_its_font_on_the_drawing_and_cancel_gives_the_drawings_back() {
        let mut harness = open_panel(vec2(1240.0, 820.0));
        harness.run();
        let original = harness.state().1.session.doc().clone();
        let state = harness.state().1.session.state_id();
        click(&mut harness, "VGA 8×16");
        assert_eq!(shown_cell(&harness), (8, 16));
        assert_eq!(
            harness.state().1.session.state_id(),
            state,
            "nothing is kept yet"
        );
        click(&mut harness, "Cancel");
        assert!(!harness.state().0.is_open);
        assert!(!harness.state().1.session.font_trial());
        assert_eq!(harness.state().1.session.doc(), &original);
    }

    /// The panel open on a drawing with `╭` in its first cell, which the PC fonts lack.
    fn panel_on_a_corner() -> PanelHarness {
        let mut editor = Editor::blank(8, 4).unwrap();
        let corner = editor.session.doc().font.by_char('╭').unwrap();
        editor.session.brush.glyph = Some(corner);
        editor.session.pointer_down(0, 0);
        editor.session.pointer_up(0, 0);
        let mut panel = FontPanel::default();
        panel.open(&mut editor);
        panel.library.clear();
        let mut harness = egui_kittest::Harness::builder()
            .with_size(vec2(1240.0, 820.0))
            .build_ui_state(
                |ui, (panel, editor): &mut (FontPanel, Editor)| {
                    panel.show(ui.ctx(), editor);
                },
                (panel, editor),
            );
        crate::theme::apply(&harness.ctx);
        harness.run();
        harness
    }

    fn first_char(harness: &PanelHarness) -> Option<char> {
        let doc = harness.state().1.session.doc();
        let ink = doc.cel(0, 0).unwrap().get(0, 0).unwrap().ink?;
        doc.font.get(ink.glyph)?.ch()
    }

    #[test]
    fn the_panel_says_how_many_characters_of_the_drawing_the_font_lacks() {
        use egui_kittest::kittest::Queryable;
        let mut harness = panel_on_a_corner();
        harness.get_by_label(&FontsText::AllCharactersPresent.to_string());
        click(&mut harness, "VGA 8×16");
        harness.get_by_label("This font lacks 1 character of the drawing (1 cell).");
        assert!(
            harness
                .query_by_label(&FontsText::AllCharactersPresent.to_string())
                .is_none()
        );
    }

    #[test]
    fn the_closest_character_replaces_a_lacking_one_only_when_asked() {
        let mut harness = panel_on_a_corner();
        click(&mut harness, "VGA 8×16");
        click(&mut harness, "Apply font");
        assert_eq!(first_char(&harness), Some('╭'), "kept as it was");
        let mut harness = panel_on_a_corner();
        click(&mut harness, "VGA 8×16");
        {
            use egui_kittest::kittest::Queryable;
            harness
                .get_by_label(&FontsText::ReplaceLacking.to_string())
                .scroll_to_me();
            harness.run();
            harness
                .get_by_label(&FontsText::ReplaceLacking.to_string())
                .click();
            harness.run();
        }
        assert!(harness.state().1.session.replaces_lacking());
        click(&mut harness, "Apply font");
        let replaced = first_char(&harness).unwrap();
        assert_ne!(replaced, '╭');
        assert!(library_font("VGA 8×16").by_char(replaced).is_some());
    }

    #[test]
    fn apply_keeps_the_font_shown_on_the_drawing_as_one_undo_step() {
        let mut harness = open_panel(vec2(1240.0, 820.0));
        harness.run();
        let original = harness.state().1.session.doc().clone();
        click(&mut harness, "Fixed 5×8");
        click(&mut harness, "Spleen 12×24");
        click(&mut harness, "Apply font");
        assert!(!harness.state().0.is_open);
        assert!(!harness.state().1.session.font_trial());
        assert_eq!(shown_cell(&harness), (12, 24));
        let (_, editor) = harness.state_mut();
        editor.session.undo();
        assert_eq!(editor.session.doc(), &original);
    }

    #[test]
    fn escape_gives_the_drawing_its_font_back() {
        let mut harness = open_panel(vec2(1240.0, 820.0));
        harness.run();
        let original = harness.state().1.session.doc().clone();
        click(&mut harness, "Fixed 5×8");
        assert_eq!(shown_cell(&harness), (5, 8));
        press(&mut harness, egui::Key::Escape);
        assert!(!harness.state().0.is_open);
        assert_eq!(harness.state().1.session.doc(), &original);
    }

    #[test]
    fn the_list_starts_on_the_drawings_own_font_and_a_click_on_it_brings_it_back() {
        use egui::accesskit::{Role, Toggled};
        use egui_kittest::kittest::{NodeT, Queryable};
        let mut harness = open_panel(vec2(1240.0, 820.0));
        harness.run();
        let original = harness.state().1.session.doc().font.clone();
        let toggled = |harness: &PanelHarness, name: &str| {
            harness
                .get_by_role_and_label(Role::Button, name)
                .accesskit_node()
                .toggled()
        };
        assert_eq!(toggled(&harness, "Document font"), Some(Toggled::True));
        click(&mut harness, "Spleen 12×24");
        assert_eq!(toggled(&harness, "Document font"), Some(Toggled::False));
        click(&mut harness, "Document font");
        assert_eq!(toggled(&harness, "Document font"), Some(Toggled::True));
        assert_eq!(harness.state().1.session.doc().font, original);
    }

    #[test]
    fn the_arrow_keys_walk_the_list_and_the_drawing_follows() {
        let mut harness = open_panel(vec2(1240.0, 820.0));
        harness.run();
        let original = harness.state().1.session.doc().font.clone();
        let label = |harness: &PanelHarness| harness.state().0.label.clone();
        press(&mut harness, egui::Key::ArrowDown);
        assert_eq!(label(&harness), "Font8x8");
        press(&mut harness, egui::Key::ArrowDown);
        assert_eq!(label(&harness), "Fixed 5×8");
        assert_eq!(shown_cell(&harness), (5, 8));
        press(&mut harness, egui::Key::ArrowUp);
        press(&mut harness, egui::Key::ArrowUp);
        assert_eq!(label(&harness), "Document font");
        assert_eq!(harness.state().1.session.doc().font, original);
        press(&mut harness, egui::Key::ArrowUp);
        assert_eq!(
            label(&harness),
            "Document font",
            "the top of the list holds"
        );
        for _ in 0..builtin_fonts().len() + 3 {
            press(&mut harness, egui::Key::ArrowDown);
        }
        assert_eq!(
            label(&harness),
            "Spleen 12×24",
            "the bottom of the list holds"
        );
        assert_eq!(shown_cell(&harness), (12, 24));
    }

    #[test]
    fn the_drawing_is_fitted_again_only_when_its_cells_change_size() {
        let mut harness = open_panel(vec2(1240.0, 820.0));
        harness.run();
        harness.state_mut().1.fit_pending = false;
        click(&mut harness, "Unscii 16");
        assert!(harness.state().1.fit_pending, "8 × 8 to 8 × 16");
        harness.state_mut().1.fit_pending = false;
        click(&mut harness, "VGA 8×16");
        assert!(
            !harness.state().1.fit_pending,
            "the same cell: nothing moves"
        );
        click(&mut harness, "Spleen 12×24");
        assert!(harness.state().1.fit_pending);
    }

    /// A panel opened over a drawing the person had zoomed and moved.
    fn open_panel_on_a_view(view: crate::view::View) -> PanelHarness {
        let mut editor = Editor::blank(8, 4).unwrap();
        editor.view = view;
        editor.fit_pending = false;
        let mut panel = FontPanel::default();
        panel.open(&mut editor);
        panel.library.clear();
        let mut harness = egui_kittest::Harness::builder()
            .with_size(vec2(1240.0, 820.0))
            .build_ui_state(
                |ui, (panel, editor): &mut (FontPanel, Editor)| {
                    panel.show(ui.ctx(), editor);
                },
                (panel, editor),
            );
        crate::theme::apply(&harness.ctx);
        harness.run();
        harness
    }

    const MOVED: crate::view::View = crate::view::View {
        zoom: 3.0,
        pan: vec2(40.0, -12.0),
    };

    #[test]
    fn opening_fits_the_drawing_beside_the_panel_and_cancel_puts_the_view_back() {
        let mut harness = open_panel_on_a_view(MOVED);
        assert!(
            harness.state().1.fit_pending,
            "the whole drawing is shown beside the panel"
        );
        assert!(harness.state().1.overlay_right.is_some());
        click(&mut harness, "Spleen 12×24");
        click(&mut harness, "Cancel");
        let editor = &harness.state().1;
        assert_eq!(editor.view, MOVED);
        assert!(!editor.fit_pending);
        assert_eq!(editor.overlay_right, None);
    }

    #[test]
    fn apply_puts_the_view_back_when_the_cells_keep_their_size_and_fits_the_drawing_otherwise() {
        let mut harness = open_panel_on_a_view(MOVED);
        click(&mut harness, "Unscii 8");
        click(&mut harness, "Apply font");
        let editor = &harness.state().1;
        assert_eq!(editor.view, MOVED, "8 × 8 to 8 × 8");
        assert!(!editor.fit_pending);
        assert_eq!(editor.overlay_right, None);
        let mut harness = open_panel_on_a_view(MOVED);
        click(&mut harness, "VGA 8×16");
        click(&mut harness, "Apply font");
        let editor = &harness.state().1;
        assert!(
            editor.fit_pending,
            "8 × 8 to 8 × 16: fitted to the whole canvas"
        );
        assert_eq!(editor.overlay_right, None);
    }

    #[test]
    fn the_panel_covers_the_canvas_exactly_as_far_as_it_said_when_it_opened() {
        let mut editor = Editor::blank(8, 4).unwrap();
        FontPanel::default().open(&mut editor);
        let announced = editor.overlay_right.unwrap();
        let harness = open_panel(vec2(1240.0, 820.0));
        let mut harness = harness;
        harness.run();
        let drawn = harness.state().1.overlay_right.unwrap();
        assert!(
            (drawn - announced).abs() < 0.5,
            "{announced} announced, {drawn} drawn"
        );
    }

    #[test]
    fn a_click_beside_the_panel_neither_closes_it_nor_gives_up_the_font_tried() {
        let mut harness = open_panel(vec2(1240.0, 820.0));
        harness.run();
        click(&mut harness, "Spleen 12×24");
        let beside = egui::pos2(1000.0, 400.0);
        harness.event(egui::Event::PointerMoved(beside));
        harness.event(egui::Event::PointerButton {
            pos: beside,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        });
        harness.event(egui::Event::PointerButton {
            pos: beside,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        });
        harness.run();
        assert!(harness.state().0.is_open);
        assert_eq!(shown_cell(&harness), (12, 24));
    }

    #[test]
    fn after_a_save_settled_the_drawing_the_panel_shows_its_font_on_it_again() {
        let mut harness = open_panel(vec2(1240.0, 820.0));
        harness.run();
        click(&mut harness, "Spleen 12×24");
        harness.state_mut().1.settle();
        assert_eq!(
            shown_cell(&harness),
            (8, 8),
            "the save sees the drawing's own font"
        );
        harness.run();
        assert!(harness.state().1.session.font_trial());
        assert_eq!(shown_cell(&harness), (12, 24));
    }

    #[test]
    fn a_font_read_from_a_file_shows_on_the_drawing() {
        let mut harness = open_panel(vec2(1240.0, 820.0));
        harness.run();
        let text = asciitect_io::write_font_file(library_font("Spleen 12×24"));
        harness
            .state_mut()
            .0
            .accept("big.asciifont", text.into_bytes())
            .unwrap();
        for _ in 0..50 {
            harness.run();
        }
        assert_eq!(harness.state().0.label, "big");
        assert_eq!(shown_cell(&harness), (12, 24));
    }
}
