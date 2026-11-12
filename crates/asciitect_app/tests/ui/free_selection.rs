//! The Select button and its three variants, Rectangle selection, Lasso and Magic wand: a
//! click on the button already chosen opens its menu, a row of the menu picks a variant, and
//! the keys M, Q and W pick one directly. Shift adds to the selection and Alt removes from it;
//! the outline follows the cells of any shape, the lasso shows its path while it is dragged, and
//! the wand lights the Writes and Fill options it reads.

use crate::common::*;
use asciitect_app::shortcuts::Action;
use asciitect_core::{Region, SelectShape, Tool};
use asciitect_text::ToolText;
use eframe::egui::accesskit::{Role, Toggled};
use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, pos2, vec2};
use egui_kittest::Node;
use egui_kittest::kittest::{By, NodeT, Queryable};

fn shape(window: &Window) -> SelectShape {
    window.state().editor.session.select_shape()
}

fn tool(window: &Window) -> Tool {
    window.state().editor.session.tool
}

/// The buttons named after a variant: the Select button, and the rows of its open menu.
fn variant_buttons(window: &Window) -> Vec<Rect> {
    let names: Vec<String> = SELECT_VARIANTS.iter().map(|a| a.label()).collect();
    window
        .query_all(By::new().role(Role::Button))
        .filter(|node| {
            node.accesskit_node()
                .label()
                .is_some_and(|label| names.contains(&label))
        })
        .map(|node| node.rect())
        .collect()
}

/// How many rows the menu of the Select button shows: none while it is closed.
fn menu_rows(window: &Window) -> usize {
    variant_buttons(window).len() - 1
}

/// The name the Select button reads.
fn select_name(window: &Window) -> String {
    tool_button(window, Action::Select)
        .accesskit_node()
        .label()
        .unwrap()
        .to_string()
}

fn click_select(window: &mut Window) {
    tool_button(window, Action::Select).click();
    window.run();
}

/// The row of `variant` in the open menu: the button of that name right of the column.
fn menu_row(window: &Window, variant: Action) -> Node<'_> {
    let column = tool_button(window, Action::Select).rect();
    window
        .query_all(By::new().role(Role::Button))
        .filter(|node| {
            node.accesskit_node()
                .label()
                .is_some_and(|label| label == variant.label())
        })
        .find(|node| node.rect().left() >= column.right())
        .unwrap_or_else(|| panic!("no row for {variant:?}"))
}

/// Whether the row of `variant` is lit as the current one.
fn lit(window: &Window, variant: Action) -> bool {
    menu_row(window, variant).accesskit_node().toggled() == Some(Toggled::True)
}

fn press(window: &mut Window, key: Key) {
    window.key_press(key);
    window.run();
}

fn click_at(window: &mut Window, at: eframe::egui::Pos2) {
    send(
        window,
        [
            Event::PointerMoved(at),
            button(at, PointerButton::Primary, true),
            button(at, PointerButton::Primary, false),
        ],
    );
}

#[test]
fn a_click_chooses_select_and_a_second_click_opens_its_menu() {
    let mut window = window();
    assert_eq!(tool(&window), Tool::Pencil);
    assert_eq!(select_name(&window), "Rectangle selection");
    click_select(&mut window);
    assert_eq!(tool(&window), Tool::Select);
    assert_eq!(menu_rows(&window), 0, "the first click opens no menu");
    click_select(&mut window);
    assert_eq!(menu_rows(&window), 3, "the second click opens the menu");
    // The current variant is lit, the others are not.
    assert!(lit(&window, Action::Select));
    assert!(!lit(&window, Action::Lasso));
    assert!(!lit(&window, Action::Wand));
    let row = menu_row(&window, Action::Lasso).rect();
    click_at(&mut window, row.center());
    assert_eq!(shape(&window), SelectShape::Lasso);
    assert_eq!(tool(&window), Tool::Select);
    assert_eq!(menu_rows(&window), 0, "a choice closes the menu");
    assert_eq!(select_name(&window), "Lasso");
    // The button toggles the menu.
    click_select(&mut window);
    assert_eq!(menu_rows(&window), 3);
    click_select(&mut window);
    assert_eq!(menu_rows(&window), 0, "the button closes its menu");
}

