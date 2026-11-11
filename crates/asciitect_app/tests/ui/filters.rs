//! The filters: the Filters button of the right column lists them, choosing one opens its panel over
//! the right column, built from its declaration alone; the drawing shows the result at once,
//! Apply writes it in one step, Cancel and Escape leave the drawing as it was.

use crate::common::*;
use asciitect_app::App;
use asciitect_app::colors::swatch_name;
use asciitect_app::editor::Editor;
use asciitect_app::glyphs::glyph_name;
use asciitect_app::shortcuts::Action;
use asciitect_core::effects::{Effect, Param, ParamValue, registry};
use asciitect_core::{Cell, ColorId, Document, Ink};
use asciitect_io::default_font;
use asciitect_text::{EffectText, ErrorText, Phrase, ToolText};
use eframe::egui::accesskit::{Role, Toggled};
use eframe::egui::{self, Color32, Event, Key, Pos2, Rect, Shape, vec2};
use egui_kittest::kittest::{NodeT, Queryable};

/// The id of the panel's area.
fn panel_id() -> egui::Id {
    egui::Id::new("filters")
}

/// Where the panel lies, frame included, once drawn.
fn panel_rect(window: &Window) -> Option<Rect> {
    window.ctx.memory(|memory| memory.area_rect(panel_id()))
}

/// The cell holding `ch` in colour `fg` on the background `bg`.
fn cell(doc: &Document, ch: char, fg: u32, bg: Option<u32>) -> Cell {
    Cell {
        ink: Some(Ink {
            glyph: doc.font.by_char(ch).unwrap(),
            fg: ColorId(fg),
        }),
        bg: bg.map(ColorId),
    }
}

/// A 16 x 8 drawing whose cells (1, 1) and (2, 1) hold a `#` in colour 1 on the background 1,
/// in `frames` frames.
fn hashes(frames: usize) -> Document {
    let mut doc = Document::new(16, 8, default_font()).unwrap();
    for _ in 1..frames {
        doc.add_frame(100);
    }
    let hash = cell(&doc, '#', 1, Some(1));
    for frame in 0..frames {
        for x in [1, 2] {
            doc.cel_mut(0, frame).unwrap().set(x, 1, hash);
        }
    }
    doc
}

/// The window on `hashes(frames)`.
fn window_with_hashes(frames: usize) -> Window {
    window_on(hashes(frames))
}

/// The window on `doc`.
fn window_on(doc: Document) -> Window {
    let mut app = App::new();
    app.editor = Editor::new(doc);
    window_of(app)
}

/// Opens the list of the Filters button, then the filter called `name`.
fn open_filter(window: &mut Window, name: &str) {
    window
        .get_by_role_and_label(Role::Button, &EffectText::Filters.show())
        .click();
    window.run();
    window.get_by_role_and_label(Role::Button, name).click();
    window.run();
}

/// The widgets of the panel that are called `label`.
fn in_panel<'a>(window: &'a Window, label: &'a str) -> Vec<egui_kittest::Node<'a>> {
    let panel = panel_rect(window).expect("the panel is drawn").expand(0.5);
    window
        .query_all_by_label(label)
        .filter(|node| panel.contains_rect(node.rect()))
        .collect()
}

/// The one widget of the panel called `label`: the field rather than the name written above it,
/// when there are both.
fn panel_widget<'a>(window: &'a Window, label: &'a str) -> egui_kittest::Node<'a> {
    let mut found = in_panel(window, label);
    if found.len() > 1 {
        found.retain(|node| node.accesskit_node().role() != Role::Label);
    }
    assert_eq!(found.len(), 1, "{} widgets called {label}", found.len());
    found.remove(0)
}

/// Clicks the one widget of the panel called `label`.
fn press_in_panel(window: &mut Window, label: &str) {
    panel_widget(window, label).click();
    window.run();
}

/// Opens the picker of the setting called `setting` and clicks its entry called `entry`: the
/// popup lies under the button, so the entry is the one at its right or below it.
fn pick(window: &mut Window, setting: &str, entry: &str) {
    let button = panel_widget(window, setting).rect();
    press_in_panel(window, setting);
    let found: Vec<_> = window
        .query_all_by_label(entry)
        .filter(|node| node.rect().top() >= button.bottom() - 0.5)
        .filter(|node| node.rect().left() >= button.left() - 200.0)
        .collect();
    assert_eq!(found.len(), 1, "{} entries {entry}", found.len());
    found[0].click();
    window.run();
}

