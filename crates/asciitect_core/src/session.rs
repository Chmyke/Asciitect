mod colors;
mod resize;

pub use colors::Well;

use std::collections::BTreeMap;

use crate::{
    Cell, CellChange, CellRect, ColorId, Dirty, Document, GlyphId, History, Ink, Op, Rgb,
    flood_cells, line_cells, rect_cells,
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
    /// The tool the gesture started with: a tool change mid-gesture must not re-route it.
    tool: Tool,
    start: (i32, i32),
    last: (i32, i32),
    /// The drag started inside the selection and moves it.
    moving: bool,
}

struct Clip {
    w: u32,
    h: u32,
    cells: Vec<Cell>,
}

/// Where the next typed character goes. `home_x` is the column a new line returns to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextCursor {
    pub x: i32,
    pub y: i32,
    home_x: i32,
}

/// A rectangle of cells that may reach past the canvas, e.g. a selection being moved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outline {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

impl From<CellRect> for Outline {
    fn from(rect: CellRect) -> Self {
        Self {
            x: rect.x as i32,
            y: rect.y as i32,
            w: rect.w,
            h: rect.h,
        }
    }
}

fn rect_points(rect: CellRect) -> impl Iterator<Item = (i32, i32)> {
    (rect.y..rect.y + rect.h)
        .flat_map(move |y| (rect.x..rect.x + rect.w).map(move |x| (x as i32, y as i32)))
}

fn rect_contains(rect: CellRect, point: (i32, i32)) -> bool {
    let (x, y) = (i64::from(point.0), i64::from(point.1));
    let (left, top) = (i64::from(rect.x), i64::from(rect.y));
    x >= left && x < left + i64::from(rect.w) && y >= top && y < top + i64::from(rect.h)
}

/// An editing session: a document, its undo history and the tool state.
/// The interface only forwards gestures here; every rule lives on this side.
pub struct Session {
    doc: Document,
    history: History,
    pub tool: Tool,
    /// Colors written here directly lose to a pending free color: use `set_brush_color`.
    pub brush: Brush,
    /// Colors chosen for the brush that are not in the palette yet.
    free_fg: Option<Rgb>,
    free_bg: Option<Rgb>,
    palette_edit: Option<colors::PaletteEdit>,
    layer: usize,
    frame: usize,
    drag: Option<Drag>,
    selection: Option<CellRect>,
    clipboard: Option<Clip>,
    text_cursor: Option<TextCursor>,
    revision: u64,
    /// What changed since the interface last asked.
    dirty: Dirty,
}

fn clamp(x: i32, y: i32) -> (i32, i32) {
    (
        x.clamp(-POINTER_LIMIT, POINTER_LIMIT),
        y.clamp(-POINTER_LIMIT, POINTER_LIMIT),
    )
}

impl Session {
    pub fn new(mut doc: Document) -> Self {
        let white = Rgb::new(255, 255, 255);
        let fg = match doc.palette.find(white) {
            Some(id) => id,
            None if doc.palette.is_empty() => doc.palette.push(white),
            None => ColorId(doc.palette.len() as u32 - 1),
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
            free_fg: None,
            free_bg: None,
            palette_edit: None,
            layer: 0,
            frame: 0,
            drag: None,
            selection: None,
            clipboard: None,
            text_cursor: None,
            revision: 0,
            dirty: Dirty::All,
        }
    }

    pub fn doc(&self) -> &Document {
        &self.doc
    }

    pub fn into_document(mut self) -> Document {
        self.finish_palette_edit();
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
        if valid && frame != self.frame {
            self.frame = frame;
            self.dirty = Dirty::All;
        }
        valid
    }

