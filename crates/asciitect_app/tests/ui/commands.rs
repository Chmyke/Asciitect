use crate::common::*;
use asciitect_app::App;
use asciitect_app::editor::Editor;
use asciitect_app::shortcuts::{Action, Binding, assign, reset_bindings};
use asciitect_app::view::MIN_ZOOM;
use asciitect_core::Tool;
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, Modifiers, OutputCommand, PointerButton, pos2};
use egui_kittest::kittest::{NodeT, Queryable};
use std::collections::HashSet;

fn press(window: &mut Window, label: &str) {
    window.get_by_role_and_label(Role::Button, label).click();
    window.run();
}

fn key(window: &mut Window, key: Key) {
    window.key_press(key);
    window.run();
}

fn ctrl(window: &mut Window, key: Key) {
    window.key_press_modifiers(Modifiers::COMMAND, key);
    window.run();
}

fn tool(window: &Window) -> Tool {
    window.state().editor.session.tool
}

#[test]
fn tool_buttons_and_keys_choose_the_tool() {
    let mut window = window();
    press(&mut window, "Eraser");
    assert_eq!(tool(&window), Tool::Eraser);
    press(&mut window, "Rectangle");
    assert_eq!(tool(&window), Tool::Rect);
    key(&mut window, Key::G);
    assert_eq!(tool(&window), Tool::Fill);
    key(&mut window, Key::B);
    assert_eq!(tool(&window), Tool::Pencil);
}

#[test]
fn v_selects_move_layer() {
    let mut window = window();
    key(&mut window, Key::V);
    assert_eq!(tool(&window), Tool::MoveLayer);
    key(&mut window, Key::B);
    press(&mut window, "Move layer");
    assert_eq!(tool(&window), Tool::MoveLayer);
    assert_eq!(
        Action::MoveLayerTool.tip(),
        "Move layer: moves the whole layer (V)"
    );
}

#[test]
fn the_ellipse_tool_is_chosen_from_the_shapes_menu_and_by_o() {
    let mut window = window();
    let top = |window: &Window, label: &str| {
        let rect = window.get_by_role_and_label(Role::Button, label).rect();
        (rect.top(), rect.left())
    };
    let rectangle = top(&window, "Rectangle");
    // The first click chooses the rectangle, the second opens the menu of the Shapes button.
    press(&mut window, "Rectangle");
    press(&mut window, "Rectangle");
    press(&mut window, "Ellipse");
    assert_eq!(tool(&window), Tool::Ellipse);
    key(&mut window, Key::B);
    key(&mut window, Key::O);
    assert_eq!(tool(&window), Tool::Ellipse);
    // The Shapes button now reads Ellipse, in the place of the rectangle, above Fill.
    let (ellipse, fill) = (top(&window, "Ellipse"), top(&window, "Fill"));
    assert_eq!(ellipse, rectangle);
    assert!(ellipse < fill, "{ellipse:?} {fill:?}");
}

#[test]
fn undo_and_redo_work_from_buttons_and_keys() {
    let mut window = window();
    click(&mut window, 2, 2);
    press(&mut window, "Undo");
    assert_eq!(painted(&window), 0);
    ctrl(&mut window, Key::Y);
    assert_eq!(painted(&window), 1);
    ctrl(&mut window, Key::Z);
    assert_eq!(painted(&window), 0);
    press(&mut window, "Redo");
    assert_eq!(painted(&window), 1);
}

#[test]
fn typed_text_goes_to_the_canvas_not_to_the_shortcuts() {
    let mut window = window();
    key(&mut window, Key::T);
    click(&mut window, 1, 1);
    // A real key press sends both the key and the character it types.
    window.key_press(Key::B);
    send(&mut window, [Event::Text("b".into())]);
    assert_eq!(
        tool(&window),
        Tool::Text,
        "B typed a letter, it did not pick the pencil"
    );
    assert_eq!(char_at(&window, 1, 1), Some('b'));
    key(&mut window, Key::Enter);
    let cursor = window.state().editor.session.text_cursor().unwrap();
    assert_eq!((cursor.x, cursor.y), (1, 2));
    key(&mut window, Key::Escape);
    assert!(!window.state().editor.session.accepts_text());
    key(&mut window, Key::B);
    assert_eq!(
        tool(&window),
        Tool::Pencil,
        "after Escape, keys are shortcuts again"
    );
}

