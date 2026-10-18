//! The reference picture on the canvas: shown under the cells, hidden with H, moved and scaled
//! with the Reference tool, each gesture one undo step.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::common::*;
use asciitect_app::editor::Editor;
use asciitect_app::reference::{self, HANDLE};
use asciitect_app::shortcuts::Action;
use asciitect_app::view::View;
use asciitect_app::{App, frame, theme};
use asciitect_core::{Cell, ColorId, Document, GlyphId, Ink, Picture, Placement, Reference, Tool};
use eframe::egui::accesskit::Role;
use eframe::egui::epaint::Primitive;
use eframe::egui::{
    self, Color32, ColorImage, Event, Key, Modifiers, PointerButton, Pos2, Rect, TextureId, Vec2,
    vec2,
};
use egui_kittest::kittest::Queryable;

const RED: [u8; 4] = [255, 0, 0, 255];

/// Where the drawings of these tests hold their reference: 64 by 32 pixels at (16, 8), as it is.
const PLACED: Placement = Placement {
    x: 16,
    y: 8,
    width: 64,
    opacity: 100,
    visible: true,
};

/// A picture of `width` by `height` pixels of one color.
fn picture(width: u32, height: u32, rgba: [u8; 4]) -> Picture {
    let pixels = rgba.repeat(width as usize * height as usize);
    asciitect_io::picture_from_rgba(width, height, pixels).unwrap()
}

/// 16 by 8 cells of the built-in font, 128 by 64 pixels, holding a red 2:1 picture `PLACED`.
fn drawing() -> Document {
    let reference = Reference {
        picture: picture(4, 2, RED),
        placement: PLACED,
    };
    Document::new(16, 8, asciitect_io::default_font())
        .unwrap()
        .with_reference(Some(reference))
        .unwrap()
}

/// The window showing `doc` at zoom 2: a pixel of the drawing is two points.
fn window_at_zoom_2(doc: Document) -> Window {
    let mut app = App::new();
    app.editor = Editor::new(doc);
    zoomed(window_of(app))
}

fn zoomed(mut window: Window) -> Window {
    assert_eq!(window.ctx.pixels_per_point(), 1.0);
    window.state_mut().editor.view = View {
        zoom: 2.0,
        pan: Vec2::ZERO,
    };
    window.run();
    window
}

fn key(window: &mut Window, key: Key) {
    window.key_press(key);
    window.run();
}

fn ctrl(window: &mut Window, key: Key) {
    window.key_press_modifiers(Modifiers::COMMAND, key);
    window.run();
}

/// The screen rectangle of the whole drawing, from where the window drew the canvas.
fn image_rect(window: &Window) -> Rect {
    let area = window.get_by_label("Canvas").rect();
    let editor = &window.state().editor;
    let (width, height) = frame::display(editor.session.doc(), editor.shown_shape(), u32::MAX).size;
    let image_px = vec2(width as f32, height as f32);
    editor
        .view
        .image_rect(area, image_px, window.ctx.pixels_per_point())
}

/// The reference's rectangle on screen.
fn reference_rect(window: &Window) -> Rect {
    reference::screen_rect(&window.state().editor, image_rect(window)).expect("a reference")
}

fn placement(window: &Window) -> Option<Placement> {
    let session = &window.state().editor.session;
    session.reference().map(|reference| reference.placement)
}

fn can_undo(window: &Window) -> bool {
    window.state().editor.session.can_undo()
}

#[test]
fn h_hides_and_shows_the_reference_as_one_undo_step() {
    let mut window = window_at_zoom_2(drawing());
    key(&mut window, Key::H);
    assert_eq!(
        placement(&window),
        Some(Placement {
            visible: false,
            ..PLACED
        })
    );
    ctrl(&mut window, Key::Z);
    assert_eq!(placement(&window), Some(PLACED));
    assert!(!can_undo(&window), "hiding was a single step");
    key(&mut window, Key::H);
    key(&mut window, Key::H);
    assert_eq!(placement(&window), Some(PLACED), "shown again");
    ctrl(&mut window, Key::Z);
    assert_eq!(
        placement(&window),
        Some(Placement {
            visible: false,
            ..PLACED
        })
    );
    assert_eq!(
        Action::ToggleReference.tip(),
        "Show or hide the reference · H"
    );
}

