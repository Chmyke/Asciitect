use asciitect_core::{RectShape, SelectShape, TextShape, Tool, Turn};
use eframe::egui::{Event, Key, Modifiers};

use super::binding::{character, ctrl, ctrl_shift, digit, plain, shift};
use super::*;

fn resolve(key: Key, modifiers: Modifiers) -> Option<Action> {
    Keyboard::DESKTOP.resolve(key, modifiers)
}

fn key_of(key: Key, command: bool, shift: bool) -> Binding {
    Binding::Key {
        key,
        command,
        shift,
    }
}

fn bound(key: Option<Binding>) -> Binding {
    key.expect("a binding")
}

#[test]
fn the_table_is_in_the_order_of_the_actions() {
    for (index, action) in Action::ALL.iter().enumerate() {
        assert_eq!(*action as usize, index, "{action:?}");
        assert_eq!(action.keys(), action.default_keys());
    }
}

#[test]
fn every_action_has_a_unique_id_and_reads_back() {
    let mut seen = std::collections::HashSet::new();
    for action in Action::ALL {
        assert_eq!(Action::of_id(action.id()), Some(action), "{action:?}");
        assert!(seen.insert(action.id()), "{} twice", action.id());
    }
    assert_eq!(Action::of_id("nope"), None);
    assert_eq!(Action::GlyphColor3.id(), "glyph-color-3");
    assert_eq!(Action::BackgroundColor9.id(), "background-color-9");
}

#[test]
fn the_actions_are_grouped_in_the_order_of_the_groups() {
    let mut last = 0;
    for action in Action::ALL {
        let position = Group::ALL
            .iter()
            .position(|group| *group == action.group())
            .unwrap();
        assert!(position >= last, "{action:?} is out of its group's place");
        last = position;
    }
    for group in Group::ALL {
        assert!(
            Action::ALL.iter().any(|action| action.group() == group),
            "{group:?} is empty"
        );
    }
    assert_eq!(Action::Pencil.group(), Group::Tools);
    assert_eq!(Action::GlyphColor1.group(), Group::GlyphColor);
    assert_eq!(Action::CursorLeft.group(), Group::DrawWithKeys);
    assert_eq!(Action::Cut.group(), Group::Selection);
    assert_eq!(Action::NewFrame.group(), Group::Animation);
    assert_eq!(Action::Undo.group(), Group::FileEdit);
    assert_eq!(Action::CustomizeShortcuts.group(), Group::View);
}

#[test]
fn every_tool_has_an_icon_and_every_action_a_name_and_a_description() {
    for action in Action::ALL {
        if action.tool().is_some() {
            assert!(action.icon().is_some(), "{action:?}");
        }
        assert!(!action.label().is_empty(), "{action:?}");
        assert!(!action.what().is_empty(), "{action:?}");
    }
    assert_eq!(Action::GlyphColor3.label(), "Glyph color 3");
    assert_eq!(Action::BackgroundColor7.label(), "Background color 7");
}

#[test]
fn no_two_default_keys_collide() {
    let mut all: Vec<(Action, Binding)> = Vec::new();
    for action in Action::ALL {
        for binding in action.default_keys().into_iter().flatten() {
            all.push((action, binding));
            if action.derives_shift()
                && let Some(derived) = binding.shifted()
            {
                all.push((action, derived));
            }
        }
    }
    for (index, (action, binding)) in all.iter().enumerate() {
        for (other, same) in &all[index + 1..] {
            assert_ne!(binding, same, "{action:?} and {other:?}");
        }
    }
}

#[test]
fn the_new_actions_come_with_the_keys_of_the_scheme() {
    assert_eq!(Action::PickGlyph.default_keys(), [plain(Key::C), None]);
    assert_eq!(Action::GlyphWindow.default_keys(), [shift(Key::K), None]);
    for (index, action) in Action::GLYPH_COLORS.into_iter().enumerate() {
        let n = index as u8 + 1;
        assert_eq!(action.default_keys(), [digit(n, false), None], "{action:?}");
    }
    for (index, action) in Action::BACKGROUND_COLORS.into_iter().enumerate() {
        let n = index as u8 + 1;
        assert_eq!(action.default_keys(), [digit(n, true), None], "{action:?}");
    }
    assert_eq!(Action::NoBackground.default_keys(), [digit(0, true), None]);
    assert_eq!(Action::PreviousColor.default_keys(), [character('<'), None]);
    assert_eq!(Action::NextColor.default_keys(), [character('>'), None]);
    assert_eq!(Action::WriteGlyph.default_keys(), [plain(Key::F2), None]);
    assert_eq!(Action::WriteColor.default_keys(), [plain(Key::F3), None]);
    assert_eq!(
        Action::WriteBackground.default_keys(),
        [plain(Key::F4), None]
    );
    assert_eq!(
        Action::CursorLeft.default_keys(),
        [plain(Key::ArrowLeft), None]
    );
    assert_eq!(
        Action::PressRelease.default_keys(),
        [plain(Key::Enter), None]
    );
    assert_eq!(Action::PreviousFrame.default_keys(), [character(','), None]);
    assert_eq!(Action::NextFrame.default_keys(), [character('.'), None]);
    assert_eq!(Action::PlayPause.default_keys(), [shift(Key::Space), None]);
    assert_eq!(Action::NewFrame.default_keys(), [plain(Key::N), None]);
    assert_eq!(Action::LoopPlayback.default_keys(), [shift(Key::P), None]);
    assert_eq!(Action::NewLayer.default_keys(), [shift(Key::N), None]);
    assert_eq!(Action::OnionSkin.default_keys(), [shift(Key::O), None]);
    assert_eq!(
        Action::LayerAbove.default_keys(),
        [plain(Key::PageUp), None]
    );
    assert_eq!(
        Action::LayerBelow.default_keys(),
        [plain(Key::PageDown), None]
    );
    assert_eq!(Action::ToggleGrid.default_keys(), [shift(Key::G), None]);
    assert_eq!(Action::CustomizeShortcuts.default_keys(), [None, None]);
    assert_eq!(Action::SmallerBrush.default_keys(), [character('['), None]);
    assert_eq!(Action::LargerBrush.default_keys(), [character(']'), None]);
}

