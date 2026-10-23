use crate::common::*;
use asciitect_app::App;
use asciitect_app::colors::swatch_name;
use asciitect_app::editor::Editor;
use asciitect_app::layout::{GLYPHS_WIDTH, MIN_WINDOW};
use asciitect_app::shortcuts::Action;
use asciitect_core::{Channel, ColorId, Tool};
use asciitect_text::{BarText, Phrase, ToolText};
use eframe::egui::accesskit::{Role, Toggled};
use eframe::egui::{Event, PointerButton, Rect, vec2};
use egui_kittest::kittest::{NodeT, Queryable};

fn click_label(window: &mut Window, label: &str) {
    window.get_by_label(label).click();
    window.run();
}

#[test]
fn the_writes_toggles_change_the_mask_and_keep_one_on() {
    let mut window = window();
    click_label(&mut window, &ToolText::WritesGlyph.show());
    click_label(&mut window, &ToolText::WritesBackground.show());
    let mask = window.state().editor.session.mask();
    assert!(mask.has(Channel::Color));
    assert!(!mask.has(Channel::Glyph));
    assert!(!mask.has(Channel::Background));
    click_label(&mut window, &ToolText::WritesColor.show());
    let mask = window.state().editor.session.mask();
    assert!(mask.has(Channel::Color), "the last channel stays on");
    assert!(!mask.has(Channel::Glyph) && !mask.has(Channel::Background));
}

#[test]
fn the_toggles_tell_whether_their_channel_is_on() {
    let mut window = window();
    let state =
        |window: &Window, label: &str| window.get_by_label(label).accesskit_node().toggled();
    for label in [
        &ToolText::WritesGlyph.show(),
        &ToolText::WritesColor.show(),
        &ToolText::WritesBackground.show(),
    ] {
        assert_eq!(state(&window, label), Some(Toggled::True), "{label}");
    }
    click_label(&mut window, &ToolText::WritesGlyph.show());
    assert_eq!(
        state(&window, &ToolText::WritesGlyph.show()),
        Some(Toggled::False)
    );
    assert_eq!(
        state(&window, &ToolText::WritesColor.show()),
        Some(Toggled::True)
    );
}

#[test]
fn the_fill_choices_stay_and_are_greyed_until_fill_is_on_a_button() {
    let mut window = window();
    let greyed = |window: &Window| {
        [
            &ToolText::FillTouching.show(),
            &ToolText::FillEverywhere.show(),
            &ToolText::FillAllFrames.show(),
        ]
        .map(|label| window.get_by_label(label).accesskit_node().is_disabled())
    };
    assert_eq!(greyed(&window), [true; 3]);
    window.state_mut().perform(Action::Fill);
    window.run();
    // All frames still waits for Everywhere.
    assert_eq!(greyed(&window), [false, false, true]);
    window.state_mut().perform(Action::Pencil);
    window.run();
    assert_eq!(greyed(&window), [true; 3]);
    assert!(window.state_mut().editor.session.set_right_tool(Tool::Fill));
    window.run();
    assert_eq!(greyed(&window), [false, false, true]);
}

/// The widgets of the line of the tool options.
fn options() -> [String; 8] {
    [
        ToolText::WritesGlyph.to_string(),
        ToolText::WritesBackground.to_string(),
        ToolText::FillTouching.to_string(),
        ToolText::FillEverywhere.to_string(),
        ToolText::FillAllFrames.to_string(),
        ToolText::Filled.to_string(),
        ToolText::MirrorLeftRight.to_string(),
        ToolText::MirrorTopBottom.to_string(),
    ]
}

/// The first widget of a group of the tool options, the word before its choices.
fn group_label(window: &Window, name: &str) -> Rect {
    window.get_by_role_and_label(Role::Label, name).rect()
}

