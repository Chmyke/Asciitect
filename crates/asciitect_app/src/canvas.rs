//! The drawing area: shows the current frame and turns pointer gestures into session calls.

use asciitect_core::{Button, Dirty, ViewId};
use asciitect_render::Image;
use eframe::egui::{
    self, Color32, CursorIcon, Event, Key, MouseWheelUnit, PointerButton, Pos2, Rect, Response,
    Sense, Stroke, StrokeKind, TextureFilter, TextureHandle, TextureOptions, TextureWrapMode, Ui,
    Vec2, WidgetInfo, WidgetType, pos2,
};

use crate::editor::Editor;
use crate::frame::{Display, Update, display, update_for};
use crate::view::{self, View};
use crate::{resize, theme};

/// Shown instead of a canvas that cannot be drawn: one of its cels does not match it, which no
/// file read gives (a canvas too large for one texture is shown reduced).
pub const CANNOT_DISPLAY: &str = "This canvas cannot be displayed. It can still be saved.";

/// Crisp pixels when the image is enlarged, averaged pixels when it is reduced below 1:1.
pub const CANVAS_TEXTURE: TextureOptions = TextureOptions {
    magnification: TextureFilter::Nearest,
    minification: TextureFilter::Linear,
    wrap_mode: TextureWrapMode::ClampToEdge,
    mipmap_mode: Some(TextureFilter::Linear),
};

/// The onion skin's own account of the session's changes.
const ONION_VIEW: ViewId = ViewId(1);

/// The current frame as a texture, kept in step with the session.
#[derive(Default)]
pub struct Surface {
    pub onion: bool,
    onion_texture: Option<TextureHandle>,
    /// How the frame was shown when the onion texture was last filled.
    onion_display: Option<Display>,
    texture: Option<TextureHandle>,
    /// How the frame was shown when the texture was last filled.
    shown: Option<Display>,
    pub grid: bool,
    pub transparency: bool,
    preview_sheet: crate::glyphs::GlyphSheet,
    /// The picture laid under the cells.
    reference: crate::reference::ReferenceTexture,
}

impl Surface {
    /// Uploads what changed since the last call, with the cells in the shape the editor shows.
    /// Returns the image size in pixels at scale 1; the texture may hold it reduced (see
    /// `frame::display`).
    pub fn sync(&mut self, ctx: &egui::Context, editor: &mut Editor) -> Option<(u32, u32)> {
        let max_side = u32::try_from(ctx.input(|i| i.max_texture_side)).unwrap_or(u32::MAX);
        let dirty = editor.session.take_dirty();
        let onion_changes = editor.session.take_changes(ONION_VIEW);
        let shape = editor.shown_shape();
        let doc = editor.session.doc();
        let shown = display(doc, shape, max_side);
        // A first texture, or a canvas shown at another size or in other cells, needs the whole
        // image.
        let dirty = if self.texture.is_none() || self.shown != Some(shown) {
            Dirty::All
        } else {
            dirty
        };
        self.shown = Some(shown);
        let frame = editor.session.frame();
        if !self.onion {
            self.onion_texture = None;
        } else if self.onion_texture.is_none()
            || self.onion_display != Some(shown)
            || onion_changes == Dirty::All
        {
            self.onion_display = Some(shown);
            self.onion_texture = crate::animation::onion_image(doc, frame, shape, shown.step)
                .map(|image| ctx.load_texture("onion-skin", color_image(&image), CANVAS_TEXTURE));
        } else if let Some(texture) = &mut self.onion_texture {
            // Only the cells that changed: the overlay of a region depends on that region alone.
            for rect in onion_changes.regions(doc.cols(), doc.rows()) {
                if let Some((x, y, image)) =
                    crate::animation::onion_region(doc, frame, rect, shape, shown.step)
                {
                    texture.set_partial(
                        [x as usize, y as usize],
                        color_image(&image),
                        CANVAS_TEXTURE,
                    );
                }
            }
        }
        match update_for(doc, shape, frame, dirty, shown.step) {
            Some(Update::Full(image)) => match &mut self.texture {
                Some(texture) => texture.set(color_image(&image), CANVAS_TEXTURE),
                None => {
                    let image = color_image(&image);
                    let texture = ctx.load_texture("canvas", image, CANVAS_TEXTURE);
                    self.texture = Some(texture);
                }
            },
            Some(Update::Patch { x, y, image }) => {
                if let Some(texture) = &mut self.texture {
                    let at = [x as usize, y as usize];
                    texture.set_partial(at, color_image(&image), CANVAS_TEXTURE);
                }
            }
            Some(Update::Patches(patches)) => {
                if let Some(texture) = &mut self.texture {
                    for patch in patches {
                        texture.set_partial(
                            [patch.x as usize, patch.y as usize],
                            color_image(&patch.image),
                            CANVAS_TEXTURE,
                        );
                    }
                }
            }
            Some(Update::Nothing) => {}
            // The document cannot be drawn (a broken cel): nothing is shown.
            None => {
                self.texture = None;
                self.shown = None;
                return None;
            }
        }
        Some(shown.size)
    }
}

