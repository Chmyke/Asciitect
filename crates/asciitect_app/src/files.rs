//! Opening, saving and exporting the document through the system's file dialogs and the disk,
//! and the image of the system's clipboard. Desktop only: it is not compiled for the browser,
//! which hands files over and takes them as downloads through `browser::Browser` (see `exchange`
//! for what both worlds share).

use std::path::{Path, PathBuf};

use asciitect_io::{save_atomic, save_bytes_atomic};

use crate::editor::Editor;
use crate::exchange::{FONT_EXTENSION, GIF_EXTENSION};
pub use crate::exchange::{PNG_EXTENSION, PROJECT_EXTENSION, TEXT_EXTENSION};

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
}

/// The system file dialogs, opened in the folder of the last chosen file.
#[derive(Default)]
pub struct NativePicker {
    dir: std::cell::RefCell<Option<PathBuf>>,
}

impl NativePicker {
    /// A dialog that opens in the remembered folder.
    fn dialog(&self) -> rfd::FileDialog {
        match self.dir.borrow().as_ref() {
            Some(dir) => rfd::FileDialog::new().set_directory(dir),
            None => rfd::FileDialog::new(),
        }
    }

    /// Remembers the folder of a chosen file, and hands the choice back.
    fn noted(&self, picked: Option<PathBuf>) -> Option<PathBuf> {
        if let Some(parent) = picked.as_deref().and_then(Path::parent)
            && !parent.as_os_str().is_empty()
        {
            *self.dir.borrow_mut() = Some(parent.to_path_buf());
        }
        picked
    }
}

impl Picker for NativePicker {
    fn directory(&self) -> Option<PathBuf> {
        self.dir.borrow().clone()
    }

    fn remember_directory(&self, dir: &Path) {
        *self.dir.borrow_mut() = Some(dir.to_path_buf());
    }

    fn save_gif(&self, suggested_name: &str) -> Option<PathBuf> {
        self.noted(
            self.dialog()
                .set_file_name(format!("{suggested_name}.{GIF_EXTENSION}"))
                .add_filter("GIF animation", &[GIF_EXTENSION])
                .save_file(),
        )
    }

    fn open_font(&self) -> Option<PathBuf> {
        self.noted(
            self.dialog()
                .add_filter("Font", &[FONT_EXTENSION, "ttf", "otf"])
                .pick_file(),
        )
    }

    fn save_font(&self, suggested_name: &str) -> Option<PathBuf> {
        self.noted(
            self.dialog()
                .set_file_name(format!("{suggested_name}.{FONT_EXTENSION}"))
                .add_filter("Asciitect font", &[FONT_EXTENSION])
                .save_file(),
        )
    }

    fn pick_image(&self) -> Option<PathBuf> {
        self.noted(
            self.dialog()
                .add_filter("Images", &["png", "jpg", "jpeg", "gif"])
                .pick_file(),
        )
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
        self.noted(
            self.dialog()
                .add_filter("Asciitect project", &[PROJECT_EXTENSION])
                .pick_file(),
        )
    }

    fn save_project(&self, suggested_name: &str) -> Option<PathBuf> {
        self.noted(
            self.dialog()
                .set_file_name(format!("{suggested_name}.{PROJECT_EXTENSION}"))
                .add_filter("Asciitect project", &[PROJECT_EXTENSION])
                .save_file(),
        )
    }

    fn save_png(&self, suggested_name: &str) -> Option<PathBuf> {
        self.noted(
            self.dialog()
                .set_file_name(format!("{suggested_name}.{PNG_EXTENSION}"))
                .add_filter("PNG image", &[PNG_EXTENSION])
                .save_file(),
        )
    }

    fn save_text(&self, suggested_name: &str) -> Option<PathBuf> {
        self.noted(
            self.dialog()
                .set_file_name(format!("{suggested_name}.{TEXT_EXTENSION}"))
                .add_filter("Plain text", &[TEXT_EXTENSION])
                .save_file(),
        )
    }
}

/// Adds `extension` when the chosen name has none.
pub fn with_extension(mut path: PathBuf, extension: &str) -> PathBuf {
    if path.extension().is_none() {
        path.set_extension(extension);
    }
    path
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

    /// Refuses an export at `path` that would write over a project, this one or another: said
    /// before a long export starts, and checked again when it is written.
    pub fn may_export_to(&self, path: &Path) -> Result<(), String> {
        let is_project = asciitect_io::is_project_path(path);
        let is_current = self.path.as_ref().is_some_and(|project| {
            matches!((path.canonicalize(), project.canonicalize()), (Ok(a), Ok(b)) if a == b)
        });
        if is_project || is_current {
            return Err(about(path, "refusing to overwrite a project"));
        }
        Ok(())
    }

    /// Saves the bytes used by the GIF preview without re-encoding the document.
    pub fn export_gif_bytes(&self, path: &Path, bytes: &[u8]) -> Result<(), String> {
        self.write_export(path, bytes)
    }

    /// Reads a project. A file that cannot be read leaves nothing changed.
    pub fn open(path: &Path) -> Result<Editor, String> {
        let text = std::fs::read_to_string(path).map_err(|e| about(path, e))?;
        let mut editor = Editor::from_text(&path.display().to_string(), &text)?;
        editor.mark_saved(path.to_owned());
        Ok(editor)
    }

    /// Writes the project; the previous file stays whole if writing fails.
    pub fn save(&mut self, path: &Path) -> Result<(), String> {
        let text = self.project_text();
        save_atomic(path, &text).map_err(|e| about(path, e))?;
        self.mark_saved(path.to_owned());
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
    use super::*;
    use asciitect_io::export_png;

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
            with_extension(PathBuf::from("a/art"), PROJECT_EXTENSION),
            PathBuf::from("a/art.asciitect")
        );
        assert_eq!(
            with_extension(PathBuf::from("a/art.txt"), PROJECT_EXTENSION),
            PathBuf::from("a/art.txt")
        );
    }

    #[test]
    fn the_picker_remembers_the_folder_of_the_last_chosen_file() {
        let picker = NativePicker::default();
        assert_eq!(picker.directory(), None);
        assert_eq!(picker.noted(None), None);
        assert_eq!(
            picker.directory(),
            None,
            "a cancelled dialog changes nothing"
        );
        let chosen = PathBuf::from("art").join("fire.asciitect");
        assert_eq!(picker.noted(Some(chosen.clone())), Some(chosen.clone()));
        assert_eq!(picker.directory().as_deref(), chosen.parent());
        picker.remember_directory(Path::new("elsewhere"));
        assert_eq!(picker.directory().as_deref(), Some(Path::new("elsewhere")));
        let bare = PathBuf::from("bare.png");
        assert_eq!(picker.noted(Some(bare.clone())), Some(bare));
        assert_eq!(
            picker.directory().as_deref(),
            Some(Path::new("elsewhere")),
            "a bare name has no folder"
        );
    }
}