/// Writes, Fill, Filled and Mirror tell how the painting tools work: they sit above the drawing,
/// in the part of the window that shows it, whatever the width of the window. The line breaks
/// between its groups when they do not fit side by side, and then neither line holds a
/// separator there.
#[test]
fn writes_and_fill_hold_above_the_canvas_at_every_window_width() {
    let widths = (0..).map(|n| MIN_WINDOW[0] + 40.0 * n as f32);
    let mut sizes: Vec<_> = widths
        .take_while(|width| *width <= 1300.0)
        .map(|width| vec2(width, USUAL_SIZE.y))
        .collect();
    sizes.push(vec2(MIN_WINDOW[0], MIN_WINDOW[1]));
    let (mut wrapped, mut together) = (0, 0);
    for size in sizes {
        let window = window_at(size);
        let canvas = window.get_by_label("Canvas").rect();
        // What lies further right is under the glyph panel, and the central panel clips it.
        let shown_until = size.x - GLYPHS_WIDTH;
        assert!(
            canvas.right() <= shown_until,
            "the canvas ends at {} where the glyph panel starts, at {size:?}",
            canvas.right()
        );
        for label in options() {
            let rect = window.get_by_label(&label).rect();
            assert!(
                rect.bottom() <= canvas.top(),
                "{label} above the canvas at {size:?}"
            );
            assert!(
                rect.left() >= canvas.left() && rect.right() <= shown_until,
                "{label} within the width of the canvas at {size:?}: {rect:?} {canvas:?}"
            );
        }
        // The first widget of each group, in the order of the line.
        let groups = [
            window
                .get_by_label(
                    &ToolText::BrushShape {
                        name: ToolText::BrushRound.show().into_owned(),
                    }
                    .show(),
                )
                .rect(),
            group_label(&window, &ToolText::Writes.show()),
            group_label(&window, &ToolText::Fill.show()),
            window.get_by_label(&ToolText::Filled.show()).rect(),
            window
                .get_by_label(&ToolText::MirrorLeftRight.show())
                .rect(),
        ];
        let mut separators_owed = 0;
        for pair in groups.windows(2) {
            let (before, group) = (pair[0], pair[1]);
            // On one line two groups are centred on the same row; a broken line puts the next
            // a row lower, which is more than 16 points.
            if group.center().y - before.center().y > 16.0 {
                wrapped += 1;
                assert_eq!(
                    group.left(),
                    groups[0].left(),
                    "a group starts its line at {size:?}"
                );
            } else {
                together += 1;
                separators_owed += 1;
                assert!(group.left() > before.right(), "side by side at {size:?}");
            }
        }
        assert_eq!(
            separators_over_the_canvas(&window),
            separators_owed,
            "one separator between groups on a line, none where it breaks, at {size:?}"
        );
    }
    assert!(
        wrapped > 0 && together > 0,
        "{wrapped} breaks, {together} lines"
    );
}

/// How many separators were drawn between the top of the tool options and the canvas.
fn separators_over_the_canvas(window: &Window) -> usize {
    let top = window
        .get_by_label(
            &ToolText::BrushShape {
                name: ToolText::BrushRound.show().into_owned(),
            }
            .show(),
        )
        .rect()
        .top();
    let plus = window.get_by_label(&ToolText::BrushLarger.show()).rect();
    let canvas = window.get_by_label("Canvas").rect().top();
    vertical_lines(window)
        .into_iter()
        // A separator is as high as its row, a little more than the toggle at the top of it.
        .filter(|&(_, from, to)| from >= top - 4.0 && to <= canvas + 1.0)
        // Not the upright stroke of the plus of the brush size.
        .filter(|&(x, _, _)| !plus.x_range().contains(x))
        .count()
}

#[test]
fn everywhere_and_all_frames_drive_the_session_fill() {
    let mut window = window();
    window.state_mut().perform(Action::Fill);
    window.run();
    assert!(
        window
            .get_by_label(&ToolText::FillAllFrames.show())
            .accesskit_node()
            .is_disabled(),
        "All frames waits for Everywhere"
    );
    click_label(&mut window, &ToolText::FillEverywhere.show());
    assert!(window.state().editor.session.fill.everywhere);
    assert!(
        !window
            .get_by_label(&ToolText::FillAllFrames.show())
            .accesskit_node()
            .is_disabled()
    );
    click_label(&mut window, &ToolText::FillAllFrames.show());
    assert!(window.state().editor.session.fill.all_frames);
    click_label(&mut window, &ToolText::FillTouching.show());
    assert!(!window.state().editor.session.fill.everywhere);
}

#[test]
fn color_alone_on_the_eraser_says_so_in_the_status_bar() {
    let mut window = window();
    click(&mut window, 4, 4);
    click_label(&mut window, &ToolText::WritesGlyph.show());
    click_label(&mut window, &ToolText::WritesBackground.show());
    window.state_mut().perform(Action::Eraser);
    window.run();
    assert!(
        window
            .query_by_label(&BarText::ErasesNothing.to_string())
            .is_none(),
        "not yet"
    );
    click(&mut window, 4, 4);
    assert!(
        window
            .query_by_label(&BarText::ErasesNothing.to_string())
            .is_some()
    );
    assert_eq!(char_at(&window, 4, 4), Some('#'), "nothing was erased");
    click_label(&mut window, &ToolText::WritesGlyph.show());
    assert!(
        window
            .query_by_label(&BarText::ErasesNothing.to_string())
            .is_none()
    );
}

