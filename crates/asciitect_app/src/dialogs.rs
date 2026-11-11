//! Modal dialogs. A dialog only collects an answer; the window acts on it.

use std::borrow::Cow;
use std::path::PathBuf;

use asciitect_core::{Document, MAX_CANVAS};
use asciitect_io::{GifOptions, font_credits};
use asciitect_render::MAX_SCALE;
use asciitect_text::{CommonText, DialogText, Phrase, ShortcutText, ToolText};
use eframe::egui::{self, DragValue, Id, Ui, vec2};

use crate::animation::DurationUnit;
use crate::editor::NEW_SIZE;
use crate::exchange::{FILE_NAME_PROBLEMS, file_name_problem, project_stem};
use crate::shortcuts::Keyboard;
use crate::widgets;

#[cfg(not(target_arch = "wasm32"))]
mod choosing;
mod confirm;
mod export_preview;
mod gif_export;
mod gif_preview;
mod recover_online;
mod text_export;
mod working;
pub use crate::shortcut_editor::ShortcutEditor;
#[cfg(not(target_arch = "wasm32"))]
pub use choosing::Choosing;
use export_preview::ExportPreview;
pub use gif_export::GifExportDialog;
pub use text_export::TextExportDialog;
pub use working::{Destination, Work};

/// Height, in points, above which the list of shortcuts and credits scrolls.
const HELP_LIST_HEIGHT: f32 = 320.0;

/// Width, in points, of the shortcuts window, whatever its search leaves in the list.
const HELP_WIDTH: f32 = 560.0;

/// What to do once unsaved changes are saved or discarded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pending {
    New,
    Open,
    /// Opens this project file, without asking which: a file opened from outside the window.
    #[cfg(not(target_arch = "wasm32"))]
    OpenPath(PathBuf),
    Close,
}

/// What a file chosen in the system's dialog is for. It travels with the question, which may be
/// answered a while later (see `Choosing`), so the window knows what to do with the answer.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Purpose {
    OpenProject,
    /// Where to write the project; `then` goes on once it is written.
    SaveProject {
        then: Option<Pending>,
    },
    ExportPng {
        scale: u32,
    },
    ExportGif(std::sync::Arc<[u8]>),
    ExportText(std::sync::Arc<str>),
    OpenFont,
    /// Where to write `font`, proposed under `name`: the font of a row of the font panel.
    SaveFont {
        font: Box<asciitect_core::Font>,
        name: String,
    },
    /// An image to read: into the reference, or for the conversion workshop when `converts`.
    OpenImage {
        converts: bool,
    },
}

/// The file format chosen in the export dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportFormat {
    Png,
    Gif,
    Text,
}

/// What the export dialog opens with, remembered from one export to the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExportSettings {
    pub format: ExportFormat,
    pub scale: u32,
    pub looping: bool,
}

impl Default for ExportSettings {
    fn default() -> Self {
        let gif = GifOptions::default();
        Self {
            format: ExportFormat::Png,
            scale: gif.scale,
            looping: gif.looping,
        }
    }
}

pub enum Dialog {
    /// The person's settings: the language of the interface and the unit of durations, as
    /// they are now.
    Settings {
        unit: DurationUnit,
    },
    NewDocument {
        cols: u32,
        rows: u32,
    },
    /// `frame_px` is the frame size in pixels at scale 1. `saves_files` says whether the window
    /// can hand a file over, by writing or downloading it: where it cannot, Export stays greyed
    /// for every format and a sentence says so.
    Export {
        format: ExportFormat,
        scale: u32,
        frame_px: (u32, u32),
        preview: ExportPreview,
        gif: Box<GifExportDialog>,
        text: TextExportDialog,
        saves_files: bool,
    },
    Unsaved {
        name: String,
        then: Pending,
    },
    /// The browser version asks what to call the downloaded drawing. `then` is what goes on
    /// once it is downloaded.
    SaveDrawing {
        name: String,
        then: Option<Pending>,
        /// Not shown yet: the first frame selects the name and gives the field the focus.
        fresh: bool,
    },
    Error(String),
    /// A sentence to read and dismiss, such as an image reduced to fit in the drawing file.
    Notice(String),
    /// The browser version waits for the image the person pastes: what to press, and Cancel.
    Paste,
    /// Backups left by a run that ended before its work was saved, oldest first.
    Recover(Vec<PathBuf>),
    /// The last question before these backups are deleted for good; Back, or Escape, returns to
    /// `Recover`.
    ConfirmDiscard(Vec<PathBuf>),
    /// Another program changed the file named `name` after this window read or wrote it: a save
    /// would erase that. `then` is what goes on once the drawing is saved.
    #[cfg(not(target_arch = "wasm32"))]
    ChangedOnDisk {
        name: String,
        then: Option<Pending>,
    },
    /// The name the person typed had no extension and, with the one this window added, is a file
    /// already, which the system's dialog could not know. `purpose` is what the file at `path`
    /// is written for.
    #[cfg(not(target_arch = "wasm32"))]
    ReplaceExisting {
        path: PathBuf,
        purpose: Purpose,
    },
    /// The help menu under the "?" button, with the row the keyboard highlights. `fresh` is true
    /// in the frame that opens it, whose key press opened it and must not close it.
    HelpMenu {
        selected: usize,
        fresh: bool,
    },
    /// The menu of the selection, opened by a right-click with the Select tool or by its key,
    /// its top left corner at `at`; `selected` and `fresh` as for `HelpMenu`.
    SelectionMenu {
        selected: usize,
        fresh: bool,
        at: egui::Pos2,
    },
    /// The release notes, newest first.
    WhatsNew,
    /// The version, the page of the program and where its fonts and palette come from.
    About,
    /// Every shortcut. `query` is what the person searches for; `fresh` is true until the first
    /// frame gives the field the focus; `page` is the one that shows.
    Help {
        query: String,
        fresh: bool,
        page: HelpPage,
    },
    /// The editor of the shortcuts: change, clear or reset the keys of every action.
    Shortcuts(ShortcutEditor),
    /// The system's file dialog is open beside the window; this one waits for its answer.
    #[cfg(not(target_arch = "wasm32"))]
    Choosing(Box<Choosing>),
    /// A long piece of work the window waits for, with its progress and Cancel.
    Working(Box<Work>),
    /// The browser version offers the copies that tabs now gone left in the browser, oldest
    /// first. `confirming` is its second step, which asks before they are deleted.
    RecoverOnline {
        backups: Vec<crate::browser::EarlierBackup>,
        confirming: bool,
    },
}

