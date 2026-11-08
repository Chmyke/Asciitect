//! The conversion workshop: opened from the reference panel, it computes on the engine through
//! a runner, shows its result on the drawing between its two panels, and applies it as one
//! undo step; Cancel and Escape change nothing, even while it computes.

use crate::common::fake_browser::FakeBrowser;
use crate::common::*;
use asciitect_app::App;
use asciitect_app::browser::FileKind;
use asciitect_app::editor::Editor;
use asciitect_app::files::{ClipboardImage, Picker};
use asciitect_app::frame::{self, Display, Update};
use asciitect_app::preferences::{self, Preferences};
use asciitect_app::view::View;
use asciitect_app::work::Pilot;
use asciitect_app::workshop::{Remembered, Tuning, WorkshopSource};
use asciitect_convert::{
    Area, ColourSource, Effort, Locks, Method, Recipe, Rule, Settings, Shade, Source,
    convert_to_layer, most_cells,
};
use asciitect_core::{
    Cell, CellGeometry, CellShape, ColorId, Dirty, Document, Font, GlyphId, NewLayer, Reference,
};
use asciitect_io::AnimationFrame;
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

/// A window tall enough for the settings column to show whole. At the usual size, under the
/// program's look, the column scrolls; these tests are about what the workshop does, and the
/// tests of its layout choose their sizes.
const TALL: egui::Vec2 = vec2(1240.0, 1100.0);

fn window_with(doc: Document) -> Window {
    let mut app = App::new();
    app.editor = Editor::new(doc);
    window_sized(app, TALL)
}

/// The button called `label`. The strip over the canvas has an Apply and a Cancel of its own:
/// while the workshop is open, a name that two buttons have is the one in its two columns. At
/// the smallest window the strip's icons lie whole under the left column: the workshop's own
/// stand lower, at the foot of its right column, under the strip.
fn workshop_button<'a>(window: &'a Window, label: &'a str) -> egui_kittest::Node<'a> {
    let editor = &window.state().editor;
    let (Some(left), Some(right)) = (editor.overlay_right, editor.overlay_left) else {
        return window.get_by_role_and_label(Role::Button, label);
    };
    let mut found: Vec<egui_kittest::Node<'a>> = window
        .query_all_by_role_and_label(Role::Button, label)
        .collect();
    if found.len() > 1 {
        found.retain(|node| node.rect().right() <= left || node.rect().left() >= right);
    }
    if found.len() > 1 {
        let lowest = found
            .iter()
            .map(|node| node.rect().top())
            .fold(f32::MIN, f32::max);
        found.retain(|node| node.rect().top() == lowest);
    }
    assert_eq!(found.len(), 1, "one button called {label} in the columns");
    found.remove(0)
}

