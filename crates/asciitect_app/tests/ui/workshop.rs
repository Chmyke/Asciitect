//! The conversion workshop: opened from the reference panel, it computes on the engine through
//! a runner, shows its result on the drawing between its two panels, and applies it as one
//! undo step; Cancel and Escape change nothing, even while it computes.

use crate::common::*;
use asciitect_app::App;
use asciitect_app::editor::Editor;
use asciitect_app::frame::{self, Display, Update};
use asciitect_app::view::View;
use asciitect_app::work::Pilot;
use asciitect_convert::{Settings, most_cells};
use asciitect_core::{Dirty, Document, Font, Reference};
use asciitect_render::Image;
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, Modifiers, PointerButton, Rect, vec2};
use egui_kittest::kittest::{NodeT, Queryable};

/// A picture of `width` by `height` pixels, a gradient of every hue, opaque.
fn gradient(width: u32, height: u32) -> asciitect_core::Picture {
    let mut rgba = Vec::with_capacity(width as usize * height as usize * 4);
    for y in 0..height {
        for x in 0..width {
            let r = (x * 255 / width.max(1)) as u8;
            let g = (y * 255 / height.max(1)) as u8;
            let b = ((x + y) * 7 % 256) as u8;
            rgba.extend_from_slice(&[r, g, b, 255]);
        }
    }
    asciitect_io::picture_from_rgba(width, height, rgba).unwrap()
}

/// `cols` by `rows` cells of `font`, holding a gradient fitted over the whole drawing.
fn drawing_of(cols: u32, rows: u32, font: Font) -> Document {
    let doc = Document::new(cols, rows, font).unwrap();
    let (width, height) = (cols * doc.font.cell_w(), rows * doc.font.cell_h());
    let reference = Reference::fitted(gradient(32, 16), width, height);
    doc.with_reference(Some(reference)).unwrap()
}

/// 16 by 8 cells of the built-in font with its reference.
fn drawing() -> Document {
    drawing_of(16, 8, asciitect_io::default_font())
}

fn window_with(doc: Document) -> Window {
    let mut app = App::new();
    app.editor = Editor::new(doc);
    window_of(app)
}

fn press(window: &mut Window, label: &str) {
    window.get_by_role_and_label(Role::Button, label).click();
    window.run();
}

/// Opens the workshop on the reference, from the reference panel.
fn open_workshop(window: &mut Window) {
    press(window, "Reference image");
    press(window, "Convert reference…");
    assert!(
        window.state().panels.workshop.is_open,
        "the workshop is open"
    );
}

/// The frame `doc` shows, rendered as the preview of the workshop is: by the canvas's own
/// functions, at the reduction of `shown`.
fn rendered(doc: &Document, shown: Display, frame: usize) -> Image {
    match frame::update_for(doc, shown.shape, frame, Dirty::All, shown.step) {
        Some(Update::Full(image)) => image,
        other => panic!("the whole frame, not {other:?}"),
    }
}

fn preview(window: &Window) -> Option<(Display, Image)> {
    let workshop = &window.state().panels.workshop;
    Some((
        workshop.preview_display()?,
        workshop.preview_image()?.clone(),
    ))
}

fn can_undo(window: &Window) -> bool {
    window.state().editor.session.can_undo()
}

fn doc(window: &Window) -> Document {
    window.state().editor.session.doc().clone()
}

#[test]
fn opening_on_the_reference_shows_the_result_on_the_drawing_and_cancel_changes_nothing() {
    let mut window = window_with(drawing());
    let before = doc(&window);
    open_workshop(&mut window);
    let (shown, image) = preview(&window).expect("the result is shown on the drawing");
    assert!(
        image != rendered(&before, shown, 0),
        "the drawing shows the converted layer"
    );
    assert!(
        doc(&window) == before,
        "nothing enters the drawing before Apply"
    );
    assert!(!can_undo(&window));
    press(&mut window, "Cancel");
    assert!(!window.state().panels.workshop.is_open);
    assert!(doc(&window) == before, "the drawing is unchanged");
    assert!(!can_undo(&window));
    assert!(
        preview(&window).is_none(),
        "the drawing is shown as it is again"
    );
}

#[test]
fn apply_is_one_undo_step_and_matches_the_preview() {
    let mut window = window_with(drawing());
    let before = doc(&window);
    open_workshop(&mut window);
    let (shown, image) = preview(&window).expect("a preview");
    press(&mut window, "Apply");
    assert!(!window.state().panels.workshop.is_open);
    let after = doc(&window);
    assert_eq!(after.layers().len(), before.layers().len() + 1);
    assert_eq!(after.layers().last().unwrap().name, "Reference");
    assert!(
        rendered(&after, shown, 0) == image,
        "the preview showed exactly what Apply gave"
    );
    window.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    window.run();
    assert!(doc(&window) == before, "one undo takes all of it back");
    assert!(!can_undo(&window));
}