impl Dialog {
    pub fn new_document() -> Self {
        Self::NewDocument {
            cols: NEW_SIZE.0,
            rows: NEW_SIZE.1,
        }
    }

    /// The export dialog on the first frame, with the default settings, in a window that saves
    /// files.
    #[cfg(test)]
    pub(crate) fn export(doc: &Document) -> Self {
        Self::export_frame(doc, 0)
    }

    /// The export dialog on `frame`, with the default settings, in a window that saves files.
    #[cfg(test)]
    pub(crate) fn export_frame(doc: &Document, frame: usize) -> Self {
        Self::export_with(doc, frame, ExportSettings::default(), true)
    }

    /// The export dialog opened on `settings` rather than the defaults. `saves_files` says
    /// whether the window can hand a file over (written on the desktop, downloaded in a page).
    pub fn export_with(
        doc: &Document,
        frame: usize,
        settings: ExportSettings,
        saves_files: bool,
    ) -> Self {
        let mut gif = GifExportDialog::new(doc);
        gif.looping = settings.looping;
        let (width, height) = doc.geometry().image_size(doc.cols(), doc.rows());
        Self::Export {
            format: settings.format,
            scale: settings.scale,
            // At most 1024 cells of 64 pixels a side: it fits.
            frame_px: (width as u32, height as u32),
            preview: ExportPreview::new(doc, frame),
            gif: Box::new(gif),
            text: TextExportDialog::new(doc, frame),
            saves_files,
        }
    }

    /// The shortcuts window, with an empty search field that takes the focus.
    pub fn help() -> Self {
        Self::Help {
            query: String::new(),
            fresh: true,
            page: HelpPage::Sheet,
        }
    }

    /// The shortcut editor, with an empty search field that takes the focus.
    pub fn shortcuts() -> Self {
        Self::Shortcuts(ShortcutEditor::new())
    }

    /// The window that asks for the name of the downloaded drawing, with `name` selected.
    pub fn save_drawing(name: String, then: Option<Pending>) -> Self {
        Self::SaveDrawing {
            name,
            then,
            fresh: true,
        }
    }

    /// Whether the dialog waits for a file dialog opened beside the window.
    #[cfg(not(target_arch = "wasm32"))]
    fn is_choosing(&self) -> bool {
        matches!(self, Self::Choosing(_))
    }

    #[cfg(target_arch = "wasm32")]
    fn is_choosing(&self) -> bool {
        false
    }

    /// Whether the dialog asks about a file of the desktop's disk.
    #[cfg(not(target_arch = "wasm32"))]
    fn asks_about_a_file(&self) -> bool {
        matches!(
            self,
            Self::ChangedOnDisk { .. } | Self::ReplaceExisting { .. }
        )
    }

    #[cfg(target_arch = "wasm32")]
    fn asks_about_a_file(&self) -> bool {
        false
    }

    /// What closing the dialog, by Escape or a click outside it, answers: nothing, but for the
    /// last question before backups are lost, which returns to the offer to recover them.
    fn dismissal(&self) -> Answer {
        match self {
            Self::ConfirmDiscard(files) => Answer::KeepBackups(files.clone()),
            _ => Answer::Cancel,
        }
    }

    /// Whether the dialog waits for something that ends by itself, which a window asked to
    /// close lets end first.
    pub(crate) fn is_waiting(&self) -> bool {
        matches!(self, Self::Working(_)) || self.is_choosing()
    }

    /// The export dialog's current choices; `None` for any other dialog.
    pub fn export_settings(&self) -> Option<ExportSettings> {
        match self {
            Self::Export {
                format, scale, gif, ..
            } => Some(ExportSettings {
                format: *format,
                scale: *scale,
                looping: gif.looping,
            }),
            _ => None,
        }
    }
}