pub(crate) fn color_image(image: &Image) -> egui::ColorImage {
    let size = [image.width as usize, image.height as usize];
    egui::ColorImage::from_rgba_unmultiplied(size, &image.rgba)
}

/// Shows the canvas in the rest of `ui` and forwards gestures to the session, unless
/// `editable` is false: a click that dismisses a panel must not also draw.
pub fn show(ui: &mut Ui, editor: &mut Editor, surface: &mut Surface, editable: bool) {
    let Some((width, height)) = surface.sync(ui.ctx(), editor) else {
        editor.hover = None;
        crate::reference::let_go(ui, editor);
        ui.centered_and_justified(|ui| ui.label(CANNOT_DISPLAY));
        return;
    };
    let (area, response) = ui.allocate_exact_size(ui.available_size(), Sense::drag());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Other, true, "Canvas"));
    editor.canvas_area = Some(area);
    let ppp = ui.ctx().pixels_per_point();
    let image_px = Vec2::new(width as f32, height as f32);
    // Panels settle their sizes during the first pass: fit once the canvas area is final.
    // The handles sit around the image: leave them room, or they would fall outside the area.
    // Panels over the sides of the canvas leave the rest: the drawing is fitted there.
    if editor.fit_pending && ui.ctx().cumulative_pass_nr() > 0 {
        let visible = view::uncovered(area, editor.overlay_right, editor.overlay_left);
        let room = visible.size() - Vec2::splat(2.0 * resize::HANDLE_GUTTER);
        editor.view = View {
            zoom: view::fit(room, image_px, ppp),
            pan: visible.center() - area.center(),
        };
        editor.fit_pending = false;
    }
    let panning = zoom_and_pan(ui, &response, editor, area, image_px, ppp);
    let image = editor.view.image_rect(area, image_px, ppp);
    let (cols, rows) = (editor.session.doc().cols(), editor.session.doc().rows());
    editor.hover = response
        .hover_pos()
        .map(|pos| view::cell_at(image, cols, rows, pos));
    let mut hovered_handle = None;
    if editable && !panning {
        // The Reference tool takes the left button over the reference; the cells get the rest.
        if !crate::reference::gestures(ui, &response, editor, image) {
            gestures(ui, &response, editor, image);
        }
    } else {
        // A drag of the reference lasts only while the canvas follows it.
        crate::reference::let_go(ui, editor);
    }
    if editable {
        hovered_handle = resize::handles(ui, editor, area, image);
    }
    if response.hovered() {
        let icon = if panning {
            CursorIcon::Grabbing
        } else {
            editable
                .then(|| crate::reference::cursor(ui, editor, image))
                .flatten()
                .unwrap_or(CursorIcon::Crosshair)
        };
        ui.ctx().set_cursor_icon(icon);
    }
    let painter = ui.painter_at(area);
    paint(ui, &painter, area, image, editor, surface);
    if editable {
        crate::reference::paint_handles(&painter, editor, image);
        resize::paint_handles(&painter, editor, area, image, hovered_handle);
    }
}

/// Wheel travel, in points, that makes one zoom step on smooth wheels and trackpads.
const POINTS_PER_STEP: f32 = 50.0;