fn press(window: &mut Window, label: &str) {
    workshop_button(window, label).click();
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
    session.insert_frame(false).unwrap();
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
            session.selection().cloned(),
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
    workshop_button(window, label).click();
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
        workshop_button(&window, "Apply")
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
    window.get_by_label("Lock IMAGE: keeps this section as it is when shuffling");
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
    let tip = "Blocks: block glyphs, like pixels
This font has no block glyphs.";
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
        let left_column = |rect: Rect| rect.right() <= left;
        assert_buttons_whole(
            &window,
            &[
                "Shape",
                "Density",
                "Edges",
                "Blocks",
                "Drawing palette",
                "From image",
                "Shuffle",
                "Edit…",
            ],
            left_column,
            size,
        );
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

/// Asserts that each button of `names` in the column `inside` says the whole of its text on one
/// line: as wide as its text and its padding.
fn assert_buttons_whole(
    window: &Window,
    names: &[&str],
    inside: impl Fn(Rect) -> bool,
    size: egui::Vec2,
) {
    let style = window.ctx.global_style();
    let font = style.text_styles[&egui::TextStyle::Button].clone();
    let padding = style.spacing.button_padding.x;
    for name in names {
        let rect = window
            .query_all_by_role(Role::Button)
            .find(|node| {
                node.accesskit_node().label().as_deref() == Some(*name) && inside(node.rect())
            })
            .unwrap_or_else(|| panic!("a button {name:?} in the column ({size:?})"))
            .rect();
        let width = window.ctx.fonts_mut(|fonts| {
            fonts
                .layout_no_wrap((*name).to_owned(), font.clone(), egui::Color32::WHITE)
                .size()
                .x
        });
        assert!(
            rect.width() + 0.5 >= width + 2.0 * padding,
            "{name:?} cut: {width} points of text and {padding} of padding in {} ({size:?})",
            rect.width()
        );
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
        assert_buttons_whole(
            &window,
            &["Hold to compare with the image"],
            |rect| rect.left() >= right,
            size,
        );
        // The others are icons: whole squares inside the column.
        for name in ["Ban glyph", "Favourite glyph", "Cancel", "Apply"] {
            let rect = window
                .query_all_by_role(Role::Button)
                .find(|node| {
                    node.accesskit_node().label().as_deref() == Some(name)
                        && node.rect().left() >= right
                })
                .unwrap_or_else(|| panic!("a button {name:?} in the column ({size:?})"))
                .rect();
            assert_eq!(
                rect.size(),
                egui::Vec2::splat(asciitect_app::icons::BUTTON),
                "{name:?} whole ({size:?})"
            );
        }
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

// ----- animated GIFs, the ways in, and what the workshop remembers -----

/// A picture of `width` by `height` pixels, a ramp of `tint` from dark to light.
fn tinted(width: u32, height: u32, tint: [u8; 3]) -> asciitect_core::Picture {
    let mut rgba = Vec::with_capacity(width as usize * height as usize * 4);
    for y in 0..height {
        for x in 0..width {
            let level = (x + y) * 255 / (width + height).max(1);
            let [r, g, b] = tint.map(|c| (u32::from(c) * level / 255) as u8);
            rgba.extend_from_slice(&[r, g, b, 255]);
        }
    }
    asciitect_io::picture_from_rgba(width, height, rgba).unwrap()
}

/// `picture` as an image of an animation shown `duration_ms`.
fn image_of(picture: &asciitect_core::Picture, duration_ms: u32) -> AnimationFrame {
    AnimationFrame {
        width: picture.width(),
        height: picture.height(),
        rgba: picture.rgba().clone(),
        duration_ms,
    }
}

/// Three images of 40 by 20 pixels, red, green and blue, shown 40, 250 and 60 ms.
fn three_images() -> Vec<AnimationFrame> {
    [
        ([255, 40, 40], 40),
        ([40, 255, 40], 250),
        ([40, 40, 255], 60),
    ]
    .map(|(tint, ms)| image_of(&tinted(40, 20, tint), ms))
    .to_vec()
}

/// Opens the workshop on `source` with nothing remembered, and lets it finish computing.
fn open_on(window: &mut Window, source: WorkshopSource) {
    let app = window.state_mut();
    app.panels.workshop.set_pilot(app.pilot);
    app.panels
        .workshop
        .open(&mut app.editor, source, &Default::default());
    settle(window);
}

/// Runs frames until the workshop computes nothing more.
fn settle(window: &mut Window) {
    for _ in 0..500 {
        window.step();
        if !window.state().panels.workshop.is_computing() {
            break;
        }
    }
    assert!(!window.state().panels.workshop.is_computing(), "settled");
    window.run();
}

/// The label whose text is `text`.
fn label_of<'a>(window: &'a Window, text: &'a str) -> egui_kittest::Node<'a> {
    window
        .query_all_by_value(text)
        .find(|node| node.accesskit_node().role() == Role::Label)
        .unwrap_or_else(|| panic!("a label {text:?}"))
}

/// The text of the label whose text starts with `start`.
fn label_starting(window: &Window, start: &str) -> Option<String> {
    window
        .query_all_by_role(Role::Label)
        .filter_map(|node| node.accesskit_node().value())
        .find(|text| text.starts_with(start))
}

/// The layer the command line makes of `images` over `doc`, with the default recipe.
fn by_the_cli(doc: &Document, images: &[AnimationFrame], name: &str) -> NewLayer {
    let (width, height) =
        CellGeometry::of(&doc.font, doc.cell_shape()).image_size(doc.cols(), doc.rows());
    let first = &images[0];
    let (x, y, w, h) =
        asciitect_core::fitted_rect(first.width, first.height, width as u32, height as u32);
    let sources = images
        .iter()
        .map(|image| Source {
            width: image.width,
            height: image.height,
            rgba: image.rgba.clone(),
        })
        .collect();
    let durations: Vec<u32> = images.iter().map(|image| image.duration_ms).collect();
    let area = Area {
        x,
        y,
        width: w,
        height: h,
    };
    convert_to_layer(doc, sources, &durations, area, name, &Recipe::default()).unwrap()
}

#[test]
fn a_gif_becomes_one_frame_per_image_with_its_durations() {
    let mut window = window_with(Document::new(16, 8, asciitect_io::default_font()).unwrap());
    window
        .state_mut()
        .editor
        .session
        .insert_frame(false)
        .unwrap();
    window.run();
    let before = doc(&window);
    let kept: Vec<u32> = before.frames().iter().map(|f| f.duration_ms).collect();
    assert_eq!(kept.len(), 2);
    let images = three_images();
    open_on(
        &mut window,
        WorkshopSource::File {
            name: "dance.gif".into(),
            frames: images.clone(),
        },
    );
    press(&mut window, "Apply");
    let workshop = &window.state().panels.workshop;
    assert!(!workshop.is_open, "applied: {:?}", workshop.message());
    let after = doc(&window);
    let durations: Vec<u32> = after.frames().iter().map(|f| f.duration_ms).collect();
    assert_eq!(
        durations,
        [kept[0], kept[1], 60],
        "the frames there keep theirs, the one added takes its image's"
    );
    let expected = before
        .with_new_layer(&by_the_cli(&before, &images, "dance"))
        .unwrap();
    assert!(
        after == expected,
        "image i in frame i, as the command line does"
    );
    let layer = after.layers().len() - 1;
    let cels: Vec<_> = (0..3)
        .map(|f| after.cel(layer, f).unwrap().clone())
        .collect();
    assert!(
        cels.iter()
            .all(|cel| cel.cells().iter().any(|c| !c.is_empty()))
    );
    assert!(
        cels[0] != cels[1] && cels[1] != cels[2],
        "each frame its image"
    );
    window.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    window.run();
    assert!(doc(&window) == before, "one undo takes the frames back too");
}

#[test]
fn the_footer_counts_the_colours_of_every_image_of_a_gif() {
    let mut window = window_with(Document::new(16, 8, asciitect_io::default_font()).unwrap());
    let before = doc(&window);
    // The first image of one colour, the others of many: the image shown needs few.
    let mut images = three_images();
    let flat = asciitect_io::picture_from_rgba(40, 20, [200, 30, 30, 255].repeat(800)).unwrap();
    images[0] = image_of(&flat, 40);
    open_on(
        &mut window,
        WorkshopSource::File {
            name: "dance.gif".into(),
            frames: images.clone(),
        },
    );
    let start = "Result: a new layer “dance”, ";
    let line = label_starting(&window, start).expect("the result line");
    let count: usize = line
        .trim_start_matches(start)
        .trim_end_matches(" colours added to the palette")
        .parse()
        .unwrap_or_else(|_| panic!("{line:?}"));
    let first_alone = by_the_cli(&before, &images[..1], "dance").colors.len();
    assert!(
        count > first_alone,
        "{count} counts the other images, the first alone adds {first_alone}"
    );
    press(&mut window, "Apply");
    let added = doc(&window).palette.len() - before.palette.len();
    assert_eq!(count, added, "the footer said what Apply adds");
}

/// The slider that chooses the image shown: its name, where it is, and whether it is greyed.
fn image_chooser(window: &Window) -> (String, Rect, bool) {
    let node = window
        .query_all_by_role(Role::Slider)
        .find(|node| {
            node.accesskit_node()
                .label()
                .is_some_and(|label| label.starts_with("Image "))
        })
        .expect("the image chooser");
    let label = node.accesskit_node().label().unwrap_or_default();
    (label, node.rect(), node.accesskit_node().is_disabled())
}

#[test]
fn the_image_shown_can_be_chosen() {
    // A still picture: the chooser is there, greyed.
    let mut window = window_with(drawing());
    open_workshop(&mut window);
    let (name, still, disabled) = image_chooser(&window);
    assert_eq!(name, "Image 1 of 1");
    assert!(disabled, "one image to show");
    press(&mut window, "Cancel");

    let mut window = window_with(Document::new(16, 8, asciitect_io::default_font()).unwrap());
    open_on(
        &mut window,
        WorkshopSource::File {
            name: "dance.gif".into(),
            frames: three_images(),
        },
    );
    let (name, rect, disabled) = image_chooser(&window);
    assert_eq!(name, "Image 1 of 3");
    assert!(!disabled);
    assert_eq!(rect, still, "in the place it has for a still picture");
    let first = preview_pixels(&window);
    let at = rect.center();
    send(
        &mut window,
        [
            Event::PointerMoved(at),
            button(at, PointerButton::Primary, true),
            button(at, PointerButton::Primary, false),
        ],
    );
    settle(&mut window);
    assert_eq!(image_chooser(&window).0, "Image 2 of 3");
    assert_eq!(tuning(&window).frame, 1);
    let (shown, second) = preview(&window).expect("a preview");
    assert!(second != first, "the second image is shown");
    press(&mut window, "Apply");
    assert!(
        rendered(&doc(&window), shown, 1) == second,
        "the preview showed frame 1 as Apply makes it"
    );
}

#[test]
fn the_source_line_keeps_the_size_whole_with_a_long_file_name() {
    let name = format!("{}.gif", "Wide name of a picture ".repeat(4));
    for size in [vec2(1240.0, 820.0), vec2(880.0, 820.0)] {
        let mut app = App::new();
        app.editor = Editor::blank(16, 8).unwrap();
        let mut window = window_sized(app, size);
        open_on(
            &mut window,
            WorkshopSource::File {
                name: name.clone(),
                frames: three_images(),
            },
        );
        let left = window
            .state()
            .editor
            .overlay_right
            .expect("the left column");
        let (text, rect) = window
            .query_all_by_role(Role::Label)
            .filter_map(|node| Some((node.accesskit_node().value()?, node.rect())))
            .find(|(text, rect)| text.ends_with(" · 40 × 20") && rect.right() <= left)
            .expect("the source line");
        assert!(text.starts_with("Wide name"), "{text:?}");
        assert!(text.contains('…'), "the name is shortened: {text:?}");
        let font = window.ctx.global_style().text_styles[&egui::TextStyle::Body].clone();
        let width = window.ctx.fonts_mut(|fonts| {
            fonts
                .layout_no_wrap(text.clone(), font, egui::Color32::WHITE)
                .size()
                .x
        });
        assert!(rect.width() + 0.5 >= width, "{text:?} cut ({size:?})");
        // The whole line on hovering it.
        label_of(&window, &text).hover();
        window.run_steps(60);
        window.get_by_label_contains(&format!("{name} · 40 × 20"));
    }
}

/// Answers the image dialog with one file, and the clipboard with one image, or with nothing.
#[derive(Default)]
struct Images {
    file: Option<std::path::PathBuf>,
    clipboard: Option<ClipboardImage>,
}

impl Picker for Images {
    fn open_project(&self) -> Option<std::path::PathBuf> {
        None
    }

    fn save_project(&self, _: &str) -> Option<std::path::PathBuf> {
        None
    }

    fn save_png(&self, _: &str) -> Option<std::path::PathBuf> {
        None
    }

    fn pick_image(&self) -> Option<std::path::PathBuf> {
        self.file.clone()
    }

    fn clipboard_image(&self) -> Option<ClipboardImage> {
        self.clipboard.clone()
    }
}

/// Opens the reference panel and presses `entry`.
fn from_the_panel(window: &mut Window, entry: &str) {
    press(window, "Reference image");
    press(window, entry);
}

/// Waits for the image read through a dialog to open the workshop.
fn wait_for_the_workshop(window: &mut Window) {
    settle_after(window, "the workshop", |window| {
        window.state().panels.workshop.is_open
    });
    settle(window);
}

#[test]
fn convert_image_reads_a_file_and_convert_pasted_image_reads_the_clipboard() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("sunset.png");
    std::fs::write(&file, tinted(40, 20, [255, 128, 0]).png()).unwrap();
    let broken = dir.path().join("notes.png");
    std::fs::write(&broken, b"hello").unwrap();
    let pixels = tinted(30, 10, [0, 128, 255]).rgba().to_vec();
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    app.picker = Box::new(Images {
        file: Some(file),
        clipboard: Some(ClipboardImage {
            width: 30,
            height: 10,
            rgba: pixels,
        }),
    });
    let mut window = window_of(app);
    press(&mut window, "Reference image");
    assert!(is_disabled(&window, Role::Button, "Convert reference…"));
    assert!(!is_disabled(&window, Role::Button, "Convert image…"));
    assert!(!is_disabled(&window, Role::Button, "Convert pasted image"));
    press(&mut window, "Convert image…");
    wait_for_the_workshop(&mut window);
    label_of(&window, "sunset.png · 40 × 20");
    let layers = doc(&window).layers().len();
    press(&mut window, "Apply");
    let after = doc(&window);
    assert_eq!(after.layers().len(), layers + 1);
    assert_eq!(after.layers().last().unwrap().name, "sunset");
    assert!(
        after.reference().is_none(),
        "the image is not the reference"
    );

    from_the_panel(&mut window, "Convert pasted image");
    wait_for_the_workshop(&mut window);
    label_of(&window, "Pasted image · 30 × 10");
    press(&mut window, "Apply");
    assert_eq!(doc(&window).layers().last().unwrap().name, "Pasted image");

    // An image that cannot be read says so as an import does, and opens nothing.
    let before = doc(&window);
    window.state_mut().picker = Box::new(Images {
        file: Some(broken.clone()),
        clipboard: None,
    });
    from_the_panel(&mut window, "Convert image…");
    settle_after(&mut window, "the message", |window| {
        !matches!(
            window.state().dialog,
            Some(asciitect_app::dialogs::Dialog::Working(_))
        )
    });
    let message = format!(
        "{}: This file is not a PNG, JPEG or GIF image.",
        broken.display()
    );
    assert!(window.query_by_label(&message).is_some(), "{message}");
    press(&mut window, "OK");
    from_the_panel(&mut window, "Convert pasted image");
    assert!(
        window
            .query_by_label("The clipboard holds no image.")
            .is_some()
    );
    press(&mut window, "OK");
    assert!(!window.state().panels.workshop.is_open);
    assert!(doc(&window) == before, "nothing changed");

    // In a page: the browser's chooser, then a paste.
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    from_the_panel(&mut window, "Convert image…");
    assert_eq!(*browser.requests.borrow(), [FileKind::Image]);
    browser.deliver_file("cat.png", tinted(40, 20, [200, 50, 90]).png().to_vec());
    wait_for_the_workshop(&mut window);
    label_of(&window, "cat.png · 40 × 20");
    press(&mut window, "Cancel");
    from_the_panel(&mut window, "Convert pasted image");
    assert_eq!(browser.pastes.get(), 1);
    assert!(
        window
            .query_by_label("Press Ctrl+V to paste the image.")
            .is_some()
    );
    browser.deliver_file("image.png", tinted(4, 2, [9, 9, 9]).png().to_vec());
    wait_for_the_workshop(&mut window);
    label_of(&window, "Pasted image · 4 × 2");
    press(&mut window, "Cancel");
    // An import asked afterwards lays the image under the drawing, as before.
    from_the_panel(&mut window, "Import image…");
    browser.deliver_file("photo.png", tinted(40, 20, [1, 2, 3]).png().to_vec());
    settle_after(&mut window, "the reference", |window| {
        window.state().editor.session.reference().is_some()
    });
    assert!(!window.state().panels.workshop.is_open);
}

#[test]
fn the_workshop_reopens_with_its_last_settings_locks_seed_and_glyph_choices() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("preferences.txt");
    let mut app = App::new().with_preferences(Preferences::default(), Some(file.clone()));
    app.editor = Editor::new(drawing());
    let mut window = window_of(app);
    open_workshop(&mut window);
    let chosen = Settings {
        method: Method::Edges,
        brightness: 20,
        gamma: 14,
        colours: ColourSource::FromImage(24),
        dither: 30,
        seed: 777,
        ..Settings::default()
    };
    window.state_mut().panels.workshop.set_settings(chosen);
    window.run();
    // Back to the drawing's palette: the count of 24 is kept for From image.
    press(&mut window, "Drawing palette");
    press(&mut window, "Lock IMAGE");
    let mut glyphs = asciitect_convert::GlyphChoices::default();
    glyphs.ban(glyph_id(&window, 'A'));
    glyphs.favour(glyph_id(&window, 'B'));
    let workshop = &mut window.state_mut().panels.workshop;
    workshop.set_glyphs(glyphs.clone());
    workshop.set_rules(vec![Rule {
        from: Shade::flat(0),
        to: Shade::flat(1),
    }]);
    settle(&mut window);
    let left = tuning(&window);
    assert_eq!(left.recipe.settings.colours, ColourSource::Drawing);
    assert_eq!(left.count, 24);
    assert!(left.locks.image);
    press(&mut window, "Cancel");

    open_workshop(&mut window);
    let back = tuning(&window);
    assert_eq!(
        back.recipe.settings, left.recipe.settings,
        "the settings and seed"
    );
    assert_eq!(back.locks, left.locks);
    assert_eq!(back.count, 24);
    assert_eq!(back.recipe.glyphs, glyphs);
    assert!(back.recipe.rules.is_empty(), "the rules are not remembered");
    press(&mut window, "From image");
    assert_eq!(settings(&window).colours, ColourSource::FromImage(24));
    press(&mut window, "Cancel");

    // Written in the preferences, by character, and back at the next launch on another font.
    for _ in 0..90 {
        window.step();
    }
    let stored = preferences::load(&file);
    assert_eq!(stored.convert.banned, ['A']);
    assert_eq!(stored.convert.favourite, ['B']);
    let mut app = App::new().with_preferences(stored, None);
    app.editor = Editor::new(drawing_of(16, 8, tall_font()));
    let mut window = window_of(app);
    open_workshop(&mut window);
    let next = tuning(&window);
    assert_eq!(next.recipe.settings.seed, 777);
    assert_eq!(next.recipe.settings.colours, ColourSource::FromImage(24));
    assert!(next.locks.image);
    let font = &window.state().editor.session.doc().font;
    assert!(next.recipe.glyphs.is_banned(font.by_char('A').unwrap()));
    assert!(next.recipe.glyphs.is_favourite(font.by_char('B').unwrap()));

    // A remembered ramp comes back by character; Blocks without blocks is Shape.
    let remembered = Remembered {
        settings: Settings {
            method: Method::Blocks,
            ..Settings::default()
        },
        ramp: Some(vec![' ', '-']),
        ..Remembered::default()
    };
    let mut window = window_with(drawing_of(16, 8, font_without_blocks()));
    let app = window.state_mut();
    app.panels.workshop.set_pilot(app.pilot);
    app.panels
        .workshop
        .open(&mut app.editor, WorkshopSource::Reference, &remembered);
    settle(&mut window);
    let opened = tuning(&window);
    assert_eq!(opened.recipe.settings.method, Method::Shape);
    let font = &window.state().editor.session.doc().font;
    let ramp: Vec<GlyphId> = [' ', '-'].map(|c| font.by_char(c).unwrap()).to_vec();
    assert_eq!(opened.recipe.ramp, Some(ramp));
}

#[test]
fn a_window_closed_on_the_open_workshop_keeps_what_was_tuned_in_it() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("preferences.txt");
    let mut app = App::new().with_preferences(Preferences::default(), Some(file.clone()));
    app.editor = Editor::new(drawing());
    let mut window = window_of(app);
    open_workshop(&mut window);
    window.state_mut().panels.workshop.set_settings(Settings {
        seed: 4242,
        ..Settings::default()
    });
    // The settings are written once they settle, the workshop still open.
    for _ in 0..90 {
        window.step();
    }
    assert!(window.state().panels.workshop.is_open);
    let text = std::fs::read_to_string(&file).expect("the preferences were written");
    assert!(text.contains("convert-seed 4242\n"), "{text}");
    assert_eq!(preferences::load(&file).convert.settings.seed, 4242);
}