/// What the person chose in a dialog.
#[derive(Debug, PartialEq, Eq)]
pub enum Answer {
    Cancel,
    /// Speaks this language from now on; the Settings panel stays open.
    Language(asciitect_text::Lang),
    /// Opens the list of shortcuts, from the Settings panel.
    ShowHelp,
    /// Opens the shortcut editor.
    CustomizeShortcuts,
    /// Shows and takes durations in this unit from now on; the Settings panel stays open.
    DurationUnit(DurationUnit),
    /// Does what a button or a shortcut would: an entry of the help menu.
    Perform(crate::shortcuts::Action),
    Create {
        cols: u32,
        rows: u32,
    },
    Export {
        scale: u32,
    },
    ExportGif {
        bytes: std::sync::Arc<[u8]>,
    },
    ExportText {
        text: std::sync::Arc<str>,
    },
    Save(Pending),
    /// Downloads the drawing under this name, then goes on with `then`. The name is already
    /// what `exchange::project_stem` gives: no space around it, no `.asciitect` at its end.
    Download {
        name: String,
        then: Option<Pending>,
    },
    Discard(Pending),
    /// Opens this backup.
    Recover(PathBuf),
    /// Asks once more before these backups are deleted.
    AskToDiscard(Vec<PathBuf>),
    /// Deletes these backups for good.
    DiscardBackups(Vec<PathBuf>),
    /// Offers these backups again, which are kept.
    KeepBackups(Vec<PathBuf>),
    /// Writes the project over the file another program changed, and goes on with `then`.
    #[cfg(not(target_arch = "wasm32"))]
    ReplaceChanged {
        then: Option<Pending>,
    },
    /// Chooses another file for the project, which goes on with `then` once it is written.
    #[cfg(not(target_arch = "wasm32"))]
    SaveElsewhere {
        then: Option<Pending>,
    },
    /// Writes over the file at `path`, which `purpose` is about.
    #[cfg(not(target_arch = "wasm32"))]
    ReplaceExisting {
        path: PathBuf,
        purpose: Purpose,
    },
    /// A PNG export is ready to go where it was meant to.
    PngReady {
        bytes: std::sync::Arc<[u8]>,
        to: Destination,
    },
    /// The work waited for failed, with its message.
    Failed(String),
    /// The system's file dialog ended: with the file chosen for `purpose`, or `None` when it was
    /// closed without a choice.
    #[cfg(not(target_arch = "wasm32"))]
    Chosen {
        purpose: Purpose,
        path: Option<PathBuf>,
    },
    /// A project was read: the window shows it, as saved at `path`, a file that looked as `disk`
    /// says when its text was read.
    Opened {
        doc: Box<Document>,
        path: PathBuf,
        #[cfg(not(target_arch = "wasm32"))]
        disk: crate::disk_stamp::DiskStamp,
    },
    /// Opens this earlier copy of the browser, named by its id.
    RecoverOnline(String),
    /// Deletes these earlier copies of the browser, named by their ids.
    DiscardOnlineBackups(Vec<String>),
    /// An image was read: it becomes the reference.
    Imported(asciitect_io::Imported),
    /// An image was read to be converted: the workshop opens on its images. `name` is the
    /// file's; a pasted image has none.
    Decoded {
        frames: Vec<asciitect_io::AnimationFrame>,
        name: Option<String>,
    },
}

/// Shows the dialog; returns the answer once a button is pressed or the dialog is dismissed.
pub fn show(ctx: &egui::Context, dialog: &mut Dialog) -> Option<Answer> {
    // A menu, not a question: it opens under its button and dims nothing.
    if let Dialog::HelpMenu { selected, fresh } = dialog {
        return crate::help_menu::show(ctx, selected, std::mem::take(fresh));
    }
    if let Dialog::SelectionMenu {
        selected,
        fresh,
        at,
    } = dialog
    {
        return crate::selection_menu::show(ctx, *at, selected, std::mem::take(fresh));
    }
    let mut answer = None;
    // The dialogs whose content changes while they are open keep their width, and so does the
    // one with a sentence long enough to make egui hesitate between two widths.
    let steady = matches!(
        dialog,
        Dialog::Export { .. }
            | Dialog::SaveDrawing { .. }
            | Dialog::Recover(_)
            | Dialog::ConfirmDiscard(_)
    ) || dialog.asks_about_a_file()
        || dialog.is_choosing();
    let response = egui::Modal::new(Id::new("dialog")).show(ctx, |ui| {
        if steady {
            widgets::keep_dialog_width(ui);
        }
        answer = match dialog {
            Dialog::NewDocument { cols, rows } => new_document(ui, cols, rows),
            Dialog::Export {
                format,
                scale,
                frame_px,
                preview,
                gif,
                text,
                saves_files,
            } => export(
                ui,
                ExportView {
                    format,
                    scale,
                    frame_px: *frame_px,
                    preview,
                    gif,
                    text,
                    saves_files: *saves_files,
                },
            ),
            Dialog::Unsaved { name, then } => unsaved(ui, name, then.clone()),
            Dialog::SaveDrawing { name, then, fresh } => {
                save_drawing(ui, name, then.clone(), fresh)
            }
            Dialog::Error(message) => error(ui, message),
            Dialog::Notice(message) => notice(ui, message),
            Dialog::Paste => paste(ui),
            Dialog::Recover(files) => recover(ui, files),
            Dialog::ConfirmDiscard(files) => confirm::discard_backups(ui, files),
            #[cfg(not(target_arch = "wasm32"))]
            Dialog::ChangedOnDisk { name, then } => {
                confirm::changed_on_disk(ui, name, then.clone())
            }
            #[cfg(not(target_arch = "wasm32"))]
            Dialog::ReplaceExisting { path, purpose } => {
                confirm::replace_existing(ui, path, purpose)
            }
            Dialog::Help { query, fresh, page } => help(ui, Keyboard::of(ctx), query, fresh, page),
            Dialog::Settings { unit } => settings(ui, *unit),
            Dialog::Shortcuts(editor) => editor.show(ui, Keyboard::of(ctx)),
            Dialog::WhatsNew => whats_new(ui),
            Dialog::About => about(ui),
            // Shown above, outside the modal of the dialogs.
            Dialog::HelpMenu { .. } | Dialog::SelectionMenu { .. } => None,
            #[cfg(not(target_arch = "wasm32"))]
            Dialog::Choosing(choosing) => choosing::show(ui, choosing),
            Dialog::Working(work) => working::show(ui, work),
            Dialog::RecoverOnline {
                backups,
                confirming,
            } => recover_online::show(ui, backups, confirming),
        };
    });
    // Escape and a click outside end every dialog but the one that waits for a file dialog
    // beside the window: the answer of that one is the file dialog's alone.
    if answer.is_none() && response.should_close() && !dialog.is_choosing() {
        answer = Some(dialog.dismissal());
    }
    answer
}

/// A button of a row of dialog buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Choice {
    Create,
    Cancel,
    SaveChanges,
    DiscardChanges,
    Ok,
    Recover,
    DiscardBackups,
    Later,
    Back,
    #[cfg(not(target_arch = "wasm32"))]
    Replace,
    #[cfg(not(target_arch = "wasm32"))]
    SaveAs,
    Close,
}