#[test]
fn the_menu_opens_right_of_the_button_inside_the_smallest_window() {
    let size = eframe::egui::vec2(880.0, 560.0);
    let mut window = window_at(size);
    click_select(&mut window);
    click_select(&mut window);
    let button = tool_button(&window, Action::Select).rect();
    let screen = Rect::from_min_size(pos2(0.0, 0.0), size);
    for variant in SELECT_VARIANTS {
        let row = menu_row(&window, variant).rect();
        assert!(screen.contains_rect(row), "{variant:?}: {row:?}");
        assert!(
            row.left() >= button.right(),
            "{variant:?} beside the button"
        );
    }
}

#[test]
fn escape_or_a_click_outside_closes_the_menu_and_changes_nothing() {
    let mut window = window();
    click_select(&mut window);
    click_select(&mut window);
    assert_eq!(
        menu_rows(&window),
        3,
        "with no selection, a second click opens the menu"
    );
    press(&mut window, Key::Escape);
    assert_eq!(menu_rows(&window), 0, "Escape closes the menu");
    assert_eq!(shape(&window), SelectShape::Rect);
    click_select(&mut window);
    assert_eq!(menu_rows(&window), 3);
    let outside = cell_center(&window, 8, 4);
    click_at(&mut window, outside);
    assert_eq!(menu_rows(&window), 0, "a click outside closes the menu");
    assert_eq!(shape(&window), SelectShape::Rect);
    assert_eq!(tool(&window), Tool::Select);
}

#[test]
fn a_second_click_on_select_drops_the_selection_and_opens_no_menu() {
    let mut window = window();
    click_select(&mut window);
    drag(&mut window, &[(1, 1), (3, 3)]);
    assert!(window.state().editor.session.selection().is_some());
    click_select(&mut window);
    assert!(window.state().editor.session.selection().is_none());
    assert_eq!(menu_rows(&window), 0);
    assert_eq!(tool(&window), Tool::Select, "the tool stays");
}

#[test]
fn a_tool_that_draws_drops_the_selection_the_fill_keeps_it() {
    let mut window = window();
    click_select(&mut window);
    drag(&mut window, &[(1, 1), (3, 3)]);
    window.state_mut().perform(Action::Fill);
    window.run();
    assert!(window.state().editor.session.selection().is_some());
    window.state_mut().perform(Action::Pencil);
    window.run();
    assert!(window.state().editor.session.selection().is_none());
}

#[test]
fn m_q_and_w_choose_select_and_its_variant() {
    let mut window = window();
    for (key, variant) in [
        (Key::Q, SelectShape::Lasso),
        (Key::W, SelectShape::Wand),
        (Key::M, SelectShape::Rect),
    ] {
        window.state_mut().perform(Action::Pencil);
        window.run();
        press(&mut window, key);
        assert_eq!(tool(&window), Tool::Select, "{key:?}");
        assert_eq!(shape(&window), variant, "{key:?}");
    }
    // From one variant to another, the tool staying Select.
    press(&mut window, Key::Q);
    assert_eq!(shape(&window), SelectShape::Lasso);
    assert_eq!(select_name(&window), "Lasso");
    press(&mut window, Key::W);
    assert_eq!(select_name(&window), "Magic wand");
    // A click on the button of another tool keeps the variant for the next click on Select.
    window.state_mut().perform(Action::Pencil);
    window.run();
    click_select(&mut window);
    assert_eq!(tool(&window), Tool::Select);
    assert_eq!(shape(&window), SelectShape::Wand);
}

