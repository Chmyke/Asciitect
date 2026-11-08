use crate::common::*;
use asciitect_app::App;
use asciitect_app::colors::swatch_name;
use asciitect_app::editor::Editor;
use asciitect_app::layout::MIN_WINDOW;
use asciitect_app::picker::{Hsv, SQUARE_HEIGHT, STRIP_HEIGHT};
use asciitect_app::shortcuts::Action;
use asciitect_app::theme;
use asciitect_core::{ColorId, GlyphId, Rgb, Tool, Well};
use asciitect_text::{CommonText, FontsText, Phrase, ToolText};
use eframe::egui::accesskit::Role;
use eframe::egui::{Color32, Event, Key, PointerButton, Pos2, Rect, Shape, vec2};
use egui_kittest::kittest::{By, NodeT, Queryable};

fn press(window: &mut Window, label: &str) {
    live_button(window, label).click();
    window.run();
}

fn right_click(window: &mut Window, label: &str) {
    let pos = window.get_by_label(label).rect().center();
    send(
        window,
        [
            Event::PointerMoved(pos),
            button(pos, PointerButton::Secondary, true),
            button(pos, PointerButton::Secondary, false),
        ],
    );
}

fn double_click(window: &mut Window, label: &str) {
    let pos = window.get_by_label(label).rect().center();
    send(
        window,
        [
            Event::PointerMoved(pos),
            button(pos, PointerButton::Primary, true),
            button(pos, PointerButton::Primary, false),
            button(pos, PointerButton::Primary, true),
            button(pos, PointerButton::Primary, false),
        ],
    );
}

/// A window tall enough for the palette and the hex field to show together while a swatch is
/// edited: at the usual height the column scrolls to the edit area, which hides the palette.
fn tall_window() -> Window {
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    window_sized(app, vec2(1240.0, 1100.0))
}

/// Replaces the text of the hex field.
fn type_hex(window: &mut Window, hex: &str) {
    window.get_by_role(Role::TextInput).click();
    window.run();
    window.key_press_modifiers(eframe::egui::Modifiers::COMMAND, Key::A);
    send(window, [Event::Text(hex.into())]);
}

fn shown(window: &Window, well: Well) -> Option<Rgb> {
    window.state().editor.session.brush_rgb(well)
}

fn palette_len(window: &Window) -> usize {
    window.state().editor.session.doc().palette.len()
}

fn color(window: &Window, id: u32) -> Rgb {
    let doc = window.state().editor.session.doc();
    doc.palette.get(ColorId(id)).unwrap()
}

fn click_label(window: &mut Window, label: &str) {
    window.get_by_label(label).click();
    window.run();
}

fn brush(window: &Window, well: Well) -> Option<ColorId> {
    window.state().editor.session.brush_entry(well)
}

#[test]
fn shared_color_edit_is_available_without_a_double_click() {
    let mut window = window();
    let id = brush(&window, Well::Glyph).unwrap();
    let original = color(&window, id.0);
    press(&mut window, &ToolText::EditSwatch.show());
    assert_eq!(window.state().editor.session.palette_edit(), Some(id));
    type_hex(&mut window, "1256ab");
    assert_eq!(color(&window, id.0), Rgb::new(0x12, 0x56, 0xab));
    press(&mut window, &CommonText::Cancel.show());
    assert_eq!(color(&window, id.0), original);
    assert!(!window.state().editor.session.can_undo());
}

#[test]
fn palette_clicks_color_the_active_well() {
    let mut window = window();
    press(&mut window, &swatch_name(ColorId(4)));
    assert_eq!(
        brush(&window, Well::Glyph),
        Some(ColorId(4)),
        "the glyph well starts active"
    );
    click_label(&mut window, &ToolText::WellBackground.show());
    press(&mut window, &swatch_name(ColorId(12)));
    assert_eq!(brush(&window, Well::Background), Some(ColorId(12)));
    assert_eq!(brush(&window, Well::Glyph), Some(ColorId(4)));
    click_label(&mut window, &ToolText::WellGlyph.show());
    right_click(&mut window, &swatch_name(ColorId(1)));
    assert_eq!(
        brush(&window, Well::Background),
        Some(ColorId(1)),
        "right-click is the background"
    );
    click_label(&mut window, &ToolText::NoBackground.show());
    assert_eq!(brush(&window, Well::Background), None);
}