/// Zoom steps asked by the wheel events of a frame. A whole wheel notch, a line or a page, is
/// one step; smooth travel in points, and the fractions of a notch that high-resolution wheels
/// and touchpads report on Windows, add up in `rest` and make one step every
/// `POINTS_PER_STEP`, `rest` keeping what is left.
/// Events without vertical travel, like a sideways swipe, ask for nothing; so do travels that
/// are not finite, which would otherwise leave `rest` broken for good.
fn wheel_steps(events: &[Event], rest: &mut f32) -> i64 {
    let mut steps: i64 = 0;
    for event in events {
        let Event::MouseWheel { unit, delta, .. } = event else {
            continue;
        };
        if delta.y == 0.0 || !delta.y.is_finite() {
            continue;
        }
        let points = match unit {
            // Whole notches are steps of their own; only a fraction joins `rest`.
            MouseWheelUnit::Line | MouseWheelUnit::Page => {
                steps = steps.saturating_add(delta.y.trunc() as i64);
                delta.y.fract() * POINTS_PER_STEP
            }
            MouseWheelUnit::Point => delta.y,
        };
        *rest += points;
        // Rounded toward zero.
        let whole = (*rest / POINTS_PER_STEP).trunc();
        *rest -= whole * POINTS_PER_STEP;
        // A travel near the largest float overflows the subtraction above.
        if !rest.is_finite() {
            *rest = 0.0;
        }
        steps = steps.saturating_add(whole as i64);
    }
    steps
}

/// Wheel zoom around the pointer; middle-button drag, or Space with the left button, pans.
/// Space pans only while egui drags the left button: after a tap of the other button ended that
/// drag, the stroke goes on and Space waits for the next press. Returns whether it pans. The
/// conversion workshop, which lies over the canvas, moves the view with it too.
pub(crate) fn zoom_and_pan(
    ui: &Ui,
    response: &Response,
    editor: &mut Editor,
    area: Rect,
    image_px: Vec2,
    ppp: f32,
) -> bool {
    if let Some(pointer) = response.hover_pos() {
        let steps = ui.input(|i| wheel_steps(&i.events, &mut editor.wheel));
        if steps != 0 {
            let mut zoom = editor.view.zoom;
            // The scale is short: stop at its end rather than walk every step of a huge travel.
            for _ in 0..steps.unsigned_abs() {
                let next = if steps > 0 {
                    view::zoom_in(zoom)
                } else {
                    view::zoom_out(zoom)
                };
                if next == zoom {
                    break;
                }
                zoom = next;
            }
            editor.view.zoom_to(zoom, pointer, area);
        }
    }
    let space = ui.input(|i| i.key_down(Key::Space)) && !editor.session.accepts_text();
    let panning = response.dragged_by(PointerButton::Middle)
        || (space && response.dragged_by(PointerButton::Primary));
    if panning {
        editor.view.pan += response.drag_delta();
    }
    editor.view.clamp_pan(area.size(), image_px, ppp);
    panning
}

/// The egui button of a session button.
fn egui_button(button: Button) -> PointerButton {
    match button {
        Button::Left => PointerButton::Primary,
        Button::Right => PointerButton::Secondary,
    }
}

/// Left- and right-button presses on the canvas start `pointer_down_by` gestures; the button
/// that leads one drags and ends it, followed through the pointer itself rather than egui's
/// widget drag, which any release ends. A release the canvas did not see (while it panned, or
/// was not editable) ends the gesture where the pointer is; when the button is pressed again in
/// the frame that finds it, the old gesture is cancelled instead, never stretched to the press.
fn gestures(ui: &Ui, response: &Response, editor: &mut Editor, image: Rect) {
    let pos: Option<Pos2> = response
        .interact_pointer_pos()
        .or_else(|| ui.input(|i| i.pointer.latest_pos()));
    let Some(pos) = pos else {
        return;
    };
    let doc = editor.session.doc();
    let (x, y) = view::cell_at(image, doc.cols(), doc.rows(), pos);
    let session = &mut editor.session;
    let pointer = ui.input(|i| i.pointer.clone());
    if let Some(lead) = session.gesture_button() {
        let button = egui_button(lead);
        if pointer.button_pressed(button) {
            // Its release came before this press, at a point the canvas never saw.
            session.cancel_pointer_gesture();
        } else if pointer.button_down(button) {
            session.pointer_drag(x, y);
        } else {
            session.pointer_up_by(lead, x, y);
        }
    }
    // The session ignores a press while the other button leads.
    for button in [Button::Left, Button::Right] {
        let pressed = egui_button(button);
        // egui restarts its drag at any press while a button is held, and `drag_started_by`
        // only asks that `pressed` be down: only a press of this very button starts its gesture.
        if response.drag_started_by(pressed) && pointer.button_pressed(pressed) {
            session.pointer_down_by(button, x, y);
        } else if response.hovered()
            && pointer.button_pressed(pressed)
            && pointer.button_released(pressed)
        {
            // A press and release inside one frame: egui reports no drag at all.
            session.pointer_down_by(button, x, y);
            session.pointer_up_by(button, x, y);
        }
    }
}

