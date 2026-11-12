//! Selection, clipboard and temporary placement.

use super::*;
use crate::effects::Chain;
use crate::history::Selections;
use crate::shape::{flood_region, lasso_region, matching_region};
use crate::transform::Transform;
use crate::turn::turned_glyph;
use crate::{Composition, Font, FontError, TextArt, Turn, read_text_art};
use std::sync::Arc;

pub(super) struct Floating {
    clip: Clip,
    /// Where the corner of the clip's box lies on the canvas; its shape floats at
    /// `clip.shape.at(at.0, at.1)`.
    at: (i32, i32),
    /// The selection the cells were lifted from, emptied when they are placed; none for a paste.
    pub(super) source: Option<Region>,
    pending_font: Option<Font>,
    /// The cells as they were before the transformation under way, which every new shape is
    /// worked out from again; none while they are not transformed.
    original: Option<Original>,
}

/// Floating cells before their transformation, and the transformation they show.
struct Original {
    clip: Clip,
    /// Where the corner of the untransformed box lies on the canvas.
    at: (i32, i32),
    transform: Transform,
    /// Cells added to the place the transformation gives, so that a side being pulled keeps the
    /// opposite side where it was.
    offset: (i32, i32),
}

/// The box a transformation applies to and how it is transformed, for the handles around it:
/// the untransformed box `w` by `h` with its corner at `(x, y)` on the canvas, turned and
/// scaled about its middle by `transform`, then moved by `offset` cells.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransformFrame {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
    pub transform: Transform,
    pub offset: (i32, i32),
}

impl Floating {
    /// The cells the floating content covers on the canvas.
    fn shape(&self) -> Region {
        self.clip.shape.at(self.at.0, self.at.1)
    }

    /// Moves the cells so that their corner is at `at`, their untransformed box with them.
    fn move_to(&mut self, at: (i32, i32)) {
        let at = clamp(at.0, at.1);
        if let Some(original) = &mut self.original {
            original.at.0 = original.at.0.saturating_add(at.0 - self.at.0);
            original.at.1 = original.at.1.saturating_add(at.1 - self.at.1);
        }
        self.at = at;
    }
}

/// What the selection becomes when `shape` meets the selection `before` as `combine` says;
/// `None` when nothing is left.
fn combined(before: Option<&Region>, shape: Option<Region>, combine: Combine) -> Option<Region> {
    match (combine, before, shape) {
        (Combine::Replace, _, shape) => shape,
        (Combine::Add, Some(before), Some(shape)) => Some(before.union(&shape)),
        (Combine::Add, before, shape) => shape.or_else(|| before.cloned()),
        (Combine::Remove, Some(before), Some(shape)) => before.minus(&shape),
        (Combine::Remove, before, None) => before.cloned(),
        (Combine::Remove, None, Some(_)) => None,
        (Combine::Intersect, Some(before), Some(shape)) => before.intersection(&shape),
        (Combine::Intersect, _, _) => None,
    }
}

/// What the status bar says about the last paste of a text, while it matters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PasteNotice {
    /// The paste floats, but `missing` characters were not in the font and became empty cells,
    /// and `cut` tells whether what passed the largest canvas was dropped.
    Lost { missing: usize, cut: bool },
    /// The text had nothing to draw, so nothing floats.
    Nothing,
}

/// What the status bar says about a text read as `art`: the characters the font lacks and the
/// cut, when there is either.
pub(super) fn lost_notice(art: &TextArt) -> Option<PasteNotice> {
    (art.missing > 0 || art.cut).then_some(PasteNotice::Lost {
        missing: art.missing,
        cut: art.cut,
    })
}

/// A text with `\n` for every line end and none at its end: two texts that differ only by what a
/// system clipboard changes in transit read the same.
fn plain_lines(text: &str) -> String {
    text.replace("\r\n", "\n")
        .replace('\r', "\n")
        .trim_end_matches('\n')
        .to_owned()
}

/// Where the top-left corner of a `w` by `h` block at `at` goes when it is turned: a flip keeps
/// it, a quarter turn keeps the centre, with the half difference cut towards zero.
fn turned_origin(at: (i32, i32), w: u32, h: u32, turn: Turn) -> (i32, i32) {
    if !turn.swaps_sides() {
        return at;
    }
    let half = (w as i32 - h as i32) / 2;
    clamp(at.0.saturating_add(half), at.1.saturating_sub(half))
}

impl Clip {
    /// A text read as cells in `font`: it takes the shape of its whole rectangle. `None` when it
    /// has nothing to draw.
    pub(super) fn of_text(art: TextArt, font: &Font) -> Option<Clip> {
        let shape = Region::rect(0, 0, art.w, art.h)?;
        Some(Clip {
            w: art.w,
            h: art.h,
            cells: art.cells,
            font: font.clone(),
            shape,
        })
    }

    /// Gives every glyph of the clip the color `fg`.
    pub(super) fn paint_glyphs(&mut self, fg: ColorId) {
        for ink in self.cells.iter_mut().filter_map(|cell| cell.ink.as_mut()) {
            ink.fg = fg;
        }
    }

    /// The clip flipped or turned by `turn`; each glyph is replaced as `turned_glyph` says, in
    /// the font of the clip, which holds the glyphs a paste is still waiting to bring.
    fn turned(&self, turn: Turn) -> Clip {
        let (w, h) = (self.w, self.h);
        let (new_w, new_h) = if turn.swaps_sides() { (h, w) } else { (w, h) };
        let mut glyphs: BTreeMap<GlyphId, GlyphId> = BTreeMap::new();
        let mut cells = Vec::with_capacity(self.cells.len());
        for y in 0..new_h {
            for x in 0..new_w {
                let (from_x, from_y) = match turn {
                    Turn::FlipHorizontal => (w - 1 - x, y),
                    Turn::FlipVertical => (x, h - 1 - y),
                    Turn::RotateRight => (y, h - 1 - x),
                    Turn::RotateLeft => (w - 1 - y, x),
                };
                let mut cell = self.cells[(from_y * w + from_x) as usize];
                if let Some(ink) = &mut cell.ink {
                    ink.glyph = *glyphs
                        .entry(ink.glyph)
                        .or_insert_with(|| turned_glyph(&self.font, ink.glyph, turn));
                }
                cells.push(cell);
            }
        }
        Clip {
            w: new_w,
            h: new_h,
            cells,
            font: self.font.clone(),
            shape: self.shape.turned(turn),
        }
    }

