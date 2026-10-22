//! ROLE: The reference picture on the canvas: what lies under the cells, the reference included,
//! and the Reference tool, which moves it and scales it from its corners.
//! INVARIANTS: The texture is uploaded again only when the picture changes, and no side of it
//! passes what the graphics card takes; every empty cell shows the reference, previews included;
//! a whole drag of the tool is one undo step, and lasts only while the canvas follows it: a drag
//! the session ended (an undo, a redo, Escape, a command) is over here too.

use asciitect_core::{CellGeometry, Corner, Picture, Placement, Reference, Tool};
use eframe::egui::{
    self, Color32, ColorImage, CursorIcon, Id, Mesh, Painter, PointerButton, Pos2, Rect, Response,
    Shape, Stroke, StrokeKind, TextureHandle, TextureId, Ui, Vec2, vec2,
};

use crate::canvas::PICTURE_TEXTURE;
use crate::editor::Editor;
use crate::theme;

/// Side of a corner handle, in points.
pub const HANDLE: f32 = 8.0;

/// The corners, in the order their handles are drawn and looked for.
const CORNERS: [Corner; 4] = [
    Corner::TopLeft,
    Corner::TopRight,
    Corner::BottomLeft,
    Corner::BottomRight,
];

/// What lies under the cells: the canvas color, the checkerboard while transparency shows, and
/// the reference. The canvas paints it under the whole drawing, and each preview under every cell
/// it shows without a background, so that the reference shows through every empty cell.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ground {
    pub transparency: bool,
    /// The reference as it shows this frame; `None` when nothing of it does.
    pub reference: Option<ShownReference>,
}

impl Ground {
    /// Paints the ground over `rect`, a part of the drawing on screen.
    pub fn paint(&self, painter: &Painter, rect: Rect) {
        painter.rect_filled(rect, 0.0, theme::CARD);
        if self.transparency {
            crate::canvas_overlay::checkerboard(painter, rect.intersect(painter.clip_rect()));
        }
        if let Some(reference) = &self.reference {
            reference.paint(painter, rect);
        }
    }

    /// Paints the ground over each of `rects`, parts of the drawing on screen, in two shapes at
    /// most however many they are: the floating selection shows it under its empty cells, and
    /// the cost of its frame does not depend on its size.
    pub fn paint_all(&self, painter: &Painter, rects: &[Rect]) {
        if rects.is_empty() {
            return;
        }
        let mut backing = if self.transparency {
            Mesh::with_texture(crate::canvas_overlay::checker_texture(painter.ctx()))
        } else {
            Mesh::default()
        };
        for &rect in rects {
            if self.transparency {
                let uv = crate::canvas_overlay::checker_uv(rect);
                backing.add_rect_with_uv(rect, uv, Color32::WHITE);
            } else {
                backing.add_colored_rect(rect, theme::CARD);
            }
        }
        painter.add(Shape::mesh(backing));
        if let Some(reference) = &self.reference {
            reference.paint_all(painter, rects);
        }
    }
}

/// The reference as the canvas shows it this frame: its texture, and where it lies.
#[derive(Clone, Copy, Debug)]
pub struct ShownReference {
    texture: TextureId,
    /// The whole reference on screen.
    rect: Rect,
    /// The drawing on screen: nothing of the reference shows outside it.
    image: Rect,
    /// The part of the texture the picture covers (see `texture_image`).
    covered: Vec2,
    /// White, as opaque as the reference.
    tint: Color32,
}

impl ShownReference {
    /// The whole picture on screen.
    pub fn rect(&self) -> Rect {
        self.rect
    }

    /// Paints the part of the reference within `clip`, over the drawing and within the painter's
    /// own clip.
    pub fn paint(&self, painter: &Painter, clip: Rect) {
        if let Some((shown, uv)) = self.part(painter, clip) {
            painter.image(self.texture, shown, uv, self.tint);
        }
    }

    /// Paints the parts of the reference within each of `clips`, as one shape.
    pub fn paint_all(&self, painter: &Painter, clips: &[Rect]) {
        let mut mesh = Mesh::with_texture(self.texture);
        for &clip in clips {
            if let Some((shown, uv)) = self.part(painter, clip) {
                mesh.add_rect_with_uv(shown, uv, self.tint);
            }
        }
        if !mesh.is_empty() {
            painter.add(Shape::mesh(mesh));
        }
    }

