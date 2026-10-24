//! ROLE: Where the workshop lies: a window over the whole screen, clear in the middle, with two
//! opaque columns docked to its left and right edges, framed as the font panel is.
//! INVARIANTS: The columns depend on the size of the screen alone, never on what they hold, so
//! nothing a column shows moves the other or the drawing between them. The middle always keeps
//! `MIN_MIDDLE` points: on a narrow screen the columns give up width, equally.

use eframe::egui::{self, Align2, Id, Rect, Sense, Ui, UiBuilder, Vec2};

use crate::fonts::{PANEL_BORDER, PANEL_MARGIN};

/// The width of a column, frame included, in points, where the screen has room for it: the width
/// the font panel had when the workshop was laid out beside it (460 points inside its frame).
const COLUMN_WIDTH: f32 = 478.0;

/// The least width the middle keeps between the columns, in points.
const MIN_MIDDLE: f32 = 160.0;

/// The least width of a column, in points, frame included: below it a column would overlap
/// the other, and the window is not that narrow (`layout::MIN_WINDOW`).
const MIN_COLUMN: f32 = 240.0;

/// The three parts of the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Columns {
    /// The settings, frame included.
    pub left: Rect,
    /// Where the drawing shows through.
    pub middle: Rect,
    /// The shade, the replacements, Cancel and Apply, frame included.
    pub right: Rect,
}

impl Columns {
    /// The columns of a screen of `screen`.
    pub fn of(screen: Rect) -> Self {
        let width = COLUMN_WIDTH
            .min((screen.width() - MIN_MIDDLE) / 2.0)
            .max(MIN_COLUMN);
        let left = Rect::from_min_max(screen.min, egui::pos2(screen.min.x + width, screen.max.y));
        let right = Rect::from_min_max(egui::pos2(screen.max.x - width, screen.min.y), screen.max);
        let middle = Rect::from_min_max(
            egui::pos2(left.right(), screen.min.y),
            egui::pos2(right.left().max(left.right()), screen.max.y),
        );
        Self {
            left,
            middle,
            right,
        }
    }
}

/// What the window over the screen gave back.
pub struct Shown<T> {
    pub inner: T,
    /// Whether this window is the topmost one, which takes Escape.
    pub on_top: bool,
}

/// The window over the whole screen, clear but for what `content` paints, holding the keys
/// and the pointer: nothing behind it is edited while it is open.
pub fn window<T>(ctx: &egui::Context, content: impl FnOnce(&mut Ui, Columns) -> T) -> Shown<T> {
    let id = Id::new("conversion_workshop");
    let modal = egui::Modal::new(id)
        .area(egui::Modal::default_area(id).anchor(Align2::LEFT_TOP, Vec2::ZERO))
        .backdrop_color(egui::Color32::TRANSPARENT)
        .frame(egui::Frame::NONE);
    let response = modal.show(ctx, |ui| {
        let screen = ctx.content_rect();
        ui.set_min_size(screen.size());
        content(ui, Columns::of(screen))
    });
    Shown {
        on_top: response.is_top_modal && !response.any_popup_open,
        inner: response.inner,
    }
}

/// The middle, which takes the clicks, the drags and the wheel over the drawing.
pub fn middle(ui: &mut Ui, columns: Columns) -> egui::Response {
    ui.allocate_rect(columns.middle, Sense::click_and_drag())
}

/// The height a button of one line takes: its text and its padding, at least `interact_size.y`.
///
/// WHY: a row sized lower than its buttons grows with each one, and egui centres each next
/// button on the taller row (they stand at several heights); at the bottom of a column the
/// buttons hang below the row, out of the column.
pub fn button_height(ui: &Ui) -> f32 {
    // Rounded up: a button lays its text out on whole pixels, a little taller than the style.
    (ui.text_style_height(&egui::TextStyle::Button) + 2.0 * ui.spacing().button_padding.y)
        .ceil()
        .max(ui.spacing().interact_size.y)
}

/// A column at `rect`, framed as the font panel is, holding `content` from its top.
pub fn column<T>(ui: &mut Ui, rect: Rect, content: impl FnOnce(&mut Ui) -> T) -> T {
    let style = ui.ctx().global_style();
    let visuals = &style.visuals;
    let frame = egui::Frame::new()
        .fill(visuals.window_fill())
        .stroke(egui::Stroke::new(
            PANEL_BORDER,
            visuals.window_stroke().color,
        ))
        .inner_margin(PANEL_MARGIN);
    let inner = rect.size() - Vec2::splat(2.0 * (PANEL_MARGIN + PANEL_BORDER));
    ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
        frame
            .show(ui, |ui| {
                ui.set_width(inner.x);
                ui.set_height(inner.y);
                content(ui)
            })
            .inner
    })
    .inner
}

#[cfg(test)]
mod tests {
    use eframe::egui::{pos2, vec2};

    use super::*;

    #[test]
    fn the_columns_keep_their_width_on_a_wide_screen_and_the_middle_lies_between() {
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(1600.0, 900.0));
        let columns = Columns::of(screen);
        assert_eq!(columns.left.width(), 478.0);
        assert_eq!(columns.right.width(), 478.0);
        assert_eq!(columns.left.left(), 0.0);
        assert_eq!(columns.right.right(), 1600.0);
        assert_eq!(columns.middle.left(), columns.left.right());
        assert_eq!(columns.middle.right(), columns.right.left());
        assert_eq!(columns.middle.height(), 900.0);
    }

    #[test]
    fn a_narrow_screen_keeps_a_middle_and_columns_of_equal_width() {
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(880.0, 560.0));
        let columns = Columns::of(screen);
        assert_eq!(columns.left.width(), columns.right.width());
        assert!(columns.middle.width() >= MIN_MIDDLE);
        assert!(columns.left.width() >= MIN_COLUMN);
    }
}