#[test]
fn x_and_the_button_swap_the_colors() {
    let mut window = window();
    press(&mut window, &swatch_name(ColorId(4)));
    window.key_press(Key::X);
    window.run();
    assert_eq!(
        brush(&window, Well::Glyph),
        Some(ColorId(4)),
        "no background: nothing to swap"
    );
    right_click(&mut window, &swatch_name(ColorId(1)));
    window.key_press(Key::X);
    window.run();
    assert_eq!(brush(&window, Well::Glyph), Some(ColorId(1)));
    assert_eq!(brush(&window, Well::Background), Some(ColorId(4)));
    press(&mut window, &Action::SwapColors.label());
    assert_eq!(brush(&window, Well::Glyph), Some(ColorId(4)));
}

#[test]
fn x_is_a_letter_while_the_text_tool_types() {
    let mut window = window();
    right_click(&mut window, &swatch_name(ColorId(1)));
    let before = brush(&window, Well::Glyph);
    press(&mut window, &Action::Text.label());
    click(&mut window, 2, 2);
    window.key_press(Key::X);
    send(&mut window, [Event::Text("x".into())]);
    assert_eq!(char_at(&window, 2, 2), Some('x'));
    assert_eq!(brush(&window, Well::Glyph), before, "typing does not swap");
}

#[test]
fn the_palette_is_a_table_of_eight_columns() {
    let window = window();
    let at = |id: u32| window.get_by_label(&swatch_name(ColorId(id))).rect();
    assert!(
        (at(0).top() - at(7).top()).abs() < 0.5,
        "eight blocks share a row"
    );
    assert!(
        (at(0).left() - at(8).left()).abs() < 0.5,
        "the ninth starts the next row"
    );
    assert!(at(8).top() > at(0).top());
    assert!(
        (at(1).left() - at(0).right()).abs() < 0.5,
        "the blocks touch"
    );
}

#[test]
fn a_long_palette_scrolls_and_keeps_the_wells_in_view() {
    let mut window = window();
    for value in 0..300u32 {
        let rgb = Rgb::new(1, (value >> 8) as u8, value as u8);
        window.state_mut().editor.session.add_color(rgb);
    }
    window.run();
    let well = window.get_by_label(&ToolText::WellGlyph.show()).rect();
    assert!(
        well.bottom() <= 820.0,
        "the wells stay on screen: {}",
        well.bottom()
    );
    click_label(&mut window, &ToolText::WellBackground.show());
    assert_eq!(window.state().panels.colors.active, Well::Background);
}

#[test]
fn a_brush_without_a_glyph_still_shows_its_preview() {
    let mut window = window();
    press(&mut window, &FontsText::NoGlyph.to_string());
    right_click(&mut window, &swatch_name(ColorId(2)));
    assert!(
        window
            .query_by_label(&ToolText::BrushGlyph.show())
            .is_some()
    );
}

#[test]
fn the_picker_follows_the_active_well() {
    let mut window = window();
    assert_eq!(window.state().panels.colors.hex, "ffffff");
    right_click(&mut window, &swatch_name(ColorId(11)));
    click_label(&mut window, &ToolText::WellBackground.show());
    assert_eq!(
        window.state().panels.colors.hex,
        color(&window, 11).to_hex()
    );
}

#[test]
fn a_picked_color_is_free_until_the_first_stroke() {
    let mut window = window();
    let before = palette_len(&window);
    type_hex(&mut window, "123456");
    assert_eq!(
        shown(&window, Well::Glyph),
        Some(Rgb::new(0x12, 0x34, 0x56))
    );
    assert_eq!(
        palette_len(&window),
        before,
        "trying a color does not grow the palette"
    );
    click(&mut window, 2, 2);
    assert_eq!(palette_len(&window), before + 1);
    assert_eq!(color(&window, before as u32), Rgb::new(0x12, 0x34, 0x56));
}

#[test]
fn a_free_color_has_no_entry_until_a_block_is_chosen() {
    let mut window = window();
    type_hex(&mut window, "123456");
    let session = &window.state().editor.session;
    assert_eq!(session.brush_entry(Well::Glyph), None);
    assert_eq!(
        session.brush_rgb(Well::Glyph),
        Some(Rgb::new(0x12, 0x34, 0x56))
    );
    press(&mut window, &swatch_name(ColorId(4)));
    let session = &window.state().editor.session;
    assert_eq!(session.brush_entry(Well::Glyph), Some(ColorId(4)));
    assert_eq!(
        session.brush_rgb(Well::Glyph),
        session.doc().palette.get(ColorId(4))
    );
}

