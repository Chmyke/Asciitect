//! The open document, and what the window knows about it besides the drawing.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use asciitect_core::{Anchor, CellShape, DocError, Document, Session, StateId};
use asciitect_io::default_font;
use asciitect_text::BarText;
use eframe::egui::{Pos2, Rect};

#[cfg(not(target_arch = "wasm32"))]
use crate::disk_stamp::DiskStamp;
use crate::key_cursor::KeyCursor;
use crate::mirror_axis::AxisDrag;
use crate::resize::Handle;
use crate::view::View;

/// Size of a new document, in cells.
pub const NEW_SIZE: (u32, u32) = (80, 25);

/// A new canvas size, and the shape of its cells, being considered: shown as a frame on the
/// canvas, not applied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResizePreview {
    pub cols: u32,
    pub rows: u32,
    pub anchor: Anchor,
    /// The shape the canvas shows its cells in while the preview lasts.
    pub shape: CellShape,
}

impl ResizePreview {
    /// The new canvas placed over the current one, whose size is `old`: x, y, width and height
    /// in cells of the current canvas. The anchor decides how the two line up, so the new one
    /// starts at a negative x or y where it grows on that side.
    pub fn cells(&self, old: (u32, u32)) -> (i32, i32, u32, u32) {
        let (dx, dy) = self.anchor.offsets(old, (self.cols, self.rows));
        (-dx, -dy, self.cols, self.rows)
    }
}

/// A resize handle being dragged: where the pointer was pressed, and whether Escape called it off.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HandleDrag {
    pub handle: Handle,
    pub start: Pos2,
    pub cancelled: bool,
}

/// Which font a document has, as far as the window is concerned: a fresh mark for each document
/// and for each font applied to it, so that what the window keeps for a font (the zoom of the
/// glyph sheet) starts afresh with another one. Editing a glyph keeps the mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FontMark(u64);

impl FontMark {
    fn fresh() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

pub struct Editor {
    pub session: Session,
    pub view: View,
    /// The file the document was opened from or last saved to.
    pub path: Option<PathBuf>,
    /// What that file looked like when this window read or wrote it, to tell whether another
    /// program changed it since. `None` when the window did not read or write it; only
    /// `mark_saved_from_disk` sets it, so that it always goes with the path it is about.
    #[cfg(not(target_arch = "wasm32"))]
    disk: Option<DiskStamp>,
    /// The document state last saved; `None` if it has never been saved.
    saved_state: Option<StateId>,
    /// The cell under the pointer while it is over the canvas.
    pub hover: Option<(i32, i32)>,
    /// The cell cursor of the keyboard; while it shows, it is the hovered cell.
    pub key_cursor: KeyCursor,
    /// Fit the zoom to the canvas area on the next frame.
    pub fit_pending: bool,
    /// The right edge, in points, of a panel lying over the left of the canvas: the drawing is
    /// fitted into what it leaves visible.
    pub overlay_right: Option<f32>,
    /// The left edge, in points, of a panel lying over the right of the canvas.
    pub overlay_left: Option<f32>,
    /// Where the canvas lay in the last frame, in points: what a window over it shows the
    /// drawing in.
    pub canvas_area: Option<Rect>,
    /// Where the drawing lay in the last frame, in points.
    pub canvas_image: Option<Rect>,
    /// The screen density of the last frame, in pixels per point.
    pub canvas_ppp: f32,
    /// Where the bar by the selection lay in the last frame, when it showed: no gesture of the
    /// canvas starts under it.
    pub selection_bar: Option<Rect>,
    /// Where a right-click with the Select tool asked for the menu of the selection, until the
    /// program opens it there.
    pub menu_at: Option<eframe::egui::Pos2>,
    /// A handle of the transformation being dragged.
    pub transform_drag: Option<crate::transform_handles::Drag>,
    /// Smooth wheel travel, in points, not yet worth a zoom step.
    pub wheel: f32,
    /// The size the open size panel would give the canvas.
    pub resize_preview: Option<ResizePreview>,
    /// The canvas handle being dragged, if any.
    pub handle_drag: Option<HandleDrag>,
    /// The mirror axis being dragged by its handle, if any.
    pub axis_drag: Option<AxisDrag>,
    /// `session.revision()` right after a resize that cut content off.
    cropped_at: Option<u64>,
    font_mark: FontMark,
}

impl Editor {
    /// A document as it is on disk: nothing to save yet.
    pub fn new(doc: Document) -> Self {
        let session = Session::new(doc);
        let saved_state = Some(session.state_id());
        Self {
            session,
            view: View::default(),
            path: None,
            #[cfg(not(target_arch = "wasm32"))]
            disk: None,
            saved_state,
            hover: None,
            key_cursor: KeyCursor::default(),
            fit_pending: true,
            overlay_right: None,
            overlay_left: None,
            canvas_area: None,
            canvas_image: None,
            canvas_ppp: 1.0,
            selection_bar: None,
            menu_at: None,
            transform_drag: None,
            wheel: 0.0,
            resize_preview: None,
            handle_drag: None,
            axis_drag: None,
            cropped_at: None,
            font_mark: FontMark::fresh(),
        }
    }

