//! The size bar of the top bar: `[+/-] 80 × 25 [+/-] cells · 640 × 400 px`. The two numbers are
//! typed, the step buttons add or remove one column on the right or one row at the bottom, and
//! the pixels are read off the size of a cell.

use std::time::Duration;

use asciitect_core::{Align, Anchor, CellGeometry, MAX_CANVAS, MAX_CELL_SIZE, StateId};
use eframe::egui::{self, Ui, vec2};

use crate::editor::{Editor, ResizePreview};
use crate::resize::{self, ResizePanel};
use crate::stepper;
pub use crate::stepper::steps_after;
use crate::widgets;
use asciitect_text::{Phrase, ToolText};

/// The part of the drawing that stays put when a column or a row is added or removed: the
/// top left, so that the canvas grows and shrinks on the right and at the bottom.
const KEPT: Anchor = Anchor {
    h: Align::Start,
    v: Align::Start,
};

/// Size of a step button, in points: two of them stand over one another beside a number.
const STEP_SIZE: egui::Vec2 = vec2(16.0, 13.0);

/// The most digits of a size: `MAX_CANVAS` has four.
const DIGITS: usize = 4;

/// The side of the canvas a number or a step button is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    Columns = 0,
    Rows = 1,
}

impl Axis {
    /// The accessible name of its number.
    fn name(self) -> String {
        match self {
            Self::Columns => ToolText::ColumnsField.to_string(),
            Self::Rows => ToolText::RowsField.to_string(),
        }
    }

    fn of(self, size: (u32, u32)) -> u32 {
        match self {
            Self::Columns => size.0,
            Self::Rows => size.1,
        }
    }

    fn with(self, size: (u32, u32), value: u32) -> (u32, u32) {
        match self {
            Self::Columns => (value, size.1),
            Self::Rows => (size.0, value),
        }
    }

    /// The size of the other side.
    fn other(self, size: (u32, u32)) -> u32 {
        match self {
            Self::Columns => size.1,
            Self::Rows => size.0,
        }
    }
}

/// One of the four step buttons: add or remove a column or a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub axis: Axis,
    pub grow: bool,
}

impl Step {
    const ALL: [Step; 4] = [
        Step::new(Axis::Columns, true),
        Step::new(Axis::Columns, false),
        Step::new(Axis::Rows, true),
        Step::new(Axis::Rows, false),
    ];

    const fn new(axis: Axis, grow: bool) -> Self {
        Self { axis, grow }
    }

    /// The name of the button, which says what it does.
    pub fn name(self) -> ToolText {
        match (self.axis, self.grow) {
            (Axis::Columns, true) => ToolText::AddColumn,
            (Axis::Columns, false) => ToolText::RemoveColumn,
            (Axis::Rows, true) => ToolText::AddRow,
            (Axis::Rows, false) => ToolText::RemoveRow,
        }
    }
}

/// What bounds the size of the drawing besides each side: the cells it holds are layers ×
/// frames × columns × rows, and that product has a budget.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Room {
    pub layers: usize,
    pub frames: usize,
    pub budget: u64,
}

impl Room {
    /// The most columns or rows `axis` can have, the other side being as `size` says.
    pub fn largest(&self, axis: Axis, size: (u32, u32)) -> u32 {
        let per_line = (self.layers as u64)
            .saturating_mul(self.frames as u64)
            .saturating_mul(u64::from(axis.other(size)));
        let by_budget = self.budget.checked_div(per_line).unwrap_or(u64::MAX);
        by_budget.min(u64::from(MAX_CANVAS)) as u32
    }

    /// Why `step` cannot be taken from a canvas of `size`, or `None` when it can.
    pub fn why_not(&self, step: Step, size: (u32, u32)) -> Option<ToolText> {
        let value = step.axis.of(size);
        if !step.grow {
            return (value <= 1).then_some(ToolText::SizeAtLeast);
        }
        if value >= MAX_CANVAS {
            return Some(ToolText::SizeAtMost { max: MAX_CANVAS });
        }
        (value >= self.largest(step.axis, size))
            .then_some(ToolText::SizeAtLimit { limit: self.budget })
    }

    /// The size after `step` was taken `times` from `size`, kept within the limits.
    pub fn after(&self, step: Step, size: (u32, u32), times: u32) -> (u32, u32) {
        let value = step.axis.of(size);
        let moved = if step.grow {
            let most = self.largest(step.axis, size).max(value);
            value.saturating_add(times).min(most)
        } else {
            value.saturating_sub(times).max(1)
        };
        step.axis.with(size, moved)
    }
}

/// A step button held down: the size it asks for is shown as a preview and applied, as one
/// undo step, when it is let go.
#[derive(Clone, Copy, Debug)]
pub struct Hold {
    step: Step,
    /// The time the button was pressed, in seconds of the window's clock.
    pub since: f64,
    from: (u32, u32),
    /// The state of the document when the button was pressed.
    state: StateId,
    /// The size the canvas will have when the button is let go.
    pub target: (u32, u32),
}