#[test]
fn the_hex_field_takes_pasted_codes_and_flags_the_rest() {
    let mut window = window();
    for good in ["#ABCDEF", "  abcdef  "] {
        type_hex(&mut window, good);
        assert_eq!(
            shown(&window, Well::Glyph),
            Some(Rgb::new(0xab, 0xcd, 0xef)),
            "{good}"
        );
        assert!(!window.state().panels.colors.hex_error);
        type_hex(&mut window, "000001");
    }
    for bad in ["abc", "12345g", "##abcdef"] {
        type_hex(&mut window, bad);
        assert!(window.state().panels.colors.hex_error, "{bad}");
        assert_eq!(
            shown(&window, Well::Glyph),
            Some(Rgb::new(0, 0, 1)),
            "{bad}"
        );
    }
}

#[test]
fn typing_in_the_hex_field_does_not_fire_shortcuts() {
    let mut window = window();
    press(&mut window, &Action::Line.label());
    window.get_by_role(Role::TextInput).click();
    window.run();
    window.key_press_modifiers(eframe::egui::Modifiers::COMMAND, Key::A);
    // Keys that are tool shortcuts when no text field has the focus.
    for key in [Key::E, Key::B, Key::U, Key::G, Key::F, Key::X] {
        window.key_press(key);
        window.run();
    }
    send(&mut window, [Event::Text("fedcba".into())]);
    assert_eq!(window.state().editor.session.tool, Tool::Line);
    assert_eq!(
        shown(&window, Well::Glyph),
        Some(Rgb::new(0xfe, 0xdc, 0xba))
    );
}

#[test]
fn plus_adds_the_picker_color_at_once() {
    let mut window = window();
    let before = palette_len(&window);
    type_hex(&mut window, "123456");
    click_label(&mut window, &ToolText::AddColor.show());
    assert_eq!(palette_len(&window), before + 1);
    assert_eq!(brush(&window, Well::Glyph), Some(ColorId(before as u32)));
}

#[test]
fn editing_a_swatch_recolors_live_and_is_one_undo_step() {
    let mut window = window();
    let white = brush(&window, Well::Glyph).unwrap();
    click(&mut window, 2, 2);
    double_click(&mut window, &swatch_name(white));
    assert_eq!(window.state().editor.session.palette_edit(), Some(white));
    assert!(window.query_by_label_contains("Editing swatch").is_some());
    type_hex(&mut window, "ff0000");
    assert_eq!(
        color(&window, white.0),
        Rgb::new(255, 0, 0),
        "live, before Done"
    );
    press(&mut window, &ToolText::EditDone.show());
    assert_eq!(window.state().editor.session.palette_edit(), None);
    window.state_mut().editor.session.undo();
    assert_eq!(color(&window, white.0), Rgb::new(255, 255, 255));
    assert_eq!(
        painted(&window),
        1,
        "the cell stays, only its color changed"
    );
    window.state_mut().editor.session.undo();
    assert_eq!(painted(&window), 0);
    assert!(!window.state().editor.session.can_undo());
}

#[test]
fn done_without_a_change_cancel_and_escape_leave_no_undo_step() {
    let mut window = window();
    let white = brush(&window, Well::Glyph).unwrap();
    double_click(&mut window, &swatch_name(white));
    press(&mut window, &ToolText::EditDone.show());
    assert!(!window.state().editor.session.can_undo());
    double_click(&mut window, &swatch_name(white));
    type_hex(&mut window, "ff0000");
    press(&mut window, &CommonText::Cancel.show());
    assert_eq!(color(&window, white.0), Rgb::new(255, 255, 255));
    double_click(&mut window, &swatch_name(white));
    type_hex(&mut window, "00ff00");
    // The first Escape leaves the hex field, the second one cancels the edit.
    window.key_press(Key::Escape);
    window.run();
    window.key_press(Key::Escape);
    window.run();
    assert_eq!(window.state().editor.session.palette_edit(), None);
    assert_eq!(color(&window, white.0), Rgb::new(255, 255, 255));
    assert!(!window.state().editor.session.can_undo());
}

#[test]
fn the_plus_block_finishes_a_swatch_edit_and_keeps_its_color() {
    let mut window = window();
    let white = brush(&window, Well::Glyph).unwrap();
    double_click(&mut window, &swatch_name(white));
    type_hex(&mut window, "123456");
    click_label(&mut window, &ToolText::AddColor.show());
    assert_eq!(window.state().editor.session.palette_edit(), None);
    assert_eq!(color(&window, white.0), Rgb::new(0x12, 0x34, 0x56));
    window.state_mut().editor.session.undo();
    assert_eq!(
        color(&window, white.0),
        Rgb::new(255, 255, 255),
        "the edit is one undo step"
    );
}