#[test]
fn the_count_of_the_colours_of_every_image_runs_unsaid() {
    let mut window = window_with(Document::new(16, 8, asciitect_io::default_font()).unwrap());
    open_on(
        &mut window,
        WorkshopSource::File {
            name: "dance.gif".into(),
            frames: three_images(),
        },
    );
    // A change, computed a step a frame: the preview is said, then the count is not.
    let workshop = &mut window.state_mut().panels.workshop;
    workshop.set_pilot(Pilot::InFrame { budget: 1 });
    workshop.set_settings(Settings {
        brightness: 30,
        ..Settings::default()
    });
    let (mut said, mut counting) = (false, 0);
    for _ in 0..5000 {
        window.step();
        let progress = label_starting(&window, "Converting… ").is_some();
        if window.state().panels.workshop.is_counting() {
            counting += 1;
            assert!(!progress, "a count is not said");
        } else {
            said |= progress;
        }
        if !window.state().panels.workshop.is_computing() {
            break;
        }
    }
    assert!(said, "the preview's progress is said");
    assert!(counting > 1, "the count ran over several frames");
    window.run();
    assert!(label_starting(&window, "Result: a new layer “dance”, ").is_some());
}

// ----- nothing moves -----

/// The rectangles of every widget of both columns, the bottom of the right one included
/// (Hold to compare, the image chooser, Cancel, Apply), sorted, in hundredths of a point; the
/// crosses of the rules, which come and go with them, left out.
fn column_widgets(window: &Window) -> Vec<(i32, i32, i32, i32)> {
    let editor = &window.state().editor;
    let left = editor.overlay_right.expect("the left column");
    let right = editor.overlay_left.expect("the right column");
    let mut rects = Vec::new();
    for role in [Role::Button, Role::Slider, Role::SpinButton, Role::CheckBox] {
        for node in window.query_all_by_role(role) {
            let rect = node.rect();
            let crossed = node
                .accesskit_node()
                .label()
                .is_some_and(|label| label.starts_with("Remove rule"));
            if (rect.right() <= left || rect.left() >= right) && !crossed {
                rects.push((
                    (rect.left() * 100.0).round() as i32,
                    (rect.top() * 100.0).round() as i32,
                    (rect.width() * 100.0).round() as i32,
                    (rect.height() * 100.0).round() as i32,
                ));
            }
        }
    }
    rects.sort_unstable();
    rects
}

