//! The conversion workshop: opened from the reference panel, it computes on the engine through
//! a runner, shows its result on the drawing between its two panels, and applies it as one
//! undo step; Cancel and Escape change nothing, even while it computes.

use crate::common::*;
use asciitect_app::App;
use asciitect_app::editor::Editor;
use asciitect_app::frame::{self, Display, Update};
use asciitect_app::view::View;
use asciitect_app::work::Pilot;
use asciitect_app::workshop::{Tuning, WorkshopSource};
use asciitect_convert::{ColourSource, Effort, Locks, Method, Rule, Settings, Shade, most_cells};
use asciitect_core::{CellShape, Dirty, Document, Font, GlyphId, Reference};
use asciitect_render::Image;
use eframe::egui::accesskit::Role;
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, Rect, pos2, vec2};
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

// ----- the settings column -----

fn tuning(window: &Window) -> Tuning {
    window
        .state()
        .panels
        .workshop
        .tuning()
        .expect("the workshop is open")
        .clone()
}

fn settings(window: &Window) -> Settings {
    tuning(window).recipe.settings
}

fn shown_settings(window: &Window) -> Option<Settings> {
    window.state().panels.workshop.shown_settings()
}

/// The point at `fraction` of the width of the slider named `name`.
fn on_slider(window: &Window, name: &str, fraction: f32) -> Pos2 {
    let rect = window.get_by_role_and_label(Role::Slider, name).rect();
    pos2(rect.left() + rect.width() * fraction, rect.center().y)
}

/// A click on the slider named `name`, at `fraction` of its width.
fn click_slider(window: &mut Window, name: &str, fraction: f32) {
    let at = on_slider(window, name, fraction);
    send(
        window,
        [
            Event::PointerMoved(at),
            button(at, PointerButton::Primary, true),
            button(at, PointerButton::Primary, false),
        ],
    );
}

fn is_disabled(window: &Window, role: Role, name: &str) -> bool {
    window
        .get_by_role_and_label(role, name)
        .accesskit_node()
        .is_disabled()
}

/// Types `text` into the number field named `name`, in place of what it holds.
fn type_into(window: &mut Window, name: &str, text: &str) {
    window.get_by_role_and_label(Role::SpinButton, name).focus();
    window.run();
    window.key_press_modifiers(Modifiers::COMMAND, Key::A);
    send(window, [Event::Text(text.into())]);
    window.key_press(Key::Enter);
    window.run();
}

#[test]
fn each_section_follows_its_setting() {
    let mut window = window_with(drawing());
    open_workshop(&mut window);
    assert_eq!(settings(&window), Settings::default(), "the CLI's defaults");
    assert!(
        is_disabled(&window, Role::Slider, "Edge threshold"),
        "greyed, not hidden, when the method is not Edges"
    );
    type Read = fn(Settings) -> i32;
    let sliders: [(&str, Read); 7] = [
        ("Brightness", |s| i32::from(s.brightness)),
        ("Contrast", |s| i32::from(s.contrast)),
        ("Gamma", |s| i32::from(s.gamma)),
        ("Sharpen", |s| i32::from(s.sharpen)),
        ("Detail ↔ Texture", |s| i32::from(s.texture)),
        ("Dither", |s| i32::from(s.dither)),
        ("Variants", |s| i32::from(s.variants)),
    ];
    for (name, read) in sliders {
        let before = settings(&window);
        click_slider(&mut window, name, 0.9);
        let after = settings(&window);
        assert!(read(after) > read(before), "{name}: {after:?}");
        assert_eq!(after.seed, 0, "{name} draws nothing");
        assert_eq!(
            shown_settings(&window),
            Some(after),
            "{name} computed again"
        );
    }

    press(&mut window, "Edges");
    assert_eq!(settings(&window).method, Method::Edges);
    assert!(!is_disabled(&window, Role::Slider, "Edge threshold"));
    let before = settings(&window).edge_threshold;
    click_slider(&mut window, "Edge threshold", 0.9);
    assert!(settings(&window).edge_threshold > before);
    assert_eq!(shown_settings(&window), Some(settings(&window)));
    for (name, method) in [
        ("Density", Method::Density),
        ("Blocks", Method::Blocks),
        ("Shape", Method::Shape),
    ] {
        press(&mut window, name);
        assert_eq!(settings(&window).method, method);
        assert_eq!(shown_settings(&window), Some(settings(&window)), "{name}");
    }

    press(&mut window, "Drawing palette");
    assert_eq!(settings(&window).colours, ColourSource::Drawing);
    assert!(is_disabled(&window, Role::SpinButton, "Count"));
    assert_eq!(shown_settings(&window), Some(settings(&window)));
    press(&mut window, "From image");
    assert_eq!(settings(&window).colours, ColourSource::FromImage(16));
    type_into(&mut window, "Count", "24");
    assert_eq!(settings(&window).colours, ColourSource::FromImage(24));
    assert_eq!(shown_settings(&window), Some(settings(&window)));
    // Back from the drawing's palette, the count is the one left.
    press(&mut window, "Drawing palette");
    press(&mut window, "From image");
    assert_eq!(settings(&window).colours, ColourSource::FromImage(24));
}

