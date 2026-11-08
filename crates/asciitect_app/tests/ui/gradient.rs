//! The Gradient tool in the window: its button after Fill and the key D, the Brush group of the
//! tool options while it is about the gradient (the shape, the dither, the ramp field and Reset,
//! and the ramp drawn with the drawing's font, the characters it lacks struck through), the Fill
//! group lit for it with All frames greyed, and a gradient dragged on the canvas.

use crate::common::*;
use asciitect_app::shortcuts::Action;
use asciitect_core::density::DEFAULT_RAMP;
use asciitect_core::{GradientShape, Tool};
use asciitect_text::{Phrase, ToolText};
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, PointerButton, Pos2, Rect, Shape, TextureId, vec2};
use egui_kittest::Node;
use egui_kittest::kittest::{By, NodeT, Queryable};

fn session(window: &Window) -> &asciitect_core::Session {
    &window.state().editor.session
}

fn text(key: ToolText) -> String {
    key.show().into_owned()
}

fn press(window: &mut Window, key: Key) {
    window.key_press(key);
    window.run();
}

/// Chooses the Gradient tool and opens the menu of its group.
fn open_menu(window: &mut Window) {
    window.state_mut().perform(Action::Gradient);
    window.run();
    gradient_button(window).click();
    window.run();
    assert!(menu_open(window), "the menu opens");
}

/// Whether the menu of the Gradient group shows: its ramp field is there.
fn menu_open(window: &Window) -> bool {
    window
        .query_by_role_and_label(Role::TextInput, &text(ToolText::GradientRampField))
        .is_some()
}

/// The ramp the menu draws, named by its characters from light to full.
fn drawn_ramp(window: &Window) -> Node<'_> {
    window
        .query_all(By::new())
        .find(|node| {
            node.accesskit_node()
                .label()
                .is_some_and(|label| label.starts_with("Ramp, light to full: "))
        })
        .expect("the drawn ramp")
}

/// Types `typed` in the ramp field, in place of what it holds.
fn type_ramp(window: &mut Window, typed: &str) {
    window
        .get_by_role_and_label(Role::TextInput, &text(ToolText::GradientRampField))
        .focus();
    window.run();
    window.key_press_modifiers(eframe::egui::Modifiers::COMMAND, Key::A);
    window.run();
    window.event(Event::Text(typed.to_owned()));
    window.run();
}

/// Whether a tooltip with `words` shows once the pointer, moved to `at`, has rested there.
fn tooltip_shows(window: &mut Window, at: Pos2, words: &str) -> bool {
    send(
        window,
        [
            Event::PointerMoved(at + vec2(1.0, 0.0)),
            Event::PointerMoved(at),
        ],
    );
    // The tooltip waits for the pointer to rest.
    window.run_steps(60);
    window.query_all(By::new()).any(|node| {
        node.accesskit_node().role() == Role::Label
            && node
                .accesskit_node()
                .value()
                .is_some_and(|value| value.contains(words))
    })
}

/// The glyph images the last frame drew inside `area`.
fn glyphs_in(window: &Window, area: Rect) -> Vec<Rect> {
    fn collect(shape: &Shape, found: &mut Vec<Rect>) {
        match shape {
            Shape::Mesh(mesh) if mesh.texture_id != TextureId::default() => {
                found.push(mesh.calc_bounds());
            }
            Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, found)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for clipped in &window.output().shapes {
        collect(&clipped.shape, &mut found);
    }
    found.retain(|rect| area.expand(0.5).contains_rect(*rect));
    found
}

/// The horizontal lines the last frame drew inside `area`.
fn horizontal_lines_in(window: &Window, area: Rect) -> usize {
    fn collect(shape: &Shape, area: Rect, found: &mut usize) {
        match shape {
            Shape::LineSegment {
                points: [from, to], ..
            } if from.y == to.y && area.contains(*from) && area.contains(*to) => *found += 1,
            Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, area, found)),
            _ => {}
        }
    }
    let mut found = 0;
    for clipped in &window.output().shapes {
        collect(&clipped.shape, area.expand(0.5), &mut found);
    }
    found
}