#[test]
fn a_right_click_on_another_block_finishes_a_swatch_edit_and_keeps_its_color() {
    let mut window = tall_window();
    let white = brush(&window, Well::Glyph).unwrap();
    double_click(&mut window, &swatch_name(white));
    type_hex(&mut window, "123456");
    right_click(&mut window, &swatch_name(ColorId(4)));
    assert_eq!(window.state().editor.session.palette_edit(), None);
    assert_eq!(color(&window, white.0), Rgb::new(0x12, 0x34, 0x56));
    assert_eq!(brush(&window, Well::Background), Some(ColorId(4)));
    window.state_mut().editor.session.undo();
    assert_eq!(color(&window, white.0), Rgb::new(255, 255, 255));
}

#[test]
fn escape_cancelling_a_swatch_edit_keeps_the_selection() {
    let mut window = window();
    window.state_mut().editor.session.select_all();
    let white = brush(&window, Well::Glyph).unwrap();
    double_click(&mut window, &swatch_name(white));
    assert_eq!(window.state().editor.session.palette_edit(), Some(white));
    window.key_press(Key::Escape);
    window.run();
    assert_eq!(window.state().editor.session.palette_edit(), None);
    assert!(
        window.state().editor.session.selection().is_some(),
        "the Escape was the edit's"
    );
    window.key_press(Key::Escape);
    window.run();
    assert_eq!(
        window.state().editor.session.selection(),
        None,
        "the next one deselects"
    );
}

#[test]
fn clicking_another_swatch_keeps_the_edit_then_acts_as_a_click() {
    let mut window = tall_window();
    let white = brush(&window, Well::Glyph).unwrap();
    double_click(&mut window, &swatch_name(white));
    type_hex(&mut window, "ff0000");
    press(&mut window, &swatch_name(ColorId(4)));
    assert_eq!(window.state().editor.session.palette_edit(), None);
    assert_eq!(color(&window, white.0), Rgb::new(255, 0, 0));
    assert_eq!(brush(&window, Well::Glyph), Some(ColorId(4)));
}

#[test]
fn the_picker_fits_the_color_column() {
    let window = window();
    let first = window.get_by_label(&swatch_name(ColorId(0))).rect();
    // The column is the width of the palette and the lane of its scroll bar.
    let (left, right) = (first.left(), first.left() + 152.0);
    let hex = window.get_by_role(Role::TextInput).rect();
    assert!(hex.right() <= right + 0.5, "hex field: {}", hex.right());
    for (name, height) in [
        (&ToolText::SaturationAndValue.show(), SQUARE_HEIGHT),
        (&ToolText::Hue.show(), STRIP_HEIGHT),
    ] {
        let rect = window.get_by_label(name).rect();
        assert!(rect.left() >= left - 0.5, "{name}: {rect:?}");
        assert!(rect.right() <= right + 0.5, "{name}: {rect:?}");
        assert!(rect.width() >= 151.5, "{name} fills the column: {rect:?}");
        assert!((rect.height() - height).abs() < 0.5, "{name}: {rect:?}");
    }
}

#[test]
fn the_picker_has_no_numeric_fields() {
    let window = window();
    let picker_left = window
        .get_by_label(&ToolText::SaturationAndValue.show())
        .rect()
        .left();
    let picker_right = window
        .get_by_label(&ToolText::SaturationAndValue.show())
        .rect()
        .right();
    assert!(
        !window.query_all_by_role(Role::SpinButton).any(|node| {
            let x = node.rect().center().x;
            x >= picker_left && x <= picker_right
        }),
        "hue, saturation, value and hex only"
    );
}

#[test]
fn clicking_the_square_picks_a_free_color_and_shows_its_hex() {
    let mut window = window();
    let before = palette_len(&window);
    let square = window
        .get_by_label(&ToolText::SaturationAndValue.show())
        .rect();
    // Three quarters of the way right and a quarter down: s = 0.75, v = 0.75.
    let at = square.left_top() + vec2(square.width() * 0.75, square.height() * 0.25);
    drag_points(&mut window, &[at]);
    let expected = Hsv {
        h: 0.0,
        s: 0.75,
        v: 0.75,
    }
    .to_rgb();
    assert_eq!(shown(&window, Well::Glyph), Some(expected));
    assert_eq!(window.state().panels.colors.hex, expected.to_hex());
    assert_eq!(brush(&window, Well::Glyph), None, "a free color");
    assert_eq!(palette_len(&window), before, "trying a color adds nothing");
}