    /// The mark of the document's font; see `FontMark`.
    pub fn font_mark(&self) -> FontMark {
        self.font_mark
    }

    /// Says that another font was applied to the document.
    pub fn font_applied(&mut self) {
        self.font_mark = FontMark::fresh();
    }

    /// An empty document with the built-in font.
    pub fn blank(cols: u32, rows: u32) -> Result<Self, DocError> {
        Ok(Self::new(Document::new(cols, rows, default_font())?))
    }

    /// A document restored from a backup: it has never been saved.
    pub fn recovered(doc: Document) -> Self {
        Self {
            saved_state: None,
            ..Self::new(doc)
        }
    }

    pub fn is_modified(&self) -> bool {
        self.saved_state != Some(self.session.state_id())
    }

    /// Settles every edit still in progress: a glyph stroke, a floating selection and a color
    /// being adjusted each become part of the document, so that what is saved or exported holds
    /// all of what the person sees. A font only tried on the drawing is not kept: only "Apply
    /// font" keeps one.
    pub fn settle(&mut self) {
        self.session.finish_glyph_stroke();
        self.session.commit_floating();
        self.session.finish_palette_edit();
        self.session.cancel_font_trial();
    }

    /// Records that the document now matches the file at `path`. What the file looked like is
    /// not known, so a change by another program is not seen; whoever read or wrote the file
    /// says what it looked like with `mark_saved_from_disk`.
    pub fn mark_saved(&mut self, path: PathBuf) {
        self.session.finish_glyph_stroke();
        self.session.finish_palette_edit();
        self.path = Some(path);
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.disk = None;
        }
        self.saved_state = Some(self.session.state_id());
    }

