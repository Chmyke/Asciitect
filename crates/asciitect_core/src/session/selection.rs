//! Selection, clipboard and temporary placement.

use super::*;

pub(super) struct Floating {
    clip: Clip,
    at: (i32, i32),
    pub(super) source: Option<CellRect>,
}

impl Session {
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

    pub fn set_tool(&mut self, tool: Tool) {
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
        self.finish_palette_edit();
        self.history.end_group();
        self.write(changes.into_iter().map(|((x, y), cell)| (x, y, cell)));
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

    pub fn selection(&self) -> Option<CellRect> {
        self.selection
    }

    pub fn select_all(&mut self) {
        self.cancel_selection_gesture();
        self.selection = Some(CellRect {
            x: 0,
            y: 0,
            w: self.doc.cols(),
            h: self.doc.rows(),
        });
    }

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
        let Some(clip) = self
            .clipboard
            .as_ref()
            .filter(|clip| clip.cells.iter().any(|cell| !cell.is_empty()))
            .cloned()
        else {
            return;
        };
        self.cancel_selection_gesture();
        self.history.end_group();
        self.drag = None;
        self.end_text();
        self.tool = Tool::Select;
        self.floating = Some(Floating {
            clip,
            at: clamp(x, y),
            source: None,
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