#[test]
fn while_typing_a_text_q_and_w_are_letters() {
    let mut window = window();
    press(&mut window, Key::T);
    click(&mut window, 1, 1);
    for (key, letter) in [(Key::Q, "q"), (Key::W, "w")] {
        window.key_press_modifiers(Modifiers::NONE, key);
        window.event(Event::Text(letter.to_owned()));
        window.run();
    }
    assert_eq!(char_at(&window, 1, 1), Some('q'));
    assert_eq!(char_at(&window, 2, 1), Some('w'));
    assert_eq!(tool(&window), Tool::Text);
    assert_eq!(shape(&window), SelectShape::Rect);
}

/// The tooltip of the Select button, once the pointer has rested on it.
fn select_tooltip(window: &mut Window) -> String {
    let name = select_name(window);
    let center = tool_button(window, Action::Select).rect().center();
    send(window, [Event::PointerMoved(center)]);
    window.run_steps(60);
    window
        .query_all_by_label_contains(&name)
        .map(|node| node.accesskit_node())
        .find(|node| node.role() == Role::Label)
        .and_then(|node| node.value())
        .unwrap_or_else(|| panic!("no tooltip for {name}"))
}

#[test]
fn the_tooltip_names_the_variant_then_the_two_others() {
    let never = "Select, Text, Reference and Move layer cannot be the right-click tool";
    let mut window = window();
    assert_eq!(
        select_tooltip(&mut window),
        format!(
            "Rectangle selection: picks a rectangle of cells (M)\nClick again: Lasso (Q), Magic wand (W)\n{never}"
        )
    );
    send(&mut window, [Event::PointerGone]);
    press(&mut window, Key::Q);
    assert_eq!(
        select_tooltip(&mut window),
        format!(
            "Lasso: picks the cells inside a free outline (Q)\nClick again: Rectangle selection (M), Magic wand (W)\n{never}"
        )
    );
    send(&mut window, [Event::PointerGone]);
    press(&mut window, Key::W);
    assert_eq!(
        select_tooltip(&mut window),
        format!(
            "Magic wand: picks the like cells that touch (W)\nClick again: Rectangle selection (M), Lasso (Q)\n{never}"
        )
    );
}

#[test]
fn the_shortcuts_window_lists_the_three_variants_and_finds_them() {
    let mut window = window();
    window.state_mut().perform(Action::Shortcuts);
    window.run();
    for (name, key) in [
        ("Rectangle selection", "M"),
        ("Lasso", "Q"),
        ("Magic wand", "W"),
    ] {
        window.get_by_role_and_label(Role::Label, name);
        window.get_by_role_and_label(Role::Label, key);
    }
    window.event(Event::Text("wand".to_owned()));
    window.run();
    window.get_by_role_and_label(Role::Label, "Magic wand");
    let dim: Vec<String> =
        asciitect_app::shortcut_sheet::dimmed(asciitect_app::shortcuts::Keyboard::DESKTOP, "wand")
            .into_iter()
            .map(|row| row.label)
            .collect();
    assert!(dim.contains(&"Lasso".to_owned()), "the lasso is dimmed");
    assert!(!dim.contains(&"Magic wand".to_owned()), "the wand is lit");
}

/// A left drag through `path` with `held` down from before the press; with `let_go`, the keys
/// are released right after the press, before the pointer moves.
fn drag_holding(window: &mut Window, held: Modifiers, let_go: bool, path: &[(i32, i32)]) {
    let points: Vec<_> = path
        .iter()
        .map(|&(x, y)| cell_center(window, x, y))
        .collect();
    let (first, last) = (points[0], points[points.len() - 1]);
    let mut events = vec![
        Event::ModifiersChanged(held),
        Event::PointerMoved(first),
        Event::PointerButton {
            pos: first,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: held,
        },
    ];
    if let_go {
        events.push(Event::ModifiersChanged(Modifiers::NONE));
    }
    events.extend(points[1..].iter().map(|&pos| Event::PointerMoved(pos)));
    events.push(button(last, PointerButton::Primary, false));
    events.push(Event::ModifiersChanged(Modifiers::NONE));
    send(window, events);
}