impl Choice {
    /// What the answer does, as its tooltip says it.
    fn what(self) -> DialogText {
        match self {
            Self::Create => DialogText::WhatCreate,
            Self::Cancel => DialogText::WhatCancel,
            Self::SaveChanges => DialogText::WhatSaveChanges,
            Self::DiscardChanges => DialogText::WhatDiscardChanges,
            Self::Ok => DialogText::WhatOk,
            Self::Recover => DialogText::WhatRecover,
            Self::DiscardBackups => DialogText::WhatDiscardBackups,
            Self::Later => DialogText::WhatLater,
            Self::Back => DialogText::WhatBack,
            #[cfg(not(target_arch = "wasm32"))]
            Self::Replace => DialogText::WhatReplace,
            #[cfg(not(target_arch = "wasm32"))]
            Self::SaveAs => DialogText::WhatSaveAs,
            Self::Close => DialogText::WhatClose,
        }
    }

    /// The key that gives the answer: Enter for the one that goes on and keeps everything,
    /// Escape for the ones that close the dialog as it is. An answer that loses or writes over
    /// something has none, so that no key gives it by reflex.
    fn key(self) -> Option<egui::Key> {
        match self {
            Self::Create | Self::SaveChanges | Self::Ok | Self::Recover => Some(egui::Key::Enter),
            Self::Cancel | Self::Later | Self::Back | Self::Close => Some(egui::Key::Escape),
            Self::DiscardChanges | Self::DiscardBackups => None,
            #[cfg(not(target_arch = "wasm32"))]
            Self::Replace | Self::SaveAs => None,
        }
    }

    fn label(self) -> Cow<'static, str> {
        match self {
            Self::Create => DialogText::Create.show(),
            Self::Cancel => CommonText::Cancel.show(),
            Self::SaveChanges => DialogText::SaveChanges.show(),
            Self::DiscardChanges => DialogText::DiscardChanges.show(),
            Self::Ok => CommonText::Ok.show(),
            Self::Recover => DialogText::Recover.show(),
            Self::DiscardBackups => DialogText::DiscardBackups.show(),
            Self::Later => DialogText::Later.show(),
            Self::Back => DialogText::Back.show(),
            #[cfg(not(target_arch = "wasm32"))]
            Self::Replace => DialogText::Replace.show(),
            #[cfg(not(target_arch = "wasm32"))]
            Self::SaveAs => DialogText::SaveAsEllipsis.show(),
            Self::Close => CommonText::Close.show(),
        }
    }
}

/// A row of buttons; returns the one pressed, or the one whose key is Enter when Enter is
/// pressed out of a field. Escape is the dialog's own: it closes it as it is.
fn buttons(ui: &mut Ui, choices: &[Choice]) -> Option<Choice> {
    let mut pressed = None;
    ui.horizontal(|ui| {
        for &choice in choices {
            if answer_button(ui, &choice.label(), choice.what(), choice.key(), true) {
                pressed = Some(choice);
            }
        }
    });
    let entered = crate::widgets::enter_answers(ui);
    pressed.or_else(|| {
        entered
            .then(|| {
                choices
                    .iter()
                    .copied()
                    .find(|c| c.key() == Some(egui::Key::Enter))
            })
            .flatten()
    })
}

/// The Cancel of a dialog, which Escape gives too.
pub(crate) fn cancel_button(ui: &mut Ui) -> bool {
    let cancel = CommonText::Cancel.show();
    answer_button(
        ui,
        &cancel,
        DialogText::WhatCancel,
        Some(egui::Key::Escape),
        true,
    )
}

/// A worded button of a dialog: its tooltip says what it does, and its key when it has one.
/// Returns whether it was clicked.
fn answer_button(
    ui: &mut Ui,
    name: &str,
    what: DialogText,
    key: Option<egui::Key>,
    enabled: bool,
) -> bool {
    let key = key.map(crate::shortcuts::key_name);
    let tip = crate::shortcuts::tip(name, &what.show(), key.as_deref());
    ui.add_enabled(enabled, egui::Button::new(name))
        .on_hover_text(&tip)
        .on_disabled_hover_text(&tip)
        .clicked()
}

/// A whole number from 1 to `max`, with its label as accessible name.
pub(crate) fn number(ui: &mut Ui, name: &str, value: &mut u32, max: u32) {
    widgets::row(ui, |ui| {
        let label = ui.label(name);
        widgets::steady_value(ui, DragValue::new(value).range(1..=max), &max.to_string())
            .labelled_by(label.id);
    });
}

fn new_document(ui: &mut Ui, cols: &mut u32, rows: &mut u32) -> Option<Answer> {
    ui.heading(DialogText::NewDocument.show());
    number(ui, &DialogText::Columns.show(), cols, MAX_CANVAS);
    number(ui, &DialogText::Rows.show(), rows, MAX_CANVAS);
    match buttons(ui, &[Choice::Create, Choice::Cancel])? {
        Choice::Create => Some(Answer::Create {
            cols: *cols,
            rows: *rows,
        }),
        _ => Some(Answer::Cancel),
    }
}

/// The height of every page of the export dialog, in points: that of the tallest, the GIF
/// page showing all it can (its controls, its preview, its size, its encoding and the timing
/// it adjusted). Switching pages or preparing a GIF again then never moves the buttons under
/// the page, nor the dialog.
const EXPORT_PAGE_HEIGHT: f32 = 414.0;

/// The parts of the export dialog `export` draws, borrowed from `Dialog::Export`.
struct ExportView<'a> {
    format: &'a mut ExportFormat,
    scale: &'a mut u32,
    frame_px: (u32, u32),
    preview: &'a mut ExportPreview,
    gif: &'a mut GifExportDialog,
    text: &'a mut TextExportDialog,
    saves_files: bool,
}