#[test]
fn nothing_moves_in_the_panels_when_a_shade_is_picked_a_method_changes_or_a_computation_runs() {
    // At the smallest window, Cancel and Apply lie whole inside the right column.
    let mut app = App::new();
    app.editor = Editor::new(textured());
    let mut small = window_sized(app, asciitect_app::layout::MIN_WINDOW.into());
    open_workshop(&mut small);
    let screen = small.ctx.content_rect();
    for name in ["Cancel", "Apply"] {
        let rect = workshop_button(&small, name).rect();
        assert!(
            rect.bottom() <= screen.bottom() - 1.0
                && rect.left() >= small.state().editor.overlay_left.unwrap(),
            "{name} at {rect:?} in {screen:?}"
        );
    }

    let mut window = window_with(textured());
    open_workshop(&mut window);
    let before = column_widgets(&window);
    assert!(before.len() > 40, "{before:?}");
    for label in [
        "Cancel",
        "Apply",
        "Hold to compare with the image",
        "Shuffle",
        "Edit…",
        "Shape",
        "Ban glyph",
    ] {
        workshop_button(&window, label);
    }
    image_chooser(&window);
    // The buttons of a row stand at one height.
    for row in [
        &["Shape", "Density", "Edges", "Blocks"][..],
        &["Drawing palette", "From image"],
        &["Cancel", "Apply"],
    ] {
        let tops: Vec<f32> = row
            .iter()
            .map(|name| workshop_button(&window, name).rect().top())
            .collect();
        assert!(
            tops.iter().all(|top| (top - tops[0]).abs() < 0.01),
            "{row:?} at {tops:?}"
        );
    }

    pick_a_glyph(&mut window);
    assert_eq!(column_widgets(&window), before, "after a shade is picked");

    for method in ["Density", "Edges", "Blocks", "Shape"] {
        press(&mut window, method);
        assert_eq!(column_widgets(&window), before, "after {method}");
    }

    // A computation running, a step a frame.
    window
        .state_mut()
        .panels
        .workshop
        .set_pilot(Pilot::InFrame { budget: 1 });
    window.state_mut().panels.workshop.set_settings(Settings {
        contrast: 40,
        ..Settings::default()
    });
    window.step();
    assert!(window.state().panels.workshop.is_computing());
    assert_eq!(column_widgets(&window), before, "while it computes");
    window
        .state_mut()
        .panels
        .workshop
        .set_pilot(Pilot::InFrame { budget: u64::MAX });
    settle(&mut window);
    assert_eq!(column_widgets(&window), before, "once computed");

    pick_a_glyph(&mut window);
    replace_by_the_first_tile(&mut window);
    assert_eq!(rules(&window).len(), 1);
    assert_eq!(column_widgets(&window), before, "after a rule is added");
    press(&mut window, "Remove rule 1");
    assert!(rules(&window).is_empty());
    assert_eq!(column_widgets(&window), before, "after the rule is removed");

    // Apply running, on settings never ranked: the columns are greyed, in their places.
    window
        .state_mut()
        .panels
        .workshop
        .set_pilot(Pilot::InFrame { budget: 1 });
    window.state_mut().panels.workshop.set_settings(Settings {
        contrast: -35,
        ..Settings::default()
    });
    press_once(&mut window, "Apply");
    window.step();
    assert!(
        window.state().panels.workshop.is_computing(),
        "Apply is computing"
    );
    assert!(is_disabled(&window, Role::Button, "Shuffle"), "greyed");
    assert_eq!(column_widgets(&window), before, "while Apply runs");
}

