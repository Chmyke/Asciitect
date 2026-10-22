//! Opening, saving and exporting the document through the system's file dialogs and the disk,
//! and the image of the system's clipboard. Desktop only: it is not compiled for the browser,
//! which hands files over and takes them as downloads through `browser::Browser` (see `exchange`
//! for what both worlds share).

use std::path::{Path, PathBuf};
#[cfg(target_os = "linux")]
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};

use asciitect_io::{save_atomic, save_bytes_atomic};
use asciitect_text::FileText;
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};

use crate::disk_stamp::DiskStamp;
use crate::editor::Editor;
use crate::exchange::{FONT_EXTENSION, GIF_EXTENSION, IMAGE_EXTENSIONS, OUTLINE_FONT_EXTENSIONS};
pub use crate::exchange::{PNG_EXTENSION, PROJECT_EXTENSION, TEXT_EXTENSION};

/// A file the window needs, as a dialog is asked for it. The text of a file to write is the name
/// proposed for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    OpenProject,
    SaveProject(String),
    SavePng(String),
    SaveGif(String),
    SaveText(String),
    /// A font file of any kind: a bitmap font or an outline font.
    OpenFont,
    SaveFont(String),
    /// An image to lay under the drawing or to convert: PNG, JPEG or GIF.
    OpenImage,
}

/// Puts `ask` to the method of `picker` that answers it, and waits for the answer.
pub fn answer_now(picker: &dyn Picker, ask: &Ask) -> Option<PathBuf> {
    match ask {
        Ask::OpenProject => picker.open_project(),
        Ask::SaveProject(name) => picker.save_project(name),
        Ask::SavePng(name) => picker.save_png(name),
        Ask::SaveGif(name) => picker.save_gif(name),
        Ask::SaveText(name) => picker.save_text(name),
        Ask::OpenFont => picker.open_font(),
        Ask::SaveFont(name) => picker.save_font(name),
        Ask::OpenImage => picker.pick_image(),
    }
}

/// An image the clipboard holds: straight RGBA pixels, row by row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClipboardImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Where files are chosen, and where an image to paste comes from. The desktop asks with system
/// dialogs and reads the system clipboard; tests answer directly.
pub trait Picker {
    fn open_project(&self) -> Option<PathBuf>;
    fn save_project(&self, suggested_name: &str) -> Option<PathBuf>;
    fn save_png(&self, suggested_name: &str) -> Option<PathBuf>;
    fn save_gif(&self, _suggested_name: &str) -> Option<PathBuf> {
        None
    }
    fn save_text(&self, _suggested_name: &str) -> Option<PathBuf> {
        None
    }
    /// A font file of any kind: a bitmap font or an outline font.
    fn open_font(&self) -> Option<PathBuf> {
        None
    }
    fn save_font(&self, _suggested_name: &str) -> Option<PathBuf> {
        None
    }
    /// An image to lay under the drawing: PNG, JPEG or GIF.
    fn pick_image(&self) -> Option<PathBuf> {
        None
    }
    /// The image on the clipboard; `None` when it holds none or cannot be read.
    fn clipboard_image(&self) -> Option<ClipboardImage> {
        None
    }
    /// The folder the dialogs open in, when one is remembered.
    fn directory(&self) -> Option<PathBuf> {
        None
    }
    /// Opens the next dialogs in `dir`.
    fn remember_directory(&self, _dir: &Path) {}
    /// Whether the system could not open a dialog at all since this was last asked, which looks
    /// like a dialog closed without a choice and is not one. Asking clears it.
    fn could_not_open(&self) -> bool {
        false
    }
    /// Opens the dialog for `ask` beside the window, and returns where the choice will arrive:
    /// `None` is a dialog closed without a choice, and a sender that went without answering
    /// counts as one. A picker that answers at once, through the methods above, returns `None`
    /// here, and the window asks those instead.
    fn ask_apart(&self, _ask: &Ask) -> Option<Receiver<Option<PathBuf>>> {
        None
    }
}

/// Whether the system's dialogs open beside the window. On Linux a dialog is a request to a
/// service of the desktop, answered when the person has chosen; asked on the window's own thread
/// it freezes the window until then, and the desktop may offer to force it to quit. Windows and
/// macOS pump the window's messages while their dialog is open (and macOS wants the main thread
/// for it), so they keep the dialog on the window's thread.
fn asks_apart() -> bool {
    cfg!(target_os = "linux") // text-ok
}