/// What the size bar keeps between frames: the number being typed and the button being held.
#[derive(Default)]
pub struct SizeBar {
    /// What is typed in the number of each side, columns then rows.
    typing: [Option<String>; 2],
    hold: Option<Hold>,
}

impl SizeBar {
    /// Whether a number is being typed.
    pub fn is_typing(&self) -> bool {
        self.typing.iter().any(Option::is_some)
    }

    /// The size a held step button asks for, while one is held.
    pub fn held(&self) -> Option<(u32, u32)> {
        self.hold.map(|hold| hold.target)
    }

    /// The step button being held, if any.
    pub fn hold(&self) -> Option<Hold> {
        self.hold
    }
}

/// One step button, drawn as a plus or a minus. Returns whether it is pressed right now, and
/// whether it was clicked. A button that cannot act is greyed and says why.
fn step_button(ui: &mut Ui, step: Step, why_not: Option<ToolText>, held: bool) -> (bool, bool) {
    stepper::step_button(
        ui,
        STEP_SIZE,
        &step.name().show(),
        step.grow,
        why_not.map(|reason| reason.to_string()),
        None,
        held,
    )
}

/// The field of a number, `shown` when it is not being typed. Returns the size asked for once
/// Enter was pressed or the field was left; Escape gives the typing up.
fn number_field(ui: &mut Ui, bar: &mut SizeBar, axis: Axis, shown: u32) -> Option<u32> {
    stepper::number_field(
        ui,
        &mut bar.typing[axis as usize],
        axis.name(),
        DIGITS,
        shown,
        &(1..=MAX_CANVAS),
    )
}

/// The size bar: step buttons and numbers, then the cell shape button and the size in pixels.
/// While a step button is held, or the cell shape panel is open, the editor previews the size
/// and the cell shape that would result.
pub fn show(ui: &mut Ui, editor: &mut Editor, panel: &mut ResizePanel) {
    let doc = editor.session.doc();
    let size = (doc.cols(), doc.rows());
    let room = Room {
        layers: doc.layers().len(),
        frames: doc.frames().len(),
        budget: editor.session.cell_budget(),
    };
    let shown = panel.bar.held().unwrap_or(size);
    let held = panel.bar.hold.map(|hold| hold.step);
    // Close together: the bar must fit beside the name and the zoom in the smallest window.
    let (pressed, clicked, columns, rows) = ui
        .scope(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let mut pressed = None;
            let mut clicked = None;
            let mut step_pair = |ui: &mut Ui, axis: Axis| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    for step in Step::ALL.into_iter().filter(|step| step.axis == axis) {
                        let (down, click) =
                            step_button(ui, step, room.why_not(step, shown), held == Some(step));
                        pressed = pressed.or(down.then_some(step));
                        clicked = clicked.or(click.then_some(step));
                    }
                });
            };
            step_pair(ui, Axis::Columns);
            let columns = number_field(ui, &mut panel.bar, Axis::Columns, shown.0);
            ui.label(ToolText::SizeTimes.show());
            let rows = number_field(ui, &mut panel.bar, Axis::Rows, shown.1);
            step_pair(ui, Axis::Rows);
            ui.label(ToolText::SizeCells.show());
            let geometry = CellGeometry::of(&editor.session.doc().font, editor.shown_shape());
            let (w, h) = geometry.image_size(shown.0, shown.1);
            widgets::steady_label_left(
                ui,
                ToolText::SizePixels { w, h }.show(),
                &[widest_pixels()],
            )
            .on_hover_text(ToolText::CanvasSize.show());
            resize::shape_button(ui, editor, panel);
            (pressed, clicked, columns, rows)
        })
        .inner;

    // A typed number is a step of its own, done before a press that may have ended it: the
    // button then goes on from the size that was typed.
    let typed = columns
        .map(|value| (value, size.1))
        .or(rows.map(|value| (size.0, value)));
    if let Some((cols, rows)) = typed {
        resize_to(ui, editor, (cols, rows));
    }
    let size = {
        let doc = editor.session.doc();
        (doc.cols(), doc.rows())
    };
    let now = ui.input(|i| i.time);
    let bar = &mut panel.bar;
    // A size changed from outside (an undo, a redo) ends the hold: it goes on from nothing.
    let state = editor.session.state_id();
    let stale = bar
        .hold
        .is_some_and(|hold| hold.from != size || hold.state != state);
    if stale {
        bar.hold = None;
    }
    let pressed = pressed.filter(|_| !stale);
    let mut apply = None;
    match (pressed, bar.hold) {
        (Some(step), Some(hold)) if hold.step == step => {
            let times = steps_after(now - hold.since);
            let target = room.after(step, hold.from, times);
            bar.hold = Some(Hold { target, ..hold });
        }
        (_, Some(hold)) => {
            // Let go, or left for another button: what was asked for is done now, in one step.
            apply = Some(hold.target);
            bar.hold = None;
        }
        (Some(step), None) => {
            bar.hold = Some(Hold {
                step,
                since: now,
                from: size,
                state,
                target: room.after(step, size, 1),
            });
        }
        // A click that was no press: the keyboard.
        (None, None) => apply = clicked.map(|step| room.after(step, size, 1)),
    }
    if bar.hold.is_some() {
        ui.ctx().request_repaint_after(Duration::from_millis(50));
    }
    if let Some(target) = apply {
        resize_to(ui, editor, target);
    }
    publish_preview(editor, panel);
}

