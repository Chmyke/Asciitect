use crate::common::*;
use asciitect_app::editor::Editor;
use asciitect_app::view::{self, MAX_ZOOM, MIN_ZOOM};
use asciitect_core::{Document, Font, Tool};
use asciitect_text::{Phrase, ToolText};
use eframe::egui::{
    self, Event, Key, Modifiers, MouseWheelUnit, PointerButton, Pos2, TouchPhase, Vec2, pos2, vec2,
};
use egui_kittest::kittest::Queryable;

#[test]
fn a_pencil_stroke_paints_every_cell_it_crosses_and_undoes_in_one_step() {
    let mut window = window();
    drag(&mut window, &[(2, 3), (3, 3), (6, 3)]);
    for x in 2..=6 {
        assert_eq!(char_at(&window, x, 3), Some('#'), "cell {x}, 3");
    }
    assert_eq!(painted(&window), 5);
    window.state_mut().editor.session.undo();
    window.run();
    assert_eq!(painted(&window), 0);
}

#[test]
fn a_fill_drag_fills_every_region_it_crosses_and_undoes_in_one_step() {
    let mut window = window();
    drag(&mut window, &[(5, 0), (5, 7)]);
    drag(&mut window, &[(10, 0), (10, 7)]);
    window.state_mut().editor.session.tool = Tool::Fill;
    drag(&mut window, &[(2, 3), (7, 3), (13, 3)]);
    assert_eq!(painted(&window), 16 * 8, "the three regions are filled");
    window.state_mut().editor.session.undo();
    window.run();
    assert_eq!(painted(&window), 16, "only the two walls remain");
}

#[test]
fn a_click_paints_one_cell() {
    let mut window = window();
    click(&mut window, 6, 2);
    assert_eq!(painted(&window), 1);
    assert_eq!(char_at(&window, 6, 2), Some('#'));
}

#[test]
fn a_press_and_release_in_the_same_frame_still_paints() {
    let mut window = window();
    let pos = cell_center(&window, 7, 4);
    send(&mut window, [Event::PointerMoved(pos)]);
    window
        .input_mut()
        .events
        .push(button(pos, PointerButton::Primary, true));
    window
        .input_mut()
        .events
        .push(button(pos, PointerButton::Primary, false));
    window.step();
    assert_eq!(char_at(&window, 7, 4), Some('#'));
}

#[test]
fn a_shape_previews_while_dragging_and_draws_on_release() {
    let mut window = window();
    window.state_mut().editor.session.tool = Tool::Rect;
    let (from, to) = (cell_center(&window, 1, 1), cell_center(&window, 5, 1));
    send(
        &mut window,
        [
            Event::PointerMoved(from),
            button(from, PointerButton::Primary, true),
            Event::PointerMoved(to),
        ],
    );
    assert_eq!(window.state().editor.session.preview().len(), 5);
    assert_eq!(painted(&window), 0, "nothing is drawn before release");
    send(&mut window, [button(to, PointerButton::Primary, false)]);
    assert_eq!(painted(&window), 5);
    assert!(window.state().editor.session.preview().is_empty());
}

/// A point `cells` cells beyond cell (15, 7) of the 16 x 8 document, on the diagonal.
fn beyond_the_corner(window: &Window, cells: f32) -> Pos2 {
    let (a, b) = (cell_center(window, 14, 6), cell_center(window, 15, 7));
    let step = b - a;
    let point = b + step * cells;
    let area = window.get_by_label("Canvas").rect();
    assert!(
        point.x > b.x + step.x / 2.0 && point.y > b.y + step.y / 2.0,
        "the point is past the image"
    );
    assert!(area.contains(point) || point.x > area.max.x || point.y > area.max.y);
    point
}