    /// Where the part of the reference within `clip` lies on screen, and where in the texture;
    /// `None` when nothing of it is in sight there.
    fn part(&self, painter: &Painter, clip: Rect) -> Option<(Rect, Rect)> {
        // WHY: only that part is drawn: the shape sent to the graphics card is never larger than
        // the canvas, and its texture coordinates stay precise, however large the reference or
        // far it was pushed.
        let shown = self
            .rect
            .intersect(self.image)
            .intersect(clip)
            .intersect(painter.clip_rect());
        if !shown.is_positive() {
            return None;
        }
        let uv = |at: Pos2| ((at - self.rect.min) / self.rect.size() * self.covered).to_pos2();
        Some((shown, Rect::from_min_max(uv(shown.min), uv(shown.max))))
    }
}

/// The reference picture as a texture, kept in step with the session.
#[derive(Default)]
pub struct ReferenceTexture {
    /// The texture last uploaded; `None` without a reference.
    uploaded: Option<Uploaded>,
}

/// A picture on the graphics card.
struct Uploaded {
    /// The picture the texture holds.
    picture: Picture,
    /// The largest side the graphics card took when the texture was made.
    max_side: usize,
    texture: TextureHandle,
    /// The part of the texture the picture covers, in texture coordinates (see `texture_image`).
    covered: Vec2,
}

impl ReferenceTexture {
    /// The reference of `editor` as it shows over a drawing at `image`, the screen rect of the
    /// whole drawing; `None` when there is none, or it is hidden, clear or beside the drawing.
    /// Uploads the texture again only when the picture changes, reduced to `max_texture_side`
    /// when larger.
    pub fn shown(
        &mut self,
        ctx: &egui::Context,
        image: Rect,
        editor: &Editor,
    ) -> Option<ShownReference> {
        let Some(reference) = editor.session.reference() else {
            // The graphics memory goes with the reference.
            self.uploaded = None;
            return None;
        };
        let Placement {
            opacity, visible, ..
        } = reference.placement;
        let rect = screen_rect(editor, image)
            .filter(|rect| visible && opacity > 0 && rect.intersect(image).is_positive())?;
        let uploaded = self.upload(ctx, &reference.picture);
        // At most 100 * 255 / 100: it fits.
        let alpha = u8::try_from(u16::from(opacity.min(100)) * 255 / 100).unwrap_or(u8::MAX);
        Some(ShownReference {
            texture: uploaded.texture.id(),
            rect,
            image,
            covered: uploaded.covered,
            tint: Color32::from_white_alpha(alpha),
        })
    }

    /// `picture`, whole and opaque, stretched over `rect` (x, y, width, height in the drawing's
    /// pixels) of a drawing at `image`; `None` when it lies beside the drawing. The same
    /// painting as the reference's, for a picture the session does not hold (the workshop's).
    pub fn picture_shown(
        &mut self,
        ctx: &egui::Context,
        picture: &Picture,
        rect: (i32, i32, u32, u32),
        image: Rect,
        editor: &Editor,
    ) -> Option<ShownReference> {
        let rect = pixels_on_screen(editor, image, rect);
        if !rect.intersect(image).is_positive() {
            return None;
        }
        let uploaded = self.upload(ctx, picture);
        Some(ShownReference {
            texture: uploaded.texture.id(),
            rect,
            image,
            covered: uploaded.covered,
            tint: Color32::WHITE,
        })
    }

    /// Paints the visible reference of `editor` under the cells; `image` is the screen rect of
    /// the whole drawing (see `shown`).
    pub fn paint(&mut self, ctx: &egui::Context, painter: &Painter, image: Rect, editor: &Editor) {
        if let Some(reference) = self.shown(ctx, image, editor) {
            reference.paint(painter, image);
        }
    }