#[test]
fn redo_has_two_keys() {
    assert_eq!(
        Action::Redo.default_keys(),
        [ctrl(Key::Y), ctrl_shift(Key::Z)]
    );
    assert_eq!(Action::Redo.keys(), Action::Redo.default_keys());
    assert_eq!(Action::Help.default_keys(), [plain(Key::F1), None]);
    assert_eq!(Action::Shortcuts.default_keys(), [character('?'), None]);
    assert_eq!(Action::ToggleTimeline.default_keys(), [plain(Key::A), None]);
    assert_eq!(
        Action::ZoomIn.default_keys(),
        [plain(Key::Equals), character('+')]
    );
    assert_eq!(Action::ZoomOut.default_keys(), [plain(Key::Minus), None]);
    assert_eq!(Action::Settings.default_keys(), [ctrl(Key::Comma), None]);
}

#[test]
fn assign_refuses_a_held_key_and_names_its_holder() {
    // G is the Fill tool's.
    let g = bound(plain(Key::G));
    assert_eq!(
        assign(Action::ToggleGrid, 0, Some(g)),
        Err(Taken {
            action: Action::Fill,
            slot: 0,
            derived: false
        })
    );
    assert_eq!(Action::ToggleGrid.keys(), Action::ToggleGrid.default_keys());
    // The other slot of the same action does not get it either.
    assert_eq!(
        assign(Action::Fill, 1, Some(g)),
        Err(Taken {
            action: Action::Fill,
            slot: 0,
            derived: false
        })
    );
    // Its own slot may keep it, and a free key goes in.
    assert_eq!(assign(Action::Fill, 0, Some(g)), Ok(()));
    assert_eq!(assign(Action::Fill, 1, Some(bound(plain(Key::F9)))), Ok(()));
    assert_eq!(Action::Fill.keys(), [Some(g), plain(Key::F9)]);
    // A slot can be emptied.
    assert_eq!(assign(Action::Fill, 1, None), Ok(()));
    assert_eq!(Action::Fill.keys(), [Some(g), None]);
    reset_bindings();
}

#[test]
fn take_moves_the_key_and_leaves_the_holder_without_it() {
    let g = bound(plain(Key::G));
    take(Action::ToggleGrid, 0, g);
    assert_eq!(Action::Fill.keys(), [None, None]);
    assert_eq!(Action::ToggleGrid.keys()[0], Some(g));
    assert_eq!(
        holder(g),
        Some(Taken {
            action: Action::ToggleGrid,
            slot: 0,
            derived: false
        })
    );
    reset_bindings();
}

#[test]
fn a_derived_shift_key_is_taken() {
    let d = bound(plain(Key::F9));
    assert_eq!(assign(Action::CursorRight, 0, Some(d)), Ok(()));
    let shifted = key_of(Key::F9, false, true);
    assert_eq!(
        holder(shifted),
        Some(Taken {
            action: Action::CursorRight,
            slot: 0,
            derived: true
        })
    );
    // Nobody else may have the Shift variant.
    assert_eq!(
        assign(Action::Pencil, 0, Some(shifted)),
        Err(Taken {
            action: Action::CursorRight,
            slot: 0,
            derived: true
        })
    );
    // Taking it empties the slot of the cursor action, which then derives nothing.
    take(Action::Pencil, 0, shifted);
    assert_eq!(Action::CursorRight.keys(), [None, None]);
    assert_eq!(Action::Pencil.keys()[0], Some(shifted));
    reset_bindings();
}

#[test]
fn a_derived_key_cannot_sit_on_a_shift_variant_another_action_holds() {
    // Space is free, but Shift+Space plays: the cursor would derive onto it.
    let space = bound(plain(Key::Space));
    assert_eq!(
        assign(Action::CursorRight, 0, Some(space)),
        Err(Taken {
            action: Action::PlayPause,
            slot: 0,
            derived: false
        })
    );
    assert_eq!(assign(Action::Eraser, 0, Some(space)), Ok(()));
    reset_bindings();
}

#[test]
fn reset_gives_one_action_back_its_defaults() {
    assert_eq!(assign(Action::Redo, 0, None), Ok(()));
    assert_eq!(assign(Action::Redo, 1, Some(bound(plain(Key::F9)))), Ok(()));
    assert!(!is_default(Action::Redo));
    assert_eq!(assign(Action::Pencil, 0, None), Ok(()));
    reset(Action::Redo);
    assert!(is_default(Action::Redo));
    assert_eq!(Action::Redo.keys(), Action::Redo.default_keys());
    // The others are left as they were.
    assert_eq!(Action::Pencil.keys(), [None, None]);
    reset_bindings();
}

#[test]
fn reset_leaves_a_slot_empty_when_another_action_holds_the_default() {
    take(Action::Pencil, 0, bound(plain(Key::G)));
    reset(Action::Fill);
    assert_eq!(Action::Fill.keys(), [None, None]);
    assert_eq!(Action::Pencil.keys()[0], plain(Key::G));
    reset_bindings();
}