#[test]
fn a_shape_released_beyond_the_edge_ends_on_the_last_cell() {
    let mut window = window();
    window.state_mut().editor.session.tool = Tool::Rect;
    let from = cell_center(&window, 12, 2);
    let last = cell_center(&window, 15, 2);
    let to = pos2(last.x + (last.x - from.x), last.y);
    drag_points(&mut window, &[from, to]);
    for x in 12..=15 {
        assert_eq!(char_at(&window, x, 2), Some('#'), "cell {x}, 2");
    }
    assert_eq!(painted(&window), 4);
    assert!(window.state().editor.session.preview().is_empty());
}

#[test]
fn a_stroke_that_leaves_the_canvas_is_clipped_and_undoes_in_one_step() {
    let mut window = window();
    let inside = cell_center(&window, 14, 6);
    let outside = beyond_the_corner(&window, 3.0);
    drag_points(&mut window, &[inside, outside]);
    assert_eq!(char_at(&window, 14, 6), Some('#'));
    assert_eq!(
        char_at(&window, 15, 7),
        Some('#'),
        "the stroke runs to the corner"
    );
    window.state_mut().editor.session.undo();
    window.run();
    assert_eq!(painted(&window), 0, "the clipped stroke is one undo step");
    drag_points(&mut window, &[pos2(5.0, 5.0), pos2(8.0, 9.0)]);
    assert_eq!(
        painted(&window),
        0,
        "a press outside the canvas paints nothing"
    );
}

#[test]
fn the_wheel_zooms_around_the_pointer() {
    let mut window = window();
    let zoom = window.state().editor.view.zoom;
    let pos = cell_center(&window, 3, 2);
    let wheel = Event::MouseWheel {
        unit: MouseWheelUnit::Line,
        delta: vec2(0.0, 1.0),
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
    };
    send(&mut window, [Event::PointerMoved(pos), wheel]);
    assert_eq!(window.state().editor.view.zoom, zoom + 1.0);
    assert_eq!(
        window.state().editor.hover,
        Some((3, 2)),
        "same cell under the pointer"
    );
}

fn wheel(unit: MouseWheelUnit, delta: Vec2) -> Event {
    Event::MouseWheel {
        unit,
        delta,
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
    }
}

#[test]
fn a_huge_wheel_travel_stops_at_the_ends_of_the_scale() {
    let mut window = window();
    let pos = cell_center(&window, 3, 2);
    // Far beyond what `i64` holds: the step count saturates and must not be walked one by one.
    // Frames are stepped, not run to idle: egui smooths such a travel for far too long.
    let huge = |sign: f32| wheel(MouseWheelUnit::Line, vec2(0.0, sign * 1e30));
    window.event(Event::PointerMoved(pos));
    window.event(huge(1.0));
    window.step();
    assert_eq!(window.state().editor.view.zoom, MAX_ZOOM);
    window.event(huge(-1.0));
    window.step();
    assert_eq!(window.state().editor.view.zoom, MIN_ZOOM);
}

#[test]
fn the_wheel_zooms_out_below_one_and_stops_at_a_quarter() {
    let mut window = window();
    let pos = cell_center(&window, 3, 2);
    send(&mut window, [Event::PointerMoved(pos)]);
    let mut expected = window.state().editor.view.zoom;
    for _ in 0..40 {
        send(&mut window, [wheel(MouseWheelUnit::Line, vec2(0.0, -1.0))]);
        expected = view::zoom_out(expected);
        assert_eq!(window.state().editor.view.zoom, expected);
    }
    assert_eq!(window.state().editor.view.zoom, view::MIN_ZOOM);
}

#[test]
fn a_sideways_wheel_does_not_zoom() {
    let mut window = window();
    let zoom = window.state().editor.view.zoom;
    let pos = cell_center(&window, 3, 2);
    let sideways = wheel(MouseWheelUnit::Line, vec2(3.0, 0.0));
    send(&mut window, [Event::PointerMoved(pos), sideways]);
    assert_eq!(window.state().editor.view.zoom, zoom);
}