fn export(ui: &mut Ui, view: ExportView) -> Option<Answer> {
    let ExportView {
        format,
        scale,
        frame_px,
        preview,
        gif,
        text,
        saves_files,
    } = view;
    ui.heading(
        match *format {
            ExportFormat::Png => DialogText::ExportPng,
            ExportFormat::Gif => DialogText::ExportGif,
            ExportFormat::Text => DialogText::ExportText,
        }
        .show(),
    );
    ui.horizontal(|ui| {
        for (choice, label) in [
            (ExportFormat::Png, DialogText::FormatPng),
            (ExportFormat::Gif, DialogText::FormatGif),
            (ExportFormat::Text, DialogText::FormatTxt),
        ] {
            let what = match choice {
                ExportFormat::Png => DialogText::WhatFormatPng,
                ExportFormat::Gif => DialogText::WhatFormatGif,
                ExportFormat::Text => DialogText::WhatFormatTxt,
            };
            let tip = crate::shortcuts::tip(&label.show(), &what.show(), None);
            if ui
                .selectable_label(*format == choice, label.show())
                .on_hover_text(tip)
                .clicked()
                && *format != choice
            {
                if *format == ExportFormat::Gif {
                    gif.deactivate();
                }
                *format = choice;
            }
        }
    });
    let page = vec2(ui.available_width(), EXPORT_PAGE_HEIGHT);
    let can_export = widgets::fixed_region(ui, page, |ui| match *format {
        ExportFormat::Text => {
            text.show(ui);
            text.is_ready()
        }
        ExportFormat::Png | ExportFormat::Gif => {
            number(ui, &DialogText::Scale.show(), scale, MAX_SCALE);
            let (width, height) = (
                u64::from(frame_px.0) * u64::from(*scale),
                u64::from(frame_px.1) * u64::from(*scale),
            );
            ui.weak(DialogText::ExportPixels { width, height }.show());
            if *format == ExportFormat::Gif {
                gif.show(ui, *scale);
                gif.is_ready()
            } else {
                preview.show(ui, *scale);
                let fits = width * height <= asciitect_render::MAX_PIXELS;
                if !fits {
                    ui.label(DialogText::ImageTooLarge.show());
                }
                fits
            }
        }
    });
    if !saves_files {
        ui.label(DialogText::FileExportDesktopOnly.show());
    }
    let ready = can_export && saves_files;
    let entered = ready && crate::widgets::enter_answers(ui);
    ui.horizontal(|ui| {
        let export = DialogText::Export.show();
        let enter = Some(egui::Key::Enter);
        if answer_button(ui, &export, DialogText::WhatExport, enter, ready) || entered {
            match *format {
                ExportFormat::Png => Some(Answer::Export { scale: *scale }),
                ExportFormat::Gif => gif.bytes().map(|bytes| Answer::ExportGif { bytes }),
                ExportFormat::Text => text.text().map(|text| Answer::ExportText { text }),
            }
        } else if cancel_button(ui) {
            Some(Answer::Cancel)
        } else {
            None
        }
    })
    .inner
}

fn unsaved(ui: &mut Ui, name: &str, then: Pending) -> Option<Answer> {
    ui.heading(DialogText::UnsavedChanges.show());
    ui.label(
        DialogText::SaveChangesTo {
            name: name.to_owned(),
        }
        .show(),
    );
    match buttons(
        ui,
        &[Choice::SaveChanges, Choice::DiscardChanges, Choice::Cancel],
    )? {
        Choice::SaveChanges => Some(Answer::Save(then)),
        Choice::DiscardChanges => Some(Answer::Discard(then)),
        _ => Some(Answer::Cancel),
    }
}

/// The small window of the browser version: a name, selected, and the way to download.
fn save_drawing(
    ui: &mut Ui,
    name: &mut String,
    then: Option<Pending>,
    fresh: &mut bool,
) -> Option<Answer> {
    ui.heading(DialogText::SaveDrawing.show());
    let edit = ui
        .horizontal(|ui| {
            let label = ui.label(CommonText::Name.show());
            egui::TextEdit::singleline(name)
                .show(ui)
                .response
                .response
                .labelled_by(label.id)
        })
        .inner;
    if std::mem::take(fresh) {
        let id = edit.id;
        if let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), id) {
            let end = egui::text::CCursor::new(name.chars().count());
            let all = egui::text::CCursorRange::two(egui::text::CCursor::new(0), end);
            state.cursor.set_char_range(Some(all));
            state.store(ui.ctx(), id);
        }
        edit.request_focus();
    }
    let problem = file_name_problem(name).map(|problem| problem.to_string());
    widgets::message_slot(
        ui,
        &FILE_NAME_PROBLEMS.map(|room| room.to_string()),
        problem.as_deref(),
    );
    // Enter in the field ends it; with a name that cannot be used, the field keeps the focus.
    let entered = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    if entered && problem.is_some() {
        edit.request_focus();
    }
    let download = |name: &str| Answer::Download {
        name: project_stem(name).to_owned(),
        then,
    };
    ui.horizontal(|ui| {
        let name_ok = problem.is_none();
        let enter = Some(egui::Key::Enter);
        let label = DialogText::Download.show();
        if answer_button(ui, &label, DialogText::WhatDownload, enter, name_ok) {
            Some(download(name))
        } else if cancel_button(ui) {
            Some(Answer::Cancel)
        } else if entered && problem.is_none() {
            Some(download(name))
        } else {
            None
        }
    })
    .inner
}

fn error(ui: &mut Ui, message: &str) -> Option<Answer> {
    ui.heading(DialogText::SomethingWentWrong.show());
    ui.label(message);
    buttons(ui, &[Choice::Ok]).map(|_| Answer::Cancel)
}

fn notice(ui: &mut Ui, message: &str) -> Option<Answer> {
    ui.label(message);
    buttons(ui, &[Choice::Ok]).map(|_| Answer::Cancel)
}

fn paste(ui: &mut Ui) -> Option<Answer> {
    ui.label(ToolText::PressToPaste.show());
    buttons(ui, &[Choice::Cancel]).map(|_| Answer::Cancel)
}

