//! The document as bytes and text, with no disk. The desktop's files and the browser's
//! downloads both go through these functions, so both write the same bytes and word their
//! errors the same way.

use std::path::PathBuf;

use asciitect_io::{export_png, read_project, write_project};

use crate::editor::Editor;

/// The extension of a drawing file, without the dot.
pub const PROJECT_EXTENSION: &str = asciitect_io::PROJECT_EXTENSION;
/// The extension of a PNG export, without the dot.
pub const PNG_EXTENSION: &str = "png";
/// The extension of a text export, without the dot.
pub const TEXT_EXTENSION: &str = "txt";
/// The extension of a GIF export, without the dot.
pub const GIF_EXTENSION: &str = "gif";
/// The extension of a bitmap font file, without the dot.
pub const FONT_EXTENSION: &str = "asciifont";

/// The message of a file that cannot be read as text, as the desktop's own file read words it.
const NOT_UTF8: &str = "stream did not contain valid UTF-8";

/// The characters a file name cannot hold on Windows, the strictest system.
const FORBIDDEN: [char; 9] = ['\\', '/', ':', '*', '?', '"', '<', '>', '|'];

/// Why `name`, as typed, cannot be the name of a downloaded drawing, in words for the person;
/// `None` when it can. It is judged as `project_stem` reads it: a name of spaces only, or of
/// the extension only, is empty.
pub fn file_name_problem(name: &str) -> Option<&'static str> {
    let stem = project_stem(name);
    if stem.is_empty() {
        Some("Enter a name.")
    } else if stem.contains(FORBIDDEN) {
        Some("A name cannot contain any of these: \\ / : * ? \" < > |")
    } else {
        None
    }
}

/// What a person typed as the name of a drawing, without the spaces around it and without any
/// trailing `.asciitect` (in any letter case), which the download adds itself: the name a
/// drawing is saved under is always this one.
pub fn project_stem(name: &str) -> &str {
    let mut stem = name.trim();
    while let Some(shorter) = without_project_extension(stem) {
        stem = shorter.trim();
    }
    stem
}

/// `name` without one `.asciitect` at its end, in any letter case; `None` when it has none.
fn without_project_extension(name: &str) -> Option<&str> {
    let at = name.len().checked_sub(PROJECT_EXTENSION.len() + 1)?;
    let (stem, tail) = name.split_at_checked(at)?;
    let extension = tail.strip_prefix('.')?;
    extension
        .eq_ignore_ascii_case(PROJECT_EXTENSION)
        .then_some(stem)
}

/// `name` followed by `.extension`: the name a download gets.
pub fn file_name(name: &str, extension: &str) -> String {
    format!("{name}.{extension}")
}

impl Editor {
    /// Reads a project from its text; `name` is the file it came from and starts any error
    /// message. The editor has no file yet: the caller decides what to call it.
    pub fn from_text(name: &str, text: &str) -> Result<Editor, String> {
        let doc = read_project(text).map_err(|error| format!("{name}: {error}"))?;
        Ok(Editor::new(doc))
    }

    /// Reads a project from the bytes of a file, as `from_text` does.
    pub fn from_bytes(name: &str, bytes: &[u8]) -> Result<Editor, String> {
        let text = std::str::from_utf8(bytes).map_err(|_| format!("{name}: {NOT_UTF8}"))?;
        Self::from_text(name, text)
    }

    /// Records that the document now matches a downloaded file called `name`.
    /// There is no folder in a page: the file's path is its bare name.
    pub fn mark_saved_as(&mut self, name: &str) {
        self.mark_saved(PathBuf::from(file_name(name, PROJECT_EXTENSION)));
    }

    /// The text of the project file, with a glyph stroke in progress finished first.
    pub fn project_text(&mut self) -> String {
        self.session.finish_glyph_stroke();
        write_project(self.session.doc())
    }