// ----- the final review: one frame previewed, a still picture in every frame -----

/// `doc` with `more` frames of 100 ms added at the end.
fn with_frames(mut doc: Document, more: usize) -> Document {
    for _ in 0..more {
        doc.add_frame(100);
    }
    doc
}

#[test]
fn the_preview_of_a_long_animation_renders_its_one_frame_only() {
    let mut window = window_with(with_frames(drawing(), 299));
    assert_eq!(doc(&window).frames().len(), 300);
    open_workshop(&mut window);
    assert_eq!(
        window.state().panels.workshop.preview_cels(),
        Some(2),
        "the drawing's layer and the new one, of one frame: not 300 frames of them"
    );
    let (shown, image) = preview(&window).expect("a preview");
    press(&mut window, "Apply");
    let after = doc(&window);
    assert_eq!(after.frames().len(), 300);
    assert!(
        rendered(&after, shown, 0) == image,
        "the preview showed frame 0 as Apply makes it"
    );
}

#[test]
fn a_still_picture_fills_every_frame_of_the_drawing_and_one_undo_takes_it_back() {
    let mut window = window_with(with_frames(drawing(), 2));
    window.state_mut().editor.session.set_frame(2);
    window.run();
    let before = doc(&window);
    open_workshop(&mut window);
    let (shown, image) = preview(&window).expect("a preview");
    press(&mut window, "Apply");
    let workshop = &window.state().panels.workshop;
    assert!(!workshop.is_open, "applied: {:?}", workshop.message());
    let after = doc(&window);
    assert_eq!(after.frames().len(), 3, "no frame is added");
    let layer = after.layers().len() - 1;
    let first = after.cel(layer, 0).unwrap();
    assert!(first.cells().iter().any(|cell| !cell.is_empty()));
    for frame in 1..3 {
        assert_eq!(
            after.cel(layer, frame),
            Some(first),
            "the same backdrop in frame {frame}"
        );
    }
    assert!(rendered(&after, shown, 2) == image, "as the preview showed");
    assert_eq!(
        window.state().editor.session.frame(),
        2,
        "the canvas stays on the frame the workshop showed: the one it was on"
    );
    window.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    window.run();
    assert!(doc(&window) == before, "one undo takes it all back");
    assert!(!can_undo(&window));
}

