//! ROLE: the tools on a layer its motion poses at the current frame: a cell of the screen becomes
//! the cell of the drawing that shows there, and the tools that preview in screen cells refuse a
//! pose that is more than a move.
//! WHY: the drawing is edited as drawn (spec 4.4): the tools work in its cells, and only the
//! pointer goes through the inverse pose. On a move, every tool works and the interface shifts
//! its previews by the move; Line, Rectangle, Ellipse, Select and Text would preview in screen
//! cells what lands elsewhere on a turned or scaled layer, so they refuse it (plan R4b, gap 5).

use super::Session;
use crate::{Pose, Posing, Refused, Tool};

impl Session {
    /// The pose of the current layer at the current frame, its own: what Move layer changes.
    pub fn current_pose(&self) -> Pose {
        self.doc.pose(self.layer, self.frame)
    }

    /// The poses that bring the current layer to the screen at the current frame: its groups'
    /// and its own.
    pub fn current_posing(&self) -> Posing {
        self.doc.posing(self.layer, self.frame)
    }

    /// How far the interface shifts what the tools show (previews, selection, text cursor) from
    /// the drawing's cells to the screen's: the move of the current layer when its pose at the
    /// current frame is only a move, else none (the tools that preview refuse such a pose).
    pub fn shown_offset(&self) -> (i32, i32) {
        let posing = self.current_posing();
        if posing.is_translation() {
            posing.offset()
        } else {
            (0, 0)
        }
    }

    /// The cell of the current layer's drawing that cell (`x`, `y`) of the screen shows. A move
    /// takes any cell back, inside the canvas or not, as the tools take the cells of an unposed
    /// layer; under scale or rotation, `None` where the screen shows nothing of the drawing.
    pub fn source_cell(&self, x: i32, y: i32) -> Option<(i32, i32)> {
        let posing = self.current_posing();
        if posing.is_translation() {
            let offset = posing.offset();
            // The pointer is clamped after: saturate rather than wrap far in the margin.
            return Some((x.saturating_sub(offset.0), y.saturating_sub(offset.1)));
        }
        let geometry = self.doc.geometry();
        let (cols, rows) = (self.doc.cols(), self.doc.rows());
        let (sx, sy) = posing.source_cell(&geometry, cols, rows, x, y)?;
        // A cell of a canvas, which holds at most `MAX_CANVAS` cells a side.
        Some((sx as i32, sy as i32))
    }

    /// The cell of the drawing that `tool` works on for cell (`x`, `y`) of the screen. On a
    /// posed layer, the brush tools take nothing from the margin: what the canvas does not show
    /// is not painted, as on a layer that does not move. The shapes on a move keep any cell, so
    /// that a line runs to the edge.
    pub(super) fn tool_cell(&self, tool: Tool, x: i32, y: i32) -> Option<(i32, i32)> {
        // Move layer works in the cells of the screen, through no pose.
        if tool == Tool::MoveLayer {
            return Some((x, y));
        }
        let brush = matches!(
            tool,
            Tool::Pencil | Tool::Eraser | Tool::Fill | Tool::Picker
        );
        let on_canvas = (0..i64::from(self.doc.cols())).contains(&i64::from(x))
            && (0..i64::from(self.doc.rows())).contains(&i64::from(y));
        if brush && !on_canvas && !self.current_posing().is_identity() {
            return None;
        }
        self.source_cell(x, y)
    }

    /// Whether `tool` must refuse the current pose: a tool that previews or outlines in screen
    /// cells, on a layer turned or scaled at this frame. Every Select shape outlines.
    pub(super) fn refuses_pose(&self, tool: Tool) -> bool {
        let previews = match tool {
            Tool::Line
            | Tool::Rect
            | Tool::Ellipse
            | Tool::Gradient
            | Tool::Text
            | Tool::Select => true,
            Tool::Pencil
            | Tool::Eraser
            | Tool::Fill
            | Tool::Picker
            | Tool::Reference
            | Tool::MoveLayer => false,
        };
        previews && !self.current_posing().is_translation()
    }

    /// Whether a paste must refuse the current pose: it would float in screen cells over a layer
    /// turned or scaled at this frame. Notes the refusal.
    pub(super) fn paste_refuses_pose(&mut self) -> bool {
        let refuses = !self.current_posing().is_translation();
        if refuses {
            self.refuse(Refused::PosedLayer);
        }
        refuses
    }
}

