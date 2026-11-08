//! Font previews, reusable fonts and local outline-font conversion.

mod library;
mod rows;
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
    icons::{self, Icon},
    shortcuts,
    view::View,
    widgets,
    work::{Pilot, Poll, Runner},
};
use rows::library_row;
use settle::Settle;

pub enum Request {
    /// A font file of any kind: a bitmap font is read as it is, an outline font is converted.
    Open,
    /// Writes `font` to a file the person chooses, proposed under `name`.
    Export { font: Font, name: String },
}

/// What a menu of the list, or a double-click on a row, asks of a font of "Yours" or of the
/// drawing's own font.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RowAction {
    /// Opens the field that renames the font of "Yours" at this index.
    Rename(usize),
    Export(Row),
    /// Asks whether to delete the font of "Yours" at this index.
    Delete(usize),
    /// Drops the font of "Yours" at this index from the list of a page.
    Remove(usize),
    /// Keeps the drawing's own font in "Yours".
    Keep,
}

/// The name of a font of "Yours" being typed in the place of its row.
struct Renaming {
    /// Its index in `kept`.
    row: usize,
    text: String,
    /// The field has been given the keyboard: it asks for it in its first frame, and again once
    /// a name was refused.
    focused: bool,
}

/// The question asked before a font of "Yours" is deleted, in the place of the message and of
/// the buttons.
struct Deleting {
    /// Its index in `kept`.
    row: usize,
}

/// A row of the list, in the order the arrow keys walk them: the drawing's own font, then each
/// built-in font, then the font on its way into "Yours", then each font of "Yours".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Row {
    #[default]
    Drawing,
    Builtin(usize),
    /// The font being read or converted, at the top of "Yours" until it is ready.
    Incoming,
    Kept(usize),
}

/// A font of "Yours", as it was read when the panel opened or kept since.
struct Kept {
    name: String,
    /// The font, or why its file could not be read: such a row is listed and cannot be shown.
    font: Result<Font, String>,
    /// Its file in the folder of fonts; `None` for a font kept in memory (in a page, in a
    /// window given no folder, or when the folder could not be written).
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

/// A font file on its way into "Yours": its provisional row, while it is read or converted.
struct Incoming {
    /// The name its row shows, and the one it is kept under if it is free.
    name: String,
    /// The file it came from, "Consolas.ttf".
    file: String,
    /// An outline font, with the settings of its conversion: it stays tweakable once kept.
    outline: Option<(Arc<[u8]>, ImportOptions)>,
    /// The row shown before it came: shown again if the file turns out not to be a font.
    was: Row,
}

/// The font converted last from an outline font while the panel is open: the only one whose
/// settings can still change. Its row shows them; leaving the row keeps the font as it was saved.
struct Tweakable {
    /// Its index in `kept`.
    row: usize,
    /// The file it came from, "Consolas.ttf".
    file: String,
    bytes: Arc<[u8]>,
    /// The settings of the font saved.
    done: ImportOptions,
    /// The settings converted last, or being converted: those of the font saved, unless a
    /// conversion failed since. Changed fields are compared with them, so settings that fail are
    /// tried once, not again every time they settle.
    asked: ImportOptions,
    /// Why the font could not be written to the folder of fonts: it stays unsaved, and the
    /// message says so again whenever another message gives way.
    unsaved: Option<String>,
}

/// A conversion under way, with the settings it converts with.
struct Conversion {
    runner: Runner<FontImportJob>,
    options: ImportOptions,
}

#[derive(Default)]
pub struct FontPanel {
    pub is_open: bool,
    preview: Option<Font>,
    /// The row shown on the drawing, framed in the list.
    shown: Row,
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
    /// The fonts of "Yours", sorted by name: read from the folder when the panel opens, and
    /// each font imported since.
    kept: Vec<Kept>,
    /// The view and the cell of the drawing when the panel opened: Cancel puts the view back, and
    /// so does Apply when the cells keep their size.
    opened_on: Option<(View, (u32, u32))>,
    /// The settings in the fields of the tweakable font, as the person leaves them.
    options: ImportOptions,
    /// The settings changed last, converted once they stay unchanged for a while.
    settle: Settle<ImportOptions>,
    message: Option<String>,
    incoming: Option<Incoming>,
    tweakable: Option<Tweakable>,
    renaming: Option<Renaming>,
    deleting: Option<Deleting>,
    /// The folder where the person's fonts are kept, given by whoever builds the window: with
    /// none, the panel reads no folder.
    #[cfg(not(target_arch = "wasm32"))]
    library_dir: Option<PathBuf>,
    /// The conversion in progress: dropped when the panel closes or another font is picked.
    job: Option<Conversion>,
    /// The `.asciifont` being read, dropped as the conversion is.
    reading: Option<Runner<FontFileJob>>,
    pilot: Pilot,
    /// Lives in a page: font files come through the browser, and there is no library of fonts
    /// kept on the computer.
    browser: bool,
    /// Where the panel lies, frame included: the right column of the window, from under the top
    /// bar to over the status bar. Whoever lays out the window sets it in every frame; until then
    /// the panel is not drawn.
    place: Option<Rect>,
}

/// The margin and the border of the panel, in points; what it holds takes the rest of its place.
pub(crate) const PANEL_MARGIN: f32 = 8.0;
pub(crate) const PANEL_BORDER: f32 = 1.0;

/// Between the parts of the panel, in points: tighter than elsewhere, so that the list keeps as
/// many rows as it can in the smallest window.
const PANEL_SPACING: f32 = 6.0;

/// Between the rows of the list, in points.
const ROW_SPACING: f32 = 2.0;

/// The spacing and the padding of the import settings, in points: a value to drag is as tall as
/// a line of text, so that the settings take little of the height the list needs.
const COMPACT_SPACING: Vec2 = vec2(6.0, 4.0);
const COMPACT_PADDING: Vec2 = vec2(6.0, 2.0);

/// The rows of the place kept for the import settings, whether they show or not: the file the
/// font came from, the cell and the size, the ink.
const SETTINGS_ROWS: usize = 3;

/// The list is never lower than this, in points, however low the window.
const MIN_LIST_HEIGHT: f32 = 120.0;

impl FontPanel {
    /// Opens the panel on the drawing's own font, at its place; every font previewed from now on
    /// is tried on the drawing until the panel closes.
    pub fn open(&mut self, editor: &mut Editor) {
        editor.session.begin_font_trial();
        let font = editor.session.drawing_font().clone();
        // The whole drawing is shown left of the panel.
        self.opened_on = Some((editor.view, cell_of(&font)));
        editor.overlay_left = self.place.map(|place| place.left());
        editor.fit_pending = true;
        self.is_open = true;
        self.on_drawing = Some(font.clone());
        self.preview = Some(font);
        self.shown = Row::Drawing;
        self.scroll_to_choice = false;
        self.builtins = builtin_fonts();
        self.message = None;
        self.give_up();
        self.tweakable = None;
        self.renaming = None;
        self.deleting = None;
        self.read_kept();
    }

    /// Lays the panel at `place`, frame included, from this frame on.
    pub fn set_place(&mut self, place: Rect) {
        self.place = Some(place);
    }