#[test]
fn the_erase_notice_does_not_linger_in_an_unrelated_context() {
    let mut window = window();
    window
        .state_mut()
        .editor
        .session
        .set_right_tool(Tool::Pencil);
    click(&mut window, 4, 4);
    click_label(&mut window, &ToolText::WritesGlyph.show());
    click_label(&mut window, &ToolText::WritesBackground.show());
    window.state_mut().perform(Action::Eraser);
    window.run();
    click(&mut window, 4, 4);
    assert!(
        window
            .query_by_label(&BarText::ErasesNothing.to_string())
            .is_some()
    );
    window.state_mut().perform(Action::Pencil);
    window.run();
    assert!(
        window
            .query_by_label(&BarText::ErasesNothing.to_string())
            .is_none(),
        "the pencil erases nothing, so the notice is out of place"
    );
    window.state_mut().perform(Action::Eraser);
    window.run();
    assert!(
        window
            .query_by_label(&BarText::ErasesNothing.to_string())
            .is_none(),
        "coming back to the eraser does not revive it"
    );
    click(&mut window, 4, 4);
    assert!(
        window
            .query_by_label(&BarText::ErasesNothing.to_string())
            .is_some()
    );
    // An undo, a layer switch and a tool switch each end it; coming back does not revive it.
    window.state_mut().editor.session.undo();
    window.run();
    assert!(
        window
            .query_by_label(&BarText::ErasesNothing.to_string())
            .is_none(),
        "undo"
    );

    let mut window = crate::common::window();
    window
        .state_mut()
        .editor
        .session
        .set_right_tool(Tool::Pencil);
    window.state_mut().editor.session.insert_layer().unwrap();
    window.state_mut().editor.session.set_layer(0);
    click_label(&mut window, &ToolText::WritesGlyph.show());
    click_label(&mut window, &ToolText::WritesBackground.show());
    window.state_mut().perform(Action::Eraser);
    window.run();
    click(&mut window, 4, 4);
    assert!(
        window
            .query_by_label(&BarText::ErasesNothing.to_string())
            .is_some()
    );
    window.state_mut().editor.session.set_layer(1);
    window.run();
    assert!(
        window
            .query_by_label(&BarText::ErasesNothing.to_string())
            .is_none(),
        "layer"
    );
    window.state_mut().editor.session.set_layer(0);
    window.run();
    assert!(
        window
            .query_by_label(&BarText::ErasesNothing.to_string())
            .is_none(),
        "and back"
    );
}

#[test]
fn the_erase_notice_fits_the_status_line_of_the_smallest_window() {
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    let mut window = window_sized(app, vec2(MIN_WINDOW[0], MIN_WINDOW[1]));
    // The toggles lie below the visible foot of the column at this size: set the mask directly.
    let session = &mut window.state_mut().editor.session;
    session.toggle_channel(Channel::Glyph);
    session.toggle_channel(Channel::Background);
    window.state_mut().perform(Action::Eraser);
    window.run();
    click(&mut window, 4, 4);
    let notice = window
        .get_by_label(&BarText::ErasesNothing.to_string())
        .rect();
    assert!(notice.right() <= MIN_WINDOW[0], "{}", notice.right());
    assert!(notice.bottom() <= MIN_WINDOW[1], "{}", notice.bottom());
}

/// The status bar reminders, as the labels the window shows.
fn reminders() -> Vec<String> {
    [
        BarText::WritesGlyphOnly,
        BarText::WritesColorOnly,
        BarText::WritesBackgroundOnly,
        BarText::WritesGlyphAndColor,
        BarText::WritesGlyphAndBackground,
        BarText::WritesColorAndBackground,
        BarText::FillEverywhereInFrame,
        BarText::FillEverywhereInEveryFrame,
    ]
    .iter()
    .map(ToString::to_string)
    .collect()
}

#[test]
fn the_default_settings_show_no_reminder_in_the_status_bar() {
    let mut window = window();
    window.state_mut().perform(Action::Fill);
    window.run();
    for text in reminders() {
        assert!(window.query_by_label(&text).is_none(), "{text}");
    }
}