#[test]
fn a_held_slider_previews_quickly_and_its_release_computes_fully() {
    let mut window = window_with(drawing());
    open_workshop(&mut window);
    let effort = |window: &Window| window.state().panels.workshop.shown_effort();
    assert_eq!(
        effort(&window),
        Some(Effort::Full),
        "opening computes fully"
    );
    let (from, to) = (
        on_slider(&window, "Contrast", 0.5),
        on_slider(&window, "Contrast", 0.8),
    );
    send(
        &mut window,
        [
            Event::PointerMoved(from),
            button(from, PointerButton::Primary, true),
            Event::PointerMoved(to),
        ],
    );
    let held = settings(&window);
    assert!(held.contrast > 0, "the slider moved: {held:?}");
    assert_eq!(shown_settings(&window), Some(held));
    assert_eq!(effort(&window), Some(Effort::Preview), "quick while held");
    send(&mut window, [button(to, PointerButton::Primary, false)]);
    assert_eq!(settings(&window), held, "letting go changes nothing");
    assert_eq!(shown_settings(&window), Some(held));
    assert_eq!(effort(&window), Some(Effort::Full), "fully once let go");
}

#[test]
fn shuffle_draws_the_unlocked_sections_and_the_seed_brings_a_draw_back() {
    let mut window = window_with(drawing());
    open_workshop(&mut window);
    for section in ["SIZE", "GLYPHS"] {
        assert!(
            window.query_by_label(&format!("Lock {section}")).is_none(),
            "the dice never touch {section}: no lock"
        );
    }
    // Image values the dice never draw, so that a kept section shows.
    let odd = Settings {
        brightness: 77,
        contrast: -77,
        sharpen: 99,
        ..Settings::default()
    };
    window.state_mut().panels.workshop.set_settings(odd);
    window.run();
    window.get_by_label("Lock IMAGE").hover();
    window.run_steps(60);
    window.get_by_label("Lock this section against Shuffle");
    press(&mut window, "Lock IMAGE");
    let locks = tuning(&window).locks;
    assert_eq!(
        locks,
        Locks {
            image: true,
            ..Locks::default()
        }
    );

    press(&mut window, "Shuffle");
    let drawn = settings(&window);
    assert_ne!(drawn.seed, odd.seed, "a new seed");
    assert_eq!(drawn, odd.shuffled(drawn.seed, locks, true));
    assert_eq!(
        (drawn.brightness, drawn.contrast, drawn.sharpen),
        (77, -77, 99),
        "the locked section kept its values"
    );
    assert_eq!(shown_settings(&window), Some(drawn));

    press(&mut window, "Shuffle");
    let other = settings(&window);
    assert_ne!(other.seed, drawn.seed, "every Shuffle draws anew");

    type_into(&mut window, "Seed", &drawn.seed.to_string());
    assert_eq!(settings(&window), drawn, "the seed brought the draw back");
    assert_eq!(shown_settings(&window), Some(drawn));
}

/// A font of 8 by 16 pixels with a space, a dash and a letter: no block to draw with.
fn font_without_blocks() -> Font {
    let mut font = Font::new(8, 16).unwrap();
    font.push(Some(' '), vec![false; 128]).unwrap();
    let mut dash = vec![false; 128];
    dash[8 * 8..8 * 8 + 8].fill(true);
    font.push(Some('-'), dash).unwrap();
    let mut letter = vec![false; 128];
    for y in 4..12 {
        letter[y * 8 + 2] = true;
        letter[y * 8 + 5] = true;
    }
    font.push(Some('n'), letter).unwrap();
    font
}

#[test]
fn blocks_is_greyed_without_block_glyphs() {
    let mut window = window_with(drawing());
    open_workshop(&mut window);
    assert!(
        !is_disabled(&window, Role::Button, "Blocks"),
        "the font has blocks"
    );
    press(&mut window, "Cancel");

    let mut window = window_with(drawing_of(16, 8, font_without_blocks()));
    open_workshop(&mut window);
    assert!(is_disabled(&window, Role::Button, "Blocks"));
    let tip = "This font has no block glyphs.";
    assert!(window.query_by_label(tip).is_none());
    window.get_by_role_and_label(Role::Button, "Blocks").hover();
    window.run_steps(60);
    window.get_by_label(tip);
    assert_eq!(settings(&window).method, Method::Shape);
}

fn glyph_id(window: &Window, ch: char) -> GlyphId {
    let font = &window.state().editor.session.doc().font;
    font.glyphs()
        .iter()
        .find(|glyph| glyph.ch() == Some(ch))
        .expect("the font has the glyph")
        .id()
}

fn glyph_count(window: &Window) -> usize {
    window.state().editor.session.doc().font.glyphs().len()
}

#[test]
fn the_glyph_sheet_bans_and_favours_by_click() {
    let mut window = window_with(drawing());
    open_workshop(&mut window);
    let n = glyph_count(&window);
    let a = glyph_id(&window, 'a');
    window.get_by_label(&format!("{n} allowed · 0 banned · 0 favourite"));
    press(&mut window, "Edit…");
    press(&mut window, "Glyph a · allowed");
    assert!(tuning(&window).recipe.glyphs.is_banned(a));
    window.get_by_label(&format!("{} allowed · 1 banned · 0 favourite", n - 1));
    assert!(!window.state().panels.workshop.is_computing());
    press(&mut window, "Glyph a · banned");
    let glyphs = tuning(&window).recipe.glyphs;
    assert!(glyphs.is_favourite(a) && !glyphs.is_banned(a));
    window.get_by_label(&format!("{} allowed · 0 banned · 1 favourite", n - 1));
    press(&mut window, "Glyph a · favourite");
    assert_eq!(tuning(&window).recipe.glyphs, Default::default());
    window.get_by_label("Glyph a · allowed");
    window.get_by_label(&format!("{n} allowed · 0 banned · 0 favourite"));
}