fn recover(ui: &mut Ui, files: &[PathBuf]) -> Option<Answer> {
    ui.heading(DialogText::RecoverUnsavedWork.show());
    ui.label(DialogText::ClosedBeforeSaved.show());
    if files.len() > 1 {
        ui.weak(DialogText::BackupsFound { count: files.len() }.show());
    }
    match buttons(
        ui,
        &[Choice::Recover, Choice::DiscardBackups, Choice::Later],
    )? {
        Choice::Recover => files.last().cloned().map(Answer::Recover),
        Choice::DiscardBackups => Some(Answer::AskToDiscard(files.to_vec())),
        _ => Some(Answer::Cancel),
    }
}

/// What the mouse does on top of the keyboard shortcuts: (what is done, what it does).
pub const MOUSE_HELP: [(DialogText, DialogText); 2] = [
    (
        DialogText::MouseRightButton,
        DialogText::MouseRightButtonDoes,
    ),
    (
        DialogText::MouseRightClickTool,
        DialogText::MouseRightClickToolDoes,
    ),
];

/// Whether a row of the shortcuts, named `name` and keyed `keys`, answers `query`: the query,
/// without capitals or spaces, is part of the name or of the keys written the same way. An
/// empty query answers every row.
pub fn shortcut_matches(query: &str, name: &str, keys: &str) -> bool {
    fn plain(text: &str) -> String {
        text.chars()
            .filter(|c| !c.is_whitespace())
            .flat_map(char::to_lowercase)
            .collect()
    }
    let query = plain(query);
    plain(name).contains(&query) || plain(keys).contains(&query)
}

/// The Settings panel: the language, each named in itself (a click speaks it at once), and the
/// way to the shortcuts and credits, whose button the gear took the place of in the top bar.
fn settings(ui: &mut Ui, unit: DurationUnit) -> Option<Answer> {
    let mut answer = None;
    ui.heading(crate::shortcuts::Action::Settings.label());
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(DialogText::Language.show());
        let current = asciitect_text::lang();
        for lang in asciitect_text::Lang::ALL {
            let tip =
                crate::shortcuts::tip(lang.native_name(), &DialogText::WhatLanguage.show(), None);
            if ui
                .selectable_label(lang == current, lang.native_name())
                .on_hover_text(tip)
                .clicked()
                && lang != current
            {
                answer = Some(Answer::Language(lang));
            }
        }
    });
    ui.horizontal(|ui| {
        ui.label(DialogText::FrameDuration.show());
        for (choice, name) in [
            (DurationUnit::Milliseconds, DialogText::UnitMilliseconds),
            (DurationUnit::FramesPerSecond, DialogText::UnitFps),
        ] {
            let name = name.show();
            let tip = crate::shortcuts::tip(&name, &DialogText::WhatDurationUnit.show(), None);
            if ui
                .selectable_label(choice == unit, name)
                .on_hover_text(tip)
                .clicked()
                && choice != unit
            {
                answer = Some(Answer::DurationUnit(choice));
            }
        }
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let keys = Keyboard::of(ui.ctx());
        let help = crate::shortcuts::Action::Shortcuts;
        if ui
            .button(help.label())
            .on_hover_text(keys.tip(help))
            .clicked()
        {
            answer = Some(Answer::ShowHelp);
        }
        let customize = crate::shortcuts::Action::CustomizeShortcuts;
        if ui
            .button(customize.label())
            .on_hover_text(keys.tip(customize))
            .clicked()
        {
            answer = Some(Answer::CustomizeShortcuts);
        }
    });
    ui.add_space(8.0);
    ui.vertical_centered(|ui| {
        let close = CommonText::Close.show();
        let esc = Some(egui::Key::Escape);
        if answer_button(ui, &close, DialogText::WhatClose, esc, true) {
            answer = Some(Answer::Cancel);
        }
    });
    answer
}

/// The page of the shortcuts window that shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HelpPage {
    /// The sheet of every key.
    Sheet,
    /// The gestures of the mouse, the layers and the timeline.
    Mouse,
}

/// Gestures as (what is done, how).
pub type Gestures = Vec<(String, String)>;

/// The gestures the sheet has no room for: (what is done, how), the mouse and the canvas first,
/// then the timeline.
pub fn gestures() -> (Gestures, Gestures) {
    let mouse = MOUSE_HELP
        .iter()
        .map(|(what, how)| (what.show().into_owned(), how.show().into_owned()))
        .chain(
            crate::canvas::GESTURES
                .iter()
                .map(|(what, how)| (what.show().into_owned(), how.show().into_owned())),
        )
        .chain(
            crate::canvas::LAYER_GESTURES
                .iter()
                .map(|(what, how)| (what.show().into_owned(), how.show().into_owned())),
        )
        .collect();
    let timeline = crate::animation::GESTURES
        .iter()
        .map(|(what, how)| (what.show().into_owned(), how.show().into_owned()))
        .collect();
    (mouse, timeline)
}

/// Whether a gesture answers `query` (so that the Mouse button of the sheet says so).
pub fn gesture_matches(query: &str) -> bool {
    let (mouse, timeline) = gestures();
    !query.is_empty()
        && mouse
            .iter()
            .chain(&timeline)
            .any(|(what, how)| shortcut_matches(query, what, how))
}

/// The shortcuts window: the sheet of every key, or one of the pages behind its buttons.
fn help(
    ui: &mut Ui,
    keys: Keyboard,
    query: &mut String,
    fresh: &mut bool,
    page: &mut HelpPage,
) -> Option<Answer> {
    match *page {
        HelpPage::Mouse => return mouse_page(ui, query, page),
        HelpPage::Sheet => {}
    }
    match crate::shortcut_sheet::show(ui, keys, query, fresh)? {
        crate::shortcut_sheet::Request::Customize => Some(Answer::CustomizeShortcuts),
        crate::shortcut_sheet::Request::Mouse => {
            *page = HelpPage::Mouse;
            None
        }
        crate::shortcut_sheet::Request::Close => Some(Answer::Cancel),
    }
}