#[test]
fn small_wheel_events_add_up_to_one_zoom_step() {
    let mut window = window();
    let zoom = window.state().editor.view.zoom;
    let pos = cell_center(&window, 3, 2);
    let mut events = vec![Event::PointerMoved(pos)];
    events.extend((0..5).map(|_| wheel(MouseWheelUnit::Point, vec2(0.0, 12.0))));
    send(&mut window, events);
    assert_eq!(
        window.state().editor.view.zoom,
        zoom + 1.0,
        "60 points make one step"
    );
}

#[test]
fn the_middle_button_pans() {
    let mut window = window();
    let from = cell_center(&window, 8, 4);
    let to = from + vec2(-40.0, 25.0);
    send(
        &mut window,
        [
            Event::PointerMoved(from),
            button(from, PointerButton::Middle, true),
            Event::PointerMoved(to),
            button(to, PointerButton::Middle, false),
        ],
    );
    assert_eq!(window.state().editor.view.pan, vec2(-40.0, 25.0));
    assert_eq!(painted(&window), 0, "panning does not paint");
}

#[test]
fn a_canvas_too_large_for_one_texture_is_shown_reduced_and_can_be_drawn_on() {
    let mut window = window();
    let mut font = Font::new(16, 16).unwrap();
    font.insert(asciitect_core::GlyphId(35), Some('#'), vec![true; 256])
        .unwrap();
    // 16 384 pixels a side: more than any texture holds.
    let doc = Document::new(1024, 1024, font).unwrap();
    window.state_mut().editor = Editor::new(doc);
    window.run();
    assert!(
        window
            .query_by_label(&ToolText::CannotDisplay.show())
            .is_none()
    );
    let canvas = window.get_by_label("Canvas").rect();
    drag_points(
        &mut window,
        &[canvas.center(), canvas.center() + vec2(40.0, 20.0)],
    );
    assert!(painted(&window) > 0);
}