#[test]
fn in_density_the_glyph_sheet_edits_the_ramp_and_leaves_the_bans_alone() {
    let mut window = window_with(drawing());
    open_workshop(&mut window);
    let n = glyph_count(&window);
    let a = glyph_id(&window, 'a');
    let b = glyph_id(&window, 'b');
    press(&mut window, "Edit…");
    press(&mut window, "Glyph b · allowed");
    let bans = tuning(&window).recipe.glyphs;
    assert!(bans.is_banned(b));

    press(&mut window, "Density");
    assert_eq!(
        tuning(&window).recipe.ramp,
        None,
        "every glyph to start with"
    );
    window.get_by_label(&format!("{n} glyphs in the ramp"));
    if window.query_by_label("Glyph a · in the ramp").is_none() {
        press(&mut window, "Edit…");
    }
    press(&mut window, "Glyph a · in the ramp");
    let tuned = tuning(&window).recipe;
    let ramp = tuned.ramp.expect("a ramp of its own");
    assert_eq!(ramp.len(), n - 1);
    assert!(!ramp.contains(&a));
    assert_eq!(tuned.glyphs, bans, "the bans are left alone");
    window.get_by_label(&format!("{} glyphs in the ramp", n - 1));
    window.get_by_label("Glyph a · out of the ramp");
    assert_eq!(shown_settings(&window), Some(settings(&window)));

    press(&mut window, "Glyph a · out of the ramp");
    let ramp = tuning(&window).recipe.ramp.expect("a ramp");
    assert_eq!(ramp.len(), n);
    assert!(ramp.contains(&a));

    press(&mut window, "Shape");
    assert_eq!(tuning(&window).recipe.glyphs, bans);
    if window.query_by_label("Glyph b · banned").is_none() {
        press(&mut window, "Edit…");
    }
    window.get_by_label("Glyph b · banned");
}

#[test]
fn changing_the_colour_source_or_count_clears_the_rules() {
    let mut window = window_with(drawing());
    open_workshop(&mut window);
    let rule = Rule {
        from: Shade::flat(0),
        to: Shade::flat(1),
    };
    let set_rule = |window: &mut Window| {
        window.state_mut().panels.workshop.set_rules(vec![rule]);
        window.run();
        assert_eq!(tuning(window).recipe.rules, [rule]);
    };
    set_rule(&mut window);
    click_slider(&mut window, "Brightness", 0.8);
    assert_eq!(
        tuning(&window).recipe.rules,
        [rule],
        "an image setting keeps the rules"
    );
    press(&mut window, "Drawing palette");
    assert!(
        tuning(&window).recipe.rules.is_empty(),
        "the source changed"
    );
    set_rule(&mut window);
    press(&mut window, "From image");
    assert!(
        tuning(&window).recipe.rules.is_empty(),
        "the source changed"
    );
    set_rule(&mut window);
    type_into(&mut window, "Count", "8");
    assert_eq!(settings(&window).colours, ColourSource::FromImage(8));
    assert!(tuning(&window).recipe.rules.is_empty(), "the count changed");
}

#[test]
fn the_size_line_says_cells_and_pitch() {
    let mut window = window_with(drawing_of(120, 60, tall_font()));
    open_workshop(&mut window);
    window.get_by_label("120 × 60 cells · pitch native 8×16");
    press(&mut window, "Cancel");

    let mut window = window_with(drawing_of(16, 8, tall_font()));
    assert!(
        window
            .state_mut()
            .editor
            .session
            .set_cell_shape(CellShape::Square)
    );
    window.run();
    open_workshop(&mut window);
    window.get_by_label("16 × 8 cells · pitch square 16×16");
}

#[test]
fn the_settings_stay_in_place_whatever_the_method_or_the_colours() {
    let mut window = window_with(drawing());
    open_workshop(&mut window);
    let places = |window: &Window| {
        let left = window
            .state()
            .editor
            .overlay_right
            .expect("the left column");
        let mut rects: Vec<(String, Rect)> = Vec::new();
        for role in [Role::Button, Role::Slider, Role::SpinButton, Role::CheckBox] {
            for node in window.query_all_by_role(role) {
                let rect = node.rect();
                if rect.right() <= left {
                    rects.push((node.accesskit_node().label().unwrap_or_default(), rect));
                }
            }
        }
        rects
    };
    let before = places(&window);
    assert!(before.len() > 15, "{before:?}");
    for name in [
        "Edges",
        "Density",
        "Blocks",
        "Drawing palette",
        "Shape",
        "From image",
    ] {
        press(&mut window, name);
        assert_eq!(places(&window), before, "after {name}");
    }
    click_slider(&mut window, "Brightness", 0.02);
    click_slider(&mut window, "Contrast", 0.98);
    assert_eq!(places(&window), before, "after values of other widths");

    // The seed, from one digit to the ten of the largest, typed or drawn.
    press(&mut window, "Shuffle");
    assert_eq!(places(&window), before, "after Shuffle");
    window
        .get_by_role_and_label(Role::SpinButton, "Seed")
        .focus();
    window.run();
    assert_eq!(places(&window), before, "while the seed is edited");
    window.key_press_modifiers(Modifiers::COMMAND, Key::A);
    send(&mut window, [Event::Text(u32::MAX.to_string())]);
    assert_eq!(places(&window), before, "while ten digits are typed");
    window.key_press(Key::Enter);
    window.run();
    assert_eq!(settings(&window).seed, u32::MAX);
    assert_eq!(places(&window), before, "with a seed of ten digits");
}