/// The Back and Close buttons of a page.
fn back_and_close(ui: &mut Ui, page: &mut HelpPage) -> Option<Answer> {
    let mut answer = None;
    ui.horizontal(|ui| {
        let back = ShortcutText::SheetBack.show();
        let tip = crate::shortcuts::tip(&back, &ShortcutText::SheetWhatBack.show(), None);
        if ui.button(back).on_hover_text(tip).clicked() {
            *page = HelpPage::Sheet;
        }
        if answer_button(
            ui,
            &Choice::Close.label(),
            Choice::Close.what(),
            Choice::Close.key(),
            true,
        ) {
            answer = Some(Answer::Cancel);
        }
    });
    answer
}

/// The gestures of the mouse and the timeline. What the search of the sheet does not answer is
/// dim, as on the sheet.
fn mouse_page(ui: &mut Ui, query: &str, page: &mut HelpPage) -> Option<Answer> {
    ui.set_width(HELP_WIDTH);
    ui.heading(ShortcutText::SheetMouse.show());
    let (mouse, timeline) = gestures();
    egui::ScrollArea::vertical()
        .max_height(HELP_LIST_HEIGHT)
        .auto_shrink(false)
        .show(ui, |ui| {
            // text-ok: the id of the grid
            egui::Grid::new("gestures").striped(true).show(ui, |ui| {
                let rows = |ui: &mut Ui, rows: &[(String, String)]| {
                    for (name, how) in rows {
                        let lit = shortcut_matches(query, name, how);
                        let fade = |color: egui::Color32| {
                            if lit {
                                color
                            } else {
                                color.gamma_multiply(0.35)
                            }
                        };
                        ui.label(egui::RichText::new(name).color(fade(crate::theme::TEXT)));
                        ui.label(egui::RichText::new(how).color(fade(crate::theme::DIM)));
                        ui.end_row();
                    }
                };
                ui.strong(DialogText::MouseAndCanvas.show());
                ui.end_row();
                rows(ui, &mouse);
                ui.end_row();
                ui.strong(DialogText::Timeline.show());
                ui.end_row();
                rows(ui, &timeline);
            });
        });
    ui.separator();
    back_and_close(ui, page)
}

/// The release notes, newest first, in a list that keeps its height.
fn whats_new(ui: &mut Ui) -> Option<Answer> {
    ui.set_width(HELP_WIDTH);
    ui.heading(crate::shortcuts::Action::WhatsNew.label());
    egui::ScrollArea::vertical()
        .max_height(HELP_LIST_HEIGHT)
        .auto_shrink(false)
        .show(ui, |ui| {
            for release in asciitect_text::releases() {
                ui.strong(release.title().show());
                if release.items.is_empty() {
                    ui.weak(DialogText::ReleaseQuiet.show());
                }
                for item in release.items {
                    ui.horizontal_wrapped(|ui| {
                        if let Some(tag) = item.tag {
                            ui.strong(tag.text().show());
                        }
                        ui.label(item.text());
                    });
                }
                ui.add_space(8.0);
            }
        });
    buttons(ui, &[Choice::Close]).map(|_| Answer::Cancel)
}

