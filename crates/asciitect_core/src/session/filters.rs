//! ROLE: The filters in the session: the one open, its settings, the cells it reaches, the
//! preview of the cells on screen and the one step Apply writes.
//! INVARIANTS: Nothing is written before Apply, and Cancel leaves no trace. The open filter reads
//! the current layer, frame and selection at each call, so the preview and Apply always work
//! where the person looks, never on a layer left since. The preview and Apply go through the same
//! effect prepared on the drawing's own font (never one being tried), so the preview is what
//! Apply writes. A drawing shared by several frames is changed once. Apply is one undo step,
//! which returns to the layer and frame it was made on.

use crate::effects::{Effect, ParamValue, Prepared, Settings, prepare};
use crate::history::Spot;
use crate::{Cell, CellChange, CellRect, ColorId, Grid, Op};

use super::{Refused, Session};

/// The filter whose panel is open.
pub(super) struct OpenFilter {
    settings: Settings,
    /// Whether the scope reaches every frame of the layer, not the current one alone.
    all_frames: bool,
}

impl Session {
    /// Opens `effect` at its default settings, on the selection, else the current frame; a
    /// filter already open is given up.
    pub fn open_filter(&mut self, effect: Effect) {
        self.filter = Some(OpenFilter {
            settings: effect.decl().defaults(),
            all_frames: false,
        });
    }

    /// The filter whose panel is open.
    pub fn filter(&self) -> Option<Effect> {
        self.filter.as_ref().map(|open| open.settings.effect())
    }

    /// The settings of the open filter.
    pub fn filter_settings(&self) -> Option<&Settings> {
        self.filter.as_ref().map(|open| &open.settings)
    }

    /// Gives the open filter `settings` (kept from an earlier use, say), when they are its own and
    /// fit its declaration; a colour the palette lacks becomes its first one. Returns whether it
    /// took them.
    pub fn set_filter_settings(&mut self, mut settings: Settings) -> bool {
        let Some(open) = &mut self.filter else {
            return false;
        };
        let decl = open.settings.effect().decl();
        if settings.effect() != decl.effect || !decl.validate(&settings) {
            return false;
        }
        for index in 0..settings.values().len() {
            if let Some(ParamValue::Color(id)) = settings.get(index)
                && !self.doc.palette.contains(id)
            {
                settings.set(index, ParamValue::Color(ColorId(0)));
            }
        }
        open.settings = settings;
        true
    }

    /// Gives setting `index` of the open filter the value `value`, when it fits the setting and a
    /// colour is one of the palette; returns whether it did.
    pub fn set_filter_param(&mut self, index: usize, value: ParamValue) -> bool {
        if let ParamValue::Color(id) = value
            && !self.doc.palette.contains(id)
        {
            return false;
        }
        self.filter
            .as_mut()
            .is_some_and(|open| open.settings.set(index, value))
    }

    /// Whether the open filter reaches every frame of the layer.
    pub fn filter_all_frames(&self) -> bool {
        self.filter.as_ref().is_some_and(|open| open.all_frames)
    }

    /// Makes the open filter reach every frame of the layer, or the current one alone.
    pub fn set_filter_all_frames(&mut self, on: bool) {
        if let Some(open) = &mut self.filter {
            open.all_frames = on;
        }
    }

    /// Why Apply would write nothing now: the current layer is locked (or a group), or the
    /// settings name a glyph the drawing's font no longer has. `None` with no filter open.
    pub fn filter_refusal(&self) -> Option<Refused> {
        let open = self.filter.as_ref()?;
        if self.locked() {
            return Some(Refused::LayerLocked);
        }
        let decl = open.settings.effect().decl();
        decl.missing_glyph(&open.settings, self.drawing_font())
            .map(|_| Refused::GlyphMissing)
    }

    /// The cells of `visible` on the current layer and frame that the open filter changes, row by
    /// row, each with the cell Apply would write there: show them over the drawing, where the
    /// layer's pose moves them, as the gradient preview is shown. Nothing with no filter open or
    /// while Apply is refused.
    ///
    /// WHY: the cells of the layer's own drawing, not composed with the other layers: the
    /// interface paints them like the cells of a gesture, and a rectangle, not the scope, which
    /// may be the whole picture, so the preview costs the cells on screen alone.
    pub fn filter_preview(&self, visible: CellRect) -> Vec<((i32, i32), Cell)> {
        if self.filter_refusal().is_some() {
            return Vec::new();
        }
        let (Some(mut prepared), Some(grid)) =
            (self.prepared(), self.doc.cel(self.layer, self.frame))
        else {
            return Vec::new();
        };
        self.filtered(&mut prepared, grid, visible)
            .into_iter()
            .map(|change| ((change.x as i32, change.y as i32), change.cell))
            .collect()
    }