#[test]
fn choosing_a_tool_ends_text_entry() {
    let mut window = window();
    key(&mut window, Key::T);
    click(&mut window, 1, 1);
    send(&mut window, [Event::Text("a".into())]);
    assert_eq!(char_at(&window, 1, 1), Some('a'));
    press(&mut window, "Pencil");
    assert_eq!(tool(&window), Tool::Pencil);
    key(&mut window, Key::T);
    assert_eq!(tool(&window), Tool::Text);
    assert!(
        !window.state().editor.session.accepts_text(),
        "the old cursor is gone until the next click"
    );
    key(&mut window, Key::B);
    assert_eq!(tool(&window), Tool::Pencil, "B is a shortcut, not a letter");
    assert_eq!(painted(&window), 1, "only the first letter was written");
}

#[test]
fn copy_and_paste_follow_the_pointer() {
    let mut window = window();
    click(&mut window, 1, 1);
    ctrl(&mut window, Key::A);
    let copied = copied_texts(&mut window, [Event::Copy]);
    let target = cell_center(&window, 5, 3);
    // egui-winit only sends a paste when the system clipboard holds text: the text of the copy.
    send(
        &mut window,
        [Event::PointerMoved(target), Event::Paste(copied[0].clone())],
    );
    assert_eq!(painted(&window), 1, "paste is only a preview until Enter");
    key(&mut window, Key::Enter);
    assert_eq!(
        char_at(&window, 6, 4),
        Some('#'),
        "the copy lands under the pointer"
    );
    assert_eq!(painted(&window), 2);
}