#[cfg(test)]
mod tests {
    use super::super::Combine;
    use super::*;
    use crate::{Cell, Document, Font, GlyphId, Ink, Outline, Property, SelectShape, Value};

    const HASH: GlyphId = GlyphId(35);
    const A: GlyphId = GlyphId(65);

    fn session(cols: u32, rows: u32) -> Session {
        let mut font = Font::new(1, 1).unwrap();
        font.insert(HASH, Some('#'), vec![true]).unwrap();
        font.insert(A, Some('A'), vec![true]).unwrap();
        Session::new(Document::new(cols, rows, font).unwrap())
    }

    /// `s` with its first layer given `value` for `property`, constant.
    fn posed(mut s: Session, property: Property, value: Value) -> Session {
        let mut doc = s.doc().clone();
        assert!(doc.layer_mut(0).unwrap().motion.set(property, None, value));
        s = Session::new(doc);
        s
    }

    fn moved(cols: u32, rows: u32, by: (i32, i32)) -> Session {
        posed(session(cols, rows), Property::Position, Value::Point(by))
    }

    fn scaled(percent: i32) -> Session {
        posed(session(16, 16), Property::Scale, Value::Number(percent))
    }

    fn click(s: &mut Session, x: i32, y: i32) {
        s.pointer_down(x, y);
        s.pointer_up(x, y);
    }

    fn drag(s: &mut Session, from: (i32, i32), to: (i32, i32)) {
        s.pointer_down(from.0, from.1);
        s.pointer_drag(to.0, to.1);
        s.pointer_up(to.0, to.1);
    }

    /// A stroke through `points`, released at the last one.
    fn stroke(s: &mut Session, points: &[(i32, i32)]) {
        let (first, last) = (points[0], points[points.len() - 1]);
        s.pointer_down(first.0, first.1);
        for &(x, y) in &points[1..] {
            s.pointer_drag(x, y);
        }
        s.pointer_up(last.0, last.1);
    }

    fn glyph(s: &Session, x: i32, y: i32) -> Option<GlyphId> {
        s.doc().cel(0, 0)?.get(x, y)?.ink.map(|ink| ink.glyph)
    }

    /// The cells of the drawing that hold something.
    fn drawn(s: &Session) -> Vec<(i32, i32)> {
        let grid = s.doc().cel(0, 0).unwrap();
        let mut cells = Vec::new();
        for y in 0..grid.rows() as i32 {
            for x in 0..grid.cols() as i32 {
                if !grid.get(x, y).unwrap().is_empty() {
                    cells.push((x, y));
                }
            }
        }
        cells
    }

    fn shown(s: &Session, x: i32, y: i32) -> Option<GlyphId> {
        s.doc().flatten_cell(0, x, y)?.ink.map(|ink| ink.glyph)
    }

    #[test]
    fn pencil_on_a_moved_layer_writes_the_source_cell() {
        let mut s = moved(6, 4, (3, 1));
        click(&mut s, 4, 2);
        assert_eq!(drawn(&s), [(1, 1)]);
        assert_eq!(shown(&s, 4, 2), Some(HASH), "painted under the pointer");
        assert_eq!(s.source_cell(4, 2), Some((1, 1)));
        // A move takes back cells outside the canvas too, as the tools see them unposed.
        assert_eq!(s.source_cell(0, 0), Some((-3, -1)));
    }

    #[test]
    fn pencil_on_a_scaled_layer_shows_where_it_paints() {
        let mut s = scaled(200);
        click(&mut s, 11, 11);
        assert_eq!(drawn(&s), [(9, 9)]);
        // A cell of the drawing covers 2 by 2 cells of the screen, the clicked one among them.
        assert_eq!(shown(&s, 11, 11), Some(HASH));
        assert_eq!(shown(&s, 10, 10), Some(HASH));
        assert_eq!(shown(&s, 12, 12), None);
    }

    #[test]
    fn fill_picker_and_wand_read_the_source() {
        let mut s = scaled(200);
        // A 2 by 2 block of the drawing, at (8, 8), shown from (8, 8) to (11, 11).
        for (x, y) in [(8, 8), (11, 8), (8, 11), (11, 11)] {
            click(&mut s, x, y);
        }
        assert_eq!(drawn(&s), [(8, 8), (9, 8), (8, 9), (9, 9)]);
        s.tool = Tool::Picker;
        s.brush.glyph = Some(A);
        click(&mut s, 11, 10);
        assert_eq!(s.brush.glyph, Some(HASH), "the picker reads the drawing");
        s.brush.glyph = Some(A);
        s.tool = Tool::Fill;
        click(&mut s, 2, 2);
        assert_eq!(glyph(&s, 0, 0), Some(A), "the fill spreads in the drawing");
        assert_eq!(glyph(&s, 15, 15), Some(A));
        assert_eq!(glyph(&s, 8, 8), Some(HASH), "the block is untouched");
        assert_eq!(s.refused(), None);
    }