    /// Whether the cell at `(col, row)` of the box belongs to the clip.
    fn holds(&self, col: i32, row: i32) -> bool {
        self.shape.contains((col, row))
    }

    /// Rebinds copied masks without changing any existing glyph in the destination font.
    fn remap_font(&mut self, target: &Font) -> Result<Option<Font>, FontError> {
        if self.font.same_data(target) {
            return Ok(None);
        }
        let mut candidate = target.clone();
        let mut masks: BTreeMap<(Option<char>, &[bool]), GlyphId> = BTreeMap::new();
        for glyph in target.glyphs() {
            masks
                .entry((glyph.ch(), glyph.bits()))
                .or_insert(glyph.id());
        }
        let mut added_masks: BTreeMap<(Option<char>, Vec<bool>), GlyphId> = BTreeMap::new();
        let mut remapped = BTreeMap::new();
        for cell in &mut self.cells {
            let Some(ink) = &mut cell.ink else { continue };
            let id = if let Some(&id) = remapped.get(&ink.glyph) {
                id
            } else {
                let source = self
                    .font
                    .get(ink.glyph)
                    .ok_or(FontError::UnknownGlyph(ink.glyph))?;
                let bits = self
                    .font
                    .resampled_bits(ink.glyph, target.cell_w(), target.cell_h());
                let key = (source.ch(), bits);
                let same_id = target
                    .get(ink.glyph)
                    .filter(|glyph| glyph.ch() == key.0 && glyph.bits() == key.1)
                    .map(|glyph| glyph.id());
                let id = if let Some(id) = same_id
                    .or_else(|| masks.get(&(key.0, key.1.as_slice())).copied())
                    .or_else(|| added_masks.get(&key).copied())
                {
                    id
                } else {
                    let id = candidate.push(key.0, key.1.clone())?;
                    added_masks.insert(key, id);
                    id
                };
                remapped.insert(ink.glyph, id);
                id
            };
            ink.glyph = id;
        }
        let pending = (!candidate.same_data(target)).then(|| candidate.clone());
        self.font = candidate;
        Ok(pending)
    }
}

impl Session {
    /// The masks used by the floating selection, including uncommitted pasted glyphs.
    pub fn selection_preview_font(&self) -> &Font {
        self.floating
            .as_ref()
            .and_then(|floating| floating.pending_font.as_ref())
            .unwrap_or(&self.doc.font)
    }

    /// Whether pasted or moved cells are floating, not yet written to the layer.
    pub fn has_floating_selection(&self) -> bool {
        self.floating.is_some()
    }

    /// The original selection cleared by a move; pasted content has no source.
    pub fn selection_source_outline(&self) -> Option<Region> {
        self.floating.as_ref()?.source.clone()
    }