/// The selected cells, row by row.
fn selected(window: &Window) -> Vec<(i32, i32)> {
    window
        .state()
        .editor
        .session
        .selection()
        .map(|region| region.cells().collect())
        .unwrap_or_default()
}

/// The cells of the rectangle from `(x, y)`, `w` by `h`, row by row.
fn rect_cells(x: i32, y: i32, w: i32, h: i32) -> Vec<(i32, i32)> {
    (y..y + h)
        .flat_map(|row| (x..x + w).map(move |col| (col, row)))
        .collect()
}

#[test]
fn shift_adds_alt_removes_and_both_keep_what_they_share() {
    let mut window = window();
    press(&mut window, Key::M);
    drag(&mut window, &[(1, 1), (2, 2)]);
    drag_holding(&mut window, Modifiers::SHIFT, false, &[(4, 1), (5, 2)]);
    let mut both = rect_cells(1, 1, 2, 2);
    both.extend(rect_cells(4, 1, 2, 2));
    both.sort_by_key(|&(x, y)| (y, x));
    assert_eq!(selected(&window), both, "Shift adds");
    drag_holding(&mut window, Modifiers::ALT, false, &[(1, 1), (1, 2)]);
    assert_eq!(
        selected(&window),
        vec![(2, 1), (4, 1), (5, 1), (2, 2), (4, 2), (5, 2)],
        "Alt removes"
    );
    let shift_alt = Modifiers::SHIFT | Modifiers::ALT;
    drag_holding(&mut window, shift_alt, false, &[(4, 1), (5, 2)]);
    assert_eq!(
        selected(&window),
        vec![(4, 1), (5, 1), (4, 2), (5, 2)],
        "both keep what the two share"
    );
    drag(&mut window, &[(6, 4), (7, 4)]);
    assert_eq!(selected(&window), vec![(6, 4), (7, 4)], "none replaces");
}

#[test]
fn shift_counts_at_the_press_and_letting_it_go_changes_nothing() {
    let mut window = window();
    press(&mut window, Key::M);
    drag(&mut window, &[(1, 1), (1, 1)]);
    drag_holding(&mut window, Modifiers::SHIFT, true, &[(3, 1), (4, 1)]);
    assert_eq!(selected(&window), vec![(1, 1), (3, 1), (4, 1)]);
    // Pressed in the selection without a key, the same gesture moves it.
    drag_holding(&mut window, Modifiers::NONE, false, &[(3, 1), (3, 2)]);
    assert_eq!(selected(&window), vec![(1, 2), (3, 2), (4, 2)]);
}

/// The window drawn off screen.
fn picture(window: &mut Window) -> image::RgbaImage {
    window.render().expect("the window renders off screen")
}

/// Whether the pixel at `at`, a point of the window, is the blue of a selection.
fn blue_at(window: &Window, picture: &image::RgbaImage, at: Pos2) -> bool {
    let ppp = window.ctx.pixels_per_point();
    let pixel = picture.get_pixel((at.x * ppp) as u32, (at.y * ppp) as u32);
    // The outline is blue with light ants walking on it: either color is the outline.
    [asciitect_app::theme::BLUE, asciitect_app::theme::TEXT]
        .iter()
        .any(|color| {
            [color.r(), color.g(), color.b()]
                .iter()
                .zip(pixel.0)
                .all(|(want, got)| want.abs_diff(got) <= 12)
        })
}

/// Whether some pixel of `rect`, an area of the window, is the blue or the ants of a selection.
fn blue_in(window: &Window, picture: &image::RgbaImage, rect: Rect) -> bool {
    let ppp = window.ctx.pixels_per_point();
    let (x0, y0) = ((rect.left() * ppp) as u32, (rect.top() * ppp) as u32);
    let (x1, y1) = ((rect.right() * ppp) as u32, (rect.bottom() * ppp) as u32);
    (y0..y1).any(|y| {
        (x0..x1).any(|x| {
            let at = pos2((x as f32 + 0.5) / ppp, (y as f32 + 0.5) / ppp);
            blue_at(window, picture, at)
        })
    })
}