    /// Where the panel lies, frame included; `None` until the window lays it.
    pub fn place(&self) -> Option<Rect> {
        self.place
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
    /// a window with its folder of fonts). A page keeps the fonts imported while it is open.
    pub fn for_new_document(&mut self) -> Self {
        Self {
            browser: self.browser,
            #[cfg(not(target_arch = "wasm32"))]
            library_dir: self.library_dir.clone(),
            kept: if self.browser {
                std::mem::take(&mut self.kept)
            } else {
                Vec::new()
            },
            ..Self::default()
        }
    }

    /// How the next conversions advance. The font never depends on it.
    pub fn set_pilot(&mut self, pilot: Pilot) {
        self.pilot = pilot;
    }

    /// Starts converting an outline font that arrived as `bytes` from the file called `file`,
    /// with the settings every import starts with. Its row waits at the top of "Yours" until it
    /// is kept there. The panel must be open: a closed panel does not look at its conversion,
    /// and the next `open` discards it.
    pub fn import(&mut self, file: &str, bytes: Arc<[u8]>) {
        let options = ImportOptions::default();
        self.incoming(file);
        if let Some(incoming) = &mut self.incoming {
            incoming.outline = Some((bytes.clone(), options));
        }
        if let Err(message) = self.convert(bytes, options) {
            self.drop_incoming();
            self.error(message);
        }
    }

    pub fn show(&mut self, ctx: &egui::Context, editor: &mut Editor) -> Option<Request> {
        // Not laid yet, or in a place too small for its own frame: there is nothing to draw in.
        let frame_size = Vec2::splat(2.0 * (PANEL_MARGIN + PANEL_BORDER));
        let place = self
            .place
            .filter(|place| self.is_open && place.size().min_elem() > frame_size.min_elem())?;
        // A save settles the drawing, which gives it its own font back: the trial goes on.
        if !editor.session.font_trial() {
            editor.session.begin_font_trial();
            self.on_drawing = None;
        }
        // egui's clock, which a test harness advances by its own steps.
        let now = ctx.input(|input| input.time);
        self.poll(ctx);
        self.convert_settled(now);
        self.names
            .resize_with(self.builtins.len(), GlyphSheet::default);
        self.walk_with_keys(ctx, editor);
        self.rename_with_f2(ctx);
        let mut request = None;
        let mut close = false;
        let mut applied = false;
        // At its place, over the right column, without darkening the drawing left of it. It still
        // holds the keys and the pointer: nothing is drawn while a font is tried.
        let id = egui::Id::new("fonts");
        let inner = place.size() - frame_size;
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
            .area(
                egui::Modal::default_area(id)
                    .anchor(Align2::LEFT_TOP, place.min - ctx.content_rect().min),
            )
            .backdrop_color(egui::Color32::TRANSPARENT)
            .frame(frame);
        let response = modal.show(ctx, |ui| {
            ui.set_width(inner.x);
            ui.spacing_mut().item_spacing.y = PANEL_SPACING;
            // The panel fills its place from the first frame, whatever it holds: each part below
            // the list has a height of its own, and the list takes the rest, so nothing moves
            // when a part changes.
            ui.set_min_height(inner.y);
            let bottom = ui.cursor().top() + inner.y;
            ui.heading(FontsText::Fonts.to_string());
            // Whole points: what follows the list starts on a whole pixel, where egui puts its
            // widgets, so that none of them outgrows the place it is given.
            let list = (bottom - ui.cursor().top() - below_the_list(ui))
                .floor()
                .max(MIN_LIST_HEIGHT);
            let (action, typed) = self.list(ui, editor, list);
            if let Some(action) = action {
                request = self.act(action, editor);
            }
            // After the menus: a rename kept sorts "Yours", and the indices they gave are of
            // this frame's order.
            match typed {
                Some(Typed::Keep) => self.commit_rename(),
                Some(Typed::Drop) => self.renaming = None,
                None => {}
            }
            self.settings(ui, now);
            self.lacking_controls(ui, editor);
            if self.deleting.is_some() {
                self.delete_question(ui, editor);
                return;
            }
            message_zone(
                ui,
                self.message
                    .as_deref()
                    .map(|message| (message, crate::theme::TEXT)),
            );
            let buttons = vec2(ui.available_width(), button_height(ui));
            widgets::fixed_row(ui, buttons, |ui| {
                let import = FontsText::Import.to_string();
                let tip = shortcuts::tip(&import, &FontsText::WhatImport.show(), None);
                if icons::button(ui, Icon::Import, &import, &tip, false, !self.busy()).clicked() {
                    request = Some(Request::Open);
                }
                let apply = CommonText::Apply.to_string();
                let cancel = CommonText::Cancel.to_string();
                // Apply and Cancel at the right, in the order Tab reaches them.
                let room = ui.available_width() - 2.0 * icons::BUTTON - ui.spacing().item_spacing.x;
                ui.add_space(room.max(0.0));
                // Changed settings are about to give another font: what shows is not what
                // Apply would keep.
                let ready = self.preview.is_some() && !self.busy() && !self.settle.waiting();
                let enter = shortcuts::key_name(egui::Key::Enter);
                let tip = format!(
                    "{}\n{}",
                    shortcuts::tip(&apply, &FontsText::WhatApplyFont.show(), Some(&enter)),
                    FontsText::MatchingNote
                );
                // Enter applies, unless a field takes it: the name of a font being typed.
                let entered = ready && crate::widgets::enter_answers(ui);
                if icons::button(ui, Icon::Apply, &apply, &tip, false, ready).clicked() || entered {
                    let before = editor.session.drawing_font().clone();
                    match editor.session.finish_font_trial() {
                        Ok(()) => {
                            applied = true;
                            if editor.session.doc().font != before {
                                editor.font_applied();
                            }
                        }
                        Err(error) => {
                            // The drawing has its own font back: the trial starts again.
                            editor.session.begin_font_trial();
                            self.on_drawing = None;
                            self.message = Some(error.to_string());
                        }
                    }
                }
                let esc = shortcuts::key_name(egui::Key::Escape);
                let tip = shortcuts::tip(&cancel, &FontsText::WhatCancelFont.show(), Some(&esc));
                if icons::button(ui, Icon::Cancel, &cancel, &tip, false, true).clicked() {
                    close = true;
                }
            });
        });
        editor.overlay_left = Some(response.response.rect.left());
        // A click beside the panel closes nothing: the drawing shown there invites one.
        let mut escape = response.is_top_modal
            && !response.any_popup_open
            && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        // Escape answers the question about a deletion, not the panel.
        if escape && self.deleting.take().is_some() {
            escape = false;
        }
        if !applied && !close && !escape {
            self.show_on_drawing(editor);
            // The settings changed last are converted without a further input.
            if let Some(left) = self.settle.left(now) {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
            }
        }
        if applied || close || escape {
            // Whatever closes the panel without keeping a font gives the drawing its own back.
            if !applied {
                editor.session.cancel_font_trial();
            }
            editor.overlay_left = None;
            match self.opened_on.take() {
                Some((view, cell)) if cell == cell_of(&editor.session.doc().font) => {
                    editor.view = view;
                    editor.fit_pending = false;
                }
                _ => editor.fit_pending = true,
            }
            self.is_open = false;
            self.on_drawing = None;
            // Nothing lands once the panel is closed: what was converting is written nowhere.
            self.give_up();
            self.tweakable = None;
            self.renaming = None;
            self.deleting = None;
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
            .on_hover_text(shortcuts::tip(
                &FontsText::ReplaceLacking.show(),
                &FontsText::WhatReplaceLacking.show(),
                None,
            ))
            .on_disabled_hover_text(shortcuts::tip(
                &FontsText::ReplaceLacking.show(),
                &FontsText::WhatReplaceLacking.show(),
                None,
            ))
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
            .chain(self.incoming.as_ref().map(|_| Row::Incoming))
            .chain(
                self.kept
                    .iter()
                    .enumerate()
                    .filter(|(_, kept)| kept.font.is_ok())
                    .map(|(index, _)| Row::Kept(index)),
            )
    }

    /// Down and up arrows pick the next and the previous row, through the three parts of the
    /// list, unless a field takes the keys.
    fn walk_with_keys(&mut self, ctx: &egui::Context, editor: &Editor) {
        // A menu open takes the arrows for its own entries.
        if ctx.egui_wants_keyboard_input() || egui::Popup::is_any_open(ctx) {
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
        let at = rows.iter().position(|&row| row == self.shown).unwrap_or(0);
        let index = (at + down).saturating_sub(up).min(rows.len() - 1);
        self.choose(rows[index], editor);
        self.scroll_to_choice = true;
    }

    /// Previews the font of `row`. A font of "Yours" that could not be read is not shown: the
    /// message says why. Leaving a row gives up what was being read or converted for it.
    fn choose(&mut self, row: Row, editor: &Editor) {
        if row == self.shown {
            return;
        }
        let font = match row {
            Row::Drawing => editor.session.drawing_font().clone(),
            Row::Builtin(index) => self.builtins[index].font.clone(),
            // Only ever the row shown, which was left above.
            Row::Incoming => return,
            Row::Kept(index) => match &self.kept[index].font {
                Ok(font) => font.clone(),
                Err(error) => {
                    self.message = Some(self.kept[index].unreadable(error));
                    return;
                }
            },
        };
        self.give_up();
        // Coming back to the tweakable font shows the settings of the font saved.
        if let Some(tweakable) = &mut self.tweakable {
            self.options = tweakable.done;
            tweakable.asked = tweakable.done;
        }
        self.preview = Some(font);
        self.shown = row;
        self.message = self.unsaved_note();
    }

    /// Why the tweakable font is not in the folder, while its row is the one shown.
    fn unsaved_note(&self) -> Option<String> {
        self.tweakable
            .as_ref()
            .filter(|tweakable| self.shown == Row::Kept(tweakable.row))
            .and_then(|tweakable| tweakable.unsaved.clone())
    }

    /// Drops what was being read or converted, the settings waiting to be converted, and the row
    /// of a font that has not arrived: nothing of it is written.
    fn give_up(&mut self) {
        self.job = None;
        self.reading = None;
        self.settle.clear();
        self.drop_incoming();
    }

    /// The row of the font on its way goes, and the row shown before it is shown again.
    fn drop_incoming(&mut self) {
        if let Some(incoming) = self.incoming.take()
            && self.shown == Row::Incoming
        {
            self.shown = incoming.was;
        }
    }

    /// The list of `height` points, its frame included, which scrolls by itself: the drawing's own
    /// font, the built-in fonts and the person's, each part under a small grey title. Gives what
    /// a menu of a row asked for, and what the name field was left with.
    fn list(
        &mut self,
        ui: &mut Ui,
        editor: &Editor,
        height: f32,
    ) -> (Option<RowAction>, Option<Typed>) {
        let frame = egui::Frame::group(ui.style()).fill(ui.visuals().extreme_bg_color);
        let inner = height - frame.total_margin().sum().y;
        widgets::fixed_region(ui, vec2(ui.available_width(), height), |ui| {
            frame
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.set_height(inner);
                    let area = egui::ScrollArea::vertical()
                        .id_salt("font_list")
                        .max_height(inner)
                        .auto_shrink([false, false]);
                    crate::theme::scroll_in_lane(ui, area, |ui| self.rows(ui, editor))
                })
                .inner
        })
    }

    /// The rows of the list; clicking one shows it. A font of "Yours" being renamed is a field
    /// in the place of its row. Gives what a menu of a row, or a double-click, asked for, and what
    /// the name field was left with: both are done once the list is drawn.
    fn rows(&mut self, ui: &mut Ui, editor: &Editor) -> (Option<RowAction>, Option<Typed>) {
        ui.spacing_mut().item_spacing.y = ROW_SPACING;
        let scroll = std::mem::take(&mut self.scroll_to_choice);
        let shown = self.shown;
        let mut chosen = None;
        let mut pick = |row: Row, response: egui::Response| {
            if shown == row && scroll {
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
            shown == Row::Drawing,
            false,
        );
        let mut action = None;
        let can_keep = self.can_keep();
        response.context_menu(|ui| action = drawing_menu(ui, can_keep));
        pick(Row::Drawing, response);
        part_title(ui, FontsText::BuiltIn);
        for (index, (entry, sheet)) in self.builtins.iter().zip(&mut self.names).enumerate() {
            let row = Row::Builtin(index);
            let response = library_row(
                ui,
                entry.name,
                Some(&entry.font),
                Some(sheet),
                shown == row,
                false,
            );
            pick(row, response);
        }
        part_title(ui, FontsText::Yours);
        if self.kept.is_empty() && self.incoming.is_none() {
            ui.weak(FontsText::NoneYetImport.to_string());
        }
        if let Some(incoming) = &self.incoming {
            let response =
                library_row(ui, &incoming.name, None, None, shown == Row::Incoming, true);
            pick(Row::Incoming, response);
        }
        // The tweakable font converting its new settings.
        let converting = self
            .tweakable
            .as_ref()
            .filter(|_| self.job.is_some() && self.incoming.is_none())
            .map(|tweakable| tweakable.row);
        let browser = self.browser;
        let mut typed = None;
        for (index, kept) in self.kept.iter_mut().enumerate() {
            let row = Row::Kept(index);
            if let Some(renaming) = self.renaming.as_mut().filter(|it| it.row == index) {
                let height = rows::row_height(ui, kept.font.as_ref().ok());
                typed = name_field(ui, renaming, height);
                continue;
            }
            let mut response = library_row(
                ui,
                &kept.name,
                kept.font.as_ref().ok(),
                Some(&mut kept.sheet),
                shown == row,
                converting == Some(index),
            );
            if let Err(error) = &kept.font {
                response = response.on_hover_text(error);
            }
            if response.double_clicked() {
                action = Some(RowAction::Rename(index));
            }
            let readable = kept.font.is_ok();
            response.context_menu(|ui| action = kept_menu(ui, index, readable, browser));
            pick(row, response);
        }
        if let Some(row) = chosen {
            self.choose(row, editor);
        }
        (action, typed)
    }

    /// Whether the drawing's own font can be kept in "Yours": on the desktop, in a folder of fonts.
    fn can_keep(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        return !self.browser && self.library_dir.is_some();
        #[cfg(target_arch = "wasm32")]
        false
    }

    /// F2 renames the font of "Yours" shown, unless a field takes the keys.
    fn rename_with_f2(&mut self, ctx: &egui::Context) {
        if self.renaming.is_some() || ctx.egui_wants_keyboard_input() {
            return;
        }
        if let Row::Kept(index) = self.shown
            && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::F2))
        {
            self.open_rename(index);
        }
    }