#[test]
fn p_and_the_ninth_tool_button_choose_the_reference_tool() {
    let mut window = window_at_zoom_2(drawing());
    key(&mut window, Key::P);
    assert_eq!(window.state().editor.session.tool, Tool::Reference);
    key(&mut window, Key::B);
    window
        .get_by_role_and_label(Role::Button, "Reference tool")
        .click();
    window.run();
    assert_eq!(window.state().editor.session.tool, Tool::Reference);
    assert_eq!(Action::ReferenceTool.tip(), "Reference tool · P");
}

#[test]
fn dragging_with_the_reference_tool_moves_it_as_one_undo_step() {
    let mut window = window_at_zoom_2(drawing());
    key(&mut window, Key::P);
    let start = reference_rect(&window).center();
    drag_points(
        &mut window,
        &[
            start,
            start + vec2(10.0, 0.0),
            start + vec2(25.0, 1.0),
            start + vec2(40.0, 0.0),
        ],
    );
    assert_eq!(
        placement(&window),
        Some(Placement {
            x: PLACED.x + 20,
            ..PLACED
        }),
        "40 points at zoom 2 are 20 pixels"
    );
    assert_eq!(painted(&window), 0, "the tool writes no cell");
    ctrl(&mut window, Key::Z);
    assert_eq!(placement(&window), Some(PLACED));
    assert!(!can_undo(&window), "the whole drag was one step");
}

#[test]
fn dragging_a_corner_scales_it_keeping_proportions() {
    let mut window = window_at_zoom_2(drawing());
    key(&mut window, Key::P);
    let corner = reference_rect(&window).right_bottom();
    // Taken a little inside the handle: the corner follows the pointer's travel, it does not
    // jump to it.
    let held = corner - vec2(2.0, 1.0);
    drag_points(
        &mut window,
        &[held, held + vec2(8.0, 3.0), held + vec2(20.0, 10.0)],
    );
    // 20 points across and 10 down at zoom 2 are 10 and 5 pixels: 74 wide, and the picture's
    // 2:1 makes it 37 high. The top left corner stays where it was.
    let reference = window.state().editor.session.reference().unwrap().clone();
    assert_eq!(reference.rect(), (16, 8, 74, 37));
    ctrl(&mut window, Key::Z);
    assert_eq!(placement(&window), Some(PLACED));
    assert!(!can_undo(&window), "the whole drag was one step");
    // From the top left handle, the bottom right corner stays.
    let corner = reference_rect(&window).left_top();
    drag_points(&mut window, &[corner, corner + vec2(32.0, 16.0)]);
    let reference = window.state().editor.session.reference().unwrap().clone();
    assert_eq!(reference.rect(), (32, 16, 48, 24));
}

#[test]
fn the_reference_tool_does_nothing_without_a_reference() {
    let mut window = window();
    key(&mut window, Key::P);
    drag(&mut window, &[(2, 2), (5, 3), (8, 4)]);
    assert!(!can_undo(&window));
    assert_eq!(painted(&window), 0);
    assert!(window.state().editor.session.reference().is_none());
}

#[test]
fn the_reference_tool_leaves_a_hidden_reference_where_it_is() {
    let mut window = window_at_zoom_2(drawing());
    key(&mut window, Key::H);
    key(&mut window, Key::P);
    let start = reference_rect(&window).center();
    drag_points(&mut window, &[start, start + vec2(40.0, 20.0)]);
    assert_eq!(
        placement(&window),
        Some(Placement {
            visible: false,
            ..PLACED
        })
    );
    ctrl(&mut window, Key::Z);
    assert_eq!(
        placement(&window),
        Some(PLACED),
        "only the hiding was a step"
    );
    // A press beside the reference does nothing either.
    let beside = reference_rect(&window).right_top() + vec2(30.0, 10.0);
    drag_points(&mut window, &[beside, beside + vec2(40.0, 20.0)]);
    assert_eq!(placement(&window), Some(PLACED));
    assert!(!can_undo(&window));
}

