//! ROLE: the blocks of the grid: a drawing held over several frames drawn as a bar, its edges
//! pulled live, its middle dragged to move or copy it, and the menus of the actions on blocks.
//! WHY: apart from the grid's layout, which it only reads; every change goes through a gesture
//! of the session, which refuses what the person may not change.

use eframe::egui::{
    self, DragAndDrop, Painter, PointerButton, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui,
    vec2,
};

use super::{AnimationPanel, NAMES_WIDTH, Placement, commit_rename, scroll_at_edge};
use crate::editor::Editor;
use crate::theme;
use asciitect_core::{Grid, Session, Span};
use asciitect_text::{Phrase, TimelineText};

/// How far a bar stands in from the top and the bottom of its row.
const BAR_INSET: f32 = 6.0;

/// How near the left or right edge of a block the pointer takes that edge, in points.
const EDGE_ZONE: f32 = 5.0;

/// A side of a block.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Left,
    Right,
}

/// A block being dragged in the grid, with the drawing's revision when the drag started: a drag
/// outlived by a change to the drawing (an undo) lands nowhere.
enum BlockDrag {
    /// One edge, pulled live: `fixed` is the frame at the other end, which the block keeps; the
    /// revision follows each change the pull makes.
    Edge {
        layer: usize,
        fixed: usize,
        side: Side,
        revision: u64,
    },
    /// The whole drawing, moved where it is let go, or copied there with Alt; `grab` is how
    /// far into the block it was taken.
    Move {
        layer: usize,
        block: Span,
        grab: usize,
        revision: u64,
    },
}

/// The blocks of `layer` that cover `columns`, in frame order.
pub(super) fn blocks_in(
    session: &Session,
    layer: usize,
    columns: std::ops::Range<usize>,
) -> Vec<Span> {
    let mut blocks = Vec::new();
    let mut frame = columns.start;
    while frame < columns.end {
        let Some(block) = session.block(layer, frame) else {
            break;
        };
        blocks.push(block);
        frame = block.end() + 1;
    }
    blocks
}

/// The first and the last frame of `block` among `columns`, which it meets.
pub(super) fn shown_part(block: Span, columns: &std::ops::Range<usize>) -> (usize, usize) {
    (
        block.start.max(columns.start),
        block.end().min(columns.end - 1),
    )
}

/// The bars of the blocks of more than one frame of `row`, under the marks of the cels.
pub(super) fn bars(
    ui: &Ui,
    place: &Placement,
    row: usize,
    blocks: &[Span],
    columns: &std::ops::Range<usize>,
    visible: bool,
) {
    let fade = if visible { 0.35 } else { 0.2 };
    for block in blocks.iter().filter(|block| block.len > 1) {
        let (first, last) = shown_part(*block, columns);
        let bar = Rect::from_min_max(place.cel(row, first).min, place.cel(row, last).max)
            .shrink2(vec2(0.0, BAR_INSET));
        ui.painter()
            .rect_filled(bar, 4.0, theme::DIM.gamma_multiply(fade));
    }
}

/// What the pointer can do to a block from one of its cels: pull an edge at either end of it,
/// move it from anywhere on a drawing.
pub(super) struct Handles {
    rect: Rect,
    layer: usize,
    frame: usize,
    block: Span,
    /// An end of the block whose edge may be pulled from this cel.
    pullable: bool,
    movable: bool,
}

impl Handles {
    pub(super) fn new(
        rect: Rect,
        layer: usize,
        frame: usize,
        block: Span,
        drawn: bool,
        locked: bool,
    ) -> Self {
        let end = frame == block.start || frame == block.end();
        Self {
            rect,
            layer,
            frame,
            block,
            // An empty frame of its own has no edge to pull: every empty cel would have two.
            pullable: !locked && end && (drawn || block.len > 1),
            movable: !locked && drawn,
        }
    }

