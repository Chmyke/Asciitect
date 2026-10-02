use std::collections::BTreeMap;

use crate::{
    Cell, CellChange, ColorId, Dirty, Document, GlyphId, History, Ink, Op, Rgb, flood_cells,
    line_cells, rect_cells,
};

/// Pointer coordinates are clamped to this range so shapes stay bounded.
const POINTER_LIMIT: i32 = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Pencil,
    Eraser,
    Line,
    Rect,
    Fill,
    Picker,
    Select,
    Text,
}

/// What the painting tools write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Brush {
    pub glyph: Option<GlyphId>,
    pub fg: ColorId,
    pub bg: Option<ColorId>,
}

impl Brush {
    pub fn cell(self) -> Cell {
        Cell {
            ink: self.glyph.map(|glyph| Ink { glyph, fg: self.fg }),
            bg: self.bg,
        }
    }
}

struct Drag {
    start: (i32, i32),
    last: (i32, i32),
}

/// An editing session: a document, its undo history and the tool state.
/// The interface only forwards gestures here; every rule lives on this side.
pub struct Session {
    doc: Document,
    history: History,
    pub tool: Tool,
    pub brush: Brush,
    layer: usize,
    frame: usize,
    drag: Option<Drag>,
    revision: u64,
}

fn clamp(x: i32, y: i32) -> (i32, i32) {
    (
        x.clamp(-POINTER_LIMIT, POINTER_LIMIT),
        y.clamp(-POINTER_LIMIT, POINTER_LIMIT),
    )
}

impl Session {
    pub fn new(mut doc: Document) -> Self {
        let fg = match doc.palette.len() {
            0 => doc.palette.push(Rgb::new(255, 255, 255)),
            count => ColorId(count as u32 - 1),
        };
        let glyph = doc
            .font
            .by_char('#')
            .or_else(|| doc.font.glyphs().first().map(|g| g.id()));
        Self {
            doc,
            history: History::new(),
            tool: Tool::Pencil,
            brush: Brush {
                glyph,
                fg,
                bg: None,
            },
            layer: 0,
            frame: 0,
            drag: None,
            revision: 0,
        }
    }

    pub fn doc(&self) -> &Document {
        &self.doc
    }

    pub fn into_document(self) -> Document {
        self.doc
    }