    /// Writes the open filter over its scope as one undo step and closes it: the selection, else
    /// the whole drawing, of the current frame or, with `filter_all_frames`, of every frame of
    /// the layer. A filter that changes no cell closes and writes nothing. Refused, writing
    /// nothing and leaving the filter open, for the reasons of `filter_refusal`. With no filter
    /// open, nothing happens.
    pub fn apply_filter(&mut self) -> Result<(), Refused> {
        if self.filter.is_none() {
            return Ok(());
        }
        if let Some(refusal) = self.filter_refusal() {
            return Err(refusal);
        }
        // What is half done ends first, as before any edit: pasted cells are set down.
        self.finish_duration_edit();
        self.finish_block_edit();
        self.finish_motion_edit();
        self.finish_glyph_stroke();
        self.finish_palette_edit();
        self.end_text();
        self.commit_floating();
        if let Some(refusal) = self.filter_refusal() {
            return Err(refusal);
        }
        let ops = self.filter_ops();
        self.filter = None;
        if ops.is_empty() {
            return Ok(());
        }
        let home = Spot::Cel {
            layer: self.layer,
            frame: self.frame,
        };
        self.one_step(|session| {
            session.history.set_home(home);
            for op in ops {
                session.record(op);
            }
        });
        Ok(())
    }

    /// Closes the open filter, writing nothing.
    pub fn cancel_filter(&mut self) {
        self.filter = None;
    }

    /// The open filter, prepared for the drawing's palette and own font.
    fn prepared(&self) -> Option<Prepared> {
        let open = self.filter.as_ref()?;
        Some(prepare(
            open.settings.effect(),
            &open.settings,
            &self.doc.palette,
            self.drawing_font(),
        ))
    }

    /// The edits that write the open filter over its scope, one per drawing it changes: its
    /// cells when they are few, else the drawing whole, whichever weighs less.
    fn filter_ops(&self) -> Vec<Op> {
        let (Some(open), Some(mut prepared)) = (self.filter.as_ref(), self.prepared()) else {
            return Vec::new();
        };
        if prepared.is_identity() {
            return Vec::new();
        }
        let layer = self.layer;
        let frames = if open.all_frames {
            0..self.doc.frames().len()
        } else {
            self.frame..self.frame + 1
        };
        let canvas = CellRect {
            x: 0,
            y: 0,
            w: self.doc.cols(),
            h: self.doc.rows(),
        };
        let mut ops = Vec::new();
        for frame in frames.clone() {
            // A drawing shared by a block is changed once, from the first of its frames met.
            if frame != frames.start
                && self
                    .doc
                    .block(layer, frame)
                    .is_some_and(|block| block.start != frame)
            {
                continue;
            }
            let Some(grid) = self.doc.cel(layer, frame) else {
                continue;
            };
            let reach = self.scope_box(grid, canvas);
            let mut written = Written::new(grid, reach.w as usize * reach.h as usize);
            self.filter_cells(&mut prepared, grid, canvas, |x, y, cell| {
                written.push(x, y, cell);
            });
            ops.extend(written.op(layer, frame));
        }
        ops
    }

    /// The cells of `grid` within `within` and the scope (the selection, else every cell) that
    /// `prepared` changes, row by row, each with what it becomes.
    fn filtered(&self, prepared: &mut Prepared, grid: &Grid, within: CellRect) -> Vec<CellChange> {
        let mut changes = Vec::new();
        self.filter_cells(prepared, grid, within, |x, y, cell| {
            changes.push(CellChange { x, y, cell });
        });
        changes
    }

