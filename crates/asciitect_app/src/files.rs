//! Opening, saving and exporting the document. Desktop only: the browser build
//! gets file access with the web release (lot 5).

use std::path::{Path, PathBuf};

use asciitect_io::{export_png, read_project, save_atomic, write_project};

use crate::editor::Editor;

pub const PROJECT_EXTENSION: &str = "asciitect";
pub const PNG_EXTENSION: &str = "png";

/// Where files are chosen. The desktop asks with system dialogs; tests answer directly.
pub trait Picker {
    fn open_project(&self) -> Option<PathBuf>;
    fn save_project(&self, suggested_name: &str) -> Option<PathBuf>;
    fn save_png(&self, suggested_name: &str) -> Option<PathBuf>;
    fn save_gif(&self, _suggested_name: &str) -> Option<PathBuf> {
        None
    }
    fn open_font(&self) -> Option<PathBuf> {
        None
    }
    fn import_font(&self) -> Option<PathBuf> {
        None
    }
    fn save_font(&self, _suggested_name: &str) -> Option<PathBuf> {
        None
    }
}

/// The system file dialogs.
pub struct NativePicker;

impl Picker for NativePicker {
    fn save_gif(&self, suggested_name: &str) -> Option<PathBuf> {
        rfd::FileDialog::new()
            .set_file_name(format!("{suggested_name}.gif"))
            .add_filter("GIF animation", &["gif"])
            .save_file()
    }
    fn open_font(&self) -> Option<PathBuf> {
        rfd::FileDialog::new()
            .add_filter("Asciitect font", &["asciifont"])
            .pick_file()
    }

    fn import_font(&self) -> Option<PathBuf> {
        rfd::FileDialog::new()
            .add_filter("Outline font", &["ttf", "otf"])
            .pick_file()
    }

    fn save_font(&self, suggested_name: &str) -> Option<PathBuf> {
        rfd::FileDialog::new()
            .set_file_name(format!("{suggested_name}.asciifont"))
            .add_filter("Asciitect font", &["asciifont"])
            .save_file()
    }
    fn open_project(&self) -> Option<PathBuf> {
        rfd::FileDialog::new()
            .add_filter("Asciitect project", &[PROJECT_EXTENSION])
            .pick_file()
    }

    fn save_project(&self, suggested_name: &str) -> Option<PathBuf> {
        rfd::FileDialog::new()
            .set_file_name(format!("{suggested_name}.{PROJECT_EXTENSION}"))
            .add_filter("Asciitect project", &[PROJECT_EXTENSION])
            .save_file()
    }

    fn save_png(&self, suggested_name: &str) -> Option<PathBuf> {
        rfd::FileDialog::new()
            .set_file_name(format!("{suggested_name}.{PNG_EXTENSION}"))
            .add_filter("PNG image", &[PNG_EXTENSION])
            .save_file()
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
    /// Saves the bytes used by the GIF preview without re-encoding the document.
    pub fn export_gif_bytes(&self, path: &Path, bytes: &[u8]) -> Result<(), String> {
        let is_project = path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case(PROJECT_EXTENSION));
        let is_current = self.path.as_ref().is_some_and(|project| {
            matches!((path.canonicalize(), project.canonicalize()), (Ok(a), Ok(b)) if a == b)
        });
        if is_project || is_current {
            return Err(about(path, "refusing to overwrite a project"));
        }
        asciitect_io::save_bytes_atomic(path, bytes).map_err(|error| about(path, error))
    }
    /// Reads a project. A file that cannot be read leaves nothing changed.
    pub fn open(path: &Path) -> Result<Editor, String> {
        let text = std::fs::read_to_string(path).map_err(|e| about(path, e))?;
        let doc = read_project(&text).map_err(|e| about(path, e))?;
        let mut editor = Editor::new(doc);
        editor.mark_saved(path.to_owned());
        Ok(editor)
    }

    /// Writes the project; the previous file stays whole if writing fails.
    pub fn save(&mut self, path: &Path) -> Result<(), String> {
        self.session.finish_glyph_stroke();
        let text = write_project(self.session.doc());
        save_atomic(path, &text).map_err(|e| about(path, e))?;
        self.mark_saved(path.to_owned());
        Ok(())
    }

    /// Writes the current frame as a PNG. Never writes over the project itself.
    pub fn export_png(&self, path: &Path, scale: u32) -> Result<(), String> {
        if let Some(project) = &self.path
            && let (Ok(a), Ok(b)) = (path.canonicalize(), project.canonicalize())
            && a == b
        {
            return Err(about(path, "refusing to overwrite the project"));
        }
        let doc = self.session.doc();
        let png = export_png(doc, self.session.frame(), scale).map_err(|e| e.to_string())?;
        std::fs::write(path, png).map_err(|e| about(path, e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let error = editor.export_png(&path, 2).unwrap_err();
        assert!(error.contains("refusing"), "{error}");
        assert!(
            std::fs::read_to_string(&path)
                .unwrap()
                .starts_with("asciitect 1")
        );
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
}