    /// The texture of `picture`: the one held, or a new one when the picture is another or the
    /// graphics card now takes another size.
    fn upload(&mut self, ctx: &egui::Context, picture: &Picture) -> &Uploaded {
        let max_side = ctx.input(|i| i.max_texture_side);
        let current = self.uploaded.as_ref().is_some_and(|uploaded| {
            uploaded.picture.same_pixels(picture) && uploaded.max_side == max_side
        });
        if !current {
            self.uploaded = None;
        }
        self.uploaded.get_or_insert_with(|| {
            let (image, covered) = texture_image(picture, max_side);
            Uploaded {
                picture: picture.clone(),
                max_side,
                // text-ok: the name of the texture
                texture: ctx.load_texture("reference", image, PICTURE_TEXTURE),
                covered,
            }
        })
    }
}

/// What a press of the Reference tool took hold of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Grab {
    /// The inside of the reference: the drag moves it.
    Move,
    /// A corner handle: the drag scales it, the opposite corner staying put.
    Corner(Corner),
}

/// A drag of the Reference tool, kept from one frame to the next in egui's memory.
#[derive(Clone)]
struct Drag {
    grab: Grab,
    /// The reference as it was when the button went down: each frame places it anew from this.
    from: Reference,
    /// The point of the drawing, in its pixels, where the button went down.
    at: Vec2,
}

impl Drag {
    /// The placement once the point pressed has been brought to `to`, in the drawing's pixels,
    /// the travel rounded to the nearest pixel.
    fn placement_to(&self, to: Vec2) -> Placement {
        let travel = to - self.at;
        // WHY: a float cast to an integer saturates, and NaN gives 0: no travel overflows.
        let (dx, dy) = (travel.x.round() as i32, travel.y.round() as i32);
        match self.grab {
            Grab::Move => self.from.moved(dx, dy),
            Grab::Corner(corner) => {
                // The corner follows the pointer's travel rather than jumping to the pointer,
                // which may have taken the handle off its very center.
                let (x, y) = corner_of(&self.from, corner);
                self.from
                    .scaled(corner, (x.saturating_add(dx), y.saturating_add(dy)))
            }
        }
    }
}

/// Where the canvas keeps the drag in progress.
fn drag_id() -> Id {
    Id::new("asciitect-reference-drag")
}

/// The drag the canvas follows, while the session still has it: an undo, a redo, Escape or
/// another gesture ends it there, and then it is over here too, so that what is left of it does
/// not become steps of its own.
fn held(ctx: &egui::Context, editor: &Editor) -> Option<Drag> {
    ctx.data(|data| data.get_temp::<Drag>(drag_id()))
        .filter(|_| editor.session.reference_gesture())
}

/// Follows a press, drag and release of the Reference tool over the canvas. Returns whether it
/// used the pointer this frame.
pub fn gestures(ui: &Ui, response: &Response, editor: &mut Editor, image: Rect) -> bool {
    let held = held(ui.ctx(), editor);
    let following = held.is_some();
    let next = match held {
        Some(drag) => follow(ui, editor, image, drag),
        None => press(ui, response, editor, image),
    };
    let used = following || next.is_some();
    ui.data_mut(|data| match next {
        Some(drag) => {
            data.insert_temp(drag_id(), drag);
        }
        None => data.remove::<Drag>(drag_id()),
    });
    used
}

/// Ends the drag in progress, what it placed staying one undo step, and forgets it. The canvas
/// calls this in each frame in which it does not follow the pointer (it pans, or cannot be
/// edited): a drag kept through such frames could be taken up again by a later drag of the
/// reference begun elsewhere.
pub fn let_go(ui: &Ui, editor: &mut Editor) {
    if held(ui.ctx(), editor).is_some() {
        editor.session.end_reference_gesture();
    }
    ui.data_mut(|data| data.remove::<Drag>(drag_id()));
}

/// Takes hold of the reference at a press of the left button with the Reference tool: a corner
/// handle scales it, the rest of it moves it. A press elsewhere, or on a hidden reference, is
/// not the tool's.
fn press(ui: &Ui, response: &Response, editor: &mut Editor, image: Rect) -> Option<Drag> {
    if editor.session.tool != Tool::Reference {
        return None;
    }
    let pointer = ui.input(|i| i.pointer.clone());
    // As for the cells (`canvas::gestures`): egui restarts its drag at any press while a button
    // is held, so only a press of this very button starts one.
    let primary = PointerButton::Primary;
    if !(response.drag_started_by(primary) && pointer.button_pressed(primary)) {
        return None;
    }
    let pos = pointer.press_origin()?;
    let grab = grab_at(editor, image, pos)?;
    let from = editor.session.reference()?.clone();
    editor.session.begin_reference_gesture();
    Some(Drag {
        grab,
        from,
        at: drawing_point(editor, image, pos),
    })
}

