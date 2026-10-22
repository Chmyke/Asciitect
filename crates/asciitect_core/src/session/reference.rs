//! ROLE: The session's commands on the reference picture: set, remove, show or hide it, and move
//! or scale it, alone or as one drag.
//! INVARIANTS: Every command is one undo step, and so is a whole drag between
//! `begin_reference_gesture` and `end_reference_gesture`; a one-step command ends a drag in
//! progress first, as an undo does; a command that changes nothing records nothing; a command
//! without a reference does nothing.

use crate::{CellGeometry, Op, Picture, Placement, Reference};

use super::{Gesture, Session};

impl Session {
    /// The picture laid under the drawing, or `None` when there is none.
    pub fn reference(&self) -> Option<&Reference> {
        self.doc.reference()
    }

    /// Replaces any reference with `picture`, fitted to the drawing: one undo step. A drag of the
    /// reference in progress ends first.
    pub fn set_reference(&mut self, picture: Picture) {
        // WHY: the placement is in pixels of the drawing as it is saved and exported, so the fit
        // reads the drawing's own font, never one being tried on it.
        let geometry = CellGeometry::of(self.drawing_font(), self.doc.cell_shape());
        let (width, height) = geometry.image_size(self.doc.cols(), self.doc.rows());
        // The canvas holds at most `MAX_CANVAS` cells of `MAX_CELL_SIZE` pixels a side, which
        // fits a `u32`; the saturation only keeps the conversion total.
        let side = |pixels: u64| u32::try_from(pixels).unwrap_or(u32::MAX);
        self.replace_reference(Some(Reference::fitted(picture, side(width), side(height))));
    }

    /// Takes the reference away: one undo step, ending a drag of it in progress first. Does
    /// nothing without a reference.
    pub fn remove_reference(&mut self) {
        if self.doc.reference().is_some() {
            self.replace_reference(None);
        }
    }

    /// Shows the reference if it is hidden and hides it if it is shown: one undo step, ending a
    /// drag of it in progress first. Does nothing without a reference.
    pub fn toggle_reference(&mut self) {
        let Some(reference) = self.doc.reference() else {
            return;
        };
        let placement = Placement {
            visible: !reference.placement.visible,
            ..reference.placement
        };
        self.place_alone(placement);
    }

    /// Starts a drag of the reference, ending the gesture in progress: the placements made until
    /// `end_reference_gesture` are one undo step.
    pub fn begin_reference_gesture(&mut self) {
        // A color being adjusted is a step of its own, kept before the drag's.
        self.finish_palette_edit();
        self.begin_gesture(Gesture::Reference);
    }

    /// Places the reference. Inside a reference gesture, joins its step; outside, is a step of
    /// its own. A placement that changes nothing records nothing, and one outside the limits, or
    /// without a reference to place, is ignored.
    pub fn place_reference(&mut self, placement: Placement) {
        let Some(reference) = self.doc.reference() else {
            return;
        };
        if !placement.is_valid() || reference.placement == placement {
            return;
        }
        if self.reference_gesture() {
            self.record(Op::PlaceReference { placement });
        } else {
            self.place_alone(placement);
        }
    }

    /// Ends the drag begun by `begin_reference_gesture` and closes its undo step. Does nothing
    /// when none is in progress.
    pub fn end_reference_gesture(&mut self) {
        if self.reference_gesture() {
            self.end_gesture();
        }
    }

    /// Whether a drag of the reference is in progress.
    pub fn reference_gesture(&self) -> bool {
        matches!(self.gesture, Some(Gesture::Reference))
    }

