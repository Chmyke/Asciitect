//! The drawing area: shows the current frame and turns pointer gestures into session calls.

use asciitect_core::effects::MotionCache;
use asciitect_core::{Button, Combine, Dirty, Font, LayerHandle, Palette, Tool, ViewId};
use eframe::egui::{
    self, Color32, CursorIcon, Event, Key, Modifiers, MouseWheelUnit, PointerButton, Pos2, Rect,
    Response, Sense, Stroke, StrokeKind, TextureFilter, TextureHandle, TextureOptions,
    TextureWrapMode, Ui, Vec2, WidgetInfo, WidgetType, pos2,
};

use crate::editor::Editor;
use crate::frame::{Display, Update, color_image, display, update_for_cached};
use crate::view::{self, View};
use crate::{mirror_axis, resize, theme};
use asciitect_text::{LayerText, Phrase, ToolText};

/// The filters of the canvas texture: crisp pixels when the image is enlarged, averaged pixels
/// when it is reduced below 1:1. `zoom` is screen pixels per image pixel, `step` the image
/// pixels the texture holds per pixel of its own (see `frame::display`). Screen pixels are the
/// display's own, not egui points: the density of the screen (`pixels_per_point`, below 1 in a
/// browser zoomed out) is already in the zoom, which `View::image_rect` divides by it.
///
/// The reduced view gets mipmaps, which a quarter-size view needs to average four pixels per
/// side, not two. Others go without: egui_glow rebuilds every level of the texture after each
/// upload, however small, and an enlarged view never reads them.
pub fn canvas_texture(zoom: f32, step: u32) -> TextureOptions {
    let reduced = zoom * (step as f32) < 1.0;
    TextureOptions {
        magnification: TextureFilter::Nearest,
        minification: TextureFilter::Linear,
        wrap_mode: TextureWrapMode::ClampToEdge,
        mipmap_mode: reduced.then_some(TextureFilter::Linear),
    }
}

/// The filters of a picture uploaded seldom and shown at any size, the reference and the
/// workshop's preview: those of a reduced canvas, whose mipmaps cost a rebuild at each upload
/// only.
pub const PICTURE_TEXTURE: TextureOptions = TextureOptions {
    magnification: TextureFilter::Nearest,
    minification: TextureFilter::Linear,
    wrap_mode: TextureWrapMode::ClampToEdge,
    mipmap_mode: Some(TextureFilter::Linear),
};

/// The onion skin's own account of the session's changes.
const ONION_VIEW: ViewId = ViewId(1);

/// What a texture was filled for: how the frame was shown, and the filters it was given. A
/// texture filled for one `Filled` is filled again for any other.
#[derive(Clone, Copy, PartialEq)]
struct Filled {
    display: Display,
    options: TextureOptions,
    /// The layer shown alone, if any: a texture filled for one layer is filled again for another.
    only: Option<usize>,
    /// The layer shown without its motion effects, if any: the current one while a gesture
    /// holds it (`Session::holding`). Entering or leaving that state fills the texture again.
    still: Option<usize>,
}

/// The current frame as a texture, kept in step with the session.
#[derive(Default)]
pub struct Surface {
    /// The frames the onion skin shows, or `None` when it is off.
    pub onion: Option<crate::animation::OnionSpan>,
    onion_texture: Option<TextureHandle>,
    /// What the onion texture was last filled for, and which frames the onion skin showed.
    onion_shown: Option<(Filled, crate::animation::OnionSpan)>,
    texture: Option<TextureHandle>,
    /// What the texture was last filled for.
    shown: Option<Filled>,
    pub grid: bool,
    pub transparency: bool,
    preview_sheet: crate::glyphs::GlyphSheet,
    floating: crate::canvas_overlay::Floating,
    /// The borders of the selection, worked out once for each shape.
    outline: crate::canvas_overlay::SelectionOutline,
    /// The picture laid under the cells.
    reference: crate::reference::ReferenceTexture,
    /// Where the drawing stays while the canvas area takes another height.
    anchor: Option<Anchor>,
    /// The grids the Trails of the drawing read at recent frames, shared by the canvas and the
    /// onion skin from one update and one frame of playback to the next.
    motion: Motion,
}

/// A `MotionCache` for the drawing as it was when the cache was started: the session's motion
/// revision, palette and font then (a colour effect reads the palette, a glyph effect the font,
/// and a preview of either changes no revision). Any other drawing starts it again; cells written
/// on a layer that does not move keep it.
#[derive(Default)]
struct Motion {
    cache: MotionCache,
    drawing: Option<(u64, Palette, Font)>,
}

impl Motion {
    /// The cache, emptied first unless it was filled for the drawing of `session`.
    fn of(&mut self, session: &asciitect_core::Session) -> &MotionCache {
        let doc = session.doc();
        let same = self
            .drawing
            .as_ref()
            .is_some_and(|(revision, palette, font)| {
                *revision == session.motion_revision()
                    && *palette == doc.palette
                    && *font == doc.font
            });
        if !same {
            self.cache = MotionCache::default();
            self.drawing = Some((
                session.motion_revision(),
                doc.palette.clone(),
                doc.font.clone(),
            ));
        }
        &self.cache
    }
}

/// The drawing held in place on screen: the centre of the canvas area and the pan when it was
/// asked, and how many more frames it holds.
#[derive(Clone, Copy)]
struct Anchor {
    center: egui::Pos2,
    pan: Vec2,
    frames: u8,
}

/// How many frames an anchor holds: the band takes its new height in the next frame, and egui
/// may settle it over one more.
const ANCHOR_FRAMES: u8 = 3;

impl Surface {
    /// Keeps the drawing where it is on screen while the canvas area takes another height, as
    /// when the bottom band opens or folds: the canvas only grows or shrinks around it.
    pub fn keep_drawing_in_place(&mut self, editor: &Editor) {
        if let Some(area) = editor.canvas_area {
            self.anchor = Some(Anchor {
                center: area.center(),
                pan: editor.view.pan,
                frames: ANCHOR_FRAMES,
            });
        }
    }

    /// Moves the pan so that the drawing keeps the place the anchor holds in `area`.
    fn hold_anchor(&mut self, editor: &mut Editor, area: egui::Rect) {
        let Some(anchor) = &mut self.anchor else {
            return;
        };
        editor.view.pan = anchor.pan - (area.center() - anchor.center);
        anchor.frames -= 1;
        if anchor.frames == 0 {
            self.anchor = None;
        }
    }