    /// Opens the field that renames the font of "Yours" at `row`, on its name.
    fn open_rename(&mut self, row: usize) {
        self.deleting = None;
        self.renaming = Some(Renaming {
            row,
            text: self.kept[row].name.clone(),
            focused: false,
        });
    }

    /// Does what a menu of the list, or a double-click, asked for; an export is for the window.
    fn act(&mut self, action: RowAction, editor: &mut Editor) -> Option<Request> {
        match action {
            RowAction::Rename(row) => self.open_rename(row),
            RowAction::Export(Row::Drawing) => {
                editor.session.finish_glyph_stroke();
                return Some(Request::Export {
                    font: editor.session.drawing_font().clone(),
                    name: editor.name(),
                });
            }
            RowAction::Export(Row::Kept(row)) => {
                let kept = &self.kept[row];
                if let Ok(font) = &kept.font {
                    return Some(Request::Export {
                        font: font.clone(),
                        name: kept.name.clone(),
                    });
                }
            }
            // No menu offers to export the other rows.
            RowAction::Export(Row::Builtin(_) | Row::Incoming) => {}
            RowAction::Delete(row) => {
                self.renaming = None;
                self.deleting = Some(Deleting { row });
            }
            RowAction::Remove(row) => self.drop_kept(row, editor),
            RowAction::Keep => self.keep_drawing_font(editor),
        }
        None
    }

    /// Keeps the drawing's own font in the folder of fonts as "My font", or the next free
    /// version of it, shows its row and opens its name to be typed.
    fn keep_drawing_font(&mut self, editor: &mut Editor) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(dir) = self.library_dir.clone() {
            editor.session.finish_glyph_stroke();
            let font = editor.session.drawing_font().clone();
            let library = library::Library::new(dir);
            match library.keep(&FontsText::DefaultFontName.to_string(), &font) {
                Ok(name) => {
                    self.kept.push(Kept {
                        path: Some(library.file(&name)),
                        name,
                        font: Ok(font),
                        sheet: GlyphSheet::default(),
                    });
                    let row = self.kept.len() - 1;
                    self.choose(Row::Kept(row), editor);
                    self.sort_kept();
                    if let Row::Kept(row) = self.shown {
                        self.open_rename(row);
                    }
                    self.scroll_to_choice = true;
                }
                Err(error) => self.error(format!("{}: {error}", library.dir().display())),
            }
        }
        #[cfg(target_arch = "wasm32")]
        let _ = editor;
    }

    /// Gives the font being renamed the name typed: its file is renamed, or, for a font kept in
    /// memory, its name changes once no other font of "Yours" has it. A refused name leaves the
    /// field open, with the keyboard, and the message says why.
    fn commit_rename(&mut self) {
        let Some(renaming) = &self.renaming else {
            return;
        };
        let (row, text) = (renaming.row, renaming.text.clone());
        match self.rename_kept(row, &text) {
            Ok(()) => {
                self.renaming = None;
                self.message = self.unsaved_note();
                self.sort_kept();
            }
            Err(why) => {
                self.message = Some(why);
                if let Some(renaming) = &mut self.renaming {
                    renaming.focused = false;
                }
            }
        }
    }

    /// Renames the font of "Yours" at `row` to `wanted`, in the folder or in memory.
    fn rename_kept(&mut self, row: usize, wanted: &str) -> Result<(), String> {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(path) = self.kept[row].path.clone()
            && let Some(dir) = self.library_dir.clone()
        {
            let library = library::Library::new(dir);
            let name = library.rename(&path, wanted)?;
            let kept = &mut self.kept[row];
            kept.path = Some(library.file(&name));
            kept.name = name;
            return Ok(());
        }
        let name = library::checked_name(wanted)?;
        let taken = self
            .kept
            .iter()
            .enumerate()
            .any(|(index, kept)| index != row && kept.name == name);
        if taken {
            return Err(FontsText::ChooseDifferentName.to_string());
        }
        self.kept[row].name = name;
        Ok(())
    }

    /// The question asked before a font of "Yours" is deleted, in the place of the message and of
    /// the buttons, which keep their heights: nothing moves when it comes or goes.
    fn delete_question(&mut self, ui: &mut Ui, editor: &Editor) {
        let Some(row) = self.deleting.as_ref().map(|deleting| deleting.row) else {
            return;
        };
        let question = FontsText::ConfirmDelete {
            name: self.kept[row].name.clone(),
        }
        .to_string();
        message_zone(ui, Some((&question, crate::theme::TEXT)));
        let buttons = vec2(ui.available_width(), button_height(ui));
        let (delete, cancel) = widgets::fixed_row(ui, buttons, |ui| {
            let delete = FontsText::Delete.to_string();
            let cancel = CommonText::Cancel.to_string();
            // The same buttons as Apply and Cancel, in their places and in the order Tab
            // reaches them: the pointer on Cancel stays on Cancel.
            let room = ui.available_width() - 2.0 * icons::BUTTON - ui.spacing().item_spacing.x;
            ui.add_space(room.max(0.0));
            let tip = shortcuts::tip(&delete, &FontsText::WhatDeleteFont.show(), None);
            let delete = icons::button(ui, Icon::Trash, &delete, &tip, false, true).clicked();
            let esc = shortcuts::key_name(egui::Key::Escape);
            let tip = shortcuts::tip(&cancel, &FontsText::WhatKeepFont.show(), Some(&esc));
            let cancel = icons::button(ui, Icon::Cancel, &cancel, &tip, false, true).clicked();
            (delete, cancel)
        });
        if cancel {
            self.deleting = None;
        } else if delete {
            self.deleting = None;
            match self.delete_kept(row, editor) {
                Ok(()) => self.message = self.unsaved_note(),
                Err(why) => self.message = Some(why),
            }
        }
    }