/// Presses inside the square, then drags to `to`, which may lie outside: the picked position
/// stops at the edge of the square.
fn drag_in_square(window: &mut Window, to: impl FnOnce(Rect) -> Pos2) {
    let square = window
        .get_by_label(&ToolText::SaturationAndValue.show())
        .rect();
    drag_points(window, &[square.center(), to(square)]);
}

#[test]
fn dragging_in_the_square_follows_the_pointer_and_stops_at_its_edge() {
    let mut window = window();
    drag_in_square(&mut window, |square| square.right_top() + vec2(30.0, -30.0));
    assert_eq!(shown(&window, Well::Glyph), Some(Rgb::new(255, 0, 0)));
    assert_eq!(window.state().panels.colors.hsv.s, 1.0);
    drag_in_square(&mut window, |square| {
        square.center_bottom() + vec2(0.0, 30.0)
    });
    assert_eq!(shown(&window, Well::Glyph), Some(Rgb::new(0, 0, 0)));
}

#[test]
fn clicking_the_strip_changes_the_hue() {
    let mut window = window();
    type_hex(&mut window, "ff0000");
    window.get_by_label(&ToolText::Hue.show()).click();
    window.run();
    assert!((window.state().panels.colors.hsv.h - 0.5).abs() < 0.01);
    assert_eq!(shown(&window, Well::Glyph), Some(Rgb::new(0, 255, 255)));
    assert_eq!(window.state().panels.colors.hex, "00ffff");
}

#[test]
fn the_hue_survives_a_trip_through_grey() {
    let mut window = window();
    type_hex(&mut window, "ff0000");
    window.get_by_label(&ToolText::Hue.show()).click();
    window.run();
    // The left edge is grey whatever the hue.
    drag_in_square(&mut window, |square| square.left_center() - vec2(30.0, 0.0));
    let grey = shown(&window, Well::Glyph).unwrap();
    assert!(grey.r == grey.g && grey.g == grey.b, "{grey:?}");
    assert!((window.state().panels.colors.hsv.h - 0.5).abs() < 0.01);
    // Following a grey swatch from the palette does not reset it either.
    let swatch = (0..64)
        .map(ColorId)
        .find(|&id| {
            let rgb = color(&window, id.0);
            rgb.r == rgb.g && rgb.g == rgb.b
        })
        .expect("the palette has a grey");
    press(&mut window, &swatch_name(swatch));
    assert!((window.state().panels.colors.hsv.h - 0.5).abs() < 0.01);
    // Back to the square: the hue is still there.
    drag_in_square(&mut window, |square| square.right_top() + vec2(30.0, -30.0));
    assert_eq!(shown(&window, Well::Glyph), Some(Rgb::new(0, 255, 255)));
}

#[test]
fn picking_in_the_square_while_editing_a_swatch_recolors_it_live() {
    let mut window = window();
    let white = brush(&window, Well::Glyph).unwrap();
    double_click(&mut window, &swatch_name(white));
    drag_in_square(&mut window, |square| square.right_top() + vec2(30.0, -30.0));
    assert_ne!(color(&window, white.0), Rgb::new(255, 255, 255));
    assert_eq!(window.state().editor.session.palette_edit(), Some(white));
}

#[test]
fn a_short_window_scrolls_the_color_column() {
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    let mut window = window_sized(app, vec2(MIN_WINDOW[0], MIN_WINDOW[1]));
    window.get_by_role(Role::TextInput).scroll_to_me();
    window.run();
    let hex = window.get_by_role(Role::TextInput).rect();
    assert!(hex.bottom() <= MIN_WINDOW[1], "{}", hex.bottom());
}

#[test]
fn the_glyph_sheet_puts_a_glyph_on_the_brush() {
    let mut window = window();
    glyph_tab(&mut window, "Letters");
    press(&mut window, "Glyph A");
    click(&mut window, 3, 1);
    assert_eq!(char_at(&window, 3, 1), Some('A'));
    press(&mut window, &FontsText::NoGlyph.to_string());
    right_click(&mut window, &swatch_name(ColorId(2)));
    click(&mut window, 4, 1);
    let cell = window
        .state()
        .editor
        .session
        .doc()
        .cel(0, 0)
        .unwrap()
        .get(4, 1)
        .unwrap();
    assert_eq!(
        (cell.ink, cell.bg),
        (None, Some(ColorId(2))),
        "a background without a glyph"
    );
}

