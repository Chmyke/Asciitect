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
fn the_line_tool_previews_while_dragging_and_draws_on_release() {
    let mut window = window();
    window.state_mut().editor.session.tool = Tool::Line;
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
fn a_line_released_beyond_the_edge_ends_on_the_last_cell() {
    let mut window = window();
    window.state_mut().editor.session.tool = Tool::Line;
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