    pub fn pointer_down(&mut self, x: i32, y: i32) {
        self.finish_palette_edit();
        let point = clamp(x, y);
        // A previous gesture whose release was lost must not keep its history group open.
        if self.drag.take().is_some() {
            self.history.end_group();
        }
        let moving = self.tool == Tool::Select
            && self
                .selection
                .is_some_and(|rect| rect_contains(rect, point));
        self.drag = Some(Drag {
            tool: self.tool,
            start: point,
            last: point,
            moving,
        });
        match self.tool {
            Tool::Pencil => {
                self.history.begin_group();
                let cell = self.brush_cell();
                self.paint(&[point], cell);
            }
            Tool::Eraser => {
                self.history.begin_group();
                self.paint(&[point], Cell::EMPTY);
            }
            Tool::Fill => self.fill(point),
            Tool::Picker => self.pick(point),
            Tool::Select => {
                if !moving {
                    self.selection = None;
                }
            }
            Tool::Text => {
                let inside = self
                    .doc
                    .cel(self.layer, self.frame)
                    .is_some_and(|grid| grid.in_bounds(point.0, point.1));
                self.text_cursor = inside.then_some(TextCursor {
                    x: point.0,
                    y: point.1,
                    home_x: point.0,
                });
            }
            Tool::Line | Tool::Rect => {}
        }
    }

    pub fn pointer_drag(&mut self, x: i32, y: i32) {
        let point = clamp(x, y);
        let Some(drag) = self.drag.as_mut() else {
            return;
        };
        let previous = std::mem::replace(&mut drag.last, point);
        match drag.tool {
            Tool::Pencil => {
                let cell = self.brush_cell();
                self.paint(&line_cells(previous, point), cell);
            }
            Tool::Eraser => self.paint(&line_cells(previous, point), Cell::EMPTY),
            _ => {}
        }
    }

    pub fn pointer_up(&mut self, x: i32, y: i32) {
        let point = clamp(x, y);
        let Some(drag) = self.drag.take() else {
            return;
        };
        match drag.tool {
            Tool::Pencil | Tool::Eraser => self.history.end_group(),
            Tool::Line => {
                let cell = self.brush_cell();
                self.paint(&line_cells(drag.start, point), cell);
            }
            Tool::Rect => {
                let cell = self.brush_cell();
                self.paint(&rect_cells(drag.start, point), cell);
            }
            Tool::Select => {
                if drag.moving {
                    self.move_selection(point.0 - drag.start.0, point.1 - drag.start.1);
                } else {
                    self.selection = self.clip_rect(drag.start, point);
                }
            }
            _ => {}
        }
    }