/// Moves or scales the reference with the pointer while the left button is held, and ends the
/// drag, as one undo step, once it is let go or another tool was chosen. A release seen in this
/// frame places the reference where it happened; a pan cannot hide one, since it ends the drag
/// first (`let_go`).
fn follow(ui: &Ui, editor: &mut Editor, image: Rect, drag: Drag) -> Option<Drag> {
    let pointer = ui.input(|i| i.pointer.clone());
    let primary = PointerButton::Primary;
    let tool = editor.session.tool == Tool::Reference;
    let down = pointer.button_down(primary);
    if tool
        && (down || pointer.button_released(primary))
        && let Some(pos) = pointer.latest_pos()
    {
        let placement = drag.placement_to(drawing_point(editor, image, pos));
        editor.session.place_reference(placement);
    }
    if tool && down {
        Some(drag)
    } else {
        editor.session.end_reference_gesture();
        None
    }
}

/// What a press at `pos` would take hold of: a handle, else the inside of the reference. A
/// hidden reference cannot be taken.
fn grab_at(editor: &Editor, image: Rect, pos: Pos2) -> Option<Grab> {
    let rect = screen_rect(editor, image).filter(|_| is_shown(editor))?;
    match corner_at(rect, pos) {
        Some(corner) => Some(Grab::Corner(corner)),
        None => rect.contains(pos).then_some(Grab::Move),
    }
}

/// Whether the drawing has a reference, and shows it.
fn is_shown(editor: &Editor) -> bool {
    editor
        .session
        .reference()
        .is_some_and(|reference| reference.placement.visible)
}

/// The screen rect of the reference, whether shown or hidden; `None` without one.
pub fn screen_rect(editor: &Editor, image: Rect) -> Option<Rect> {
    let rect = editor.session.reference()?.rect();
    Some(pixels_on_screen(editor, image, rect))
}

/// The screen rect of `rect` (x, y, width, height in the drawing's pixels) of a drawing at
/// `image`.
fn pixels_on_screen(
    editor: &Editor,
    image: Rect,
    (x, y, width, height): (i32, i32, u32, u32),
) -> Rect {
    let min = screen_point(editor, image, vec2(x as f32, y as f32));
    let size = vec2(width as f32, height as f32) * points_per_pixel(editor, image);
    Rect::from_min_size(min, size)
}

/// The handle under `pos` of a reference drawn over `rect`, if any. Where handles overlap, on a
/// reference smaller than they are, the nearest corner wins.
pub fn corner_at(rect: Rect, pos: Pos2) -> Option<Corner> {
    let distance = |corner: &Corner| pos.distance_sq(corner_pos(rect, *corner));
    CORNERS
        .into_iter()
        .filter(|corner| handle_rect(rect, *corner).contains(pos))
        .min_by(|a, b| distance(a).total_cmp(&distance(b)))
}

/// Where `corner` of `rect` lies.
fn corner_pos(rect: Rect, corner: Corner) -> Pos2 {
    match corner {
        Corner::TopLeft => rect.left_top(),
        Corner::TopRight => rect.right_top(),
        Corner::BottomLeft => rect.left_bottom(),
        Corner::BottomRight => rect.right_bottom(),
    }
}

/// The handle of `corner` of `rect`: a square of `HANDLE` points around it, half outside.
fn handle_rect(rect: Rect, corner: Corner) -> Rect {
    Rect::from_center_size(corner_pos(rect, corner), Vec2::splat(HANDLE))
}

/// Where `corner` of `reference` lies, in the drawing's pixels.
fn corner_of(reference: &Reference, corner: Corner) -> (i32, i32) {
    let (x, y, width, height) = reference.rect();
    // A far side lies past its start: a sum too large for `i32`, which no picture within the
    // limits of the file reaches, saturates.
    let far = |start: i32, length: u32| {
        i32::try_from(i64::from(start) + i64::from(length)).unwrap_or(i32::MAX)
    };
    match corner {
        Corner::TopLeft => (x, y),
        Corner::TopRight => (far(x, width), y),
        Corner::BottomLeft => (x, far(y, height)),
        Corner::BottomRight => (far(x, width), far(y, height)),
    }
}