#[test]
fn undoing_the_import_during_a_drag_cancels_the_drag() {
    // Whether the drag has placed the reference before the undo or not.
    for moved_first in [false, true] {
        let mut app = App::new();
        app.editor = Editor::blank(16, 8).unwrap();
        // The import: one undo step.
        app.editor.session.set_reference(picture(4, 2, RED));
        let mut window = window_of(app);
        key(&mut window, Key::P);
        let start = reference_rect(&window).center();
        window.event(Event::PointerMoved(start));
        window.event(button(start, PointerButton::Primary, true));
        // The drag's own step first, when it placed anything, then the import.
        let mut undos = 1;
        if moved_first {
            window.event(Event::PointerMoved(start + vec2(10.0, 0.0)));
            window.event(Event::PointerMoved(start + vec2(20.0, 5.0)));
            undos = 2;
        }
        for _ in 0..undos {
            window.key_press_modifiers(Modifiers::COMMAND, Key::Z);
        }
        // The button is still held: the rest of the drag finds no reference.
        let end = start + vec2(50.0, 8.0);
        window.event(Event::PointerMoved(start + vec2(30.0, 4.0)));
        window.event(Event::PointerMoved(end));
        window.event(button(end, PointerButton::Primary, false));
        window.run();
        let session = &window.state().editor.session;
        assert!(session.reference().is_none(), "moved first: {moved_first}");
        assert!(!session.reference_gesture());
        assert!(!session.can_undo(), "nothing was recorded after the undo");
        assert!(session.can_redo());
        // Redone, the import is back as it was made: the drag after the undo placed nothing.
        // 16 by 8 cells of 8 by 8 pixels.
        let fitted = Reference::fitted(picture(4, 2, RED), 128, 64).placement;
        ctrl(&mut window, Key::Y);
        assert_eq!(
            placement(&window),
            Some(fitted),
            "moved first: {moved_first}"
        );
    }
}

#[test]
fn the_reference_and_its_tool_move_no_button_and_not_the_drawing() {
    let mut window = window_at_zoom_2(drawing());
    let buttons = |window: &Window| {
        Action::ALL
            .iter()
            .filter(|action| action.tool().is_some())
            .map(|action| {
                window
                    .get_by_role_and_label(Role::Button, action.label())
                    .rect()
            })
            .collect::<Vec<Rect>>()
    };
    let before = (buttons(&window), image_rect(&window));
    key(&mut window, Key::P);
    assert_eq!((buttons(&window), image_rect(&window)), before, "the tool");
    key(&mut window, Key::H);
    assert_eq!((buttons(&window), image_rect(&window)), before, "hidden");
    window.state_mut().editor.session.remove_reference();
    window.run();
    assert_eq!((buttons(&window), image_rect(&window)), before, "removed");
}

/// Keeps every texture the window sends to the graphics card, so that a test can tell what the
/// screen shows at a point without one (see `shown_at`).
#[derive(Clone, Default)]
struct Screen(Rc<RefCell<HashMap<TextureId, ColorImage>>>);

impl egui_kittest::TestRenderer for Screen {
    fn handle_delta(&mut self, delta: &mut egui::TexturesDelta) {
        let mut textures = self.0.borrow_mut();
        for (id, changes) in delta.set.drain() {
            for change in changes {
                let egui::ImageData::Color(image) = change.image;
                match change.pos {
                    None => {
                        textures.insert(id, (*image).clone());
                    }
                    Some([left, top]) => {
                        let texture = textures.get_mut(&id).expect("a patch of a known texture");
                        for y in 0..image.height() {
                            for x in 0..image.width() {
                                texture[(left + x, top + y)] = image[(x, y)];
                            }
                        }
                    }
                }
            }
        }
        for id in delta.free.drain() {
            textures.remove(&id);
        }
    }

    fn render(
        &mut self,
        _: &egui::Context,
        _: &egui::FullOutput,
    ) -> Result<image::RgbaImage, String> {
        Err("this stand-in keeps textures and draws nothing".to_owned())
    }
}

