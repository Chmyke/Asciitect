//! The small bar that floats by the selection while there is one: flip and turn it, and lay or
//! drop a floating paste. It lies over the canvas, so it moves nothing when it comes and goes.
//! It keeps off the drawing when it can, so that it never hides a cell one may want to click:
//! in the margin under the drawing, in line with the selection; over the drawing when the margin
//! below is too narrow; when neither margin has room (a drawing fitted to a small window, or
//! zoomed), at the edge of the canvas away from the selection, never beside where one works.

use asciitect_text::{BarText, CommonText, Phrase, ToolText};
use eframe::egui::{self, Align2, Pos2, Rect, Ui, pos2};

use crate::editor::Editor;
use crate::icons::{self, Icon};
use crate::resize::HANDLE_GUTTER;
use crate::shortcuts::Action;
use crate::{bars, theme, view};

/// The buttons that flip and turn the selection, in their order on the bar.
const TURNS: [(Icon, Action); 4] = [
    (Icon::FlipHorizontal, Action::FlipHorizontal),
    (Icon::FlipVertical, Action::FlipVertical),
    (Icon::RotateRight, Action::RotateRight),
    (Icon::RotateLeft, Action::RotateLeft),
];

/// The label of the button that lays a floating paste, and the key that does the same.
const APPLY: (Icon, CommonText, BarText, egui::Key) = (
    Icon::Apply,
    CommonText::Apply,
    BarText::WhatApplyPaste,
    egui::Key::Enter,
);

/// The label of the button that drops a floating paste, and the key that does the same.
const CANCEL: (Icon, CommonText, BarText, egui::Key) = (
    Icon::Cancel,
    CommonText::Cancel,
    BarText::WhatCancelPaste,
    egui::Key::Escape,
);

/// Side of the buttons of the bar, in points.
const BUTTON: f32 = 28.0;

/// The bar's inner margin, in points.
const MARGIN: i8 = 3;

/// Room between the selection and the bar, and between the bar and the edge of the canvas.
const GAP: f32 = 6.0;

/// Height of the bar: its buttons and its margins.
pub const HEIGHT: f32 = BUTTON + 2.0 * MARGIN as f32;

/// Where the bar goes for a selection drawn over `selection`, of a drawing shown over `image`, on
/// a canvas `area`: the point it hangs from and the side of the bar that point is. In line with
/// the selection: under the drawing, past the resize handles; else over it; else at the bottom of
/// the canvas for a selection in its upper half, at its top for one in its lower half.
pub fn place(selection: Rect, image: Rect, area: Rect) -> (Pos2, Align2) {
    let x = selection.center().x;
    let margin = HANDLE_GUTTER + GAP;
    if image.bottom() + margin + HEIGHT <= area.bottom() - GAP {
        (pos2(x, image.bottom() + margin), Align2::CENTER_TOP)
    } else if image.top() - margin - HEIGHT >= area.top() + GAP {
        (pos2(x, image.top() - margin), Align2::CENTER_BOTTOM)
    } else if selection.center().y < area.center().y {
        (pos2(x, area.bottom() - GAP), Align2::CENTER_BOTTOM)
    } else {
        (pos2(x, area.top() + GAP), Align2::CENTER_TOP)
    }
}