/// Whether `rect` lies within the color column: from its heading to the canvas.
fn in_color_column(window: &Window, rect: Rect) -> bool {
    let left = window.get_by_label("Colors").rect().left();
    let right = window.get_by_label("Canvas").rect().left();
    (left..right).contains(&rect.center().x)
}

/// The scroll bars of the color column: its own, and the palette's when it has one.
fn column_scroll_bars(window: &Window) -> Vec<Rect> {
    window
        .query_all_by_role(Role::ScrollBar)
        .map(|node| node.rect())
        .filter(|&rect| in_color_column(window, rect))
        .collect()
}

/// A column taller than the smallest window, and a palette longer than the default one: both
/// scroll.
fn column_and_palette_scroll() -> Window {
    let mut window = window_at(vec2(MIN_WINDOW[0], MIN_WINDOW[1]));
    for value in 0..60u8 {
        let session = &mut window.state_mut().editor.session;
        session.add_color(Rgb::new(1, 2, value));
    }
    window.run();
    assert_eq!(
        column_scroll_bars(&window).len(),
        2,
        "the column and the palette both scroll"
    );
    window
}

#[test]
fn no_widget_of_the_color_column_lies_under_a_scroll_bar() {
    let window = column_and_palette_scroll();
    let bars = column_scroll_bars(&window);
    let named = [
        ToolText::SaturationAndValue.to_string(),
        ToolText::Hue.to_string(),
        ToolText::BrushGlyph.to_string(),
    ];
    let covered: Vec<String> = window
        .query_all(By::new())
        .filter(|node| {
            let ak = node.accesskit_node();
            matches!(ak.role(), Role::Button | Role::TextInput)
                || ak.label().is_some_and(|label| named.contains(&label))
        })
        .filter(|node| node.accesskit_node().bounding_box().is_some())
        .filter(|node| in_color_column(&window, node.rect()))
        .filter(|node| {
            let rect = node.rect();
            bars.iter().any(|bar| rect.intersect(*bar).is_positive())
        })
        .map(|node| format!("{:?} {:?}", node.accesskit_node().label(), node.rect()))
        .collect();
    assert!(covered.is_empty(), "under a scroll bar: {covered:#?}");
}

#[test]
fn no_background_takes_the_click_while_the_column_scrolls() {
    let mut window = column_and_palette_scroll();
    right_click(&mut window, &swatch_name(ColorId(1)));
    assert_eq!(brush(&window, Well::Background), Some(ColorId(1)));
    window
        .get_by_label(&ToolText::NoBackground.show())
        .scroll_to_me();
    window.run();
    click_label(&mut window, &ToolText::NoBackground.show());
    assert_eq!(brush(&window, Well::Background), None);
}

#[test]
fn the_status_bar_tells_a_shared_swatch_edit_and_the_cells_it_changes() {
    let mut window = window();
    click(&mut window, 2, 2);
    press(&mut window, &ToolText::EditSwatch.show());
    let banner = ToolText::EditBanner.to_string();
    let told = window.get_by_label_contains(&banner);
    let ak = told.accesskit_node();
    let text = ak.label().or_else(|| ak.value()).unwrap_or_default();
    assert!(text.contains("1 cell uses this swatch"), "{text}");
    assert!(
        told.rect().top() > window.get_by_label("Add layer").rect().bottom(),
        "in the status bar, under the band of the layers: {:?}",
        told.rect()
    );
    press(&mut window, &ToolText::EditDone.show());
    assert!(
        window
            .query_by_label_contains(&ToolText::EditBanner.show())
            .is_none()
    );
}