    /// Brings the onion texture of `frame` in step with the document, filled and spanned as
    /// `onion` says: all of it after a change of either, else only the cells that changed.
    fn sync_onion(
        &mut self,
        ctx: &egui::Context,
        doc: &asciitect_core::Document,
        frame: usize,
        onion: (Filled, crate::animation::OnionSpan),
        changes: Dirty,
        cache: &MotionCache,
    ) {
        let (filled, span) = onion;
        let (look, options) = ((filled.display.shape, filled.display.step), filled.options);
        if self.onion_texture.is_none() || self.onion_shown != Some(onion) || changes == Dirty::All
        {
            self.onion_shown = Some(onion);
            self.onion_texture = crate::animation::onion_image_cached(
                doc,
                frame,
                look,
                span,
                filled.only,
                Some(cache),
            )
            // text-ok: the name of the texture
            .map(|image| ctx.load_texture("onion-skin", color_image(&image), options));
        } else if let Some(texture) = &mut self.onion_texture {
            // Only the cells that changed: the overlay of a region depends on that region alone.
            for rect in changes.regions(doc.cols(), doc.rows()) {
                if let Some((x, y, image)) = crate::animation::onion_region_cached(
                    doc,
                    frame,
                    rect,
                    look,
                    span,
                    filled.only,
                    Some(cache),
                ) {
                    texture.set_partial([x as usize, y as usize], color_image(&image), options);
                }
            }
        }
    }