#[test]
fn reset_bindings_gives_all_back() {
    assert_eq!(assign(Action::Help, 0, Some(bound(plain(Key::F9)))), Ok(()));
    take(Action::Pencil, 0, bound(plain(Key::G)));
    assert!(Action::ALL.iter().any(|action| !is_default(*action)));
    reset_bindings();
    for action in Action::ALL {
        assert!(is_default(action), "{action:?}");
    }
}

#[test]
fn a_changed_key_is_acted_on_shown_and_taken_back_from_the_browser() {
    let f9 = plain(Key::F9);
    assert_eq!(assign(Action::Help, 0, f9), Ok(()));
    assert_eq!(resolve(Key::F9, Modifiers::NONE), Some(Action::Help));
    assert_eq!(resolve(Key::F1, Modifiers::NONE), None);
    assert_eq!(Action::Help.tip(), "Help: opens the help menu (F9)");
    assert!(belongs_to_page(Key::F9, Modifiers::NONE, false));
    assert!(!belongs_to_page(Key::F1, Modifiers::NONE, false));
    // A key another action has is refused; none at all is allowed.
    assert_eq!(
        assign(Action::Help, 0, ctrl(Key::S)),
        Err(Taken {
            action: Action::Save,
            slot: 0,
            derived: false
        })
    );
    assert_eq!(assign(Action::Help, 0, None), Ok(()));
    assert_eq!(Action::Help.tip(), "Help: opens the help menu");
    // The tooltip tells the first key there is: the second one when the first is gone.
    assert_eq!(assign(Action::Shortcuts, 1, plain(Key::F8)), Ok(()));
    assert_eq!(assign(Action::Shortcuts, 0, None), Ok(()));
    assert_eq!(
        Action::Shortcuts.tip(),
        "Keyboard shortcuts: lists every key and every mouse gesture (F8)"
    );
    reset_bindings();
    assert_eq!(resolve(Key::F1, Modifiers::NONE), Some(Action::Help));
}

#[test]
fn every_tool_has_an_action() {
    let tools: Vec<Tool> = Action::ALL.iter().filter_map(|a| a.tool()).collect();
    for tool in [
        Tool::Pencil,
        Tool::Eraser,
        Tool::Rect,
        Tool::Ellipse,
        Tool::Fill,
        Tool::Gradient,
        Tool::Picker,
        Tool::Select,
        Tool::Text,
        Tool::Reference,
        Tool::MoveLayer,
    ] {
        assert!(tools.contains(&tool), "{tool:?}");
    }
}

#[test]
fn modifiers_must_match_exactly() {
    assert_eq!(resolve(Key::Z, Modifiers::COMMAND), Some(Action::Undo));
    assert_eq!(resolve(Key::Z, Modifiers::NONE), None);
    assert_eq!(resolve(Key::B, Modifiers::NONE), Some(Action::Pencil));
    assert_eq!(resolve(Key::B, Modifiers::COMMAND), None);
    assert_eq!(
        resolve(Key::B, Modifiers::SHIFT),
        Some(Action::ColorToBackground)
    );
    assert_eq!(resolve(Key::B, Modifiers::ALT), None);
    assert_eq!(resolve(Key::S, Modifiers::COMMAND), Some(Action::Save));
    let shift = Modifiers::COMMAND | Modifiers::SHIFT;
    assert_eq!(resolve(Key::S, shift), Some(Action::SaveAs));
    let real_ctrl = Modifiers::CTRL | Modifiers::COMMAND;
    assert_eq!(resolve(Key::Y, real_ctrl), Some(Action::Redo));
    assert_eq!(resolve(Key::Z, shift), Some(Action::Redo));
    assert_eq!(resolve(Key::X, Modifiers::NONE), Some(Action::SwapColors));
    assert_eq!(resolve(Key::X, Modifiers::COMMAND), Some(Action::Cut));
}

#[test]
fn backspace_resolves_to_delete_when_nothing_else_uses_it() {
    for browser in [false, true] {
        for mac in [false, true] {
            let keyboard = Keyboard { browser, mac };
            assert_eq!(
                keyboard.resolve(Key::Backspace, Modifiers::NONE),
                Some(Action::Delete),
                "{keyboard:?}"
            );
            // Only the bare key is the Delete key of a Mac; Ctrl+Backspace is not Delete.
            for modifiers in [
                Modifiers::COMMAND,
                // The real Ctrl key of a Mac, which `command` does not name there.
                Modifiers::CTRL,
                Modifiers::SHIFT,
                Modifiers::COMMAND | Modifiers::SHIFT,
                Modifiers::ALT,
            ] {
                assert_eq!(
                    keyboard.resolve(Key::Backspace, modifiers),
                    None,
                    "{keyboard:?} {modifiers:?}"
                );
            }
        }
    }
}

#[test]
fn backspace_follows_a_key_of_its_own_before_it_falls_back_to_delete() {
    assert_eq!(assign(Action::Pencil, 0, plain(Key::Backspace)), Ok(()));
    assert_eq!(
        resolve(Key::Backspace, Modifiers::NONE),
        Some(Action::Pencil)
    );
    assert_eq!(resolve(Key::Delete, Modifiers::NONE), Some(Action::Delete));
    reset_bindings();
    assert_eq!(
        resolve(Key::Backspace, Modifiers::NONE),
        Some(Action::Delete)
    );
}

#[test]
fn tooltips_name_the_action_and_its_key() {
    assert_eq!(
        Action::Undo.tip(),
        "Undo: takes back the last change (Ctrl+Z)"
    );
    assert_eq!(
        Action::Pencil.tip(),
        "Pencil: paints the brush cell by cell (B)"
    );
    assert_eq!(Action::Ellipse.tip(), "Ellipse: draws an ellipse (O)");
    assert_eq!(
        Action::ZoomIn.tip(),
        "Zoom in: shows the drawing bigger (=)"
    );
    assert_eq!(describe(key_of(Key::S, true, true)), "Ctrl+Shift+S");
    assert_eq!(
        Action::SaveAs.tip(),
        "Save as: writes the drawing to a new file (Ctrl+Shift+S)"
    );
}

