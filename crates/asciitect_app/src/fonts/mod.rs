//! Font previews, reusable fonts and local outline-font conversion.

// Keeping, renaming, deleting and importing fonts are used in the next steps of the panel
// redesign; the panel only lists the folder for now.
#[allow(dead_code)]
mod library;
mod rows;

// The live import settings are read through it in the next steps of the panel redesign.
#[allow(dead_code)]
mod settle;

use std::path::PathBuf;
use std::sync::Arc;

use asciitect_core::Font;
use asciitect_io::{
    BuiltinFont, FontFileJob, FontImportJob, ImportOptions, Job, Step, builtin_fonts,
};
use asciitect_text::{CommonText, FontsText, Phrase};
use eframe::egui::{
    self, Align2, Rect, RichText, TextStyle, TextWrapMode, Ui, Vec2, WidgetText, vec2,
};

#[cfg(not(target_arch = "wasm32"))]
use crate::browser::FileKind;
use crate::{
    browser::is_outline_font,
    editor::Editor,
    glyphs::GlyphSheet,
    view::View,
    widgets,
    work::{Pilot, Poll, Runner},
};
use rows::library_row;

pub enum Request {
    /// A font file of any kind: a bitmap font is read as it is, an outline font is converted.
    Open,
    Export,
}

/// A row of the list, in the order the arrow keys walk them: the drawing's own font, then each
/// built-in font, then each font of "Yours".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Row {
    Drawing,
    Builtin(usize),
    Kept(usize),
}

/// A font of "Yours", as it was read when the panel opened.
struct Kept {
    name: String,
    /// The font, or why its file could not be read: such a row is listed and cannot be shown.
    font: Result<Font, String>,
    /// Its file in the folder of fonts; `None` for a font kept in memory (in a page, or in a
    /// window given no folder).
    path: Option<PathBuf>,
    /// Its name is written with its own glyphs, and a sheet holds one font only.
    sheet: GlyphSheet,
}

impl Kept {
    /// What to say when the font is chosen and could not be read: the file, then why.
    fn unreadable(&self, error: &str) -> String {
        match &self.path {
            Some(path) => format!("{}: {error}", path.display()),
            None => error.to_owned(),
        }
    }
}

#[derive(Default)]
pub struct FontPanel {
    pub is_open: bool,
    preview: Option<Font>,
    /// The row shown on the drawing, framed in the list. `None` while the font shown has no row:
    /// an imported font, until imports are listed in "Yours".
    shown: Option<Row>,
    /// The font last shown on the drawing: the preview is tried on it once it changes.
    on_drawing: Option<Font>,
    /// The row chosen with the arrow keys is scrolled into view in the next frame.
    scroll_to_choice: bool,
    builtins: &'static [BuiltinFont],
    /// One sheet per built-in font: each name is written with its own font, and a sheet holds
    /// one font only.
    names: Vec<GlyphSheet>,
    /// The sheet of the drawing's own font, which writes the name of its row.
    own_sheet: GlyphSheet,
    /// The fonts of "Yours", read from the folder when the panel opens.
    kept: Vec<Kept>,
    /// The view and the cell of the drawing when the panel opened: Cancel puts the view back, and
    /// so does Apply when the cells keep their size.
    opened_on: Option<(View, (u32, u32))>,
    options: ImportOptions,
    message: Option<String>,
    rendered_options: Option<ImportOptions>,
    pending_options: Option<ImportOptions>,
    /// The folder where the person's fonts are kept, given by whoever builds the window: with
    /// none, the panel reads no folder.
    #[cfg(not(target_arch = "wasm32"))]
    library_dir: Option<PathBuf>,
    /// The outline font being converted, as it arrived.
    bytes: Option<Arc<[u8]>>,
    /// The conversion in progress: dropped when the panel closes or another font is picked.
    job: Option<Runner<FontImportJob>>,
    /// The `.asciifont` being read, dropped as the conversion is.
    reading: Option<Runner<FontFileJob>>,
    pilot: Pilot,
    /// Lives in a page: font files come through the browser, and there is no library of fonts
    /// kept on the computer.
    browser: bool,
}

/// The width of what the panel holds, and its margin and border, in points. The content already
/// fits the right column of the window, which the panel is to cover; it lies on the left edge of
/// the window for now, so its right edge is known before it is first drawn.
pub(crate) const PANEL_WIDTH: f32 =
    crate::layout::GLYPHS_WIDTH - 2.0 * (PANEL_MARGIN + PANEL_BORDER);
pub(crate) const PANEL_MARGIN: f32 = 8.0;
pub(crate) const PANEL_BORDER: f32 = 1.0;
pub(crate) const PANEL_RIGHT: f32 = PANEL_WIDTH + 2.0 * (PANEL_MARGIN + PANEL_BORDER);

/// Between the parts of the panel, in points: tighter than elsewhere, so that the list keeps as
/// many rows as it can in the smallest window.
const PANEL_SPACING: f32 = 6.0;

