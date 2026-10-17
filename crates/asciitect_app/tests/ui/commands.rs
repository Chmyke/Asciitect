use crate::common::*;
use asciitect_app::App;
use asciitect_app::editor::Editor;
use asciitect_app::view::MIN_ZOOM;
use asciitect_core::Tool;
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, Modifiers, OutputCommand};
use egui_kittest::kittest::Queryable;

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
    send(&mut window, [Event::Copy]);
    let target = cell_center(&window, 5, 3);
    // egui-winit only sends a paste when the system clipboard holds text.
    send(
        &mut window,
        [Event::PointerMoved(target), Event::Paste("x".into())],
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

/// Presses Tab until a widget has the focus, as a person reaches a button without the mouse.
fn tab_to_a_widget(window: &mut Window) {
    for _ in 0..5 {
        key(window, Key::Tab);
        if window.ctx.memory(|memory| memory.focused()).is_some() {
            return;
        }
    }
    panic!("five Tab presses did not focus a widget");
}

#[test]
fn after_tab_gives_a_button_the_focus_the_shortcuts_still_work() {
    let mut window = window();
    tab_to_a_widget(&mut window);
    key(&mut window, Key::G);
    assert_eq!(tool(&window), Tool::Fill);
    key(&mut window, Key::B);
    assert_eq!(tool(&window), Tool::Pencil);
}

#[test]
fn enter_on_a_focused_button_does_not_apply_a_floating_selection() {
    let mut window = window();
    click(&mut window, 1, 1);
    ctrl(&mut window, Key::A);
    send(&mut window, [Event::Copy]);
    let target = cell_center(&window, 5, 3);
    send(
        &mut window,
        [Event::PointerMoved(target), Event::Paste("x".into())],
    );
    assert!(window.state().editor.session.has_floating_selection());
    tab_to_a_widget(&mut window);
    key(&mut window, Key::Enter);
    assert!(
        window.state().editor.session.has_floating_selection(),
        "Enter went to the focused button"
    );
}

#[test]
fn typing_in_a_layer_name_fires_no_shortcut() {
    let mut window = window();
    click(&mut window, 1, 1);
    ctrl(&mut window, Key::A);
    press(&mut window, "Rename layer");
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

#[test]
fn the_zoom_follows_its_buttons_and_keys() {
    let mut window = window();
    let fitted = window.state().editor.view.zoom;
    press(&mut window, "Zoom in");
    assert_eq!(window.state().editor.view.zoom, fitted + 1.0);
    key(&mut window, Key::Minus);
    assert_eq!(window.state().editor.view.zoom, fitted);
    key(&mut window, Key::Equals);
    press(&mut window, "Fit to window");
    assert_eq!(window.state().editor.view.zoom, fitted);
}

#[test]
fn fit_goes_below_one_for_a_wide_drawing_and_the_bar_names_the_fraction() {
    for (cols, expected, label) in [(150, 0.5, "½×"), (250, MIN_ZOOM, "¼×")] {
        let mut app = App::new();
        app.editor = Editor::blank(cols, 10).unwrap();
        let mut window = window_of(app);
        press(&mut window, "Fit to window");
        assert_eq!(window.state().editor.view.zoom, expected, "{cols} columns");
        window.get_by_label(label);
    }
}

#[test]
fn zooming_in_from_a_quarter_climbs_through_a_half_to_one() {
    let mut app = App::new();
    app.editor = Editor::blank(250, 10).unwrap();
    let mut window = window_of(app);
    press(&mut window, "Fit to window");
    press(&mut window, "Zoom in");
    assert_eq!(window.state().editor.view.zoom, 0.5);
    press(&mut window, "Zoom in");
    assert_eq!(window.state().editor.view.zoom, 1.0);
    window.get_by_label("1×");
    key(&mut window, Key::Minus);
    assert_eq!(window.state().editor.view.zoom, 0.5);
}

#[test]
fn the_status_bar_shows_the_size_and_the_cell_under_the_pointer() {
    let mut window = window();
    window.get_by_label("16 × 8 cells");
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
    send(&mut window, [Event::Copy]);
    // Over the menu bar, far from any cell.
    send(
        &mut window,
        [
            Event::PointerMoved(eframe::egui::pos2(4.0, 4.0)),
            Event::Paste("x".into()),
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