#[test]
fn copy_and_cut_also_fill_the_system_clipboard() {
    let mut window = window();
    click(&mut window, 1, 1);
    ctrl(&mut window, Key::A);
    for event in [Event::Copy, Event::Cut] {
        window.event(event);
        window.step();
        let copied: Vec<String> = window
            .output()
            .platform_output
            .commands
            .iter()
            .filter_map(|command| match command {
                OutputCommand::CopyText(text) => Some(text.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(copied.len(), 1, "one copy command per frame");
        // The whole 16 x 8 canvas: '#' at (1, 1), blanks elsewhere.
        let expected = (0..8)
            .map(|row| {
                if row == 1 {
                    format!(" #{}", " ".repeat(14))
                } else {
                    " ".repeat(16)
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(copied[0], expected);
        window.run();
    }
}

#[test]
fn delete_and_escape_act_on_the_selection() {
    let mut window = window();
    click(&mut window, 1, 1);
    ctrl(&mut window, Key::A);
    key(&mut window, Key::Delete);
    assert_eq!(painted(&window), 0);
    assert!(window.state().editor.session.selection().is_some());
    key(&mut window, Key::Escape);
    assert!(window.state().editor.session.selection().is_none());
}

#[test]
fn backspace_erases_the_selection() {
    let mut window = window();
    click(&mut window, 1, 1);
    ctrl(&mut window, Key::A);
    key(&mut window, Key::Backspace);
    assert_eq!(painted(&window), 0);
    assert!(
        window.state().editor.session.selection().is_some(),
        "the selection stays, as after Delete"
    );
}

/// The label of the button that has the focus; `None` when the focus is on nothing or on
/// something that is not a button.
fn focused_button(window: &Window) -> Option<String> {
    let node = window.query_by(|node| node.is_focused() && node.role() == Role::Button)?;
    node.accesskit_node().label()
}

/// Presses Tab until a widget has the focus, as a person reaches a button without the mouse,
/// and says which button it is.
fn tab_to_a_button(window: &mut Window) -> String {
    for _ in 0..5 {
        key(window, Key::Tab);
        if window.ctx.memory(|memory| memory.focused()).is_some() {
            return focused_button(window).expect("the first widget Tab reaches is a button");
        }
    }
    panic!("five Tab presses did not focus a widget");
}

/// Presses Tab until the button called `label` has the focus.
fn tab_to(window: &mut Window, label: &str) {
    for _ in 0..30 {
        key(window, Key::Tab);
        if focused_button(window).as_deref() == Some(label) {
            return;
        }
    }
    panic!("thirty Tab presses did not reach the button {label}");
}

/// Pastes the text "x" at the pointer, as the system clipboard hands it over: it is not the text of
/// the copy the window holds (a painted cell, selected and copied first), so it is read as a
/// drawing of its own, which floats until it is applied.
fn float_a_paste_at_the_pointer(window: &mut Window) {
    click(window, 1, 1);
    ctrl(window, Key::A);
    send(window, [Event::Copy]);
    let target = cell_center(window, 5, 3);
    send(
        window,
        [Event::PointerMoved(target), Event::Paste("x".into())],
    );
    assert!(window.state().editor.session.has_floating_selection());
}

#[test]
fn after_tab_gives_a_button_the_focus_the_shortcuts_still_work() {
    let mut window = window();
    tab_to_a_button(&mut window);
    key(&mut window, Key::G);
    assert_eq!(tool(&window), Tool::Fill);
    key(&mut window, Key::B);
    assert_eq!(tool(&window), Tool::Pencil);
}

#[test]
fn enter_on_a_focused_button_does_not_apply_a_floating_selection() {
    let mut window = window();
    float_a_paste_at_the_pointer(&mut window);
    tab_to(&mut window, "Zoom in");
    let zoom = window.state().editor.view.zoom;
    key(&mut window, Key::Enter);
    assert!(
        window.state().editor.view.zoom > zoom,
        "Enter pressed the focused button"
    );
    assert!(
        window.state().editor.session.has_floating_selection(),
        "and the window left it the key"
    );
}

#[test]
fn space_on_a_focused_button_is_not_a_shortcut() {
    // Shift+Space plays the animation by default, and Space is free; a key can be given to any
    // action (`assign`), here to one whose effect shows at once.
    let space = Binding::Key {
        key: Key::Space,
        command: false,
        shift: false,
    };
    assert_eq!(assign(Action::Eraser, 0, Some(space)), Ok(()));
    let mut window = window();
    key(&mut window, Key::Space);
    assert_eq!(
        tool(&window),
        Tool::Eraser,
        "nothing has the focus: it acts"
    );
    key(&mut window, Key::B);
    tab_to(&mut window, "Zoom in");
    let zoom = window.state().editor.view.zoom;
    key(&mut window, Key::Space);
    assert!(
        window.state().editor.view.zoom > zoom,
        "Space pressed the focused button"
    );
    assert_eq!(tool(&window), Tool::Pencil, "and was not a shortcut");
    reset_bindings();
}

#[test]
fn an_arrow_on_a_focused_button_moves_the_focus_not_the_selection() {
    let mut window = window();
    click(&mut window, 2, 2);
    key(&mut window, Key::M);
    drag(&mut window, &[(2, 2), (3, 3)]);
    let selection = |window: &Window| window.state().editor.session.selection().unwrap().bounds();
    let before = selection(&window);
    key(&mut window, Key::ArrowRight);
    let nudged = selection(&window);
    assert_eq!(nudged.x, before.x + 1, "nothing has the focus: it nudges");
    tab_to_a_button(&mut window);
    key(&mut window, Key::ArrowRight);
    assert_eq!(
        selection(&window),
        nudged,
        "a button has the focus: it is its"
    );
}

#[test]
fn tab_and_shift_tab_never_stop_on_the_canvas_so_enter_still_applies_a_floating_selection() {
    let mut window = window();
    float_a_paste_at_the_pointer(&mut window);
    let on_canvas = |window: &Window| window.get_by_label("Canvas").is_focused();
    // A whole turn of Tab, until the first stop comes round again.
    let mut stops = HashSet::new();
    let mut turned = false;
    for _ in 0..400 {
        key(&mut window, Key::Tab);
        assert!(!on_canvas(&window), "Tab stopped on the canvas");
        let stop = window.ctx.memory(|memory| memory.focused());
        if !stops.insert(stop.expect("every Tab stops on a widget")) {
            turned = true;
            break;
        }
    }
    assert!(turned && stops.len() > 50, "{} stops", stops.len());
    for _ in 0..20 {
        window.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
        window.run();
        assert!(!on_canvas(&window), "Shift+Tab stopped on the canvas");
    }
    // A click on nothing takes the focus back; Enter then applies the paste.
    let nothing = pos2(300.0, 26.0);
    let press = button(nothing, PointerButton::Primary, true);
    let release = button(nothing, PointerButton::Primary, false);
    send(&mut window, [Event::PointerMoved(nothing), press, release]);
    assert_eq!(window.ctx.memory(|memory| memory.focused()), None);
    key(&mut window, Key::Enter);
    assert!(!window.state().editor.session.has_floating_selection());
}

#[test]
fn typing_in_a_layer_name_fires_no_shortcut() {
    let mut window = window();
    click(&mut window, 1, 1);
    ctrl(&mut window, Key::A);
    // Renaming is an entry of the menu of the layer's name.
    window.get_by_label("Layer 1").click_secondary();
    window.run();
    press(&mut window, "Rename layer");
    assert!(
        window.state().editor.session.selection().is_some(),
        "the selection Delete would erase is still there"
    );
    window
        .get_by(|node| node.role() == Role::TextInput && node.value().as_deref() == Some("Layer 1"))
        .click();
    window.run();
    // G picks the fill, Backspace and Delete erase the selection: not while a name is typed.
    for shortcut in [Key::G, Key::Backspace, Key::Delete] {
        key(&mut window, shortcut);
    }
    assert_eq!(tool(&window), Tool::Pencil);
    assert_eq!(painted(&window), 1);
}

/// Asked by Mickael on 2026-11-08: Fit to window has no button, to make room, but keeps its
/// action and its key.
#[test]
fn fit_to_window_has_no_button_but_keeps_its_key() {
    let mut window = window();
    assert!(
        window
            .query_by_role_and_label(Role::Button, &Action::ZoomFit.label())
            .is_none()
    );
    let fitted = window.state().editor.view.zoom;
    press(&mut window, "Zoom in");
    assert_ne!(window.state().editor.view.zoom, fitted);
    fit_to_window(&mut window);
    assert_eq!(window.state().editor.view.zoom, fitted);
}

#[test]
fn the_zoom_follows_its_buttons_and_keys() {
    let mut window = window();
    let fitted = window.state().editor.view.zoom;
    press(&mut window, "Zoom in");
    assert_eq!(window.state().editor.view.zoom, fitted + 1.0);
    key(&mut window, Key::Minus);
    assert_eq!(window.state().editor.view.zoom, fitted);
    key(&mut window, Key::Equals);
    fit_to_window(&mut window);
    assert_eq!(window.state().editor.view.zoom, fitted);
}

/// Found on the Windows check of 2026-10-23: on an AZERTY keyboard and on the keypad, `+` is a
/// key of its own, which did not zoom in; `=`, the key of the action, still does, once.
#[test]
fn a_typed_plus_zooms_in_once_like_the_equals_key() {
    let mut window = window();
    let press = |key: Key, modifiers: Modifiers, text: &str| {
        vec![
            Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            },
            Event::Text(text.into()),
        ]
    };
    let fitted = window.state().editor.view.zoom;
    let zoomed = |window: &mut Window, events: Vec<Event>, why: &str| {
        let before = window.state().editor.view.zoom;
        window.input_mut().events.extend(events);
        window.run();
        assert_eq!(window.state().editor.view.zoom, before + 1.0, "{why}");
    };
    zoomed(
        &mut window,
        press(Key::Plus, Modifiers::NONE, "+"),
        "keypad +",
    );
    zoomed(
        &mut window,
        press(Key::Equals, Modifiers::SHIFT, "+"),
        "Shift and = on a US keyboard",
    );
    zoomed(&mut window, vec![Event::Text("+".into())], "+ alone");
    zoomed(
        &mut window,
        press(Key::Equals, Modifiers::NONE, "="),
        "= still",
    );
    assert_eq!(window.state().editor.view.zoom, fitted + 4.0);
}

#[test]
fn fit_goes_below_one_for_a_wide_drawing_and_the_bar_names_the_fraction() {
    for (cols, expected, label) in [(150, 0.5, "½×"), (250, MIN_ZOOM, "¼×")] {
        let mut app = App::new();
        app.editor = Editor::blank(cols, 10).unwrap();
        let mut window = window_of(app);
        fit_to_window(&mut window);
        assert_eq!(window.state().editor.view.zoom, expected, "{cols} columns");
        window.get_by_label(label);
    }
}

#[test]
fn zooming_in_from_a_quarter_climbs_through_a_half_to_one() {
    let mut app = App::new();
    app.editor = Editor::blank(250, 10).unwrap();
    let mut window = window_of(app);
    fit_to_window(&mut window);
    press(&mut window, "Zoom in");
    assert_eq!(window.state().editor.view.zoom, 0.5);
    press(&mut window, "Zoom in");
    assert_eq!(window.state().editor.view.zoom, 1.0);
    // The zoom of the top bar, and that of the glyph sheet, zoomed out to its 8-pixel glyphs.
    assert_eq!(window.query_all_by_label("1×").count(), 2);
    key(&mut window, Key::Minus);
    assert_eq!(window.state().editor.view.zoom, 0.5);
}

#[test]
fn the_status_bar_shows_the_cell_under_the_pointer() {
    let mut window = window();
    let pos = cell_center(&window, 3, 2);
    send(&mut window, [Event::PointerMoved(pos)]);
    window.get_by_label("3, 2");
}

#[test]
fn the_zoom_out_button_zooms_out_one_step() {
    let mut window = window();
    let fitted = window.state().editor.view.zoom;
    press(&mut window, "Zoom out");
    let zoom = window.state().editor.view.zoom;
    assert_eq!(zoom, asciitect_app::view::zoom_out(fitted));
    assert!(zoom < fitted);
}

#[test]
fn with_the_pointer_off_the_canvas_a_paste_lands_on_the_selection() {
    let mut window = window();
    click(&mut window, 2, 2);
    key(&mut window, Key::M);
    drag(&mut window, &[(2, 2), (3, 3)]);
    let copied = copied_texts(&mut window, [Event::Copy]);
    // Over the menu bar, far from any cell.
    send(
        &mut window,
        [
            Event::PointerMoved(eframe::egui::pos2(4.0, 4.0)),
            Event::Paste(copied[0].clone()),
        ],
    );
    assert_eq!(window.state().editor.hover, None);
    // One cell up and left of the selection, then placed.
    key(&mut window, Key::ArrowLeft);
    key(&mut window, Key::ArrowUp);
    key(&mut window, Key::Enter);
    assert_eq!(char_at(&window, 1, 1), Some('#'));
    assert_eq!(char_at(&window, 2, 2), Some('#'));
    assert_eq!(painted(&window), 2);
}

#[test]
fn a_tool_key_chooses_the_tool_and_the_bar_over_the_canvas_does_not_name_it() {
    let mut window = window();
    for (shortcut, tool, name) in [
        (Key::I, Tool::Picker, "Picker"),
        (Key::M, Tool::Select, "Selection"),
    ] {
        key(&mut window, shortcut);
        assert_eq!(window.state().editor.session.tool, tool);
        assert!(
            window.query_by_label(name).is_none(),
            "the tool column already shows the chosen tool"
        );
    }
}

/// A press of `key` as a keyboard sends it, with the text a layout makes of it.
fn typed_press(key: Key, physical: Key, modifiers: Modifiers, text: &str) -> Vec<Event> {
    vec![
        Event::Key {
            key,
            physical_key: Some(physical),
            pressed: true,
            repeat: false,
            modifiers,
        },
        Event::Text(text.into()),
    ]
}

#[test]
fn typing_text_fires_no_shortcut() {
    let mut window = window();
    key(&mut window, Key::T);
    click(&mut window, 1, 1);
    let frame = window.state().editor.session.frame();
    let none = Modifiers::NONE;
    let presses = [
        typed_press(Key::Num1, Key::Num1, none, "1"),
        typed_press(Key::Comma, Key::Comma, Modifiers::SHIFT, "<"),
        typed_press(Key::Comma, Key::Comma, none, ","),
        typed_press(Key::Period, Key::Period, none, "."),
        typed_press(Key::Slash, Key::Slash, Modifiers::SHIFT, "?"),
        typed_press(Key::B, Key::B, none, "b"),
    ];
    for events in presses {
        window.input_mut().events.extend(events);
        window.run();
    }
    for (x, ch) in (1..).zip("1<,.?b".chars()) {
        assert_eq!(char_at(&window, x, 1), Some(ch), "cell {x}");
    }
    assert_eq!(painted(&window), 6);
    assert_eq!(tool(&window), Tool::Text, "no key chose a tool");
    assert_eq!(window.state().editor.session.frame(), frame);
}

#[test]
fn rebound_cursor_left_moves_selection_and_caret() {
    let j = Binding::Key {
        key: Key::J,
        command: false,
        shift: false,
    };
    // J is the Big letters tool by default: take it for the cursor.
    asciitect_app::shortcuts::take(Action::CursorLeft, 0, j);
    let mut window = window();
    click(&mut window, 2, 2);
    key(&mut window, Key::M);
    drag(&mut window, &[(2, 2), (3, 3)]);
    let x = |window: &Window| {
        window
            .state()
            .editor
            .session
            .selection()
            .unwrap()
            .bounds()
            .x
    };
    let before = x(&window);
    key(&mut window, Key::J);
    assert_eq!(x(&window), before - 1, "J nudges the selection left");
    key(&mut window, Key::ArrowLeft);
    assert_eq!(x(&window), before - 1, "the arrow no longer does");
    // The Text tool with a caret: J moves it, a letter typed still writes.
    key(&mut window, Key::T);
    click(&mut window, 4, 4);
    send(&mut window, [Event::Text("AB".into())]);
    key(&mut window, Key::J);
    send(&mut window, [Event::Text("C".into())]);
    assert_eq!(char_at(&window, 5, 4), Some('C'));
    reset_bindings();
}