/// Runs `work` on a thread of its own. Its result arrives on the receiver, which sees a thread
/// that died as a closed channel. `None` when the system gives no thread: the caller does the
/// work itself.
fn apart<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Option<Receiver<T>> {
    let (sender, receiver) = channel();
    std::thread::Builder::new()
        .name("file dialog".to_owned()) // text-ok
        .spawn(move || {
            // A window that no longer waits has nothing to be told.
            let _ = sender.send(work());
        })
        .ok()?;
    Some(receiver)
}

/// Whether a system dialog could not open at all since this was last asked, which clears it.
/// Only Linux can say so: its dialogs come from a service that may be missing, and the library
/// that asks for them reports that by logging (see `watch_dialogs`), while its answer is the
/// same `None` as for a dialog the person closed.
pub fn dialog_failed() -> bool {
    #[cfg(target_os = "linux")]
    {
        WATCH.take()
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

/// Starts noticing the failure of the system's dialogs. The program has no other use for the
/// messages `log` carries, so this is its logger. A second call changes nothing.
#[cfg(target_os = "linux")]
pub fn watch_dialogs() {
    if log::set_logger(&WATCH).is_ok() {
        log::set_max_level(log::LevelFilter::Error);
    }
}

#[cfg(target_os = "linux")]
static WATCH: DialogWatch = DialogWatch::new();

/// Raises a flag when the library of the dialogs logs that it has no way left to open one. That
/// is the error of its last resort (zenity), logged from its own module: the errors logged
/// before it, from deeper modules, are about the portal and are followed by a try with zenity,
/// which may work.
#[cfg(target_os = "linux")]
struct DialogWatch {
    failed: AtomicBool,
}

#[cfg(target_os = "linux")]
impl DialogWatch {
    /// The module of rfd that logs the failure of its last resort.
    const LAST_RESORT: &'static str = "rfd::backend::xdg_desktop_portal"; // text-ok

    const fn new() -> Self {
        Self {
            failed: AtomicBool::new(false),
        }
    }

    /// Whether a failure was seen since this was last asked.
    fn take(&self) -> bool {
        self.failed.swap(false, Ordering::SeqCst)
    }
}

#[cfg(target_os = "linux")]
impl log::Log for DialogWatch {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() == log::Level::Error && metadata.target() == Self::LAST_RESORT
    }

    fn log(&self, record: &log::Record) {
        if self.enabled(record.metadata()) {
            self.failed.store(true, Ordering::SeqCst);
        }
    }

    fn flush(&self) {}
}

/// The folder a chosen file is in, where the next dialogs open. A bare name has none.
pub fn folder_of(chosen: &Path) -> Option<&Path> {
    chosen.parent().filter(|dir| !dir.as_os_str().is_empty())
}

/// A system dialog ready to open, and whether it saves a file rather than picks one.
#[derive(Debug)]
struct Opening {
    dialog: rfd::FileDialog,
    saves: bool,
}

impl Opening {
    fn open(self) -> Option<PathBuf> {
        if self.saves {
            self.dialog.save_file()
        } else {
            self.dialog.pick_file()
        }
    }
}

/// The system file dialogs, attached to the window and opened in the folder of the last chosen
/// file.
#[derive(Default)]
pub struct NativePicker {
    dir: std::cell::RefCell<Option<PathBuf>>,
    /// The dialog every other one starts from: nothing chosen yet, but the window it belongs to.
    base: rfd::FileDialog,
}

impl NativePicker {
    /// Dialogs attached to `window`: the system keeps them in front of it, and a dialog opened
    /// beside the window knows which window it is beside.
    pub fn with_parent(window: &(impl HasWindowHandle + HasDisplayHandle)) -> Self {
        Self {
            base: rfd::FileDialog::new().set_parent(window),
            ..Self::default()
        }
    }

    /// A dialog that opens in the remembered folder.
    fn dialog(&self) -> rfd::FileDialog {
        match self.dir.borrow().as_ref() {
            Some(dir) => self.base.clone().set_directory(dir),
            None => self.base.clone(),
        }
    }

    /// The dialog that asks for `ask`: the files it shows and the name it proposes. Built on the
    /// window's thread, so that the one that opens it needs nothing of the picker.
    fn opening(&self, ask: &Ask) -> Opening {
        let dialog = self.dialog();
        let proposing = |dialog: rfd::FileDialog, name: &str, extension: &str| {
            dialog.set_file_name(format!("{name}.{extension}"))
        };
        let (dialog, saves) = match ask {
            Ask::OpenProject => (
                dialog.add_filter(FileText::FilterProject.to_string(), &[PROJECT_EXTENSION]),
                false,
            ),
            Ask::SaveProject(name) => (
                proposing(dialog, name, PROJECT_EXTENSION)
                    .add_filter(FileText::FilterProject.to_string(), &[PROJECT_EXTENSION]),
                true,
            ),
            Ask::SavePng(name) => (
                proposing(dialog, name, PNG_EXTENSION)
                    .add_filter(FileText::FilterPng.to_string(), &[PNG_EXTENSION]),
                true,
            ),
            Ask::SaveGif(name) => (
                proposing(dialog, name, GIF_EXTENSION)
                    .add_filter(FileText::FilterGif.to_string(), &[GIF_EXTENSION]),
                true,
            ),
            Ask::SaveText(name) => (
                proposing(dialog, name, TEXT_EXTENSION)
                    .add_filter(FileText::FilterText.to_string(), &[TEXT_EXTENSION]),
                true,
            ),
            Ask::OpenFont => (
                dialog.add_filter(
                    FileText::FilterFont.to_string(),
                    &[
                        FONT_EXTENSION,
                        OUTLINE_FONT_EXTENSIONS[0],
                        OUTLINE_FONT_EXTENSIONS[1],
                    ],
                ),
                false,
            ),
            Ask::SaveFont(name) => (
                proposing(dialog, name, FONT_EXTENSION)
                    .add_filter(FileText::FilterAsciifont.to_string(), &[FONT_EXTENSION]),
                true,
            ),
            Ask::OpenImage => (
                dialog.add_filter(FileText::FilterImages.to_string(), &IMAGE_EXTENSIONS),
                false,
            ),
        };
        Opening { dialog, saves }
    }
}

impl Picker for NativePicker {
    fn directory(&self) -> Option<PathBuf> {
        self.dir.borrow().clone()
    }

    fn remember_directory(&self, dir: &Path) {
        *self.dir.borrow_mut() = Some(dir.to_path_buf());
    }

    fn could_not_open(&self) -> bool {
        dialog_failed()
    }

    fn pick_image(&self) -> Option<PathBuf> {
        self.opening(&Ask::OpenImage).open()
    }

    fn clipboard_image(&self) -> Option<ClipboardImage> {
        let image = arboard::Clipboard::new().ok()?.get_image().ok()?;
        Some(ClipboardImage {
            width: u32::try_from(image.width).ok()?,
            height: u32::try_from(image.height).ok()?,
            rgba: image.bytes.into_owned(),
        })
    }

    fn open_project(&self) -> Option<PathBuf> {
        self.opening(&Ask::OpenProject).open()
    }

    fn save_project(&self, suggested_name: &str) -> Option<PathBuf> {
        self.opening(&Ask::SaveProject(suggested_name.to_owned()))
            .open()
    }

    fn save_png(&self, suggested_name: &str) -> Option<PathBuf> {
        self.opening(&Ask::SavePng(suggested_name.to_owned()))
            .open()
    }

    fn save_gif(&self, suggested_name: &str) -> Option<PathBuf> {
        self.opening(&Ask::SaveGif(suggested_name.to_owned()))
            .open()
    }

    fn save_text(&self, suggested_name: &str) -> Option<PathBuf> {
        self.opening(&Ask::SaveText(suggested_name.to_owned()))
            .open()
    }

    fn open_font(&self) -> Option<PathBuf> {
        self.opening(&Ask::OpenFont).open()
    }

    fn save_font(&self, suggested_name: &str) -> Option<PathBuf> {
        self.opening(&Ask::SaveFont(suggested_name.to_owned()))
            .open()
    }

    fn ask_apart(&self, ask: &Ask) -> Option<Receiver<Option<PathBuf>>> {
        if !asks_apart() {
            return None;
        }
        let opening = self.opening(ask);
        apart(move || opening.open())
    }
}

/// Adds `extension` when the chosen name has none, and says whether it did: the system's dialog
/// asked about the name the person typed, and a name it was not asked about may be a file's.
pub fn with_extension(mut path: PathBuf, extension: &str) -> (PathBuf, bool) {
    let added = path.extension().is_none();
    if added {
        path.set_extension(extension);
    }
    (path, added)
}

/// The last part of `path`, as a folder lists it; the whole path when it has none.
pub fn file_name_of(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// Error messages name the file they are about.
fn about(path: &Path, error: impl std::fmt::Display) -> String {
    format!("{}: {error}", path.display())
}

impl Editor {
    /// Writes an export through a temporary file. Never writes over a project.
    fn write_export(&self, path: &Path, bytes: &[u8]) -> Result<(), String> {
        self.may_export_to(path)?;
        save_bytes_atomic(path, bytes).map_err(|error| about(path, error))
    }

    /// Whether `path` is a project: any file named like one, and the file this document is
    /// open from, whatever its name.
    pub fn is_project_file(&self, path: &Path) -> bool {
        let is_current = self.path.as_ref().is_some_and(|project| {
            matches!((path.canonicalize(), project.canonicalize()), (Ok(a), Ok(b)) if a == b)
        });
        asciitect_io::is_project_path(path) || is_current
    }

    /// Refuses an export at `path` that would write over a project, this one or another: said
    /// before a long export starts, and checked again when it is written.
    pub fn may_export_to(&self, path: &Path) -> Result<(), String> {
        if self.is_project_file(path) {
            return Err(about(path, FileText::RefusingOverwriteProject));
        }
        Ok(())
    }

    /// Saves the bytes used by the GIF preview without re-encoding the document.
    pub fn export_gif_bytes(&self, path: &Path, bytes: &[u8]) -> Result<(), String> {
        self.write_export(path, bytes)
    }

    /// Reads a project. A file that cannot be read leaves nothing changed.
    pub fn open(path: &Path) -> Result<Editor, String> {
        let (text, disk) = crate::disk_stamp::read_to_string(path).map_err(|e| about(path, e))?;
        let mut editor = Editor::from_text(&path.display().to_string(), &text)?;
        editor.mark_saved_from_disk(path.to_owned(), disk);
        Ok(editor)
    }

    /// Writes the project; the previous file stays whole if writing fails.
    pub fn save(&mut self, path: &Path) -> Result<(), String> {
        let text = self.project_text();
        save_atomic(path, &text).map_err(|e| about(path, e))?;
        self.mark_saved_from_disk(path.to_owned(), DiskStamp::of(path, text.as_bytes()));
        Ok(())
    }

    /// Saves the text shown by the export preview.
    pub fn export_text(&self, path: &Path, text: &str) -> Result<(), String> {
        self.write_export(path, text.as_bytes())
    }

    /// Saves the bytes of a PNG export.
    pub fn export_png_bytes(&self, path: &Path, bytes: &[u8]) -> Result<(), String> {
        self.write_export(path, bytes)
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroIsize;

    use super::*;
    use asciitect_io::export_png;
    use raw_window_handle::{
        DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, RawWindowHandle,
        Win32WindowHandle, WindowHandle,
    };

    #[test]
    fn a_saved_project_opens_as_the_same_document() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("art.asciitect");
        let mut editor = Editor::blank(5, 3).unwrap();
        editor.session.pointer_down(1, 1);
        editor.session.pointer_up(1, 1);
        editor.save(&path).unwrap();
        assert!(!editor.is_modified());
        let opened = Editor::open(&path).unwrap();
        assert_eq!(opened.session.doc(), editor.session.doc());
        assert_eq!(opened.path.as_deref(), Some(path.as_path()));
        assert!(!opened.is_modified());
    }

    /// Changes the file as another program would: other bytes, and a modification time ten
    /// seconds on, so that no clock granularity can hide it.
    fn change_from_outside(path: &Path) {
        let before = std::fs::metadata(path).unwrap().modified().unwrap();
        std::fs::write(path, "written by someone else").unwrap();
        std::fs::File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_modified(before + std::time::Duration::from_secs(10))
            .unwrap();
    }

    #[test]
    fn a_project_opened_from_its_file_sees_another_program_s_change() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("art.asciitect");
        Editor::blank(5, 3).unwrap().save(&path).unwrap();
        let editor = Editor::open(&path).unwrap();
        assert!(!editor.changed_on_disk(), "nothing happened to the file");
        change_from_outside(&path);
        assert!(editor.changed_on_disk());
    }

    #[test]
    fn a_project_saved_to_its_file_sees_another_program_s_change() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("art.asciitect");
        let mut editor = Editor::blank(5, 3).unwrap();
        editor.save(&path).unwrap();
        assert!(!editor.changed_on_disk(), "nothing happened to the file");
        change_from_outside(&path);
        assert!(editor.changed_on_disk());
    }

    #[test]
    fn a_stamp_goes_with_the_file_it_was_taken_from() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("art.asciitect");
        let other = dir.path().join("other.asciitect");
        Editor::blank(5, 3).unwrap().save(&path).unwrap();
        std::fs::write(&other, "not what art.asciitect held").unwrap();
        let mut editor = Editor::open(&path).unwrap();
        editor.mark_saved(other);
        assert!(
            !editor.changed_on_disk(),
            "the other file was neither read nor written by the window"
        );
    }

    #[test]
    fn a_file_that_is_not_a_project_gives_a_message_with_its_name() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("notes.asciitect");
        std::fs::write(&path, "hello\n").unwrap();
        let error = Editor::open(&path).err().unwrap();
        assert!(error.contains("notes.asciitect"), "{error}");
        assert!(error.contains("line 1"), "{error}");
        let missing = dir.path().join("missing.asciitect");
        assert!(
            Editor::open(&missing)
                .err()
                .unwrap()
                .contains("missing.asciitect")
        );
    }

    #[test]
    fn export_refuses_to_replace_the_project() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("art.asciitect");
        let mut editor = Editor::blank(5, 3).unwrap();
        editor.save(&path).unwrap();
        let error = editor.export_png_bytes(&path, b"\x89PNG").unwrap_err();
        assert!(error.contains("refusing"), "{error}");
        assert!(
            std::fs::read_to_string(&path)
                .unwrap()
                .starts_with("asciitect 1")
        );
    }

    #[test]
    fn no_export_writes_over_a_project() {
        let dir = tempfile::tempdir().unwrap();
        let other = dir.path().join("other.asciitect");
        std::fs::write(&other, "original").unwrap();
        let editor = Editor::blank(5, 3).unwrap();
        for result in [
            editor.export_png_bytes(&other, b"\x89PNG"),
            editor.export_gif_bytes(&other, b"GIF89a"),
            editor.export_text(&other, "A\n"),
        ] {
            let error = result.unwrap_err();
            assert!(error.contains("refusing"), "{error}");
            assert!(error.contains("other.asciitect"), "{error}");
        }
        assert_eq!(std::fs::read(&other).unwrap(), b"original");
    }

    #[test]
    fn no_export_writes_over_the_open_project_whatever_its_name() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("art.txt");
        let mut editor = Editor::blank(5, 3).unwrap();
        editor.save(&path).unwrap();
        let saved = std::fs::read(&path).unwrap();
        for result in [
            editor.export_png_bytes(&path, b"\x89PNG"),
            editor.export_gif_bytes(&path, b"GIF89a"),
            editor.export_text(&path, "A\n"),
        ] {
            let error = result.unwrap_err();
            assert!(error.contains("refusing"), "{error}");
        }
        assert_eq!(std::fs::read(&path).unwrap(), saved);
    }

    #[test]
    fn an_export_replaces_an_existing_file_whole() {
        let dir = tempfile::tempdir().unwrap();
        let editor = Editor::blank(5, 3).unwrap();
        let png = dir.path().join("frame.png");
        std::fs::write(&png, vec![7u8; 100_000]).unwrap();
        let expected = export_png(editor.session.doc(), 0, 2).unwrap();
        editor.export_png_bytes(&png, &expected).unwrap();
        assert_eq!(std::fs::read(&png).unwrap(), expected);
        let text = dir.path().join("frame.txt");
        std::fs::write(&text, "a much longer text than the new one").unwrap();
        editor.export_text(&text, "A\n").unwrap();
        assert_eq!(std::fs::read(&text).unwrap(), b"A\n");
    }

    #[test]
    fn an_export_that_cannot_be_written_names_the_file_and_leaves_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let editor = Editor::blank(5, 3).unwrap();
        let path = dir.path().join("missing").join("art.txt");
        let error = editor.export_text(&path, "A\n").unwrap_err();
        assert!(error.contains("art.txt"), "{error}");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn names_without_an_extension_get_one() {
        assert_eq!(
            with_extension(PathBuf::from("a/art"), PROJECT_EXTENSION).0,
            PathBuf::from("a/art.asciitect")
        );
        assert_eq!(
            with_extension(PathBuf::from("a/art.txt"), PROJECT_EXTENSION).0,
            PathBuf::from("a/art.txt")
        );
    }

    #[test]
    fn with_extension_says_whether_it_added_one() {
        assert_eq!(
            with_extension(PathBuf::from("a/art"), PROJECT_EXTENSION),
            (PathBuf::from("a/art.asciitect"), true)
        );
        assert_eq!(
            with_extension(PathBuf::from("a/art.asciitect"), PROJECT_EXTENSION),
            (PathBuf::from("a/art.asciitect"), false)
        );
        assert_eq!(
            with_extension(PathBuf::from("a/art.txt"), PROJECT_EXTENSION),
            (PathBuf::from("a/art.txt"), false),
            "another extension is the person's choice"
        );
    }

    #[test]
    fn a_file_is_named_as_a_folder_lists_it() {
        assert_eq!(
            file_name_of(Path::new("art").join("castle.asciitect").as_path()),
            "castle.asciitect"
        );
        assert_eq!(file_name_of(Path::new("")), "");
    }

    #[test]
    fn the_picker_opens_in_the_folder_it_was_told() {
        let picker = NativePicker::default();
        assert_eq!(picker.directory(), None);
        picker.remember_directory(Path::new("elsewhere"));
        assert_eq!(picker.directory().as_deref(), Some(Path::new("elsewhere")));
    }

    #[test]
    fn the_folder_of_a_chosen_file_is_the_one_it_is_in() {
        let chosen = PathBuf::from("art").join("fire.asciitect");
        assert_eq!(folder_of(&chosen), Some(Path::new("art")));
        assert_eq!(
            folder_of(Path::new("bare.png")),
            None,
            "a bare name has none"
        );
    }

    /// A window that is not one: a Win32 handle that points at nothing, enough to be a parent.
    struct FakeWindow;

    impl HasWindowHandle for FakeWindow {
        fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
            let handle = Win32WindowHandle::new(NonZeroIsize::new(1).unwrap());
            // Safety: the handle is never used, only carried by the dialog's description.
            Ok(unsafe { WindowHandle::borrow_raw(RawWindowHandle::Win32(handle)) })
        }
    }

    impl HasDisplayHandle for FakeWindow {
        fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
            Ok(DisplayHandle::windows())
        }
    }

    fn every_ask() -> [Ask; 7] {
        let name = || "art".to_owned();
        [
            Ask::OpenProject,
            Ask::SaveProject(name()),
            Ask::SavePng(name()),
            Ask::SaveGif(name()),
            Ask::SaveText(name()),
            Ask::OpenFont,
            Ask::SaveFont(name()),
        ]
    }

    #[test]
    fn a_native_picker_has_its_window_as_parent() {
        let picker = NativePicker::with_parent(&FakeWindow);
        assert!(format!("{:?}", picker.dialog()).contains("parent: Some("));
        assert!(format!("{:?}", NativePicker::default().dialog()).contains("parent: None"));
        for ask in every_ask() {
            let opening = format!("{:?}", picker.opening(&ask));
            assert!(opening.contains("parent: Some("), "{ask:?}: {opening}");
        }
    }

    #[test]
    fn a_dialog_proposes_the_folder_the_name_and_the_files_it_is_about() {
        let picker = NativePicker::default();
        picker.remember_directory(Path::new("drawings"));
        for (ask, saves, name, filter) in [
            (Ask::OpenProject, false, None, "Asciitect project"),
            (
                Ask::SaveProject("art".into()),
                true,
                Some("art.asciitect"),
                "Asciitect project",
            ),
            (
                Ask::SavePng("art".into()),
                true,
                Some("art.png"),
                "PNG image",
            ),
            (
                Ask::SaveGif("art".into()),
                true,
                Some("art.gif"),
                "GIF animation",
            ),
            (
                Ask::SaveText("art".into()),
                true,
                Some("art.txt"),
                "Plain text",
            ),
            (Ask::OpenFont, false, None, "Font"),
            (
                Ask::SaveFont("art".into()),
                true,
                Some("art.asciifont"),
                "Asciitect font",
            ),
        ] {
            let opening = picker.opening(&ask);
            assert_eq!(opening.saves, saves, "{ask:?}");
            let shown = format!("{opening:?}");
            assert!(
                shown.contains(r#"starting_directory: Some("drawings")"#),
                "{shown}"
            );
            assert!(shown.contains(&format!("file_name: {name:?}")), "{shown}");
            assert!(shown.contains(&format!("name: {filter:?}")), "{shown}");
        }
    }

    /// Answers each question with the method that was called and the name it was given.
    struct Echo;

    impl Echo {
        fn says(method: &str, name: &str) -> Option<PathBuf> {
            Some(PathBuf::from(format!("{method} {name}")))
        }
    }

    impl Picker for Echo {
        fn open_project(&self) -> Option<PathBuf> {
            Echo::says("open_project", "")
        }
        fn save_project(&self, name: &str) -> Option<PathBuf> {
            Echo::says("save_project", name)
        }
        fn save_png(&self, name: &str) -> Option<PathBuf> {
            Echo::says("save_png", name)
        }
        fn save_gif(&self, name: &str) -> Option<PathBuf> {
            Echo::says("save_gif", name)
        }
        fn save_text(&self, name: &str) -> Option<PathBuf> {
            Echo::says("save_text", name)
        }
        fn open_font(&self) -> Option<PathBuf> {
            Echo::says("open_font", "")
        }
        fn save_font(&self, name: &str) -> Option<PathBuf> {
            Echo::says("save_font", name)
        }
    }

    #[test]
    fn a_question_is_put_to_the_method_that_answers_it() {
        let answers: Vec<_> = every_ask()
            .iter()
            .map(|ask| answer_now(&Echo, ask).unwrap())
            .collect();
        assert_eq!(
            answers,
            [
                "open_project ",
                "save_project art",
                "save_png art",
                "save_gif art",
                "save_text art",
                "open_font ",
                "save_font art",
            ]
            .map(PathBuf::from)
        );
    }

    #[test]
    fn work_done_apart_answers_through_a_channel() {
        let receiver = apart(|| Some(PathBuf::from("art"))).unwrap();
        assert_eq!(receiver.recv().unwrap(), Some(PathBuf::from("art")));
    }

    #[test]
    fn work_done_apart_that_dies_never_answers() {
        let receiver = apart::<Option<PathBuf>>(|| panic!("the thread of a dialog died")).unwrap();
        assert!(receiver.recv().is_err());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_native_picker_asks_apart_on_linux() {
        assert!(asks_apart());
    }

    /// Whether a watch that has seen nothing before notices a message of `level` from `target`.
    #[cfg(target_os = "linux")]
    fn notices(level: log::Level, target: &str) -> bool {
        use log::Log as _;
        let watch = DialogWatch::new();
        watch.log(
            &log::Record::builder()
                .level(level)
                .target(target)
                .args(format_args!("a message"))
                .build(),
        );
        watch.take()
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn only_the_failure_of_the_last_resort_of_the_system_is_noticed() {
        use log::Level::{Error, Warn};
        // Neither the portal nor zenity could show the dialog.
        assert!(notices(Error, "rfd::backend::xdg_desktop_portal"));
        // The portal alone could not: zenity comes next, and may work.
        assert!(!notices(
            Error,
            "rfd::backend::xdg_desktop_portal::portal::libdbus"
        ));
        assert!(!notices(Error, "rfd::backend::xdg_desktop_portal::portal"));
        assert!(!notices(Warn, "rfd::backend::xdg_desktop_portal"));
        assert!(!notices(Error, "asciitect_app::files"));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn an_error_of_the_file_dialog_is_noticed_once() {
        watch_dialogs();
        watch_dialogs();
        assert!(!dialog_failed());
        log::error!(target: "rfd::backend::xdg_desktop_portal", "Failed to pick file with zenity");
        assert!(dialog_failed());
        assert!(!dialog_failed(), "reading it clears it");
        log::error!(target: "rfd::backend::xdg_desktop_portal", "Failed to save file with zenity");
        assert!(NativePicker::default().could_not_open());
        assert!(!NativePicker::default().could_not_open());
    }

    #[cfg(not(target_os = "linux"))]
    #[test]
    fn elsewhere_a_dialog_never_fails_to_open() {
        assert!(!dialog_failed());
        assert!(!NativePicker::default().could_not_open());
    }

    #[cfg(not(target_os = "linux"))]
    #[test]
    fn the_native_picker_answers_at_once_elsewhere() {
        assert!(!asks_apart());
        // Nothing opens: the window gets no receiver, and asks the dialog itself.
        assert!(
            NativePicker::default()
                .ask_apart(&Ask::OpenProject)
                .is_none()
        );
    }
}