#[test]
fn a_still_picture_is_previewed_on_the_frame_the_session_is_on_and_cancel_leaves_it_there() {
    let mut window = window_with(with_frames(drawing(), 2));
    window.state_mut().editor.session.set_frame(1);
    window.run();
    open_workshop(&mut window);
    assert_eq!(window.state().panels.workshop.shown_frame(), Some(1));
    assert_eq!(
        window.state().editor.session.frame(),
        1,
        "not moved while open"
    );
    let (shown, image) = preview(&window).expect("a preview");
    press(&mut window, "Cancel");
    assert_eq!(
        window.state().editor.session.frame(),
        1,
        "Cancel changes nothing"
    );
    open_workshop(&mut window);
    press(&mut window, "Apply");
    let after = doc(&window);
    assert_eq!(window.state().editor.session.frame(), 1);
    assert!(
        rendered(&after, shown, 1) == image,
        "frame 1 as Apply makes it"
    );
}

/// `count` images of 40 by 20 pixels, each of its own tint, shown 50 ms each.
fn images(count: usize) -> Vec<AnimationFrame> {
    (0..count)
        .map(|i| {
            let level = (i * 255 / count) as u8;
            image_of(&tinted(40, 20, [255 - level, level, 120]), 50)
        })
        .collect()
}