#[test]
fn bindings_of_the_three_kinds_are_written_as_the_person_reads_them() {
    assert_eq!(describe(bound(digit(1, false))), "1");
    assert_eq!(describe(bound(digit(3, true))), "Shift+3");
    assert_eq!(describe(bound(character('#'))), "#");
    assert_eq!(describe(bound(character('<'))), "<");
    assert_eq!(describe(bound(plain(Key::PageUp))), "Page Up");
    assert_eq!(describe(bound(plain(Key::PageDown))), "Page Down");
    assert_eq!(describe(bound(ctrl(Key::Comma))), "Ctrl+,");
    assert_eq!(describe(bound(shift(Key::Space))), "Shift+Space");
    let mac = Keyboard {
        browser: false,
        mac: true,
    };
    assert_eq!(mac.describe(bound(ctrl_shift(Key::Z))), "Cmd+Shift+Z");
    assert_eq!(mac.describe(bound(digit(3, true))), "Shift+3");
    assert_eq!(
        Action::GlyphColor3.tip(),
        "Glyph color 3: paints the glyph with color 3 of the palette (3)"
    );
    assert_eq!(
        Action::PreviousFrame.tip(),
        "Previous frame: shows the frame before (,)"
    );
}

#[test]
fn the_page_keeps_its_shortcuts_from_the_browser() {
    // F1 and Ctrl+E are the browser's own (help site, address-bar search).
    assert!(belongs_to_page(Key::F1, Modifiers::NONE, false));
    assert!(belongs_to_page(Key::E, Modifiers::COMMAND, true));
    assert!(belongs_to_page(Key::Z, Modifiers::COMMAND, true));
    assert!(belongs_to_page(
        Key::Z,
        Modifiers::COMMAND | Modifiers::SHIFT,
        true
    ));
    // The browser keeps Ctrl+N and Ctrl+Shift+S, which a page cannot take.
    assert!(!belongs_to_page(Key::N, Modifiers::COMMAND, true));
    assert!(!belongs_to_page(
        Key::S,
        Modifiers::COMMAND | Modifiers::SHIFT,
        true
    ));
    // Named keys of the table without a modifier.
    assert!(belongs_to_page(Key::Delete, Modifiers::NONE, false));
    assert!(belongs_to_page(Key::Escape, Modifiers::NONE, false));
    assert!(belongs_to_page(Key::PageUp, Modifiers::NONE, false));
    // Backspace erases like Delete, so the browser does not also go back a page.
    assert!(belongs_to_page(Key::Backspace, Modifiers::NONE, false));
    assert!(!belongs_to_page(Key::Backspace, Modifiers::COMMAND, false));
    // Clipboard keys stay with the browser so that copy, cut and paste events are born.
    for key in [Key::C, Key::X, Key::V] {
        assert!(!belongs_to_page(key, Modifiers::COMMAND, true), "{key:?}");
    }
    // Plain characters stay with the browser: a text field needs the text they produce.
    for key in [Key::B, Key::E, Key::L, Key::X, Key::Equals, Key::Minus] {
        assert!(!belongs_to_page(key, Modifiers::NONE, true), "{key:?}");
    }
    // Keys outside the table are never taken.
    assert!(!belongs_to_page(Key::Q, Modifiers::COMMAND, true));
    assert!(!belongs_to_page(Key::F5, Modifiers::NONE, false));
    assert!(!belongs_to_page(Key::F1, Modifiers::ALT, false));
}

#[test]
fn the_desktop_table_has_not_moved() {
    assert_eq!(Keyboard::DESKTOP.first_key(Action::New), ctrl(Key::N));
    assert!(Keyboard::DESKTOP.offers(Action::SaveAs));
    assert_eq!(Keyboard::DESKTOP.actions().count(), Action::ALL.len());
    assert_eq!(
        Keyboard::DESKTOP.resolve(Key::N, Modifiers::COMMAND),
        Some(Action::New)
    );
    assert_eq!(Action::New.tip(), "New: starts a new drawing (Ctrl+N)");
    assert_eq!(
        Action::SaveAs.tip(),
        "Save as: writes the drawing to a new file (Ctrl+Shift+S)"
    );
}

#[test]
fn in_a_page_new_has_no_key_and_save_as_does_not_exist() {
    let page = Keyboard::BROWSER;
    assert_eq!(page.keys(Action::New), [None, None]);
    assert_eq!(page.first_key(Action::New), None);
    assert_eq!(page.tip(Action::New), "New: starts a new drawing");
    assert!(!page.offers(Action::SaveAs));
    assert_eq!(page.keys(Action::SaveAs), [None, None]);
    assert!(!page.actions().any(|action| action == Action::SaveAs));
    assert!(page.actions().any(|action| action == Action::New));
    assert_eq!(page.actions().count(), Action::ALL.len() - 1);
    // The keys the browser keeps are in no action's hands; the others of the action stay.
    assert_eq!(page.keys(Action::Fonts), [None, None]);
    assert_eq!(page.keys(Action::DeleteLayer), [None, None]);
    assert_eq!(page.keys(Action::NewLayer), [shift(Key::N), None]);
    assert_eq!(page.keys(Action::Redo), Action::Redo.default_keys());
    // The keys that are not offered resolve to nothing; the others still do.
    assert_eq!(page.resolve(Key::N, Modifiers::COMMAND), None);
    assert_eq!(
        page.resolve(Key::S, Modifiers::COMMAND | Modifiers::SHIFT),
        None
    );
    assert_eq!(page.resolve(Key::S, Modifiers::COMMAND), Some(Action::Save));
    assert_eq!(
        page.tip(Action::Save),
        "Save: writes the drawing to its file (Ctrl+S)"
    );
    // No two actions of the page share a key.
    let keys: Vec<Binding> = page
        .actions()
        .flat_map(|action| page.keys(action))
        .flatten()
        .collect();
    for (index, key) in keys.iter().enumerate() {
        assert!(!keys[index + 1..].contains(key), "{key:?}");
    }
}

