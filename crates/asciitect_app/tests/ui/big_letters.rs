//! Big letters and big pixels, the variants of the Text button: a click on the drawing opens a
//! panel over the right column, what is typed there shows on the drawing at once, Place makes
//! it a paste to set down, and Escape or Cancel leave the drawing as it was.

use crate::common::*;
use asciitect_app::App;
use asciitect_app::editor::Editor;
use asciitect_app::shortcuts::Action;
use asciitect_core::{Document, Font, TextShape, Tool};
use asciitect_io::figlet;
use eframe::egui::accesskit::{Role, Toggled};
use eframe::egui::{Event, Key, vec2};
use egui_kittest::kittest::{By, NodeT, Queryable};

/// The window on a blank 40 x 12 drawing, room enough for a word in big letters.
fn wide_window() -> Window {
    let mut app = App::new();
    app.editor = Editor::blank(40, 12).unwrap();
    window_of(app)
}

/// The window on a blank 40 x 12 drawing in `font`.
fn window_in_font(font: Font) -> Window {
    let mut app = App::new();
    app.editor = Editor::new(Document::new(40, 12, font).unwrap());
    window_of(app)
}

/// Whether the panel of big letters is open: its Place button is there.
fn panel_open(window: &Window) -> bool {
    window
        .query_by_role_and_label(Role::Button, "Place")
        .is_some()
}

/// The Cancel button of the panel: the strip over the canvas has one of its own, live while the
/// letters float.
fn panel_cancel(window: &Window) -> egui_kittest::Node<'_> {
    let place = window.get_by_role_and_label(Role::Button, "Place").rect();
    window
        .query_all_by_role_and_label(Role::Button, "Cancel")
        .find(|node| (node.rect().center().y - place.center().y).abs() < 1.0)
        .expect("the panel's Cancel")
}

/// The field of the panel where the text is typed.
fn field(window: &Window) -> eframe::egui::Rect {
    window
        .get_by_role_and_label(Role::MultilineTextInput, "Text to write big")
        .rect()
}

/// Types `text` into the field of the panel, which has the keyboard from the start.
fn type_text(window: &mut Window, text: &str) {
    send(window, [Event::Text(text.into())]);
}

/// The character the floating letters show in cell (`x`, `y`), or the drawing's there.
fn shown_at(window: &Window, x: i32, y: i32) -> Option<char> {
    let session = &window.state().editor.session;
    let cell = session
        .selection_preview_at(x, y)
        .or_else(|| session.doc().cel(0, 0).unwrap().get(x, y))?;
    session.doc().font.get(cell.ink?.glyph)?.ch()
}