fn paint(
    ui: &mut Ui,
    painter: &egui::Painter,
    area: Rect,
    image: Rect,
    editor: &Editor,
    surface: &mut Surface,
) {
    painter.rect_filled(area, 0.0, theme::BG);
    // Transparent cells show what lies under them: the card color, the checkerboard, the
    // reference. The previews show it under their empty cells too.
    let ground = crate::reference::Ground {
        transparency: surface.transparency,
        reference: surface.reference.shown(ui.ctx(), image, editor),
    };
    ground.paint(painter, image);
    if let Some(texture) = &surface.texture {
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        painter.image(texture.id(), image, uv, Color32::WHITE);
    }
    if let Some(texture) = &surface.onion_texture {
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        painter.image(texture.id(), image, uv, Color32::WHITE);
    }
    painter.rect_stroke(
        image,
        0.0,
        Stroke::new(1.0, theme::LINE),
        StrokeKind::Outside,
    );
    let session = &editor.session;
    let (cols, rows) = (session.doc().cols(), session.doc().rows());
    let cells = |x, y, w, h| view::cells_rect(image, cols, rows, x, y, w, h);
    let mut paint_ui = ui.new_child(egui::UiBuilder::new().max_rect(area));
    paint_ui.set_clip_rect(area);
    crate::canvas_overlay::gesture(
        &paint_ui,
        painter,
        image,
        editor,
        &mut surface.preview_sheet,
        &ground,
    );
    if surface.grid {
        crate::canvas_overlay::grid(painter, image, cols, rows);
    }
    if let Some(outline) = session.selection_outline() {
        let rect = cells(outline.x, outline.y, outline.w, outline.h);
        painter.rect_stroke(
            rect,
            0.0,
            Stroke::new(1.0, theme::BLUE),
            StrokeKind::Outside,
        );
    }
    if let Some(cursor) = session.text_cursor().filter(|_| session.accepts_text()) {
        let rect = cells(cursor.x, cursor.y, 1, 1);
        painter.rect_stroke(rect, 0.0, Stroke::new(2.0, theme::BLUE), StrokeKind::Inside);
    }
    if let Some(preview) = editor.resize_preview {
        // The new canvas, placed over the old one: the anchor decides how they line up.
        let (x, y, w, h) = preview.cells((cols, rows));
        let rect = cells(x, y, w, h);
        crate::canvas_overlay::shade_cropped(painter, image, rect);
        let corners = [
            rect.left_top(),
            rect.right_top(),
            rect.right_bottom(),
            rect.left_bottom(),
            rect.left_top(),
        ];
        painter.extend(egui::Shape::dashed_line(
            &corners,
            Stroke::new(1.0, theme::BLUE),
            4.0,
            4.0,
        ));
    }
    if let Some((x, y)) = editor.hover {
        let rect = cells(x, y, 1, 1);
        painter.rect_stroke(rect, 0.0, Stroke::new(1.0, theme::DIM), StrokeKind::Inside);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::ResizePreview;
    use crate::test_fonts::tall_font;
    use asciitect_core::{Anchor, CellShape};

    /// Takes the canvas texture changes egui would send to the graphics card, with the
    /// filters each one asks for.
    fn deltas(ctx: &egui::Context) -> Vec<(Option<[usize; 2]>, [usize; 2], TextureOptions)> {
        let mut delta = ctx.tex_manager().write().take_delta();
        let found = delta
            .set
            .iter()
            // The default texture holds egui's own font.
            .filter(|(id, _)| **id != egui::TextureId::default())
            .flat_map(|(_, images)| images.iter())
            .map(|image| (image.pos, image.image.size(), image.options))
            .collect();
        delta.clear();
        found
    }

    /// The same changes without their filters.
    fn uploads(ctx: &egui::Context) -> Vec<(Option<[usize; 2]>, [usize; 2])> {
        deltas(ctx)
            .into_iter()
            .map(|(pos, size, _)| (pos, size))
            .collect()
    }

    #[test]
    fn the_canvas_is_crisp_when_enlarged_and_smooth_when_reduced() {
        assert_eq!(CANVAS_TEXTURE.magnification, TextureFilter::Nearest);
        assert_eq!(CANVAS_TEXTURE.minification, TextureFilter::Linear);
        assert!(
            CANVAS_TEXTURE.mipmap_mode.is_some(),
            "a quarter-size view averages four pixels per side, not two"
        );
    }

    #[test]
    fn the_texture_gets_the_whole_frame_then_only_what_changed() {
        let ctx = egui::Context::default();
        let mut editor = Editor::blank(6, 4).unwrap();
        let mut surface = Surface::default();
        assert_eq!(surface.sync(&ctx, &mut editor), Some((48, 32)));
        // Every upload carries the filters again: the graphics card re-applies them each time.
        assert_eq!(deltas(&ctx), vec![(None, [48, 32], CANVAS_TEXTURE)]);
        editor.session.pointer_down(2, 1);
        editor.session.pointer_up(2, 1);
        surface.sync(&ctx, &mut editor);
        assert_eq!(deltas(&ctx), vec![(Some([16, 8]), [8, 8], CANVAS_TEXTURE)]);
        surface.sync(&ctx, &mut editor);
        assert_eq!(uploads(&ctx), vec![], "nothing changed");
    }

    /// The sizes of the textures uploaded since the last call, smallest first.
    fn uploaded_sizes(ctx: &egui::Context) -> Vec<[usize; 2]> {
        let mut sizes: Vec<_> = uploads(ctx).into_iter().map(|(_, size)| size).collect();
        sizes.sort();
        sizes
    }

    #[test]
    fn the_canvas_and_the_onion_skin_show_the_previewed_shape() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new(asciitect_core::Document::new(6, 4, tall_font()).unwrap());
        let mut surface = Surface {
            onion: true,
            ..Surface::default()
        };
        let native = [48, 64];
        let square = [96, 64];
        assert_eq!(surface.sync(&ctx, &mut editor), Some((48, 64)));
        assert_eq!(
            uploaded_sizes(&ctx),
            [native, native],
            "canvas and onion skin"
        );
        // While the size panel previews square cells, both are drawn again as such.
        editor.resize_preview = Some(ResizePreview {
            cols: 6,
            rows: 4,
            anchor: Anchor::CENTER,
            shape: CellShape::Square,
        });
        assert_eq!(surface.sync(&ctx, &mut editor), Some((96, 64)));
        assert_eq!(uploaded_sizes(&ctx), [square, square]);
        assert_eq!(surface.sync(&ctx, &mut editor), Some((96, 64)));
        assert_eq!(
            uploaded_sizes(&ctx),
            Vec::<[usize; 2]>::new(),
            "nothing changed"
        );
        // Closing the panel without applying brings the drawing's own shape back.
        editor.resize_preview = None;
        assert_eq!(surface.sync(&ctx, &mut editor), Some((48, 64)));
        assert_eq!(uploaded_sizes(&ctx), [native, native]);
    }

    #[test]
    fn a_new_font_redraws_a_square_drawing_whole() {
        let ctx = egui::Context::default();
        let mut editor = Editor::blank(6, 4).unwrap();
        editor.session.set_cell_shape(CellShape::Square);
        let mut surface = Surface::default();
        assert_eq!(surface.sync(&ctx, &mut editor), Some((48, 32)));
        uploads(&ctx);
        editor.session.use_font(tall_font()).unwrap();
        assert_eq!(surface.sync(&ctx, &mut editor), Some((96, 64)));
        assert_eq!(uploads(&ctx), vec![(None, [96, 64])]);
    }

    #[test]
    fn a_new_document_replaces_the_whole_texture() {
        let ctx = egui::Context::default();
        let mut editor = Editor::blank(6, 4).unwrap();
        let mut surface = Surface::default();
        surface.sync(&ctx, &mut editor);
        uploads(&ctx);
        editor = Editor::blank(3, 2).unwrap();
        assert_eq!(surface.sync(&ctx, &mut editor), Some((24, 16)));
        assert_eq!(uploads(&ctx), vec![(None, [24, 16])]);
    }

    fn wheel(unit: MouseWheelUnit, y: f32) -> Event {
        Event::MouseWheel {
            unit,
            delta: Vec2::new(0.0, y),
            phase: egui::TouchPhase::Move,
            modifiers: egui::Modifiers::NONE,
        }
    }

    #[test]
    fn huge_wheel_travel_saturates_instead_of_overflowing() {
        let mut rest = 0.0;
        let huge = [
            wheel(MouseWheelUnit::Line, f32::MAX),
            wheel(MouseWheelUnit::Line, f32::MAX),
        ];
        assert_eq!(wheel_steps(&huge, &mut rest), i64::MAX);
        let back = [
            wheel(MouseWheelUnit::Page, f32::MIN),
            wheel(MouseWheelUnit::Page, f32::MIN),
        ];
        assert_eq!(wheel_steps(&back, &mut rest), i64::MIN);
    }

    #[test]
    fn a_wheel_event_without_a_finite_travel_leaves_smooth_scrolling_working() {
        let mut rest = 0.0;
        let broken = [
            wheel(MouseWheelUnit::Point, f32::NAN),
            wheel(MouseWheelUnit::Point, f32::INFINITY),
            wheel(MouseWheelUnit::Line, f32::NAN),
        ];
        assert_eq!(wheel_steps(&broken, &mut rest), 0);
        let huge = [wheel(MouseWheelUnit::Point, f32::MAX)];
        assert!(wheel_steps(&huge, &mut rest) > 0);
        let two_steps = [wheel(MouseWheelUnit::Point, 2.0 * POINTS_PER_STEP)];
        assert_eq!(wheel_steps(&two_steps, &mut rest), 2);
        assert_eq!(rest, 0.0);
    }

    #[test]
    fn fractions_of_a_line_add_up_to_whole_steps() {
        // A high-resolution wheel or a touchpad on Windows reports a notch in quarters.
        let mut rest = 0.0;
        let quarter = [wheel(MouseWheelUnit::Line, 0.25)];
        assert_eq!(wheel_steps(&quarter, &mut rest), 0);
        let three = [quarter[0].clone(), quarter[0].clone(), quarter[0].clone()];
        assert_eq!(wheel_steps(&three, &mut rest), 1);
        assert_eq!(rest, 0.0);
        let back = [
            wheel(MouseWheelUnit::Line, -0.5),
            wheel(MouseWheelUnit::Line, -0.5),
        ];
        assert_eq!(wheel_steps(&back, &mut rest), -1);
        // Whole notches count as before.
        let notches = [
            wheel(MouseWheelUnit::Line, 3.0),
            wheel(MouseWheelUnit::Page, 1.0),
        ];
        assert_eq!(wheel_steps(&notches, &mut rest), 4);
        assert_eq!(rest, 0.0);
    }

    #[test]
    fn a_whole_notch_counts_whatever_smooth_travel_is_left() {
        let mut rest = 0.0;
        let smooth = [wheel(MouseWheelUnit::Point, 30.0)];
        assert_eq!(wheel_steps(&smooth, &mut rest), 0);
        let notch = [wheel(MouseWheelUnit::Line, -1.0)];
        assert_eq!(wheel_steps(&notch, &mut rest), -1);
        assert_eq!(rest, 30.0);
    }

    #[test]
    fn a_frame_too_large_for_the_graphics_card_is_uploaded_reduced() {
        let ctx = egui::Context::default();
        // 2048 x 2048 is the largest texture egui assumes before a window reports its own;
        // 257 cells of 8 pixels are 2056.
        let mut editor = Editor::blank(257, 1).unwrap();
        let mut surface = Surface::default();
        assert_eq!(
            surface.sync(&ctx, &mut editor),
            Some((2056, 8)),
            "laid out whole"
        );
        assert_eq!(
            uploads(&ctx),
            vec![(None, [1028, 4])],
            "uploaded at half size"
        );
    }
}