    #[test]
    fn the_wand_refuses_a_turned_layer() {
        let mut s = scaled(200);
        click(&mut s, 11, 11);
        s.tool = Tool::Select;
        s.set_select_shape(SelectShape::Wand);
        click(&mut s, 11, 11);
        assert_eq!(s.refused(), Some(Refused::PosedLayer));
        assert!(s.selection().is_none());
        // On a move, it takes the cells of the drawing under the pointer.
        let mut s = moved(6, 4, (2, 1));
        click(&mut s, 2, 1);
        s.tool = Tool::Select;
        s.set_select_shape(SelectShape::Wand);
        click(&mut s, 2, 1);
        let region = s.selection().cloned().expect("the wand selects");
        assert_eq!(
            region.bounds(),
            Outline {
                x: 0,
                y: 0,
                w: 1,
                h: 1
            }
        );
    }

    #[test]
    fn paste_refuses_a_turned_layer() {
        let mut s = posed(session(8, 8), Property::Rotation, Value::Number(90));
        s.tool = Tool::Pencil;
        click(&mut s, 3, 3);
        let mut doc = s.doc().clone();
        let source = s.source_cell(3, 3).unwrap();
        // The clipboard is filled on a straight layer, then the layer is turned.
        assert!(
            doc.layer_mut(0)
                .unwrap()
                .motion
                .set(Property::Rotation, None, Value::Number(0))
        );
        let mut straight = Session::new(doc);
        straight.select_region(crate::Region::rect(source.0, source.1, 1, 1).unwrap());
        straight.copy();
        let text = straight.clipboard_text().unwrap();
        let undo = s.can_undo();
        s.paste_system_text(&text, 1, 1);
        assert!(!s.has_floating_selection());
        assert_eq!(s.refused(), Some(Refused::PosedLayer));
        assert_eq!(s.can_undo(), undo);
        let revision = s.revision();
        s.select_region(crate::Region::rect(source.0, source.1, 1, 1).unwrap());
        s.copy();
        s.paste(1, 1);
        assert!(!s.has_floating_selection());
        assert_eq!(s.refused(), Some(Refused::PosedLayer));
        assert_eq!(s.revision(), revision);
    }

    #[test]
    fn brush_tools_write_nothing_past_the_edge_of_a_posed_layer() {
        // At 200 %, a stroke from the middle into the margin past the right edge.
        // The margin at (20, 8) would read (14, 8) of the drawing, which the canvas does not show.
        let mut s = scaled(200);
        stroke(&mut s, &[(14, 8), (15, 8), (20, 8)]);
        assert_eq!(drawn(&s), [(11, 8)], "(14, 8) and (15, 8) of the screen");
        // Moved by (3, 1): (8, 2), past the right edge of a 6 by 4 canvas, would read (5, 1).
        let mut s = moved(6, 4, (3, 1));
        stroke(&mut s, &[(4, 2), (5, 2), (8, 2)]);
        assert_eq!(
            drawn(&s),
            [(1, 1), (2, 1)],
            "(4, 2) and (5, 2) of the screen"
        );
        // A fill or a pick in the margin does nothing.
        s.tool = Tool::Fill;
        click(&mut s, 7, 2);
        assert_eq!(drawn(&s), [(1, 1), (2, 1)]);
        // A line on a move takes its ends anywhere, as on a layer that does not move: one
        // released in the margin runs on through the drawing.
        let mut s = moved(6, 4, (3, 1));
        s.tool = Tool::Line;
        drag(&mut s, (3, 1), (9, 1));
        assert_eq!(drawn(&s), [(0, 0), (1, 0), (2, 0), (3, 0), (4, 0), (5, 0)]);
    }