/// The settings of the open filter.
fn settings(window: &Window) -> Vec<ParamValue> {
    window
        .state()
        .editor
        .session
        .filter_settings()
        .expect("a filter is open")
        .values()
        .to_vec()
}

/// The filled rectangles the last frame drew, with their fill.
fn filled_rects(window: &Window) -> Vec<(Rect, Color32)> {
    fn collect(shape: &Shape, found: &mut Vec<(Rect, Color32)>) {
        match shape {
            Shape::Rect(rect) if rect.fill.a() > 0 => found.push((rect.rect, rect.fill)),
            Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, found)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for clipped in &window.output().shapes {
        collect(&clipped.shape, &mut found);
    }
    found
}

/// Whether the last frame filled cell (`x`, `y`) with palette colour `id`.
fn cell_filled_with(window: &Window, x: i32, y: i32, id: u32) -> bool {
    let rgb = window
        .state()
        .editor
        .session
        .doc()
        .palette
        .get(ColorId(id))
        .unwrap();
    let wanted = Color32::from_rgb(rgb.r, rgb.g, rgb.b);
    let place = cell_rect(window, x, y);
    filled_rects(window).iter().any(|(rect, fill)| {
        *fill == wanted
            && (rect.min - place.min).length() < 0.5
            && (rect.max - place.max).length() < 0.5
    })
}

/// The background of cell (`x`, `y`) of the first layer and frame.
fn bg_at(window: &Window, x: i32, y: i32) -> Option<ColorId> {
    window
        .state()
        .editor
        .session
        .doc()
        .cel(0, 0)
        .unwrap()
        .get(x, y)?
        .bg
}

#[test]
fn the_filters_button_lists_the_four_filters_and_one_opens_its_panel() {
    let mut window = window();
    assert!(panel_rect(&window).is_none());
    window
        .get_by_role_and_label(Role::Button, &EffectText::Filters.show())
        .click();
    window.run();
    for decl in registry().iter().filter(|decl| !decl.effect.moves()) {
        assert!(
            window
                .query_by_role_and_label(Role::Button, &decl.name.to_string())
                .is_some(),
            "{} is listed",
            decl.name
        );
    }
    window.get_by_role_and_label(Role::Button, "Levels").click();
    window.run();
    assert_eq!(window.state().editor.session.filter(), Some(Effect::Levels));
    assert!(panel_rect(&window).is_some());
    // The list closed with the choice.
    assert!(
        window
            .query_by_role_and_label(Role::Button, "Replace glyph")
            .is_none()
    );
}

#[test]
fn filters_do_not_list_the_motion_effects() {
    let mut window = window();
    window
        .get_by_role_and_label(Role::Button, &EffectText::Filters.show())
        .click();
    window.run();
    for decl in registry() {
        let listed = window
            .query_by_role_and_label(Role::Button, &decl.name.to_string())
            .is_some();
        assert_eq!(listed, !decl.effect.moves(), "{}", decl.name);
    }
}

/// In the smallest window as in the usual one, the button ends the row of the tabs of the right
/// column, as tall as they are: the row keeps its height, so nothing under it moves.
#[test]
fn the_filters_button_ends_the_header_of_the_layer_section() {
    for size in [
        USUAL_SIZE,
        vec2(
            asciitect_app::layout::MIN_WINDOW[0],
            asciitect_app::layout::MIN_WINDOW[1],
        ),
    ] {
        let window = window_at(size);
        let button = window
            .get_by_role_and_label(Role::Button, &EffectText::Filters.show())
            .rect();
        // After the tabs Layer and Effects, on their line.
        let effects = window
            .get_by_label(&EffectText::EffectsTab { count: 0 }.show())
            .rect();
        assert!(
            button.left() > effects.right(),
            "{size:?}: {button:?} {effects:?}"
        );
        assert!(
            (button.center().y - effects.center().y).abs() <= 1.0,
            "{size:?}: {button:?} {effects:?}"
        );
        assert!(button.right() <= size.x, "{size:?}");
    }
}

#[test]
fn every_filter_has_one_field_per_declared_setting() {
    for decl in registry().iter().filter(|decl| !decl.effect.moves()) {
        let mut window = window();
        open_filter(&mut window, &decl.name.to_string());
        assert_eq!(window.state().editor.session.filter(), Some(decl.effect));
        for param in decl.params {
            let name = param.key().to_string();
            assert!(
                !in_panel(&window, &name).is_empty(),
                "{}: {name}",
                decl.name
            );
            if let Param::Choice { options, .. } = param {
                for option in *options {
                    let option = option.to_string();
                    assert_eq!(
                        in_panel(&window, &option).len(),
                        1,
                        "{}: {option}",
                        decl.name
                    );
                }
            }
        }
        for label in ["Apply", "Cancel", &ToolText::FillAllFrames.show()] {
            assert_eq!(in_panel(&window, label).len(), 1, "{}: {label}", decl.name);
        }
    }
}

#[test]
fn the_fields_change_the_settings_of_the_filter() {
    let mut window = window();
    open_filter(&mut window, "Hue / Saturation");
    assert_eq!(
        settings(&window),
        [
            ParamValue::Number(0),
            ParamValue::Number(0),
            ParamValue::Number(0),
            ParamValue::Choice(2)
        ]
    );
    press_in_panel(&mut window, &EffectText::Background.show());
    assert_eq!(settings(&window)[3], ParamValue::Choice(1));
    let hue_name = ToolText::Hue.show();
    let hue = panel_widget(&window, &hue_name);
    assert_eq!(hue.accesskit_node().role(), Role::Slider);
    hue.focus();
    window.run();
    window.key_press(Key::ArrowRight);
    window.run();
    assert_eq!(settings(&window)[0], ParamValue::Number(1));
}

#[test]
fn the_drawing_shows_the_filter_at_once_and_apply_writes_it_in_one_step() {
    let mut window = window_with_hashes(1);
    open_filter(&mut window, "Replace color");
    pick(&mut window, "From", &swatch_name(ColorId(1)));
    pick(&mut window, "To", &swatch_name(ColorId(2)));
    assert_eq!(settings(&window)[0], ParamValue::Color(ColorId(1)));
    assert_eq!(settings(&window)[1], ParamValue::Color(ColorId(2)));
    send(&mut window, [Event::PointerGone]);
    assert!(cell_filled_with(&window, 1, 1, 2), "the preview shows");
    assert!(
        !cell_filled_with(&window, 3, 1, 2),
        "only where the filter writes"
    );
    assert_eq!(
        bg_at(&window, 1, 1),
        Some(ColorId(1)),
        "nothing written yet"
    );
    assert!(!window.state().editor.session.can_undo());
    press_in_panel(&mut window, "Apply");
    assert!(panel_rect(&window).is_none() || window.state().editor.session.filter().is_none());
    assert_eq!(window.state().editor.session.filter(), None);
    assert_eq!(bg_at(&window, 1, 1), Some(ColorId(2)));
    assert_eq!(bg_at(&window, 2, 1), Some(ColorId(2)));
    window.state_mut().perform(Action::Undo);
    window.run();
    assert_eq!(bg_at(&window, 1, 1), Some(ColorId(1)));
    assert_eq!(bg_at(&window, 2, 1), Some(ColorId(1)));
    assert!(!window.state().editor.session.can_undo(), "one step");
}

#[test]
fn cancel_and_escape_leave_the_drawing_and_its_history_as_they_were() {
    for close in ["Cancel", "Escape"] {
        let mut window = window_with_hashes(1);
        open_filter(&mut window, "Replace color");
        pick(&mut window, "From", &swatch_name(ColorId(1)));
        pick(&mut window, "To", &swatch_name(ColorId(2)));
        if close == "Cancel" {
            press_in_panel(&mut window, "Cancel");
        } else {
            window.key_press(Key::Escape);
            window.run();
        }
        let session = &window.state().editor.session;
        assert_eq!(session.filter(), None, "{close}");
        assert!(!session.can_undo(), "{close}");
        assert_eq!(bg_at(&window, 1, 1), Some(ColorId(1)), "{close}");
        assert!(
            !cell_filled_with(&window, 1, 1, 2),
            "{close}: no preview left"
        );
    }
}

#[test]
fn replace_glyph_takes_its_glyphs_from_the_sheet_of_the_font_and_reaches_every_frame() {
    let mut window = window_with_hashes(2);
    let font = window.state().editor.session.doc().font.clone();
    let name = |ch| glyph_name(font.get(font.by_char(ch).unwrap()).unwrap());
    open_filter(&mut window, "Replace glyph");
    assert_eq!(
        panel_widget(&window, &EffectText::OnFrame.show())
            .accesskit_node()
            .role(),
        Role::Label
    );
    pick(&mut window, "From", &name('#'));
    pick(&mut window, "To", &name('@'));
    assert_eq!(
        settings(&window),
        [
            ParamValue::Glyph(font.by_char('#')),
            ParamValue::Glyph(font.by_char('@'))
        ]
    );
    let all_frames = ToolText::FillAllFrames.show();
    press_in_panel(&mut window, &all_frames);
    assert!(window.state().editor.session.filter_all_frames());
    assert_eq!(
        panel_widget(&window, &all_frames)
            .accesskit_node()
            .toggled(),
        Some(Toggled::True)
    );
    assert_eq!(in_panel(&window, &EffectText::OnLayer.show()).len(), 1);
    press_in_panel(&mut window, "Apply");
    let doc = window.state().editor.session.doc();
    for frame in 0..2 {
        let grid = doc.cel(0, frame).unwrap();
        for x in [1, 2] {
            let ink = grid.get(x, 1).unwrap().ink.unwrap();
            assert_eq!(doc.font.get(ink.glyph).unwrap().ch(), Some('@'), "{frame}");
        }
    }
}

#[test]
fn the_scope_names_the_selection_when_there_is_one() {
    let mut window = window_with_hashes(2);
    window.state_mut().editor.session.select_all();
    window.run();
    open_filter(&mut window, "Levels");
    assert_eq!(in_panel(&window, &EffectText::OnSelection.show()).len(), 1);
    press_in_panel(&mut window, &ToolText::FillAllFrames.show());
    assert_eq!(
        in_panel(&window, &EffectText::OnSelectionEveryFrame.show()).len(),
        1
    );
}

#[test]
fn on_a_locked_layer_apply_is_greyed_and_says_why() {
    let mut doc = hashes(1);
    doc.layer_mut(0).unwrap().locked = true;
    let mut window = window_on(doc);
    open_filter(&mut window, "Replace color");
    let apply = panel_widget(&window, "Apply");
    assert!(apply.accesskit_node().is_disabled());
    apply.hover();
    window.run_steps(60);
    let reason = ErrorText::FilterLayerLocked.to_string();
    assert!(
        window.query_by_label_contains(&reason).is_some(),
        "the tooltip says {reason}"
    );
}

#[test]
fn the_whole_panel_fits_the_smallest_window_over_the_right_column() {
    let size = vec2(
        asciitect_app::layout::MIN_WINDOW[0],
        asciitect_app::layout::MIN_WINDOW[1],
    );
    for decl in registry().iter().filter(|decl| !decl.effect.moves()) {
        let mut app = App::new();
        app.editor = Editor::blank(16, 8).unwrap();
        let mut window = window_sized(app, size);
        let canvas = window.get_by_label("Canvas").rect();
        let name = decl.name.to_string();
        open_filter(&mut window, &name);
        let screen = Rect::from_min_size(Pos2::ZERO, size);
        let panel = panel_rect(&window).expect("the panel is drawn");
        assert!(screen.contains_rect(panel), "{name}: {panel:?}");
        assert!(
            panel.left() >= canvas.right() - 0.5,
            "{name}: the drawing stays in sight"
        );
        for param in decl.params {
            for node in in_panel(&window, &param.key().to_string()) {
                assert!(screen.contains_rect(node.rect()), "{name}: {}", param.key());
            }
        }
        for label in ["Apply", "Cancel"] {
            assert!(
                screen.contains_rect(panel_widget(&window, label).rect()),
                "{name}: {label}"
            );
        }
        assert_eq!(window.get_by_label("Canvas").rect(), canvas, "{name}");
    }
}