#[test]
fn a_lasso_dragged_in_the_window_is_drawn_then_selects_what_it_rings() {
    let mut window = window();
    press(&mut window, Key::Q);
    let ring = [(1, 1), (5, 1), (5, 4), (1, 4)];
    let points: Vec<_> = ring
        .iter()
        .map(|&(x, y)| cell_center(&window, x, y))
        .collect();
    let mut events = vec![
        Event::PointerMoved(points[0]),
        button(points[0], PointerButton::Primary, true),
    ];
    events.extend(points[1..].iter().map(|&pos| Event::PointerMoved(pos)));
    send(&mut window, events);
    let path: Vec<(i32, i32)> = window
        .state()
        .editor
        .session
        .lasso_path()
        .expect("a lasso under way")
        .to_vec();
    assert!(path.contains(&(5, 1)) && path.contains(&(1, 4)));
    let shown = picture(&mut window);
    for &(x, y) in &path {
        let cell = cell_rect(&window, x, y);
        assert!(blue_in(&window, &shown, cell), "({x}, {y}) is drawn");
    }
    // Inside the ring, away from the path, nothing is drawn yet.
    assert!(!blue_in(
        &window,
        &shown,
        cell_rect(&window, 3, 2).shrink(2.0)
    ));
    send(
        &mut window,
        [button(points[3], PointerButton::Primary, false)],
    );
    assert!(window.state().editor.session.lasso_path().is_none());
    assert_eq!(selected(&window), rect_cells(1, 1, 5, 4));
}

/// The cells of an L: a column of two and a cell right of its foot.
fn l_shape() -> Region {
    Region::from_cells([(2, 2), (2, 3), (3, 3)]).unwrap()
}

#[test]
fn the_outline_of_an_l_steps_along_its_cells() {
    let mut window = window();
    window.state_mut().editor.session.select_region(l_shape());
    window.run();
    let shown = picture(&mut window);
    let cell = |x, y| cell_rect(&window, x, y);
    let above = |rect: Rect| pos2(rect.center().x, rect.top() - 0.5);
    let right_of = |rect: Rect| pos2(rect.right() + 0.5, rect.center().y);
    let blue = |at: Pos2| blue_at(&window, &shown, at);
    assert!(blue(above(cell(2, 2))), "over the column");
    assert!(blue(right_of(cell(2, 2))), "the step down");
    assert!(blue(above(cell(3, 3))), "over the foot");
    assert!(blue(right_of(cell(3, 3))), "right of the foot");
    let (top, foot) = (cell(2, 2), cell(3, 3));
    assert!(blue(top.left_top() - vec2(0.5, 0.5)), "the outer corner");
    assert!(
        blue(pos2(foot.left() + 0.5, foot.top() - 0.5)),
        "the inner corner"
    );
    // Where the bounding box would run, beside the shape, nothing.
    assert!(!blue(above(cell(3, 2))), "not over the empty corner");
    assert!(!blue(right_of(cell(3, 2))), "not right of the empty corner");
    assert!(!blue_in(&window, &shown, cell(3, 2).shrink(1.0)));
    assert!(!blue_in(&window, &shown, cell(2, 3).shrink(1.0)));
}