    /// Where the reference goes when the cells move `cols` columns and `rows` rows, so that it
    /// stays under the same cells: as many cells further, measured on the drawing as it is then
    /// (its own font, never one being tried, and its shape before any change), and kept within
    /// the limits. `None` without a reference, or when it stays where it is.
    pub(super) fn reference_moved_with_cells(&self, cols: i32, rows: i32) -> Option<Placement> {
        let reference = self.doc.reference()?;
        let geometry = CellGeometry::of(self.drawing_font(), self.doc.cell_shape());
        // At most `MAX_CANVAS` cells of `MAX_CELL_SIZE` pixels: the product fits an `i32`, and
        // the saturation only keeps the conversion total.
        let pixels =
            |cells: i32, size: u32| cells.saturating_mul(i32::try_from(size).unwrap_or(i32::MAX));
        let placement =
            reference.moved(pixels(cols, geometry.cell_w), pixels(rows, geometry.cell_h));
        (placement != reference.placement).then_some(placement)
    }

    /// Swaps the reference for `reference` as one undo step, ending a drag of it first.
    fn replace_reference(&mut self, reference: Option<Reference>) {
        // WHY: a drag goes on from the placement it started with; left open, the rest of it would
        // write that placement over what this command did.
        self.end_reference_gesture();
        self.finish_palette_edit();
        self.commit(Op::SetReference { reference });
    }