#[test]
fn on_a_mac_the_command_key_is_called_cmd() {
    let mac = Keyboard {
        browser: false,
        mac: true,
    };
    assert_eq!(
        mac.tip(Action::Undo),
        "Undo: takes back the last change (Cmd+Z)"
    );
    assert_eq!(
        mac.tip(Action::SaveAs),
        "Save as: writes the drawing to a new file (Cmd+Shift+S)"
    );
    assert_eq!(
        mac.tip(Action::Pencil),
        "Pencil: paints the brush cell by cell (B)",
        "no Ctrl to rename"
    );
    assert_eq!(mac.tip(Action::Help), "Help: opens the help menu (F1)");
    let page = Keyboard {
        browser: true,
        mac: true,
    };
    assert_eq!(
        page.tip(Action::Export),
        "Export…: makes a PNG, a GIF or a text file of the drawing (Cmd+E)"
    );
    assert_eq!(page.tip(Action::New), "New: starts a new drawing");
}

#[test]
fn the_turns_take_shift_and_leave_the_plain_letters_alone() {
    for (key, action, turn) in [
        (Key::H, Action::FlipHorizontal, Turn::FlipHorizontal),
        (Key::V, Action::FlipVertical, Turn::FlipVertical),
        (Key::R, Action::RotateRight, Turn::RotateRight),
        (Key::L, Action::RotateLeft, Turn::RotateLeft),
    ] {
        assert_eq!(resolve(key, Modifiers::SHIFT), Some(action), "{key:?}");
        assert_eq!(action.turn(), Some(turn), "{action:?}");
    }
    // Shift+L turns; L and R alone is nothing.
    assert_eq!(resolve(Key::L, Modifiers::NONE), None);
    assert_eq!(resolve(Key::R, Modifiers::NONE), None);
    // H alone shows or hides the reference.
    assert_eq!(
        resolve(Key::H, Modifiers::NONE),
        Some(Action::ToggleReference)
    );
    assert_eq!(resolve(Key::H, Modifiers::COMMAND | Modifiers::SHIFT), None);
    assert_eq!(
        Action::FlipHorizontal.tip(),
        "Flip horizontally: mirrors the selection left to right (Shift+H)"
    );
    assert_eq!(
        Action::FlipVertical.tip(),
        "Flip vertically: mirrors the selection top to bottom (Shift+V)"
    );
    assert_eq!(
        Action::RotateRight.tip(),
        "Rotate right: turns the selection a quarter clockwise (Shift+R)"
    );
    assert_eq!(
        Action::RotateLeft.tip(),
        "Rotate left: turns the selection a quarter counterclockwise (Shift+L)"
    );
    assert_eq!(Action::Copy.turn(), None);
    // A page leaves a Shift+letter to the browser, like every plain character.
    assert!(!belongs_to_page(Key::H, Modifiers::SHIFT, true));
}

#[test]
fn the_brackets_shrink_and_grow_the_brush_by_their_character() {
    assert_eq!(Keyboard::DESKTOP.typed("["), Some(Action::SmallerBrush));
    assert_eq!(Keyboard::DESKTOP.typed("]"), Some(Action::LargerBrush));
    assert_eq!(Keyboard::DESKTOP.typed("+"), Some(Action::ZoomIn));
    assert_eq!(Keyboard::DESKTOP.typed("<"), Some(Action::PreviousColor));
    assert_eq!(Keyboard::DESKTOP.typed(","), Some(Action::PreviousFrame));
    assert_eq!(Keyboard::DESKTOP.typed("?"), Some(Action::Shortcuts));
    // A sign nobody holds, a letter, and a longer text are none.
    assert_eq!(Keyboard::DESKTOP.typed("#"), None);
    assert_eq!(Keyboard::DESKTOP.typed("b"), None);
    assert_eq!(Keyboard::DESKTOP.typed("[]"), None);
    assert_eq!(Keyboard::DESKTOP.typed(""), None);
    // The key alone is no sign: the sign is read from the text it types (see `hits`).
    assert_eq!(resolve(Key::OpenBracket, Modifiers::NONE), None);
    assert_eq!(resolve(Key::Comma, Modifiers::NONE), None);
    assert_eq!(resolve(Key::OpenBracket, Modifiers::ALT), None);
    // With Ctrl, the brackets move the layer: never the brush.
    assert_eq!(
        resolve(Key::OpenBracket, Modifiers::COMMAND),
        Some(Action::MoveLayerDown)
    );
    assert_eq!(Action::SmallerBrush.brush_step(), Some(-1));
    assert_eq!(Action::LargerBrush.brush_step(), Some(1));
    assert_eq!(Action::Pencil.brush_step(), None);
    assert_eq!(
        Action::SmallerBrush.tip(),
        "Smaller brush: shrinks the brush or the line by one ([)"
    );
    assert_eq!(
        Action::LargerBrush.tip(),
        "Larger brush: grows the brush or the line by one (])"
    );
    // A page leaves a plain character to the browser, which a text field needs.
    assert!(!belongs_to_page(Key::OpenBracket, Modifiers::NONE, true));
    // A sign that moved to another action is that action's.
    take(Action::Pencil, 0, Binding::Char('['));
    assert_eq!(Keyboard::DESKTOP.typed("["), Some(Action::Pencil));
    assert_eq!(Action::SmallerBrush.keys(), [None, None]);
    reset_bindings();
}