    /// The box of the cells of `grid` within `within` and the bounds of the scope; empty when
    /// they do not meet.
    fn scope_box(&self, grid: &Grid, within: CellRect) -> CellRect {
        let (cols, rows) = (i64::from(grid.cols()), i64::from(grid.rows()));
        let mut x0 = i64::from(within.x);
        let mut y0 = i64::from(within.y);
        let mut x1 = (x0 + i64::from(within.w)).min(cols);
        let mut y1 = (y0 + i64::from(within.h)).min(rows);
        if let Some(selection) = &self.selection {
            let b = selection.bounds();
            x0 = x0.max(i64::from(b.x));
            y0 = y0.max(i64::from(b.y));
            x1 = x1.min(i64::from(b.x) + i64::from(b.w));
            y1 = y1.min(i64::from(b.y) + i64::from(b.h));
        }
        let (x0, y0) = (x0.max(0), y0.max(0));
        // Inside the grid, which holds at most `MAX_CANVAS` cells a side.
        CellRect {
            x: x0 as u32,
            y: y0 as u32,
            w: (x1 - x0).max(0) as u32,
            h: (y1 - y0).max(0) as u32,
        }
    }

    /// Hands `changed` each cell of `grid` within `within` and the scope that `prepared`
    /// changes, row by row, with what it becomes.
    fn filter_cells(
        &self,
        prepared: &mut Prepared,
        grid: &Grid,
        within: CellRect,
        mut changed: impl FnMut(u32, u32, Cell),
    ) {
        let reach = self.scope_box(grid, within);
        let cols = grid.cols() as usize;
        let cells = grid.cells();
        for y in reach.y..reach.y + reach.h {
            for x in reach.x..reach.x + reach.w {
                if self
                    .selection
                    .as_ref()
                    .is_some_and(|selection| !selection.contains((x as i32, y as i32)))
                {
                    continue;
                }
                let cell = cells[y as usize * cols + x as usize];
                let made = prepared.apply(cell);
                if made != cell {
                    changed(x, y, made);
                }
            }
        }
    }
}

/// The changes a filter makes to one drawing, written as a list of cells when they are few and
/// as the drawing whole when that weighs less.
///
/// WHY: a filter over a whole picture changes most of its cells; a list of them would weigh more
/// than the drawing and cost a second pass to write. A scope that may change more cells than a
/// list should hold is written into a copy from the start, and turned back into a list at the end
/// if few changed after all.
struct Written<'a> {
    grid: &'a Grid,
    changes: Vec<CellChange>,
    /// The drawing with the changes made, for a scope of more cells than `most`.
    cells: Option<Vec<Cell>>,
    /// How many cells changed.
    count: usize,
    /// The most changes a list holds before the drawing weighs less.
    most: usize,
}

impl<'a> Written<'a> {
    /// The changes to `grid` over a scope of at most `reach` cells.
    fn new(grid: &'a Grid, reach: usize) -> Self {
        let most = grid.cells().len() * size_of::<Cell>() / size_of::<CellChange>();
        Self {
            grid,
            changes: Vec::new(),
            cells: (reach > most).then(|| grid.cells().to_vec()),
            count: 0,
            most,
        }
    }

    fn push(&mut self, x: u32, y: u32, cell: Cell) {
        self.count += 1;
        match &mut self.cells {
            Some(cells) => cells[y as usize * self.grid.cols() as usize + x as usize] = cell,
            None => self.changes.push(CellChange { x, y, cell }),
        }
    }

    /// The edit that writes the changes on `layer` at `frame`; `None` when there are none.
    fn op(self, layer: usize, frame: usize) -> Option<Op> {
        if self.count == 0 {
            return None;
        }
        let (cols, rows) = (self.grid.cols(), self.grid.rows());
        let changes = match self.cells {
            Some(cells) if self.count > self.most => {
                return Some(Op::SetDrawing {
                    layer,
                    frame,
                    grid: Grid::from_cells(cols, rows, cells),
                });
            }
            // Few changed after all: the list of them, read off the copy.
            Some(cells) => cells
                .iter()
                .zip(self.grid.cells())
                .enumerate()
                .filter(|(_, (made, was))| made != was)
                .map(|(at, (&cell, _))| CellChange {
                    x: (at % cols as usize) as u32,
                    y: (at / cols as usize) as u32,
                    cell,
                })
                .collect(),
            None => self.changes,
        };
        // The history weighs what a step holds: no room to spare.
        let mut changes = changes;
        changes.shrink_to_fit();
        Some(Op::SetCells {
            layer,
            frame,
            changes,
        })
    }
}