    /// Records that the document now matches the file at `path`, which looked as `disk` says
    /// when this window read or wrote it.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn mark_saved_from_disk(&mut self, path: PathBuf, disk: DiskStamp) {
        self.mark_saved(path);
        self.disk = Some(disk);
    }

    /// Whether another program changed the document's file since this window read or wrote it.
    /// A document that has no file, or whose file this window did not read or write, has
    /// nothing to compare: it is not changed.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn changed_on_disk(&self) -> bool {
        match (&self.path, &self.disk) {
            (Some(path), Some(stamp)) => stamp.changed(path),
            _ => false,
        }
    }

    /// Resizes the canvas as one undo step; `anchor` says which part of the drawing stays.
    pub fn resize(&mut self, cols: u32, rows: u32, anchor: Anchor) -> Result<(), DocError> {
        let cut = self.session.resize_canvas(cols, rows, anchor)?;
        self.cropped_at = cut.then(|| self.session.revision());
        Ok(())
    }

    /// Resizes the canvas and gives the cells `shape` as one undo step; `anchor` says which part
    /// of the drawing stays. The view is fitted again when the shape changed: the cells are
    /// another size on screen.
    pub fn reshape(
        &mut self,
        cols: u32,
        rows: u32,
        anchor: Anchor,
        shape: CellShape,
    ) -> Result<(), DocError> {
        let before = self.session.doc().cell_shape();
        let cut = self.session.reshape_canvas(cols, rows, anchor, shape)?;
        self.cropped_at = cut.then(|| self.session.revision());
        self.fit_pending |= self.session.doc().cell_shape() != before;
        Ok(())
    }

    /// The shape the screen draws the cells in: the one a size panel previews while there is a
    /// preview, else the drawing's own.
    pub fn shown_shape(&self) -> CellShape {
        self.resize_preview
            .map_or_else(|| self.session.doc().cell_shape(), |preview| preview.shape)
    }

    /// Whether the last resize cut content off and nothing has changed since.
    pub fn crop_notice(&self) -> bool {
        self.cropped_at == Some(self.session.revision())
    }

    /// The file name without its extension, or the name of an untitled drawing.
    pub fn name(&self) -> String {
        self.path
            .as_deref()
            .and_then(|path| path.file_stem())
            .map_or_else(
                || BarText::Untitled.to_string(),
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
    fn each_document_and_each_applied_font_gets_its_own_font_mark() {
        let mut editor = Editor::blank(2, 2).unwrap();
        let first = editor.font_mark();
        assert_ne!(Editor::blank(2, 2).unwrap().font_mark(), first);
        editor.font_applied();
        assert_ne!(editor.font_mark(), first);
    }
    use asciitect_core::Anchor;

    #[test]
    fn settling_gives_the_drawing_its_own_font_back_so_a_font_only_tried_is_never_saved() {
        let mut editor = Editor::blank(4, 2).unwrap();
        let own = editor.session.doc().font.clone();
        editor.session.begin_font_trial();
        let spleen = asciitect_io::builtin_fonts().last().unwrap();
        editor.session.try_font(&spleen.font).unwrap();
        assert_ne!(editor.session.doc().font, own);
        editor.settle();
        assert_eq!(editor.session.doc().font, own);
        assert!(!editor.session.font_trial());
    }

    #[test]
    fn the_shown_shape_is_the_previewed_one_while_a_panel_asks_for_it() {
        let mut editor = Editor::blank(8, 4).unwrap();
        assert_eq!(editor.shown_shape(), CellShape::Native);
        let ask = |shape| {
            Some(ResizePreview {
                cols: 8,
                rows: 4,
                anchor: Anchor::CENTER,
                shape,
            })
        };
        editor.resize_preview = ask(CellShape::Square);
        assert_eq!(editor.shown_shape(), CellShape::Square);
        assert_eq!(editor.session.doc().cell_shape(), CellShape::Native);
        editor.session.set_cell_shape(CellShape::Square);
        editor.resize_preview = ask(CellShape::Native);
        assert_eq!(
            editor.shown_shape(),
            CellShape::Native,
            "the drawing is square"
        );
        editor.resize_preview = None;
        assert_eq!(editor.shown_shape(), CellShape::Square);
    }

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

    #[test]
    fn the_crop_notice_lasts_until_the_next_edit() {
        let mut editor = Editor::blank(8, 4).unwrap();
        editor.session.pointer_down(7, 3);
        editor.session.pointer_up(7, 3);
        editor.resize(4, 4, Anchor::TOP_LEFT).unwrap();
        assert!(editor.crop_notice());
        editor.session.undo();
        assert!(!editor.crop_notice());
        editor.resize(12, 6, Anchor::TOP_LEFT).unwrap();
        assert!(!editor.crop_notice(), "growing cuts nothing");
        assert!(editor.resize(0, 6, Anchor::TOP_LEFT).is_err());
    }

    #[test]
    fn a_reshape_fits_the_view_only_when_the_shape_changes_and_tells_what_it_cuts() {
        let mut editor = Editor::blank(8, 4).unwrap();
        editor.session.pointer_down(7, 3);
        editor.session.pointer_up(7, 3);
        editor.fit_pending = false;
        editor
            .reshape(12, 6, Anchor::TOP_LEFT, CellShape::Native)
            .unwrap();
        assert!(!editor.fit_pending, "another size, the same shape");
        editor
            .reshape(12, 6, Anchor::TOP_LEFT, CellShape::Square)
            .unwrap();
        assert!(editor.fit_pending, "another shape");
        assert!(!editor.crop_notice());

        editor.fit_pending = false;
        editor
            .reshape(4, 4, Anchor::TOP_LEFT, CellShape::Square)
            .unwrap();
        assert!(!editor.fit_pending);
        assert!(editor.crop_notice(), "the drawing lost its last cell");

        assert!(
            editor
                .reshape(0, 4, Anchor::TOP_LEFT, CellShape::Native)
                .is_err()
        );
        assert_eq!(editor.session.doc().cell_shape(), CellShape::Square);
        assert!(!editor.fit_pending, "a refused size changes nothing");
    }

    #[test]
    fn the_preview_lines_up_with_the_canvas_by_its_anchor() {
        use asciitect_core::Align::{self, Center, End, Start};
        let preview = |anchor, cols, rows| ResizePreview {
            cols,
            rows,
            anchor,
            shape: CellShape::Native,
        };
        let aligns: [Align; 3] = [Start, Center, End];
        // (old size, new size, where the new canvas starts along one axis for each align)
        let cases = [
            ((4, 3), (8, 7), ([0, -2, -4], [0, -2, -4])),
            ((8, 7), (4, 3), ([0, 2, 4], [0, 2, 4])),
            // Odd differences round the middle toward the start of the old canvas.
            ((7, 5), (4, 2), ([0, 2, 3], [0, 2, 3])),
            ((4, 3), (5, 3), ([0, 0, -1], [0, 0, 0])),
            ((5, 4), (5, 4), ([0, 0, 0], [0, 0, 0])),
        ];
        for (old, new, (xs, ys)) in cases {
            for (i, h) in aligns.into_iter().enumerate() {
                for (j, v) in aligns.into_iter().enumerate() {
                    let anchor = Anchor { h, v };
                    assert_eq!(
                        preview(anchor, new.0, new.1).cells(old),
                        (xs[i], ys[j], new.0, new.1),
                        "{old:?} to {new:?}, {anchor:?}"
                    );
                }
            }
        }
    }
}