/// The text of every label the workshop added, with the rectangle it was given: the labels
/// already there before it opened (`before`) are left out.
fn added_labels(window: &Window, before: &[(String, Rect)]) -> Vec<(String, Rect)> {
    window
        .query_all_by_role(Role::Label)
        .map(|node| {
            (
                node.accesskit_node().value().unwrap_or_default(),
                node.rect(),
            )
        })
        .filter(|label| !before.contains(label))
        .collect()
}

#[test]
fn no_label_of_the_settings_column_is_cut() {
    // At the narrowest window, where the columns are narrowest too.
    for size in [vec2(1240.0, 820.0), vec2(880.0, 820.0)] {
        let mut app = App::new();
        app.editor = Editor::new(drawing());
        let mut window = window_sized(app, size);
        let before = added_labels(&window, &[]);
        open_workshop(&mut window);
        let mut labels = added_labels(&window, &before);
        // The line of the GLYPHS section in Density: the ramp.
        press(&mut window, "Density");
        labels.extend(added_labels(&window, &before));
        let left = window
            .state()
            .editor
            .overlay_right
            .expect("the left column");
        labels.retain(|(_, rect)| rect.right() <= left);
        for name in ["Detail ↔ Texture", "Edge threshold", "Seed", "Count"] {
            assert!(
                labels.iter().any(|(text, _)| text == name),
                "{name} in {labels:?}"
            );
        }
        assert!(labels.iter().any(|(text, _)| text.ends_with("favourite")));
        assert!(labels.iter().any(|(text, _)| text.ends_with("in the ramp")));
        for (text, rect) in labels {
            // A section heading is small; every other label is body text.
            let style = if text.chars().all(|c| c.is_ascii_uppercase()) {
                egui::TextStyle::Small
            } else {
                egui::TextStyle::Body
            };
            let font = window.ctx.global_style().text_styles[&style].clone();
            let width = window.ctx.fonts_mut(|fonts| {
                fonts
                    .layout_no_wrap(text.clone(), font, egui::Color32::WHITE)
                    .size()
                    .x
            });
            assert!(
                rect.width() + 0.5 >= width,
                "{text:?} cut at {} of {width} points ({size:?})",
                rect.width()
            );
        }
    }
}

// ----- the shade column -----

/// 16 by 8 cells of the built-in font holding a picture with texture in every cell: strokes
/// of light on dark, so that the cells keep glyphs among their candidates (a smooth picture
/// draws flats).
fn textured() -> Document {
    textured_of(16, 8)
}

/// `cols` by `rows` cells holding the textured picture.
fn textured_of(cols: u32, rows: u32) -> Document {
    let doc = Document::new(cols, rows, asciitect_io::default_font()).unwrap();
    let (width, height) = (cols * doc.font.cell_w(), rows * doc.font.cell_h());
    let mut rgba = Vec::with_capacity((width * height * 4) as usize);
    let mut seed: u32 = 12345;
    for y in 0..height {
        for x in 0..width {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            let stroke = (x + y / 2) % 5 < 2 || (seed >> 16).is_multiple_of(7);
            let hue = (x * 255 / width) as u8;
            let [r, g, b] = if stroke {
                [255 - hue / 2, 200, hue]
            } else {
                [hue / 4, 20, 60 - hue / 8]
            };
            rgba.extend_from_slice(&[r, g, b, 255]);
        }
    }
    let picture = asciitect_io::picture_from_rgba(width, height, rgba).unwrap();
    let reference = Reference::fitted(picture, width, height);
    doc.with_reference(Some(reference)).unwrap()
}

/// The shade picked by a click on the drawing, if any.
fn picked(window: &Window) -> Option<Shade> {
    window.state().panels.workshop.picked_shade()
}

/// Clicks cell (`x`, `y`) of the drawing, which picks its shade.
fn pick_cell(window: &mut Window, x: i32, y: i32) -> Option<Shade> {
    let at = cell_center(window, x, y);
    send(
        window,
        [
            Event::PointerMoved(at),
            button(at, PointerButton::Primary, true),
            button(at, PointerButton::Primary, false),
        ],
    );
    picked(window)
}

/// Picks the shade of the first cell drawn with a glyph, from the middle of the drawing.
fn pick_a_glyph(window: &mut Window) -> (Shade, (i32, i32)) {
    for (x, y) in [(8, 4), (3, 2), (12, 5), (5, 6), (1, 1), (14, 1), (10, 7)] {
        if let Some(shade) = pick_cell(window, x, y)
            && shade.glyph.is_some()
        {
            return (shade, (x, y));
        }
    }
    panic!("no cell drawn with a glyph");
}