    /// The current frame as the bytes of a PNG file.
    pub fn png_bytes(&self, scale: u32) -> Result<Vec<u8>, String> {
        export_png(self.session.doc(), self.session.frame(), scale).map_err(|e| e.to_string())
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    fn drawn() -> Editor {
        let mut editor = Editor::blank(6, 3).unwrap();
        editor.session.pointer_down(2, 1);
        editor.session.pointer_up(2, 1);
        editor
    }

    #[test]
    fn a_project_text_reads_back_as_the_same_document_with_nothing_to_save() {
        let mut editor = drawn();
        let text = editor.project_text();
        assert_eq!(text, write_project(editor.session.doc()));
        let read = Editor::from_text("art.asciitect", &text).unwrap();
        assert_eq!(read.session.doc(), editor.session.doc());
        assert!(!read.is_modified());
        assert_eq!(read.path, None, "the caller names the editor");
    }

    #[test]
    fn a_text_that_is_not_a_project_gives_a_message_with_the_name_and_the_line() {
        let error = Editor::from_text("notes.asciitect", "hello\n")
            .err()
            .unwrap();
        assert!(error.starts_with("notes.asciitect: "), "{error}");
        assert!(error.contains("line 1"), "{error}");
    }

    #[test]
    fn bytes_that_are_not_text_give_the_message_of_the_desktop_file_read() {
        let bytes = [0x61, 0xff, 0xfe];
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bin.asciitect");
        std::fs::write(&path, bytes).unwrap();
        let desktop = Editor::open(&path).err().unwrap();
        let here = Editor::from_bytes("bin.asciitect", &bytes).err().unwrap();
        assert_eq!(desktop, format!("{}: {NOT_UTF8}", path.display()));
        assert_eq!(here, "bin.asciitect: stream did not contain valid UTF-8");
        let text = write_project(drawn().session.doc());
        assert_eq!(
            Editor::from_bytes("art", text.as_bytes())
                .unwrap()
                .session
                .doc(),
            drawn().session.doc()
        );
    }

    #[test]
    fn a_name_that_is_empty_or_holds_a_forbidden_character_has_a_reason() {
        for empty in ["", " ", "   "] {
            assert_eq!(file_name_problem(empty), Some("Enter a name."), "{empty:?}");
        }
        for forbidden in ['\\', '/', ':', '*', '?', '"', '<', '>', '|'] {
            let name = format!("my{forbidden}art");
            let reason = file_name_problem(&name).unwrap_or_default();
            assert!(
                reason.starts_with("A name cannot contain"),
                "{name}: {reason}"
            );
        }
        for fine in [
            "Untitled",
            "my art",
            "castle.v2",
            "naïve ✓",
            "-x_(1)",
            "a b ",
        ] {
            assert_eq!(file_name_problem(fine), None, "{fine}");
        }
    }

    #[test]
    fn a_typed_project_extension_is_dropped_with_the_spaces_around_the_name() {
        for (typed, stem) in [
            ("x", "x"),
            ("x.asciitect", "x"),
            ("X.ASCIITECT", "X"),
            ("x.AsciiTect", "x"),
            (" x.asciitect ", "x"),
            ("x .asciitect", "x"),
            ("  a b  ", "a b"),
            (".asciitect", ""),
            (" .asciitect ", ""),
            ("x.asciitect.asciitect", "x"),
            ("x.ASCIITECT.asciitect", "x"),
            ("x.asciitect .asciitect ", "x"),
            (".asciitect.asciitect", ""),
            ("asciitect", "asciitect"),
            ("a.asciitect.b", "a.asciitect.b"),
            ("x.asciitectx", "x.asciitectx"),
            ("xasciitect", "xasciitect"),
            ("my.art", "my.art"),
            ("é.asciitect", "é"),
            ("ééééééééééé", "ééééééééééé"),
        ] {
            assert_eq!(project_stem(typed), stem, "{typed:?}");
        }
    }

    #[test]
    fn a_name_is_judged_without_its_project_extension() {
        assert_eq!(file_name_problem(".asciitect"), Some("Enter a name."));
        assert_eq!(file_name_problem(" .ASCIITECT "), Some("Enter a name."));
        assert_eq!(file_name_problem("x.asciitect"), None);
        assert!(file_name_problem("a/b.asciitect").is_some());
    }

    #[test]
    fn the_name_a_drawing_gets_is_the_stem_of_its_downloaded_file() {
        let mut editor = drawn();
        assert!(editor.is_modified());
        editor.mark_saved_as("my.art");
        assert!(!editor.is_modified());
        assert_eq!(editor.name(), "my.art");
        assert_eq!(file_name("my.art", PROJECT_EXTENSION), "my.art.asciitect");
    }

    #[test]
    fn png_bytes_are_those_of_the_png_export() {
        let editor = drawn();
        let expected = export_png(editor.session.doc(), 0, 3).unwrap();
        assert_eq!(editor.png_bytes(3).unwrap(), expected);
        assert!(editor.png_bytes(0).is_err(), "the scale limits still apply");
    }
}