/// Outlines the reference and draws its corner handles while the Reference tool is chosen and
/// the reference shown; the handle under the pointer, or the one held, is lit.
pub fn paint_handles(painter: &Painter, editor: &Editor, image: Rect) {
    if editor.session.tool != Tool::Reference || !is_shown(editor) {
        return;
    }
    let Some(rect) = screen_rect(editor, image) else {
        return;
    };
    let ctx = painter.ctx();
    let lit = match held(ctx, editor) {
        Some(drag) => match drag.grab {
            Grab::Corner(corner) => Some(corner),
            Grab::Move => None,
        },
        None => ctx
            .input(|i| i.pointer.hover_pos())
            .and_then(|pos| corner_at(rect, pos)),
    };
    painter.rect_stroke(
        rect,
        0.0,
        Stroke::new(1.0, theme::BLUE),
        StrokeKind::Outside,
    );
    for corner in CORNERS {
        let handle = handle_rect(rect, corner);
        let line = if lit == Some(corner) {
            theme::BLUE
        } else {
            theme::LINE
        };
        painter.rect_filled(handle, 2.0, theme::CARD2);
        painter.rect_stroke(handle, 2.0, Stroke::new(1.0, line), StrokeKind::Inside);
    }
}

/// How the pointer looks over the canvas with the Reference tool: a cross of arrows over the
/// reference, a double arrow on a handle, and the same while it is dragged; `None` elsewhere, or
/// with another tool.
pub fn cursor(ui: &Ui, editor: &Editor, image: Rect) -> Option<CursorIcon> {
    if editor.session.tool != Tool::Reference {
        return None;
    }
    let grab = match held(ui.ctx(), editor) {
        Some(drag) => drag.grab,
        None => grab_at(editor, image, ui.input(|i| i.pointer.hover_pos())?)?,
    };
    Some(match grab {
        Grab::Move => CursorIcon::Move,
        Grab::Corner(Corner::TopLeft | Corner::BottomRight) => CursorIcon::ResizeNwSe,
        Grab::Corner(Corner::TopRight | Corner::BottomLeft) => CursorIcon::ResizeNeSw,
    })
}

/// Screen points per pixel of the drawing, as `image` shows it: the cells in the shape and the
/// font on show, a font being tried included, so the reference keeps its pixels whatever they
/// are.
fn points_per_pixel(editor: &Editor, image: Rect) -> f32 {
    let doc = editor.session.doc();
    let geometry = CellGeometry::of(&doc.font, editor.shown_shape());
    let (width, _) = geometry.image_size(doc.cols(), doc.rows());
    image.width() / width.max(1) as f32
}

/// The point of the drawing, in its pixels, under the screen position `pos`: the inverse of
/// `screen_point`.
fn drawing_point(editor: &Editor, image: Rect, pos: Pos2) -> Vec2 {
    (pos - image.min) / points_per_pixel(editor, image)
}

/// The screen position of the point `pixel` of the drawing, in its pixels.
fn screen_point(editor: &Editor, image: Rect, pixel: Vec2) -> Pos2 {
    image.min + pixel * points_per_pixel(editor, image)
}