    /// Cells the line or rectangle being dragged would paint on release.
    pub fn preview(&self) -> Vec<(i32, i32)> {
        match self.drag.as_ref().map(|drag| (drag, drag.tool)) {
            Some((drag, Tool::Line)) => line_cells(drag.start, drag.last),
            Some((drag, Tool::Rect)) => rect_cells(drag.start, drag.last),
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
        self.finish_palette_edit();
        let size = (self.doc.cols(), self.doc.rows());
        let dirty = self.history.undo(&mut self.doc);
        self.changed(dirty);
        self.forget_if_resized(size);
    }

    pub fn redo(&mut self) {
        self.finish_palette_edit();
        let size = (self.doc.cols(), self.doc.rows());
        let dirty = self.history.redo(&mut self.doc);
        self.changed(dirty);
        self.forget_if_resized(size);
    }

    /// The part of the canvas changed since the last call: what the interface must redraw.
    pub fn take_dirty(&mut self) -> Dirty {
        std::mem::replace(&mut self.dirty, Dirty::None)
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

    pub fn selection(&self) -> Option<CellRect> {
        self.selection
    }

    pub fn select_all(&mut self) {
        self.selection = Some(CellRect {
            x: 0,
            y: 0,
            w: self.doc.cols(),
            h: self.doc.rows(),
        });
    }

    pub fn clear_selection(&mut self) {
        self.selection = None;
    }

    /// The selection as it should be drawn right now: the rectangle being dragged out,
    /// the selection following the pointer while it moves, or the selection at rest.
    pub fn selection_outline(&self) -> Option<Outline> {
        match &self.drag {
            Some(drag) if drag.tool == Tool::Select && drag.moving => {
                let rect = self.selection?;
                Some(Outline {
                    x: rect.x as i32 + (drag.last.0 - drag.start.0),
                    y: rect.y as i32 + (drag.last.1 - drag.start.1),
                    w: rect.w,
                    h: rect.h,
                })
            }
            Some(drag) if drag.tool == Tool::Select => {
                self.clip_rect(drag.start, drag.last).map(Outline::from)
            }
            _ => self.selection.map(Outline::from),
        }
    }

    pub fn copy(&mut self) {
        let (Some(rect), Some(grid)) = (self.selection, self.doc.cel(self.layer, self.frame))
        else {
            return;
        };
        let cells = rect_points(rect)
            .map(|(x, y)| grid.get(x, y).unwrap_or(Cell::EMPTY))
            .collect();
        self.clipboard = Some(Clip {
            w: rect.w,
            h: rect.h,
            cells,
        });
    }

    /// The clipboard as text, one line per row. A cell shows its glyph's character, a space
    /// when it has no ink and `?` when its glyph has no character; `None` when it is empty.
    pub fn clipboard_text(&self) -> Option<String> {
        let clip = self.clipboard.as_ref()?;
        let rows: Vec<String> = clip
            .cells
            .chunks((clip.w as usize).max(1))
            .map(|row| {
                row.iter()
                    .map(|cell| match cell.ink {
                        None => ' ',
                        Some(ink) => self
                            .doc
                            .font
                            .get(ink.glyph)
                            .and_then(|glyph| glyph.ch())
                            .unwrap_or('?'),
                    })
                    .collect()
            })
            .collect();
        Some(rows.join("\n"))
    }

    pub fn cut(&mut self) {
        self.copy();
        self.delete_selection();
    }

    pub fn delete_selection(&mut self) {
        let Some(rect) = self.selection else {
            return;
        };
        self.write(rect_points(rect).map(|(x, y)| (x, y, Cell::EMPTY)));
    }

    /// Pastes the clipboard with its top-left corner at `(x, y)`.
    /// Empty clipboard cells leave the canvas untouched.
    pub fn paste(&mut self, x: i32, y: i32) {
        let Some(clip) = self.clipboard.take() else {
            return;
        };
        let (x, y) = clamp(x, y);
        let changes: Vec<(i32, i32, Cell)> = clip
            .cells
            .iter()
            .enumerate()
            .filter(|(_, cell)| !cell.is_empty())
            .map(|(index, &cell)| {
                let (column, row) = (index as u32 % clip.w, index as u32 / clip.w);
                (x + column as i32, y + row as i32, cell)
            })
            .collect();
        self.write(changes);
        self.selection = self.clip_rect((x, y), (x + clip.w as i32 - 1, y + clip.h as i32 - 1));
        self.clipboard = Some(clip);
    }

    /// Moves the selected cells; what they leave behind becomes empty.
    pub fn move_selection(&mut self, dx: i32, dy: i32) {
        if self.locked() || (dx == 0 && dy == 0) {
            return;
        }
        let (Some(rect), Some(grid)) = (self.selection, self.doc.cel(self.layer, self.frame))
        else {
            return;
        };
        let (dx, dy) = clamp(dx, dy);
        let mut changes = Vec::new();
        let mut moved = Vec::new();
        for (x, y) in rect_points(rect) {
            changes.push((x, y, Cell::EMPTY));
            let cell = grid.get(x, y).unwrap_or(Cell::EMPTY);
            if !cell.is_empty() {
                moved.push((x + dx, y + dy, cell));
            }
        }
        // Moved cells come last so they win over the cleared source cells.
        changes.extend(moved);
        self.write(changes);
        let (x, y) = (rect.x as i32 + dx, rect.y as i32 + dy);
        self.selection = self.clip_rect((x, y), (x + rect.w as i32 - 1, y + rect.h as i32 - 1));
    }

    pub fn text_cursor(&self) -> Option<TextCursor> {
        self.text_cursor
    }

    /// True when typed characters go to the canvas rather than to shortcuts.
    pub fn accepts_text(&self) -> bool {
        self.tool == Tool::Text && self.text_cursor.is_some()
    }

    /// Stops text entry: the cursor goes away until the next click with the text tool.
    pub fn end_text(&mut self) {
        self.text_cursor = None;
    }

    /// Writes the glyph standing for `ch` at the cursor and advances.
    /// Characters the font does not have are skipped.
    pub fn type_char(&mut self, ch: char) {
        let Some(cursor) = self.text_cursor else {
            return;
        };
        let Some(glyph) = self.doc.font.by_char(ch) else {
            return;
        };
        self.resolve_free_colors(true);
        let cell = Cell {
            ink: Some(Ink {
                glyph,
                fg: self.brush.fg,
            }),
            bg: self.brush.bg,
        };
        self.write([(cursor.x, cursor.y, cell)]);
        self.text_cursor = Some(TextCursor {
            x: cursor.x.saturating_add(1),
            ..cursor
        });
    }

    pub fn text_newline(&mut self) {
        if let Some(cursor) = self.text_cursor.as_mut() {
            cursor.x = cursor.home_x;
            cursor.y = cursor.y.saturating_add(1);
        }
    }

    pub fn text_backspace(&mut self) {
        let Some(cursor) = self.text_cursor else {
            return;
        };
        if cursor.x <= cursor.home_x {
            return;
        }
        let cursor = TextCursor {
            x: cursor.x - 1,
            ..cursor
        };
        self.write([(cursor.x, cursor.y, Cell::EMPTY)]);
        self.text_cursor = Some(cursor);
    }

    /// The rectangle spanned by two corners, clipped to the canvas.
    fn clip_rect(&self, a: (i32, i32), b: (i32, i32)) -> Option<CellRect> {
        let left = a.0.min(b.0).max(0);
        let top = a.1.min(b.1).max(0);
        let right = a.0.max(b.0).min(self.doc.cols() as i32 - 1);
        let bottom = a.1.max(b.1).min(self.doc.rows() as i32 - 1);
        (left <= right && top <= bottom).then(|| CellRect {
            x: left as u32,
            y: top as u32,
            w: (right - left + 1) as u32,
            h: (bottom - top + 1) as u32,
        })
    }

    fn locked(&self) -> bool {
        self.doc.layers()[self.layer].locked
    }

    fn commit(&mut self, op: &Op) {
        if let Ok(dirty) = self.history.apply(&mut self.doc, op) {
            self.changed(dirty);
        }
    }

    fn changed(&mut self, dirty: Dirty) {
        if dirty != Dirty::None {
            self.revision += 1;
            self.dirty = self.dirty.union(dirty);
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
        let cell = self.brush_cell();
        self.paint(&region, cell);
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
        self.free_fg = None;
        self.free_bg = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Font, Palette};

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
        assert_eq!(
            s.doc().palette.get(s.brush.fg),
            Some(Rgb::new(255, 255, 255))
        );
        assert_eq!(s.brush.bg, None);
        assert_eq!(s.tool, Tool::Pencil);
    }

    #[test]
    fn without_white_the_brush_takes_the_last_color() {
        let mut doc = document();
        doc.palette = Palette::from_colors(vec![Rgb::new(1, 2, 3), Rgb::new(4, 5, 6)]);
        assert_eq!(Session::new(doc).brush.fg, ColorId(1));
    }

    #[test]
    fn pencil_paints_the_brush_cell() {
        let mut s = session();
        s.brush.bg = Some(ColorId(1));
        click(&mut s, 2, 1);
        let expected = Cell {
            ink: Some(Ink {
                glyph: GlyphId(35),
                fg: s.brush.fg,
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
        let revision = s.revision();
        s.tool = Tool::Line;
        // The clamped diagonal crosses the canvas on y = x: (0,0) to (3,3),
        // of which (1,1) was already painted by the first stroke.
        drag(&mut s, (i32::MIN, i32::MIN), (i32::MAX, i32::MAX));
        let after_line = painted(&s);
        assert_eq!(after_line, 9);
        assert!(
            s.revision() > revision,
            "the line painted inside the canvas"
        );
        let revision = s.revision();
        s.tool = Tool::Rect;
        drag(&mut s, (-100, -100), (100, 100));
        assert_eq!(
            painted(&s),
            after_line,
            "the outline lies outside the canvas"
        );
        assert_eq!(s.revision(), revision, "nothing was painted");
        s.tool = Tool::Fill;
        click(&mut s, -1, -1);
        assert_eq!(painted(&s), after_line);
        assert_eq!(
            s.revision(),
            revision,
            "a fill outside the canvas does nothing"
        );
        s.tool = Tool::Picker;
        click(&mut s, 99, 99);
        assert_eq!(
            s.revision(),
            revision,
            "picking outside the canvas does nothing"
        );
        s.pointer_drag(1, 1);
        s.pointer_up(1, 1);
        assert_eq!(painted(&s), after_line);
        assert_eq!(s.revision(), revision, "a stray release does nothing");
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
        assert_eq!(id, ColorId(64));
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

    fn put(session: &mut Session, x: i32, y: i32, glyph: u32) {
        session.tool = Tool::Pencil;
        session.brush.glyph = Some(GlyphId(glyph));
        click(session, x, y);
    }

    fn glyph_at(session: &Session, x: i32, y: i32) -> Option<u32> {
        at(session, x, y).ink.map(|ink| ink.glyph.0)
    }

    fn select(session: &mut Session, from: (i32, i32), to: (i32, i32)) {
        session.tool = Tool::Select;
        drag(session, from, to);
    }

    #[test]
    fn select_drag_gives_a_normalized_clipped_rect() {
        let mut s = session();
        select(&mut s, (4, 3), (1, 1));
        assert_eq!(
            s.selection(),
            Some(CellRect {
                x: 1,
                y: 1,
                w: 4,
                h: 3
            })
        );
        select(&mut s, (5, 0), (20, 20));
        assert_eq!(
            s.selection(),
            Some(CellRect {
                x: 5,
                y: 0,
                w: 1,
                h: 4
            })
        );
        select(&mut s, (-5, -5), (-1, -1));
        assert_eq!(s.selection(), None);
        s.select_all();
        assert_eq!(
            s.selection(),
            Some(CellRect {
                x: 0,
                y: 0,
                w: 6,
                h: 4
            })
        );
        s.clear_selection();
        assert_eq!(s.selection(), None);
    }

    #[test]
    fn the_clipboard_reads_as_text_one_line_per_row() {
        let mut font = Font::new(1, 1).unwrap();
        font.insert(GlyphId(35), Some('#'), vec![true]).unwrap();
        font.insert(GlyphId(65), Some('A'), vec![true]).unwrap();
        font.insert(GlyphId(7), None, vec![true]).unwrap();
        let mut s = Session::new(Document::new(6, 4, font).unwrap());
        assert_eq!(s.clipboard_text(), None, "nothing copied yet");
        put(&mut s, 0, 0, 65);
        put(&mut s, 0, 1, 7);
        put(&mut s, 1, 1, 35);
        select(&mut s, (0, 0), (1, 1));
        s.copy();
        assert_eq!(s.clipboard_text().as_deref(), Some("A \n?#"));
    }

    #[test]
    fn copy_and_paste_duplicate_a_block_and_skip_empty_cells() {
        let mut s = session();
        put(&mut s, 0, 0, 35);
        put(&mut s, 1, 1, 65);
        put(&mut s, 4, 0, 65);
        select(&mut s, (0, 0), (1, 1));
        s.copy();
        s.paste(3, 0);
        assert_eq!(glyph_at(&s, 3, 0), Some(35));
        assert_eq!(glyph_at(&s, 4, 1), Some(65));
        assert_eq!(
            glyph_at(&s, 4, 0),
            Some(65),
            "empty clipboard cells do not erase"
        );
        assert_eq!(glyph_at(&s, 0, 0), Some(35), "the source is kept");
        assert_eq!(
            s.selection(),
            Some(CellRect {
                x: 3,
                y: 0,
                w: 2,
                h: 2
            })
        );
    }

    #[test]
    fn cut_and_delete_clear_the_selected_cells() {
        let mut s = session();
        put(&mut s, 0, 0, 35);
        put(&mut s, 1, 0, 65);
        select(&mut s, (0, 0), (0, 0));
        s.cut();
        assert_eq!(glyph_at(&s, 0, 0), None);
        s.paste(5, 3);
        assert_eq!(glyph_at(&s, 5, 3), Some(35));
        select(&mut s, (1, 0), (1, 0));
        s.delete_selection();
        assert_eq!(glyph_at(&s, 1, 0), None);
    }

    #[test]
    fn paste_across_the_edge_is_clipped() {
        let mut s = session();
        put(&mut s, 0, 0, 35);
        put(&mut s, 1, 0, 65);
        select(&mut s, (0, 0), (1, 0));
        s.copy();
        s.paste(5, 3);
        assert_eq!(glyph_at(&s, 5, 3), Some(35));
        assert_eq!(
            s.selection(),
            Some(CellRect {
                x: 5,
                y: 3,
                w: 1,
                h: 1
            })
        );
        s.paste(-1, 0);
        assert_eq!(glyph_at(&s, 0, 0), Some(65));
        s.paste(50, 50);
        assert_eq!(s.selection(), None);
    }

    #[test]
    fn move_selection_moves_cells_and_undoes_as_one_step() {
        let mut s = session();
        put(&mut s, 0, 0, 35);
        put(&mut s, 1, 0, 65);
        select(&mut s, (0, 0), (1, 0));
        s.move_selection(1, 2);
        assert_eq!(glyph_at(&s, 0, 0), None);
        assert_eq!(glyph_at(&s, 1, 2), Some(35));
        assert_eq!(glyph_at(&s, 2, 2), Some(65));
        assert_eq!(
            s.selection(),
            Some(CellRect {
                x: 1,
                y: 2,
                w: 2,
                h: 1
            })
        );
        s.undo();
        assert_eq!(glyph_at(&s, 0, 0), Some(35));
        assert_eq!(glyph_at(&s, 1, 0), Some(65));
        assert_eq!(glyph_at(&s, 1, 2), None);
    }

    #[test]
    fn moving_onto_its_own_cells_keeps_every_cell() {
        let mut s = session();
        put(&mut s, 0, 0, 35);
        put(&mut s, 1, 0, 65);
        select(&mut s, (0, 0), (1, 0));
        s.move_selection(1, 0);
        assert_eq!(glyph_at(&s, 0, 0), None);
        assert_eq!(glyph_at(&s, 1, 0), Some(35));
        assert_eq!(glyph_at(&s, 2, 0), Some(65));
    }

    #[test]
    fn dragging_inside_the_selection_moves_it() {
        let mut s = session();
        put(&mut s, 0, 0, 35);
        select(&mut s, (0, 0), (1, 1));
        drag(&mut s, (1, 1), (3, 2));
        assert_eq!(glyph_at(&s, 0, 0), None);
        assert_eq!(glyph_at(&s, 2, 1), Some(35));
        assert_eq!(
            s.selection(),
            Some(CellRect {
                x: 2,
                y: 1,
                w: 2,
                h: 2
            })
        );
    }

    #[test]
    fn moving_off_the_canvas_drops_the_cells_and_the_selection() {
        let mut s = session();
        put(&mut s, 0, 0, 35);
        select(&mut s, (0, 0), (0, 0));
        s.move_selection(-3, 0);
        assert_eq!(painted(&s), 0);
        assert_eq!(s.selection(), None);
    }

    #[test]
    fn a_locked_layer_ignores_selection_edits() {
        let mut s = session();
        put(&mut s, 0, 0, 35);
        let mut doc = s.into_document();
        doc.layer_mut(0).unwrap().locked = true;
        let mut s = Session::new(doc);
        select(&mut s, (0, 0), (0, 0));
        s.move_selection(1, 0);
        assert_eq!(
            s.selection(),
            Some(CellRect {
                x: 0,
                y: 0,
                w: 1,
                h: 1
            })
        );
        s.delete_selection();
        s.cut();
        s.paste(2, 2);
        s.tool = Tool::Text;
        click(&mut s, 3, 3);
        s.type_char('A');
        assert_eq!(glyph_at(&s, 0, 0), Some(35));
        assert_eq!(painted(&s), 1);
    }

    #[test]
    fn typing_writes_glyphs_and_moves_the_cursor() {
        let mut s = session();
        s.brush.fg = ColorId(4);
        s.tool = Tool::Text;
        click(&mut s, 1, 1);
        assert_eq!(s.text_cursor().map(|c| (c.x, c.y)), Some((1, 1)));
        s.type_char('A');
        s.type_char('#');
        s.type_char('?');
        assert_eq!(glyph_at(&s, 1, 1), Some(65));
        assert_eq!(glyph_at(&s, 2, 1), Some(35));
        assert_eq!(at(&s, 1, 1).ink.unwrap().fg, ColorId(4));
        assert_eq!(
            s.text_cursor().map(|c| (c.x, c.y)),
            Some((3, 1)),
            "unknown characters are skipped"
        );
        s.text_newline();
        s.type_char('A');
        assert_eq!(glyph_at(&s, 1, 2), Some(65));
        s.text_backspace();
        assert_eq!(glyph_at(&s, 1, 2), None);
        s.text_backspace();
        assert_eq!(
            s.text_cursor().map(|c| (c.x, c.y)),
            Some((1, 2)),
            "backspace stops at the line start"
        );
    }

    #[test]
    fn typing_past_the_edge_or_without_a_cursor_is_harmless() {
        let mut s = session();
        s.type_char('A');
        s.text_newline();
        s.text_backspace();
        assert_eq!(painted(&s), 0);
        s.tool = Tool::Text;
        click(&mut s, 5, 0);
        s.type_char('A');
        s.type_char('A');
        assert_eq!(painted(&s), 1);
        assert_eq!(s.text_cursor().map(|c| c.x), Some(7));
        click(&mut s, -1, 0);
        assert_eq!(s.text_cursor(), None);
    }

    #[test]
    fn a_tool_change_mid_gesture_does_not_change_how_the_gesture_ends() {
        let mut s = session();
        s.pointer_down(0, 0);
        s.pointer_drag(3, 0);
        s.tool = Tool::Line;
        s.pointer_up(5, 3);
        assert_eq!(painted(&s), 4, "the release paints nothing extra");
        s.undo();
        assert_eq!(painted(&s), 0, "the stroke closed as one group");
        assert!(!s.can_undo());
    }

    #[test]
    fn a_lost_pointer_up_does_not_merge_later_edits_into_the_stroke() {
        let mut s = session();
        s.pointer_down(0, 0);
        s.pointer_drag(2, 0);
        // No pointer_up: the stroke is abandoned and a new gesture starts.
        s.tool = Tool::Fill;
        s.brush.glyph = Some(GlyphId(65));
        click(&mut s, 5, 3);
        s.undo();
        assert_eq!(painted(&s), 3, "only the fill is reverted");
        assert_eq!(at(&s, 0, 0).ink.unwrap().glyph, GlyphId(35));
        assert!(at(&s, 5, 3).is_empty());
    }

    #[test]
    fn take_dirty_reports_what_changed_since_the_last_call() {
        let mut s = session();
        assert_eq!(
            s.take_dirty(),
            Dirty::All,
            "a new session needs a full draw"
        );
        assert_eq!(s.take_dirty(), Dirty::None);
        click(&mut s, 2, 1);
        drag(&mut s, (4, 3), (5, 3));
        let both = CellRect {
            x: 2,
            y: 1,
            w: 4,
            h: 3,
        };
        assert_eq!(s.take_dirty(), Dirty::Cells(both));
        assert_eq!(s.take_dirty(), Dirty::None);
        let stroke = CellRect {
            x: 4,
            y: 3,
            w: 2,
            h: 1,
        };
        s.undo();
        assert_eq!(s.take_dirty(), Dirty::Cells(stroke));
        s.redo();
        assert_eq!(s.take_dirty(), Dirty::Cells(stroke));
        s.set_palette_color(ColorId(0), Rgb::new(1, 2, 3));
        assert_eq!(s.take_dirty(), Dirty::All);
    }

    #[test]
    fn changing_frame_asks_for_a_full_redraw() {
        let mut doc = document();
        doc.add_frame(100);
        let mut s = Session::new(doc);
        s.take_dirty();
        assert!(s.set_frame(1));
        assert_eq!(s.take_dirty(), Dirty::All);
        assert!(s.set_frame(1));
        assert_eq!(s.take_dirty(), Dirty::None, "same frame: nothing to redraw");
        assert!(!s.set_frame(9));
        assert_eq!(s.take_dirty(), Dirty::None);
    }

    #[test]
    fn the_selection_outline_follows_the_gesture() {
        let mut s = session();
        s.tool = Tool::Select;
        assert_eq!(s.selection_outline(), None);
        s.pointer_down(1, 1);
        s.pointer_drag(9, 2);
        let dragging = Outline {
            x: 1,
            y: 1,
            w: 5,
            h: 2,
        };
        assert_eq!(
            s.selection_outline(),
            Some(dragging),
            "clipped while it is drawn"
        );
        s.pointer_up(3, 2);
        let resting = Outline {
            x: 1,
            y: 1,
            w: 3,
            h: 2,
        };
        assert_eq!(s.selection_outline(), Some(resting));
        s.pointer_down(2, 1);
        s.pointer_drag(0, 0);
        let moving = Outline {
            x: -1,
            y: 0,
            w: 3,
            h: 2,
        };
        assert_eq!(
            s.selection_outline(),
            Some(moving),
            "may leave the canvas while it moves"
        );
        let unmoved = CellRect {
            x: 1,
            y: 1,
            w: 3,
            h: 2,
        };
        assert_eq!(s.selection(), Some(unmoved), "nothing moves before release");
        s.pointer_up(0, 0);
        let dropped = Outline {
            x: 0,
            y: 0,
            w: 2,
            h: 2,
        };
        assert_eq!(s.selection_outline(), Some(dropped));
    }

    #[test]
    fn text_goes_to_the_canvas_only_with_the_text_tool_and_a_cursor() {
        let mut s = session();
        assert!(!s.accepts_text());
        s.tool = Tool::Text;
        assert!(!s.accepts_text(), "no cursor yet");
        click(&mut s, 1, 1);
        assert!(s.accepts_text());
        s.tool = Tool::Pencil;
        assert!(!s.accepts_text());
        s.tool = Tool::Text;
        assert!(s.accepts_text(), "the cursor survives a tool change");
        s.end_text();
        assert!(!s.accepts_text());
        assert_eq!(s.text_cursor(), None);
    }
}