/// The labels of the buttons whose label ends with `end`, top to bottom.
fn buttons_ending(window: &Window, end: &str) -> Vec<String> {
    window
        .query_all_by_role(Role::Button)
        .filter_map(|node| node.accesskit_node().label())
        .filter(|label| label.ends_with(end))
        .collect()
}

/// The glyph a tile named `Glyph {c} · …` stands for.
fn tile_glyph(window: &Window, label: &str) -> GlyphId {
    let ch = label
        .strip_prefix("Glyph ")
        .and_then(|rest| rest.chars().next())
        .expect("a tile of a glyph");
    glyph_id(window, ch)
}

/// The glyphs of the tiles that replace the shade, in their order.
fn tile_glyphs(window: &Window) -> Vec<GlyphId> {
    buttons_ending(window, " · replace")
        .iter()
        .map(|label| tile_glyph(window, label))
        .collect()
}

/// The first button of a nearby colour whose label starts with `start`, the current left out.
fn nearby(window: &Window, start: &str) -> String {
    buttons_ending(window, "")
        .into_iter()
        .find(|label| label.starts_with(start) && !label.ends_with("current"))
        .unwrap_or_else(|| panic!("a nearby colour {start}"))
}

fn rules(window: &Window) -> Vec<Rule> {
    tuning(window).recipe.rules
}

fn preview_pixels(window: &Window) -> Image {
    preview(window).expect("a preview").1
}

fn shade_cells(window: &Window) -> usize {
    window
        .state()
        .panels
        .workshop
        .shade_cells()
        .expect("a shade is picked")
}

/// The pixels of cell (`x`, `y`) of `image`, the picture of a drawing of `cols` by `rows`.
fn cell_pixels(image: &Image, cols: u32, rows: u32, x: u32, y: u32) -> Vec<u8> {
    let (w, h) = (image.width / cols, image.height / rows);
    let mut pixels = Vec::new();
    for row in y * h..(y + 1) * h {
        let start = ((row * image.width + x * w) * 4) as usize;
        pixels.extend_from_slice(&image.rgba[start..start + (w * 4) as usize]);
    }
    pixels
}

/// Replaces the picked shade by the first glyph tile.
fn replace_by_the_first_tile(window: &mut Window) {
    let label = buttons_ending(window, " · replace")[0].clone();
    press(window, &label);
}

#[test]
fn picking_a_cell_shows_its_shade_and_lights_every_cell_that_shares_it() {
    let mut window = window_with(textured());
    open_workshop(&mut window);
    assert!(
        is_disabled(&window, Role::Button, "Ban glyph"),
        "nothing to ban before a shade is picked"
    );
    let (shade, (x, y)) = pick_a_glyph(&mut window);
    let lit = window.state().panels.workshop.lit_cells().to_vec();
    let n = shade_cells(&window);
    assert_eq!(lit.len(), n, "every cell of the shade is lit");
    assert!(
        lit.contains(&(x as u32, y as u32)),
        "the cell clicked is lit"
    );
    let image = preview_pixels(&window);
    let clicked = cell_pixels(&image, 16, 8, x as u32, y as u32);
    for &(cx, cy) in &lit {
        assert!(
            cell_pixels(&image, 16, 8, cx, cy) == clicked,
            "({cx}, {cy}) shows the same shade"
        );
    }
    let ch = window
        .state()
        .editor
        .session
        .doc()
        .font
        .get(shade.glyph.unwrap())
        .unwrap()
        .ch()
        .unwrap();
    let labels: Vec<String> = window
        .query_all_by_role(Role::Label)
        .filter_map(|node| node.accesskit_node().value())
        .collect();
    let on = format!("“{ch}” on #");
    assert!(
        labels
            .iter()
            .any(|label| label.starts_with(&on) && label.chars().count() == on.chars().count() + 6),
        "{labels:?}"
    );
    let count = format!(" · {n} cells");
    assert!(
        labels
            .iter()
            .any(|label| label.starts_with("ink #") && label.ends_with(&count)),
        "{labels:?}"
    );
    for text in [
        "SELECTED SHADE",
        "GLYPH · BEST MATCHES FIRST",
        "FOREGROUND · NEARBY COLOURS",
        "BACKGROUND · NEARBY COLOURS",
        "REPLACEMENTS",
        "Each one undoes on its own. They stay valid when sliders move.",
    ] {
        window.get_by_label(text);
    }
    assert_eq!(
        buttons_ending(&window, " · current")[0],
        format!("Glyph {ch} · current"),
        "the glyph of the shade comes first"
    );
    assert!(
        !tile_glyphs(&window).is_empty(),
        "other glyphs to replace it"
    );
    assert!(!is_disabled(&window, Role::Button, "Ban glyph"));
}