    /// Uploads what changed since the last call, with the cells in the shape the editor shows.
    /// Returns the image size in pixels at scale 1; the texture may hold it reduced (see
    /// `frame::display`). The filters follow the zoom as it stands now, which the frame
    /// changes later: `show` asks for another frame when that makes them wrong.
    pub fn sync(&mut self, ctx: &egui::Context, editor: &mut Editor) -> Option<(u32, u32)> {
        let max_side = u32::try_from(ctx.input(|i| i.max_texture_side)).unwrap_or(u32::MAX);
        let dirty = editor.session.take_dirty();
        self.floating.sync(&mut editor.session);
        let still = editor.session.still_layer();
        let shape = editor.shown_shape();
        let shown = display(editor.session.doc(), shape, max_side);
        let options = canvas_texture(editor.view.zoom, shown.step);
        let filled = Filled {
            display: shown,
            options,
            // A layer in solo is the only one the canvas shows, whatever its eye says. The filter
            // lives here: the drawing, the previews and the exports keep every visible layer.
            only: editor.session.solo(),
            still,
        };
        // The onion skin shows the other frames as they play: never still. While a gesture holds
        // a moving layer still, it waits for the release to catch up with its changes in one go
        // (a stroke there changes every frame its Trails reach), unless it must be filled again
        // anyway: another span, another layer in solo, another look.
        let onion_filled = Filled {
            still: None,
            ..filled
        };
        let onion_changes = self
            .onion
            .filter(|&span| {
                still.is_none()
                    || self.onion_texture.is_none()
                    || self.onion_shown != Some((onion_filled, span))
            })
            .map(|_| editor.session.take_changes(ONION_VIEW));
        let doc = editor.session.doc();
        // A first texture, or a canvas shown at another size, in other cells or with other
        // filters, needs the whole image: the graphics card takes the filters from an upload.
        let dirty = if self.texture.is_none() || self.shown != Some(filled) {
            Dirty::All
        } else {
            dirty
        };
        self.shown = Some(filled);
        let frame = editor.session.frame();
        let mut motion = std::mem::take(&mut self.motion);
        let cache = motion.of(&editor.session);
        let update = update_for_cached(
            doc,
            (shape, shown.step),
            frame,
            dirty,
            (filled.only, filled.still),
            Some(cache),
        );
        match (self.onion, onion_changes) {
            (Some(span), Some(changes)) => {
                self.sync_onion(ctx, doc, frame, (onion_filled, span), changes, cache);
            }
            (Some(_), None) => {}
            (None, _) => self.onion_texture = None,
        }
        self.motion = motion;
        match update {
            Some(Update::Full(image)) => match &mut self.texture {
                Some(texture) => texture.set(color_image(&image), options),
                None => {
                    let image = color_image(&image);
                    // text-ok: the name of the texture
                    let texture = ctx.load_texture("canvas", image, options);
                    self.texture = Some(texture);
                }
            },
            Some(Update::Patch { x, y, image }) => {
                if let Some(texture) = &mut self.texture {
                    let at = [x as usize, y as usize];
                    texture.set_partial(at, color_image(&image), options);
                }
            }
            Some(Update::Patches(patches)) => {
                if let Some(texture) = &mut self.texture {
                    for patch in patches {
                        texture.set_partial(
                            [patch.x as usize, patch.y as usize],
                            color_image(&patch.image),
                            options,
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

impl Surface {
    /// Whether the texture's filters, chosen for the zoom of its last upload, no longer suit
    /// `zoom`.
    fn filters_stale(&self, zoom: f32) -> bool {
        self.shown
            .is_some_and(|filled| filled.options != canvas_texture(zoom, filled.display.step))
    }
}

/// Shows the canvas in the rest of `ui` and forwards gestures to the session, unless
/// `editable` is false: a click that dismisses a panel must not also draw.
/// Returns the canvas area and the rectangle the drawing takes in it, once it could be drawn.
pub fn show(
    ui: &mut Ui,
    editor: &mut Editor,
    surface: &mut Surface,
    editable: bool,
) -> Option<(Rect, Rect)> {
    let Some((width, height)) = surface.sync(ui.ctx(), editor) else {
        editor.hover = None;
        crate::reference::let_go(ui, editor);
        // `ToolText::CannotDisplay`: one of its cels does not match the canvas, which no file read
        // gives (a canvas too large for one texture is shown reduced).
        ui.centered_and_justified(|ui| ui.label(ToolText::CannotDisplay.show()));
        return None;
    };
    // Not focusable (`Sense::drag()` would be): a canvas that Tab stopped on would hold the
    // focus, and with it Enter and the arrows, until something else took it.
    let (area, response) = ui.allocate_exact_size(ui.available_size(), Sense::DRAG);
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Other, true, ToolText::Canvas.show()));
    editor.canvas_area = Some(area);
    surface.hold_anchor(editor, area);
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
    // The textures were filled for the zoom of the last frame, and it may have changed since.
    if surface.filters_stale(editor.view.zoom) {
        ui.ctx().request_repaint();
    }
    let image = editor.view.image_rect(area, image_px, ppp);
    let (cols, rows) = (editor.session.doc().cols(), editor.session.doc().rows());
    editor.canvas_image = Some(image);
    editor.canvas_ppp = ppp;
    editor.hover = response
        .hover_pos()
        .map(|pos| view::cell_at(image, cols, rows, pos));
    take_over_from_keys(ui, &response, editor);
    let mut hovered_handle = None;
    let mut hovered_axis = None;
    // A press on the bar by the selection is the bar's: no gesture starts under it, and one
    // already going on goes on.
    let under_bar = editor.session.gesture_button().is_none()
        && editor.selection_bar.is_some_and(|bar| {
            ui.input(|i| i.pointer.latest_pos())
                .is_some_and(|pos| bar.contains(pos))
        });
    if under_bar {
        editor.hover = None;
    }
    if editable && !panning && !under_bar {
        // The Reference tool takes the left button over the reference; the cells get the rest.
        // The handles of a transformation take the left button over them, then the reference.
        if !crate::transform_handles::gestures(ui, &response, editor, image)
            && !crate::reference::gestures(ui, &response, editor, image)
        {
            gestures(ui, &response, editor, image);
        }
    } else {
        // A drag of the reference lasts only while the canvas follows it.
        crate::reference::let_go(ui, editor);
        editor.transform_drag = None;
    }
    if editable {
        hovered_handle = resize::handles(ui, editor, area, image);
        // After the resize band: an axis handle lies over it and takes the pointer there.
        hovered_axis = mirror_axis::handles(ui, editor, area, image);
    } else {
        // A panel or the playback took the canvas: an axis being dragged goes back.
        editor.axis_drag = None;
    }
    // The pointer moves an axis, not a brush: no hovered cell, no preview of its copies.
    if editor.axis_drag.is_some() {
        editor.hover = None;
    }
    if response.hovered() {
        let icon = if panning {
            CursorIcon::Grabbing
        } else {
            editable
                .then(|| {
                    crate::transform_handles::cursor(ui, editor, image)
                        .or_else(|| crate::reference::cursor(ui, editor, image))
                })
                .flatten()
                .unwrap_or(CursorIcon::Crosshair)
        };
        ui.ctx().set_cursor_icon(icon);
    }
    let painter = ui.painter_at(area);
    paint(ui, &painter, area, image, editor, surface);
    if editable {
        crate::transform_handles::paint(ui, &painter, editor, image);
        crate::reference::paint_handles(&painter, editor, image);
        resize::paint_handles(&painter, editor, area, image, hovered_handle);
        mirror_axis::paint(&painter, editor, area, image, hovered_axis);
    }
    Some((area, image))
}

/// The mouse has the canvas back from the cell cursor of the keyboard: a press of a button
/// releases a held key press, and a move of the pointer hides the cursor (not while a key press
/// is held). While the cursor shows, its cell is the hovered one.
fn take_over_from_keys(ui: &Ui, response: &Response, editor: &mut Editor) {
    let (moved, pressed) = ui.input(|i| (i.pointer.delta() != Vec2::ZERO, i.pointer.any_pressed()));
    let (moved, pressed) = (response.hovered() && moved, response.hovered() && pressed);
    if pressed {
        editor.key_cursor.release(&mut editor.session);
    }
    // A key press the session no longer holds (a tool change, a cancel) is over.
    if editor.key_cursor.pressed.is_some() && editor.session.gesture_button().is_none() {
        editor.key_cursor.pressed = None;
    }
    if (moved || pressed) && editor.key_cursor.pressed.is_none() {
        editor.key_cursor.hide();
    }
    // The text caret is the cell cursor: it leads while text is being entered.
    if editor.session.accepts_text()
        && let Some(caret) = editor.session.text_cursor()
    {
        editor.key_cursor.at = Some(crate::canvas_overlay::on_screen(
            &editor.session,
            (caret.x, caret.y),
        ));
    }
    // The drawing may have become smaller since the cursor was put (resize, undo, open).
    let (cols, rows) = (editor.session.doc().cols(), editor.session.doc().rows());
    editor.key_cursor.clamp(cols, rows);
    if let Some(at) = editor.key_cursor.at {
        editor.hover = Some(at);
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

/// What the help window tells of the canvas: what happens, then how. Keep it in step with
/// `zoom_and_pan` and with the keys `app::keyboard` gives a gesture or the text being typed.
pub const GESTURES: [(ToolText, ToolText); 11] = [
    (ToolText::GestureZoom, ToolText::GestureZoomHow),
    (ToolText::GesturePan, ToolText::GesturePanHow),
    (
        ToolText::GestureMoveSelection,
        ToolText::GestureMoveSelectionHow,
    ),
    (
        ToolText::GestureAddToSelection,
        ToolText::GestureAddToSelectionHow,
    ),
    (
        ToolText::GestureRemoveFromSelection,
        ToolText::GestureRemoveFromSelectionHow,
    ),
    (
        ToolText::GestureStraightLine,
        ToolText::GestureStraightLineHow,
    ),
    (
        ToolText::GestureStraightStroke,
        ToolText::GestureStraightStrokeHow,
    ),
    (
        ToolText::GestureSquareShape,
        ToolText::GestureSquareShapeHow,
    ),
    (ToolText::GestureCancel, ToolText::GestureCancelHow),
    (ToolText::GestureNewLine, ToolText::GestureNewLineHow),
    (ToolText::GestureStopTyping, ToolText::GestureStopTypingHow),
];

/// What the help window tells of the Move layer tool: what happens, then how.
pub const LAYER_GESTURES: [(LayerText, LayerText); 3] = [
    (LayerText::GestureMove, LayerText::GestureMoveHow),
    (LayerText::GestureRotate, LayerText::GestureRotateHow),
    (LayerText::GestureScale, LayerText::GestureScaleHow),
];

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

/// How a Select gesture meets the selection when `modifiers` are held, as in Photoshop: Shift
/// adds, Alt removes, both keep what the two share; nothing replaces.
fn combine(modifiers: Modifiers) -> Combine {
    if modifiers.alt && modifiers.shift {
        Combine::Intersect
    } else if modifiers.alt {
        Combine::Remove
    } else if modifiers.shift {
        Combine::Add
    } else {
        Combine::Replace
    }
}

/// What a Move layer drag changes when `modifiers` are held: Shift turns the layer, Ctrl (Cmd on
/// a Mac) scales it, nothing moves it.
fn layer_handle(modifiers: Modifiers) -> LayerHandle {
    if modifiers.shift {
        LayerHandle::Rotate
    } else if modifiers.command {
        LayerHandle::Scale
    } else {
        LayerHandle::Move
    }
}

/// Left- and right-button presses on the canvas start `pointer_down_by` gestures; the button
/// that leads one drags and ends it, followed through the pointer itself rather than egui's
/// widget drag, which any release ends. A release the canvas did not see (while it panned, or
/// was not editable) ends the gesture where the pointer is; when the button is pressed again in
/// the frame that finds it, the old gesture is cancelled instead, never stretched to the press.
fn gestures(ui: &Ui, response: &Response, editor: &mut Editor, image: Rect) {
    // Shift squares a Rectangle or an Ellipse on screen, whenever the drag is read, and draws
    // the pencil and the eraser straight, read at the press; with Alt,
    // it says how a Select gesture meets the selection, which the session reads at the press.
    let modifiers = ui.input(|i| i.modifiers);
    editor.session.set_square_shapes(modifiers.shift);
    editor.session.set_straight_strokes(modifiers.shift);
    editor.session.set_combine(combine(modifiers));
    editor.session.set_layer_handle(layer_handle(modifiers));
    // A press held with the keys is theirs: the mouse, which is not down, does not end it.
    if editor.key_cursor.pressed.is_some() {
        return;
    }
    let pos: Option<Pos2> = response
        .interact_pointer_pos()
        .or_else(|| ui.input(|i| i.pointer.latest_pos()));
    let Some(pos) = pos else {
        return;
    };
    let doc = editor.session.doc();
    let (x, y) = view::cell_at(image, doc.cols(), doc.rows(), pos);
    let (fx, fy) = view::cell_pos(image, doc.cols(), doc.rows(), pos);
    let session = &mut editor.session;
    session.set_layer_pointer(fx, fy);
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
        // With the Select tool, the right button opens the menu of the selection, as in
        // Photoshop: the Select tool has no right-click tool of its own.
        if button == Button::Right
            && session.tool == Tool::Select
            && session.gesture_button().is_none()
            && response.hovered()
            && pointer.button_pressed(pressed)
        {
            editor.menu_at = Some(pos);
            return;
        }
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
    crate::canvas_overlay::filter(
        &paint_ui,
        painter,
        image,
        editor,
        &mut surface.preview_sheet,
        &ground,
    );
    // Over the onion skin and the brush preview, which it covers where it changes cells.
    if let Some(filled) = surface.shown {
        surface.floating.paint(
            painter,
            image,
            session,
            filled.display,
            filled.options,
            &ground,
        );
    }
    if surface.grid {
        crate::canvas_overlay::grid(painter, image, cols, rows);
    }
    // What the font being tried lacks, as the font panel shows it.
    for (x, y) in crate::canvas_overlay::lacking_cells(session) {
        let rect = cells(x, y, 1, 1);
        if rect.intersects(area) {
            crate::fonts::dotted_outline(painter, rect.shrink(1.0), theme::DIM);
        }
    }
    surface.outline.paint(painter, image, session);
    if let Some(cursor) = session.text_cursor().filter(|_| session.accepts_text()) {
        let (x, y) = crate::canvas_overlay::on_screen(session, (cursor.x, cursor.y));
        let rect = cells(x, y, 1, 1);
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
    // While text is entered the caret, drawn above, is the cell cursor.
    if let Some((x, y)) = editor.key_cursor.at.filter(|_| !session.accepts_text()) {
        let rect = cells(x, y, 1, 1);
        painter.rect_stroke(rect, 0.0, Stroke::new(2.0, theme::BLUE), StrokeKind::Inside);
    }
    // Over the selection it adds to or removes from, and over the cell under the pointer.
    crate::canvas_overlay::lasso_path(painter, image, session);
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

    /// The pixels of the canvas texture as the last upload left them, patches included.
    struct Screen {
        pixels: Vec<Color32>,
        width: usize,
    }

    impl Screen {
        fn new() -> Self {
            Self {
                pixels: Vec::new(),
                width: 0,
            }
        }

        /// Takes the uploads egui has to send to the graphics card since the last call.
        fn take(&mut self, ctx: &egui::Context) {
            let mut delta = ctx.tex_manager().write().take_delta();
            for (id, images) in &delta.set {
                if *id == egui::TextureId::default() {
                    continue;
                }
                for sent in images {
                    let egui::ImageData::Color(image) = &sent.image;
                    match sent.pos {
                        None => {
                            self.width = image.size[0];
                            self.pixels = image.pixels.clone();
                        }
                        Some([x, y]) => {
                            for row in 0..image.size[1] {
                                let from = row * image.size[0];
                                let to = (y + row) * self.width + x;
                                self.pixels[to..to + image.size[0]]
                                    .copy_from_slice(&image.pixels[from..from + image.size[0]]);
                            }
                        }
                    }
                }
            }
            delta.clear();
        }

        /// Whether the 8 by 8 pixels of the cell (`x`, `y`) show something.
        fn shows(&self, x: usize, y: usize) -> bool {
            (0..8).any(|row| {
                (0..8)
                    .any(|column| self.pixels[(y * 8 + row) * self.width + x * 8 + column].a() != 0)
            })
        }
    }

    /// A drawing of two layers, each painted in a cell of its own: (1, 1) on the bottom one and
    /// (3, 1) on the top one, which is the active layer.
    fn two_layers() -> Editor {
        let mut editor = Editor::blank(6, 4).unwrap();
        paint_cell(&mut editor, 1, 1);
        editor.session.insert_layer().unwrap();
        paint_cell(&mut editor, 3, 1);
        editor
    }

    #[test]
    fn a_layer_in_solo_is_the_only_one_the_canvas_shows() {
        let ctx = egui::Context::default();
        let mut editor = two_layers();
        let (mut surface, mut screen) = (Surface::default(), Screen::new());
        surface.sync(&ctx, &mut editor);
        screen.take(&ctx);
        assert!(screen.shows(1, 1) && screen.shows(3, 1));
        editor.session.toggle_solo(0);
        surface.sync(&ctx, &mut editor);
        screen.take(&ctx);
        assert!(screen.shows(1, 1));
        assert!(!screen.shows(3, 1), "the layer above is not shown");
        editor.session.toggle_solo(1);
        surface.sync(&ctx, &mut editor);
        screen.take(&ctx);
        assert!(!screen.shows(1, 1) && screen.shows(3, 1), "the solo moved");
        editor.session.toggle_solo(1);
        surface.sync(&ctx, &mut editor);
        screen.take(&ctx);
        assert!(
            screen.shows(1, 1) && screen.shows(3, 1),
            "the end of the solo"
        );
    }

    #[test]
    fn a_hidden_layer_in_solo_is_shown_and_its_eye_stays_closed() {
        let ctx = egui::Context::default();
        let mut editor = two_layers();
        let mut hidden = editor.session.doc().layers()[0].clone();
        hidden.visible = false;
        editor.session.update_layer_at(0, hidden);
        let (mut surface, mut screen) = (Surface::default(), Screen::new());
        surface.sync(&ctx, &mut editor);
        screen.take(&ctx);
        assert!(!screen.shows(1, 1));
        editor.session.toggle_solo(0);
        surface.sync(&ctx, &mut editor);
        screen.take(&ctx);
        assert!(screen.shows(1, 1) && !screen.shows(3, 1));
        assert!(!editor.session.doc().layers()[0].visible);
    }

    #[test]
    fn drawing_on_the_layer_in_solo_updates_the_screen_and_other_layers_stay_away() {
        let ctx = egui::Context::default();
        let mut editor = two_layers();
        editor.session.toggle_solo(1);
        let (mut surface, mut screen) = (Surface::default(), Screen::new());
        surface.sync(&ctx, &mut editor);
        screen.take(&ctx);
        paint_cell(&mut editor, 4, 2);
        surface.sync(&ctx, &mut editor);
        screen.take(&ctx);
        assert!(screen.shows(4, 2), "a stroke on the layer in solo");
        editor.session.set_layer(0);
        paint_cell(&mut editor, 0, 0);
        surface.sync(&ctx, &mut editor);
        screen.take(&ctx);
        assert!(!screen.shows(0, 0), "a stroke on a layer that is not shown");
        // Undo brings the layer in solo back to where it was, and so does the canvas.
        editor.session.undo();
        editor.session.undo();
        surface.sync(&ctx, &mut editor);
        screen.take(&ctx);
        assert!(!screen.shows(4, 2) && screen.shows(3, 1));
    }

    #[test]
    fn a_solo_that_follows_its_layer_keeps_showing_it() {
        let ctx = egui::Context::default();
        let mut editor = two_layers();
        editor.session.toggle_solo(1);
        let (mut surface, mut screen) = (Surface::default(), Screen::new());
        surface.sync(&ctx, &mut editor);
        screen.take(&ctx);
        // A layer inserted under it pushes it up: the index changes, the layer shown does not.
        editor.session.set_layer(0);
        editor.session.insert_layer().unwrap();
        assert_eq!(editor.session.solo(), Some(2));
        surface.sync(&ctx, &mut editor);
        screen.take(&ctx);
        assert!(screen.shows(3, 1) && !screen.shows(1, 1));
    }

    #[test]
    fn a_stroke_with_a_solo_on_uploads_its_own_cell_and_nothing_more() {
        let ctx = egui::Context::default();
        let mut editor = two_layers();
        editor.session.toggle_solo(1);
        let mut surface = Surface::default();
        surface.sync(&ctx, &mut editor);
        uploads(&ctx);
        // The solo does not widen what a stroke refreshes: one cell, as without it.
        paint_cell(&mut editor, 4, 2);
        surface.sync(&ctx, &mut editor);
        assert_eq!(uploads(&ctx), vec![(Some([32, 16]), [8, 8])]);
        surface.sync(&ctx, &mut editor);
        assert_eq!(uploads(&ctx), vec![], "nothing changed");
    }

    #[test]
    fn the_canvas_is_crisp_when_enlarged_and_smooth_when_reduced() {
        for (zoom, step) in [(32.0, 1), (1.0, 1), (0.5, 1), (0.25, 2)] {
            let options = canvas_texture(zoom, step);
            assert_eq!(options.magnification, TextureFilter::Nearest);
            assert_eq!(options.minification, TextureFilter::Linear);
        }
    }

    #[test]
    fn mipmaps_are_asked_only_when_a_texel_is_smaller_than_a_screen_pixel() {
        let mipmaps = |zoom, step| canvas_texture(zoom, step).mipmap_mode;
        assert_eq!(mipmaps(32.0, 1), None);
        assert_eq!(mipmaps(1.0, 1), None, "one to one");
        assert_eq!(mipmaps(0.5, 1), Some(TextureFilter::Linear));
        assert_eq!(
            mipmaps(0.25, 1),
            Some(TextureFilter::Linear),
            "a quarter-size view averages four pixels per side, not two"
        );
        // A reduced texture holds `step` image pixels in each of its own.
        assert_eq!(mipmaps(0.5, 2), None, "one to one");
        assert_eq!(mipmaps(1.0, 2), None);
        assert_eq!(mipmaps(0.25, 2), Some(TextureFilter::Linear));
    }

    /// The mipmaps follow the size of a texel on the display, whatever the density of the screen:
    /// the image is drawn `zoom` display pixels per image pixel on a screen of any
    /// `pixels_per_point`, so multiplying the zoom by it again would blur a browser zoomed out
    /// at 1:1 and leave a half-size view on a two-pixel-a-point screen unaveraged.
    #[test]
    fn the_mipmaps_follow_the_texel_on_the_display_whatever_the_screen_density() {
        let image_px = Vec2::new(48.0, 32.0);
        let area = Rect::from_min_size(Pos2::ZERO, Vec2::splat(1000.0));
        for pixels_per_point in [0.8, 1.0, 1.5, 2.0] {
            for (zoom, step) in [(0.25, 1), (0.5, 1), (1.0, 1), (4.0, 1), (0.25, 2), (0.5, 2)] {
                let view = View {
                    zoom,
                    ..View::default()
                };
                let drawn = view.image_rect(area, image_px, pixels_per_point).width();
                // Display pixels across the image, over the texels the texture holds across it.
                let texel_on_display = drawn * pixels_per_point / (image_px.x / step as f32);
                assert_eq!(
                    canvas_texture(zoom, step).mipmap_mode.is_some(),
                    texel_on_display < 1.0,
                    "zoom {zoom}, step {step}, {pixels_per_point} pixels a point"
                );
            }
        }
    }

    #[test]
    fn the_texture_gets_the_whole_frame_then_only_what_changed() {
        let ctx = egui::Context::default();
        let mut editor = Editor::blank(6, 4).unwrap();
        let mut surface = Surface::default();
        assert_eq!(surface.sync(&ctx, &mut editor), Some((48, 32)));
        // Every upload carries the filters again: the graphics card re-applies them each time.
        let options = canvas_texture(1.0, 1);
        assert_eq!(deltas(&ctx), vec![(None, [48, 32], options)]);
        editor.session.pointer_down(2, 1);
        editor.session.pointer_up(2, 1);
        surface.sync(&ctx, &mut editor);
        assert_eq!(deltas(&ctx), vec![(Some([16, 8]), [8, 8], options)]);
        surface.sync(&ctx, &mut editor);
        assert_eq!(uploads(&ctx), vec![], "nothing changed");
    }

    /// Paints the brush's glyph in the cell (`x`, `y`).
    fn paint_cell(editor: &mut Editor, x: i32, y: i32) {
        editor.session.pointer_down(x, y);
        editor.session.pointer_up(x, y);
    }

    #[test]
    fn at_one_to_one_a_painted_cell_uploads_without_mipmaps() {
        let ctx = egui::Context::default();
        let mut editor = Editor::blank(6, 4).unwrap();
        let mut surface = Surface::default();
        surface.sync(&ctx, &mut editor);
        uploads(&ctx);
        paint_cell(&mut editor, 2, 1);
        surface.sync(&ctx, &mut editor);
        let patch = deltas(&ctx);
        assert_eq!(patch.len(), 1);
        assert_eq!(patch[0].0, Some([16, 8]));
        // egui_glow would rebuild every level of the texture after this upload.
        assert_eq!(patch[0].2.mipmap_mode, None);
    }

    #[test]
    fn below_one_to_one_the_texture_has_mipmaps_after_one_full_upload() {
        let ctx = egui::Context::default();
        let mut editor = Editor::blank(6, 4).unwrap();
        let mut surface = Surface::default();
        surface.sync(&ctx, &mut editor);
        uploads(&ctx);
        editor.view.zoom = 0.5;
        surface.sync(&ctx, &mut editor);
        let mipmapped = canvas_texture(0.5, 1);
        assert_eq!(mipmapped.mipmap_mode, Some(TextureFilter::Linear));
        assert_eq!(
            deltas(&ctx),
            vec![(None, [48, 32], mipmapped)],
            "one whole upload, though no cell changed"
        );
        surface.sync(&ctx, &mut editor);
        assert_eq!(uploads(&ctx), vec![], "nothing changed");
        paint_cell(&mut editor, 2, 1);
        surface.sync(&ctx, &mut editor);
        assert_eq!(deltas(&ctx), vec![(Some([16, 8]), [8, 8], mipmapped)]);
    }

    #[test]
    fn a_canvas_first_shown_reduced_has_mipmaps() {
        let ctx = egui::Context::default();
        let mut editor = Editor::blank(6, 4).unwrap();
        editor.view.zoom = 0.25;
        let mut surface = Surface::default();
        surface.sync(&ctx, &mut editor);
        let options = canvas_texture(0.25, 1);
        assert_eq!(options.mipmap_mode, Some(TextureFilter::Linear));
        assert_eq!(deltas(&ctx), vec![(None, [48, 32], options)]);
    }

    #[test]
    fn back_at_one_to_one_the_mipmaps_go_with_one_whole_upload() {
        let ctx = egui::Context::default();
        let mut editor = Editor::blank(6, 4).unwrap();
        editor.view.zoom = 0.5;
        let mut surface = Surface::default();
        surface.sync(&ctx, &mut editor);
        uploads(&ctx);
        editor.view.zoom = 1.0;
        surface.sync(&ctx, &mut editor);
        let options = canvas_texture(1.0, 1);
        assert_eq!(options.mipmap_mode, None);
        assert_eq!(deltas(&ctx), vec![(None, [48, 32], options)]);
        surface.sync(&ctx, &mut editor);
        assert_eq!(uploads(&ctx), vec![], "nothing changed");
    }

    #[test]
    fn the_onion_skin_changes_filters_with_the_canvas() {
        let ctx = egui::Context::default();
        let mut editor = Editor::blank(6, 4).unwrap();
        let mut surface = Surface {
            onion: Some(crate::animation::OnionSpan::default()),
            ..Surface::default()
        };
        surface.sync(&ctx, &mut editor);
        let plain = canvas_texture(1.0, 1);
        assert_eq!(
            deltas(&ctx),
            vec![(None, [48, 32], plain), (None, [48, 32], plain)]
        );
        editor.view.zoom = 0.5;
        surface.sync(&ctx, &mut editor);
        let mipmapped = canvas_texture(0.5, 1);
        assert_eq!(
            deltas(&ctx),
            vec![(None, [48, 32], mipmapped), (None, [48, 32], mipmapped)]
        );
    }

    #[test]
    fn the_surface_says_when_the_zoom_wants_other_filters() {
        let ctx = egui::Context::default();
        let mut editor = Editor::blank(6, 4).unwrap();
        let mut surface = Surface::default();
        assert!(!surface.filters_stale(0.5), "nothing is shown yet");
        surface.sync(&ctx, &mut editor);
        assert!(!surface.filters_stale(1.0));
        assert!(!surface.filters_stale(2.0), "the same filters");
        assert!(surface.filters_stale(0.5));
        editor.view.zoom = 0.5;
        surface.sync(&ctx, &mut editor);
        assert!(!surface.filters_stale(0.25));
        assert!(surface.filters_stale(1.0));
    }

    #[test]
    fn a_zoom_set_after_the_upload_asks_for_another_frame() {
        let ctx = egui::Context::default();
        let mut editor = Editor::blank(80, 25).unwrap();
        let mut surface = Surface::default();
        // A window much smaller than the 640 x 200 drawing: fitting it reduces it.
        let input = || egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(300.0, 200.0))),
            ..egui::RawInput::default()
        };
        let frame = |editor: &mut Editor, surface: &mut Surface| {
            let output = ctx.run_ui(input(), |ui| {
                show(ui, editor, surface, true);
            });
            let wait = output.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
            output.drop_without_applying_deltas();
            wait
        };
        // The drawing is fitted to the window at the start, and egui asks for a few frames then;
        // at rest it asks for none.
        for _ in 0..4 {
            frame(&mut editor, &mut surface);
        }
        assert!(editor.view.zoom < 1.0, "fitted to the window");
        assert_eq!(frame(&mut editor, &mut surface), std::time::Duration::MAX);
        // Back at full size, then fitted again within one frame: the texture is filled for the
        // full size and the frame ends with the drawing reduced.
        editor.view.zoom = 1.0;
        editor.fit_pending = true;
        let wait = frame(&mut editor, &mut surface);
        assert!(editor.view.zoom < 1.0);
        assert_eq!(
            wait,
            std::time::Duration::ZERO,
            "the texture still has the filters of the full size"
        );
        // egui answers a request with two frames. The first gives the texture the right
        // filters, and neither asks for more.
        frame(&mut editor, &mut surface);
        assert_eq!(frame(&mut editor, &mut surface), std::time::Duration::MAX);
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
            onion: Some(crate::animation::OnionSpan::default()),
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

    #[test]
    fn the_floating_selection_covers_the_onion_skin_only_where_it_changes_cells() {
        let ctx = egui::Context::default();
        let mut editor = Editor::blank(12, 6).unwrap();
        editor.fit_pending = false;
        // A glyph in the first and the third cell of a row, none in the second.
        paint_cell(&mut editor, 0, 0);
        paint_cell(&mut editor, 2, 0);
        editor.session.tool = asciitect_core::Tool::Select;
        editor.session.pointer_down(0, 0);
        editor.session.pointer_drag(2, 0);
        editor.session.pointer_up(2, 0);
        editor.session.copy();
        editor.session.paste(4, 2);
        assert!(editor.session.has_floating_selection());
        let mut surface = Surface {
            onion: Some(crate::animation::OnionSpan::default()),
            ..Surface::default()
        };
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(600.0, 400.0))),
            ..egui::RawInput::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            show(ui, &mut editor, &mut surface, true);
        });
        let meshes: Vec<_> = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Mesh(mesh) => Some(mesh.clone()),
                _ => None,
            })
            .collect();
        let sent: Vec<_> = output
            .textures_delta
            .set
            .drain()
            .flat_map(|(id, deltas)| deltas.into_iter().map(move |delta| (id, delta)))
            .collect();
        output.drop_without_applying_deltas();
        let drawn = |size: Vec2| {
            meshes
                .iter()
                .enumerate()
                .filter(|(_, mesh)| {
                    mesh.texture_id != egui::TextureId::default()
                        && mesh.calc_bounds().size() == size
                })
                .map(|(index, mesh)| (index, mesh.calc_bounds()))
                .collect::<Vec<_>>()
        };
        // The canvas texture, then the onion skin, both the size of the drawing: 12 x 6 cells.
        let [(_, image), (onion, _)] = drawn(Vec2::new(96.0, 48.0)).try_into().expect("two");
        // The selection comes after both, with the ground under what it changes right ahead.
        let [(piece, rect)] = drawn(Vec2::new(24.0, 8.0))
            .try_into()
            .expect("the selection");
        assert_eq!(rect.min, image.min + Vec2::new(32.0, 16.0));
        let ground = &meshes[piece - 1];
        assert_eq!(ground.texture_id, egui::TextureId::default());
        assert!(onion < piece - 1, "the onion skin is under both");
        // The ground is a rectangle for each of the two cells the selection changes, and none
        // for the cell between them, where the onion skin shows.
        assert_eq!(ground.vertices.len(), 8);
        let covered = ground.calc_bounds();
        assert_eq!(covered.min, rect.min);
        assert_eq!(covered.max, rect.max);
        let (_, delta) = sent
            .iter()
            .find(|(_, delta)| delta.image.size() == [24, 8])
            .expect("the selection is sent");
        let egui::ImageData::Color(pixels) = &delta.image;
        let clear = |cell: usize| {
            (0..8).all(|row| {
                (0..8).all(|column| pixels.pixels[row * 24 + cell * 8 + column].a() == 0)
            })
        };
        assert!(!clear(0), "the first cell is drawn");
        assert!(clear(1), "the middle cell is left to the canvas");
        assert!(!clear(2), "the third cell is drawn");
    }

