//! Selection, clipboard and temporary placement.

use super::*;
use crate::history::Selections;
use crate::{Font, FontError, Turn, read_text_art, turned_char};

pub(super) struct Floating {
    clip: Clip,
    at: (i32, i32),
    pub(super) source: Option<CellRect>,
    pending_font: Option<Font>,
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

/// A text with `\n` for every line end and none at its end: two texts that differ only by what a
/// system clipboard changes in transit read the same.
fn plain_lines(text: &str) -> String {
    text.replace("\r\n", "\n")
        .replace('\r', "\n")
        .trim_end_matches('\n')
        .to_owned()
}

/// The glyph that stands for glyph `id` once turned: the one `font` holds for the turned
/// character, provided `id` has a character and is the glyph `by_char` gives for it; else `id`.
fn turned_glyph(font: &Font, id: GlyphId, turn: Turn) -> GlyphId {
    let Some(ch) = font.get(id).and_then(|glyph| glyph.ch()) else {
        return id;
    };
    if font.by_char(ch) != Some(id) {
        return id;
    }
    font.by_char(turned_char(ch, turn)).unwrap_or(id)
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
        }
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

    /// Cancels only the unfinished selection gesture, preserving its original selection; it also
    /// ends a paste notice (`Nothing` always, `Lost` with its floating paste).
    pub fn cancel_selection_gesture(&mut self) -> bool {
        let floating = self.floating.take().is_some();
        // A notice about a floating paste ends with it; one about a paste that drew nothing, with
        // the next gesture, of which this is one.
        if floating || self.paste_notice == Some(PasteNotice::Nothing) {
            self.paste_notice = None;
        }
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
        self.paste_notice = None;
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
        let (x, y) = floating.at;
        let after = self.clip_rect(
            (x, y),
            (
                x + floating.clip.w as i32 - 1,
                y + floating.clip.h as i32 - 1,
            ),
        );
        let selections = Selections {
            before: self.selection,
            after,
        };
        self.one_step(|session| {
            session.history.set_selections(selections);
            session.place(&floating, changes);
        });
        self.selection = after;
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
            self.floating_revision += 1;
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
        let grid = self.doc.cel(self.layer, self.frame);
        // The source rectangle is emptied whatever shape the clip has taken since it was lifted.
        if let (Some(source), Some(grid)) = (floating.source, grid) {
            for (x, y) in rect_points(source) {
                if grid.get(x, y).is_some_and(|cell| !cell.is_empty()) {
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
        if let Some(grid) = grid {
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
        if self.locked() {
            self.refuse_paste(None);
            return;
        }
        let mut art = read_text_art(text, &self.doc.font, self.brush.fg);
        if art.cells.is_empty() {
            self.refuse_paste(Some(PasteNotice::Nothing));
            return;
        }
        // A free glyph color joins the palette now, and the brush takes it: the cells follow.
        self.resolve_free_colors(true, false);
        for ink in art.cells.iter_mut().filter_map(|cell| cell.ink.as_mut()) {
            ink.fg = self.brush.fg;
        }
        let clip = Clip {
            w: art.w,
            h: art.h,
            cells: art.cells,
            font: self.doc.font.clone(),
        };
        self.float_clip(clip, x, y, None);
        // Set after `float_clip`, which clears the notice when it drops the floating before.
        if art.missing > 0 || art.cut {
            self.paste_notice = Some(PasteNotice::Lost {
                missing: art.missing,
                cut: art.cut,
            });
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
        });
        self.floating_revision += 1;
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
            self.floating_revision += 1;
            return;
        }
        let Some(rect) = self.selection else {
            return;
        };
        let Some(clip) = self.selected_clip() else {
            return;
        };
        let at = turned_origin((rect.x as i32, rect.y as i32), rect.w, rect.h, turn);
        self.floating = Some(Floating {
            clip: clip.turned(turn),
            at,
            source: Some(rect),
            pending_font: None,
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
        let Some(rect) = self.selection else {
            return;
        };
        self.begin_selection_move((rect.x as i32, rect.y as i32));
        self.offset_floating(dx, dy);
        self.commit_floating();
    }
}