#[test]
fn the_four_turns_come_in_the_order_of_the_core() {
    let turns: Vec<Turn> = Action::ALL.iter().filter_map(|a| a.turn()).collect();
    assert_eq!(turns, Turn::ALL);
    let position = |action| Action::ALL.iter().position(|a| *a == action).unwrap();
    assert_eq!(
        position(Action::FlipHorizontal) + 3,
        position(Action::RotateLeft),
        "the four turns stand side by side"
    );
}

#[test]
fn m_q_and_w_choose_select_with_one_of_its_variants() {
    for (key, action, shape, tip) in [
        (
            Key::M,
            Action::Select,
            SelectShape::Rect,
            "Rectangle selection: picks a rectangle of cells (M)",
        ),
        (
            Key::Q,
            Action::Lasso,
            SelectShape::Lasso,
            "Lasso: picks the cells inside a free outline (Q)",
        ),
        (
            Key::W,
            Action::Wand,
            SelectShape::Wand,
            "Magic wand: picks the like cells that touch (W)",
        ),
    ] {
        assert_eq!(resolve(key, Modifiers::NONE), Some(action), "{key:?}");
        assert_eq!(action.tool(), Some(Tool::Select), "{action:?}");
        assert_eq!(action.select_shape(), Some(shape), "{action:?}");
        assert_eq!(Action::of_select_shape(shape), action);
        assert_eq!(action.tip(), tip);
    }
    assert_eq!(Action::Pencil.select_shape(), None);
    // The three stand together, in the order of the menu, where Select stood.
    let position = |action| Action::ALL.iter().position(|a| *a == action).unwrap();
    assert_eq!(position(Action::Select) + 1, position(Action::Lasso));
    assert_eq!(position(Action::Lasso) + 1, position(Action::Wand));
    assert_eq!(position(Action::Wand) + 1, position(Action::Text));
    // A page leaves the plain letters to the browser, which a text field needs.
    assert!(!belongs_to_page(Key::Q, Modifiers::NONE, true));
    assert!(!belongs_to_page(Key::W, Modifiers::NONE, true));
}

#[test]
fn u_chooses_the_plain_rectangle_and_k_the_box() {
    assert_eq!(resolve(Key::U, Modifiers::NONE), Some(Action::Rect));
    assert_eq!(resolve(Key::K, Modifiers::NONE), Some(Action::BoxTool));
    for (action, shape) in [
        (Action::Rect, RectShape::Plain),
        (Action::BoxTool, RectShape::Box),
    ] {
        assert_eq!(action.tool(), Some(Tool::Rect), "{action:?}");
        assert_eq!(action.rect_shape(), Some(shape), "{action:?}");
    }
    assert_eq!(Action::Ellipse.rect_shape(), None);
    assert_eq!(
        Action::BoxTool.tip(),
        "Box: draws a frame in box-drawing glyphs (K)"
    );
    // A page leaves the plain letter to the browser, which a text field needs.
    assert!(!belongs_to_page(Key::K, Modifiers::NONE, true));
}

#[test]
fn t_chooses_text_in_cells_and_j_big_letters() {
    assert_eq!(resolve(Key::T, Modifiers::NONE), Some(Action::Text));
    assert_eq!(resolve(Key::J, Modifiers::NONE), Some(Action::BigLetters));
    for (action, shape) in [
        (Action::Text, TextShape::Cells),
        (Action::BigLetters, TextShape::Big),
        (Action::BigPixels, TextShape::Pixels),
    ] {
        assert_eq!(action.tool(), Some(Tool::Text), "{action:?}");
        assert_eq!(action.text_shape(), Some(shape), "{action:?}");
        assert_eq!(Action::of_text_shape(shape), action);
    }
    assert_eq!(Action::Pencil.text_shape(), None);
    assert_eq!(
        Action::BigLetters.tip(),
        "Big letters: writes big letters in a FIGlet font (J)"
    );
    assert_eq!(
        Action::BigPixels.tip(),
        "Big pixels: writes big letters made of blocks"
    );
    // The three stand together, in the order of the menu, where Text stood.
    let position = |action| Action::ALL.iter().position(|a| *a == action).unwrap();
    assert_eq!(position(Action::Text) + 1, position(Action::BigLetters));
    assert_eq!(
        position(Action::BigLetters) + 1,
        position(Action::BigPixels)
    );
    // A page leaves the plain letter to the browser, which a text field needs.
    assert!(!belongs_to_page(Key::J, Modifiers::NONE, true));
}

#[test]
fn d_chooses_the_gradient() {
    assert_eq!(resolve(Key::D, Modifiers::NONE), Some(Action::Gradient));
    assert_eq!(resolve(Key::D, Modifiers::COMMAND), Some(Action::Deselect));
    assert_eq!(Action::Gradient.tool(), Some(Tool::Gradient));
    assert_eq!(
        Action::Gradient.tip(),
        "Gradient: paints a ramp of glyphs (D)"
    );
    // A page leaves the plain letter to the browser, which a text field needs.
    assert!(!belongs_to_page(Key::D, Modifiers::NONE, true));
}

#[test]
fn ctrl_comma_is_settings() {
    assert_eq!(
        resolve(Key::Comma, Modifiers::COMMAND),
        Some(Action::Settings)
    );
}

