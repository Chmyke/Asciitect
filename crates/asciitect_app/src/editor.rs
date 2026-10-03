//! The open document, and what the window knows about it besides the drawing.

use std::path::PathBuf;

use asciitect_core::{DocError, Document, Session};
use asciitect_io::default_font;

use crate::view::View;

/// Size of a new document, in cells.
pub const NEW_SIZE: (u32, u32) = (80, 25);

pub struct Editor {
    pub session: Session,
    pub view: View,
    /// The file the document was opened from or last saved to.
    pub path: Option<PathBuf>,
    /// `session.revision()` when the document was last saved; `None` if it never was.
    saved_revision: Option<u64>,
    /// The cell under the pointer while it is over the canvas.
    pub hover: Option<(i32, i32)>,
    /// Fit the zoom to the canvas area on the next frame.
    pub fit_pending: bool,
    /// Smooth wheel travel, in points, not yet worth a zoom step.
    pub wheel: f32,
}

impl Editor {
    /// A document as it is on disk: nothing to save yet.
    pub fn new(doc: Document) -> Self {
        let session = Session::new(doc);
        let saved_revision = Some(session.revision());
        Self {
            session,
            view: View::default(),
            path: None,
            saved_revision,
            hover: None,
            fit_pending: true,
            wheel: 0.0,
        }
    }

    /// An empty document with the built-in font.
    pub fn blank(cols: u32, rows: u32) -> Result<Self, DocError> {
        Ok(Self::new(Document::new(cols, rows, default_font())?))
    }

    /// A document restored from a backup: it has never been saved.
    pub fn recovered(doc: Document) -> Self {
        Self {
            saved_revision: None,
            ..Self::new(doc)
        }
    }

    pub fn is_modified(&self) -> bool {
        self.saved_revision != Some(self.session.revision())
    }

    /// Records that the document now matches the file at `path`.
    pub fn mark_saved(&mut self, path: PathBuf) {
        self.path = Some(path);
        self.saved_revision = Some(self.session.revision());
    }

    /// The file name without its extension, or "Untitled".
    pub fn name(&self) -> String {
        self.path
            .as_deref()
            .and_then(|path| path.file_stem())
            .map_or_else(
                || "Untitled".to_owned(),
                |stem| stem.to_string_lossy().into_owned(),
            )
    }

    /// The name, followed by a star while there are unsaved changes.
    pub fn title(&self) -> String {
        if self.is_modified() {
            format!("{} *", self.name())
        } else {
            self.name()
        }
    }
}

impl Default for Editor {
    fn default() -> Self {
        Self::blank(NEW_SIZE.0, NEW_SIZE.1).expect("the default size is valid")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_document_is_saved_until_it_changes() {
        let mut editor = Editor::blank(8, 4).unwrap();
        assert!(!editor.is_modified());
        assert_eq!(editor.title(), "Untitled");
        editor.session.pointer_down(0, 0);
        editor.session.pointer_up(0, 0);
        assert!(editor.is_modified());
        assert_eq!(editor.title(), "Untitled *");
        editor.mark_saved(PathBuf::from("art/castle.asciitect"));
        assert!(!editor.is_modified());
        assert_eq!(editor.title(), "castle");
    }

    #[test]
    fn blank_refuses_sizes_outside_the_limits() {
        assert!(Editor::blank(0, 4).is_err());
        assert!(Editor::blank(4, 1025).is_err());
        assert!(Editor::blank(1024, 1).is_ok());
    }

    #[test]
    fn a_recovered_document_has_unsaved_changes() {
        let doc = Document::new(4, 4, default_font()).unwrap();
        let editor = Editor::recovered(doc);
        assert!(editor.is_modified());
        assert_eq!(editor.title(), "Untitled *");
    }

    #[test]
    fn the_default_document_has_the_new_document_size() {
        let editor = Editor::default();
        let doc = editor.session.doc();
        assert_eq!((doc.cols(), doc.rows()), NEW_SIZE);
    }
}