    /// The floating selection as the canvas shows it, its layers and their live effects placed
    /// once for all the cells read with `SelectionPreview::at`; `None` without one.
    pub fn selection_preview(&self) -> Option<SelectionPreview<'_>> {
        let floating = self.floating.as_ref()?;
        let through = match self.solo() {
            Some(solo) if solo == self.layer => {
                Through::Solo(self.doc.effects_only(self.layer, self.frame, Some(solo)))
            }
            Some(_) => Through::Hidden,
            None => Through::Layers(self.doc.evaluate(self.frame)?),
        };
        Some(SelectionPreview {
            session: self,
            floating,
            through,
        })
    }

    /// `SelectionPreview::at` for one cell. It places every layer: for many cells, take the
    /// `selection_preview` once.
    pub fn selection_preview_at(&self, x: i32, y: i32) -> Option<Cell> {
        self.selection_preview()?.at(x, y)
    }

    /// Switches the active tool, cancelling an unfinished selection gesture when the tool changes,
    /// and ends text entry.
    pub fn set_tool(&mut self, tool: Tool) {
        self.finish_glyph_stroke();
        self.cancel_big_text();
        if self.tool != tool {
            if tool.drops_selection() {
                self.deselect();
            } else {
                self.cancel_selection_gesture();
            }
        }
        self.end_text();
        self.erase_refused = None;
        self.tool = tool;
    }

    /// The variant of the Select tool.
    pub fn select_shape(&self) -> SelectShape {
        self.select_shape
    }

    /// Makes `shape` the variant of the Select tool. A Select gesture under way is cancelled, as
    /// by a change of tool; a paste floating at rest stays. Not an edit, not saved.
    pub fn set_select_shape(&mut self, shape: SelectShape) {
        if shape == self.select_shape {
            return;
        }
        if self.drag().is_some_and(|drag| drag.tool == Tool::Select) {
            self.cancel_selection_gesture();
        }
        self.select_shape = shape;
    }

    /// How the next Select gesture meets the selection: the interface sets it at every frame
    /// from Shift and Alt, and a gesture keeps the value it was pressed with.
    pub fn set_combine(&mut self, combine: Combine) {
        self.combine = combine;
    }

    /// The cells the lasso being dragged has gone through, in order, for its preview; `None`
    /// without a lasso under way.
    pub fn lasso_path(&self) -> Option<&[(i32, i32)]> {
        self.drag()
            .filter(|drag| drag.tool == Tool::Select && !drag.moving)
            .filter(|drag| drag.select_shape == SelectShape::Lasso)
            .map(|drag| drag.path.as_slice())
    }

    /// Starts the shape of the Select gesture just pressed at `point`: the wand takes its cells
    /// now; the others clear the selection when they replace it, and leave it until the release
    /// when they add or remove.
    pub(super) fn begin_selection_shape(&mut self, point: (i32, i32)) {
        let Some(drag) = self.drag() else {
            return;
        };
        let (shape, combine) = (drag.select_shape, drag.combine);
        match shape {
            SelectShape::Wand => {
                let taken = self.wand_region(point);
                let after = combined(self.selection.as_ref(), taken, combine);
                self.set_selection(after);
            }
            _ if combine == Combine::Replace => self.set_selection(None),
            SelectShape::Rect => self.reshape_selection_rect(),
            SelectShape::Lasso => {}
        }
    }

    /// The rectangle of the Select gesture has reached a new cell: a new outline, and, when it
    /// adds or removes, the selection it would leave, worked out once here.
    pub(super) fn reshape_selection_rect(&mut self) {
        self.selection_revision += 1;
        let Some(drag) = self.drag() else {
            return;
        };
        if drag.combine == Combine::Replace {
            return;
        }
        let rect = self.clip_rect(drag.start, drag.last).map(Region::from);
        let after = combined(drag.selection_before.as_ref(), rect, drag.combine);
        if let Some(Gesture::Pointer(drag)) = &mut self.gesture {
            drag.combined = after;
        }
    }

    /// Ends the shape of a Select gesture released at `point`: the rectangle or the lasso meets
    /// the selection from before the press; the wand has acted already.
    pub(super) fn finish_selection_shape(&mut self, drag: Drag, point: (i32, i32)) {
        let shape = match drag.select_shape {
            SelectShape::Rect => self.clip_rect(drag.start, point).map(Region::from),
            SelectShape::Lasso => {
                let mut path = drag.path;
                path.extend(line_cells(drag.last, point).into_iter().skip(1));
                lasso_region(&path, self.doc.cols(), self.doc.rows())
            }
            SelectShape::Wand => return,
        };
        self.set_selection(combined(
            drag.selection_before.as_ref(),
            shape,
            drag.combine,
        ));
    }

    /// The cells the fill would paint from `point` on the current layer and frame, under the
    /// mask and the Local / All setting; `None` outside the canvas.
    fn wand_region(&self, point: (i32, i32)) -> Option<Region> {
        let grid = self.doc.cel(self.layer, self.frame)?;
        let model = grid.get(point.0, point.1)?;
        // Straight to bits: a list of the cells of a whole picture would weigh far more.
        if self.fill.everywhere {
            matching_region(grid, model, self.mask)
        } else {
            flood_region(grid, point, self.mask)
        }
    }

    /// Cancels only the unfinished selection gesture, preserving its original selection; it also
    /// ends a paste notice (`Nothing` always, `Lost` with its floating paste).
    pub fn cancel_selection_gesture(&mut self) -> bool {
        let floating = self.floating.take().is_some();
        if floating {
            self.selection_revision += 1;
        }
        // A notice about a floating paste ends with it; one about a paste that drew nothing, with
        // the next gesture, of which this is one.
        if floating || self.paste_notice == Some(PasteNotice::Nothing) {
            self.paste_notice = None;
        }
        let selecting = self.drag().is_some_and(|drag| drag.tool == Tool::Select);
        if selecting && let Some(Gesture::Pointer(drag)) = self.end_gesture() {
            self.set_selection(drag.selection_before);
        }
        floating || selecting
    }

    /// Places the floating content as one historical edit. An empty or clipped-out paste
    /// does not add an undo step. The source is cleared only for an existing selection move.
    pub fn commit_floating(&mut self) {
        if self.floating.is_none() {
            return;
        }
        self.paste_notice = None;
        let changes = self.placement_changes();
        let Some(floating) = self.floating.take() else {
            return;
        };
        // The outline is the selection again, even when a locked layer refuses the placement.
        self.selection_revision += 1;
        if self.drag().is_some() {
            self.end_gesture();
        }
        if self.locked() {
            return;
        }
        self.finish_glyph_stroke();
        self.finish_palette_edit();
        let after = self.on_canvas(floating.shape());
        let selections = Selections {
            before: self.selection.clone(),
            after: after.clone(),
        };
        self.one_step(|session| {
            session.history.set_selections(selections);
            session.place(&floating, changes);
        });
        self.set_selection(after);
    }

    /// Writes the floating cells, and the glyphs of the clipboard they use.
    fn place(&mut self, floating: &Floating, changes: BTreeMap<(i32, i32), Cell>) {
        if let Some(pending) = &floating.pending_font {
            let mut font = self.doc.font.clone();
            // Only glyphs still used by the final, clipped placement join the document.
            for ink in changes.values().filter_map(|cell| cell.ink) {
                if !font.contains(ink.glyph) {
                    let glyph = pending
                        .get(ink.glyph)
                        .expect("pasted cells refer to the prepared font");
                    font.insert(glyph.id(), glyph.ch(), glyph.bits().to_vec())
                        .expect("prepared glyphs fit the destination font");
                }
            }
            if !font.same_data(&self.doc.font) {
                self.commit(Op::ReplaceFont { font });
            }
        }
        self.write(changes.into_iter().map(|((x, y), cell)| (x, y, cell)));
    }

    pub(super) fn begin_selection_move(&mut self, point: (i32, i32)) {
        if self.locked() {
            return;
        }
        if let Some(floating) = &mut self.floating {
            // A press outside the floating box, not only outside its shape, makes it jump there.
            let (x, y) = (point.0 - floating.at.0, point.1 - floating.at.1);
            if x < 0 || y < 0 || x >= floating.clip.w as i32 || y >= floating.clip.h as i32 {
                floating.move_to(point);
            }
        } else {
            self.lift_selection();
        }
    }

    /// Lifts the selected cells of the current layer: they float where they are, until placed.
    fn lift_selection(&mut self) {
        let Some(region) = self.selection.clone() else {
            return;
        };
        let Some(clip) = self.selected_clip() else {
            return;
        };
        let bounds = region.bounds();
        self.floating = Some(Floating {
            clip,
            at: (bounds.x, bounds.y),
            source: Some(region),
            pending_font: None,
            original: None,
        });
        self.floating_revision += 1;
        self.selection_revision += 1;
    }

    pub(super) fn offset_floating(&mut self, dx: i32, dy: i32) {
        if let Some(floating) = &mut self.floating {
            let at = (
                floating.at.0.saturating_add(dx),
                floating.at.1.saturating_add(dy),
            );
            floating.move_to(at);
        }
    }

    /// The box the handles of a transformation go around: that of the floating cells before
    /// their transformation, with it, or else the box of the selection.
    pub fn transform_frame(&self) -> Option<TransformFrame> {
        if let Some(floating) = &self.floating {
            return Some(match &floating.original {
                Some(original) => TransformFrame {
                    x: original.at.0,
                    y: original.at.1,
                    w: original.clip.w,
                    h: original.clip.h,
                    transform: original.transform,
                    offset: original.offset,
                },
                None => TransformFrame {
                    x: floating.at.0,
                    y: floating.at.1,
                    w: floating.clip.w,
                    h: floating.clip.h,
                    transform: Transform::IDENTITY,
                    offset: (0, 0),
                },
            });
        }
        let bounds = self.selection.as_ref()?.bounds();
        Some(TransformFrame {
            x: bounds.x,
            y: bounds.y,
            w: bounds.w,
            h: bounds.h,
            transform: Transform::IDENTITY,
            offset: (0, 0),
        })
    }

    /// Whether the floating cells show a transformation not yet placed.
    pub fn is_transforming(&self) -> bool {
        self.floating
            .as_ref()
            .is_some_and(|floating| floating.original.is_some())
    }

    /// Shows the selected or floating cells transformed by `transform`, moved by `offset` cells:
    /// the selected cells are lifted first. Worked out again from the cells as they were before
    /// the transformation, so that a chain of gestures loses nothing; nothing is written until
    /// the cells are placed (Enter, Apply), and Escape gives them back as they were. Characters
    /// keep their orientation (see `crate::transform`). Refused on a locked layer; a
    /// transformation that leaves nothing keeps the last shape.
    pub fn transform_selection(&mut self, transform: Transform, offset: (i32, i32)) {
        if self.locked() || self.accepts_text() {
            return;
        }
        if self.floating.is_none() {
            self.lift_selection();
        }
        let geometry = self.doc.geometry();
        let Some(floating) = &mut self.floating else {
            return;
        };
        let original = floating.original.get_or_insert_with(|| Original {
            clip: floating.clip.clone(),
            at: floating.at,
            transform: Transform::IDENTITY,
            offset: (0, 0),
        });
        let source = &original.clip;
        let Some(out) = crate::transform::transform(
            source.w,
            source.h,
            |x, y| {
                let (x, y) = (x as i32, y as i32);
                source
                    .holds(x, y)
                    .then(|| source.cells[(y as u32 * source.w + x as u32) as usize])
            },
            |cell: &Cell| cell.is_empty(),
            (geometry.cell_w, geometry.cell_h),
            transform,
        ) else {
            return;
        };
        let turns = transform.glyph_turns().unwrap_or_default();
        let mut turned: BTreeMap<GlyphId, GlyphId> = BTreeMap::new();
        let cells: Vec<Cell> = out
            .cells
            .iter()
            .map(|cell| {
                let mut cell = cell.unwrap_or(Cell::EMPTY);
                if let Some(ink) = &mut cell.ink {
                    ink.glyph = *turned.entry(ink.glyph).or_insert_with(|| {
                        turns
                            .iter()
                            .fold(ink.glyph, |id, &turn| turned_glyph(&source.font, id, turn))
                    });
                }
                cell
            })
            .collect();
        let Some(shape) = Region::from_predicate(0, 0, out.w, out.h, |x, y| {
            out.cells[(y as u32 * out.w + x as u32) as usize].is_some()
        }) else {
            return;
        };
        let at = (
            original.at.0.saturating_add(out.x).saturating_add(offset.0),
            original.at.1.saturating_add(out.y).saturating_add(offset.1),
        );
        original.transform = transform;
        original.offset = offset;
        floating.clip = Clip {
            w: out.w,
            h: out.h,
            cells,
            font: source.font.clone(),
            shape,
        };
        floating.at = clamp(at.0, at.1);
        self.floating_revision += 1;
        self.selection_revision += 1;
    }

    /// The cells of the selection's bounding box, those outside its shape left empty.
    fn selected_clip(&self) -> Option<Clip> {
        let region = self.selection.as_ref()?;
        let grid = self.doc.cel(self.layer, self.frame)?;
        let bounds = region.bounds();
        let cells = (0..bounds.h as i32)
            .flat_map(|row| (0..bounds.w as i32).map(move |col| (col, row)))
            .map(|(col, row)| {
                let (x, y) = (bounds.x + col, bounds.y + row);
                if region.contains((x, y)) {
                    grid.get(x, y).unwrap_or(Cell::EMPTY)
                } else {
                    Cell::EMPTY
                }
            })
            .collect();
        Some(Clip {
            w: bounds.w,
            h: bounds.h,
            cells,
            font: self.doc.font.clone(),
            shape: region.at(0, 0),
        })
    }

    fn placement_changes(&self) -> BTreeMap<(i32, i32), Cell> {
        let mut changes = BTreeMap::new();
        let Some(floating) = &self.floating else {
            return changes;
        };
        let grid = self.doc.cel(self.layer, self.frame);
        // The source is emptied whatever shape the clip has taken since it was lifted.
        if let (Some(source), Some(grid)) = (&floating.source, grid) {
            for (x, y) in source.cells() {
                if grid.get(x, y).is_some_and(|cell| !cell.is_empty()) {
                    changes.insert((x, y), Cell::EMPTY);
                }
            }
        }
        for (index, &cell) in floating.clip.cells.iter().enumerate() {
            let col = (index as u32 % floating.clip.w) as i32;
            let row = (index as u32 / floating.clip.w) as i32;
            if !cell.is_empty() && floating.clip.holds(col, row) {
                let (x, y) = (floating.at.0 + col, floating.at.1 + row);
                if x >= 0 && y >= 0 && x < self.doc.cols() as i32 && y < self.doc.rows() as i32 {
                    changes.insert((x, y), cell);
                }
            }
        }
        if let Some(grid) = grid {
            changes.retain(|&(x, y), cell| grid.get(x, y) != Some(*cell));
        }
        changes
    }

    /// The selected cells, if any.
    pub fn selection(&self) -> Option<&Region> {
        self.selection.as_ref()
    }

    /// Counts the changes of the shape of `selection_outline`, so that a view keeping a drawing of
    /// its borders knows when to draw them again; a move that only shifts the shape does not count.
    pub fn selection_revision(&self) -> u64 {
        self.selection_revision
    }

    /// Makes `region`, cut to the canvas, the selection; a new shape for `selection_revision`.
    pub(crate) fn set_selection(&mut self, region: Option<Region>) {
        self.selection = region.and_then(|region| self.on_canvas(region));
        self.selection_revision += 1;
    }

    /// Selects `region` as a lasso or a wand will, for the tests of a shape that is not a
    /// rectangle.
    #[cfg(any(test, feature = "testing"))]
    #[doc(hidden)]
    pub fn select_region(&mut self, region: Region) {
        self.set_selection(Some(region));
    }

    /// The cells of `region` inside the canvas, `None` when none is; a region already inside is
    /// kept as it is, without going through its cells.
    fn on_canvas(&self, region: Region) -> Option<Region> {
        let (cols, rows) = (i64::from(self.doc.cols()), i64::from(self.doc.rows()));
        let bounds = region.bounds();
        let inside = bounds.x >= 0
            && bounds.y >= 0
            && i64::from(bounds.x) + i64::from(bounds.w) <= cols
            && i64::from(bounds.y) + i64::from(bounds.h) <= rows;
        if inside {
            Some(region)
        } else {
            region.clipped(self.doc.cols(), self.doc.rows())
        }
    }

    /// Selects the whole canvas, cancelling any unfinished selection gesture.
    pub fn select_all(&mut self) {
        self.cancel_selection_gesture();
        self.set_selection(Region::rect(0, 0, self.doc.cols(), self.doc.rows()));
    }

    /// Puts down whatever floats, as Apply does, then drops the selection: what choosing a tool
    /// that draws, or clicking the Select tool again, does.
    pub fn deselect(&mut self) {
        if self.floating.is_some() {
            self.commit_floating();
        } else {
            // Ends a selection being dragged out, and a notice about a paste of nothing.
            self.cancel_selection_gesture();
        }
        self.drop_selection();
    }

    /// Drops the selection, kept for `reselect`.
    fn drop_selection(&mut self) {
        if let Some(region) = self.selection.take() {
            self.dropped_selection = Some(region);
            self.selection_revision += 1;
        }
    }

    /// Brings back the last selection dropped, cut to the canvas; nothing if none was.
    pub fn reselect(&mut self) {
        let Some(region) = self.dropped_selection.clone() else {
            return;
        };
        self.cancel_selection_gesture();
        self.set_selection(Some(region));
    }

    /// Whether `reselect` has a selection to bring back.
    pub fn can_reselect(&self) -> bool {
        self.dropped_selection.is_some()
    }

    /// Selects the cells of the canvas the selection leaves out, and only those; with no
    /// selection, the whole canvas.
    pub fn invert_selection(&mut self) {
        self.cancel_selection_gesture();
        let (cols, rows) = (self.doc.cols(), self.doc.rows());
        let Some(all) = Region::rect(0, 0, cols, rows) else {
            return;
        };
        let after = match self.selection.as_ref() {
            Some(region) => all.minus(region),
            None => Some(all),
        };
        match after {
            Some(region) => self.set_selection(Some(region)),
            None => self.drop_selection(),
        }
    }

    /// Paints the brush over every selected cell of the current layer, as one edit.
    pub fn fill_selection(&mut self) {
        self.commit_floating();
        if self.locked() {
            return;
        }
        let Some(region) = self.selection.clone() else {
            return;
        };
        self.finish_palette_edit();
        let writes: Vec<((i32, i32), Reflection)> = region
            .cells()
            .map(|cell| (cell, Reflection::Itself))
            .collect();
        let rule = self.brush_rule(&writes);
        if let Some(edit) = self.mirrored_edit(self.frame, &writes, &rule) {
            self.commit(edit);
        }
    }

    /// Puts the selected cells of the current layer, in the current frame, on a new layer just
    /// above it, at the same place, and makes it the current layer; `cut` empties them on the
    /// layer they came from. One undo step; the selection stays, now on the new layer. A cut on
    /// a locked layer is refused, a copy is not. Refused like `insert_layer` past the budget.
    pub fn layer_via(&mut self, cut: bool) -> Result<(), DocError> {
        self.commit_floating();
        let Some(region) = self.selection.clone() else {
            return Ok(());
        };
        if cut && self.locked() {
            return Ok(());
        }
        let Some(grid) = self.doc.cel(self.layer, self.frame) else {
            return Ok(());
        };
        let cells: Vec<(i32, i32, Cell)> = region
            .cells()
            .filter_map(|(x, y)| grid.get(x, y).map(|cell| (x, y, cell)))
            .filter(|(_, _, cell)| !cell.is_empty())
            .collect();
        let (cols, rows) = (self.doc.cols(), self.doc.rows());
        self.require_cells(
            self.doc.layers().len() + 1,
            self.doc.frames().len(),
            cols,
            rows,
        )?;
        self.one_step(|session| {
            if cut {
                session.write(cells.iter().map(|&(x, y, _)| (x, y, Cell::EMPTY)));
            }
            // `insert_layer` checked the budget above: it cannot refuse now.
            let _ = session.insert_layer();
            session.write(cells.iter().copied());
        });
        self.set_selection(Some(region));
        Ok(())
    }

    /// Whether there is something `deselect` would drop: a selection or floating cells.
    pub fn has_selection(&self) -> bool {
        self.selection.is_some() || self.floating.is_some()
    }

    /// Drops the selection; while pasted cells float or a selection is being dragged, only
    /// discards that.
    pub fn clear_selection(&mut self) {
        if self.cancel_selection_gesture() {
            return;
        }
        self.drop_selection();
    }

    /// The selection as it should be drawn right now: the floating cells where they are, the
    /// rectangle being dragged out (combined with the selection when it adds or removes), the
    /// selection following the pointer while it moves, or the selection at rest, which is also
    /// what a lasso path is drawn over.
    pub fn selection_outline(&self) -> Option<Region> {
        if let Some(floating) = &self.floating {
            return Some(floating.shape());
        }
        match self.drag() {
            Some(drag) if drag.tool == Tool::Select && drag.moving => {
                let region = self.selection.as_ref()?;
                // On a locked layer the cells cannot move: the outline stays on them.
                let (dx, dy) = if self.locked() {
                    (0, 0)
                } else {
                    (drag.last.0 - drag.start.0, drag.last.1 - drag.start.1)
                };
                Some(region.translated(dx, dy))
            }
            Some(drag) if drag.tool == Tool::Select && drag.select_shape == SelectShape::Rect => {
                match drag.combine {
                    Combine::Replace => self.clip_rect(drag.start, drag.last).map(Region::from),
                    Combine::Add | Combine::Remove | Combine::Intersect => drag.combined.clone(),
                }
            }
            _ => self.selection.clone(),
        }
    }

    /// Copies the floating cells, or else the selected cells of the current layer; with neither,
    /// the clipboard is kept.
    pub fn copy(&mut self) {
        let copied = self
            .floating
            .as_ref()
            .map(|floating| floating.clip.clone())
            .or_else(|| self.selected_clip());
        if copied.is_some() {
            self.clipboard = copied;
        }
    }

    /// The clipboard as text, one line per row, each cell read by `cell_char`; a glyph
    /// without a usable character shows as `NO_CHARACTER`. `None` when it is empty.
    pub fn clipboard_text(&self) -> Option<String> {
        let clip = self.clipboard.as_ref()?;
        let rows: Vec<String> = clip
            .cells
            .chunks((clip.w as usize).max(1))
            .enumerate()
            .map(|(row, cells)| {
                cells
                    .iter()
                    .enumerate()
                    .map(|(col, &cell)| {
                        if !clip.holds(col as i32, row as i32) {
                            return ' ';
                        }
                        crate::cell_char(&clip.font, cell).unwrap_or(crate::NO_CHARACTER)
                    })
                    .collect()
            })
            .collect();
        Some(rows.join("\n"))
    }

    /// `copy`, then `delete_selection`.
    pub fn cut(&mut self) {
        self.copy();
        self.delete_selection();
    }

    /// Empties the selected cells of the current layer as one edit; while pasted cells float or a
    /// selection is being dragged, only discards that.
    pub fn delete_selection(&mut self) {
        if self.cancel_selection_gesture() {
            return;
        }
        let Some(region) = self.selection.clone() else {
            return;
        };
        self.write(region.cells().map(|(x, y)| (x, y, Cell::EMPTY)));
    }

    /// Previews the clipboard with its top-left corner at `(x, y)` until confirmed.
    /// Empty clipboard cells leave the canvas untouched.
    pub fn paste(&mut self, x: i32, y: i32) {
        if self.locked() || self.paste_refuses_pose() {
            self.refuse_paste(None);
            return;
        }
        let Some(mut clip) = self
            .clipboard
            .as_ref()
            .filter(|clip| clip.cells.iter().any(|cell| !cell.is_empty()))
            .cloned()
        else {
            self.refuse_paste(None);
            return;
        };
        let Ok(pending_font) = clip.remap_font(&self.doc.font) else {
            self.refuse_paste(None);
            return;
        };
        self.float_clip(clip, x, y, pending_font);
    }

    /// Pastes the text of the system clipboard: the clipboard of this session when the text is
    /// its own, else the text read as a drawing; either floats at (`x`, `y`).
    pub fn paste_system_text(&mut self, text: &str, x: i32, y: i32) {
        if self
            .clipboard_text()
            .is_some_and(|own| plain_lines(&own) == plain_lines(text))
        {
            self.paste(x, y);
            return;
        }
        if self.locked() || self.paste_refuses_pose() {
            self.refuse_paste(None);
            return;
        }
        let art = read_text_art(text, &self.doc.font, self.brush.fg);
        let notice = lost_notice(&art);
        let Some(mut clip) = Clip::of_text(art, &self.doc.font) else {
            self.refuse_paste(Some(PasteNotice::Nothing));
            return;
        };
        // A free glyph color joins the palette now, and the brush takes it: the cells follow.
        self.resolve_free_colors(true, false);
        clip.paint_glyphs(self.brush.fg);
        self.float_clip(clip, x, y, None);
        // Set after `float_clip`, which clears the notice when it drops the floating before.
        if notice.is_some() {
            self.paste_notice = notice;
        }
    }

    /// Shows `clip` floating with its corner at `at`, in place of what floated, or nothing for
    /// `None`; with no other effect: the tool, the selection and the drawing stay as they are.
    pub(super) fn float_preview(&mut self, clip: Option<Clip>, at: (i32, i32)) {
        self.floating = clip.map(|clip| Floating {
            clip,
            at: clamp(at.0, at.1),
            source: None,
            pending_font: None,
            original: None,
        });
        self.floating_revision += 1;
        self.selection_revision += 1;
    }

    /// Gives every glyph of the floating paste the color `fg`.
    pub(super) fn paint_floating_glyphs(&mut self, fg: ColorId) {
        if let Some(floating) = &mut self.floating {
            floating.clip.paint_glyphs(fg);
            self.floating_revision += 1;
        }
    }

    /// What the status bar says about the last paste of a text, while it matters: a lost
    /// character or a cut lives as long as the paste floats, an empty one until the next gesture.
    pub fn paste_notice(&self) -> Option<PasteNotice> {
        self.paste_notice
    }

    /// Settles the notice of a paste that was refused: it becomes `notice`, unless a paste floats,
    /// which a refused attempt leaves as it is, notice included.
    fn refuse_paste(&mut self, notice: Option<PasteNotice>) {
        if self.floating.is_none() {
            self.paste_notice = notice;
        }
    }

    /// Makes `clip` the floating paste with its corner at (`x`, `y`): any selection gesture
    /// is cancelled (which ends the notice of the paste it replaces), a stroke and text entry end,
    /// and the tool becomes Select. `pending_font` holds the glyphs the clip still has to bring
    /// into the document.
    fn float_clip(&mut self, clip: Clip, x: i32, y: i32, pending_font: Option<Font>) {
        self.cancel_selection_gesture();
        // A run of durations goes on around the paste; a stroke ends.
        if !matches!(self.gesture, Some(Gesture::Durations)) {
            self.end_gesture();
        }
        self.end_text();
        self.tool = Tool::Select;
        self.floating = Some(Floating {
            clip,
            at: clamp(x, y),
            source: None,
            pending_font,
            original: None,
        });
        self.floating_revision += 1;
        self.selection_revision += 1;
    }

    /// Counts the changes of the floating content (a new paste, a lift, a turn), so that a view
    /// keeping a picture of it knows when to draw it again.
    pub fn floating_revision(&self) -> u64 {
        self.floating_revision
    }

    /// Whether `turn_selection` would act: a selection or a floating paste, on an unlocked
    /// layer, with no pointer gesture under way and no text being typed.
    pub fn can_turn_selection(&self) -> bool {
        (self.selection.is_some() || self.floating.is_some())
            && !self.locked()
            && !matches!(self.gesture, Some(Gesture::Pointer(_)))
            && !self.accepts_text()
    }

    /// Flips or turns the selected cells: a floating paste in place, without an undo step;
    /// cells of the layer by lifting and laying them back at once, as one undo step.
    pub fn turn_selection(&mut self, turn: Turn) {
        if !self.can_turn_selection() {
            return;
        }
        if let Some(floating) = &mut self.floating {
            floating.at = turned_origin(floating.at, floating.clip.w, floating.clip.h, turn);
            floating.clip = floating.clip.turned(turn);
            // The turn is part of the cells now: a transformation starts again from them.
            floating.original = None;
            self.floating_revision += 1;
            self.selection_revision += 1;
            return;
        }
        let Some(region) = self.selection.clone() else {
            return;
        };
        let Some(clip) = self.selected_clip() else {
            return;
        };
        let bounds = region.bounds();
        let at = turned_origin((bounds.x, bounds.y), bounds.w, bounds.h, turn);
        self.floating = Some(Floating {
            clip: clip.turned(turn),
            at,
            source: Some(region),
            pending_font: None,
            original: None,
        });
        self.commit_floating();
    }

    /// Moves the selected cells; what they leave behind becomes empty.
    pub fn move_selection(&mut self, dx: i32, dy: i32) {
        if self.locked() || (dx == 0 && dy == 0) {
            return;
        }
        if self.floating.is_some() {
            self.offset_floating(dx, dy);
            return;
        }
        let Some(bounds) = self.selection.as_ref().map(Region::bounds) else {
            return;
        };
        self.begin_selection_move((bounds.x, bounds.y));
        self.offset_floating(dx, dy);
        self.commit_floating();
    }
}