    /// Grows by one each time the document changes.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn layer(&self) -> usize {
        self.layer
    }

    pub fn frame(&self) -> usize {
        self.frame
    }

    pub fn set_layer(&mut self, layer: usize) -> bool {
        let valid = layer < self.doc.layers().len();
        if valid {
            self.layer = layer;
        }
        valid
    }

    pub fn set_frame(&mut self, frame: usize) -> bool {
        let valid = frame < self.doc.frames().len();
        if valid {
            self.frame = frame;
        }
        valid
    }

    pub fn pointer_down(&mut self, x: i32, y: i32) {
        let point = clamp(x, y);
        self.drag = Some(Drag {
            start: point,
            last: point,
        });
        match self.tool {
            Tool::Pencil => {
                self.history.begin_group();
                self.paint(&[point], self.brush.cell());
            }
            Tool::Eraser => {
                self.history.begin_group();
                self.paint(&[point], Cell::EMPTY);
            }
            Tool::Fill => self.fill(point),
            Tool::Picker => self.pick(point),
            Tool::Line | Tool::Rect | Tool::Select | Tool::Text => {}
        }
    }

    pub fn pointer_drag(&mut self, x: i32, y: i32) {
        let point = clamp(x, y);
        let Some(drag) = self.drag.as_mut() else {
            return;
        };
        let previous = std::mem::replace(&mut drag.last, point);
        match self.tool {
            Tool::Pencil => self.paint(&line_cells(previous, point), self.brush.cell()),
            Tool::Eraser => self.paint(&line_cells(previous, point), Cell::EMPTY),
            _ => {}
        }
    }

    pub fn pointer_up(&mut self, x: i32, y: i32) {
        let point = clamp(x, y);
        let Some(drag) = self.drag.take() else {
            return;
        };
        match self.tool {
            Tool::Pencil | Tool::Eraser => self.history.end_group(),
            Tool::Line => self.paint(&line_cells(drag.start, point), self.brush.cell()),
            Tool::Rect => self.paint(&rect_cells(drag.start, point), self.brush.cell()),
            _ => {}
        }
    }

    /// Cells the line or rectangle being dragged would paint on release.
    pub fn preview(&self) -> Vec<(i32, i32)> {
        match (&self.drag, self.tool) {
            (Some(drag), Tool::Line) => line_cells(drag.start, drag.last),
            (Some(drag), Tool::Rect) => rect_cells(drag.start, drag.last),
            _ => Vec::new(),
        }
    }

    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    pub fn undo(&mut self) {
        if self.history.undo(&mut self.doc) != Dirty::None {
            self.revision += 1;
        }
    }

    pub fn redo(&mut self) {
        if self.history.redo(&mut self.doc) != Dirty::None {
            self.revision += 1;
        }
    }

    /// Returns the palette entry for a color, adding it if needed.
    /// Growing the palette is not an undo step: an unused entry is harmless.
    pub fn add_color(&mut self, rgb: Rgb) -> ColorId {
        let before = self.doc.palette.len();
        let id = self.doc.palette.find_or_push(rgb);
        if self.doc.palette.len() != before {
            self.revision += 1;
        }
        id
    }

    /// Recolors every cell that refers to `id`.
    pub fn set_palette_color(&mut self, id: ColorId, rgb: Rgb) {
        self.commit(&Op::SetPaletteColor { id, rgb });
    }

    fn locked(&self) -> bool {
        self.doc.layers()[self.layer].locked
    }

    fn commit(&mut self, op: &Op) {
        if let Ok(dirty) = self.history.apply(&mut self.doc, op)
            && dirty != Dirty::None
        {
            self.revision += 1;
        }
    }

    /// Writes cells on the current layer and frame as one edit.
    /// Out-of-canvas positions are dropped; a later change to the same cell wins.
    fn write(&mut self, changes: impl IntoIterator<Item = (i32, i32, Cell)>) {
        if self.locked() {
            return;
        }
        let Some(grid) = self.doc.cel(self.layer, self.frame) else {
            return;
        };
        let mut merged: BTreeMap<(u32, u32), Cell> = BTreeMap::new();
        for (x, y, cell) in changes {
            if grid.in_bounds(x, y) {
                merged.insert((y as u32, x as u32), cell);
            }
        }
        let changes: Vec<CellChange> = merged
            .into_iter()
            .filter(|&((y, x), cell)| grid.get(x as i32, y as i32) != Some(cell))
            .map(|((y, x), cell)| CellChange { x, y, cell })
            .collect();
        if changes.is_empty() {
            return;
        }
        self.commit(&Op::SetCells {
            layer: self.layer,
            frame: self.frame,
            changes,
        });
    }

    fn paint(&mut self, points: &[(i32, i32)], cell: Cell) {
        self.write(points.iter().map(|&(x, y)| (x, y, cell)));
    }

    fn fill(&mut self, point: (i32, i32)) {
        let Some(grid) = self.doc.cel(self.layer, self.frame) else {
            return;
        };
        let region = flood_cells(grid, point);
        self.paint(&region, self.brush.cell());
    }

    fn pick(&mut self, point: (i32, i32)) {
        let cell = self
            .doc
            .cel(self.layer, self.frame)
            .and_then(|grid| grid.get(point.0, point.1));
        let Some(cell) = cell.filter(|cell| !cell.is_empty()) else {
            return;
        };
        if let Some(ink) = cell.ink {
            self.brush.glyph = Some(ink.glyph);
            self.brush.fg = ink.fg;
        } else {
            self.brush.glyph = None;
        }
        self.brush.bg = cell.bg;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Font;

    fn document() -> Document {
        let mut font = Font::new(1, 1).unwrap();
        font.insert(GlyphId(35), Some('#'), vec![true]).unwrap();
        font.insert(GlyphId(65), Some('A'), vec![true]).unwrap();
        Document::new(6, 4, font).unwrap()
    }

    fn session() -> Session {
        Session::new(document())
    }

    fn at(session: &Session, x: i32, y: i32) -> Cell {
        session.doc().cel(0, 0).unwrap().get(x, y).unwrap()
    }

    fn click(session: &mut Session, x: i32, y: i32) {
        session.pointer_down(x, y);
        session.pointer_up(x, y);
    }

    fn drag(session: &mut Session, from: (i32, i32), to: (i32, i32)) {
        session.pointer_down(from.0, from.1);
        session.pointer_drag(to.0, to.1);
        session.pointer_up(to.0, to.1);
    }

    fn painted(session: &Session) -> usize {
        session
            .doc()
            .cel(0, 0)
            .unwrap()
            .cells()
            .iter()
            .filter(|c| !c.is_empty())
            .count()
    }

    #[test]
    fn the_initial_brush_is_usable() {
        let s = session();
        assert_eq!(s.brush.glyph, Some(GlyphId(35)));
        assert_eq!(s.brush.fg, ColorId(15));
        assert_eq!(s.brush.bg, None);
        assert_eq!(s.tool, Tool::Pencil);
    }

    #[test]
    fn pencil_paints_the_brush_cell() {
        let mut s = session();
        s.brush.bg = Some(ColorId(1));
        click(&mut s, 2, 1);
        let expected = Cell {
            ink: Some(Ink {
                glyph: GlyphId(35),
                fg: ColorId(15),
            }),
            bg: Some(ColorId(1)),
        };
        assert_eq!(at(&s, 2, 1), expected);
        assert_eq!(s.revision(), 1);
    }

    #[test]
    fn a_pencil_stroke_has_no_gaps_and_undoes_as_one_step() {
        let mut s = session();
        drag(&mut s, (0, 0), (5, 0));
        assert_eq!(painted(&s), 6);
        s.undo();
        assert_eq!(painted(&s), 0);
        assert!(!s.can_undo());
        s.redo();
        assert_eq!(painted(&s), 6);
    }

    #[test]
    fn eraser_clears_cells() {
        let mut s = session();
        drag(&mut s, (0, 0), (5, 0));
        s.tool = Tool::Eraser;
        drag(&mut s, (1, 0), (2, 0));
        assert_eq!(painted(&s), 4);
        assert!(at(&s, 1, 0).is_empty());
    }

    #[test]
    fn line_previews_while_dragging_and_commits_on_release() {
        let mut s = session();
        s.tool = Tool::Line;
        s.pointer_down(0, 0);
        s.pointer_drag(3, 3);
        assert_eq!(s.preview(), vec![(0, 0), (1, 1), (2, 2), (3, 3)]);
        assert_eq!(painted(&s), 0, "nothing is written before release");
        s.pointer_up(3, 3);
        assert_eq!(painted(&s), 4);
        assert!(s.preview().is_empty());
        s.undo();
        assert_eq!(painted(&s), 0);
    }

    #[test]
    fn rect_draws_an_outline() {
        let mut s = session();
        s.tool = Tool::Rect;
        drag(&mut s, (1, 0), (4, 3));
        assert_eq!(painted(&s), 12);
        assert!(at(&s, 2, 1).is_empty());
    }

    #[test]
    fn fill_replaces_the_connected_region() {
        let mut s = session();
        s.tool = Tool::Rect;
        drag(&mut s, (0, 0), (3, 3));
        s.tool = Tool::Fill;
        s.brush.glyph = Some(GlyphId(65));
        click(&mut s, 1, 1);
        assert_eq!(at(&s, 1, 1).ink.unwrap().glyph, GlyphId(65));
        assert_eq!(at(&s, 2, 2).ink.unwrap().glyph, GlyphId(65));
        assert_eq!(
            at(&s, 0, 0).ink.unwrap().glyph,
            GlyphId(35),
            "the outline is untouched"
        );
        assert!(at(&s, 5, 0).is_empty(), "outside the outline is untouched");
    }

    #[test]
    fn picker_loads_the_brush_from_a_cell() {
        let mut s = session();
        s.brush = Brush {
            glyph: Some(GlyphId(65)),
            fg: ColorId(4),
            bg: Some(ColorId(2)),
        };
        click(&mut s, 0, 0);
        s.brush = Brush {
            glyph: Some(GlyphId(35)),
            fg: ColorId(15),
            bg: None,
        };
        s.tool = Tool::Picker;
        click(&mut s, 3, 3);
        assert_eq!(
            s.brush.glyph,
            Some(GlyphId(35)),
            "an empty cell leaves the brush alone"
        );
        click(&mut s, 0, 0);
        assert_eq!(
            s.brush,
            Brush {
                glyph: Some(GlyphId(65)),
                fg: ColorId(4),
                bg: Some(ColorId(2))
            }
        );
    }

    #[test]
    fn a_locked_layer_ignores_painting() {
        let mut doc = document();
        doc.layer_mut(0).unwrap().locked = true;
        let mut s = Session::new(doc);
        drag(&mut s, (0, 0), (5, 0));
        s.tool = Tool::Fill;
        click(&mut s, 0, 0);
        assert_eq!(painted(&s), 0);
        assert_eq!(s.revision(), 0);
        assert!(!s.can_undo());
    }

    #[test]
    fn gestures_outside_the_canvas_are_clipped() {
        let mut s = session();
        drag(&mut s, (-3, 1), (9, 1));
        assert_eq!(painted(&s), 6);
        s.tool = Tool::Line;
        drag(&mut s, (i32::MIN, i32::MIN), (i32::MAX, i32::MAX));
        s.tool = Tool::Rect;
        drag(&mut s, (-100, -100), (100, 100));
        s.tool = Tool::Fill;
        click(&mut s, -1, -1);
        s.tool = Tool::Picker;
        click(&mut s, 99, 99);
        s.pointer_drag(1, 1);
        s.pointer_up(1, 1);
    }

    #[test]
    fn an_invalid_brush_paints_nothing() {
        let mut s = session();
        s.brush.glyph = Some(GlyphId(999));
        click(&mut s, 0, 0);
        assert_eq!(painted(&s), 0);
        assert_eq!(s.revision(), 0);
    }

    #[test]
    fn palette_edits_are_undoable_and_added_colors_are_reused() {
        let mut s = session();
        let id = s.add_color(Rgb::new(1, 2, 3));
        assert_eq!(id, ColorId(16));
        assert_eq!(s.add_color(Rgb::new(1, 2, 3)), id);
        s.set_palette_color(id, Rgb::new(9, 9, 9));
        assert_eq!(s.doc().palette.get(id), Some(Rgb::new(9, 9, 9)));
        s.undo();
        assert_eq!(s.doc().palette.get(id), Some(Rgb::new(1, 2, 3)));
    }

    #[test]
    fn layer_and_frame_selection_is_validated() {
        let mut doc = document();
        doc.add_layer("Top");
        let mut s = Session::new(doc);
        assert!(s.set_layer(1));
        assert!(!s.set_layer(2));
        assert!(!s.set_frame(1));
        assert_eq!((s.layer(), s.frame()), (1, 0));
        click(&mut s, 0, 0);
        assert!(s.doc().cel(0, 0).unwrap().get(0, 0).unwrap().is_empty());
        assert!(!s.doc().cel(1, 0).unwrap().get(0, 0).unwrap().is_empty());
    }
}