#[test]
fn a_glyph_tile_replaces_the_shade_everywhere_as_a_rule_with_its_count() {
    let mut window = window_with(textured());
    let before = doc(&window);
    open_workshop(&mut window);
    let (shade, _) = pick_a_glyph(&mut window);
    let n = shade_cells(&window);
    let image = preview_pixels(&window);
    let glyph = tile_glyphs(&window)[0];
    replace_by_the_first_tile(&mut window);
    let to = Shade {
        glyph: Some(glyph),
        ..shade
    };
    assert_eq!(rules(&window), [Rule { from: shade, to }]);
    window.get_by_label(&format!("{n} cells"));
    assert_eq!(
        picked(&window),
        Some(to),
        "the shade picked is what it became"
    );
    assert!(shade_cells(&window) >= n);
    assert!(
        preview_pixels(&window) != image,
        "the drawing shows the change"
    );
    assert!(doc(&window) == before, "nothing enters the drawing");
    assert!(!can_undo(&window));
}

#[test]
fn a_nearby_colour_replaces_the_foreground_or_the_background() {
    let mut window = window_with(textured());
    open_workshop(&mut window);
    let (shade, _) = pick_a_glyph(&mut window);
    let ink = nearby(&window, "Ink #");
    press(&mut window, &ink);
    let first = rules(&window);
    assert_eq!(first.len(), 1);
    let to = first[0].to;
    assert_eq!(first[0].from, shade);
    assert_eq!((to.glyph, to.bg), (shade.glyph, shade.bg), "the ink alone");
    assert_ne!(to.fg, shade.fg);
    assert_eq!(picked(&window), Some(to));

    let ground = nearby(&window, "Background #");
    press(&mut window, &ground);
    let both = rules(&window);
    assert_eq!(both.len(), 2, "added at the end");
    assert_eq!(both[0], first[0]);
    assert_eq!(both[1].from, to);
    assert_eq!(
        (both[1].to.glyph, both[1].to.fg),
        (to.glyph, to.fg),
        "the background alone"
    );
    assert_ne!(both[1].to.bg, to.bg);
}

#[test]
fn a_rule_cross_removes_it_and_gives_the_cells_back() {
    let mut window = window_with(textured());
    open_workshop(&mut window);
    pick_a_glyph(&mut window);
    let image = preview_pixels(&window);
    replace_by_the_first_tile(&mut window);
    assert_eq!(rules(&window).len(), 1);
    assert!(preview_pixels(&window) != image);
    press(&mut window, "Remove rule 1");
    assert!(rules(&window).is_empty());
    assert!(
        preview_pixels(&window) == image,
        "the cells are as they were"
    );
    assert!(window.query_by_label("Remove rule 1").is_none());
}

#[test]
fn rules_stay_when_a_slider_moves() {
    let mut window = window_with(textured());
    open_workshop(&mut window);
    pick_a_glyph(&mut window);
    replace_by_the_first_tile(&mut window);
    let made = rules(&window);
    click_slider(&mut window, "Brightness", 0.7);
    assert_eq!(
        shown_settings(&window),
        Some(settings(&window)),
        "computed again"
    );
    assert_eq!(rules(&window), made, "the rule stays");
    window.get_by_role_and_label(Role::Button, "Remove rule 1");
}

#[test]
fn a_rule_beyond_the_colour_count_counts_zero_cells() {
    let mut window = window_with(textured());
    open_workshop(&mut window);
    let (shade, _) = pick_a_glyph(&mut window);
    let n = shade_cells(&window);
    let image = preview_pixels(&window);
    // From image, 16 colours: places 16 and above name no colour.
    let beyond = Shade { bg: 900, ..shade };
    window.state_mut().panels.workshop.set_rules(vec![
        Rule {
            from: shade,
            to: beyond,
        },
        Rule {
            from: Shade::flat(700),
            to: Shade::flat(0),
        },
    ]);
    window.run();
    assert_eq!(
        window.query_all_by_label("0 cells").count(),
        2,
        "each rule says it changes nothing"
    );
    assert!(preview_pixels(&window) == image, "nothing changed");
    assert_eq!(shade_cells(&window), n);
}

#[test]
fn ban_and_favourite_buttons_change_the_glyph_choices() {
    let mut window = window_with(textured());
    open_workshop(&mut window);
    let (shade, _) = pick_a_glyph(&mut window);
    let glyph = shade.glyph.unwrap();
    press(&mut window, "Ban glyph");
    assert!(tuning(&window).recipe.glyphs.is_banned(glyph));
    assert_eq!(shown_settings(&window), Some(settings(&window)));
    press(&mut window, "Ban glyph");
    assert_eq!(
        tuning(&window).recipe.glyphs,
        Default::default(),
        "allowed again"
    );
    press(&mut window, "Favourite glyph");
    let glyphs = tuning(&window).recipe.glyphs;
    assert!(glyphs.is_favourite(glyph) && !glyphs.is_banned(glyph));
    press(&mut window, "Ban glyph");
    let glyphs = tuning(&window).recipe.glyphs;
    assert!(glyphs.is_banned(glyph) && !glyphs.is_favourite(glyph));
}

#[test]
fn favourites_come_first_in_the_tiles() {
    let mut window = window_with(textured());
    open_workshop(&mut window);
    pick_a_glyph(&mut window);
    let tiles = tile_glyphs(&window);
    assert!(tiles.len() >= 2, "{tiles:?}");
    let last = *tiles.last().unwrap();
    let mut glyphs = tuning(&window).recipe.glyphs;
    glyphs.favour(last);
    window.state_mut().panels.workshop.set_glyphs(glyphs);
    window.run();
    assert_eq!(tile_glyphs(&window)[0], last, "the favourite comes first");
}