    /// Drags only where they do something: elsewhere a drag reaches the grid, which scrolls.
    pub(super) fn sense(&self) -> Sense {
        if self.pullable || self.movable {
            Sense::click_and_drag()
        } else {
            Sense::click()
        }
    }

    /// The edge of the block that `x` is near; only the cels at the ends of a block have one.
    fn edge(&self, x: f32) -> Option<Side> {
        if !self.pullable {
            None
        } else if self.frame == self.block.end() && x >= self.rect.right() - EDGE_ZONE {
            Some(Side::Right)
        } else if self.frame == self.block.start && x <= self.rect.left() + EDGE_ZONE {
            Some(Side::Left)
        } else {
            None
        }
    }

    /// The pull cursor over an edge, and the start of a pull or of a move.
    pub(super) fn handle(
        &self,
        ui: &Ui,
        editor: &mut Editor,
        panel: &mut AnimationPanel,
        response: &Response,
    ) {
        if response
            .hover_pos()
            .and_then(|pos| self.edge(pos.x))
            .is_some()
        {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
        }
        if !response.drag_started_by(PointerButton::Primary) {
            return;
        }
        let origin = ui
            .input(|i| i.pointer.press_origin())
            .unwrap_or(self.rect.center());
        let (layer, block) = (self.layer, self.block);
        let revision = editor.session.revision();
        let drag = match self.edge(origin.x) {
            Some(Side::Right) => Some(BlockDrag::Edge {
                layer,
                fixed: block.start,
                side: Side::Right,
                revision,
            }),
            Some(Side::Left) => Some(BlockDrag::Edge {
                layer,
                fixed: block.end(),
                side: Side::Left,
                revision,
            }),
            None => self.movable.then_some(BlockDrag::Move {
                layer,
                block,
                grab: self.frame - block.start,
                revision,
            }),
        };
        if let Some(drag) = drag {
            panel.playback.stop();
            commit_rename(editor, panel);
            DragAndDrop::set_payload(ui.ctx(), drag);
        }
    }
}

/// The drag of a block under way, if any, at `pointer`: a pulled edge follows it, a moved
/// block shows where it would land, blue, or grey where the drawings in the way refuse it,
/// and lands there on release.
pub(super) fn drop(
    ui: &Ui,
    editor: &mut Editor,
    panel: &mut AnimationPanel,
    place: &Placement,
    pointer: Pos2,
    painter: &Painter,
) {
    let ctx = ui.ctx().clone();
    let Some(drag) = DragAndDrop::payload::<BlockDrag>(&ctx) else {
        return;
    };
    let view = place.view();
    let cels = Rect::from_x_y_ranges(view.left() + NAMES_WIDTH..=view.right(), view.y_range());
    let frame = column_under(place, pointer.x);
    let revision = editor.session.revision();
    match *drag {
        BlockDrag::Edge {
            layer,
            fixed,
            side,
            revision: was,
        } => {
            if was != revision {
                DragAndDrop::clear_payload(&ctx);
                return;
            }
            ctx.set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
            if cels.x_range().contains(pointer.x) {
                scroll_at_edge(ui, pointer.x, cels.x_range(), vec2(1.0, 0.0));
            }
            pull_edge(editor, panel, layer, fixed, side, frame);
            let revision = editor.session.revision();
            DragAndDrop::set_payload(
                &ctx,
                BlockDrag::Edge {
                    layer,
                    fixed,
                    side,
                    revision,
                },
            );
        }
        BlockDrag::Move {
            layer,
            block,
            grab,
            revision: was,
        } => {
            if was != revision || !cels.contains(pointer) {
                return;
            }
            scroll_at_edge(ui, pointer.x, cels.x_range(), vec2(1.0, 0.0));
            let start = frame.saturating_sub(grab).min(place.frames - block.len);
            let copy = ctx.input(|i| i.modifiers.alt);
            let row = place.row_of(layer);
            let landing = Rect::from_min_max(
                place.cel(row, start).min,
                place.cel(row, start + block.len - 1).max,
            );
            let color = if lands(&editor.session, layer, block, start, copy) {
                theme::BLUE
            } else {
                theme::DIM
            };
            painter.with_clip_rect(cels).rect_stroke(
                landing.shrink2(vec2(1.0, 3.0)),
                4.0,
                Stroke::new(2.0, color),
                StrokeKind::Inside,
            );
            if ctx.input(|i| i.pointer.primary_released()) {
                panel.playback.stop();
                commit_rename(editor, panel);
                editor.session.move_block(layer, block.start, start, copy);
            }
        }
    }
}