/// The picture as texture pixels, no side of which passes `max_side`: as it is, or one texture
/// pixel for each `step` by `step` block of it, their average weighted by their opacity. Returns
/// them with the part of the texture the picture covers: the last row or column of blocks of a
/// reduced picture may hold fewer of its pixels than the others.
fn texture_image(picture: &Picture, max_side: usize) -> (ColorImage, Vec2) {
    let (width, height) = (picture.width() as usize, picture.height() as usize);
    let max_side = max_side.max(1);
    let step = width
        .div_ceil(max_side)
        .max(height.div_ceil(max_side))
        .max(1);
    let rgba = picture.rgba();
    if step == 1 {
        let image = ColorImage::from_rgba_unmultiplied([width, height], rgba);
        return (image, Vec2::splat(1.0));
    }
    let (cols, rows) = (width.div_ceil(step), height.div_ceil(step));
    let mut pixels = Vec::with_capacity(cols * rows);
    for row in 0..rows {
        let (top, bottom) = (row * step, ((row + 1) * step).min(height));
        for col in 0..cols {
            let (left, right) = (col * step, ((col + 1) * step).min(width));
            // Red, green and blue each times the opacity, then the opacity.
            let mut sum = [0_u64; 4];
            for y in top..bottom {
                let line = &rgba[(y * width + left) * 4..(y * width + right) * 4];
                for pixel in line.as_chunks::<4>().0 {
                    let [red, green, blue, alpha] = pixel.map(u64::from);
                    sum[0] += red * alpha;
                    sum[1] += green * alpha;
                    sum[2] += blue * alpha;
                    sum[3] += alpha;
                }
            }
            let count = ((right - left) * (bottom - top)) as u64;
            // Rounded to the nearest; a clear block has no color to keep.
            let average =
                |total: u64, of: u64| u8::try_from((total + of / 2) / of.max(1)).unwrap_or(u8::MAX);
            pixels.push(Color32::from_rgba_unmultiplied(
                average(sum[0], sum[3]),
                average(sum[1], sum[3]),
                average(sum[2], sum[3]),
                average(sum[3], count),
            ));
        }
    }
    let covered = vec2(
        width as f32 / (cols * step) as f32,
        height as f32 / (rows * step) as f32,
    );
    (ColorImage::new([cols, rows], pixels), covered)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::view::View;
    use asciitect_core::{Document, Font, Picture, Placement, Reference};
    use eframe::egui::{Color32, Shape, TextureId, pos2, vec2};

    const RED: [u8; 4] = [255, 0, 0, 255];

    /// A picture of `width` by `height` pixels of one color, with a PNG stand-in.
    fn picture(width: u32, height: u32, rgba: [u8; 4]) -> Picture {
        let pixels: Arc<[u8]> = rgba.repeat(width as usize * height as usize).into();
        Picture::new(width, height, pixels, vec![0x89, b'P', b'N', b'G'].into()).unwrap()
    }

    /// 16 by 8 cells of 8 by 8 pixels, 128 by 64 pixels, holding a red 2:1 picture 64 pixels
    /// wide at (16, 8).
    fn editor() -> Editor {
        let reference = Reference {
            picture: picture(4, 2, RED),
            placement: Placement {
                x: 16,
                y: 8,
                width: 64,
                opacity: 100,
                visible: true,
            },
        };
        let doc = Document::new(16, 8, Font::new(8, 8).unwrap())
            .unwrap()
            .with_reference(Some(reference))
            .unwrap();
        Editor::new(doc)
    }

    fn close(a: Vec2, b: Vec2) -> bool {
        (a - b).length() < 1e-3
    }

    #[test]
    fn a_screen_point_maps_to_drawing_pixels_at_any_zoom() {
        let editor = editor();
        let area = Rect::from_min_size(pos2(100.0, 50.0), vec2(400.0, 300.0));
        let image_px = vec2(128.0, 64.0);
        for ppp in [1.0, 2.0] {
            for zoom in [0.25, 1.0, 3.0] {
                let view = View {
                    zoom,
                    pan: vec2(7.0, -3.0),
                };
                let image = view.image_rect(area, image_px, ppp);
                // `image_rect` shows pixel (a, b) of the drawing `zoom / ppp` points per pixel
                // from its corner: the conversion goes the other way.
                let points_per_pixel = zoom / ppp;
                for pixel in [
                    vec2(0.0, 0.0),
                    vec2(16.0, 8.0),
                    vec2(128.0, 64.0),
                    vec2(-40.5, 100.25),
                ] {
                    let screen = image.min + pixel * points_per_pixel;
                    let back = drawing_point(&editor, image, screen);
                    assert!(
                        close(back, pixel),
                        "{zoom}x at {ppp}: {back:?}, not {pixel:?}"
                    );
                    let there = screen_point(&editor, image, pixel);
                    assert!(close(there.to_vec2(), screen.to_vec2()), "{zoom}x at {ppp}");
                }
                let rect = screen_rect(&editor, image).unwrap();
                let expected = Rect::from_min_size(
                    image.min + vec2(16.0, 8.0) * points_per_pixel,
                    vec2(64.0, 32.0) * points_per_pixel,
                );
                assert!(
                    close(rect.min.to_vec2(), expected.min.to_vec2()),
                    "{rect:?}"
                );
                assert!(close(rect.size(), expected.size()), "{rect:?}");
            }
        }
    }

    #[test]
    fn a_handle_is_found_at_each_corner_and_nowhere_else() {
        let rect = Rect::from_min_max(pos2(10.0, 20.0), pos2(110.0, 70.0));
        let half = HANDLE / 2.0;
        let corners = [
            (Corner::TopLeft, rect.left_top()),
            (Corner::TopRight, rect.right_top()),
            (Corner::BottomLeft, rect.left_bottom()),
            (Corner::BottomRight, rect.right_bottom()),
        ];
        for (corner, at) in corners {
            assert_eq!(corner_at(rect, at), Some(corner));
            // Anywhere in the handle, inside the rectangle or out of it.
            for offset in [
                vec2(-half, -half),
                vec2(half, half),
                vec2(half, -half),
                vec2(-half, half),
                vec2(1.0, -2.0),
            ] {
                assert_eq!(corner_at(rect, at + offset), Some(corner), "{offset:?}");
            }
            // Just past it, on each side.
            for offset in [
                vec2(half + 0.5, 0.0),
                vec2(-half - 0.5, 0.0),
                vec2(0.0, half + 0.5),
                vec2(0.0, -half - 0.5),
            ] {
                assert_eq!(corner_at(rect, at + offset), None, "{corner:?} {offset:?}");
            }
        }
        assert_eq!(corner_at(rect, rect.center()), None);
        assert_eq!(
            corner_at(rect, pos2(60.0, 20.0)),
            None,
            "the middle of a side"
        );
        assert_eq!(corner_at(rect, pos2(500.0, -500.0)), None);
        // A reference smaller than a handle: the nearest corner is the one held.
        let tiny = Rect::from_min_size(pos2(0.0, 0.0), vec2(4.0, 4.0));
        assert_eq!(corner_at(tiny, pos2(3.5, 3.5)), Some(Corner::BottomRight));
        assert_eq!(corner_at(tiny, pos2(0.5, 3.5)), Some(Corner::BottomLeft));
        assert_eq!(corner_at(tiny, pos2(3.5, 0.5)), Some(Corner::TopRight));
        assert_eq!(corner_at(tiny, pos2(0.5, 0.5)), Some(Corner::TopLeft));
    }

    /// One frame of `texture` painting `editor` over a drawing at `image`: the sizes of the
    /// textures uploaded, and how many images were drawn.
    fn frame(
        ctx: &egui::Context,
        texture: &mut ReferenceTexture,
        editor: &Editor,
        image: Rect,
    ) -> (Vec<[usize; 2]>, usize) {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0))),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            texture.paint(ui.ctx(), ui.painter(), image, editor);
        });
        let uploads = output
            .textures_delta
            .set
            .iter()
            // The default texture holds egui's own font.
            .filter(|(id, _)| **id != TextureId::default())
            .flat_map(|(_, deltas)| deltas.iter())
            .map(|delta| delta.image.size())
            .collect();
        let images = output
            .shapes
            .iter()
            .filter(|shape| {
                matches!(&shape.shape, Shape::Mesh(mesh) if mesh.texture_id != TextureId::default())
            })
            .count();
        output.textures_delta.clear();
        (uploads, images)
    }

    #[test]
    fn the_texture_is_uploaded_again_only_when_the_picture_changes() {
        let ctx = egui::Context::default();
        let mut editor = editor();
        let mut texture = ReferenceTexture::default();
        let image = Rect::from_min_size(pos2(100.0, 100.0), vec2(256.0, 128.0));
        assert_eq!(frame(&ctx, &mut texture, &editor, image), (vec![[4, 2]], 1));
        assert_eq!(frame(&ctx, &mut texture, &editor, image), (vec![], 1));
        let moved = editor.session.reference().unwrap().moved(5, 5);
        editor.session.place_reference(moved);
        assert_eq!(
            frame(&ctx, &mut texture, &editor, image),
            (vec![], 1),
            "moved, it keeps its texture"
        );
        editor.session.toggle_reference();
        assert_eq!(
            frame(&ctx, &mut texture, &editor, image),
            (vec![], 0),
            "hidden"
        );
        editor.session.toggle_reference();
        assert_eq!(
            frame(&ctx, &mut texture, &editor, image),
            (vec![], 1),
            "shown again, with the texture it kept"
        );
        editor.session.set_reference(picture(6, 3, RED));
        assert_eq!(frame(&ctx, &mut texture, &editor, image), (vec![[6, 3]], 1));
        editor.session.remove_reference();
        assert_eq!(frame(&ctx, &mut texture, &editor, image), (vec![], 0));
    }

    #[test]
    fn a_transparent_reference_or_one_off_the_canvas_draws_nothing() {
        let ctx = egui::Context::default();
        let mut editor = editor();
        let mut texture = ReferenceTexture::default();
        let image = Rect::from_min_size(pos2(100.0, 100.0), vec2(256.0, 128.0));
        let placement = editor.session.reference().unwrap().placement;
        editor.session.place_reference(Placement {
            opacity: 0,
            ..placement
        });
        assert_eq!(frame(&ctx, &mut texture, &editor, image).1, 0, "opacity 0");
        // Beside the drawing: nothing of it lies over the cells.
        editor.session.place_reference(Placement {
            x: 200,
            ..placement
        });
        assert_eq!(
            frame(&ctx, &mut texture, &editor, image).1,
            0,
            "off the drawing"
        );
    }

    #[test]
    fn only_the_part_over_the_drawing_is_drawn_whatever_the_size_of_the_reference() {
        let ctx = egui::Context::default();
        let mut editor = editor();
        let mut texture = ReferenceTexture::default();
        let image = Rect::from_min_size(pos2(100.0, 100.0), vec2(256.0, 128.0));
        let placement = editor.session.reference().unwrap().placement;
        // 65536 pixels wide, starting far left: the quad drawn is the drawing, not the picture.
        editor.session.place_reference(Placement {
            x: -60_000,
            y: -1000,
            width: asciitect_core::MAX_REFERENCE_WIDTH,
            ..placement
        });
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0))),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            texture.paint(ui.ctx(), ui.painter(), image, &editor);
        });
        output.textures_delta.clear();
        let drawn: Vec<Rect> = output
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                Shape::Mesh(mesh) if mesh.texture_id != TextureId::default() => {
                    Some(mesh.calc_bounds())
                }
                _ => None,
            })
            .collect();
        assert_eq!(drawn, vec![image]);
    }

    #[test]
    fn a_picture_too_large_for_the_graphics_card_is_reduced_by_averaging_blocks() {
        // 5 by 2 pixels into 2 a side: blocks of 3 by 3, the last column holding 2 of them.
        let mut rgba = Vec::new();
        for _ in 0..2 {
            rgba.extend_from_slice(&[255, 0, 0, 255, 255, 0, 0, 255, 0, 0, 255, 255]);
            rgba.extend_from_slice(&[0, 255, 0, 255, 0, 0, 0, 0]);
        }
        let picture = Picture::new(5, 2, rgba.into(), vec![0x89, b'P', b'N', b'G'].into()).unwrap();
        let (image, covered) = texture_image(&picture, 2);
        assert_eq!(image.size, [2, 1]);
        // Two reds and a blue; a green and a clear pixel, which adds no color.
        assert_eq!(
            image.pixels[0],
            Color32::from_rgba_unmultiplied(170, 0, 85, 255)
        );
        assert_eq!(
            image.pixels[1],
            Color32::from_rgba_unmultiplied(0, 255, 0, 128)
        );
        assert!(close(covered, vec2(5.0 / 6.0, 2.0 / 3.0)), "{covered:?}");
        // Within the limit, the picture goes as it is.
        let (whole, covered) = texture_image(&picture, 5);
        assert_eq!(whole.size, [5, 2]);
        assert_eq!(covered, vec2(1.0, 1.0));
    }

    #[test]
    fn a_frame_too_large_for_the_graphics_card_is_uploaded_reduced() {
        // egui assumes 2048 a side before a window reports its own: 4100 pixels take 3 a texel.
        let ctx = egui::Context::default();
        let mut editor = editor();
        editor.session.set_reference(picture(4100, 3, RED));
        let mut texture = ReferenceTexture::default();
        let image = Rect::from_min_size(pos2(100.0, 100.0), vec2(256.0, 128.0));
        assert_eq!(frame(&ctx, &mut texture, &editor, image).0, vec![[1367, 1]]);
    }
}