/// A floating selection ready to be shown cell by cell: see `Session::selection_preview`.
pub struct SelectionPreview<'a> {
    session: &'a Session,
    floating: &'a Floating,
    through: Through,
}

/// How the cells of the current layer reach the screen.
enum Through {
    /// Stacked with the visible layers of the frame, placed once.
    Layers(Composition),
    /// Alone, as the layer in solo, through its live effects.
    Solo(Option<Arc<Chain>>),
    /// Not at all: another layer is in solo.
    Hidden,
}

impl SelectionPreview<'_> {
    /// Composites one affected canvas cell without allocating or traversing the clip.
    /// `None` means out of bounds or no change to this cell of the active layer.
    /// A nonempty destination wins over source clearing; empty clip cells are transparent.
    /// (`x`, `y`) is a cell of the screen: on a moved layer, the floating cells show moved too.
    pub fn at(&self, x: i32, y: i32) -> Option<Cell> {
        let (session, floating) = (self.session, self.floating);
        let doc = &session.doc;
        let on_canvas = (0..doc.cols() as i64).contains(&i64::from(x))
            && (0..doc.rows() as i64).contains(&i64::from(y));
        if !on_canvas {
            return None;
        }
        // The cell of the drawing shown there, which the floating cells are placed in.
        let screen = (x, y);
        let (ox, oy) = session.shown_offset();
        let (x, y) = (x.checked_sub(ox)?, y.checked_sub(oy)?);
        let before = doc.cel(session.layer, session.frame)?.get(x, y)?;
        let (dx, dy) = (x - floating.at.0, y - floating.at.1);
        // Only the cells of the shape are written; the rest of its box shows the drawing.
        let target = if floating.clip.holds(dx, dy) {
            let index = dy as usize * floating.clip.w as usize + dx as usize;
            Some(session.shown_big_ink(floating.clip.cells[index])).filter(|cell| !cell.is_empty())
        } else {
            None
        };
        let replacement = target.or_else(|| {
            floating
                .source
                .as_ref()
                .filter(|source| source.contains((x, y)))
                .map(|_| Cell::EMPTY)
        })?;
        if replacement == before {
            return None;
        }
        match &self.through {
            // Only the layer in solo is shown, through its effects: the others add nothing under
            // the cell.
            Through::Solo(chain) => Some(
                chain
                    .as_deref()
                    .map_or(replacement, |chain| chain.apply(replacement)),
            ),
            Through::Hidden => None,
            Through::Layers(composition) => doc.compose_cell(
                composition,
                screen.0,
                screen.1,
                Some((session.layer, replacement)),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    //! One pair of fonts goes through both ways of matching the glyphs of one font to those of
    //! another: replacing the document's font (`Session::use_font`) and pasting cells copied
    //! under another font (`Clip::remap_font`). These tests pin both rules as they stand. Font
    //! replacement matches a named glyph by its character alone and an anonymous one by its
    //! drawing, one for one, taking the last of identical glyphs; a paste matches by character and
    //! drawing and takes the first. That anonymous glyphs match one for one is documented intent
    //! (`use_font`'s doc comment). Whether taking the last is intended is an open question: it may
    //! only be how `Vec::pop` behaves.
    use super::*;

    /// A 2x2 drawing from four bits, row by row, the first pixel being the highest bit.
    fn small(bits: u8) -> Vec<bool> {
        (0..4).map(|i| (bits >> (3 - i)) & 1 == 1).collect()
    }

    /// A 4x4 drawing from sixteen bits, row by row, the first pixel being the highest bit.
    fn large(bits: u16) -> Vec<bool> {
        (0..16).map(|i| (bits >> (15 - i)) & 1 == 1).collect()
    }

    /// What `small(bits)` becomes in 4x4 cells: every pixel grows into a 2x2 block.
    fn doubled(bits: u8) -> Vec<bool> {
        let small = small(bits);
        (0..16).map(|i| small[(i / 8) * 2 + (i % 4) / 2]).collect()
    }

    /// The font the glyphs come from: three named glyphs and six drawing symbols, 2x2 pixels.
    fn source_font() -> Font {
        let mut font = Font::new(2, 2).unwrap();
        for (id, ch, bits) in [
            (7, Some('A'), 0b1001),
            (8, Some('B'), 0b1100),
            (9, Some('D'), 0b0110),
            (90, None, 0b0100),
            (91, None, 0b0010),
            (92, None, 0b0001),
            (93, None, 0b0001),
            (94, None, 0b1000),
            (95, None, 0b0010),
        ] {
            font.insert(GlyphId(id), ch, small(bits)).unwrap();
        }
        font
    }

    /// The font they go to, 4x4 pixels.
    fn target_font() -> Font {
        let mut font = Font::new(4, 4).unwrap();
        for (id, ch, bits) in [
            // An 'A' drawn otherwise than the source's.
            (3, Some('A'), large(0xFFFF)),
            // A 'B' drawn as the source's, once resampled.
            (8, Some('B'), doubled(0b1100)),
            // A drawing symbol that is the source's 90 once resampled.
            (5, None, doubled(0b0100)),
            // The id of the source's 91, another drawing.
            (91, None, large(0x0F0F)),
            // A character the source does not have.
            (6, Some('C'), large(0x1248)),
            // The only drawing that the source's twins 92 and 93 resemble.
            (40, None, doubled(0b0001)),
            // Two drawing symbols alike, the source's 94 once resampled, another between them.
            (20, None, doubled(0b1000)),
            (22, None, large(0x6996)),
            (21, None, doubled(0b1000)),
        ] {
            font.insert(GlyphId(id), ch, bits).unwrap();
        }
        font
    }

    type Entry = (u32, Option<char>, String);

    /// A glyph as one line, its pixels shown as `#` and `.`, so that a failure can be read.
    fn entry(id: u32, ch: Option<char>, bits: Vec<bool>) -> Entry {
        (
            id,
            ch,
            bits.iter().map(|&on| if on { '#' } else { '.' }).collect(),
        )
    }

    fn sheet(font: &Font) -> Vec<Entry> {
        font.glyphs()
            .iter()
            .map(|glyph| entry(glyph.id().0, glyph.ch(), glyph.bits().to_vec()))
            .collect()
    }

    #[test]
    fn replacing_the_font_matches_a_character_by_itself_and_a_symbol_by_its_drawing_once() {
        let mut s = Session::new(Document::new(1, 1, source_font()).unwrap());
        s.use_font(target_font()).unwrap();
        let mut expected = vec![
            // Named glyphs keep their ids and take the target's drawing of their character, even
            // when it differs ('A'); without that character, they are resampled ('D').
            entry(7, Some('A'), large(0xFFFF)),
            entry(8, Some('B'), doubled(0b1100)),
            entry(9, Some('D'), doubled(0b0110)),
            // Symbols keep their ids and are resampled: a match in the target is used up, so the
            // twin 93 finds nothing left of 40, and 95 finds nothing like 91.
            entry(90, None, doubled(0b0100)),
            entry(91, None, doubled(0b0010)),
            entry(92, None, doubled(0b0001)),
            entry(93, None, doubled(0b0001)),
            entry(94, None, doubled(0b1000)),
            entry(95, None, doubled(0b0010)),
        ];
        // The target glyphs nothing used join in sheet order. 20 and 21 draw alike and 94 uses
        // one up: the last, 21, so that 20 is the one that joins.
        expected.extend([
            entry(96, None, large(0x0F0F)),
            entry(97, Some('C'), large(0x1248)),
            entry(98, None, doubled(0b1000)),
            entry(99, None, large(0x6996)),
        ]);
        assert_eq!(sheet(&s.doc().font), expected);
    }

    #[test]
    fn pasting_matches_a_glyph_by_its_character_and_drawing_and_reuses_the_first() {
        let mut s = Session::new(Document::new(9, 1, target_font()).unwrap());
        let source = source_font();
        let ids = [7, 8, 9, 90, 91, 92, 93, 94, 95];
        s.clipboard = Some(Clip {
            w: ids.len() as u32,
            h: 1,
            cells: ids
                .iter()
                .map(|&id| Cell {
                    ink: Some(Ink {
                        glyph: GlyphId(id),
                        fg: ColorId(0),
                    }),
                    bg: None,
                })
                .collect(),
            font: source,
            shape: Region::rect(0, 0, ids.len() as u32, 1).unwrap(),
        });
        s.paste(0, 0);
        let pasted: Vec<u32> = (0..ids.len() as i32)
            .map(|x| s.selection_preview_at(x, 0).unwrap().ink.unwrap().glyph.0)
            .collect();
        // 'A' and 'D' are drawn as no glyph of the target is, and 91 shares neither the drawing
        // of the target's 91 nor of any other: each joins, 95 sharing what 91 brought. 'B' is the
        // target's 8 and 90 its 5. The twins 92 and 93 both take 40, and 94 the first of 20 and
        // 21.
        assert_eq!(pasted, [92, 8, 93, 5, 94, 40, 40, 20, 94]);
        let mut expected = sheet(&target_font());
        expected.extend([
            entry(92, Some('A'), doubled(0b1001)),
            entry(93, Some('D'), doubled(0b0110)),
            entry(94, None, doubled(0b0010)),
        ]);
        assert_eq!(sheet(s.selection_preview_font()), expected);
        assert_eq!(
            sheet(&s.doc().font),
            sheet(&target_font()),
            "the document waits for the paste to be confirmed"
        );
    }
}