#[test]
fn an_unusual_setting_is_reminded_in_the_status_bar_and_forgotten_with_it() {
    let mut window = window();
    click_label(&mut window, &ToolText::WritesColor.show());
    click_label(&mut window, &ToolText::WritesBackground.show());
    assert!(
        window
            .query_by_label(&BarText::WritesGlyphOnly.to_string())
            .is_some()
    );
    click_label(&mut window, &ToolText::WritesColor.show());
    click_label(&mut window, &ToolText::WritesBackground.show());
    assert!(
        window
            .query_by_label(&BarText::WritesGlyphOnly.to_string())
            .is_none()
    );
    window.state_mut().perform(Action::Fill);
    window.run();
    click_label(&mut window, &ToolText::FillEverywhere.show());
    assert!(
        window
            .query_by_label(&BarText::FillEverywhereInFrame.to_string())
            .is_some()
    );
    click_label(&mut window, &ToolText::FillAllFrames.show());
    assert!(
        window
            .query_by_label(&BarText::FillEverywhereInEveryFrame.to_string())
            .is_some()
    );
    assert!(
        window
            .query_by_label(&BarText::FillEverywhereInFrame.to_string())
            .is_none()
    );
    window.state_mut().perform(Action::Pencil);
    window.run();
    assert!(
        window
            .query_by_label(&BarText::FillEverywhereInEveryFrame.to_string())
            .is_none(),
        "Fill is on no button"
    );
}

#[test]
fn the_reminders_fit_the_status_line_of_the_smallest_window() {
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    let mut window = window_sized(app, vec2(MIN_WINDOW[0], MIN_WINDOW[1]));
    // The toggles lie below the visible foot of the column at this size: set the settings
    // directly, which is what the reminder is for.
    let session = &mut window.state_mut().editor.session;
    session.toggle_channel(Channel::Color);
    session.fill.everywhere = true;
    session.fill.all_frames = true;
    window.state_mut().perform(Action::Fill);
    window.run();
    window.event(Event::PointerMoved(cell_center(&window, 4, 4)));
    window.run();
    for text in [
        BarText::WritesGlyphAndBackground,
        BarText::FillEverywhereInEveryFrame,
    ] {
        let text = text.to_string();
        let rect = window.get_by_label(&text).rect();
        assert!(rect.right() <= MIN_WINDOW[0], "{text}: {}", rect.right());
        assert!(rect.bottom() <= MIN_WINDOW[1], "{text}: {}", rect.bottom());
    }
    // With the eraser notice too, the fill reminder still fits and Color only gives way.
    let session = &mut window.state_mut().editor.session;
    session.toggle_channel(Channel::Color);
    session.toggle_channel(Channel::Glyph);
    session.toggle_channel(Channel::Background);
    assert!(session.set_right_tool(Tool::Fill));
    window.state_mut().perform(Action::Eraser);
    window.run();
    click(&mut window, 4, 4);
    assert!(
        window
            .query_by_label(&BarText::ErasesNothing.to_string())
            .is_some()
    );
    assert!(
        window
            .query_by_label(&BarText::WritesColorOnly.to_string())
            .is_none()
    );
    for text in [BarText::ErasesNothing, BarText::FillEverywhereInEveryFrame] {
        let text = text.to_string();
        let rect = window.get_by_label(&text).rect();
        assert!(rect.right() <= MIN_WINDOW[0], "{text}: {}", rect.right());
    }
}

#[test]
fn a_swatch_edit_shows_its_area_and_the_hex_field_without_scrolling() {
    for fill in [false, true] {
        for by_double_click in [false, true] {
            let mut window = window();
            if fill {
                window.state_mut().perform(Action::Fill);
                window.run();
            }
            if by_double_click {
                let name = swatch_name(ColorId(0));
                let pos = window.get_by_label(&name).rect().center();
                send(
                    &mut window,
                    [
                        Event::PointerMoved(pos),
                        button(pos, PointerButton::Primary, true),
                        button(pos, PointerButton::Primary, false),
                        button(pos, PointerButton::Primary, true),
                        button(pos, PointerButton::Primary, false),
                    ],
                );
            } else {
                window
                    .get_by_role_and_label(Role::Button, "Edit shared swatch")
                    .click();
                window.run();
            }
            assert!(window.state().editor.session.palette_edit().is_some());
            let canvas = window.get_by_label("Canvas").rect();
            let hex = window.get_by_role(Role::TextInput).rect();
            let done = window
                .get_by_role_and_label(Role::Button, &ToolText::EditDone.show())
                .rect();
            let case = format!("fill {fill}, double-click {by_double_click}");
            for (name, rect) in [("hex field", hex), ("Done", done)] {
                assert!(
                    rect.top() >= canvas.top(),
                    "{name} above the column: {case}"
                );
                assert!(
                    rect.bottom() <= canvas.bottom(),
                    "{name} below the column: {case}"
                );
            }
        }
    }
}