/// Closes the pull of an edge on release, or when Esc dropped the drag: it undoes as one step.
pub(super) fn close_pull(ui: &Ui, editor: &mut Editor, panel: &mut AnimationPanel) {
    let ctx = ui.ctx();
    if panel.grid.block_edit
        && (!DragAndDrop::has_payload_of_type::<BlockDrag>(ctx)
            || ctx.input(|i| i.pointer.any_released()))
    {
        editor.session.finish_block_edit();
        panel.grid.block_edit = false;
    }
}

/// The frame whose column is under `x`, kept within the frames.
pub(super) fn column_under(place: &Placement, x: f32) -> usize {
    let column = ((x - place.origin.x - NAMES_WIDTH) / place.column).floor();
    column.clamp(0.0, place.frames.saturating_sub(1) as f32) as usize
}

/// Whether the drawing of `layer` in `frame` is empty; `false` outside the document.
fn empty(session: &Session, layer: usize, frame: usize) -> bool {
    session.doc().cel(layer, frame).is_some_and(Grid::is_blank)
}

/// Whether `block` may land at `start`, moved or with `copy` copied: every frame it takes that
/// is not its own is empty, and a copy does not overlap the block.
fn lands(session: &Session, layer: usize, block: Span, start: usize, copy: bool) -> bool {
    let target = start..start + block.len;
    let own = block.start..=block.end();
    if copy && target.clone().any(|frame| own.contains(&frame)) {
        return false;
    }
    target
        .filter(|frame| copy || !own.contains(frame))
        .all(|frame| empty(session, layer, frame))
}

/// Moves the `side` edge of the block that keeps `fixed` toward `frame`, over empty frames
/// only: it stops before the first drawing in the way. Each change joins the run of block
/// changes the release closes.
fn pull_edge(
    editor: &mut Editor,
    panel: &mut AnimationPanel,
    layer: usize,
    fixed: usize,
    side: Side,
    frame: usize,
) {
    let session = &editor.session;
    let Some(block) = session.block(layer, fixed) else {
        return;
    };
    let empty = |f: usize| empty(session, layer, f);
    let span = match side {
        Side::Right => {
            let mut end = frame.max(block.start).min(block.end());
            if frame > block.end() {
                end = block.end();
                while end < frame && empty(end + 1) {
                    end += 1;
                }
            }
            Span {
                start: block.start,
                len: end - block.start + 1,
            }
        }
        Side::Left => {
            let mut start = frame.min(block.end()).max(block.start);
            if frame < block.start {
                start = block.start;
                while start > frame && empty(start - 1) {
                    start -= 1;
                }
            }
            Span {
                start,
                len: block.end() - start + 1,
            }
        }
    };
    if span == block {
        return;
    }
    panel.playback.stop();
    editor.session.begin_block_edit();
    panel.grid.block_edit = true;
    editor.session.resize_block(layer, fixed, span);
}

/// Whether two neighbouring blocks of `layer` hold the same drawing, not an empty one: what
/// `Session::merge_identical` would join.
pub(super) fn mergeable(session: &Session, layer: usize) -> bool {
    let doc = session.doc();
    let mut previous: Option<&Grid> = None;
    let mut frame = 0;
    while let (Some(block), Some(grid)) = (session.block(layer, frame), doc.cel(layer, frame)) {
        if !grid.is_blank() && previous == Some(grid) {
            return true;
        }
        previous = Some(grid);
        frame = block.end() + 1;
    }
    false
}