/// The text of the size in pixels at its widest: the most columns and rows of the biggest cells.
/// The readout keeps room for it, so that a size gaining a digit moves nothing.
fn widest_pixels() -> String {
    let side = u64::from(MAX_CANVAS) * u64::from(MAX_CELL_SIZE);
    ToolText::SizePixels { w: side, h: side }
        .show()
        .into_owned()
}

/// Gives the canvas the size `target` as one undo step, if it is another size.
fn resize_to(ui: &Ui, editor: &mut Editor, target: (u32, u32)) {
    let doc = editor.session.doc();
    if target == (doc.cols(), doc.rows()) {
        return;
    }
    editor.resize(target.0, target.1, KEPT).ok();
    // The canvas was laid out for the old size: draw it again.
    ui.ctx().request_repaint();
}

/// Tells the editor which size to preview: the one the open cell shape panel shows, else the one
/// a held step button asks for. A handle drag owns the preview while it lasts.
fn publish_preview(editor: &mut Editor, panel: &ResizePanel) {
    let doc = editor.session.doc();
    if panel.open {
        editor.resize_preview = Some(ResizePreview {
            cols: doc.cols(),
            rows: doc.rows(),
            anchor: Anchor::CENTER,
            shape: resize::shape_of(panel.square),
        });
    } else if let Some((cols, rows)) = panel.bar.held() {
        editor.resize_preview = Some(ResizePreview {
            cols,
            rows,
            anchor: KEPT,
            shape: doc.cell_shape(),
        });
    } else if editor.handle_drag.is_none() {
        editor.resize_preview = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: Room = Room {
        layers: 2,
        frames: 3,
        budget: 6 * 100,
    };

    #[test]
    fn the_budget_bounds_each_side_by_the_other() {
        // 6 cels of 10 x 10 = 600 cells: 10 wide at most for 10 rows, 100 for one row.
        assert_eq!(ROOM.largest(Axis::Columns, (10, 10)), 10);
        assert_eq!(ROOM.largest(Axis::Columns, (10, 1)), 100);
        assert_eq!(ROOM.largest(Axis::Rows, (5, 10)), 20);
        let roomy = Room {
            budget: 50_000_000,
            ..ROOM
        };
        assert_eq!(roomy.largest(Axis::Columns, (10, 1)), MAX_CANVAS);
    }

    #[test]
    fn a_step_cannot_pass_a_limit_and_says_why() {
        let step = |axis, grow| Step::new(axis, grow);
        assert_eq!(
            ROOM.why_not(step(Axis::Columns, false), (1, 4)),
            Some(ToolText::SizeAtLeast)
        );
        assert_eq!(ROOM.why_not(step(Axis::Rows, false), (1, 4)), None);
        assert_eq!(
            ROOM.why_not(step(Axis::Columns, true), (10, 10)),
            Some(ToolText::SizeAtLimit { limit: 600 })
        );
        assert_eq!(ROOM.why_not(step(Axis::Columns, true), (9, 10)), None);
        let roomy = Room {
            budget: u64::MAX,
            ..ROOM
        };
        assert_eq!(
            roomy.why_not(step(Axis::Rows, true), (4, MAX_CANVAS)),
            Some(ToolText::SizeAtMost { max: MAX_CANVAS })
        );
        assert_eq!(
            roomy.why_not(step(Axis::Rows, true), (4, MAX_CANVAS - 1)),
            None
        );
    }

    #[test]
    fn many_steps_stop_at_the_limits() {
        let add = Step::new(Axis::Columns, true);
        let remove = Step::new(Axis::Rows, false);
        assert_eq!(ROOM.after(add, (4, 10), 3), (7, 10));
        assert_eq!(ROOM.after(add, (4, 10), 99), (10, 10));
        assert_eq!(ROOM.after(add, (10, 10), 5), (10, 10));
        assert_eq!(ROOM.after(remove, (4, 10), 3), (4, 7));
        assert_eq!(ROOM.after(remove, (4, 10), 99), (4, 1));
    }

    #[test]
    fn the_sides_of_a_size_are_read_and_set_by_axis() {
        assert_eq!(Axis::Columns.of((3, 7)), 3);
        assert_eq!(Axis::Rows.of((3, 7)), 7);
        assert_eq!(Axis::Columns.with((3, 7), 9), (9, 7));
        assert_eq!(Axis::Rows.with((3, 7), 9), (3, 9));
        assert_eq!(Axis::Columns.other((3, 7)), 7);
        assert_eq!(Axis::Rows.other((3, 7)), 3);
    }
}
