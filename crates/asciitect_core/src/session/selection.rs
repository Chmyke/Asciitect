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
                let bits = if self.font.cell_w() == target.cell_w()
                    && self.font.cell_h() == target.cell_h()
                {
                    source.bits().to_vec()
                } else {
                    let mut bits = Vec::with_capacity((target.cell_w() * target.cell_h()) as usize);
                    for y in 0..target.cell_h() {
                        for x in 0..target.cell_w() {
                            bits.push(self.font.pixel(
                                ink.glyph,
                                x * self.font.cell_w() / target.cell_w(),
                                y * self.font.cell_h() / target.cell_h(),
                            ));
                        }
                    }
                    bits
                };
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
        let mut result = Cell::EMPTY;
        for layer in (0..self.doc.layers().len()).rev() {
            if !self.doc.layers()[layer].visible {
                continue;
            }
            let below = if layer == self.layer {
                replacement
            } else {
                self.doc.cel(layer, self.frame)?.get(x, y)?
            };
            if result.ink.is_none() {
                result.ink = below.ink;
            }
            if below.bg.is_some() {
                result.bg = below.bg;
                break;
            }
        }
        Some(result)
    }

    /// Switches the active tool, cancelling an unfinished selection gesture when the tool changes,
    /// and ends text entry.
    pub fn set_tool(&mut self, tool: Tool) {
        self.finish_glyph_stroke();
        if self.tool != tool {
            self.cancel_selection_gesture();
        }
        self.end_text();
        self.tool = tool;
    }

    /// Cancels only the unfinished selection gesture, preserving its original selection.
    pub fn cancel_selection_gesture(&mut self) -> bool {
        let floating = self.floating.take().is_some();
        let selecting = self
            .drag
            .as_ref()
            .is_some_and(|drag| drag.tool == Tool::Select);
        if selecting && let Some(drag) = self.drag.take() {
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
        self.drag = None;
        if self.locked() {
            return;
        }
        self.finish_glyph_stroke();
        self.finish_palette_edit();
        self.history.end_group();
        self.history.begin_group();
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
        self.history.end_group();
        let (x, y) = floating.at;
        self.selection = self.clip_rect(
            (x, y),
            (
                x + floating.clip.w as i32 - 1,
                y + floating.clip.h as i32 - 1,
            ),
        );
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
        self.finish_glyph_stroke();
        self.cancel_selection_gesture();
        self.history.end_group();
        self.drag = None;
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