    #[test]
    fn a_click_outside_the_source_does_nothing() {
        // At half size, the corner of the screen shows nothing of the drawing.
        let mut s = scaled(50);
        assert_eq!(s.source_cell(0, 0), None);
        for tool in [Tool::Pencil, Tool::Eraser, Tool::Fill, Tool::Picker] {
            s.tool = tool;
            drag(&mut s, (0, 0), (1, 0));
            assert!(s.gesture_tool().is_none());
        }
        assert!(drawn(&s).is_empty());
        assert!(!s.can_undo());
        assert_eq!(s.revision(), 0);
        // A stroke that leaves the drawing waits, then joins where it comes back.
        s.tool = Tool::Pencil;
        s.pointer_down(8, 8);
        s.pointer_drag(0, 8);
        s.pointer_drag(8, 9);
        s.pointer_up(8, 9);
        assert_eq!(drawn(&s), [(9, 9), (9, 10), (9, 11)]);
    }

    #[test]
    fn shape_select_and_text_refuse_a_turned_layer() {
        let mut s = posed(session(8, 8), Property::Rotation, Value::Number(90));
        let refusing = [
            Tool::Line,
            Tool::Rect,
            Tool::Ellipse,
            Tool::Select,
            Tool::Text,
        ];
        for tool in refusing {
            s.tool = tool;
            s.pointer_down(2, 2);
            assert_eq!(s.refused(), Some(Refused::PosedLayer), "{tool:?}");
            assert!(s.gesture_tool().is_none(), "{tool:?}");
            s.pointer_drag(4, 4);
            s.pointer_up(4, 4);
        }
        assert!(s.selection().is_none());
        assert!(s.text_cursor().is_none());
        assert!(drawn(&s).is_empty());
        assert!(!s.can_undo());
        // The right button's shapes refuse too.
        s.set_right_tool(Tool::Rect);
        s.pointer_down_by(crate::Button::Right, 2, 2);
        assert!(s.gesture_tool().is_none());
        // A whole turn is no turn.
        let mut s = posed(session(8, 8), Property::Rotation, Value::Number(360));
        s.tool = Tool::Line;
        drag(&mut s, (0, 0), (2, 0));
        assert_eq!(drawn(&s), [(0, 0), (1, 0), (2, 0)]);
        assert_eq!(s.refused(), None);
    }

    #[test]
    fn shape_tools_work_on_a_translated_layer() {
        let mut s = moved(6, 4, (2, 1));
        s.tool = Tool::Line;
        s.pointer_down(2, 1);
        s.pointer_drag(4, 1);
        let preview: Vec<_> = s.preview().into_iter().map(|(cell, _)| cell).collect();
        assert_eq!(preview, [(0, 0), (1, 0), (2, 0)], "in the drawing's cells");
        s.pointer_up(4, 1);
        assert_eq!(drawn(&s), [(0, 0), (1, 0), (2, 0)]);
        assert_eq!(shown(&s, 2, 1), Some(HASH));
        s.tool = Tool::Rect;
        drag(&mut s, (2, 2), (3, 3));
        assert_eq!(
            drawn(&s),
            [(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (0, 2), (1, 2)]
        );
        s.tool = Tool::Ellipse;
        drag(&mut s, (5, 2), (5, 2));
        assert_eq!(glyph(&s, 3, 1), Some(HASH));
        s.tool = Tool::Select;
        drag(&mut s, (2, 1), (3, 2));
        assert_eq!(
            s.selection().map(|region| region.bounds()),
            Some(Outline {
                x: 0,
                y: 0,
                w: 2,
                h: 2
            })
        );
        s.tool = Tool::Text;
        click(&mut s, 3, 2);
        let cursor = s.text_cursor().unwrap();
        assert_eq!((cursor.x, cursor.y), (1, 1));
        assert_eq!(s.refused(), None);
    }

    #[test]
    fn a_selection_floating_over_a_moved_layer_shows_where_it_is() {
        let mut s = moved(6, 4, (2, 1));
        click(&mut s, 2, 1);
        s.tool = Tool::Select;
        s.set_combine(Combine::Replace);
        drag(&mut s, (2, 1), (2, 1));
        // Dragged one cell right, held: the cell floats at (1, 0) of the drawing, (3, 1) on screen.
        s.pointer_down(2, 1);
        s.pointer_drag(3, 1);
        assert!(s.has_floating_selection());
        let ink = |cell: Option<Cell>| cell.and_then(|cell| cell.ink).map(|ink: Ink| ink.glyph);
        assert_eq!(ink(s.selection_preview_at(3, 1)), Some(HASH));
        assert_eq!(
            s.selection_preview_at(2, 1),
            Some(Cell::EMPTY),
            "the cell it left is cleared where it was shown"
        );
        assert_eq!(s.selection_preview_at(1, 0), None);
        assert_eq!(s.selection_preview_at(0, 0), None);
    }
}