#[test]
fn the_page_takes_a_key_from_the_browser_exactly_when_its_own_table_owns_it() {
    for action in Action::ALL {
        for binding in action.keys().into_iter().flatten() {
            // Digits and signs are not read by their key: the browser keeps them.
            let Binding::Key {
                key,
                command,
                shift,
            } = binding
            else {
                continue;
            };
            let modifiers = Modifiers {
                command,
                shift,
                ..Modifiers::NONE
            };
            // The named keys are not characters; every other key of the table is.
            let character = !matches!(
                key,
                Key::F1
                    | Key::F2
                    | Key::F3
                    | Key::F4
                    | Key::Delete
                    | Key::Escape
                    | Key::Enter
                    | Key::Space
                    | Key::Home
                    | Key::End
                    | Key::PageUp
                    | Key::PageDown
                    | Key::ArrowLeft
                    | Key::ArrowRight
                    | Key::ArrowUp
                    | Key::ArrowDown
            );
            let clipboard = matches!(action, Action::Cut | Action::Copy | Action::Paste);
            let in_page_table = Keyboard::BROWSER.keys(action).contains(&Some(binding));
            let expected = in_page_table && !clipboard && (command || !character);
            assert_eq!(
                belongs_to_page(key, modifiers, character),
                expected,
                "{action:?}"
            );
        }
    }
}

#[test]
fn binding_text_round_trips() {
    let digit = |digit, shift| Binding::Digit { digit, shift };
    for binding in [
        bound(plain(Key::F2)),
        bound(plain(Key::PageUp)),
        bound(ctrl(Key::S)),
        bound(ctrl_shift(Key::S)),
        bound(shift(Key::ArrowLeft)),
        bound(plain(Key::Equals)),
        digit(3, false),
        digit(0, true),
        Binding::Char('#'),
        Binding::Char('|'),
        Binding::Char('+'),
        Binding::Char(':'),
    ] {
        let text = binding.to_text();
        assert_eq!(Binding::from_text(&text), Some(binding), "{text}");
    }
    assert_eq!(bound(ctrl_shift(Key::S)).to_text(), "ctrl+shift+s");
    assert_eq!(bound(plain(Key::PageUp)).to_text(), "pageup");
    assert_eq!(digit(3, true).to_text(), "shift+digit:3");
    assert_eq!(Binding::Char('#').to_text(), "char:#");
    for bad in [
        "",
        "??",
        "digit:10",
        "digit:x",
        "digit:03",
        "ctrl+digit:3",
        "char:",
        "char:ab",
    ] {
        assert_eq!(Binding::from_text(bad), None, "{bad}");
    }
}

#[test]
fn every_key_round_trips_through_its_text() {
    for key in Key::ALL.iter().copied() {
        let binding = key_of(key, false, false);
        assert_eq!(
            Binding::from_text(&binding.to_text()),
            Some(binding),
            "{key:?}"
        );
    }
}

#[test]
fn reset_of_swapped_slots_gives_the_defaults() {
    let [first, second] = Action::Redo.default_keys();
    assert_eq!(assign(Action::Redo, 0, None), Ok(()));
    assert_eq!(assign(Action::Redo, 1, first), Ok(()));
    assert_eq!(assign(Action::Redo, 0, second), Ok(()));
    assert_eq!(Action::Redo.keys(), [second, first]);
    reset(Action::Redo);
    assert_eq!(Action::Redo.keys(), [first, second]);
    reset_bindings();
}

#[test]
fn apply_gives_back_what_overrides_took() {
    assert_eq!(
        assign(Action::ToggleGrid, 0, Some(bound(plain(Key::F9)))),
        Ok(())
    );
    take(Action::Pencil, 0, bound(plain(Key::G)));
    let changed = overrides();
    assert!(changed.0.iter().any(|(action, _)| *action == Action::Fill));
    reset_bindings();
    assert!(overrides().0.is_empty());
    apply(&changed);
    assert_eq!(overrides(), changed);
    reset_bindings();
}

#[test]
fn apply_lets_two_actions_swap_their_keys() {
    let (b, g) = (bound(plain(Key::B)), bound(plain(Key::G)));
    let swapped = Overrides(vec![
        (Action::Pencil, [Some(g), None]),
        (Action::Fill, [Some(b), None]),
    ]);
    apply(&swapped);
    assert_eq!(Action::Pencil.keys()[0], Some(g));
    assert_eq!(Action::Fill.keys()[0], Some(b));
    reset_bindings();
}

fn press(key: Key, physical: Option<Key>, modifiers: Modifiers) -> Event {
    Event::Key {
        key,
        physical_key: physical,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

fn text(text: &str) -> Event {
    Event::Text(text.to_owned())
}

fn actions(events: &[Event]) -> Vec<Action> {
    Keyboard::DESKTOP
        .hits(events)
        .into_iter()
        .map(|hit| hit.action)
        .collect()
}

#[test]
fn shift_3_is_background_3_not_grid() {
    let events = [
        press(Key::Num3, Some(Key::Num3), Modifiers::SHIFT),
        text("#"),
    ];
    let hits = Keyboard::DESKTOP.hits(&events);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].action, Action::BackgroundColor3);
    assert!(!hits[0].shifted);
}

#[test]
fn azerty_ampersand_is_glyph_color_1() {
    // The key types `&`, which egui does not name: it gives the key of that position.
    let events = [
        press(Key::Num1, Some(Key::Num1), Modifiers::NONE),
        text("&"),
    ];
    assert_eq!(actions(&events), [Action::GlyphColor1]);
    // Shift on that key types `1`: the background.
    let events = [
        press(Key::Num1, Some(Key::Num1), Modifiers::SHIFT),
        text("1"),
    ];
    assert_eq!(actions(&events), [Action::BackgroundColor1]);
}