fn space(pressed: bool) -> Event {
    Event::Key {
        key: Key::Space,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

/// Holds Space, drags the left button by (-40, 25) from a cell, then lets everything go.
fn space_drag(window: &mut Window, x: i32, y: i32) {
    let from = cell_center(window, x, y);
    let to = from + vec2(-40.0, 25.0);
    send(
        window,
        [
            Event::PointerMoved(from),
            space(true),
            button(from, PointerButton::Primary, true),
            Event::PointerMoved(to),
            button(to, PointerButton::Primary, false),
            space(false),
        ],
    );
}

#[test]
fn space_with_the_left_button_pans() {
    let mut window = window();
    space_drag(&mut window, 8, 4);
    assert_eq!(window.state().editor.view.pan, vec2(-40.0, 25.0));
    assert_eq!(painted(&window), 0, "panning does not paint");
}

#[test]
fn space_does_not_pan_while_typing_text() {
    let mut window = window();
    window.state_mut().editor.session.tool = Tool::Text;
    click(&mut window, 3, 3);
    assert!(window.state().editor.session.accepts_text());
    let pan = window.state().editor.view.pan;
    space_drag(&mut window, 8, 4);
    assert_eq!(window.state().editor.view.pan, pan);
}

/// The textures as the screen holds them, kept from every change the window sends.
#[derive(Clone, Default)]
struct Screen(
    std::rc::Rc<std::cell::RefCell<std::collections::HashMap<egui::TextureId, egui::ColorImage>>>,
);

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

impl Screen {
    /// Whether the screen holds a texture with exactly the pixels of the frame on the canvas.
    fn shows_the_frame(&self, window: &Window) -> bool {
        let doc = window.state().editor.session.doc();
        let frame = asciitect_render::render_frame(doc, 0, 1).unwrap();
        let expected = egui::ColorImage::from_rgba_unmultiplied(
            [frame.width as usize, frame.height as usize],
            &frame.rgba,
        );
        self.0.borrow().values().any(|texture| *texture == expected)
    }
}

#[test]
fn a_glyph_edit_redraws_on_screen_every_far_apart_cell_that_uses_it() {
    let screen = Screen::default();
    let mut app = asciitect_app::App::new();
    // Wider than a tile of 32 cells each way: the two uses are far apart.
    app.editor = Editor::blank(70, 40).unwrap();
    let mut window = egui_kittest::Harness::builder()
        .with_size(vec2(1240.0, 820.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(60)
        .renderer(screen.clone())
        .build_ui_state(|ui, app: &mut asciitect_app::App| app.show(ui), app);
    window.run();
    click(&mut window, 0, 0);
    click(&mut window, 69, 39);
    assert!(screen.shows_the_frame(&window), "both cells drawn");
    let before = window.state().editor.session.doc().font.clone();
    let rect = window.get_by_label("Glyph pixels").rect();
    let step = rect.width() / 8.0;
    drag_points(
        &mut window,
        &[
            rect.min + vec2(step * 0.5, step * 0.5),
            rect.min + vec2(step * 7.5, step * 0.5),
        ],
    );
    assert_ne!(window.state().editor.session.doc().font, before);
    assert!(screen.shows_the_frame(&window), "both cells redrawn");
}

/// A 16 x 8 drawing in the built-in font: `#` in red over cells 0 to 3 of row 2 and in green over
/// cells 4 to 7, under `effects` on its only layer.
fn drawing_under(effects: Vec<asciitect_core::LiveEffect>) -> Document {
    use asciitect_core::{Cell, ColorId, Ink};
    let mut doc = Editor::blank(16, 8).unwrap().session.doc().clone();
    let hash = doc.font.by_char('#').unwrap();
    for x in 0..8 {
        let fg = ColorId(if x < 4 { 1 } else { 2 });
        let ink = Some(Ink { glyph: hash, fg });
        doc.cel_mut(0, 0).unwrap().set(x, 2, Cell { ink, bg: None });
    }
    doc.layer_mut(0).unwrap().motion.effects = effects;
    doc
}

/// Replace glyph `#` by `@` in the built-in font.
fn hash_to_at() -> asciitect_core::LiveEffect {
    use asciitect_core::effects::{Effect, ParamValue};
    let font = asciitect_io::default_font();
    let mut replace = asciitect_core::LiveEffect::new(Effect::ReplaceGlyph);
    assert!(replace.set(0, None, ParamValue::Glyph(font.by_char('#'))));
    assert!(replace.set(1, None, ParamValue::Glyph(font.by_char('@'))));
    replace
}

/// Replace color red (1) by green (2).
fn red_to_green() -> asciitect_core::LiveEffect {
    use asciitect_core::ColorId;
    use asciitect_core::effects::{Effect, ParamValue};
    let mut replace = asciitect_core::LiveEffect::new(Effect::ReplaceColor);
    assert!(replace.set(0, None, ParamValue::Color(ColorId(1))));
    assert!(replace.set(1, None, ParamValue::Color(ColorId(2))));
    replace
}

fn window_on(doc: Document) -> Window {
    let mut app = asciitect_app::App::new();
    app.editor = Editor::new(doc);
    window_of(app)
}

#[test]
fn the_canvas_shows_the_drawing_with_its_effects() {
    let screen = Screen::default();
    let doc = drawing_under(vec![hash_to_at()]);
    let mut raw = doc.clone();
    raw.layer_mut(0).unwrap().motion.effects.clear();
    assert_ne!(
        asciitect_render::render_frame(&doc, 0, 1).unwrap(),
        asciitect_render::render_frame(&raw, 0, 1).unwrap(),
        "the effect changes the frame"
    );
    let mut app = asciitect_app::App::new();
    app.editor = Editor::new(doc);
    let mut window = egui_kittest::Harness::builder()
        .with_size(vec2(1240.0, 820.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(60)
        .renderer(screen.clone())
        .build_ui_state(|ui, app: &mut asciitect_app::App| app.show(ui), app);
    window.run();
    assert!(screen.shows_the_frame(&window), "the `#` show as `@`");
    // A cell painted under the effect shows through it too.
    click(&mut window, 10, 5);
    assert!(screen.shows_the_frame(&window), "the new `#` shows as `@`");
}

#[test]
fn the_picker_reads_the_drawing_not_its_look() {
    let mut window = window_on(drawing_under(vec![red_to_green(), hash_to_at()]));
    window.state_mut().editor.session.tool = Tool::Picker;
    click(&mut window, 1, 2);
    let brush = &window.state().editor.session.brush;
    let doc = window.state().editor.session.doc();
    assert_eq!(
        brush.glyph,
        doc.font.by_char('#'),
        "the glyph drawn, not `@`"
    );
    assert_eq!(
        brush.fg,
        asciitect_core::ColorId(1),
        "the red drawn, not green"
    );
}

#[test]
fn the_fill_compares_the_drawing_cells() {
    // Red and green look alike under the effect; the fill tells them apart.
    let mut window = window_on(drawing_under(vec![red_to_green()]));
    let before = window
        .state()
        .editor
        .session
        .doc()
        .cel(0, 0)
        .unwrap()
        .clone();
    window.state_mut().editor.session.tool = Tool::Fill;
    click(&mut window, 0, 2);
    let after = window
        .state()
        .editor
        .session
        .doc()
        .cel(0, 0)
        .unwrap()
        .clone();
    let changed: Vec<i32> = (0..8)
        .filter(|&x| after.get(x, 2) != before.get(x, 2))
        .collect();
    assert_eq!(changed, [0, 1, 2, 3], "the red run only");
}

#[test]
fn onion_and_block_thumbnails_show_effects() {
    use asciitect_app::animation::{OnionSpan, onion_image};
    use asciitect_core::CellShape;
    use asciitect_core::effects::ParamValue;
    // Two frames with the same drawing; the glyph is replaced from frame 1 on.
    let mut doc = drawing_under(Vec::new());
    doc.add_frame(100);
    let row = doc.cel(0, 0).unwrap().clone();
    *doc.cel_mut(0, 1).unwrap() = row;
    let still = onion_image(&doc, 0, CellShape::Native, 1, OnionSpan::default(), None).unwrap();
    assert!(still.rgba.chunks(4).all(|pixel| pixel[3] == 0), "no ghost");
    let mut keyed = hash_to_at();
    let (from, to) = (keyed.value_at(0, 0), keyed.value_at(1, 0));
    // `#` to `#` until frame 1, which changes nothing.
    assert!(keyed.set(1, Some(0), from));
    assert!(keyed.set(1, Some(1), to));
    doc.layer_mut(0).unwrap().motion.effects = vec![keyed];
    assert_eq!(doc.effects_at(0, 0), None);
    assert!(matches!(to, ParamValue::Glyph(Some(_))));
    let ghost = onion_image(&doc, 0, CellShape::Native, 1, OnionSpan::default(), None).unwrap();
    assert!(
        ghost.rgba.chunks(4).any(|pixel| pixel[3] != 0),
        "the next frame shows `@`: its ghost shows"
    );
    // The thumbnail of the export dialog reads the frame as the core composes it.
    let thumb = asciitect_render::render_thumbnail(&doc, 1, (64, 64)).unwrap();
    let mut raw = doc.clone();
    raw.layer_mut(0).unwrap().motion.effects.clear();
    assert_ne!(
        thumb,
        asciitect_render::render_thumbnail(&raw, 1, (64, 64)).unwrap()
    );
}

/// Wave on rows, two cells wide, four rows long, a row of phase a frame: at frame 0, row 1 shows
/// two cells right, row 3 two cells left, rows 0 and 2 in place.
fn rows_wave() -> asciitect_core::LiveEffect {
    use asciitect_core::effects::{Effect, ParamValue, at};
    let mut wave = asciitect_core::LiveEffect::new(Effect::Wave);
    for (index, value) in [
        (at::wave::AMPLITUDE, 2),
        (at::wave::WAVELENGTH, 4),
        (at::wave::SPEED, 100),
    ] {
        assert!(wave.set(index, None, ParamValue::Number(value)));
    }
    wave
}

/// `doc` with the motion effects of every layer left out, its colour effects kept: how the canvas
/// shows a layer under a gesture.
fn without_motion(doc: &Document) -> Document {
    let mut still = doc.clone();
    for layer in 0..still.layers().len() {
        still
            .layer_mut(layer)
            .unwrap()
            .motion
            .effects
            .retain(|live| !live.effect.moves());
    }
    still
}

impl Screen {
    /// Whether the screen holds a texture with exactly the pixels of frame 0 of `doc`.
    fn shows(&self, doc: &Document) -> bool {
        let frame = asciitect_render::render_frame(doc, 0, 1).unwrap();
        let expected = egui::ColorImage::from_rgba_unmultiplied(
            [frame.width as usize, frame.height as usize],
            &frame.rgba,
        );
        self.0.borrow().values().any(|texture| *texture == expected)
    }
}

/// The window on `doc`, its textures kept by a screen.
fn screen_on(doc: Document) -> (Window, Screen) {
    let screen = Screen::default();
    let mut app = asciitect_app::App::new();
    app.editor = Editor::new(doc);
    let mut window = egui_kittest::Harness::builder()
        .with_size(vec2(1240.0, 820.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(60)
        .renderer(screen.clone())
        .build_ui_state(|ui, app: &mut asciitect_app::App| app.show(ui), app);
    window.run();
    (window, screen)
}

/// `drawing_under(effects)` with row 2 copied on row 1, which `rows_wave` moves; `effects` hold
/// it.
fn waved_drawing(effects: Vec<asciitect_core::LiveEffect>) -> Document {
    let mut doc = drawing_under(effects);
    let row = doc.cel(0, 0).unwrap().clone();
    for x in 0..8 {
        let cell = row.get(x, 2).unwrap();
        doc.cel_mut(0, 0).unwrap().set(x, 1, cell);
    }
    assert!(doc.moves(0));
    assert_ne!(
        asciitect_render::render_frame(&doc, 0, 1).unwrap(),
        asciitect_render::render_frame(&without_motion(&doc), 0, 1).unwrap(),
        "the wave moves the drawing"
    );
    doc
}

/// A stroke on row 3 of `waved_drawing(effects)`, its first layer under `effects`: held, the screen shows the
/// layer still with the stroke under the pointer; released, the layer moves again and the
/// stroke is in the drawing where it was drawn.
fn stroke_under(effects: Vec<asciitect_core::LiveEffect>) {
    let doc = waved_drawing(effects);
    let (mut window, screen) = screen_on(doc);
    assert!(screen.shows(window.state().editor.session.doc()), "moved");
    let (from, to) = (cell_center(&window, 10, 3), cell_center(&window, 12, 3));
    send(
        &mut window,
        [
            Event::PointerMoved(from),
            button(from, PointerButton::Primary, true),
            Event::PointerMoved(to),
        ],
    );
    assert!(window.state().editor.session.holding());
    let held = window.state().editor.session.doc().clone();
    for x in 10..=12 {
        assert!(
            held.cel(0, 0).unwrap().get(x, 3).unwrap().ink.is_some(),
            "cell {x}, 3"
        );
    }
    assert!(
        screen.shows(&without_motion(&held)),
        "the layer still, the stroke under the pointer"
    );
    assert!(!screen.shows(&held), "not the moved layer");
    send(&mut window, [button(to, PointerButton::Primary, false)]);
    assert!(!window.state().editor.session.holding());
    let doc = window.state().editor.session.doc().clone();
    for x in 10..=12 {
        assert_eq!(
            char_at(&window, x, 3),
            Some('#'),
            "cell {x}, 3 of the drawing"
        );
    }
    assert!(screen.shows(&doc), "released: the layer moves again");
    assert!(!screen.shows(&without_motion(&doc)), "nothing still sticks");
}

#[test]
fn while_a_stroke_is_held_the_layer_shows_without_its_motion_effects() {
    stroke_under(vec![rows_wave()]);
}

#[test]
fn colour_effects_stay_visible_during_a_stroke() {
    let doc = drawing_under(vec![red_to_green(), rows_wave()]);
    let mut raw = doc.clone();
    raw.layer_mut(0).unwrap().motion.effects.clear();
    assert_ne!(
        asciitect_render::render_frame(&without_motion(&doc), 0, 1).unwrap(),
        asciitect_render::render_frame(&raw, 0, 1).unwrap(),
        "the colour effect shows on the still layer"
    );
    // `stroke_under` compares the screen with the layer through its colour effects.
    stroke_under(vec![red_to_green(), rows_wave()]);
}

/// Whether the canvas of `window` shows its layer still (`still`) or moved, and nothing else.
fn assert_still(window: &Window, screen: &Screen, still: bool, what: &str) {
    let doc = window.state().editor.session.doc();
    assert_eq!(
        window.state().editor.session.holding(),
        still,
        "{what}: holding"
    );
    assert_eq!(screen.shows(&without_motion(doc)), still, "{what}: still");
    assert_eq!(screen.shows(doc), !still, "{what}: moved");
}

#[test]
fn a_floating_selection_is_placed_where_it_is_seen() {
    use asciitect_app::shortcuts::Action;
    let (mut window, screen) = screen_on(waved_drawing(vec![rows_wave()]));
    // A `#` of row 2, which the wave leaves in place, selected, copied, then pasted over row 3,
    // which it moves, with the pointer there.
    window.state_mut().editor.session.tool = Tool::Select;
    click(&mut window, 0, 2);
    window.state_mut().perform(Action::Copy);
    let pointer = cell_center(&window, 9, 3);
    send(&mut window, [Event::PointerMoved(pointer)]);
    window.state_mut().perform(Action::Paste);
    window.run();
    assert!(window.state().editor.session.has_floating_selection());
    // The arrows place it one cell right.
    window.key_press(Key::ArrowRight);
    window.run();
    assert!(
        window
            .state()
            .editor
            .session
            .selection_preview_at(10, 3)
            .is_some(),
        "the floating cell is drawn on the cell it is placed on"
    );
    assert_still(&window, &screen, true, "placing");
    window.key_press(Key::Enter);
    window.run();
    assert!(!window.state().editor.session.has_floating_selection());
    assert_eq!(
        char_at(&window, 10, 3),
        Some('#'),
        "written where it was seen"
    );
    assert_still(&window, &screen, false, "placed");
}

#[test]
fn typing_text_shows_the_layer_without_its_motion_effects() {
    let (mut window, screen) = screen_on(waved_drawing(vec![rows_wave()]));
    window.key_press(Key::T);
    window.run();
    click(&mut window, 10, 3);
    assert!(window.state().editor.session.accepts_text());
    assert_still(&window, &screen, true, "the caret open");
    send(&mut window, [Event::Text("AB".into())]);
    assert_eq!(char_at(&window, 10, 3), Some('A'), "typed at the caret");
    assert_eq!(char_at(&window, 11, 3), Some('B'));
    assert_still(&window, &screen, true, "typing");
    window.key_press(Key::Escape);
    window.run();
    assert!(!window.state().editor.session.accepts_text());
    assert_still(&window, &screen, false, "the caret closed");
}

#[test]
fn big_letters_show_the_layer_without_its_motion_effects() {
    let (mut window, screen) = screen_on(waved_drawing(vec![rows_wave()]));
    window.key_press(Key::J);
    window.run();
    click(&mut window, 9, 1);
    assert!(window.state().editor.session.big_text_at().is_some());
    assert_still(&window, &screen, true, "anchored, nothing typed");
    send(&mut window, [Event::Text("I".into())]);
    assert!(window.state().editor.session.has_floating_selection());
    assert_still(&window, &screen, true, "the letters previewed");
    window.key_press(Key::Escape);
    window.run();
    assert_eq!(window.state().editor.session.big_text_at(), None);
    assert_still(&window, &screen, false, "cancelled");
}

#[test]
fn a_keyboard_stroke_shows_the_layer_without_its_motion_effects() {
    let (mut window, screen) = screen_on(waved_drawing(vec![rows_wave()]));
    // The mouse rests over cell (10, 3), then a key puts the cursor there.
    let pointer = cell_center(&window, 10, 3);
    send(&mut window, [Event::PointerMoved(pointer)]);
    window.key_press(Key::ArrowDown);
    window.run();
    assert_eq!(window.state().editor.key_cursor.at, Some((10, 3)));
    window.key_press(Key::Enter);
    window.run();
    assert_still(&window, &screen, true, "Enter held");
    for _ in 0..2 {
        window.key_press(Key::ArrowRight);
        window.run();
    }
    assert_still(&window, &screen, true, "the cursor moved");
    window.key_press(Key::Enter);
    window.run();
    for x in 10..=12 {
        assert_eq!(char_at(&window, x, 3), Some('#'), "cell {x}, 3");
    }
    assert_still(&window, &screen, false, "Enter released");
}

/// Presses on cell (10, 3) and drags to (12, 3) without releasing.
fn hold_a_stroke(window: &mut Window) -> Pos2 {
    let (from, to) = (cell_center(window, 10, 3), cell_center(window, 12, 3));
    send(
        window,
        [
            Event::PointerMoved(from),
            button(from, PointerButton::Primary, true),
            Event::PointerMoved(to),
        ],
    );
    to
}

#[test]
fn escape_during_a_stroke_brings_the_motion_back() {
    let (mut window, screen) = screen_on(waved_drawing(vec![rows_wave()]));
    let to = hold_a_stroke(&mut window);
    assert_still(&window, &screen, true, "held");
    window.key_press(Key::Escape);
    window.run();
    assert_still(&window, &screen, false, "escaped");
    send(&mut window, [button(to, PointerButton::Primary, false)]);
    assert_still(&window, &screen, false, "released");
}

#[test]
fn undo_during_a_stroke_brings_the_motion_back() {
    use asciitect_app::shortcuts::Action;
    let (mut window, screen) = screen_on(waved_drawing(vec![rows_wave()]));
    let to = hold_a_stroke(&mut window);
    assert_still(&window, &screen, true, "held");
    window.state_mut().perform(Action::Undo);
    window.run();
    assert_still(&window, &screen, false, "undone");
    send(&mut window, [button(to, PointerButton::Primary, false)]);
    assert_still(&window, &screen, false, "released");
}

#[test]
fn a_transformed_selection_shows_its_moving_layer_still_until_it_is_placed() {
    use asciitect_app::shortcuts::Action;
    use asciitect_app::transform_handles::{Frame, Grip};
    let (mut window, screen) = screen_on(waved_drawing(vec![rows_wave()]));
    assert_still(&window, &screen, false, "before");
    // Row 1, which the wave moves, selected from cell 0 to cell 3.
    window.state_mut().perform(Action::Select);
    window.run();
    drag(&mut window, &[(0, 1), (3, 1)]);
    assert_still(&window, &screen, false, "selected");
    let frame = {
        let editor = &window.state().editor;
        Frame::of(
            editor.session.transform_frame().unwrap(),
            &editor.session,
            editor.canvas_image.unwrap(),
        )
    };
    let handle = frame.handle(1, 0);
    assert_eq!(frame.grip_at(handle), Some(Grip::Scale(1, 0)));
    // The right side pulled two cells further: the cells float, stretched.
    let to = handle + vec2(2.0 * frame.cell.x, 0.0);
    drag_points(&mut window, &[handle, handle.lerp(to, 0.5), to]);
    assert!(window.state().editor.session.is_transforming());
    assert_still(&window, &screen, true, "transforming");
    window.key_press(Key::Enter);
    window.run();
    assert!(!window.state().editor.session.has_floating_selection());
    assert_still(&window, &screen, false, "placed");
}
