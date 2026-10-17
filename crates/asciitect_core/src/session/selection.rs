//! Selection, clipboard and temporary placement.

use super::*;
use crate::{Font, FontError};

pub(super) struct Floating {
    clip: Clip,
    at: (i32, i32),
    pub(super) source: Option<CellRect>,
    pending_font: Option<Font>,
}

impl Clip {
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

    /// The original rectangle cleared by a move; pasted content has no source.
    pub fn selection_source_outline(&self) -> Option<Outline> {
        self.floating.as_ref()?.source.map(Outline::from)
    }

    /// Composites one affected canvas cell without allocating or traversing the clip.
    /// `None` means out of bounds or no change to this cell of the active layer.
    /// A nonempty destination wins over source clearing; empty clip cells are transparent.
    pub fn selection_preview_at(&self, x: i32, y: i32) -> Option<Cell> {
        let floating = self.floating.as_ref()?;
        let before = self.doc.cel(self.layer, self.frame)?.get(x, y)?;
        let (dx, dy) = (x - floating.at.0, y - floating.at.1);
        let target =
            if dx >= 0 && dy >= 0 && dx < floating.clip.w as i32 && dy < floating.clip.h as i32 {
                let index = dy as usize * floating.clip.w as usize + dx as usize;
                Some(floating.clip.cells[index]).filter(|cell| !cell.is_empty())
            } else {
                None
            };
        let replacement = target.or_else(|| {
            floating
                .source
                .filter(|source| rect_contains(*source, (x, y)))
                .map(|_| Cell::EMPTY)
        })?;
        if replacement == before {
            return None;
        }
        self.doc
            .compose_cell(self.frame, x, y, Some((self.layer, replacement)))
    }

    /// Switches the active tool, cancelling an unfinished selection gesture when the tool changes,
    /// and ends text entry.
    pub fn set_tool(&mut self, tool: Tool) {
        self.finish_glyph_stroke();
        if self.tool != tool {
            self.cancel_selection_gesture();
        }
        self.end_text();
        self.erase_refused = None;
        self.tool = tool;
    }

    /// Cancels only the unfinished selection gesture, preserving its original selection.
    pub fn cancel_selection_gesture(&mut self) -> bool {
        let floating = self.floating.take().is_some();
        let selecting = self.drag().is_some_and(|drag| drag.tool == Tool::Select);
        if selecting && let Some(Gesture::Pointer(drag)) = self.end_gesture() {
            self.selection = drag.selection_before;
        }
        floating || selecting
    }