#[test]
fn opening_on_another_frame_with_a_floating_paste_leaves_the_session_as_it_was() {
    let mut window = window_with(drawing());
    let session = &mut window.state_mut().editor.session;
    session.insert_frame(false);
    session.pointer_down(1, 1);
    session.pointer_up(1, 1);
    session.select_all();
    session.copy();
    session.paste(3, 2);
    window.run();
    let state = |window: &Window| {
        let session = &window.state().editor.session;
        (
            session.can_undo(),
            session.frame(),
            session.selection(),
            session.has_floating_selection(),
        )
    };
    let before = doc(&window);
    let seen = state(&window);
    assert_eq!(seen.1, 1, "on the second frame");
    assert!(seen.3, "a paste floats");
    open_workshop(&mut window);
    assert!(preview(&window).is_some(), "the result of frame 0 is shown");
    assert_eq!(state(&window), seen, "opening touched the session");
    press(&mut window, "Cancel");
    assert!(doc(&window) == before, "the drawing is unchanged");
    assert_eq!(state(&window), seen, "Cancel left the session as it was");
}

#[test]
fn escape_closes_and_changes_nothing() {
    let mut window = window_with(drawing());
    let before = doc(&window);
    open_workshop(&mut window);
    window.key_press(Key::Escape);
    window.run();
    assert!(!window.state().panels.workshop.is_open);
    assert!(doc(&window) == before, "the drawing is unchanged");
    assert!(!can_undo(&window));
}

/// The screen rectangle of the whole drawing, as the canvas shows it.
fn image_rect(window: &Window) -> Rect {
    let editor = &window.state().editor;
    let area = editor.canvas_area.expect("the canvas was shown");
    let (width, height) = frame::display(editor.session.doc(), editor.shown_shape(), u32::MAX).size;
    editor.view.image_rect(
        area,
        vec2(width as f32, height as f32),
        window.ctx.pixels_per_point(),
    )
}

#[test]
fn the_drawing_is_fitted_between_the_two_panels_and_the_view_comes_back() {
    let moved = View {
        zoom: 3.0,
        pan: vec2(40.0, -12.0),
    };
    let mut window = window_with(drawing());
    window.state_mut().editor.view = moved;
    window.run();
    open_workshop(&mut window);
    let editor = &window.state().editor;
    let (left, right) = (
        editor.overlay_right.expect("the left panel's edge"),
        editor.overlay_left.expect("the right panel's edge"),
    );
    assert!(left < right);
    let image = image_rect(&window);
    assert!(
        image.left() >= left && image.right() <= right,
        "{image:?} lies between {left} and {right}"
    );
    press(&mut window, "Cancel");
    let editor = &window.state().editor;
    assert_eq!(editor.view, moved, "the view the person had comes back");
    assert_eq!((editor.overlay_right, editor.overlay_left), (None, None));
}

/// Runs frames one at a time while the workshop computes, at most `limit` of them; `each` sees
/// the window after every frame.
fn step_while_computing(window: &mut Window, limit: usize, mut each: impl FnMut(&Window)) {
    for _ in 0..limit {
        window.step();
        each(window);
        if !window.state().panels.workshop.is_computing() {
            return;
        }
    }
    panic!("still computing after {limit} frames");
}

#[test]
fn the_latest_setting_wins_while_a_computation_runs() {
    let mut window = window_with(drawing());
    open_workshop(&mut window);
    let first = Settings {
        brightness: 40,
        ..Settings::default()
    };
    let second = Settings {
        contrast: 60,
        method: asciitect_convert::Method::Density,
        ..Settings::default()
    };
    let workshop = &mut window.state_mut().panels.workshop;
    workshop.set_pilot(Pilot::InFrame { budget: 1 });
    workshop.set_settings(first);
    window.step();
    assert!(
        window.state().panels.workshop.is_computing(),
        "the first change is being computed"
    );
    window.state_mut().panels.workshop.set_settings(second);
    let mut seen_second = false;
    step_while_computing(&mut window, 2000, |window| {
        let workshop = &window.state().panels.workshop;
        assert!(workshop.jobs_alive() <= 1, "one job at a time");
        let shown = workshop.shown_settings();
        if shown == Some(second) {
            seen_second = true;
        }
        assert!(
            !(seen_second && shown == Some(first)),
            "an older result came after a newer one"
        );
    });
    window.run();
    let workshop = &window.state().panels.workshop;
    assert_eq!(workshop.shown_settings(), Some(second));
    assert_eq!(
        workshop.jobs_alive(),
        0,
        "nothing computes once it is shown"
    );
}