    /// Erases the file of the font of "Yours" at `row`, if it has one still there, and drops its
    /// row.
    fn delete_kept(&mut self, row: usize, editor: &Editor) -> Result<(), String> {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(path) = &self.kept[row].path
            && path.exists()
            && let Some(dir) = self.library_dir.clone()
        {
            library::Library::new(dir).delete(path)?;
        }
        self.drop_kept(row, editor);
        Ok(())
    }

    /// Drops the row of the font of "Yours" at `row`; the rows that point into "Yours" follow. If
    /// it was shown, the drawing's own font is shown in its place.
    fn drop_kept(&mut self, row: usize, editor: &Editor) {
        if self.shown == Row::Kept(row) {
            self.choose(Row::Drawing, editor);
        }
        self.kept.remove(row);
        let after = |index: usize| match index.cmp(&row) {
            std::cmp::Ordering::Less => Some(index),
            std::cmp::Ordering::Equal => None,
            std::cmp::Ordering::Greater => Some(index - 1),
        };
        if let Row::Kept(index) = self.shown {
            self.shown = after(index).map_or(Row::Drawing, Row::Kept);
        }
        // The row shown before an import still under way, shown again if the import fails.
        if let Some(incoming) = &mut self.incoming
            && let Row::Kept(index) = incoming.was
        {
            incoming.was = after(index).map_or(Row::Drawing, Row::Kept);
        }
        self.tweakable = self.tweakable.take().and_then(|tweakable| {
            Some(Tweakable {
                row: after(tweakable.row)?,
                ..tweakable
            })
        });
        self.renaming = self.renaming.take().and_then(|renaming| {
            Some(Renaming {
                row: after(renaming.row)?,
                ..renaming
            })
        });
        self.deleting = None;
    }