    /// Places the floating content as one historical edit. An empty or clipped-out paste
    /// does not add an undo step. The source is cleared only for an existing selection move.
    pub fn commit_floating(&mut self) {
        if self.floating.is_none() {
            return;
        }
        let changes = self.placement_changes();
        let Some(floating) = self.floating.take() else {
            return;
        };
        if self.drag().is_some() {
            self.end_gesture();
        }
        if self.locked() {
            return;
        }
        self.finish_glyph_stroke();
        self.finish_palette_edit();
        self.one_step(|session| session.place(&floating, changes));
        let (x, y) = floating.at;
        self.selection = self.clip_rect(
            (x, y),
            (
                x + floating.clip.w as i32 - 1,
                y + floating.clip.h as i32 - 1,
            ),
        );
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
            let outline = Outline {
                x: floating.at.0,
                y: floating.at.1,
                w: floating.clip.w,
                h: floating.clip.h,
            };
            if point.0 < outline.x
                || point.1 < outline.y
                || point.0 >= outline.x + outline.w as i32
                || point.1 >= outline.y + outline.h as i32
            {
                floating.at = point;
            }
        } else if let Some(rect) = self.selection {
            let Some(clip) = self.selected_clip() else {
                return;
            };
            self.floating = Some(Floating {
                clip,
                at: (rect.x as i32, rect.y as i32),
                source: Some(rect),
                pending_font: None,
            });
        }
    }

    pub(super) fn offset_floating(&mut self, dx: i32, dy: i32) {
        if let Some(floating) = &mut self.floating {
            floating.at = clamp(
                floating.at.0.saturating_add(dx),
                floating.at.1.saturating_add(dy),
            );
        }
    }

    fn selected_clip(&self) -> Option<Clip> {
        let rect = self.selection?;
        let grid = self.doc.cel(self.layer, self.frame)?;
        Some(Clip {
            w: rect.w,
            h: rect.h,
            cells: rect_points(rect)
                .map(|(x, y)| grid.get(x, y).unwrap_or(Cell::EMPTY))
                .collect(),
            font: self.doc.font.clone(),
        })
    }

    fn placement_changes(&self) -> BTreeMap<(i32, i32), Cell> {
        let mut changes = BTreeMap::new();
        let Some(floating) = &self.floating else {
            return changes;
        };
        if let Some(source) = floating.source {
            for (index, cell) in floating.clip.cells.iter().enumerate() {
                if !cell.is_empty() {
                    let x = source.x as i32 + (index as u32 % floating.clip.w) as i32;
                    let y = source.y as i32 + (index as u32 / floating.clip.w) as i32;
                    changes.insert((x, y), Cell::EMPTY);
                }
            }
        }
        for (index, &cell) in floating.clip.cells.iter().enumerate() {
            if !cell.is_empty() {
                let x = floating.at.0 + (index as u32 % floating.clip.w) as i32;
                let y = floating.at.1 + (index as u32 / floating.clip.w) as i32;
                if x >= 0 && y >= 0 && x < self.doc.cols() as i32 && y < self.doc.rows() as i32 {
                    changes.insert((x, y), cell);
                }
            }
        }
        if let Some(grid) = self.doc.cel(self.layer, self.frame) {
            changes.retain(|&(x, y), cell| grid.get(x, y) != Some(*cell));
        }
        changes
    }

    /// The selected rectangle, if any.
    pub fn selection(&self) -> Option<CellRect> {
        self.selection
    }

    /// Selects the whole canvas, cancelling any unfinished selection gesture.
    pub fn select_all(&mut self) {
        self.cancel_selection_gesture();
        self.selection = Some(CellRect {
            x: 0,
            y: 0,
            w: self.doc.cols(),
            h: self.doc.rows(),
        });
    }

    /// Drops the selection; while pasted cells float or a selection is being dragged, only
    /// discards that.
    pub fn clear_selection(&mut self) {
        if self.cancel_selection_gesture() {
            return;
        }
        self.selection = None;
    }

    /// The selection as it should be drawn right now: the rectangle being dragged out,
    /// the selection following the pointer while it moves, or the selection at rest.
    pub fn selection_outline(&self) -> Option<Outline> {
        if let Some(floating) = &self.floating {
            return Some(Outline {
                x: floating.at.0,
                y: floating.at.1,
                w: floating.clip.w,
                h: floating.clip.h,
            });
        }
        match self.drag() {
            Some(drag) if drag.tool == Tool::Select && drag.moving => {
                let rect = self.selection?;
                // On a locked layer the cells cannot move: the outline stays on them.
                let (dx, dy) = if self.locked() {
                    (0, 0)
                } else {
                    (drag.last.0 - drag.start.0, drag.last.1 - drag.start.1)
                };
                Some(Outline {
                    x: rect.x as i32 + dx,
                    y: rect.y as i32 + dy,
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
            .map(|row| {
                row.iter()
                    .map(|&cell| crate::cell_char(&clip.font, cell).unwrap_or(crate::NO_CHARACTER))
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
        let Some(rect) = self.selection else {
            return;
        };
        self.write(rect_points(rect).map(|(x, y)| (x, y, Cell::EMPTY)));
    }

    /// Previews the clipboard with its top-left corner at `(x, y)` until confirmed.
    /// Empty clipboard cells leave the canvas untouched.
    pub fn paste(&mut self, x: i32, y: i32) {
        if self.locked() {
            return;
        }
        let Some(mut clip) = self
            .clipboard
            .as_ref()
            .filter(|clip| clip.cells.iter().any(|cell| !cell.is_empty()))
            .cloned()
        else {
            return;
        };
        let Ok(pending_font) = clip.remap_font(&self.doc.font) else {
            return;
        };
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
        });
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
        let Some(rect) = self.selection else {
            return;
        };
        self.begin_selection_move((rect.x as i32, rect.y as i32));
        self.offset_floating(dx, dy);
        self.commit_floating();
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