    #[test]
    fn shift_adds_alt_removes_and_alt_wins_over_shift() {
        assert_eq!(combine(Modifiers::NONE), Combine::Replace);
        assert_eq!(combine(Modifiers::SHIFT), Combine::Add);
        assert_eq!(combine(Modifiers::ALT), Combine::Remove);
        assert_eq!(
            combine(Modifiers::SHIFT | Modifiers::ALT),
            Combine::Intersect
        );
        // Ctrl says nothing of the selection.
        assert_eq!(combine(Modifiers::COMMAND), Combine::Replace);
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

    /// The pixels of each texture as the uploads since the last call left them.
    fn take_each(
        ctx: &egui::Context,
        screens: &mut std::collections::HashMap<egui::TextureId, Screen>,
    ) {
        let mut delta = ctx.tex_manager().write().take_delta();
        for (id, images) in &delta.set {
            if *id == egui::TextureId::default() {
                continue;
            }
            let screen = screens.entry(*id).or_insert_with(Screen::new);
            for sent in images {
                let egui::ImageData::Color(image) = &sent.image;
                match sent.pos {
                    None => {
                        screen.width = image.size[0];
                        screen.pixels = image.pixels.clone();
                    }
                    Some([x, y]) => {
                        for row in 0..image.size[1] {
                            let from = row * image.size[0];
                            let to = (y + row) * screen.width + x;
                            screen.pixels[to..to + image.size[0]]
                                .copy_from_slice(&image.pixels[from..from + image.size[0]]);
                        }
                    }
                }
            }
        }
        delta.clear();
    }

    /// Two full layers over twelve frames, each with Wave, Scatter and Trails, and an empty
    /// layer on top without effects.
    fn moving_editor() -> Editor {
        use asciitect_core::effects::{Effect, ParamValue, at};
        use asciitect_core::{Cell, ColorId, Document, GlyphId, Ink, LiveEffect};
        let mut doc = Document::new(12, 6, asciitect_io::default_font()).unwrap();
        doc.add_layer("top");
        for _ in 1..12 {
            doc.add_frame(40);
        }
        for frame in 0..12 {
            for layer in 0..2 {
                let grid = doc.cel_mut(layer, frame).unwrap();
                for y in 0..6 {
                    for x in 0..12 {
                        let n = (x + y + frame as i32 + layer as i32) as u32;
                        if !n.is_multiple_of(3) {
                            let cell = Cell {
                                ink: Some(Ink {
                                    glyph: GlyphId(33 + n % 60),
                                    fg: ColorId(n % 16),
                                }),
                                bg: (x % 2 == 0).then_some(ColorId((n / 3) % 16)),
                            };
                            grid.set(x, y, cell);
                        }
                    }
                }
            }
        }
        for layer in 0..2 {
            let mut scatter = LiveEffect::new(Effect::Scatter);
            assert!(scatter.set(at::scatter::AMOUNT, Some(0), ParamValue::Number(0)));
            assert!(scatter.set(at::scatter::AMOUNT, Some(11), ParamValue::Number(100)));
            assert!(scatter.set(at::scatter::DISTANCE, None, ParamValue::Number(2)));
            let mut trails = LiveEffect::new(Effect::Trails);
            assert!(trails.set(at::trails::LENGTH, None, ParamValue::Number(8)));
            doc.layer_mut(layer).unwrap().motion.effects =
                vec![LiveEffect::new(Effect::Wave), scatter, trails];
        }
        doc.add_layer("still");
        doc.validate().unwrap();
        Editor::new(doc)
    }

    #[test]
    fn the_canvas_and_its_onion_read_through_the_motion_cache_as_without_it() {
        use crate::animation::{OnionSpan, onion_image};
        use asciitect_render::render_region_only;
        let ctx = egui::Context::default();
        let mut editor = moving_editor();
        let span = OnionSpan {
            before: 2,
            after: 2,
        };
        let mut surface = Surface {
            onion: Some(span),
            ..Surface::default()
        };
        let mut screens = std::collections::HashMap::new();
        // What the canvas and the onion skin must show, rendered afresh without a cache.
        let fresh = |editor: &Editor, still: Option<usize>| {
            let doc = editor.session.doc();
            let (frame, shape) = (editor.session.frame(), editor.shown_shape());
            let whole = asciitect_core::CellRect {
                x: 0,
                y: 0,
                w: doc.cols(),
                h: doc.rows(),
            };
            let canvas = render_region_only(doc, frame, whole, shape, 1, None, still).unwrap();
            let onion = onion_image(doc, frame, shape, 1, span, None).unwrap();
            (color_image(&canvas).pixels, color_image(&onion).pixels)
        };
        // Syncs, checks the canvas against a fresh render, and gives the onion skin's pixels on
        // screen and fresh.
        let mut check = |surface: &mut Surface, editor: &mut Editor, still, what: &str| {
            surface.sync(&ctx, editor);
            take_each(&ctx, &mut screens);
            let (canvas, onion) = fresh(editor, still);
            let canvas_id = surface.texture.as_ref().unwrap().id();
            let onion_id = surface.onion_texture.as_ref().unwrap().id();
            assert!(screens[&canvas_id].pixels == canvas, "canvas, {what}");
            (screens[&onion_id].pixels.clone(), onion)
        };
        // Playback, then a jump back.
        for frame in [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 3] {
            editor.session.set_frame(frame);
            let (shown, onion) = check(&mut surface, &mut editor, None, &format!("frame {frame}"));
            assert!(shown == onion, "onion skin of frame {frame}");
        }
        // A stroke on a moving layer: the canvas shows it still, the onion skin waits for the
        // release.
        editor.session.set_frame(6);
        editor.session.set_layer(1);
        let (before, _) = check(&mut surface, &mut editor, None, "before the stroke");
        let drawing = editor.session.doc().cel(1, 6).unwrap().clone();
        editor.session.pointer_down(2, 2);
        assert_eq!(editor.session.still_layer(), Some(1));
        let (shown, _) = check(&mut surface, &mut editor, Some(1), "press");
        assert!(shown == before, "the onion skin waits, press");
        for x in 3..7 {
            editor.session.pointer_drag(x, 2);
            let (shown, _) = check(&mut surface, &mut editor, Some(1), &format!("drag to {x}"));
            assert!(shown == before, "the onion skin waits, drag to {x}");
        }
        editor.session.pointer_up(6, 2);
        assert_ne!(
            editor.session.doc().cel(1, 6).unwrap(),
            &drawing,
            "the stroke drew"
        );
        let (shown, onion) = check(&mut surface, &mut editor, None, "release");
        assert!(shown == onion, "onion skin at the release");
        assert!(shown != before, "the onion skin caught up with the stroke");
        // A stroke on the still layer above: both follow at each segment.
        editor.session.set_layer(2);
        editor.session.pointer_down(1, 4);
        assert_eq!(editor.session.still_layer(), None);
        for x in 2..6 {
            editor.session.pointer_drag(x, 4);
            let (shown, onion) = check(
                &mut surface,
                &mut editor,
                None,
                &format!("drag above to {x}"),
            );
            assert!(shown == onion, "onion skin, drag above to {x}");
        }
        editor.session.pointer_up(5, 4);
        let (shown, onion) = check(&mut surface, &mut editor, None, "release above");
        assert!(shown == onion, "onion skin, release above");
    }

    #[test]
    fn a_gesture_on_a_moving_layer_between_two_updates_leaves_the_canvas_right() {
        use asciitect_core::{Button, Tool};
        use asciitect_render::render_region_only;
        let ctx = egui::Context::default();
        let mut editor = moving_editor();
        let mut surface = Surface::default();
        let mut screens = std::collections::HashMap::new();
        // Syncs and checks the canvas against a fresh render of the drawing, moving.
        let mut check = |surface: &mut Surface, editor: &mut Editor, what: &str| {
            surface.sync(&ctx, editor);
            take_each(&ctx, &mut screens);
            let doc = editor.session.doc();
            let (frame, shape) = (editor.session.frame(), editor.shown_shape());
            let whole = asciitect_core::CellRect {
                x: 0,
                y: 0,
                w: doc.cols(),
                h: doc.rows(),
            };
            let fresh = render_region_only(doc, frame, whole, shape, 1, None, None).unwrap();
            let id = surface.texture.as_ref().unwrap().id();
            assert!(screens[&id].pixels == color_image(&fresh).pixels, "{what}");
        };
        editor.session.set_frame(6);
        editor.session.set_layer(1);
        check(&mut surface, &mut editor, "before");
        // A click whose press and release come in one frame (`gestures`).
        for y in 0..6 {
            let drawing = editor.session.doc().cel(1, 6).unwrap().clone();
            editor.session.pointer_down_by(Button::Left, 2, y);
            editor.session.pointer_up_by(Button::Left, 2, y);
            assert_ne!(editor.session.doc().cel(1, 6).unwrap(), &drawing, "drew");
            check(
                &mut surface,
                &mut editor,
                &format!("a click in one frame at row {y}"),
            );
        }
        // Enter with a one-shot tool at the cell cursor.
        editor.session.tool = Tool::Fill;
        let drawing = editor.session.doc().cel(1, 6).unwrap().clone();
        let mut cursor = crate::key_cursor::KeyCursor {
            at: Some((9, 4)),
            pressed: None,
        };
        cursor.press(&mut editor.session, Button::Left);
        assert_ne!(editor.session.doc().cel(1, 6).unwrap(), &drawing, "filled");
        check(&mut surface, &mut editor, "Enter with Fill");
        // A stroke cut short by a change of frame, then one cancelled.
        editor.session.tool = Tool::Pencil;
        editor.session.pointer_down(1, 5);
        editor.session.pointer_drag(4, 5);
        editor.session.set_frame(5);
        check(&mut surface, &mut editor, "a stroke ended by another frame");
        editor.session.pointer_down(1, 3);
        editor.session.pointer_drag(4, 3);
        editor.session.cancel_pointer_gesture();
        check(&mut surface, &mut editor, "a stroke cancelled");
    }

    #[test]
    fn the_onion_skin_follows_its_span_and_solo_while_a_gesture_holds_a_layer_still() {
        use crate::animation::{OnionSpan, onion_image};
        let ctx = egui::Context::default();
        let mut editor = moving_editor();
        let mut surface = Surface {
            onion: Some(OnionSpan {
                before: 2,
                after: 2,
            }),
            ..Surface::default()
        };
        let mut screens = std::collections::HashMap::new();
        let mut check = |surface: &mut Surface, editor: &mut Editor, what: &str| {
            surface.sync(&ctx, editor);
            take_each(&ctx, &mut screens);
            let doc = editor.session.doc();
            let (frame, shape) = (editor.session.frame(), editor.shown_shape());
            let span = surface.onion.unwrap();
            let fresh = onion_image(doc, frame, shape, 1, span, editor.session.solo()).unwrap();
            let id = surface.onion_texture.as_ref().unwrap().id();
            assert!(screens[&id].pixels == color_image(&fresh).pixels, "{what}");
        };
        editor.session.set_frame(6);
        editor.session.set_layer(1);
        check(&mut surface, &mut editor, "before");
        // A press with the pencil holds the layer still until its release.
        editor.session.pointer_down(2, 2);
        assert_eq!(editor.session.still_layer(), Some(1));
        surface.onion = Some(OnionSpan {
            before: 1,
            after: 3,
        });
        check(&mut surface, &mut editor, "another span during the hold");
        editor.session.toggle_solo(1);
        assert_eq!(editor.session.still_layer(), Some(1), "still held");
        check(&mut surface, &mut editor, "a layer in solo during the hold");
        editor.session.pointer_up(2, 2);
        check(&mut surface, &mut editor, "release");
    }
}