#[test]
fn closing_during_a_computation_drops_it_and_nothing_lands_later() {
    let mut window = window_with(drawing());
    let before = doc(&window);
    open_workshop(&mut window);
    // A change of settings under way, then Escape.
    let workshop = &mut window.state_mut().panels.workshop;
    workshop.set_pilot(Pilot::InFrame { budget: 1 });
    workshop.set_settings(Settings {
        brightness: -30,
        ..Settings::default()
    });
    window.step();
    assert!(window.state().panels.workshop.is_computing());
    window.key_press(Key::Escape);
    window.step();
    assert!(!window.state().panels.workshop.is_open);
    assert_eq!(window.state().panels.workshop.jobs_alive(), 0, "dropped");
    window.run();
    assert!(doc(&window) == before, "the drawing is unchanged");
    assert!(!can_undo(&window));

    // Apply under way, on settings never ranked so that it takes many frames, then Cancel.
    let mut window = window_with(drawing_of(64, 32, asciitect_io::default_font()));
    let before = doc(&window);
    open_workshop(&mut window);
    let workshop = &mut window.state_mut().panels.workshop;
    workshop.set_pilot(Pilot::InFrame { budget: 1 });
    workshop.set_settings(Settings {
        contrast: 50,
        ..Settings::default()
    });
    press_once(&mut window, "Apply");
    assert!(
        window.state().panels.workshop.is_computing(),
        "Apply is computing"
    );
    press_once(&mut window, "Cancel");
    assert!(!window.state().panels.workshop.is_open);
    assert_eq!(window.state().panels.workshop.jobs_alive(), 0);
    for _ in 0..50 {
        window.step();
    }
    assert!(
        doc(&window) == before,
        "Apply was dropped with the workshop"
    );
    assert!(!can_undo(&window));

    // Apply whose one step would end in the very frame of the Escape: the Escape wins.
    let mut window = window_with(drawing());
    let before = doc(&window);
    open_workshop(&mut window);
    window
        .state_mut()
        .panels
        .workshop
        .set_pilot(Pilot::InFrame { budget: 1 });
    press_once(&mut window, "Apply");
    assert!(window.state().panels.workshop.is_computing());
    window.key_press(Key::Escape);
    window.step();
    window.run();
    assert!(doc(&window) == before, "nothing landed with the Escape");
    assert!(!can_undo(&window));
}

/// Clicks a button, a frame for each of the pointer's events (the click lands in the last):
/// for a window that computes in small slices, which never settles while it computes.
fn press_once(window: &mut Window, label: &str) {
    window.get_by_role_and_label(Role::Button, label).click();
    window.step();
}

#[test]
fn a_drawing_too_large_to_convert_says_so_and_changes_nothing() {
    let mut window = window_with(drawing_of(1024, 1024, tall_font()));
    let before = doc(&window);
    open_workshop(&mut window);
    let most = most_cells(8, 16, 1);
    assert_eq!(
        window.state().panels.workshop.message(),
        Some(
            format!("This drawing is too large to convert (at most {most} cells at this pitch).")
                .as_str()
        )
    );
    assert!(preview(&window).is_none());
    assert!(
        window
            .get_by_role_and_label(Role::Button, "Apply")
            .accesskit_node()
            .is_disabled(),
        "nothing to apply"
    );
    press(&mut window, "Cancel");
    assert!(doc(&window) == before, "the drawing is unchanged");
    assert!(!can_undo(&window));
}

#[test]
fn a_large_drawing_previews_through_a_reduced_texture() {
    // The largest canvas of VGA 8×16 cells the engine accepts: 1024 columns.
    let rows = (most_cells(8, 16, 1) / 1024) as u32;
    let mut window = window_with(drawing_of(1024, rows, tall_font()));
    open_workshop(&mut window);
    assert_eq!(window.state().panels.workshop.message(), None);
    let (shown, image) = preview(&window).expect("a preview");
    let max_side = window.ctx.input(|i| i.max_texture_side) as u32;
    assert!(shown.step > 1, "reduced");
    assert!(image.width <= max_side && image.height <= max_side);
    assert_eq!((image.width, image.height), shown.texture());
}

#[test]
fn a_click_on_the_drawing_picks_a_shade_and_draws_nothing() {
    let mut window = window_with(drawing());
    let before = doc(&window);
    open_workshop(&mut window);
    assert_eq!(window.state().panels.workshop.shade_cells(), None);
    let at = cell_center(&window, 3, 2);
    send(
        &mut window,
        [
            Event::PointerMoved(at),
            button(at, PointerButton::Primary, true),
            button(at, PointerButton::Primary, false),
        ],
    );
    let cells = window
        .state()
        .panels
        .workshop
        .shade_cells()
        .expect("a shade is picked");
    assert!(cells >= 1);
    window.get_by_label(&format!("{cells} cells share this shade"));
    assert!(doc(&window) == before, "the drawing is unchanged");
    assert!(!can_undo(&window), "the click drew nothing");
}