    /// Places the reference as one undo step of its own, ending a drag of it first (see
    /// `replace_reference`).
    fn place_alone(&mut self, placement: Placement) {
        self.end_reference_gesture();
        self.finish_palette_edit();
        self.commit(Op::PlaceReference { placement });
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use crate::{
        Align, Anchor, Button, CellShape, Document, Font, GlyphId, MAX_REFERENCE_OFFSET, Picture,
        Placement, Reference, Reflection, Session, Tool,
    };

    /// A picture of `width` by `height` pixels, all clear, with a PNG stand-in.
    fn picture(width: u32, height: u32) -> Picture {
        let rgba: Arc<[u8]> = vec![0; width as usize * height as usize * 4].into();
        Picture::new(width, height, rgba, vec![0x89, b'P', b'N', b'G'].into()).unwrap()
    }

    /// 20 by 10 cells of 8 by 16 pixels: 160 by 160 pixels.
    fn drawing() -> Document {
        let mut font = Font::new(8, 16).unwrap();
        font.insert(GlyphId(35), Some('#'), vec![true; 8 * 16])
            .unwrap();
        Document::new(20, 10, font).unwrap()
    }

    fn session() -> Session {
        Session::new(drawing())
    }

    /// A session whose reference, a 400 by 200 picture, was set as one undoable step.
    fn with_reference() -> Session {
        let mut s = session();
        s.set_reference(picture(400, 200));
        s
    }

    fn placement(s: &Session) -> Placement {
        s.reference().unwrap().placement
    }

    fn moved(s: &Session, dx: i32, dy: i32) -> Placement {
        s.reference().unwrap().moved(dx, dy)
    }

    #[test]
    fn setting_a_reference_is_one_undo_step_and_fits_it() {
        let mut s = session();
        assert!(s.reference().is_none());
        s.set_reference(picture(400, 200));
        let set = s.reference().unwrap().clone();
        assert_eq!(set.rect(), (0, 40, 160, 80));
        assert_eq!((set.placement.opacity, set.placement.visible), (50, true));
        s.undo();
        assert!(s.reference().is_none());
        assert!(!s.can_undo(), "the import was a single step");
        s.redo();
        assert_eq!(s.reference(), Some(&set));
    }

    #[test]
    fn a_reference_is_fitted_to_the_drawing_as_it_is_rendered() {
        // Square cells make the drawing 320 by 160 pixels: the same picture now fills it.
        let mut s = session();
        assert!(s.set_cell_shape(CellShape::Square));
        s.set_reference(picture(400, 200));
        assert_eq!(s.reference().unwrap().rect(), (0, 0, 320, 160));
        // A font being tried is not the drawing's: the fit uses the drawing's own font.
        let mut s = session();
        s.begin_font_trial();
        s.try_font(&Font::new(4, 4).unwrap()).unwrap();
        assert_eq!(s.doc().font.cell_w(), 4, "the trial is on show");
        s.set_reference(picture(400, 200));
        assert_eq!(s.reference().unwrap().rect(), (0, 40, 160, 80));
    }

    #[test]
    fn replacing_a_reference_is_one_step_that_brings_the_old_one_back() {
        let mut s = with_reference();
        s.place_reference(moved(&s, 12, -7));
        let old = s.reference().unwrap().clone();
        s.set_reference(picture(30, 90));
        let new = s.reference().unwrap().clone();
        assert_ne!(new, old);
        assert_eq!(new.picture.width(), 30);
        s.undo();
        assert_eq!(s.reference(), Some(&old), "placement and picture are back");
        s.redo();
        assert_eq!(s.reference(), Some(&new));
    }

    #[test]
    fn a_whole_reference_drag_is_one_undo_step() {
        let mut s = with_reference();
        let start = placement(&s);
        assert!(!s.reference_gesture());
        s.begin_reference_gesture();
        assert!(s.reference_gesture());
        for _ in 0..3 {
            s.place_reference(moved(&s, 10, 5));
        }
        s.end_reference_gesture();
        assert!(!s.reference_gesture());
        let end = placement(&s);
        assert_eq!((end.x, end.y), (start.x + 30, start.y + 15));
        s.undo();
        assert_eq!(placement(&s), start, "one undo gives the start back");
        s.redo();
        assert_eq!(placement(&s), end);
        s.undo();
        s.undo();
        assert!(
            s.reference().is_none(),
            "the drag was one step, the import another"
        );
    }

    #[test]
    fn a_placement_outside_a_drag_is_a_step_of_its_own() {
        let mut s = with_reference();
        let start = placement(&s);
        s.place_reference(moved(&s, 4, 0));
        s.place_reference(moved(&s, 4, 0));
        assert_eq!(placement(&s).x, start.x + 8);
        s.undo();
        assert_eq!(placement(&s).x, start.x + 4);
        s.undo();
        assert_eq!(placement(&s), start);
    }

    #[test]
    fn an_unchanged_placement_records_nothing() {
        let mut s = with_reference();
        let current = placement(&s);
        let (revision, state) = (s.revision(), s.state_id());
        s.place_reference(current);
        s.begin_reference_gesture();
        s.place_reference(current);
        s.end_reference_gesture();
        assert_eq!(s.revision(), revision);
        assert_eq!(s.state_id(), state);
        s.undo();
        assert!(
            s.reference().is_none(),
            "the first undo took the import back"
        );
        assert!(!s.can_undo(), "no placement was recorded");
    }

    #[test]
    fn a_placement_outside_the_limits_is_ignored() {
        let mut s = with_reference();
        let start = placement(&s);
        let revision = s.revision();
        for bad in [
            Placement { width: 0, ..start },
            Placement {
                opacity: 101,
                ..start
            },
            Placement {
                x: i32::MAX,
                ..start
            },
        ] {
            s.place_reference(bad);
            s.begin_reference_gesture();
            s.place_reference(bad);
            s.end_reference_gesture();
        }
        assert_eq!(placement(&s), start);
        assert_eq!(s.revision(), revision);
    }

    #[test]
    fn toggling_the_reference_is_one_undo_step() {
        let mut s = with_reference();
        s.toggle_reference();
        assert!(!placement(&s).visible);
        s.toggle_reference();
        assert!(placement(&s).visible);
        s.toggle_reference();
        s.undo();
        assert!(placement(&s).visible);
        s.undo();
        assert!(!placement(&s).visible);
        s.undo();
        assert!(placement(&s).visible);
        assert_eq!(placement(&s).opacity, 50, "only the visibility changed");
        s.redo();
        assert!(!placement(&s).visible);
    }

    #[test]
    fn removing_the_reference_is_one_undo_step() {
        let mut s = with_reference();
        s.place_reference(moved(&s, 3, 3));
        let kept = s.reference().unwrap().clone();
        s.remove_reference();
        assert!(s.reference().is_none());
        s.undo();
        assert_eq!(
            s.reference(),
            Some(&kept),
            "the very same reference is back"
        );
        s.redo();
        assert!(s.reference().is_none());
    }

    #[test]
    fn the_commands_do_nothing_without_a_reference() {
        let mut s = session();
        let (revision, state) = (s.revision(), s.state_id());
        s.remove_reference();
        s.toggle_reference();
        s.place_reference(Placement {
            x: 1,
            y: 2,
            width: 3,
            opacity: 4,
            visible: true,
        });
        s.begin_reference_gesture();
        s.place_reference(Placement {
            x: 1,
            y: 2,
            width: 3,
            opacity: 4,
            visible: true,
        });
        s.end_reference_gesture();
        assert!(s.reference().is_none());
        assert_eq!((s.revision(), s.state_id()), (revision, state));
        assert!(!s.can_undo());
    }

    #[test]
    fn the_reference_tool_writes_no_cell() {
        let reference = Reference::fitted(picture(400, 200), 160, 160);
        let doc = drawing().with_reference(Some(reference)).unwrap();
        let mut s = Session::new(doc);
        let before = s.doc().clone();
        s.set_tool(Tool::Reference);
        s.pointer_down_by(Button::Left, 3, 3);
        assert_eq!(s.gesture_button(), None, "the press holds no button");
        s.pointer_drag(5, 4);
        s.pointer_up_by(Button::Left, 5, 4);
        assert_eq!(s.doc(), &before);
        assert!(!s.can_undo());
        assert_eq!(s.revision(), 0);
        // Nothing was left pressed: the pencil draws at once.
        s.tool = Tool::Pencil;
        s.pointer_down_by(Button::Left, 3, 3);
        s.pointer_up_by(Button::Left, 3, 3);
        assert!(s.can_undo());
    }

    #[test]
    fn nothing_previews_a_cell_under_the_reference_tool() {
        let s = session();
        assert_eq!(
            s.painted_preview(Tool::Reference, 0, 0, Reflection::Itself),
            None
        );
    }

    #[test]
    fn the_right_button_cannot_take_the_reference_tool() {
        let mut s = session();
        let right = s.right_tool();
        assert!(!s.set_right_tool(Tool::Reference));
        assert_eq!(s.right_tool(), right);
        let mut settings = s.tool_settings();
        settings.right_tool = Tool::Reference;
        s.adopt_tool_settings(settings);
        assert_eq!(s.right_tool(), right);
    }

    #[test]
    fn an_undo_during_a_reference_drag_ends_the_drag_first() {
        let mut s = with_reference();
        let start = placement(&s);
        s.begin_reference_gesture();
        s.place_reference(moved(&s, 10, 10));
        s.place_reference(moved(&s, 10, 10));
        assert!(s.can_undo());
        s.undo();
        assert!(!s.reference_gesture(), "the drag is over");
        assert_eq!(placement(&s), start, "its step is undone, as a whole");
        // The tool goes on without a drag: a placement is a step of its own, nothing panics.
        s.place_reference(moved(&s, 1, 1));
        s.end_reference_gesture();
        s.undo();
        assert_eq!(placement(&s), start);
        s.redo();
        assert_eq!(placement(&s).x, start.x + 1);
    }

    #[test]
    fn a_redo_during_a_reference_drag_ends_the_drag_first() {
        let mut s = with_reference();
        s.place_reference(moved(&s, 10, 10));
        let placed = placement(&s);
        s.undo();
        s.begin_reference_gesture();
        s.redo();
        assert!(!s.reference_gesture());
        assert_eq!(placement(&s), placed);
    }

    #[test]
    fn undoing_the_import_during_a_drag_that_placed_nothing_abandons_the_drag() {
        let mut s = with_reference();
        s.begin_reference_gesture();
        s.place_reference(placement(&s));
        s.undo();
        assert!(!s.reference_gesture());
        assert!(s.reference().is_none(), "the import is what was undone");
        // The drag's remaining events find no reference: they do nothing and do not panic.
        s.place_reference(Placement {
            x: 0,
            y: 0,
            width: 10,
            opacity: 50,
            visible: true,
        });
        s.end_reference_gesture();
        s.toggle_reference();
        s.remove_reference();
        assert!(s.reference().is_none());
        assert!(!s.can_undo());
    }

    #[test]
    fn a_one_step_command_inside_a_drag_ends_it() {
        let mut s = with_reference();
        let start = placement(&s);
        s.begin_reference_gesture();
        s.place_reference(moved(&s, 10, 0));
        s.toggle_reference();
        assert!(!s.reference_gesture(), "the drag is over");
        // What follows is no longer part of the drag: a step of its own.
        s.place_reference(moved(&s, 10, 0));
        s.end_reference_gesture();
        let end = placement(&s);
        assert_eq!((end.x, end.visible), (start.x + 20, false));
        s.undo();
        assert_eq!(
            (placement(&s).x, placement(&s).visible),
            (start.x + 10, false)
        );
        s.undo();
        assert_eq!(
            (placement(&s).x, placement(&s).visible),
            (start.x + 10, true)
        );
        s.undo();
        assert_eq!(placement(&s), start);
    }

    #[test]
    fn each_one_step_command_ends_a_reference_drag_and_keeps_its_step() {
        for name in ["toggle", "set", "remove"] {
            let mut s = with_reference();
            let start = placement(&s);
            s.begin_reference_gesture();
            s.place_reference(moved(&s, 10, 0));
            let dragged = placement(&s);
            match name {
                "toggle" => s.toggle_reference(),
                "set" => s.set_reference(picture(30, 90)),
                _ => s.remove_reference(),
            }
            assert!(!s.reference_gesture(), "{name}: the drag is over");
            // The rest of the drag finds no gesture: a placement now is a step of its own.
            s.end_reference_gesture();
            s.undo();
            assert_eq!(placement(&s), dragged, "{name}: the command was one step");
            s.undo();
            assert_eq!(placement(&s), start, "{name}: the drag was one step");
            s.undo();
            assert!(s.reference().is_none(), "{name}: then the import");
            assert!(!s.can_undo(), "{name}");
        }
    }

    /// The x and y of the reference's placement.
    fn at(s: &Session) -> (i32, i32) {
        (placement(s).x, placement(s).y)
    }

    #[test]
    fn a_centered_resize_moves_the_reference_with_the_cells_as_one_step() {
        let mut s = with_reference();
        s.pointer_down(0, 0);
        s.pointer_up(0, 0);
        let before = s.doc().clone();
        let start = at(&s);
        // 10 more columns and 4 more rows put the old cells 5 columns and 2 rows further: as many
        // cells of 8 by 16 pixels.
        assert_eq!(s.resize_canvas(30, 14, Anchor::CENTER), Ok(false));
        assert_eq!(at(&s), (start.0 + 5 * 8, start.1 + 2 * 16));
        let after = s.doc().clone();
        s.undo();
        assert_eq!(s.doc(), &before, "one undo gives cells and placement back");
        s.redo();
        assert_eq!(s.doc(), &after);
    }

    #[test]
    fn an_edge_anchored_resize_moves_the_reference_with_the_cells() {
        let edge = |h, v| Anchor { h, v };
        // (anchor, new size, shift in pixels)
        let table = [
            (edge(Align::End, Align::Start), (24, 10), (4 * 8, 0)),
            (edge(Align::End, Align::Start), (16, 10), (-4 * 8, 0)),
            (edge(Align::Start, Align::End), (20, 13), (0, 3 * 16)),
            (edge(Align::Start, Align::End), (20, 7), (0, -3 * 16)),
            (edge(Align::End, Align::End), (21, 12), (8, 2 * 16)),
        ];
        for (anchor, (cols, rows), (dx, dy)) in table {
            let mut s = with_reference();
            let (start, before) = (at(&s), s.doc().clone());
            s.resize_canvas(cols, rows, anchor).unwrap();
            assert_eq!(
                at(&s),
                (start.0 + dx, start.1 + dy),
                "{anchor:?} {cols}x{rows}"
            );
            s.undo();
            assert_eq!(s.doc(), &before, "{anchor:?} {cols}x{rows}: one undo");
        }
    }

    #[test]
    fn a_resize_that_keeps_the_cells_in_place_keeps_the_placement() {
        // The top-left corner stays, or a single column more leaves the center where it was.
        for (anchor, cols, rows) in [(Anchor::TOP_LEFT, 30, 14), (Anchor::CENTER, 21, 11)] {
            let mut s = with_reference();
            let start = placement(&s);
            s.resize_canvas(cols, rows, anchor).unwrap();
            assert_eq!(placement(&s), start, "{anchor:?}");
            assert_eq!((s.doc().cols(), s.doc().rows()), (cols, rows));
        }
        // Without a reference, a resize still has none.
        let mut s = session();
        s.resize_canvas(30, 14, Anchor::CENTER).unwrap();
        assert!(s.reference().is_none());
        s.undo();
        assert!(!s.can_undo(), "the resize alone was recorded");
    }

    #[test]
    fn a_reshape_moves_the_reference_by_the_cells_it_had_when_they_moved() {
        // The cells move while they are still 8 by 16; they become square afterwards.
        let mut s = with_reference();
        let (start, before) = (at(&s), s.doc().clone());
        s.reshape_canvas(30, 14, Anchor::CENTER, CellShape::Square)
            .unwrap();
        assert_eq!(at(&s), (start.0 + 5 * 8, start.1 + 2 * 16));
        s.undo();
        assert_eq!(
            s.doc(),
            &before,
            "one undo gives size, shape and placement back"
        );
        // Square cells of 16 by 16 move it by as many of them.
        let mut s = session();
        assert!(s.set_cell_shape(CellShape::Square));
        s.set_reference(picture(400, 200));
        let start = at(&s);
        s.reshape_canvas(30, 14, Anchor::CENTER, CellShape::Native)
            .unwrap();
        assert_eq!(at(&s), (start.0 + 5 * 16, start.1 + 2 * 16));
    }

    #[test]
    fn a_resize_moves_the_reference_by_the_drawings_own_cells_never_a_tried_font() {
        let mut s = with_reference();
        let start = at(&s);
        s.begin_font_trial();
        s.try_font(&Font::new(4, 4).unwrap()).unwrap();
        s.resize_canvas(30, 14, Anchor::CENTER).unwrap();
        assert_eq!(at(&s), (start.0 + 5 * 8, start.1 + 2 * 16));
    }

    #[test]
    fn a_moved_reference_stays_within_the_limits() {
        let mut s = with_reference();
        let far = Placement {
            x: MAX_REFERENCE_OFFSET - 8,
            y: -MAX_REFERENCE_OFFSET + 16,
            ..placement(&s)
        };
        s.place_reference(far);
        s.resize_canvas(30, 6, Anchor::CENTER).unwrap();
        assert_eq!(at(&s), (MAX_REFERENCE_OFFSET, -MAX_REFERENCE_OFFSET));
    }

    #[test]
    fn a_resize_ends_a_reference_drag_and_keeps_its_step() {
        let mut s = with_reference();
        let start = placement(&s);
        s.begin_reference_gesture();
        s.place_reference(moved(&s, 10, 0));
        let dragged = placement(&s);
        s.resize_canvas(30, 14, Anchor::CENTER).unwrap();
        assert!(!s.reference_gesture(), "the drag is over");
        s.undo();
        assert_eq!(placement(&s), dragged, "the resize was one step");
        s.undo();
        assert_eq!(placement(&s), start, "the drag was another");
    }

    #[test]
    fn cancelling_the_pointer_gesture_ends_a_reference_drag() {
        let mut s = with_reference();
        let start = placement(&s);
        s.begin_reference_gesture();
        s.place_reference(moved(&s, 10, 0));
        assert!(s.cancel_pointer_gesture(), "a drag was there to end");
        assert!(!s.reference_gesture());
        assert!(!s.cancel_pointer_gesture());
        s.undo();
        assert_eq!(
            placement(&s),
            start,
            "what was placed before it ended is one step"
        );
    }
}