/// Clicks image `image` (from 1) of the `images` of the image chooser, a frame for each of the
/// pointer's events, without waiting for what it computes.
fn choose_image(window: &mut Window, image: usize, images: usize) {
    let rect = image_chooser(window).1;
    // Where egui's slider puts its values: the rail less the radius of its handle at each end.
    let radius = rect.height() / 2.5;
    let (left, right) = (rect.left() + radius, rect.right() - radius);
    let fraction = (image - 1) as f32 / (images - 1) as f32;
    let at = pos2(left + (right - left) * fraction, rect.center().y);
    for event in [
        Event::PointerMoved(at),
        button(at, PointerButton::Primary, true),
        button(at, PointerButton::Primary, false),
    ] {
        window.event(event);
        window.step();
    }
    // The slider lets the pointer go a frame after the release: a click elsewhere lands then.
    window.step();
    window.step();
}

#[test]
fn after_apply_the_canvas_shows_the_image_the_workshop_showed() {
    let mut window = window_with(Document::new(16, 8, asciitect_io::default_font()).unwrap());
    open_on(
        &mut window,
        WorkshopSource::File {
            name: "walk.gif".into(),
            frames: images(20),
        },
    );
    choose_image(&mut window, 7, 20);
    settle(&mut window);
    assert_eq!(image_chooser(&window).0, "Image 7 of 20");
    assert_eq!(tuning(&window).frame, 6);
    let (shown, image) = preview(&window).expect("a preview");
    press(&mut window, "Apply");
    let workshop = &window.state().panels.workshop;
    assert!(!workshop.is_open, "applied: {:?}", workshop.message());
    assert_eq!(
        window.state().editor.session.frame(),
        6,
        "the canvas lands on image 7, as the workshop showed it"
    );
    assert!(
        rendered(&doc(&window), shown, 6) == image,
        "the preview showed frame 6 as Apply makes it"
    );
}