#[test]
fn a_rectangle_is_outlined_all_around_one_point_outside() {
    let mut window = window();
    press(&mut window, Key::M);
    drag(&mut window, &[(2, 2), (4, 3)]);
    let shown = picture(&mut window);
    let (first, last) = (cell_rect(&window, 2, 2), cell_rect(&window, 4, 3));
    let outline = first.union(last);
    let blue = |at: Pos2| blue_at(&window, &shown, at);
    // At a quarter and three quarters of each side: the handles of the Select tool cover the
    // corners and the middles.
    let along = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let mut points = Vec::new();
    for t in [0.25, 0.75] {
        let x = along(outline.left(), outline.right(), t);
        let y = along(outline.top(), outline.bottom(), t);
        points.extend([
            pos2(x, outline.top() - 0.5),
            pos2(x, outline.bottom() + 0.5),
            pos2(outline.left() - 0.5, y),
            pos2(outline.right() + 0.5, y),
        ]);
    }
    for at in points {
        assert!(blue(at), "{at:?} on the outline");
    }
    assert!(
        !blue_in(&window, &shown, outline.shrink(1.0)),
        "nothing inside"
    );
    assert!(!blue(outline.left_top() - vec2(1.5, 1.5)), "one point wide");
}

/// Whether the widget named `name` is greyed.
fn greyed(window: &Window, name: &str) -> bool {
    window.get_by_label(name).accesskit_node().is_disabled()
}

/// The texts the window shows once the pointer has rested on `at`.
fn shown_on_rest(window: &mut Window, at: Pos2) -> Vec<String> {
    send(window, [Event::PointerMoved(at)]);
    window.run_steps(60);
    window
        .query_all(By::new())
        .filter_map(|node| {
            let node = node.accesskit_node();
            node.value()
                .or_else(|| node.label())
                .map(|text| text.to_string())
        })
        .collect()
}

#[test]
fn the_wand_lights_writes_and_fill_but_not_frames() {
    let fill = [
        ToolText::FillTouching.to_string(),
        ToolText::FillEverywhere.to_string(),
    ];
    let writes = [
        ToolText::WritesGlyph.to_string(),
        ToolText::WritesColor.to_string(),
        ToolText::WritesBackground.to_string(),
    ];
    let frames = ToolText::FillAllFrames.to_string();
    let mut window = window();
    press(&mut window, Key::W);
    for name in fill.iter().chain(&writes) {
        assert!(!greyed(&window, name), "{name} is lit for the wand");
    }
    // Frames waits for All; with All, the wand still takes one frame.
    window.get_by_label(&fill[1]).click();
    window.run();
    assert!(window.state().editor.session.fill.everywhere);
    assert!(greyed(&window, &frames), "Frames stays greyed");
    let at = window.get_by_label(&frames).rect().center();
    let texts = shown_on_rest(&mut window, at);
    let tip = ToolText::TipFramesWand.to_string();
    assert!(texts.contains(&tip), "{tip:?} in {texts:?}");
    send(&mut window, [Event::PointerGone]);
    // Fill on the right button wants Frames.
    assert!(window.state_mut().editor.session.set_right_tool(Tool::Fill));
    window.run();
    assert!(!greyed(&window, &frames));
    assert!(
        window
            .state_mut()
            .editor
            .session
            .set_right_tool(Tool::Eraser)
    );
    window.run();
    press(&mut window, Key::M);
    for name in &fill {
        assert!(
            greyed(&window, name),
            "{name} greyed again for the rectangle"
        );
    }
    press(&mut window, Key::Q);
    assert!(greyed(&window, &fill[0]), "and for the lasso");
}

#[test]
fn the_greyed_fill_names_the_wand() {
    let tip = ToolText::TipFillGreyed.to_string();
    assert!(tip.contains("Magic wand"), "{tip}");
}

#[test]
fn the_help_tells_the_shift_and_alt_gestures_of_the_selection() {
    for (found, how) in [
        ("Add to the selection", "Shift + drag with Select"),
        ("Remove from the selection", "Alt + drag with Select"),
    ] {
        let mut window = window();
        window.state_mut().perform(Action::Shortcuts);
        window.run();
        // The gestures are on the page behind the Mouse button.
        window.get_by_role_and_label(Role::Button, "Mouse").click();
        window.run();
        window.get_by_role_and_label(Role::Label, found);
        window.get_by_role_and_label(Role::Label, how);
    }
}