#[test]
fn holding_compare_shows_the_image_and_releasing_shows_the_result() {
    let mut window = window_with(textured());
    open_workshop(&mut window);
    let image = preview_pixels(&window);
    assert_eq!(window.state().panels.workshop.comparing(), None);
    let at = window
        .get_by_role_and_label(Role::Button, "Hold to compare with the image")
        .rect()
        .center();
    send(
        &mut window,
        [
            Event::PointerMoved(at),
            button(at, PointerButton::Primary, true),
        ],
    );
    let shown = window
        .state()
        .panels
        .workshop
        .comparing()
        .expect("the image is shown while held");
    // Where the reference lies, on screen.
    let drawing = image_rect(&window);
    let doc = doc(&window);
    let (x, y, w, h) = doc.reference().unwrap().rect();
    let scale = drawing.width() / (doc.cols() * doc.font.cell_w()) as f32;
    let expected = Rect::from_min_size(
        drawing.min + vec2(x as f32, y as f32) * scale,
        vec2(w as f32, h as f32) * scale,
    );
    assert!(
        (shown.min - expected.min).length() < 0.01 && (shown.max - expected.max).length() < 0.01,
        "{shown:?} is {expected:?}"
    );
    send(&mut window, [button(at, PointerButton::Primary, false)]);
    assert_eq!(
        window.state().panels.workshop.comparing(),
        None,
        "the result again"
    );
    assert!(preview_pixels(&window) == image, "the result is unchanged");
}

/// The rectangles of the buttons of the right column, sorted, the crosses of the rules left
/// out, in hundredths of a point.
fn right_buttons(window: &Window) -> Vec<(i32, i32, i32, i32)> {
    let right = window
        .state()
        .editor
        .overlay_left
        .expect("the right column");
    let mut rects: Vec<(i32, i32, i32, i32)> = window
        .query_all_by_role(Role::Button)
        .filter(|node| {
            node.rect().left() >= right
                && !node
                    .accesskit_node()
                    .label()
                    .is_some_and(|label| label.starts_with("Remove rule"))
        })
        .map(|node| {
            let rect = node.rect();
            (
                (rect.left() * 100.0).round() as i32,
                (rect.top() * 100.0).round() as i32,
                (rect.width() * 100.0).round() as i32,
                (rect.height() * 100.0).round() as i32,
            )
        })
        .collect();
    rects.sort_unstable();
    rects
}

#[test]
fn the_shade_column_stays_in_place_whatever_is_picked_or_replaced() {
    let mut window = window_with(textured());
    open_workshop(&mut window);
    let before = right_buttons(&window);
    assert!(before.len() > 20, "{before:?}");
    pick_a_glyph(&mut window);
    assert_eq!(right_buttons(&window), before, "after a shade is picked");
    replace_by_the_first_tile(&mut window);
    assert_eq!(right_buttons(&window), before, "after a rule is added");
    let ink = nearby(&window, "Ink #");
    press(&mut window, &ink);
    assert_eq!(rules(&window).len(), 2);
    assert_eq!(right_buttons(&window), before, "after a second rule");
    press(&mut window, "Remove rule 1");
    assert_eq!(right_buttons(&window), before, "after a rule is removed");
    press(&mut window, "Ban glyph");
    assert_eq!(right_buttons(&window), before, "after a ban");
}

#[test]
fn no_label_of_the_shade_column_is_cut() {
    // A file name longer than a layer's: the layer takes its first 64 characters.
    let name = format!("{}.png", "Wide name of a picture ".repeat(4));
    let layer: String = name.trim_end_matches(".png").chars().take(64).collect();
    for size in [vec2(1240.0, 820.0), vec2(880.0, 820.0)] {
        let mut app = App::new();
        app.editor = Editor::new(textured());
        let mut window = window_sized(app, size);
        let before = added_labels(&window, &[]);
        let picture = textured().reference().unwrap().picture.clone();
        let app = window.state_mut();
        app.panels.workshop.open(
            &mut app.editor,
            WorkshopSource::File {
                name: name.clone(),
                frames: vec![asciitect_io::AnimationFrame {
                    width: picture.width(),
                    height: picture.height(),
                    rgba: picture.rgba().clone(),
                    duration_ms: 100,
                }],
            },
            &Default::default(),
        );
        window.run();
        pick_a_glyph(&mut window);
        replace_by_the_first_tile(&mut window);
        let right = window
            .state()
            .editor
            .overlay_left
            .expect("the right column");
        let labels: Vec<(String, Rect)> = added_labels(&window, &before)
            .into_iter()
            .filter(|(_, rect)| rect.left() >= right)
            .collect();
        let result = &labels
            .iter()
            .find(|(text, _)| text.starts_with("Result: a new layer “"))
            .expect("the result line")
            .0;
        assert!(
            result.starts_with(&format!("Result: a new layer “{layer}”, "))
                && result.ends_with(" colours added to the palette"),
            "{result:?}"
        );
        for text in [
            "SELECTED SHADE",
            "REPLACEMENTS",
            "Click a cell to replace every cell of the same shade",
            "Each one undoes on its own. They stay valid when sliders move.",
        ] {
            assert!(
                labels.iter().any(|(label, _)| label == text),
                "{text} in {labels:?}"
            );
        }
        for (text, rect) in labels {
            // A heading has no lower case letter and is small; every other label is body text.
            let style = if text.chars().any(char::is_lowercase) {
                egui::TextStyle::Body
            } else {
                egui::TextStyle::Small
            };
            let font = window.ctx.global_style().text_styles[&style].clone();
            let height = window.ctx.fonts_mut(|fonts| {
                fonts
                    .layout(text.clone(), font, egui::Color32::WHITE, rect.width() + 0.5)
                    .size()
                    .y
            });
            assert!(
                rect.height() + 0.5 >= height,
                "{text:?} cut: {height} points of text in {rect:?} ({size:?})"
            );
        }
    }
}