    /// Reads "Yours" from the folder of fonts, if the window was given one and is not a page. A
    /// page keeps the fonts imported while it is open.
    fn read_kept(&mut self) {
        if self.browser {
            return;
        }
        self.kept.clear();
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(dir) = self.library_dir.clone() {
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

    /// The row of a font file called `file`, shown at the top of "Yours" while the font is read or
    /// converted. What was going on is given up, and the tweakable font is the one to come.
    fn incoming(&mut self, file: &str) {
        let was = match self.shown {
            Row::Incoming => self.incoming.as_ref().map_or(Row::Drawing, |it| it.was),
            row => row,
        };
        self.give_up();
        if let Some(tweakable) = self.tweakable.take() {
            self.options = tweakable.done;
        }
        self.incoming = Some(Incoming {
            name: library::clean_name(&file_stem(file)),
            file: file.to_owned(),
            outline: None,
            was,
        });
        self.shown = Row::Incoming;
        self.message = None;
        self.scroll_to_choice = true;
    }

    /// The font on its way is ready: kept in "Yours" under the name of its row, or the first
    /// free version of it, and shown. On the desktop with a folder it is written there; in a
    /// page, without a folder, or when the folder cannot be written, it is kept in memory, and
    /// the message says why it could not be written.
    fn landed(&mut self, font: Font) {
        let Some(incoming) = self.incoming.take() else {
            return;
        };
        let (name, path, unsaved) = self.keep_new(&incoming, &font);
        if let Some(why) = &unsaved {
            self.error(why.clone());
        }
        self.kept.push(Kept {
            name,
            font: Ok(font.clone()),
            path,
            sheet: GlyphSheet::default(),
        });
        let row = self.kept.len() - 1;
        self.shown = Row::Kept(row);
        if let Some((bytes, done)) = incoming.outline {
            self.options = done;
            self.tweakable = Some(Tweakable {
                row,
                file: incoming.file,
                bytes,
                done,
                asked: done,
                unsaved,
            });
        }
        self.sort_kept();
        self.preview = Some(font);
        self.scroll_to_choice = true;
    }

    /// The name a font that arrived is kept under, its file, and why it could not be written to
    /// the folder of fonts (it is then kept in memory).
    fn keep_new(
        &self,
        incoming: &Incoming,
        font: &Font,
    ) -> (String, Option<PathBuf>, Option<String>) {
        #[cfg(not(target_arch = "wasm32"))]
        if !self.browser
            && let Some(dir) = self.library_dir.clone()
        {
            let library = library::Library::new(dir);
            match library.import(&file_stem(&incoming.file), font) {
                Ok(name) => {
                    let path = library.file(&name);
                    return (name, Some(path), None);
                }
                Err(error) => {
                    let why = format!("{}: {error}", library.dir().display());
                    return (self.free_name(&incoming.name), None, Some(why));
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        let _ = font;
        (self.free_name(&incoming.name), None, None)
    }

    /// `wanted`, or the first of `wanted 2`, `wanted 3`... that no font of "Yours" has: the rule
    /// of the folder of fonts, for the fonts kept in memory.
    fn free_name(&self, wanted: &str) -> String {
        let taken = |name: &str| self.kept.iter().any(|kept| kept.name == name);
        if !taken(wanted) {
            return wanted.to_owned();
        }
        (2..)
            .map(|index| format!("{wanted} {index}"))
            .find(|name| !taken(name))
            .unwrap_or_default()
    }

    /// Sorts "Yours" by name, as the folder lists it, the rows that point into it following.
    fn sort_kept(&mut self) {
        let mut order: Vec<usize> = (0..self.kept.len()).collect();
        order.sort_by(|&a, &b| self.kept[a].name.cmp(&self.kept[b].name));
        let new_index = |old: usize| order.iter().position(|&index| index == old).unwrap_or(old);
        if let Row::Kept(index) = self.shown {
            self.shown = Row::Kept(new_index(index));
        }
        if let Some(incoming) = &mut self.incoming
            && let Row::Kept(index) = incoming.was
        {
            incoming.was = Row::Kept(new_index(index));
        }
        if let Some(tweakable) = &mut self.tweakable {
            tweakable.row = new_index(tweakable.row);
        }
        if let Some(renaming) = &mut self.renaming {
            renaming.row = new_index(renaming.row);
        }
        if let Some(deleting) = &mut self.deleting {
            deleting.row = new_index(deleting.row);
        }
        let mut slots: Vec<Option<Kept>> = std::mem::take(&mut self.kept)
            .into_iter()
            .map(Some)
            .collect();
        self.kept = order
            .iter()
            .filter_map(|&index| slots[index].take())
            .collect();
    }

    /// Starts converting `bytes` with `options`, in place of any conversion under way.
    fn convert(&mut self, bytes: Arc<[u8]>, options: ImportOptions) -> Result<(), String> {
        self.job = None;
        let job = FontImportJob::new(bytes, options).map_err(|error| error.to_string())?;
        let runner = Runner::start(job, self.pilot).map_err(|error| {
            FontsText::CouldNotStartConversion {
                error: error.to_string(),
            }
            .to_string()
        })?;
        self.job = Some(Conversion { runner, options });
        self.message = self.unsaved_note();
        Ok(())
    }

    /// Converts the tweakable font again once its settings have stayed unchanged for a while,
    /// unless it already has them or is being converted with them.
    fn convert_settled(&mut self, now: f64) {
        let Some(options) = self.settle.due(now) else {
            return;
        };
        let Some(tweakable) = &mut self.tweakable else {
            return;
        };
        if self.job.as_ref().is_some_and(|job| job.options == options) {
            return;
        }
        self.job = None;
        tweakable.asked = options;
        if options == tweakable.done {
            return;
        }
        let bytes = tweakable.bytes.clone();
        if let Err(message) = self.convert(bytes, options) {
            self.error(message);
        }
    }

    /// The tweakable font converted again with `options`: it replaces the font saved under its
    /// name, in the folder or in memory, and the preview.
    fn reconverted(&mut self, font: Font, options: ImportOptions) {
        let Some(tweakable) = &mut self.tweakable else {
            return;
        };
        tweakable.done = options;
        let row = tweakable.row;
        let kept = &mut self.kept[row];
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(path) = &kept.path
            && let Some(dir) = self.library_dir.clone()
            && let Err(error) = library::Library::new(dir.clone()).replace(path, &font)
        {
            let why = format!("{}: {error}", dir.display());
            self.message = Some(why.clone());
            // Kept on the row, so the explanation comes back when another message gives way.
            tweakable.unsaved = Some(why);
        }
        kept.font = Ok(font.clone());
        if self.shown == Row::Kept(row) {
            self.preview = Some(font);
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
                    self.landed(font);
                }
                Poll::Failed(error) => {
                    self.reading = None;
                    self.drop_incoming();
                    self.error(error.to_string());
                }
                Poll::Lost => {
                    self.reading = None;
                    self.drop_incoming();
                    self.error(FontsText::FontFileUnreadable.to_string());
                }
            }
        }
        let Some(job) = &mut self.job else {
            return;
        };
        let options = job.options;
        match job.runner.poll(ctx) {
            Poll::Running => {}
            Poll::Done(font) => {
                self.job = None;
                if self.incoming.is_some() {
                    self.landed(font);
                } else {
                    self.reconverted(font, options);
                }
            }
            Poll::Failed(error) => {
                self.job = None;
                self.drop_incoming();
                self.error(error.to_string());
            }
            Poll::Lost => {
                self.job = None;
                self.drop_incoming();
                self.error(FontsText::ConversionUnfinished.to_string());
            }
        }
    }

    /// The place kept for the settings of a conversion, the same height whatever it shows: on
    /// the row of the tweakable font, the file it came from and its settings. A change of the
    /// settings waits to be converted until they stay unchanged for a while.
    fn settings(&mut self, ui: &mut Ui, now: f64) {
        let width = ui.available_width();
        widgets::fixed_region(ui, vec2(width, settings_height(ui)), |ui| {
            let line = vec2(width, compact_row_height(ui));
            let spacing = ui.spacing_mut();
            spacing.item_spacing = COMPACT_SPACING;
            spacing.button_padding = COMPACT_PADDING;
            // A slider is as tall as `interact_size` and its value a little taller: both the
            // height of a row, or the row grows by the difference.
            spacing.interact_size.y = line.y;
            let Some(tweakable) = &self.tweakable else {
                return;
            };
            if self.shown != Row::Kept(tweakable.row) {
                return;
            }
            let title = FontsText::FromFile {
                file: tweakable.file.clone(),
            }
            .to_string();
            let asked = tweakable.asked;
            widgets::fixed_row(ui, line, |ui| {
                ui.add(egui::Label::new(title).truncate())
                    .on_hover_text(FontsText::ImportNote.to_string());
            });
            self.import_controls(ui, line);
            // The settings last asked for: those waiting, else those converted last or being
            // converted, failed or not.
            let asked = self.settle.value().copied().unwrap_or(asked);
            if self.options != asked {
                self.settle.changed(self.options, now);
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
            ui.label(FontsText::Cell.to_string());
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

    /// Takes a font file called `name` that was read whole into "Yours": the start of a conversion
    /// for an outline font (`is_outline_font`), the font itself otherwise. A file that is not a
    /// font leaves the list and the preview as they were. It does not look at whether the panel
    /// is open: what comes from outside goes through `arrived`, which does.
    pub fn accept(&mut self, name: &str, bytes: Vec<u8>) -> Result<(), String> {
        if is_outline_font(name) {
            self.import(name, Arc::from(bytes));
            return Ok(());
        }
        // Another font is picked: a reading still going on is given up.
        self.give_up();
        let text = std::str::from_utf8(&bytes).map_err(|error| error.to_string())?;
        // The first slice is read at once: a small font (most of them) lands now, and a file
        // that is no font says so now. A large one goes on a slice at a time, as a conversion
        // does, and lands once it is read.
        let mut job = FontFileJob::new(Arc::from(text));
        let step = job.step().map_err(|error| error.to_string())?;
        self.incoming(name);
        match step {
            Step::Done { output, .. } => self.landed(output),
            Step::Pending { .. } => match Runner::start(job, self.pilot) {
                Ok(runner) => self.reading = Some(runner),
                Err(error) => {
                    self.drop_incoming();
                    return Err(FontsText::CouldNotStartReading {
                        error: error.to_string(),
                    }
                    .to_string());
                }
            },
        }
        Ok(())
    }
}

/// The name of the file called `file` without its extension.
fn file_stem(file: &str) -> String {
    std::path::Path::new(file)
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// What the field of a name was left with: the name typed to keep, or nothing.
enum Typed {
    Keep,
    Drop,
}

/// The field a font's name is typed in, `height` points high like the row it replaces. Enter
/// keeps the name typed; Escape or a click elsewhere drops it. Escape is taken: it does not close
/// the panel.
fn name_field(ui: &mut Ui, renaming: &mut Renaming, height: f32) -> Option<Typed> {
    let size = vec2(ui.available_width(), height);
    let response = widgets::fixed_row(ui, size, |ui| {
        ui.add(
            egui::TextEdit::singleline(&mut renaming.text)
                .desired_width(size.x)
                .margin(vec2(2.0 * rows::ROW_PADDING, rows::ROW_PADDING)),
        )
    });
    if !renaming.focused {
        response.request_focus();
        response.scroll_to_me(None);
        renaming.focused = true;
        return None;
    }
    if !response.lost_focus() {
        return None;
    }
    let escape = ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
    if !escape && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
        Some(Typed::Keep)
    } else {
        Some(Typed::Drop)
    }
}

/// An entry of a menu of the list, greyed when it cannot be used; whether it was clicked, the
/// menu then closing.
fn menu_entry(ui: &mut Ui, enabled: bool, button: egui::Button<'_>) -> bool {
    let clicked = ui.add_enabled(enabled, button).clicked();
    if clicked {
        ui.close();
    }
    clicked
}

/// The menu of the drawing's own font: keeping it in "Yours" where a folder of fonts can hold
/// it, and exporting it.
fn drawing_menu(ui: &mut Ui, can_keep: bool) -> Option<RowAction> {
    let mut action = None;
    if can_keep && menu_entry(ui, true, egui::Button::new(FontsText::KeepInMyFonts.show())) {
        action = Some(RowAction::Keep);
    }
    if menu_entry(
        ui,
        true,
        egui::Button::new(FontsText::ExportAsciifont.show()),
    ) {
        action = Some(RowAction::Export(Row::Drawing));
    }
    action
}

/// The menu of the font of "Yours" at `index`: on the desktop, renaming, exporting and deleting
/// it; in a page, where nothing is kept, exporting it and dropping it from the list. A font that
/// could not be read cannot be exported.
fn kept_menu(ui: &mut Ui, index: usize, readable: bool, browser: bool) -> Option<RowAction> {
    let mut action = None;
    if !browser {
        let f2 = ui.ctx().format_shortcut(&egui::KeyboardShortcut::new(
            egui::Modifiers::NONE,
            egui::Key::F2,
        ));
        let rename = egui::Button::new(FontsText::Rename.show()).shortcut_text(f2);
        if menu_entry(ui, true, rename) {
            action = Some(RowAction::Rename(index));
        }
    }
    let export = egui::Button::new(FontsText::ExportAsciifont.show());
    if menu_entry(ui, readable, export) {
        action = Some(RowAction::Export(Row::Kept(index)));
    }
    if browser {
        if menu_entry(
            ui,
            true,
            egui::Button::new(FontsText::RemoveFromList.show()),
        ) {
            action = Some(RowAction::Remove(index));
        }
    } else if menu_entry(ui, true, egui::Button::new(FontsText::Delete.show())) {
        action = Some(RowAction::Delete(index));
    }
    action
}

/// A small grey title over a part of the list.
fn part_title(ui: &mut Ui, title: FontsText) {
    ui.label(RichText::new(title.to_string()).small().weak());
}

/// The lines kept for the message of the font panel, an error most of the time.
const MESSAGE_LINES: usize = 2;

/// The message of the panel in `color`, in a place of `MESSAGE_LINES` lines that it never
/// outgrows, not even by a fraction of a pixel: a longer message (a path, most of the time) ends
/// with an ellipsis on its last line and is given whole in a tooltip, and a screen reader reads
/// it whole.
fn message_zone(ui: &mut Ui, message: Option<(&str, egui::Color32)>) {
    let width = ui.available_width();
    let height = MESSAGE_LINES as f32 * ui.text_style_height(&TextStyle::Body);
    let Some((text, color)) = message else {
        ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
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
    // Painted in a place of its own size, not laid out as a label, whose lines may round a
    // little taller than the style says.
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, text));
    ui.painter_at(rect).galley(rect.min, galley, color);
    if elided {
        response.on_hover_text(text);
    }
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

/// The height kept for what the font shown lacks: its longest text, wrapped in the panel, whose
/// width `ui` has.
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
        ui.available_width(),
    )
}

/// The height kept for the choice to replace what lacks: its text wrapped beside its box.
fn replace_height(ui: &Ui) -> f32 {
    let spacing = ui.spacing();
    let beside = ui.available_width() - spacing.icon_width - spacing.icon_spacing;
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

    /// Whether `panel` shows, in the row of "Yours" called `name`, Abel as the importer converts
    /// it with `options`, and keeps those settings for it.
    fn lands_abel(panel: &FontPanel, name: &str, options: ImportOptions) {
        let expected = asciitect_io::import_ttf(&abel(), options).unwrap();
        let Row::Kept(row) = panel.shown else {
            panic!("{:?} is not a row of Yours", panel.shown);
        };
        assert_eq!(panel.kept[row].name, name);
        assert_eq!(panel.kept[row].font.as_ref().ok(), Some(&expected));
        assert_eq!(panel.preview.as_ref(), Some(&expected));
        let tweakable = panel
            .tweakable
            .as_ref()
            .expect("an outline font stays tweakable");
        assert_eq!((tweakable.row, tweakable.done), (row, options));
        assert!(panel.incoming.is_none());
    }

    #[test]
    fn an_import_finishes_in_the_background_and_lands_in_yours() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../asciitect_io/assets/Abel-Regular.ttf");
        let mut panel = FontPanel::default();
        panel.load(&path).unwrap();
        assert!(panel.busy());
        assert_eq!(panel.shown, Row::Incoming);
        let started = std::time::Instant::now();
        let ctx = egui::Context::default();
        // Far above any machine; only a failure waits that long.
        while panel.busy() && started.elapsed() < std::time::Duration::from_secs(20) {
            panel.poll(&ctx);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(!panel.busy(), "the bounded fixture must finish importing");
        lands_abel(&panel, "Abel-Regular", ImportOptions::default());
    }

    #[test]
    fn in_frames_an_import_advances_between_displays_and_lands_in_yours() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../asciitect_io/assets/Abel-Regular.ttf");
        let mut panel = FontPanel::default();
        panel.set_pilot(Pilot::InFrame {
            budget: crate::work::FRAME_BUDGET,
        });
        panel.load(&path).unwrap();
        assert!(panel.busy());
        assert_eq!(panel.shown, Row::Incoming);
        assert!(frames_until_idle(&mut panel, 1000) > 1);
        lands_abel(&panel, "Abel-Regular", ImportOptions::default());
    }

    #[test]
    fn the_pace_in_frames_sets_the_number_of_frames_never_the_font() {
        let options = FontPanel::default().options;
        let direct = asciitect_io::import_ttf(&abel(), options).unwrap();
        let mut frames = Vec::new();
        for budget in [1, crate::work::FRAME_BUDGET, u64::MAX] {
            let mut panel = FontPanel::default();
            panel.set_pilot(Pilot::InFrame { budget });
            panel.import("Abel.ttf", abel());
            frames.push(frames_until_idle(&mut panel, 1000));
            assert_eq!(panel.preview.as_ref(), Some(&direct), "budget {budget}");
            lands_abel(&panel, "Abel", options);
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
        panel.import("Abel.ttf", abel());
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
        assert_eq!(panel.shown, Row::Drawing);
        assert!(panel.kept.is_empty() && panel.incoming.is_none());
    }

    #[test]
    fn closing_the_panel_in_the_middle_drops_the_conversion_and_nothing_lands_later() {
        let ctx = egui::Context::default();
        let mut editor = Editor::blank(16, 8).unwrap();
        let mut panel = FontPanel::default();
        panel.set_pilot(Pilot::InFrame { budget: 1 });
        // The size of a context that was given none.
        panel.set_place(right_column(vec2(10_000.0, 10_000.0)));
        panel.open(&mut editor);
        panel.import("Abel.ttf", abel());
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
        assert!(panel.kept.is_empty(), "no font landed after closing");
        assert!(panel.incoming.is_none() && panel.tweakable.is_none());
    }

    #[test]
    fn a_font_the_importer_refuses_is_reported_and_starts_nothing() {
        let font = asciitect_io::default_font();
        let mut panel = FontPanel {
            preview: Some(font.clone()),
            shown: Row::Builtin(1),
            ..Default::default()
        };
        panel.import("junk.ttf", Arc::from(&b"not a font"[..]));
        assert!(!panel.busy());
        assert_eq!(panel.preview, Some(font), "the font shown stays");
        assert_eq!(panel.shown, Row::Builtin(1));
        assert!(panel.incoming.is_none() && panel.kept.is_empty());
        assert_eq!(
            panel.message.as_deref(),
            Some("This file is not a valid supported outline font.")
        );
        // Settings the importer refuses, settled for the tweakable font, are reported too.
        let mut panel = FontPanel {
            pilot: Pilot::InFrame { budget: u64::MAX },
            ..Default::default()
        };
        panel.import("Abel.ttf", abel());
        frames_until_idle(&mut panel, 1000);
        let refused = ImportOptions {
            threshold: 0,
            ..ImportOptions::default()
        };
        panel.settle.changed(refused, 0.0);
        panel.convert_settled(1.0);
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
        panel.set_place(right_column(vec2(800.0, 900.0)));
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
        assert_eq!(fresh.shown, Row::Drawing);
        let mut page = FontPanel::default();
        page.set_browser(true);
        assert!(page.for_new_document().browser);
        assert!(!FontPanel::default().for_new_document().browser);
    }

    #[test]
    fn an_outline_font_that_arrives_is_converted_with_the_settings_every_import_starts_with() {
        let mut panel = FontPanel::default();
        panel.set_pilot(Pilot::InFrame { budget: u64::MAX });
        // What the fields said for an earlier font does not carry over.
        panel.options.cell_w = 9;
        panel.options.threshold = 100;
        panel.accept("Abel.ttf", abel().to_vec()).unwrap();
        assert!(panel.busy());
        frames_until_idle(&mut panel, 1000);
        lands_abel(&panel, "Abel", ImportOptions::default());
        assert_eq!(panel.options, ImportOptions::default());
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
        panel.import("Abel.ttf", abel());
        assert!(panel.reading.is_none(), "a conversion replaces it");
    }

    fn library_font(name: &str) -> &'static Font {
        &builtin_fonts()
            .iter()
            .find(|entry| entry.name == name)
            .unwrap_or_else(|| panic!("no built-in font called {name}"))
            .font
    }

    /// The right column of a window of `size`, where the window lays the panel; the tests show the
    /// panel alone, with no bars.
    fn right_column(size: egui::Vec2) -> Rect {
        Rect::from_min_max(
            egui::pos2(size.x - crate::layout::GLYPHS_WIDTH, 0.0),
            size.to_pos2(),
        )
    }

    /// The open panel in a window of `size`, as the application dresses it. What a person keeps
    /// on this computer is left out: the tests do not depend on the machine they run on.
    fn open_panel(size: egui::Vec2) -> egui_kittest::Harness<'static, (FontPanel, Editor)> {
        let mut editor = Editor::blank(8, 4).unwrap();
        let mut panel = FontPanel::default();
        panel.set_place(right_column(size));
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
        panel.set_place(right_column(size));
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
        assert_eq!(harness.state().0.shown, Row::Kept(0));
        assert_eq!(harness.state().0.preview.as_ref(), Some(&ant));
        assert_eq!(shown_cell(&harness), (3, 5), "shown on the drawing");
        press(&mut harness, egui::Key::ArrowUp);
        assert_eq!(harness.state().0.shown, Row::Builtin(last));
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
        assert_eq!(harness.state().0.shown, Row::Drawing);
        let message = harness.state().0.message.clone().unwrap_or_default();
        assert!(message.contains("Broken.asciifont: "), "{message}");
        // The arrows pass it by.
        click(&mut harness, builtin_fonts().last().unwrap().name);
        press(&mut harness, egui::Key::ArrowDown);
        assert_eq!(
            harness.state().0.shown,
            Row::Builtin(builtin_fonts().len() - 1)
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
            panel.import("Abel.ttf", abel());
        }
        harness.run();
        harness.get_by_label("From Abel.ttf");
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
        harness.state_mut().0.import("Abel.ttf", abel());
        harness.run();
        harness.get_by_label("From Abel.ttf");
        for gone in [
            "Update preview",
            "Update the preview to apply these settings.",
            "Converting font…",
            "Reading font…",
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
        panel.set_place(right_column(vec2(1240.0, 820.0)));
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
            Row::Drawing => "Document font",
            Row::Builtin(index) => builtin_fonts()[index].name,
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
        panel.set_place(right_column(vec2(1240.0, 820.0)));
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
    fn opening_fits_the_drawing_left_of_the_panel_and_cancel_puts_the_view_back() {
        let mut harness = open_panel_on_a_view(MOVED);
        assert!(
            harness.state().1.fit_pending,
            "the whole drawing is shown left of the panel"
        );
        assert!(harness.state().1.overlay_left.is_some());
        assert_eq!(harness.state().1.overlay_right, None);
        click(&mut harness, "Spleen 12×24");
        click(&mut harness, "Cancel");
        let editor = &harness.state().1;
        assert_eq!(editor.view, MOVED);
        assert!(!editor.fit_pending);
        assert_eq!(editor.overlay_left, None);
    }

    #[test]
    fn apply_puts_the_view_back_when_the_cells_keep_their_size_and_fits_the_drawing_otherwise() {
        let mut harness = open_panel_on_a_view(MOVED);
        click(&mut harness, "Unscii 8");
        click(&mut harness, "Apply");
        let editor = &harness.state().1;
        assert_eq!(editor.view, MOVED, "8 × 8 to 8 × 8");
        assert!(!editor.fit_pending);
        assert_eq!(editor.overlay_left, None);
        let mut harness = open_panel_on_a_view(MOVED);
        click(&mut harness, "VGA 8×16");
        click(&mut harness, "Apply");
        let editor = &harness.state().1;
        assert!(
            editor.fit_pending,
            "8 × 8 to 8 × 16: fitted to the whole canvas"
        );
        assert_eq!(editor.overlay_left, None);
    }

    #[test]
    fn the_panel_covers_the_canvas_exactly_as_far_as_it_said_when_it_opened() {
        let mut editor = Editor::blank(8, 4).unwrap();
        let mut panel = FontPanel::default();
        panel.set_place(right_column(vec2(1240.0, 820.0)));
        panel.open(&mut editor);
        let announced = editor.overlay_left.unwrap();
        let mut harness = open_panel(vec2(1240.0, 820.0));
        harness.run();
        let drawn = harness.state().1.overlay_left.unwrap();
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
        let beside = egui::pos2(400.0, 400.0);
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
            Row::Kept(0),
            "a font read from a file is kept in Yours"
        );
        assert_eq!(harness.state().0.kept[0].name, "big");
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

    /// The open panel at the pace of a screen (a frame every sixtieth of a second), its folder of
    /// fonts `dir`, with Abel imported from "Abel.ttf" and kept there.
    fn abel_kept_in(dir: &std::path::Path) -> PanelHarness {
        let mut editor = Editor::blank(8, 4).unwrap();
        let mut panel = FontPanel::default();
        panel.set_library(dir.to_owned());
        panel.set_pilot(Pilot::InFrame { budget: u64::MAX });
        panel.set_place(right_column(vec2(1240.0, 820.0)));
        panel.open(&mut editor);
        let mut harness = egui_kittest::Harness::builder()
            .with_size(vec2(1240.0, 820.0))
            .with_step_dt(1.0 / 60.0)
            .build_ui_state(
                |ui, (panel, editor): &mut (FontPanel, Editor)| {
                    panel.show(ui.ctx(), editor);
                },
                (panel, editor),
            );
        crate::theme::apply(&harness.ctx);
        harness.state_mut().0.import("Abel.ttf", abel());
        harness.run();
        lands_abel(&harness.state().0, "Abel", ImportOptions::default());
        harness
    }

    /// The time of the last frame, in egui's clock.
    fn time_of(harness: &PanelHarness) -> f64 {
        harness.ctx.input(|input| input.time)
    }

    fn apply_greyed(harness: &PanelHarness) -> bool {
        use egui_kittest::kittest::{NodeT, Queryable};
        harness
            .get_by_role_and_label(egui::accesskit::Role::Button, "Apply")
            .accesskit_node()
            .is_disabled()
    }

    /// The font kept in the file at `path`.
    fn font_in(path: &std::path::Path) -> Font {
        asciitect_io::read_font_file(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    #[test]
    fn a_changed_size_converts_again_half_a_second_after_the_last_change() {
        let data = tempfile::tempdir().unwrap();
        let mut harness = abel_kept_in(data.path());
        let file = data.path().join("Abel.asciifont");
        let mut started = Vec::new();
        let mut converting = false;
        let mut look = |harness: &PanelHarness, started: &mut Vec<f64>| {
            let now = harness.state().0.job.is_some();
            if now && !converting {
                started.push(time_of(harness));
            }
            converting = now;
        };
        let mut last_change = 0.0;
        for size in [15.0, 16.0, 17.0] {
            harness.state_mut().0.options.pixel_height = size;
            harness.step();
            last_change = time_of(&harness);
            look(&harness, &mut started);
            assert!(apply_greyed(&harness), "Apply waits for the new settings");
            // A fifth of a second until the next change.
            for _ in 0..12 {
                harness.step();
                look(&harness, &mut started);
            }
        }
        assert!(
            started.is_empty(),
            "nothing converts while it changes: {started:?}"
        );
        for _ in 0..60 {
            harness.step();
            look(&harness, &mut started);
        }
        assert_eq!(started.len(), 1, "one conversion: {started:?}");
        let after = started[0] - last_change;
        assert!(
            (0.5 - 1e-6..0.5 + 1.5 / 60.0).contains(&after),
            "converted {after} s after the last change"
        );
        let options = ImportOptions {
            pixel_height: 17.0,
            ..ImportOptions::default()
        };
        lands_abel(&harness.state().0, "Abel", options);
        assert_eq!(
            font_in(&file),
            asciitect_io::import_ttf(&abel(), options).unwrap()
        );
        assert!(!apply_greyed(&harness));
        harness.run();
        assert_eq!(
            std::fs::read_dir(data.path()).unwrap().count(),
            1,
            "the same file, rewritten"
        );
    }

    #[test]
    fn leaving_the_row_drops_the_waiting_settings_and_coming_back_shows_those_of_the_file() {
        use egui_kittest::kittest::Queryable;
        let data = tempfile::tempdir().unwrap();
        let mut harness = abel_kept_in(data.path());
        let file = data.path().join("Abel.asciifont");
        // A finished conversion with cells 9 wide: the file has them.
        harness.state_mut().0.options.cell_w = 9;
        harness.run_steps(40);
        let nine = ImportOptions {
            cell_w: 9,
            ..ImportOptions::default()
        };
        lands_abel(&harness.state().0, "Abel", nine);
        let saved = font_in(&file);
        // Cells 10 wide, left before they are converted.
        harness.state_mut().0.options.cell_w = 10;
        harness.step();
        assert!(harness.state().0.settle.waiting());
        click(&mut harness, "Font8x8");
        assert!(!harness.state().0.settle.waiting(), "the wait is dropped");
        assert!(harness.query_by_label("From Abel.ttf").is_none());
        harness.run_steps(40);
        assert!(harness.state().0.job.is_none(), "nothing converts");
        assert_eq!(font_in(&file), saved);
        click(&mut harness, "Abel");
        harness.get_by_label("From Abel.ttf");
        harness.get_by_value("9 px");
        assert!(harness.query_by_value("10 px").is_none());
        assert_eq!(harness.state().0.options, nine);
        harness.run_steps(40);
        assert!(
            harness.state().0.job.is_none(),
            "coming back converts nothing"
        );
        assert_eq!(font_in(&file), saved);
    }

    #[test]
    fn fonts_kept_in_memory_take_the_next_free_name() {
        let mut panel = FontPanel {
            pilot: Pilot::InFrame { budget: u64::MAX },
            ..Default::default()
        };
        let mut tiny = Font::new(2, 2).unwrap();
        tiny.push(Some('#'), vec![true, false, false, true])
            .unwrap();
        let bytes = asciitect_io::write_font_file(&tiny).into_bytes();
        for _ in 0..3 {
            panel.accept("Dots.asciifont", bytes.clone()).unwrap();
        }
        panel.accept("Ant.asciifont", bytes).unwrap();
        let names: Vec<&str> = panel.kept.iter().map(|kept| kept.name.as_str()).collect();
        assert_eq!(names, ["Ant", "Dots", "Dots 2", "Dots 3"]);
        assert!(panel.kept.iter().all(|kept| kept.path.is_none()));
        assert_eq!(panel.shown, Row::Kept(0), "the last one, sorted first");
        assert!(panel.tweakable.is_none(), "a bitmap font has no settings");
    }

    #[test]
    fn refused_settings_are_tried_once_and_apply_comes_back_on_the_last_good_font() {
        let data = tempfile::tempdir().unwrap();
        let mut harness = abel_kept_in(data.path());
        let good = harness.state().0.preview.clone();
        // A source the importer refuses whatever the settings: the fields cannot give settings
        // it refuses (they hold their values within its bounds), and a conversion can still fail.
        {
            let panel = &mut harness.state_mut().0;
            panel.tweakable.as_mut().unwrap().bytes = Arc::from(&b"not a font"[..]);
            panel.options.cell_w = 9;
        }
        let mut attempts = 0;
        // Five seconds at the frames of a screen.
        for _ in 0..300 {
            harness.step();
            if harness.state_mut().0.message.take().is_some() {
                attempts += 1;
            }
        }
        assert_eq!(attempts, 1, "tried once");
        let panel = &harness.state().0;
        assert!(!panel.settle.waiting() && !panel.busy());
        assert_eq!(panel.preview, good, "the last good font stays shown");
        assert!(!apply_greyed(&harness));
    }

    #[test]
    fn an_import_scrolls_the_list_to_its_row_while_it_converts_and_once_kept() {
        use egui_kittest::kittest::Queryable;
        let data = tempfile::tempdir().unwrap();
        let library = library::Library::new(data.path().to_owned());
        // Enough fonts sorted before Abel for its kept row to lie far below where it waited.
        for index in 1..=12 {
            library
                .keep(&format!("Aa {index:02}"), &font_of(2, 2, 3))
                .unwrap();
        }
        let mut harness = open_panel_on_folder(data.path(), vec2(880.0, 560.0));
        // Where the rows are painted: the clip of the first title of the list, which shows now.
        let title = harness.get_by_label("This drawing").rect();
        let list = harness
            .output()
            .shapes
            .iter()
            .filter(|clipped| {
                title
                    .expand(0.5)
                    .contains_rect(clipped.shape.visual_bounding_rect())
            })
            .map(|clipped| clipped.clip_rect)
            .max_by(|a, b| a.height().total_cmp(&b.height()))
            .expect("the title paints");
        let visible = |harness: &PanelHarness, name: &str| {
            list.expand(0.5)
                .contains_rect(harness.get_by_label(name).rect())
        };
        assert!(!visible(&harness, "Aa 01"), "Yours starts below the fold");
        // Slowly enough to be seen waiting.
        harness
            .state_mut()
            .0
            .set_pilot(Pilot::InFrame { budget: 1 });
        harness.state_mut().0.import("Abel.ttf", abel());
        harness.run_steps(6);
        assert_eq!(harness.state().0.shown, Row::Incoming);
        assert!(visible(&harness, "Abel"), "the row waiting is in view");
        // Given up, then imported again, at once: the row kept lies twelve rows lower.
        {
            let (panel, editor) = harness.state_mut();
            panel.choose(Row::Drawing, editor);
        }
        harness.step();
        assert!(!harness.state().0.busy());
        harness
            .state_mut()
            .0
            .set_pilot(Pilot::InFrame { budget: u64::MAX });
        harness.state_mut().0.import("Abel.ttf", abel());
        harness.run();
        assert_eq!(harness.state().0.shown, Row::Kept(12));
        assert!(visible(&harness, "Abel"), "the row kept is in view");
    }

    #[test]
    fn a_panel_the_window_has_not_laid_draws_nothing_and_a_tiny_place_holds_nothing() {
        let ctx = egui::Context::default();
        let mut editor = Editor::blank(8, 4).unwrap();
        let mut panel = FontPanel::default();
        panel.open(&mut editor);
        assert_eq!(editor.overlay_left, None, "no place, nothing covered");
        frame(&ctx, &mut panel, &mut editor, Vec::new());
        assert!(panel.is_open, "it waits for its place");
        // A place smaller than the frame of the panel: egui is never asked for a negative size.
        panel.set_place(Rect::from_min_size(egui::pos2(10.0, 10.0), vec2(4.0, 4.0)));
        frame(&ctx, &mut panel, &mut editor, Vec::new());
        assert!(panel.is_open);
    }

    /// Three fonts kept in memory, as a page keeps them: "Ant", "Dots" and "Dots 2".
    fn kept_in_memory() -> (FontPanel, Editor) {
        let mut panel = FontPanel {
            pilot: Pilot::InFrame { budget: u64::MAX },
            ..Default::default()
        };
        panel.set_browser(true);
        let mut tiny = Font::new(2, 2).unwrap();
        tiny.push(Some('#'), vec![true, false, false, true])
            .unwrap();
        let bytes = asciitect_io::write_font_file(&tiny).into_bytes();
        for file in ["Dots.asciifont", "Dots.asciifont", "Ant.asciifont"] {
            panel.accept(file, bytes.clone()).unwrap();
        }
        (panel, Editor::blank(8, 4).unwrap())
    }

    fn names(panel: &FontPanel) -> Vec<&str> {
        panel.kept.iter().map(|kept| kept.name.as_str()).collect()
    }

    #[test]
    fn a_font_kept_in_memory_is_renamed_by_the_rules_of_the_folder() {
        let (mut panel, _) = kept_in_memory();
        panel.open_rename(1);
        for (refused, why) in [
            ("Dots 2", FontsText::ChooseDifferentName.to_string()),
            ("a/b", FontsText::BadFontName.to_string()),
        ] {
            panel.renaming.as_mut().unwrap().text = refused.into();
            panel.commit_rename();
            assert_eq!(panel.message.as_deref(), Some(why.as_str()), "{refused}");
            assert!(panel.renaming.is_some(), "the field stays open");
        }
        panel.renaming.as_mut().unwrap().text = " Zed ".into();
        panel.commit_rename();
        assert!(panel.renaming.is_none());
        assert_eq!(names(&panel), ["Ant", "Dots 2", "Zed"]);
        // Its own name again is no clash.
        panel.open_rename(2);
        panel.commit_rename();
        assert_eq!(names(&panel), ["Ant", "Dots 2", "Zed"]);
    }

    #[test]
    fn dropping_a_row_keeps_the_rows_after_it_pointing_at_their_fonts() {
        let (mut panel, editor) = kept_in_memory();
        panel.choose(Row::Kept(2), &editor);
        panel.open_rename(2);
        panel.drop_kept(0, &editor);
        assert_eq!(names(&panel), ["Dots", "Dots 2"]);
        assert_eq!(panel.shown, Row::Kept(1), "Dots 2 is still shown");
        assert_eq!(panel.renaming.as_ref().map(|it| it.row), Some(1));
        panel.drop_kept(1, &editor);
        assert_eq!(panel.shown, Row::Drawing, "the font shown went");
        assert!(panel.renaming.is_none(), "and its field with it");
    }

    #[test]
    fn dropping_the_row_an_import_came_from_shows_the_document_font_if_the_import_fails() {
        let (mut panel, editor) = kept_in_memory();
        panel.choose(Row::Kept(2), &editor);
        panel.import("Abel.ttf", abel());
        assert_eq!(panel.shown, Row::Incoming);
        panel.drop_kept(2, &editor);
        // The file turns out not to be a font.
        panel.drop_incoming();
        assert_eq!(panel.shown, Row::Drawing);
        // The row before it, dropped: the row shown before the import follows.
        let (mut panel, editor) = kept_in_memory();
        panel.choose(Row::Kept(2), &editor);
        panel.import("Abel.ttf", abel());
        panel.drop_kept(0, &editor);
        panel.drop_incoming();
        assert_eq!(panel.shown, Row::Kept(1));
        assert_eq!(names(&panel)[1], "Dots 2");
    }

    #[test]
    fn a_rename_during_an_import_keeps_the_row_it_came_from() {
        let (mut panel, editor) = kept_in_memory();
        panel.choose(Row::Kept(2), &editor);
        panel.import("Abel.ttf", abel());
        panel.open_rename(2);
        panel.renaming.as_mut().unwrap().text = "Aardvark".into();
        panel.commit_rename();
        assert_eq!(names(&panel), ["Aardvark", "Ant", "Dots"]);
        panel.drop_incoming();
        assert_eq!(panel.shown, Row::Kept(0), "Aardvark, sorted first");
    }

    #[test]
    fn a_font_copied_by_hand_is_renamed_and_deleted_whatever_its_file_is_called() {
        let data = tempfile::tempdir().unwrap();
        let text = asciitect_io::write_font_file(&font_of(2, 2, 2));
        for file in ["Consolas (1).asciifont", "a.b.asciifont"] {
            std::fs::write(data.path().join(file), &text).unwrap();
        }
        let mut harness = open_panel_on_folder(data.path(), vec2(800.0, 1600.0));
        let (panel, editor) = harness.state_mut();
        let row = panel
            .kept
            .iter()
            .position(|kept| kept.name == "a.b")
            .unwrap();
        panel.rename_kept(row, "Renamed").unwrap();
        assert!(data.path().join("Renamed.asciifont").is_file());
        assert!(!data.path().join("a.b.asciifont").exists());
        let row = panel
            .kept
            .iter()
            .position(|kept| kept.name == "Consolas (1)")
            .unwrap();
        panel.delete_kept(row, editor).unwrap();
        assert!(!data.path().join("Consolas (1).asciifont").exists());
        assert!(data.path().join("Renamed.asciifont").is_file());
    }

    #[test]
    fn a_failed_reconversion_keeps_its_explanation_on_the_row() {
        let data = tempfile::tempdir().unwrap();
        library::Library::new(data.path().to_owned())
            .keep("Ant", &font_of(2, 2, 2))
            .unwrap();
        let mut harness = open_panel_on_folder(data.path(), vec2(800.0, 1600.0));
        let (panel, _) = harness.state_mut();
        // The file went away behind the panel's back.
        std::fs::remove_file(data.path().join("Ant.asciifont")).unwrap();
        panel.tweakable = Some(Tweakable {
            row: 0,
            file: "Ant.ttf".into(),
            bytes: Arc::from(Vec::new()),
            done: ImportOptions::default(),
            asked: ImportOptions::default(),
            unsaved: None,
        });
        panel.reconverted(font_of(3, 3, 1), ImportOptions::default());
        let why = panel.message.clone().expect("the message says why");
        assert_eq!(panel.tweakable.as_ref().unwrap().unsaved, Some(why));
    }

    #[test]
    fn the_arrows_leave_the_list_alone_while_a_menu_is_open() {
        use egui_kittest::kittest::Queryable;
        let data = tempfile::tempdir().unwrap();
        let library = library::Library::new(data.path().to_owned());
        library.keep("Ant", &font_of(3, 5, 4)).unwrap();
        library.keep("Bee", &font_of(2, 2, 4)).unwrap();
        let mut harness = open_panel_on_folder(data.path(), vec2(1240.0, 820.0));
        click(&mut harness, "Ant");
        assert_eq!(harness.state().0.shown, Row::Kept(0));
        harness
            .get_by_role_and_label(egui::accesskit::Role::Button, "Ant")
            .click_secondary();
        harness.run();
        assert!(egui::Popup::is_any_open(&harness.ctx));
        press(&mut harness, egui::Key::ArrowDown);
        assert_eq!(
            harness.state().0.shown,
            Row::Kept(0),
            "the menu took the key"
        );
    }
}