/// The version, which a bug report needs, the page of the program and the credits.
fn about(ui: &mut Ui) -> Option<Answer> {
    // Its own width, wide enough for the longest credit: the window never changes it.
    ui.set_width(HELP_WIDTH);
    ui.heading(
        DialogText::AppVersion {
            version: env!("CARGO_PKG_VERSION").to_owned(),
        }
        .show(),
    );
    ui.hyperlink(crate::help_menu::WEBSITE);
    ui.separator();
    ui.strong(DialogText::Credits.show());
    egui::ScrollArea::vertical()
        .max_height(HELP_LIST_HEIGHT)
        .show(ui, |ui| {
            for credit in font_credits() {
                ui.label(credit);
            }
            ui.label(asciitect_core::DEFAULT_PALETTE_CREDIT);
        });
    buttons(ui, &[Choice::Close]).map(|_| Answer::Cancel)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::work::Pilot;
    use asciitect_core::{Cell, ColorId, Font, Palette, Rgb};
    use egui_kittest::Harness;
    use egui_kittest::kittest::{NodeT, Queryable};

    const SENTENCE: &str = "File export is available in the desktop app.";

    /// What the export window opens with on a first start: the values it always had.
    #[test]
    fn the_export_window_opens_on_png_at_scale_four_looping() {
        assert_eq!(
            ExportSettings::default(),
            ExportSettings {
                format: ExportFormat::Png,
                scale: 4,
                looping: true,
            }
        );
    }

    fn animation() -> Document {
        let mut doc = Document::new(3, 1, Font::new(1, 1).unwrap()).unwrap();
        doc.add_frame(125);
        doc.cel_mut(0, 0).unwrap().set(
            0,
            0,
            Cell {
                ink: None,
                bg: Some(ColorId(1)),
            },
        );
        doc
    }

    /// More colors than a GIF image can hold exactly: the preparation fails in the middle.
    fn too_many_colors() -> Document {
        let mut doc = Document::new(257, 1, Font::new(1, 1).unwrap()).unwrap();
        doc.palette = Palette::from_colors(
            (0..257u16)
                .map(|n| Rgb::new((n >> 8) as u8, n as u8, 0))
                .collect(),
        );
        for x in 0..257 {
            doc.cel_mut(0, 0).unwrap().set(
                x,
                0,
                Cell {
                    ink: None,
                    bg: Some(ColorId(x as u32)),
                },
            );
        }
        doc
    }

    /// The GIF page of the export dialog on a build that writes files or not, one unit a frame.
    fn gif_page(doc: &Document, saves_files: bool) -> Harness<'static, Dialog> {
        let mut dialog = Dialog::export_with(
            doc,
            0,
            ExportSettings {
                format: ExportFormat::Gif,
                scale: 4,
                looping: true,
            },
            saves_files,
        );
        if let Dialog::Export { gif, .. } = &mut dialog {
            gif.set_pilot(Pilot::InFrame { budget: 1 });
        }
        Harness::builder()
            .with_size(egui::vec2(800.0, 700.0))
            .build_ui_state(
                |ui, dialog: &mut Dialog| {
                    show(ui.ctx(), dialog);
                },
                dialog,
            )
    }

    /// The export dialog on `format`, in a window that saves files or not.
    fn export_page(
        doc: &Document,
        format: ExportFormat,
        saves_files: bool,
    ) -> Harness<'static, Dialog> {
        let dialog = Dialog::export_with(
            doc,
            0,
            ExportSettings {
                format,
                scale: 1,
                looping: true,
            },
            saves_files,
        );
        Harness::builder()
            .with_size(egui::vec2(800.0, 700.0))
            .build_ui_state(
                |ui, dialog: &mut Dialog| {
                    show(ui.ctx(), dialog);
                },
                dialog,
            )
    }

    #[test]
    fn a_query_finds_a_shortcut_by_its_name_or_its_keys() {
        assert!(shortcut_matches("sel", "Flip selection", ""));
        assert!(shortcut_matches("SEL", "Flip selection", ""));
        assert!(shortcut_matches("ctrl+z", "Undo", "Ctrl+Z"));
        assert!(shortcut_matches("CTRL + Z", "Undo", "Ctrl+Z"));
        assert!(shortcut_matches("+", "Undo", "Ctrl+Z"));
        assert!(shortcut_matches("flip s", "Flip selection", ""));
        assert!(!shortcut_matches("ctrl+y", "Undo", "Ctrl+Z"));
        assert!(!shortcut_matches("zzz", "Undo", ""));
    }

    #[test]
    fn an_empty_query_finds_every_row() {
        assert!(shortcut_matches("", "Undo", "Ctrl+Z"));
        assert!(shortcut_matches("  ", "Undo", ""));
        assert!(shortcut_matches("", "", ""));
    }

    #[test]
    fn about_tells_the_version_once() {
        let page = Harness::builder()
            .with_size(egui::vec2(800.0, 700.0))
            .build_ui_state(
                |ui, dialog: &mut Dialog| {
                    show(ui.ctx(), dialog);
                },
                Dialog::About,
            );
        let version = concat!("Asciitect ", env!("CARGO_PKG_VERSION"));
        assert_eq!(page.query_all_by_label(version).count(), 1);
    }

    fn gif<'a>(page: &'a Harness<'static, Dialog>) -> &'a GifExportDialog {
        match page.state() {
            Dialog::Export { gif, .. } => gif,
            _ => panic!("the export dialog is closed"),
        }
    }

    fn export_is_greyed(page: &Harness<'static, Dialog>) -> bool {
        page.get_by_label("Export").accesskit_node().is_disabled()
    }

    /// Frames until `done` holds, with the state of the page as it is then.
    fn until(page: &mut Harness<'static, Dialog>, done: impl Fn(&GifExportDialog) -> bool) {
        for _ in 0..60 {
            if done(gif(page)) {
                return;
            }
            page.step();
        }
        panic!("the dialog did not get there in 60 frames");
    }

    #[test]
    fn where_files_cannot_be_saved_the_sentence_shows_from_the_first_frame_and_export_stays_greyed()
    {
        // Running: the sentence is there at the very first frame, while the work goes on.
        let mut page = gif_page(&animation(), false);
        assert!(page.query_by_label(SENTENCE).is_some(), "first frame");
        for _ in 0..60 {
            if page.query_by_label_contains("Preparing GIF…").is_some() {
                break;
            }
            page.step();
        }
        assert!(page.query_by_label_contains("Preparing GIF…").is_some());
        assert!(page.query_by_label(SENTENCE).is_some(), "while it runs");
        assert!(export_is_greyed(&page));
        // Ready: the preview is shown and the sentence stays, Export is still greyed.
        until(&mut page, |gif| gif.prepared_bytes().is_some());
        page.step();
        assert!(page.query_by_label_contains(" bytes").is_some());
        assert!(page.query_by_label(SENTENCE).is_some(), "when ready");
        assert!(gif(&page).is_ready() && export_is_greyed(&page));
        // Failed: the error and the sentence, Export greyed.
        let mut page = gif_page(&too_many_colors(), false);
        for _ in 0..60 {
            if page.query_by_label_contains("too many colors").is_some() {
                break;
            }
            page.step();
        }
        assert!(page.query_by_label_contains("too many colors").is_some());
        assert!(page.query_by_label(SENTENCE).is_some(), "when it failed");
        assert!(export_is_greyed(&page));
    }

    #[test]
    fn where_files_can_be_saved_there_is_no_sentence_and_export_opens_when_ready() {
        let mut page = gif_page(&animation(), true);
        assert!(page.query_by_label(SENTENCE).is_none());
        assert!(export_is_greyed(&page), "nothing to save before the end");
        until(&mut page, |gif| gif.prepared_bytes().is_some());
        page.step();
        assert!(page.query_by_label(SENTENCE).is_none());
        assert!(gif(&page).is_ready() && !export_is_greyed(&page));
        let mut page = gif_page(&too_many_colors(), true);
        for _ in 0..60 {
            if page.query_by_label_contains("too many colors").is_some() {
                break;
            }
            page.step();
        }
        assert!(page.query_by_label_contains("too many colors").is_some());
        assert!(page.query_by_label(SENTENCE).is_none());
        assert!(export_is_greyed(&page));
    }

    #[test]
    fn the_png_and_the_text_wait_for_a_window_that_saves_files_like_the_gif() {
        for format in [ExportFormat::Png, ExportFormat::Text] {
            let page = export_page(&animation(), format, false);
            assert!(page.query_by_label(SENTENCE).is_some(), "{format:?}");
            assert!(export_is_greyed(&page), "{format:?}");
            let page = export_page(&animation(), format, true);
            assert!(page.query_by_label(SENTENCE).is_none(), "{format:?}");
            assert!(!export_is_greyed(&page), "{format:?}");
        }
    }
}