#[test]
fn the_gradient_button_stands_after_fill_and_d_chooses_it() {
    let mut window = window();
    let fill = tool_button(&window, Action::Fill).rect();
    let gradient = tool_button(&window, Action::Gradient).rect();
    let picker = tool_button(&window, Action::Picker).rect();
    assert!(fill.bottom() <= gradient.top() && gradient.bottom() <= picker.top());
    assert_eq!(
        Action::Gradient.tip(),
        "Gradient: paints a ramp of glyphs (D)"
    );
    press(&mut window, Key::D);
    assert_eq!(session(&window).tool, Tool::Gradient);
    press(&mut window, Key::B);
    tool_button(&window, Action::Gradient).click();
    window.run();
    assert_eq!(session(&window).tool, Tool::Gradient);
    // Like Fill, it can be the right-click tool.
    tool_button(&window, Action::Gradient).click_secondary();
    window.run();
    assert_eq!(session(&window).right_tool(), Tool::Gradient);
}

/// The label of the Brush button.
fn brush_name(window: &Window) -> String {
    brush_button(window)
        .accesskit_node()
        .label()
        .unwrap()
        .to_string()
}

#[test]
fn the_brush_group_is_about_the_gradient_when_it_leads_and_keeps_its_place() {
    let mut window = window();
    let place = brush_button(&window).rect();
    assert!(brush_name(&window).starts_with("Brush: "));
    window.state_mut().perform(Action::Gradient);
    window.run();
    let button = gradient_button(&window);
    assert!(!button.accesskit_node().is_disabled());
    assert_eq!(button.rect(), place, "in the place of the Brush button");
    // A pencil on the left leads over a gradient on the right.
    window.state_mut().perform(Action::Pencil);
    assert!(
        window
            .state_mut()
            .editor
            .session
            .set_right_tool(Tool::Gradient)
    );
    window.run();
    assert!(brush_name(&window).starts_with("Brush: "));
    // A left tool with neither tip, thickness nor ramp: the right one decides.
    window.state_mut().perform(Action::Picker);
    window.run();
    assert!(brush_name(&window).starts_with("Gradient: "));
    // The size keys change nothing of the gradient.
    window.key_press(Key::CloseBracket);
    window.run();
    assert_eq!(session(&window).tip(Tool::Pencil).unwrap().size, 1);
    // Greyed, the group says Gradient has a ramp to set.
    assert!(
        window
            .state_mut()
            .editor
            .session
            .set_right_tool(Tool::Eraser)
    );
    window.state_mut().perform(Action::Fill);
    assert!(
        window
            .state_mut()
            .editor
            .session
            .set_right_tool(Tool::Picker)
    );
    window.run();
    let at = brush_button(&window).rect().center();
    assert!(tooltip_shows(
        &mut window,
        at,
        "or Gradient to set its ramp"
    ));
}

#[test]
fn the_menu_sets_the_shape_the_dither_and_the_ramp_and_reset_brings_the_default_back() {
    let mut window = window();
    window.state_mut().perform(Action::Gradient);
    window.run();
    assert_eq!(
        gradient_button(&window).accesskit_node().label().unwrap(),
        text(ToolText::GradientNamed {
            shape: text(ToolText::GradientLinear)
        })
    );
    open_menu(&mut window);
    window
        .get_by_role_and_label(Role::Button, &text(ToolText::GradientRadial))
        .click();
    window.run();
    assert_eq!(session(&window).gradient_shape(), GradientShape::Radial);
    assert_eq!(
        gradient_button(&window).accesskit_node().label().unwrap(),
        text(ToolText::GradientNamed {
            shape: text(ToolText::GradientRadial)
        })
    );
    // The menu stays open for the other settings.
    assert!(menu_open(&window));
    assert_eq!(session(&window).gradient_dither(), 100);
    assert!(
        window
            .query_by_role_and_label(Role::SpinButton, &text(ToolText::GradientDitherField))
            .is_some()
    );
    window
        .get_by_role_and_label(Role::Button, &text(ToolText::DitherLess))
        .click();
    window.run();
    assert_eq!(session(&window).gradient_dither(), 99);
    type_ramp(&mut window, "@.#");
    assert_eq!(session(&window).gradient_chars(), "@.#");
    // Typed letters go to the field, not to the shortcuts.
    type_ramp(&mut window, "bed");
    assert_eq!(session(&window).gradient_chars(), "bed");
    assert_eq!(session(&window).tool, Tool::Gradient);
    window
        .get_by_role_and_label(Role::Button, &text(ToolText::GradientReset))
        .click();
    window.run();
    assert_eq!(session(&window).gradient_chars(), DEFAULT_RAMP);
    press(&mut window, Key::Escape);
    assert!(!menu_open(&window), "Escape closes the menu");
    assert_eq!(
        session(&window).tool,
        Tool::Gradient,
        "and does nothing else"
    );
}