#[test]
fn azerty_six_is_color_6_not_zoom_out() {
    let events = [
        press(Key::Minus, Some(Key::Num6), Modifiers::NONE),
        text("-"),
    ];
    assert_eq!(actions(&events), [Action::GlyphColor6]);
    // The minus of the keypad has no top-row position: the zoom.
    let events = [press(Key::Minus, None, Modifiers::NONE), text("-")];
    assert_eq!(actions(&events), [Action::ZoomOut]);
}

#[test]
fn a_bound_sign_alone_resolves_by_its_character() {
    let events = [
        press(Key::Comma, Some(Key::Comma), Modifiers::SHIFT),
        text("<"),
    ];
    assert_eq!(actions(&events), [Action::PreviousColor]);
    let events = [
        press(Key::Comma, Some(Key::Comma), Modifiers::NONE),
        text(","),
    ];
    assert_eq!(actions(&events), [Action::PreviousFrame]);
    // A press with no text after it (a page) acts as the sign on its key, once.
    let events = [press(Key::Comma, Some(Key::Comma), Modifiers::NONE)];
    assert_eq!(actions(&events), [Action::PreviousFrame]);
}

#[test]
fn shift_and_period_choose_a_color_not_a_frame() {
    let events = [
        press(Key::Period, Some(Key::Period), Modifiers::SHIFT),
        text(">"),
    ];
    assert_eq!(actions(&events), [Action::NextColor]);
    // Without its text, a Shift press says nothing: the key is not the sign.
    let events = [press(Key::Period, Some(Key::Period), Modifiers::SHIFT)];
    assert_eq!(actions(&events), []);
}

#[test]
fn ctrl_comma_press_is_settings() {
    let events = [press(Key::Comma, Some(Key::Comma), Modifiers::COMMAND)];
    assert_eq!(actions(&events), [Action::Settings]);
}

#[test]
fn the_cursor_keys_with_shift_are_the_by_eight_variant() {
    let hits = Keyboard::DESKTOP.hits(&[press(Key::ArrowLeft, None, Modifiers::SHIFT)]);
    assert_eq!(
        hits,
        [Hit {
            action: Action::CursorLeft,
            shifted: true,
            event: 0
        }]
    );
    let hits = Keyboard::DESKTOP.hits(&[press(Key::ArrowLeft, None, Modifiers::NONE)]);
    assert!(!hits[0].shifted);
    let hits = Keyboard::DESKTOP.hits(&[press(Key::Enter, None, Modifiers::SHIFT)]);
    assert_eq!(
        (hits[0].action, hits[0].shifted),
        (Action::PressRelease, true)
    );
    // A key that derives nothing is not run by an added Shift.
    assert_eq!(actions(&[press(Key::F2, None, Modifiers::SHIFT)]), []);
}

#[test]
fn text_with_no_press_and_two_presses_with_two_texts() {
    assert_eq!(actions(&[text("]")]), [Action::LargerBrush]);
    let events = [
        press(Key::CloseBracket, Some(Key::CloseBracket), Modifiers::NONE),
        text("]"),
        press(Key::CloseBracket, Some(Key::CloseBracket), Modifiers::NONE),
        text("]"),
    ];
    assert_eq!(actions(&events), [Action::LargerBrush, Action::LargerBrush]);
    // AltGr (Ctrl and Alt) writes `[` once; its digit position does not run a colour.
    let altgr = Modifiers::CTRL | Modifiers::ALT;
    let events = [press(Key::Num5, Some(Key::Num5), altgr), text("[")];
    assert_eq!(actions(&events), [Action::SmallerBrush]);
}

#[test]
fn a_press_that_resolved_swallows_one_text_of_the_frame() {
    // The letter C picks a glyph and its `c` is not read again as a sign or anything else.
    let events = [
        press(Key::C, Some(Key::C), Modifiers::NONE),
        text("c"),
        text(","),
    ];
    assert_eq!(actions(&events), [Action::PickGlyph, Action::PreviousFrame]);
}

#[test]
fn a_character_binding_never_takes_a_key_from_the_page() {
    assert!(!belongs_to_page(Key::Comma, Modifiers::NONE, true));
    assert!(!belongs_to_page(Key::Period, Modifiers::SHIFT, true));
    assert!(!belongs_to_page(Key::Num3, Modifiers::SHIFT, true));
}

#[test]
fn a_keypad_navigation_key_with_numlock_off_is_the_key_not_the_digit() {
    // egui reports the physical key of the keypad's 8 for ArrowUp when NumLock is off.
    let press = |key, physical| {
        vec![Event::Key {
            key,
            physical_key: Some(physical),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]
    };
    let hits = Keyboard::DESKTOP.hits(&press(Key::ArrowUp, Key::Num8));
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].action, Action::CursorUp);
    // With NumLock on, the same physical key is the digit.
    let hits = Keyboard::DESKTOP.hits(&press(Key::Num8, Key::Num8));
    assert_eq!(hits[0].action, Action::GlyphColor8);
    for (key, physical, action) in [
        (Key::Home, Key::Num7, Action::FirstFrame),
        (Key::End, Key::Num1, Action::LastFrame),
    ] {
        let hits = Keyboard::DESKTOP.hits(&press(key, physical));
        assert_eq!(hits[0].action, action, "{key:?}");
    }
}

#[test]
fn only_a_press_that_types_swallows_a_text_event() {
    // An arrow types nothing: the "[" text of the same frame is still a sign of its own.
    let events = [
        Event::Key {
            key: Key::ArrowUp,
            physical_key: Some(Key::ArrowUp),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        },
        Event::Text("[".to_owned()),
    ];
    let actions: Vec<_> = Keyboard::DESKTOP
        .hits(&events)
        .into_iter()
        .map(|hit| hit.action)
        .collect();
    assert_eq!(actions, [Action::CursorUp, Action::SmallerBrush]);
}