/// The lines the drawing shows from (`x`, `y`), `w` by `h` cells, with the floating letters,
/// trailing spaces trimmed.
fn shown_lines(window: &Window, at: (i32, i32), w: i32, h: i32) -> Vec<String> {
    (0..h)
        .map(|dy| {
            (0..w)
                .map(|dx| shown_at(window, at.0 + dx, at.1 + dy).unwrap_or(' '))
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect()
}

/// The lines of the drawing itself from (`x`, `y`), as `shown_lines` reads them.
fn drawn_lines(window: &Window, at: (i32, i32), w: i32, h: i32) -> Vec<String> {
    (0..h)
        .map(|dy| {
            (0..w)
                .map(|dx| char_at(window, at.0 + dx, at.1 + dy).unwrap_or(' '))
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect()
}

/// `text` in the bundled FIGlet font called `name`, as the panel lays it out, trailing spaces
/// trimmed.
fn figlet_lines(name: &str, text: &str) -> Vec<String> {
    let font = figlet::bundled()
        .iter()
        .find(|bundled| bundled.name == name)
        .unwrap()
        .font();
    figlet::render(&font, text)
        .into_iter()
        .map(|line| line.trim_end().to_owned())
        .collect()
}

/// Chooses big letters with J and clicks cell (`x`, `y`).
fn open_at(window: &mut Window, x: i32, y: i32) {
    window.key_press(Key::J);
    window.run();
    click(window, x, y);
}

#[test]
fn j_chooses_big_letters_and_the_text_button_offers_the_three_variants() {
    let mut window = wide_window();
    window.key_press(Key::J);
    window.run();
    let session = &window.state().editor.session;
    assert_eq!(session.tool, Tool::Text);
    assert_eq!(session.text_shape(), TextShape::Big);
    let button = window
        .get_by_role_and_label(Role::Button, "Big letters")
        .rect();
    window
        .get_by_role_and_label(Role::Button, "Big letters")
        .click();
    window.run();
    for name in ["Text", "Big letters", "Big pixels"] {
        assert!(
            window
                .query_all(By::new().role(Role::Button))
                .filter(|node| node.accesskit_node().label().is_some_and(|l| l == name))
                .any(|node| node.rect().left() >= button.right()),
            "no row for {name}"
        );
    }
    // T, the lead key of the group in use, steps to the next variant.
    window.key_press(Key::T);
    window.run();
    assert_eq!(
        window.state().editor.session.text_shape(),
        TextShape::Pixels
    );
    window.key_press(Key::T);
    window.run();
    assert_eq!(
        window.state().editor.session.text_shape(),
        TextShape::Cells,
        "the loop returns"
    );
}

#[test]
fn typing_shows_the_letters_on_the_drawing_at_once_without_writing_them() {
    let mut window = wide_window();
    let state = window.state().editor.session.state_id();
    open_at(&mut window, 2, 1);
    assert!(panel_open(&window));
    field(&window);
    type_text(&mut window, "Hi");
    let expected = figlet_lines("Standard", "Hi");
    let (w, h) = (20, expected.len() as i32);
    assert_eq!(shown_lines(&window, (2, 1), w, h), expected);
    assert_eq!(
        painted(&window),
        0,
        "nothing is written while the letters float"
    );
    assert_eq!(window.state().editor.session.state_id(), state);
    // Another font shows at once too.
    window
        .get_by_role_and_label(Role::Button, "Slant")
        .scroll_to_me();
    window.run();
    window.get_by_role_and_label(Role::Button, "Slant").click();
    window.run();
    let slant = figlet_lines("Slant", "Hi");
    assert_eq!(shown_lines(&window, (2, 1), w, slant.len() as i32), slant);
}

#[test]
fn place_makes_a_paste_that_enter_sets_down_in_one_step() {
    let mut window = wide_window();
    open_at(&mut window, 1, 1);
    type_text(&mut window, "Hi");
    window.get_by_role_and_label(Role::Button, "Place").click();
    window.run();
    assert!(!panel_open(&window));
    let session = &window.state().editor.session;
    assert_eq!(session.tool, Tool::Select, "the letters move as a paste");
    assert!(session.has_floating_selection());
    window.key_press(Key::Enter);
    window.run();
    let expected = figlet_lines("Standard", "Hi");
    assert_eq!(
        drawn_lines(&window, (1, 1), 20, expected.len() as i32),
        expected
    );
    window.state_mut().perform(Action::Undo);
    window.run();
    assert_eq!(painted(&window), 0, "one undo step");
}

#[test]
fn escape_or_cancel_leave_the_drawing_and_its_history_as_they_were() {
    let mut window = wide_window();
    for close in ["Escape", "Cancel"] {
        let state = window.state().editor.session.state_id();
        open_at(&mut window, 1, 1);
        type_text(&mut window, "Hi");
        assert!(window.state().editor.session.has_floating_selection());
        if close == "Escape" {
            window.key_press(Key::Escape);
            window.run();
        } else {
            panel_cancel(&window).click();
            window.run();
        }
        assert!(!panel_open(&window), "{close}");
        let session = &window.state().editor.session;
        assert!(!session.has_floating_selection(), "{close}");
        assert_eq!(session.big_text_at(), None, "{close}");
        assert_eq!(session.state_id(), state, "{close}");
        assert!(!session.can_undo(), "{close}");
        assert_eq!(painted(&window), 0, "{close}");
        assert_eq!(session.tool, Tool::Text, "{close}");
    }
}

#[test]
fn the_list_names_every_font_with_a_sample_and_marks_the_one_chosen() {
    let mut window = wide_window();
    open_at(&mut window, 1, 1);
    let names: Vec<&str> = figlet::bundled().iter().map(|font| font.name).collect();
    assert_eq!(names.len(), 18);
    for name in &names {
        let row = window.get_by_role_and_label(Role::Button, name);
        let chosen = if *name == "Standard" {
            Toggled::True
        } else {
            Toggled::False
        };
        assert_eq!(row.accesskit_node().toggled(), Some(chosen), "{name}");
        // The sample is painted under the name: a row is far taller than a line of text.
        assert!(row.rect().height() >= 40.0, "{name}: {:?}", row.rect());
    }
}

#[test]
fn enter_outside_the_field_places_the_letters() {
    let mut window = wide_window();
    open_at(&mut window, 1, 1);
    type_text(&mut window, "Hi");
    // Enter in the field starts a new line.
    window.key_press(Key::Enter);
    window.run();
    assert!(panel_open(&window));
    type_text(&mut window, "A");
    let both = figlet_lines("Standard", "Hi\nA");
    assert_eq!(shown_lines(&window, (1, 1), 20, both.len() as i32), both);
    // Out of the field, Enter places them.
    window.get_by_role_and_label(Role::Button, "Big").click();
    window.run();
    window.key_press(Key::Enter);
    window.run();
    assert!(!panel_open(&window));
    assert!(window.state().editor.session.has_floating_selection());
}

#[test]
fn big_pixels_light_the_full_block_or_the_hash_when_the_font_lacks_it() {
    let mut window = wide_window();
    window.state_mut().perform(Action::BigPixels);
    window.run();
    click(&mut window, 0, 0);
    let ink = window.get_by_role_and_label(Role::TextInput, "Pixel character");
    assert_eq!(ink.accesskit_node().value().as_deref(), Some("█"));
    type_text(&mut window, "I");
    let session = &window.state().editor.session;
    let expected = session.big_pixel_lines("I");
    assert!(expected.iter().any(|line| line.contains('█')));
    let lines: Vec<String> = expected
        .iter()
        .map(|line| line.trim_end().to_owned())
        .collect();
    assert_eq!(shown_lines(&window, (0, 0), 8, 8), lines);

    // A font without the full block lights the hash.
    let mut font = Font::new(8, 8).unwrap();
    font.push(Some('#'), vec![true; 64]).unwrap();
    font.push(Some('I'), vec![true; 64]).unwrap();
    let mut window = window_in_font(font);
    window.state_mut().perform(Action::BigPixels);
    window.run();
    click(&mut window, 0, 0);
    let ink = window.get_by_role_and_label(Role::TextInput, "Pixel character");
    assert_eq!(ink.accesskit_node().value().as_deref(), Some("#"));
    type_text(&mut window, "I");
    assert_eq!(shown_at(&window, 0, 0), Some('#'));
}

#[test]
fn the_whole_panel_fits_the_smallest_window_over_the_right_column() {
    let size = vec2(
        asciitect_app::layout::MIN_WINDOW[0],
        asciitect_app::layout::MIN_WINDOW[1],
    );
    for action in [Action::BigLetters, Action::BigPixels] {
        let mut app = App::new();
        app.editor = Editor::blank(16, 8).unwrap();
        let mut window = window_sized(app, size);
        window.state_mut().perform(action);
        window.run();
        let canvas = window.get_by_label("Canvas").rect();
        click(&mut window, 1, 1);
        let screen = eframe::egui::Rect::from_min_size(eframe::egui::Pos2::ZERO, size);
        let panel = window
            .ctx
            .memory(|memory| memory.area_rect(eframe::egui::Id::new("big-text")))
            .expect("the panel is drawn");
        assert!(screen.contains_rect(panel), "{action:?}: {panel:?}");
        assert!(
            panel.left() >= canvas.right() - 0.5,
            "the drawing stays in sight"
        );
        for label in ["Place", "Cancel"] {
            let button = window
                .query_all_by_role_and_label(Role::Button, label)
                .map(|node| node.rect())
                .find(|rect| panel.contains_rect(*rect))
                .unwrap_or_else(|| panic!("{action:?}: no {label} in the panel"));
            assert!(screen.contains_rect(button), "{action:?}: {label}");
        }
        assert!(panel.contains_rect(field(&window)), "{action:?}");
        assert_eq!(window.get_by_label("Canvas").rect(), canvas, "{action:?}");
    }
}