/// What the menu of a cel does to the block that holds its drawing.
#[derive(Clone, Copy)]
enum BlockAction {
    Split,
    Unique,
    Delete,
    Extend,
}

/// The menu of a cel: the actions on the block that holds its drawing there, each greyed when
/// the session would refuse it.
pub(super) fn cel_menu(
    ui: &mut Ui,
    editor: &mut Editor,
    panel: &mut AnimationPanel,
    layer: usize,
    frame: usize,
) {
    let session = &editor.session;
    let Some(block) = session.block(layer, frame) else {
        return;
    };
    let open = !session.doc().layers()[layer].locked;
    let blank = empty(session, layer, frame);
    let entries = [
        (
            TimelineText::SplitBlock,
            open && frame != block.start,
            BlockAction::Split,
        ),
        (
            TimelineText::MakeUnique,
            open && block.len > 1,
            BlockAction::Unique,
        ),
        (
            TimelineText::DeleteBlock,
            open && !(block.len == 1 && blank),
            BlockAction::Delete,
        ),
        (TimelineText::ExtendBlock, open, BlockAction::Extend),
    ];
    for (label, enabled, action) in entries {
        if ui
            .add_enabled(enabled, egui::Button::new(label.show()))
            .clicked()
        {
            panel.playback.stop();
            commit_rename(editor, panel);
            let session = &mut editor.session;
            match action {
                BlockAction::Split => {
                    session.split_block(layer, frame);
                }
                BlockAction::Unique => {
                    session.make_unique(layer, frame);
                }
                BlockAction::Delete => {
                    session.clear_block(layer, frame);
                }
                // Past the cell budget it is refused, and the notice of the refusal says so.
                BlockAction::Extend => {
                    session.extend_block(layer, frame).ok();
                }
            }
            ui.close();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Handles, lands};
    use crate::editor::Editor;
    use asciitect_core::Span;
    use eframe::egui::{Rect, Sense};

    #[test]
    fn a_move_lands_only_where_the_frames_it_takes_are_empty() {
        let mut editor = Editor::blank(4, 4).unwrap();
        let session = &mut editor.session;
        session.pointer_down(1, 1);
        session.pointer_up(1, 1);
        for _ in 0..4 {
            session.insert_frame(false).unwrap();
        }
        assert!(session.resize_block(0, 0, Span { start: 0, len: 2 }));
        session.set_frame(4);
        session.pointer_down(2, 2);
        session.pointer_up(2, 2);
        let session = &editor.session;
        let block = Span { start: 0, len: 2 };
        assert!(
            lands(session, 0, block, 1, false),
            "over its own frame and an empty one"
        );
        assert!(lands(session, 0, block, 2, false));
        assert!(
            !lands(session, 0, block, 3, false),
            "onto the drawing of frame 5"
        );
        assert!(lands(session, 0, block, 2, true));
        assert!(
            !lands(session, 0, block, 1, true),
            "a copy may not overlap its block"
        );
    }

    #[test]
    fn only_a_cel_with_something_to_pull_or_move_takes_drags() {
        let rect = Rect::from_min_size(Default::default(), eframe::egui::vec2(40.0, 30.0));
        let held = Span { start: 0, len: 2 };
        let handles = |frame, block, drawn, locked| {
            Handles::new(rect, 0, frame, block, drawn, locked).sense()
        };
        assert_eq!(handles(1, held, true, false), Sense::click_and_drag());
        assert_eq!(
            handles(1, held, true, true),
            Sense::click(),
            "a locked layer"
        );
        let empty = Span { start: 2, len: 1 };
        assert_eq!(
            handles(2, empty, false, false),
            Sense::click(),
            "an empty frame"
        );
        let long_empty = Span { start: 0, len: 3 };
        assert_eq!(handles(1, long_empty, false, false), Sense::click());
        assert_eq!(
            handles(2, long_empty, false, false),
            Sense::click_and_drag()
        );
    }
}