#[test]
fn a_result_stays_on_the_frame_of_its_image_while_another_image_computes() {
    // Frame 2 of the drawing has a cell the picture leaves uncovered: it shows whether a
    // result is laid on frame 0 or on frame 2.
    let mut base = with_frames(
        Document::new(32, 32, asciitect_io::default_font()).unwrap(),
        2,
    );
    base.cel_mut(0, 2).unwrap().set(
        0,
        0,
        Cell {
            ink: None,
            bg: Some(ColorId(5)),
        },
    );
    let mut window = window_with(base);
    open_on(
        &mut window,
        WorkshopSource::File {
            name: "dance.gif".into(),
            frames: three_images(),
        },
    );
    // The drawing's palette: no count of every image runs, which would rank image 3 ahead.
    window.state_mut().panels.workshop.set_settings(Settings {
        colours: ColourSource::Drawing,
        ..Settings::default()
    });
    settle(&mut window);
    let shown_frame = |window: &Window| window.state().panels.workshop.shown_frame();
    let corner = |window: &Window| cell_pixels(&preview_pixels(window), 32, 32, 0, 0);
    assert_eq!(shown_frame(&window), Some(0));
    let on_frame_0 = corner(&window);
    pick_cell(&mut window, 16, 16).expect("a shade is picked");
    let tile = buttons_ending(&window, " · replace")[0].clone();

    // Image 3 is asked for, a step a frame: its result takes many frames.
    window
        .state_mut()
        .panels
        .workshop
        .set_pilot(Pilot::InFrame { budget: 1 });
    choose_image(&mut window, 3, 3);
    assert_eq!(tuning(&window).frame, 2);
    assert!(window.state().panels.workshop.is_computing());
    // A rule selects image 1's result again meanwhile: it stays on frame 0.
    press_once(&mut window, &tile);
    assert_eq!(rules(&window).len(), 1, "the rule is made");
    assert!(window.state().panels.workshop.is_computing());
    assert_eq!(
        shown_frame(&window),
        Some(0),
        "image 1's result, on frame 0"
    );
    assert!(
        corner(&window) == on_frame_0,
        "laid on frame 0, not on frame 2"
    );

    window
        .state_mut()
        .panels
        .workshop
        .set_pilot(Pilot::InFrame { budget: u64::MAX });
    settle(&mut window);
    assert_eq!(
        shown_frame(&window),
        Some(2),
        "image 3's result, on frame 2"
    );
    assert!(corner(&window) != on_frame_0, "frame 2 shows its own cell");
}

#[test]
fn changing_the_colour_source_or_count_forgets_the_shade_picked() {
    let mut window = window_with(textured());
    open_workshop(&mut window);
    let forgotten = |window: &Window, change: &str| {
        let workshop = &window.state().panels.workshop;
        assert_eq!(workshop.picked_shade(), None, "after {change}");
        assert!(workshop.lit_cells().is_empty(), "after {change}");
        assert!(
            buttons_ending(window, " · replace").is_empty(),
            "no tile replaces a shade gone, after {change}"
        );
    };
    pick_a_glyph(&mut window);
    assert!(!buttons_ending(&window, " · replace").is_empty());
    press(&mut window, "Drawing palette");
    forgotten(&window, "Drawing palette");
    pick_a_glyph(&mut window);
    press(&mut window, "From image");
    forgotten(&window, "From image");
    pick_a_glyph(&mut window);
    type_into(&mut window, "Count", "8");
    forgotten(&window, "a count of 8");
    // A setting of the image keeps it.
    pick_a_glyph(&mut window);
    click_slider(&mut window, "Brightness", 0.8);
    assert!(
        picked(&window).is_some(),
        "an image setting keeps the shade"
    );
}

#[test]
fn a_long_file_name_takes_no_more_room_than_its_cut() {
    // 250 characters, and the 64 the drawing keeps: the result line is the same, and so is
    // the zone it is given.
    let long: String = "Wide name of a picture "
        .repeat(11)
        .chars()
        .take(250)
        .collect();
    let cut: String = long.chars().take(64).collect();
    let picture = textured().reference().unwrap().picture.clone();
    let compare_at = |name: &str| {
        let mut app = App::new();
        app.editor = Editor::new(textured());
        let mut window = window_sized(app, vec2(880.0, 820.0));
        open_on(
            &mut window,
            WorkshopSource::File {
                name: format!("{name}.png"),
                frames: vec![image_of(&picture, 100)],
            },
        );
        let result = label_starting(&window, "Result: a new layer “").expect("the result line");
        assert!(
            result.starts_with(&format!("Result: a new layer “{cut}”, ")),
            "{result:?}"
        );
        window
            .get_by_role_and_label(Role::Button, "Hold to compare with the image")
            .rect()
    };
    assert_eq!(compare_at(&long), compare_at(&cut));
}