/// Between the rows of the list, in points.
const ROW_SPACING: f32 = 2.0;

/// The spacing and the padding of the import settings, in points: a value to drag is as tall as
/// a line of text, so that the settings take little of the height the list needs.
const COMPACT_SPACING: Vec2 = vec2(6.0, 4.0);
const COMPACT_PADDING: Vec2 = vec2(6.0, 2.0);

/// The rows of the place kept for the import settings, whether they show or not: the export of
/// the drawing's font, the work going on (or the button that updates the preview), the cell and
/// the size, the ink.
const SETTINGS_ROWS: usize = 4;

/// The list is never lower than this, in points, however low the window.
const MIN_LIST_HEIGHT: f32 = 120.0;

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
        self.shown = Some(Row::Drawing);
        self.scroll_to_choice = false;
        self.builtins = builtin_fonts();
        self.message = None;
        self.bytes = None;
        self.job = None;
        self.reading = None;
        self.read_kept();
    }

    /// Makes the panel that of a page: font files come through the browser, and the fonts kept
    /// on the computer are not offered.
    pub fn set_browser(&mut self, browser: bool) {
        self.browser = browser;
    }

    /// Keeps the person's fonts in `dir`. The folder need not exist: it is made when the first
    /// font is kept.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn set_library(&mut self, dir: PathBuf) {
        self.library_dir = Some(dir);
    }

    /// The panel of a new document: nothing previewed, in the same place as this one (a page, or
    /// a window with its folder of fonts).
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

    /// Starts converting an outline font that arrived as `bytes`. The panel must be open: a
    /// closed panel does not look at its conversion, and the next `open` discards it.
    pub fn import(&mut self, bytes: Arc<[u8]>) {
        self.bytes = Some(bytes);
        self.preview = None;
        self.shown = None;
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
        let mut applied = false;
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
            ui.spacing_mut().item_spacing.y = PANEL_SPACING;
            // The panel is as tall as the window from the first frame, whatever it holds: each
            // part below the list has a height of its own, and the list takes the rest, so
            // nothing moves when a part changes.
            let height = ctx.content_rect().height() - 2.0 * (PANEL_MARGIN + PANEL_BORDER);
            ui.set_min_height(height);
            let bottom = ui.cursor().top() + height;
            ui.heading(FontsText::Fonts.to_string());
            // Whole points: what follows the list starts on a whole pixel, where egui puts its
            // widgets, so that none of them outgrows the place it is given.
            let list = (bottom - ui.cursor().top() - below_the_list(ui))
                .floor()
                .max(MIN_LIST_HEIGHT);
            self.list(ui, editor, list);
            self.settings(ui, &mut request);
            self.lacking_controls(ui, editor);
            // The hint of the settings shows where an error would, when there is none.
            let hint = self.message.is_none() && !self.busy() && self.settings_changed();
            match &self.message {
                Some(message) => message_zone(ui, Some((message.as_str(), crate::theme::TEXT))),
                None => {
                    let hint_text = FontsText::UpdatePreviewHint.to_string();
                    message_zone(ui, hint.then_some((hint_text.as_str(), crate::theme::DIM)));
                }
            }
            let buttons = vec2(ui.available_width(), button_height(ui));
            widgets::fixed_row(ui, buttons, |ui| {
                if ui
                    .add_enabled(
                        !self.busy(),
                        egui::Button::new(FontsText::Import.to_string()),
                    )
                    .clicked()
                {
                    request = Some(Request::Open);
                }
                let apply = CommonText::Apply.to_string();
                let cancel = CommonText::Cancel.to_string();
                let apply_size = widgets::button_size(ui, &[&apply]);
                let cancel_size = widgets::button_size(ui, &[&cancel]);
                // Apply and Cancel at the right, in the order Tab reaches them.
                let room = ui.available_width()
                    - apply_size.x
                    - cancel_size.x
                    - ui.spacing().item_spacing.x;
                ui.add_space(room.max(0.0));
                let ready = self.preview.is_some() && !self.busy() && !self.settings_changed();
                if ui
                    .add_enabled_ui(ready, |ui| {
                        ui.add_sized(apply_size, egui::Button::new(apply))
                            .on_hover_text(FontsText::MatchingNote.to_string())
                    })
                    .inner
                    .clicked()
                {
                    match editor.session.finish_font_trial() {
                        Ok(()) => applied = true,
                        Err(error) => {
                            // The drawing has its own font back: the trial starts again.
                            editor.session.begin_font_trial();
                            self.on_drawing = None;
                            self.message = Some(error.to_string());
                        }
                    }
                }
                if ui
                    .add_sized(cancel_size, egui::Button::new(cancel))
                    .clicked()
                {
                    close = true;
                }
            });
        });
        editor.overlay_right = Some(response.response.rect.right());
        // A click beside the panel closes nothing: the drawing shown there invites one.
        let escape = response.is_top_modal
            && !response.any_popup_open
            && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        if !applied && !close && !escape {
            self.show_on_drawing(editor);
        }
        if applied || close || escape {
            // Whatever closes the panel without keeping a font gives the drawing its own back.
            if !applied {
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
    /// closest characters instead. Both keep the height of their longest text: nothing below
    /// them moves.
    fn lacking_controls(&mut self, ui: &mut Ui, editor: &mut Editor) {
        let lacking = editor.session.lacking_glyphs();
        let (characters, cells) = lacking.map_or((0, 0), |lacking| {
            (lacking.len(), lacking.values().sum::<usize>())
        });
        let width = ui.available_width();
        widgets::fixed_region(ui, vec2(width, lacking_text_height(ui)), |ui| {
            if characters == 0 {
                ui.label(FontsText::AllCharactersPresent.to_string());
            } else {
                ui.label(FontsText::LacksCharacters { characters, cells }.to_string());
            }
        });
        let mut replace = editor.session.replaces_lacking();
        let changed = widgets::fixed_region(ui, vec2(width, replace_height(ui)), |ui| {
            ui.add_enabled(
                characters > 0,
                egui::Checkbox::new(&mut replace, FontsText::ReplaceLacking.to_string()),
            )
            .changed()
        });
        if changed && let Err(error) = editor.session.set_replace_lacking(replace) {
            self.error(error.to_string());
        }
    }

    /// The rows the arrow keys walk, in order: those that can be shown.
    fn walkable(&self) -> impl Iterator<Item = Row> + '_ {
        std::iter::once(Row::Drawing)
            .chain((0..self.builtins.len()).map(Row::Builtin))
            .chain(
                self.kept
                    .iter()
                    .enumerate()
                    .filter(|(_, kept)| kept.font.is_ok())
                    .map(|(index, _)| Row::Kept(index)),
            )
    }

    /// Down and up arrows pick the next and the previous row, through the three parts of the
    /// list, unless a field takes the keys. From a font that has no row, both go to the first.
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
        let rows: Vec<Row> = self.walkable().collect();
        let at = self
            .shown
            .and_then(|shown| rows.iter().position(|&row| row == shown));
        let index = match at {
            Some(index) => (index + down).saturating_sub(up).min(rows.len() - 1),
            None => 0,
        };
        self.choose(rows[index], editor);
        self.scroll_to_choice = true;
    }

    /// Previews the font of `row`. A font of "Yours" that could not be read is not shown: the
    /// message says why.
    fn choose(&mut self, row: Row, editor: &Editor) {
        let font = match row {
            Row::Drawing => editor.session.drawing_font().clone(),
            Row::Builtin(index) => self.builtins[index].font.clone(),
            Row::Kept(index) => match &self.kept[index].font {
                Ok(font) => font.clone(),
                Err(error) => {
                    self.message = Some(self.kept[index].unreadable(error));
                    return;
                }
            },
        };
        self.preview = Some(font);
        self.shown = Some(row);
        self.message = None;
        self.bytes = None;
        self.job = None;
        self.reading = None;
    }

    /// The list of `height` points, its frame included, which scrolls by itself: the drawing's own
    /// font, the built-in fonts and the person's, each part under a small grey title.
    fn list(&mut self, ui: &mut Ui, editor: &Editor, height: f32) {
        let frame = egui::Frame::group(ui.style()).fill(ui.visuals().extreme_bg_color);
        let inner = height - frame.total_margin().sum().y;
        widgets::fixed_region(ui, vec2(ui.available_width(), height), |ui| {
            frame.show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_height(inner);
                let area = egui::ScrollArea::vertical()
                    .id_salt("font_list")
                    .max_height(inner)
                    .auto_shrink([false, false]);
                crate::theme::scroll_in_lane(ui, area, |ui| self.rows(ui, editor));
            });
        });
    }

    /// The rows of the list; clicking one shows it.
    fn rows(&mut self, ui: &mut Ui, editor: &Editor) {
        ui.spacing_mut().item_spacing.y = ROW_SPACING;
        let scroll = std::mem::take(&mut self.scroll_to_choice);
        let shown = self.shown;
        let mut chosen = None;
        let mut pick = |row: Row, response: egui::Response| {
            if shown == Some(row) && scroll {
                response.scroll_to_me(None);
            }
            if response.clicked() {
                chosen = Some(row);
            }
        };
        part_title(ui, FontsText::ThisDrawing);
        let own = editor.session.drawing_font();
        let name = FontsText::DocumentFont.show();
        // Written with the drawing's own font, like every row; in the interface's letters when
        // that font cannot write it whole (a font of a few drawing glyphs).
        let writes_it = name.chars().all(|ch| own.by_char(ch).is_some());
        let response = library_row(
            ui,
            &name,
            Some(own),
            writes_it.then_some(&mut self.own_sheet),
            shown == Some(Row::Drawing),
            false,
        );
        pick(Row::Drawing, response);
        part_title(ui, FontsText::BuiltIn);
        for (index, (entry, sheet)) in self.builtins.iter().zip(&mut self.names).enumerate() {
            let row = Row::Builtin(index);
            let response = library_row(
                ui,
                entry.name,
                Some(&entry.font),
                Some(sheet),
                shown == Some(row),
                false,
            );
            pick(row, response);
        }
        part_title(ui, FontsText::Yours);
        if self.kept.is_empty() {
            ui.weak(FontsText::NoneYetImport.to_string());
        }
        for (index, kept) in self.kept.iter_mut().enumerate() {
            let row = Row::Kept(index);
            let mut response = library_row(
                ui,
                &kept.name,
                kept.font.as_ref().ok(),
                Some(&mut kept.sheet),
                shown == Some(row),
                false,
            );
            if let Err(error) = &kept.font {
                response = response.on_hover_text(error);
            }
            pick(row, response);
        }
        if let Some(row) = chosen {
            self.choose(row, editor);
        }
    }

    /// Reads "Yours" from the folder of fonts, if the window was given one and is not a page.
    fn read_kept(&mut self) {
        self.kept.clear();
        #[cfg(not(target_arch = "wasm32"))]
        if !self.browser
            && let Some(dir) = self.library_dir.clone()
        {
            match library::Library::new(dir).list() {
                Ok(fonts) => self.kept.extend(fonts.into_iter().map(|kept| Kept {
                    name: kept.name,
                    font: kept.font,
                    path: Some(kept.path),
                    sheet: GlyphSheet::default(),
                })),
                Err(error) => self.error(error),
            }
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
        if let Some(reading) = &mut self.reading {
            match reading.poll(ctx) {
                Poll::Running => {}
                Poll::Done(font) => {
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

    /// The place kept for the settings of a conversion, the same height whatever it shows: the
    /// export of the drawing's font, then the work going on or the button that applies changed
    /// settings, then the settings themselves.
    fn settings(&mut self, ui: &mut Ui, request: &mut Option<Request>) {
        let width = ui.available_width();
        widgets::fixed_region(ui, vec2(width, settings_height(ui)), |ui| {
            let line = vec2(width, compact_row_height(ui));
            let spacing = ui.spacing_mut();
            spacing.item_spacing = COMPACT_SPACING;
            spacing.button_padding = COMPACT_PADDING;
            // A slider is as tall as `interact_size` and its value a little taller: both the
            // height of a row, or the row grows by the difference.
            spacing.interact_size.y = line.y;
            widgets::fixed_row(ui, line, |ui| {
                if ui.button(FontsText::ExportAsciifont.to_string()).clicked() {
                    *request = Some(Request::Export);
                }
            });
            widgets::fixed_row(ui, line, |ui| {
                let working = if self.job.is_some() {
                    Some(FontsText::ConvertingFont)
                } else if self.reading.is_some() {
                    Some(FontsText::ReadingFont)
                } else {
                    None
                };
                if let Some(working) = working {
                    ui.spinner();
                    ui.label(working.to_string());
                } else if self.bytes.is_some()
                    && ui.button(FontsText::UpdatePreview.to_string()).clicked()
                {
                    self.start_import();
                }
            });
            if self.bytes.is_some() {
                self.import_controls(ui, line);
            }
        });
    }

    /// The settings of a conversion, a row of `line` each.
    fn import_controls(&mut self, ui: &mut Ui, line: Vec2) {
        widgets::fixed_row(ui, line, |ui| {
            let widest_cell = FontsText::Pixels {
                value: asciitect_core::MAX_CELL_SIZE,
            }
            .to_string();
            ui.label(FontsText::Cell.to_string())
                .on_hover_text(FontsText::ImportNote.to_string());
            widgets::steady_value(
                ui,
                egui::DragValue::new(&mut self.options.cell_w)
                    .range(1..=asciitect_core::MAX_CELL_SIZE)
                    .suffix(FontsText::PixelsSuffix.to_string()),
                &widest_cell,
            );
            ui.label("×"); // text-ok: a sign, spelled alike in every language
            widgets::steady_value(
                ui,
                egui::DragValue::new(&mut self.options.cell_h)
                    .range(1..=asciitect_core::MAX_CELL_SIZE)
                    .suffix(FontsText::PixelsSuffix.to_string()),
                &widest_cell,
            );
            ui.label(FontsText::Size.to_string());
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
        widgets::fixed_row(ui, line, |ui| {
            ui.add(
                egui::Slider::new(&mut self.options.threshold, 1..=255)
                    .text(FontsText::Ink.to_string()),
            );
        });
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
    /// panel's settings for an outline font (`is_outline_font`), the font itself otherwise. A
    /// file that is not a font leaves the preview as it was. It does not look at whether the
    /// panel is open: what comes from outside goes through `arrived`, which does.
    pub fn accept(&mut self, name: &str, bytes: Vec<u8>) -> Result<(), String> {
        if is_outline_font(name) {
            self.import(Arc::from(bytes));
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
                }
                Step::Pending { .. } => {
                    let runner = Runner::start(job, self.pilot).map_err(|error| {
                        FontsText::CouldNotStartReading {
                            error: error.to_string(),
                        }
                        .to_string()
                    })?;
                    self.reading = Some(runner);
                }
            }
            self.shown = None;
            self.bytes = None;
            self.job = None;
            self.message = None;
        }
        Ok(())
    }
}

/// A small grey title over a part of the list.
fn part_title(ui: &mut Ui, title: FontsText) {
    ui.label(RichText::new(title.to_string()).small().weak());
}

/// The lines kept for the message of the font panel, an error most of the time.
const MESSAGE_LINES: usize = 2;

/// The message of the panel in `color`, in a place of `MESSAGE_LINES` lines that it never
/// outgrows: a longer message (a path, most of the time) ends with an ellipsis on its last line
/// and is given whole in a tooltip, and a screen reader reads it whole.
fn message_zone(ui: &mut Ui, message: Option<(&str, egui::Color32)>) {
    let width = ui.available_width();
    let height = MESSAGE_LINES as f32 * ui.text_style_height(&TextStyle::Body);
    widgets::fixed_region(ui, vec2(width, height), |ui| {
        let Some((text, color)) = message else {
            return;
        };
        let mut job = egui::text::LayoutJob::single_section(
            text.to_owned(),
            egui::TextFormat::simple(TextStyle::Body.resolve(ui.style()), color),
        );
        job.wrap = egui::text::TextWrapping {
            max_width: width,
            max_rows: MESSAGE_LINES,
            break_anywhere: false,
            overflow_character: Some('…'), // text-ok: a sign, spelled alike in every language
        };
        let galley = ui.painter().layout_job(job);
        let elided = galley.elided;
        let response = ui.add(egui::Label::new(galley));
        if elided {
            response.on_hover_text(text);
        }
    });
}

/// The height of a button of one line: its text and its padding, at least `interact_size.y`.
fn button_height(ui: &Ui) -> f32 {
    // Rounded up: a button lays its text out on whole pixels, a little taller than the style.
    (ui.text_style_height(&TextStyle::Button) + 2.0 * ui.spacing().button_padding.y)
        .ceil()
        .max(ui.spacing().interact_size.y)
}

/// The height of a row of the import settings, laid out with `COMPACT_PADDING`.
fn compact_row_height(ui: &Ui) -> f32 {
    (ui.text_style_height(&TextStyle::Button) + 2.0 * COMPACT_PADDING.y)
        .ceil()
        .max(ui.spacing().interact_size.y)
}

/// The height kept for the import settings.
fn settings_height(ui: &Ui) -> f32 {
    SETTINGS_ROWS as f32 * compact_row_height(ui) + (SETTINGS_ROWS - 1) as f32 * COMPACT_SPACING.y
}

/// The height of the tallest of `texts`, wrapped at `width`.
fn tallest(ui: &Ui, texts: &[String], width: f32) -> f32 {
    texts
        .iter()
        .map(|text| {
            WidgetText::from(text.as_str())
                .into_galley(ui, Some(TextWrapMode::Wrap), width, TextStyle::Body)
                .size()
                .y
        })
        .fold(0.0, f32::max)
}

/// The height kept for what the font shown lacks: its longest text, wrapped in the panel.
fn lacking_text_height(ui: &Ui) -> f32 {
    tallest(
        ui,
        &[
            FontsText::AllCharactersPresent.to_string(),
            FontsText::LacksCharacters {
                characters: 99_999,
                cells: 9_999_999,
            }
            .to_string(),
        ],
        PANEL_WIDTH,
    )
}

/// The height kept for the choice to replace what lacks: its text wrapped beside its box.
fn replace_height(ui: &Ui) -> f32 {
    let spacing = ui.spacing();
    let beside = PANEL_WIDTH - spacing.icon_width - spacing.icon_spacing;
    tallest(ui, &[FontsText::ReplaceLacking.to_string()], beside).max(spacing.interact_size.y)
}

/// The height of all the panel keeps under its list, the spacing between its parts included.
fn below_the_list(ui: &Ui) -> f32 {
    let parts = [
        settings_height(ui),
        lacking_text_height(ui),
        replace_height(ui),
        MESSAGE_LINES as f32 * ui.text_style_height(&TextStyle::Body),
        button_height(ui),
    ];
    parts.iter().sum::<f32>() + parts.len() as f32 * ui.spacing().item_spacing.y
}

/// The size of a font's cell, in its pixels.
fn cell_of(font: &Font) -> (u32, u32) {
    (font.cell_w(), font.cell_h())
}

/// A dotted outline in `color`: in the grey of secondary text, it marks a character a font
/// lacks on the drawing; in blue, the path of a lasso.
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

#[cfg(not(target_arch = "wasm32"))]
impl FontPanel {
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
pub fn default_library_dir() -> Option<PathBuf> {
    crate::recovery::data_dir(|key| std::env::var(key).ok()).map(|dir| dir.join("fonts")) // text-ok: a folder name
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
            panel.import(abel());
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
        panel.import(abel());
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
        assert_eq!(panel.shown, Some(Row::Drawing));
    }

    #[test]
    fn closing_the_panel_in_the_middle_drops_the_conversion_and_nothing_lands_later() {
        let ctx = egui::Context::default();
        let mut editor = Editor::blank(16, 8).unwrap();
        let mut panel = FontPanel::default();
        panel.set_pilot(Pilot::InFrame { budget: 1 });
        panel.open(&mut editor);
        panel.import(abel());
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
        panel.import(Arc::from(&b"not a font"[..]));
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
        panel.import(abel());
        assert!(!panel.busy() && panel.message.is_some());
    }

    /// Whether the panel lists a font kept in the folder it was given.
    fn shows_a_kept_font(browser: bool) -> bool {
        use egui_kittest::kittest::Queryable;
        let data = tempfile::tempdir().unwrap();
        library::Library::new(data.path().to_owned())
            .keep("Mine", &Font::new(2, 2).unwrap())
            .unwrap();
        let mut editor = Editor::blank(8, 4).unwrap();
        let mut panel = FontPanel::default();
        panel.set_library(data.path().to_owned());
        panel.set_browser(browser);
        panel.open(&mut editor);
        let mut harness = egui_kittest::Harness::builder()
            .with_size(vec2(800.0, 900.0))
            .build_ui_state(
                |ui, (panel, editor): &mut (FontPanel, Editor)| {
                    panel.show(ui.ctx(), editor);
                },
                (panel, editor),
            );
        harness.run();
        harness.get_by_label("Yours");
        harness.query_by_label("Mine").is_some()
    }

    #[test]
    fn a_page_offers_no_list_of_fonts_kept_on_the_computer_even_when_one_is_known() {
        assert!(shows_a_kept_font(false), "the desktop panel lists them");
        assert!(!shows_a_kept_font(true), "the page's panel does not");
    }

    #[test]
    fn a_panel_lists_the_fonts_of_the_folder_it_was_given_and_of_no_other() {
        let data = tempfile::tempdir().unwrap();
        let font = Font::new(2, 2).unwrap();
        library::Library::new(data.path().to_owned())
            .keep("Mine", &font)
            .unwrap();
        let mut editor = Editor::blank(8, 4).unwrap();
        let mut given = FontPanel::default();
        given.set_library(data.path().to_owned());
        given.open(&mut editor);
        assert_eq!(
            given
                .kept
                .iter()
                .map(|kept| kept.name.as_str())
                .collect::<Vec<_>>(),
            ["Mine"]
        );
        let mut alone = FontPanel::default();
        alone.open(&mut editor);
        assert!(alone.kept.is_empty());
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
        panel.choose(Row::Builtin(2), &Editor::blank(8, 4).unwrap());
        let fresh = panel.for_new_document();
        assert_eq!(fresh.library_dir, Some(library));
        assert!(!fresh.is_open && fresh.preview.is_none());
        assert_eq!(fresh.shown, None);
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
        assert_eq!(panel.shown, None, "an import has no row yet");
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
        frames_until_idle(&mut panel, 1000);
        let mut tiny = Font::new(2, 2).unwrap();
        tiny.push(Some('#'), vec![true, false, false, true])
            .unwrap();
        let bytes = asciitect_io::write_font_file(&tiny).into_bytes();
        panel.accept("tiny.asciifont", bytes).unwrap();
        assert!(panel.job.is_none(), "a bitmap font is read as it is");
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
        assert_eq!(panel.shown, FontPanel::default().shown);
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
        panel.import(abel());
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
        panel.kept.clear();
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

    /// The open panel in a window of `size`, its folder of fonts `dir` read as it opens.
    fn open_panel_on_folder(dir: &std::path::Path, size: egui::Vec2) -> PanelHarness {
        let mut editor = Editor::blank(8, 4).unwrap();
        let mut panel = FontPanel::default();
        panel.set_library(dir.to_owned());
        panel.open(&mut editor);
        let mut harness = egui_kittest::Harness::builder()
            .with_size(size)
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

    /// A font of `glyphs` glyphs in cells of `width` by `height`, each a character of its own.
    fn font_of(width: u32, height: u32, glyphs: u32) -> Font {
        let mut font = Font::new(width, height).unwrap();
        for n in 0..glyphs {
            let bits = vec![n % 2 == 0; (width * height) as usize];
            font.push(char::from_u32(0x4E00 + n), bits).unwrap();
        }
        font
    }

    /// The top of the node called `label`, of whatever role.
    fn top_of(harness: &PanelHarness, label: &str) -> f32 {
        use egui_kittest::kittest::Queryable;
        harness.get_by_label(label).rect().top()
    }

    #[test]
    fn the_list_has_three_parts_in_order() {
        let data = tempfile::tempdir().unwrap();
        let library = library::Library::new(data.path().to_owned());
        library.keep("Zebra", &font_of(2, 2, 3)).unwrap();
        library.keep("Ant", &font_of(3, 3, 3)).unwrap();
        let harness = open_panel_on_folder(data.path(), vec2(800.0, 1600.0));
        let mut labels = vec!["This drawing", "Document font", "Built-in"];
        labels.extend(builtin_fonts().iter().map(|entry| entry.name));
        labels.extend(["Yours", "Ant", "Zebra"]);
        let tops: Vec<f32> = labels.iter().map(|label| top_of(&harness, label)).collect();
        assert!(
            tops.windows(2).all(|pair| pair[0] < pair[1]),
            "one under the other, in this order: {labels:?} {tops:?}"
        );
    }

    #[test]
    fn an_empty_folder_says_how_to_fill_it() {
        let data = tempfile::tempdir().unwrap();
        let harness = open_panel_on_folder(&data.path().join("fonts"), vec2(800.0, 1600.0));
        let none = top_of(&harness, "None yet. Import a font to keep it here.");
        assert!(none > top_of(&harness, "Yours"));
    }

    #[test]
    fn the_arrows_walk_through_the_three_parts() {
        let data = tempfile::tempdir().unwrap();
        let library = library::Library::new(data.path().to_owned());
        let ant = font_of(3, 5, 4);
        library.keep("Ant", &ant).unwrap();
        library.keep("Bee", &font_of(2, 2, 4)).unwrap();
        let mut harness = open_panel_on_folder(data.path(), vec2(1240.0, 820.0));
        let last = builtin_fonts().len() - 1;
        click(&mut harness, builtin_fonts()[last].name);
        press(&mut harness, egui::Key::ArrowDown);
        assert_eq!(harness.state().0.shown, Some(Row::Kept(0)));
        assert_eq!(harness.state().0.preview.as_ref(), Some(&ant));
        assert_eq!(shown_cell(&harness), (3, 5), "shown on the drawing");
        press(&mut harness, egui::Key::ArrowUp);
        assert_eq!(harness.state().0.shown, Some(Row::Builtin(last)));
        let font = &builtin_fonts()[last].font;
        assert_eq!(shown_cell(&harness), (font.cell_w(), font.cell_h()));
    }

    /// The texts the last frame painted, with their color: the summaries of the rows are painted,
    /// not widgets.
    fn painted_texts(harness: &PanelHarness) -> Vec<(String, egui::Color32)> {
        fn collect(shape: &egui::Shape, found: &mut Vec<(String, egui::Color32)>) {
            match shape {
                egui::Shape::Text(text) => {
                    let color = text
                        .galley
                        .job
                        .sections
                        .first()
                        .map_or(text.fallback_color, |section| section.format.color);
                    found.push((text.galley.text().to_owned(), color));
                }
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, found)),
                _ => {}
            }
        }
        let mut found = Vec::new();
        for clipped in &harness.output().shapes {
            collect(&clipped.shape, &mut found);
        }
        found
    }

    #[test]
    fn a_kept_row_shows_its_cell_and_glyphs() {
        let data = tempfile::tempdir().unwrap();
        library::Library::new(data.path().to_owned())
            .keep("Many", &font_of(8, 16, 2511))
            .unwrap();
        let harness = open_panel_on_folder(data.path(), vec2(800.0, 1600.0));
        let texts = painted_texts(&harness);
        assert!(
            texts.iter().any(|(text, _)| text == "8×16 · 2,511"),
            "{texts:?}"
        );
    }

    #[test]
    fn an_unreadable_kept_font_is_listed_greyed_and_cannot_be_shown() {
        let data = tempfile::tempdir().unwrap();
        std::fs::write(data.path().join("Broken.asciifont"), "not a font").unwrap();
        let mut harness = open_panel_on_folder(data.path(), vec2(800.0, 1600.0));
        let texts = painted_texts(&harness);
        assert!(
            texts.contains(&("Broken".to_owned(), crate::theme::DIM)),
            "{texts:?}"
        );
        let before = harness.state().1.session.doc().font.clone();
        click(&mut harness, "Broken");
        assert_eq!(harness.state().1.session.doc().font, before);
        assert_eq!(harness.state().0.shown, Some(Row::Drawing));
        let message = harness.state().0.message.clone().unwrap_or_default();
        assert!(message.contains("Broken.asciifont: "), "{message}");
        // The arrows pass it by.
        click(&mut harness, builtin_fonts().last().unwrap().name);
        press(&mut harness, egui::Key::ArrowDown);
        assert_eq!(
            harness.state().0.shown,
            Some(Row::Builtin(builtin_fonts().len() - 1))
        );
    }

    #[test]
    fn import_apply_and_cancel_are_whole_without_scrolling_at_880_by_560() {
        use egui::accesskit::Role;
        use egui_kittest::kittest::Queryable;
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(880.0, 560.0));
        let mut harness = open_panel(screen.size());
        harness.run();
        let idle = ["Import…", "Apply", "Cancel"]
            .map(|button| harness.get_by_role_and_label(Role::Button, button).rect());
        // With the settings of a conversion showing too.
        {
            let (panel, _) = harness.state_mut();
            panel.set_pilot(Pilot::InFrame { budget: u64::MAX });
            panel.import(abel());
        }
        harness.run();
        harness.get_by_role_and_label(Role::Button, "Update preview");
        for (button, before) in ["Import…", "Apply", "Cancel"].into_iter().zip(idle) {
            let rect = harness.get_by_role_and_label(Role::Button, button).rect();
            assert!(screen.contains_rect(rect), "{button} at {rect:?}");
            assert_eq!(rect, before, "{button} moved");
        }
    }

    #[test]
    fn no_part_of_the_old_panel_is_left() {
        use egui_kittest::kittest::Queryable;
        let data = tempfile::tempdir().unwrap();
        let mut harness = open_panel_on_folder(data.path(), vec2(1240.0, 820.0));
        harness
            .state_mut()
            .0
            .set_pilot(Pilot::InFrame { budget: u64::MAX });
        harness.state_mut().0.import(abel());
        harness.run();
        // "Update preview" goes in the next step, when the settings apply by themselves.
        for gone in [
            "Built-in library",
            "Your fonts",
            "Open font…",
            "Save document font",
            "Add to library",
            "Apply font",
            ".asciifont, .ttf, .otf",
            "Name",
        ] {
            assert!(harness.query_by_label(gone).is_none(), "{gone}");
        }
    }

    #[test]
    fn the_library_lists_every_built_in_font_by_name() {
        use egui_kittest::kittest::Queryable;
        let mut harness = open_panel(vec2(800.0, 900.0));
        harness.run();
        harness.get_by_label("Built-in");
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
                ["Font8x8", "Unscii 8", "Import…", "Apply", "Cancel"]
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
        assert_eq!(row(&harness, "VGA 8×16"), Some(Toggled::True));
        assert_eq!(row(&harness, "Font8x8"), Some(Toggled::False));
        assert_eq!(harness.state().0.preview.as_ref(), Some(vga));
        assert_eq!(shown_cell(&harness), (8, 16));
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
        panel.kept.clear();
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
        click(&mut harness, "Apply");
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
        click(&mut harness, "Apply");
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
        click(&mut harness, "Apply");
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
        let label = |harness: &PanelHarness| match harness.state().0.shown {
            Some(Row::Drawing) => "Document font",
            Some(Row::Builtin(index)) => builtin_fonts()[index].name,
            other => panic!("{other:?}"),
        };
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
        panel.kept.clear();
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
        click(&mut harness, "Apply");
        let editor = &harness.state().1;
        assert_eq!(editor.view, MOVED, "8 × 8 to 8 × 8");
        assert!(!editor.fit_pending);
        assert_eq!(editor.overlay_right, None);
        let mut harness = open_panel_on_a_view(MOVED);
        click(&mut harness, "VGA 8×16");
        click(&mut harness, "Apply");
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
        assert_eq!(
            harness.state().0.shown,
            None,
            "a font read from a file has no row yet"
        );
        assert_eq!(shown_cell(&harness), (12, 24));
    }

    #[test]
    fn a_message_with_a_long_path_moves_none_of_the_buttons_at_880_by_560() {
        use egui::accesskit::Role;
        use egui_kittest::kittest::Queryable;
        let data = tempfile::tempdir().unwrap();
        let mut dir = data.path().to_owned();
        for _ in 0..6 {
            dir.push("a folder with a rather long name to make the path wrap"); // text-ok: a path
        }
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("Broken.asciifont"), "not a font").unwrap();
        let mut harness = open_panel_on_folder(&dir, vec2(880.0, 560.0));
        let buttons = |harness: &PanelHarness| {
            ["Import…", "Apply", "Cancel"]
                .map(|button| harness.get_by_role_and_label(Role::Button, button).rect())
        };
        let before = buttons(&harness);
        harness.get_by_label("Broken").scroll_to_me();
        harness.run();
        click(&mut harness, "Broken");
        let message = harness.state().0.message.clone().unwrap();
        assert!(message.len() > 200, "{message}");
        // Read whole, though it shows on two lines.
        harness.get_by_label(&message);
        for (now, was) in buttons(&harness).iter().zip(before) {
            assert!(
                (now.min - was.min).length() <= 0.5 && (now.max - was.max).length() <= 0.5,
                "{was:?} moved to {now:?}"
            );
        }
    }

    #[test]
    fn the_document_font_row_is_written_with_the_drawings_own_font() {
        use egui_kittest::kittest::Queryable;
        let harness = open_panel(vec2(800.0, 900.0));
        let mut harness = harness;
        harness.run();
        let row = harness.get_by_label("Document font").rect();
        let letters = harness
            .output()
            .shapes
            .iter()
            .filter(|clipped| match &clipped.shape {
                egui::Shape::Mesh(mesh) => {
                    mesh.texture_id != egui::TextureId::default()
                        && row.contains_rect(mesh.calc_bounds())
                }
                _ => false,
            })
            .count();
        assert_eq!(letters, "Document font".chars().count());
    }
}