#[test]
fn the_ramp_is_drawn_with_the_drawings_font_in_the_order_it_measures() {
    for font in [asciitect_io::default_font(), tall_font()] {
        let mut app = asciitect_app::App::new();
        app.editor =
            asciitect_app::editor::Editor::new(asciitect_core::Document::new(16, 8, font).unwrap());
        let mut window = window_of(app);
        open_menu(&mut window);
        type_ramp(&mut window, "@ .");
        send(&mut window, [Event::PointerGone]);
        let ramp = session(&window).gradient_ramp();
        let measured: String = ramp.steps.iter().map(|step| step.ch).collect();
        assert_eq!(measured, " .@", "the font ranks them light to full");
        let node = drawn_ramp(&window);
        assert_eq!(
            node.accesskit_node().label().unwrap(),
            text(ToolText::GradientRampShown { chars: measured })
        );
        let glyphs = glyphs_in(&window, node.rect());
        assert_eq!(glyphs.len(), 3, "one glyph of the drawing's font a step");
        // From light to full, left to right.
        for pair in glyphs.windows(2) {
            assert!(pair[0].center().x < pair[1].center().x, "{glyphs:?}");
        }
    }
}

#[test]
fn a_character_the_font_lacks_is_struck_through_and_named_in_a_tooltip() {
    let mut window = window();
    open_menu(&mut window);
    type_ramp(&mut window, " .漢@");
    send(&mut window, [Event::PointerGone]);
    let lacks = text(ToolText::FontLacks { chars: vec!['漢'] });
    let missing = window.get_by_label(&lacks).rect();
    assert!(horizontal_lines_in(&window, missing) >= 1, "struck through");
    assert!(
        glyphs_in(&window, missing).is_empty(),
        "not drawn with the font"
    );
    assert!(tooltip_shows(&mut window, missing.center(), &lacks));
    assert_eq!(glyphs_in(&window, drawn_ramp(&window).rect()).len(), 3);
}

#[test]
fn fewer_than_two_usable_characters_are_told_in_the_groups_tooltip() {
    let mut window = window();
    window.state_mut().perform(Action::Gradient);
    window.state_mut().editor.session.set_gradient_chars("@漢");
    window.run();
    let at = gradient_button(&window).rect().center();
    assert!(tooltip_shows(
        &mut window,
        at,
        &text(ToolText::GradientTooFew)
    ));
    window.state_mut().editor.session.set_gradient_chars("@.");
    window.run();
    assert!(!tooltip_shows(
        &mut window,
        at,
        &text(ToolText::GradientTooFew)
    ));
}