/// Shows the bar by the selection drawn in `image` on the canvas `area`, when there is a
/// selection the bar can act on and the canvas takes gestures. Returns the turn asked for.
pub fn show(ui: &Ui, editor: &mut Editor, area: Rect, image: Rect, active: bool) -> Option<Action> {
    let before = editor.selection_bar.take();
    let session = &editor.session;
    if !active || !(session.can_turn_selection() || session.has_floating_selection()) {
        return None;
    }
    let outline = session.selection_outline()?.bounds();
    let doc = session.doc();
    let (cols, rows) = (doc.cols(), doc.rows());
    let selection = view::cells_rect(
        image, cols, rows, outline.x, outline.y, outline.w, outline.h,
    )
    .intersect(area);
    let (at, pivot) = place(selection, image, area);
    let mut asked = None;
    // text-ok: the id of an area
    let shown = egui::Area::new(egui::Id::new("selection_bar"))
        .order(egui::Order::Foreground)
        // The bar takes the drags over it: its buttons only sense clicks, and a press on one
        // would otherwise start a drag on the canvas under it.
        .sense(egui::Sense::DRAG)
        .fixed_pos(at)
        .pivot(pivot)
        .constrain_to(area.shrink(GAP))
        .show(ui.ctx(), |ui| {
            egui::Frame::NONE
                .fill(theme::CARD)
                .stroke((1.0, theme::LINE))
                .corner_radius(6.0)
                .inner_margin(egui::Margin::same(MARGIN))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        ui.set_min_height(BUTTON);
                        let turnable = editor.session.can_turn_selection();
                        for (icon, action) in TURNS {
                            if bars::action_button_sized(ui, icon, BUTTON, action, false, turnable)
                            {
                                asked = Some(action);
                            }
                        }
                        let floating = editor.session.has_floating_selection();
                        if floating {
                            ui.separator();
                            if icon_button(ui, APPLY) {
                                editor.session.commit_floating();
                            }
                            if icon_button(ui, CANCEL) {
                                editor.session.cancel_selection_gesture();
                            }
                        }
                    });
                });
        })
        .response;
    shown.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Other, true, ToolText::SelectionBar.show())
    });
    // The area is placed with the size it had in the last frame: a bar that changed size (Apply
    // and Cancel come with a floating paste) is placed right in the next one, asked for now.
    if before.is_none_or(|before| before.size() != shown.rect.size()) {
        ui.ctx().request_repaint();
    }
    editor.selection_bar = Some(shown.rect);
    asked
}

/// An icon named `name` that says what it does and its key. Returns whether it was clicked.
fn icon_button(
    ui: &mut Ui,
    (icon, name, what, key): (Icon, CommonText, BarText, egui::Key),
) -> bool {
    let name = name.show();
    let key = crate::shortcuts::key_name(key);
    let tip = crate::shortcuts::tip(&name, &what.show(), Some(&key));
    icons::button_sized(ui, icon, BUTTON, &name, &tip, false, true).clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: Rect = Rect {
        min: pos2(0.0, 0.0),
        max: pos2(600.0, 400.0),
    };

    /// A drawing smaller than the canvas, with room in both margins.
    const SMALL: Rect = Rect {
        min: pos2(100.0, 100.0),
        max: pos2(500.0, 300.0),
    };

    /// A zoomed drawing, past every edge of the canvas.
    const ZOOMED: Rect = Rect {
        min: pos2(-100.0, -100.0),
        max: pos2(700.0, 500.0),
    };

    fn selection(top: f32, bottom: f32) -> Rect {
        Rect::from_min_max(pos2(120.0, top), pos2(200.0, bottom))
    }

    #[test]
    fn the_bar_goes_under_the_drawing_in_line_with_the_selection() {
        let below = SMALL.bottom() + HANDLE_GUTTER + GAP;
        assert_eq!(
            place(selection(150.0, 170.0), SMALL, AREA),
            (pos2(160.0, below), Align2::CENTER_TOP)
        );
    }

    #[test]
    fn the_bar_goes_over_the_drawing_when_the_margin_below_is_too_narrow() {
        let image = Rect::from_min_max(pos2(100.0, 100.0), pos2(500.0, 380.0));
        let above = image.top() - HANDLE_GUTTER - GAP;
        assert_eq!(
            place(selection(150.0, 170.0), image, AREA),
            (pos2(160.0, above), Align2::CENTER_BOTTOM)
        );
    }

    #[test]
    fn without_a_margin_the_bar_goes_to_the_edge_away_from_the_selection() {
        assert_eq!(
            place(selection(50.0, 90.0), ZOOMED, AREA),
            (pos2(160.0, 394.0), Align2::CENTER_BOTTOM)
        );
        assert_eq!(
            place(selection(300.0, 390.0), ZOOMED, AREA),
            (pos2(160.0, 6.0), Align2::CENTER_TOP)
        );
    }
}