#[test]
fn a_shade_of_a_smooth_picture_offers_eight_glyphs() {
    // The gradient: its cells rank few glyphs, the nearest shapes fill the tiles.
    let mut window = window_with(drawing());
    open_workshop(&mut window);
    let shade = pick_cell(&mut window, 3, 2).expect("a shade");
    let replace = buttons_ending(&window, " · replace");
    let current: Vec<String> = buttons_ending(&window, " · current")
        .into_iter()
        .filter(|label| label.starts_with("Glyph "))
        .collect();
    assert_eq!(replace.len() + current.len(), 8, "{current:?} {replace:?}");
    assert_eq!(current.len(), usize::from(shade.glyph.is_some()));
    let glyphs = tile_glyphs(&window);
    assert!(
        glyphs.iter().all(|&glyph| Some(glyph) != shade.glyph),
        "the shade's own glyph is offered once"
    );
    let image = preview_pixels(&window);
    let first = replace[0].clone();
    press(&mut window, &first);
    let made = rules(&window);
    assert_eq!(made.len(), 1);
    assert_eq!(made[0].from, shade);
    assert_eq!(made[0].to.glyph, Some(glyphs[0]));
    assert!(
        preview_pixels(&window) != image,
        "the tile replaced the shade"
    );
}

#[test]
fn nothing_changes_the_conversion_while_it_applies() {
    // An animation of several images: the preview ranks the first, Apply ranks the others too,
    // one step a frame, over many frames.
    let drawing = textured_of(64, 32);
    let picture = drawing.reference().unwrap().picture.clone();
    let mut window = window_with(drawing);
    let frame = asciitect_io::AnimationFrame {
        width: picture.width(),
        height: picture.height(),
        rgba: picture.rgba().clone(),
        duration_ms: 100,
    };
    let app = window.state_mut();
    app.panels.workshop.open(
        &mut app.editor,
        WorkshopSource::File {
            name: "strokes.gif".into(),
            frames: vec![frame; 4],
        },
        &Default::default(),
    );
    window.run();
    let shade = (0..32)
        .flat_map(|y| (0..64).map(move |x| (x, y)))
        .step_by(7)
        .find_map(|(x, y)| pick_cell(&mut window, x, y).filter(|shade| shade.glyph.is_some()))
        .expect("a cell drawn with a glyph");
    let (shown, image) = preview(&window).expect("a preview");
    let before = tuning(&window);
    let tile = buttons_ending(&window, " · replace")[0].clone();
    let ink = nearby(&window, "Ink #");
    window
        .state_mut()
        .panels
        .workshop
        .set_pilot(Pilot::InFrame { budget: 1 });
    press_once(&mut window, "Apply");
    // The frame of the click drew the columns before Apply was asked: the next one greys them.
    window.step();
    assert!(
        window.state().panels.workshop.is_computing(),
        "Apply is computing"
    );
    for (role, name) in [
        (Role::Button, tile.as_str()),
        (Role::Button, ink.as_str()),
        (Role::Button, "Ban glyph"),
        (Role::Button, "Favourite glyph"),
        (Role::Slider, "Brightness"),
        (Role::Button, "Shuffle"),
    ] {
        assert!(is_disabled(&window, role, name), "{name} is greyed");
    }
    for name in [tile.as_str(), ink.as_str(), "Ban glyph", "Shuffle"] {
        press_once(&mut window, name);
    }
    let slider = on_slider(&window, "Brightness", 0.9);
    let cell = cell_center(&window, 0, 0);
    for at in [slider, cell] {
        window.event(Event::PointerMoved(at));
        window.step();
        window.event(button(at, PointerButton::Primary, true));
        window.step();
        window.event(button(at, PointerButton::Primary, false));
        window.step();
    }
    assert!(
        window.state().panels.workshop.is_computing(),
        "still applying: every attempt came while Apply ran"
    );
    assert_eq!(tuning(&window), before, "nothing was changed");
    assert_eq!(picked(&window), Some(shade), "no shade was picked");
    window
        .state_mut()
        .panels
        .workshop
        .set_pilot(Pilot::InFrame { budget: u64::MAX });
    for _ in 0..200 {
        if !window.state().panels.workshop.is_open {
            break;
        }
        window.step();
    }
    assert!(!window.state().panels.workshop.is_open, "applied");
    assert!(
        rendered(&doc(&window), shown, 0) == image,
        "the layer is what the preview showed when Apply was pressed"
    );
}