/// The filled rectangles and the tinted images the last frame drew, with their fill or tint.
fn painted_rects(window: &Window) -> Vec<(Rect, Color32)> {
    fn collect(shape: &Shape, found: &mut Vec<(Rect, Color32)>) {
        match shape {
            Shape::Rect(rect) if rect.fill.a() > 0 => found.push((rect.rect, rect.fill)),
            Shape::Mesh(mesh) if !mesh.vertices.is_empty() => {
                found.push((mesh.calc_bounds(), mesh.vertices[0].color));
            }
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

/// The fills drawn within the brush glyph button, the biggest rectangle first.
fn glyph_button_fills(window: &Window) -> Vec<Color32> {
    glyph_button_rects(window)
        .into_iter()
        .map(|(_, fill)| fill)
        .collect()
}

/// The filled rectangles drawn inside the glyph button, largest first.
fn glyph_button_rects(window: &Window) -> Vec<(Rect, Color32)> {
    let button = window
        .get_by_label(&ToolText::BrushGlyph.show())
        .rect()
        .expand(0.5);
    let mut inside: Vec<_> = painted_rects(window)
        .into_iter()
        .filter(|(rect, _)| button.contains_rect(*rect))
        .collect();
    inside.sort_by(|a, b| b.0.area().total_cmp(&a.0.area()));
    inside
}

fn rgb_color(rgb: Rgb) -> Color32 {
    Color32::from_rgb(rgb.r, rgb.g, rgb.b)
}

/// Whether the last frame drew a blue outline around `square`.
fn outlined(window: &Window, square: Rect) -> bool {
    fn has(shape: &Shape, square: Rect) -> bool {
        match shape {
            Shape::Rect(rect) => {
                rect.fill.a() == 0
                    && rect.stroke.color == theme::BLUE
                    && square.expand(1.0).contains_rect(rect.rect)
                    && rect.rect.width() > square.width() - 3.0
            }
            Shape::Vec(shapes) => shapes.iter().any(|shape| has(shape, square)),
            _ => false,
        }
    }
    window
        .output()
        .shapes
        .iter()
        .any(|clipped| has(&clipped.shape, square))
}

fn a_glyph() -> GlyphId {
    GlyphId('A' as u32)
}

#[test]
fn the_front_square_is_the_glyph_color_and_the_back_one_the_background() {
    let mut window = window();
    let front = window.get_by_label(&ToolText::WellGlyph.show()).rect();
    let back = window.get_by_label(&ToolText::WellBackground.show()).rect();
    assert!(
        front.min.x < back.min.x && front.min.y < back.min.y,
        "the front square is up and left: {front:?} {back:?}"
    );
    assert!(front.intersects(back), "the squares overlap");
    assert_eq!(window.state().panels.colors.active, Well::Glyph);
    // The back square takes the clicks where the front one does not cover it.
    click_label(&mut window, &ToolText::WellBackground.show());
    assert_eq!(window.state().panels.colors.active, Well::Background);
    // The overlap belongs to the front square.
    let overlap = front.intersect(back).center();
    send(
        &mut window,
        [
            Event::PointerMoved(overlap),
            button(overlap, PointerButton::Primary, true),
            button(overlap, PointerButton::Primary, false),
        ],
    );
    assert_eq!(window.state().panels.colors.active, Well::Glyph);
}

#[test]
fn the_squares_show_their_colors_and_the_active_one_is_outlined() {
    let mut window = window();
    press(&mut window, &swatch_name(ColorId(4)));
    right_click(&mut window, &swatch_name(ColorId(12)));
    let glyph = rgb_color(color(&window, 4));
    let background = rgb_color(color(&window, 12));
    let front = window.get_by_label(&ToolText::WellGlyph.show()).rect();
    let back = window.get_by_label(&ToolText::WellBackground.show()).rect();
    let rects = painted_rects(&window);
    assert!(rects.contains(&(front, glyph)), "front square: {rects:?}");
    assert!(
        rects.contains(&(back, background)),
        "back square: {rects:?}"
    );
    assert!(outlined(&window, front), "the glyph square is outlined");
    assert!(!outlined(&window, back));
    click_label(&mut window, &ToolText::WellBackground.show());
    assert!(outlined(&window, back), "the background square is outlined");
    assert!(!outlined(&window, front));
}

#[test]
fn the_reading_line_names_both_colors() {
    let mut window = window();
    press(&mut window, &swatch_name(ColorId(4)));
    let hex = color(&window, 4).to_hex().to_uppercase();
    let read = |window: &Window| -> String {
        window
            .get_by_label_contains("\u{b7} Background")
            .accesskit_node()
            .value()
            .unwrap_or_default()
    };
    assert_eq!(
        read(&window),
        format!("Glyph #{hex} \u{b7} Background transparent")
    );
    right_click(&mut window, &swatch_name(ColorId(12)));
    let back = color(&window, 12).to_hex().to_uppercase();
    assert_eq!(
        read(&window),
        format!("Glyph #{hex} \u{b7} Background #{back}")
    );
}

#[test]
fn the_glyph_button_draws_the_glyph_in_its_color_on_the_background() {
    let mut window = window();
    // A font of 12 x 24 glyphs, as tall again as wide.
    let mut font = asciitect_core::Font::new(12, 24).unwrap();
    let glyph_id = GlyphId(35);
    let mut pixels = vec![false; 12 * 24];
    pixels[12 * 12 + 6] = true;
    font.insert(glyph_id, Some('#'), pixels).unwrap();
    let doc = asciitect_core::Document::new(8, 4, font).unwrap();
    window.state_mut().editor = Editor::new(doc);
    window.run();
    window.state_mut().editor.session.use_glyph(Some(glyph_id));
    press(&mut window, &swatch_name(ColorId(4)));
    right_click(&mut window, &swatch_name(ColorId(12)));
    let rects = glyph_button_rects(&window);
    let fills: Vec<_> = rects.iter().map(|(_, fill)| *fill).collect();
    let glyph = rgb_color(color(&window, 4));
    let background = rgb_color(color(&window, 12));
    let cell = rects
        .iter()
        .find(|(_, fill)| *fill == background)
        .map(|(rect, _)| *rect);
    assert!(cell.is_some(), "the background is painted: {fills:?}");
    assert!(fills.contains(&glyph), "the glyph is tinted: {fills:?}");
    // The background covers one cell as the image holds it, never a square padded around it.
    let font = &window.state().editor.session.doc().font;
    let cell = cell.unwrap();
    let ratio = font.cell_h() as f32 / font.cell_w() as f32;
    assert_ne!(
        font.cell_w(),
        font.cell_h(),
        "a font whose cells are not square"
    );
    assert!(
        (cell.height() / cell.width() - ratio).abs() < 1e-3,
        "the cell keeps the proportions of a {}x{} glyph: {cell:?}",
        font.cell_w(),
        font.cell_h()
    );
    let button = window.get_by_label(&ToolText::BrushGlyph.show()).rect();
    assert!(
        button.width() >= 56.0 && button.height() >= 56.0,
        "about 64 points: {button:?}"
    );
}

#[test]
fn the_glyph_button_shows_a_checkerboard_when_the_background_is_transparent() {
    let window = window();
    assert_eq!(
        window.state().editor.session.brush_entry(Well::Background),
        None
    );
    let fills = glyph_button_fills(&window);
    assert!(
        fills.contains(&theme::CARD) && fills.contains(&theme::CARD2),
        "{fills:?}"
    );
}

#[test]
fn clicking_the_glyph_button_opens_the_glyph_window_and_takes_the_request() {
    let mut window = window();
    assert!(!window.state().panels.glyph_window.is_open());
    press(&mut window, &ToolText::BrushGlyph.show());
    assert!(window.state().panels.glyph_window.is_open());
    assert!(
        !window.state().panels.colors.open_glyph_window,
        "the window cleared the request"
    );
    assert_eq!(
        window.state().panels.colors.active,
        Well::Glyph,
        "it picks no square"
    );
}

#[test]
fn reset_gives_a_white_glyph_on_no_background_and_keeps_the_brush_glyph() {
    let mut window = window();
    window.state_mut().editor.session.use_glyph(Some(a_glyph()));
    press(&mut window, &swatch_name(ColorId(4)));
    right_click(&mut window, &swatch_name(ColorId(12)));
    click_label(&mut window, &ToolText::WellBackground.show());
    let undoable = window.state().editor.session.can_undo();
    press(&mut window, &ToolText::ResetColors.show());
    let session = &window.state().editor.session;
    assert_eq!(
        session.brush_rgb(Well::Glyph),
        Some(Rgb::new(255, 255, 255))
    );
    assert_eq!(session.brush_rgb(Well::Background), None);
    assert_eq!(session.brush.glyph, Some(a_glyph()));
    assert_eq!(session.can_undo(), undoable, "not an undo step");
    assert_eq!(
        window.state().panels.colors.active,
        Well::Background,
        "the active square stays"
    );
}

#[test]
fn the_swap_button_exchanges_the_squares() {
    let mut window = window();
    press(&mut window, &swatch_name(ColorId(4)));
    right_click(&mut window, &swatch_name(ColorId(12)));
    press(&mut window, &Action::SwapColors.label());
    assert_eq!(brush(&window, Well::Glyph), Some(ColorId(12)));
    assert_eq!(brush(&window, Well::Background), Some(ColorId(4)));
}