/// The window showing `doc` at zoom 2, its textures kept by `screen`.
fn window_seen_by(doc: Document, screen: &Screen) -> Window {
    let mut app = App::new();
    app.editor = Editor::new(doc);
    app.pilot = asciitect_app::work::Pilot::InFrame { budget: u64::MAX };
    let mut window = egui_kittest::Harness::builder()
        .with_size(vec2(1240.0, 820.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(60)
        .renderer(screen.clone())
        .build_ui_state(|ui, app: &mut App| app.show(ui), app);
    window.run();
    zoomed(window)
}

/// The color the screen shows at `pos`, worked out without a graphics card: every triangle the
/// window painted there, in the order it painted them, its texel times its color laid over what
/// lies below, as egui's renderers blend (premultiplied alpha, in gamma space). The point is
/// taken a hair off `pos`, so that it never sits on the edge two triangles share.
fn shown_at(window: &Window, screen: &Screen, pos: Pos2) -> Color32 {
    let pos = pos + vec2(0.013, 0.021);
    let primitives = window.ctx.tessellate(
        window.output().shapes.clone(),
        window.ctx.pixels_per_point(),
    );
    let textures = screen.0.borrow();
    let mut shown = [0.0_f32; 4];
    for primitive in &primitives {
        let Primitive::Mesh(mesh) = &primitive.primitive else {
            continue;
        };
        if !primitive.clip_rect.contains(pos) {
            continue;
        }
        let texture = &textures[&mesh.texture_id];
        for triangle in mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = triangle.map(|i| mesh.vertices[i as usize]);
            let Some(weights) = barycentric([a.pos, b.pos, c.pos], pos) else {
                continue;
            };
            let uv = a.uv.to_vec2() * weights[0]
                + b.uv.to_vec2() * weights[1]
                + c.uv.to_vec2() * weights[2];
            let texel = sample(texture, uv);
            let tint = [a.color, b.color, c.color].map(|color| color.to_array());
            let alpha = 1.0 - texel[3] * mix(tint, weights, 3);
            for (channel, value) in shown.iter_mut().enumerate() {
                *value = texel[channel] * mix(tint, weights, channel) + *value * alpha;
            }
        }
    }
    let [r, g, b, a] = shown.map(|value| (value * 255.0).round() as u8);
    Color32::from_rgba_premultiplied(r, g, b, a)
}

/// The weights of the corners of a triangle at `p`, or `None` when `p` lies outside it.
fn barycentric([a, b, c]: [Pos2; 3], p: Pos2) -> Option<[f32; 3]> {
    let cross = |o: Pos2, u: Pos2, v: Pos2| (u.x - o.x) * (v.y - o.y) - (u.y - o.y) * (v.x - o.x);
    let area = cross(a, b, c);
    if area == 0.0 {
        return None;
    }
    let weights = [
        cross(b, c, p) / area,
        cross(c, a, p) / area,
        cross(a, b, p) / area,
    ];
    weights
        .iter()
        .all(|weight| *weight >= 0.0)
        .then_some(weights)
}

/// One channel of three vertex colors, mixed by `weights`, from 0 to 1.
fn mix(colors: [[u8; 4]; 3], weights: [f32; 3], channel: usize) -> f32 {
    (0..3)
        .map(|i| f32::from(colors[i][channel]) / 255.0 * weights[i])
        .sum()
}

/// The texel at `uv`, nearest, premultiplied, from 0 to 1.
fn sample(texture: &ColorImage, uv: Vec2) -> [f32; 4] {
    let [width, height] = texture.size;
    // A float cast to an unsigned integer saturates: a coordinate below 0 is texel 0.
    let x = ((uv.x * width as f32) as usize).min(width - 1);
    let y = ((uv.y * height as f32) as usize).min(height - 1);
    texture[(x, y)]
        .to_array()
        .map(|value| f32::from(value) / 255.0)
}

fn color(rgb: asciitect_core::Rgb) -> Color32 {
    Color32::from_rgb(rgb.r, rgb.g, rgb.b)
}

#[test]
fn the_reference_shows_under_empty_cells_and_not_under_filled_ones() {
    let mut doc = Document::new(16, 8, asciitect_io::default_font()).unwrap();
    let bg = ColorId(4);
    doc.cel_mut(0, 0).unwrap().set(
        0,
        0,
        Cell {
            ink: None,
            bg: Some(bg),
        },
    );
    let background = color(doc.palette.get(bg).unwrap());
    assert_ne!(background, Color32::RED);
    let reference = Reference {
        picture: picture(2, 1, RED),
        placement: Placement {
            x: 0,
            y: 0,
            width: 128,
            ..PLACED
        },
    };
    let doc = doc.with_reference(Some(reference)).unwrap();
    let screen = Screen::default();
    let mut window = window_seen_by(doc, &screen);
    assert!(!window.state().panels.surface.transparency);
    assert_eq!(
        shown_at(&window, &screen, cell_center(&window, 1, 0)),
        Color32::RED,
        "an empty cell shows the reference"
    );
    assert_eq!(
        shown_at(&window, &screen, cell_center(&window, 0, 0)),
        background,
        "a cell with a background hides it"
    );
    key(&mut window, Key::H);
    assert_eq!(
        shown_at(&window, &screen, cell_center(&window, 1, 0)),
        theme::CARD,
        "hidden, the empty cell shows the canvas"
    );
}

#[test]
fn the_reference_shows_at_its_opacity() {
    let screen = Screen::default();
    let mut window = window_seen_by(drawing(), &screen);
    let center = reference_rect(&window).center();
    let session = &mut window.state_mut().editor.session;
    session.place_reference(Placement {
        opacity: 50,
        ..PLACED
    });
    window.run();
    // Half of 255 is 127 over the card color: 127 + 22 * 128 / 255 of red, and so on.
    let blend = |red: u8, card: u8| {
        (f32::from(red) * 127.0 / 255.0 + f32::from(card) * (1.0 - 127.0 / 255.0)).round() as u8
    };
    let shown = shown_at(&window, &screen, center);
    let [card_r, card_g, card_b, _] = theme::CARD.to_array();
    assert_eq!(
        shown,
        Color32::from_rgb(blend(255, card_r), blend(0, card_g), blend(0, card_b))
    );
}

#[test]
fn the_handles_show_only_with_the_reference_tool() {
    let screen = Screen::default();
    let mut window = window_seen_by(drawing(), &screen);
    let corners = |window: &Window| {
        let rect = reference_rect(window);
        [
            rect.left_top(),
            rect.right_top(),
            rect.left_bottom(),
            rect.right_bottom(),
        ]
    };
    for at in corners(&window) {
        assert_ne!(shown_at(&window, &screen, at), theme::CARD2, "{at:?}");
    }
    key(&mut window, Key::P);
    for at in corners(&window) {
        assert_eq!(
            shown_at(&window, &screen, at),
            theme::CARD2,
            "a handle at {at:?}"
        );
        // The handle is HANDLE points a side around its corner.
        let outside = at + vec2(HANDLE, HANDLE);
        assert_ne!(shown_at(&window, &screen, outside), theme::CARD2);
    }
    key(&mut window, Key::H);
    for at in corners(&window) {
        assert_ne!(
            shown_at(&window, &screen, at),
            theme::CARD2,
            "a hidden reference has no handles"
        );
    }
}

#[test]
fn h_during_a_drag_hides_the_reference_and_ends_the_drag() {
    let mut window = window_at_zoom_2(drawing());
    key(&mut window, Key::P);
    let start = reference_rect(&window).center();
    window.event(Event::PointerMoved(start));
    window.event(button(start, PointerButton::Primary, true));
    window.event(Event::PointerMoved(start + vec2(10.0, 0.0)));
    window.key_press(Key::H);
    // The button is still held: the rest of the drag is no longer part of it.
    let end = start + vec2(40.0, 6.0);
    window.event(Event::PointerMoved(start + vec2(30.0, 2.0)));
    window.event(Event::PointerMoved(end));
    window.event(button(end, PointerButton::Primary, false));
    window.run();
    let dragged = Placement {
        x: PLACED.x + 5,
        ..PLACED
    };
    assert_eq!(
        placement(&window),
        Some(Placement {
            visible: false,
            ..dragged
        }),
        "hidden where the drag had brought it"
    );
    ctrl(&mut window, Key::Z);
    assert_eq!(placement(&window), Some(dragged), "the hiding was one step");
    ctrl(&mut window, Key::Z);
    assert_eq!(
        placement(&window),
        Some(PLACED),
        "the drag before it another"
    );
    assert!(!can_undo(&window));
}

#[test]
fn a_drag_the_canvas_stopped_following_does_not_come_back() {
    for interruption in ["panning", "not editable"] {
        let mut window = window_at_zoom_2(drawing());
        key(&mut window, Key::P);
        let start = reference_rect(&window).center();
        window.event(Event::PointerMoved(start));
        window.event(button(start, PointerButton::Primary, true));
        window.event(Event::PointerMoved(start + vec2(10.0, 0.0)));
        window.run();
        let dragged = Placement {
            x: PLACED.x + 5,
            ..PLACED
        };
        assert_eq!(placement(&window), Some(dragged), "{interruption}");
        let space = |pressed| Event::Key {
            key: Key::Space,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        if interruption == "panning" {
            window.event(space(true));
            window.event(Event::PointerMoved(start + vec2(20.0, 0.0)));
            window.event(space(false));
            window.run();
        } else {
            // The size panel open leaves the canvas not editable.
            let panel = &mut window.state_mut().panels.resize;
            (panel.open, panel.cols, panel.rows) = (true, 16, 8);
            window.event(Event::PointerMoved(start + vec2(20.0, 0.0)));
            window.run();
            window.state_mut().panels.resize.open = false;
            window.run();
        }
        assert!(
            !window.state().editor.session.reference_gesture(),
            "{interruption}: the drag is over"
        );
        assert_eq!(placement(&window), Some(dragged), "{interruption}");
        // Another drag of the reference begins elsewhere, as the opacity slider's will, while
        // the button is still held over the canvas: the canvas's drag stays over.
        window.state_mut().editor.session.begin_reference_gesture();
        let end = start + vec2(40.0, 10.0);
        window.event(Event::PointerMoved(start + vec2(30.0, 5.0)));
        window.event(Event::PointerMoved(end));
        window.event(button(end, PointerButton::Primary, false));
        window.run();
        assert_eq!(placement(&window), Some(dragged), "{interruption}");
        window.state_mut().editor.session.end_reference_gesture();
        ctrl(&mut window, Key::Z);
        assert_eq!(placement(&window), Some(PLACED), "{interruption}");
        assert!(!can_undo(&window), "{interruption}: the drag was one step");
    }
}

/// A point of `cell`, on screen, that `glyph` leaves blank: the center of one of its pixels away
/// from the edges, which the hover outline takes.
fn blank_spot(window: &Window, cell: Rect, glyph: GlyphId) -> Pos2 {
    let font = &window.state().editor.session.doc().font;
    let (cell_w, cell_h) = (font.cell_w(), font.cell_h());
    let (x, y) = (1..cell_h - 1)
        .flat_map(|y| (1..cell_w - 1).map(move |x| (x, y)))
        .find(|&(x, y)| !font.pixel(glyph, x, y))
        .expect("a pixel the glyph leaves blank");
    let pixel = cell.width() / cell_w as f32;
    cell.min + vec2(x as f32 + 0.5, y as f32 + 0.5) * pixel
}

#[test]
fn an_empty_cell_of_a_preview_still_shows_the_reference() {
    // A red reference over the whole drawing, and a glyph without a background at (3, 0).
    let mut doc = Document::new(16, 8, asciitect_io::default_font()).unwrap();
    let hash = doc.font.by_char('#').expect("the font has a #");
    let ink = Ink {
        glyph: hash,
        fg: ColorId(1),
    };
    let glyph = Cell {
        ink: Some(ink),
        bg: None,
    };
    doc.cel_mut(0, 0).unwrap().set(3, 0, glyph);
    let reference = Reference {
        picture: picture(2, 1, RED),
        placement: Placement {
            x: 0,
            y: 0,
            width: 128,
            ..PLACED
        },
    };
    let doc = doc.with_reference(Some(reference)).unwrap();
    let screen = Screen::default();
    let mut window = window_seen_by(doc, &screen);
    // The pencil over the empty cell (1, 0): the brush's glyph shows, the cell around it the
    // reference.
    let cell = cell_rect(&window, 1, 0);
    window.event(Event::PointerMoved(cell.center()));
    window.run();
    assert_eq!(window.state().editor.hover, Some((1, 0)));
    let brush = window.state().editor.session.brush.glyph.unwrap();
    let beside = blank_spot(&window, cell, brush);
    assert_eq!(
        shown_at(&window, &screen, beside),
        Color32::RED,
        "beside the pencil's glyph"
    );
    // The eraser over it: the whole cell.
    key(&mut window, Key::E);
    assert_eq!(
        shown_at(&window, &screen, cell.center()),
        Color32::RED,
        "under the eraser"
    );
    // The glyph at (3, 0) selected and dragged to (5, 2), the button still held: the cell it
    // leaves, and the cell it floats over around its glyph, both show the reference.
    key(&mut window, Key::M);
    click(&mut window, 3, 0);
    let (from, to) = (cell_center(&window, 3, 0), cell_center(&window, 5, 2));
    window.event(Event::PointerMoved(from));
    window.event(button(from, PointerButton::Primary, true));
    window.event(Event::PointerMoved(cell_center(&window, 4, 1)));
    window.event(Event::PointerMoved(to));
    window.run();
    let session = &window.state().editor.session;
    assert!(session.has_floating_selection());
    // WHY: the bar of the floating selection opens over the canvas and moves the drawing down:
    // the cells are found where they are now.
    let at = session.selection_outline().expect("a floating selection");
    assert_ne!((at.x, at.y), (3, 0), "the selection moved");
    assert_eq!(
        shown_at(&window, &screen, cell_center(&window, 3, 0)),
        Color32::RED,
        "where the selection was"
    );
    let floating = blank_spot(&window, cell_rect(&window, at.x, at.y), hash);
    assert_eq!(
        shown_at(&window, &screen, floating),
        Color32::RED,
        "beside a floating glyph"
    );
    window.event(button(to, PointerButton::Primary, false));
    window.run();
}