#[test]
fn the_fill_group_lights_for_gradient_and_greys_all_frames_with_its_reason() {
    let mut window = window();
    window.state_mut().perform(Action::Gradient);
    window.state_mut().editor.session.fill.everywhere = true;
    window.run();
    for name in [ToolText::FillTouching, ToolText::FillEverywhere] {
        assert!(
            !window
                .get_by_label(&text(name.clone()))
                .accesskit_node()
                .is_disabled(),
            "{name:?}"
        );
    }
    let all_frames = text(ToolText::FillAllFrames);
    let frames = window.get_by_label(&all_frames);
    assert!(frames.accesskit_node().is_disabled());
    let at = frames.rect().center();
    assert!(tooltip_shows(
        &mut window,
        at,
        &text(ToolText::TipFramesGradient)
    ));
    // With Fill on the other button, All frames is for it again.
    assert!(window.state_mut().editor.session.set_right_tool(Tool::Fill));
    window.run();
    assert!(
        !window
            .get_by_label(&text(ToolText::FillAllFrames))
            .accesskit_node()
            .is_disabled()
    );
}

/// The lightest and the fullest characters of the ramp, as the drawing's font ranks them.
fn ends(window: &Window) -> (char, char) {
    let ramp = session(window).gradient_ramp();
    let (first, last) = (ramp.steps.first().unwrap(), ramp.steps.last().unwrap());
    // Measured on the default font: `@` lights fewer pixels than `#`.
    assert_eq!((first.ch, last.ch), (' ', '#'));
    (first.ch, last.ch)
}

#[test]
fn a_gradient_dragged_on_the_canvas_runs_from_the_first_character_to_the_last() {
    let mut window = window();
    press(&mut window, Key::D);
    let (from, to) = (cell_center(&window, 0, 0), cell_center(&window, 15, 0));
    send(
        &mut window,
        [
            Event::PointerMoved(from),
            button(from, PointerButton::Primary, true),
            Event::PointerMoved(to),
        ],
    );
    // The preview, the button still held, covers the whole blank drawing.
    let everything = asciitect_core::CellRect {
        x: 0,
        y: 0,
        w: 16,
        h: 8,
    };
    let preview = session(&window).gradient_preview(everything);
    assert_eq!(preview.len(), 16 * 8);
    assert_eq!(painted(&window), 0, "nothing written before the release");
    send(&mut window, [button(to, PointerButton::Primary, false)]);
    // The first and the last characters of the ramp as the font ranks it.
    let (first, last) = ends(&window);
    assert_eq!(char_at(&window, 0, 0), Some(first));
    assert_eq!(char_at(&window, 15, 0), Some(last));
    assert_eq!(
        char_at(&window, 15, 7),
        Some(last),
        "beyond the release, the last"
    );
    let font = &session(&window).doc().font;
    for ((x, y), _, glyph) in preview {
        let written = session(&window).doc().cel(0, 0).unwrap().get(x, y).unwrap();
        assert_eq!(
            written.ink.map(|ink| ink.glyph),
            glyph,
            "({x}, {y}): {:?}",
            glyph.and_then(|glyph| font.get(glyph)?.ch())
        );
    }
    // One undo step.
    window.state_mut().perform(Action::Undo);
    window.run();
    assert_eq!(char_at(&window, 15, 0), None);
}

#[test]
fn escape_during_the_drag_writes_nothing() {
    let mut window = window();
    press(&mut window, Key::D);
    let (from, to) = (cell_center(&window, 0, 0), cell_center(&window, 15, 0));
    send(
        &mut window,
        [
            Event::PointerMoved(from),
            button(from, PointerButton::Primary, true),
            Event::PointerMoved(to),
        ],
    );
    press(&mut window, Key::Escape);
    send(&mut window, [button(to, PointerButton::Primary, false)]);
    assert_eq!(painted(&window), 0);
    assert!(!session(&window).can_undo());
}

#[test]
fn the_right_button_drags_a_gradient_when_it_holds_the_tool() {
    let mut window = window();
    assert!(
        window
            .state_mut()
            .editor
            .session
            .set_right_tool(Tool::Gradient)
    );
    window.run();
    drag_with(&mut window, PointerButton::Secondary, &[(0, 0), (15, 0)]);
    let (first, last) = ends(&window);
    assert_eq!(char_at(&window, 0, 0), Some(first));
    assert_eq!(char_at(&window, 15, 0), Some(last));
    assert_eq!(session(&window).tool, Tool::Pencil, "the left tool stays");
}
