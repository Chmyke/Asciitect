//! The shortcuts window (?) as a sheet of four columns: every offered action once, with the
//! live keys, at the smallest window in both languages, with a search that dims and moves
//! nothing, and the mouse gestures behind their button.

use crate::common::*;
use asciitect_app::dialogs::Dialog;
use asciitect_app::layout::MIN_WINDOW;
use asciitect_app::shortcut_sheet::{Row, dimmed, rows};
use asciitect_app::shortcuts::{Action, Binding, Group, Keyboard, assign, reset_bindings};
use asciitect_text::{Lang, with_lang};
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, Modifiers, Pos2, Rect, vec2};
use egui_kittest::kittest::{By, NodeT, Queryable};

fn open_sheet(window: &mut Window) {
    window.state_mut().perform(Action::Shortcuts);
    window.run();
}

fn all_rows(keys: Keyboard) -> Vec<Row> {
    Group::ALL
        .into_iter()
        .flat_map(|group| rows(keys, group))
        .collect()
}

fn smallest() -> eframe::egui::Vec2 {
    vec2(MIN_WINDOW[0], MIN_WINDOW[1])
}

#[test]
fn the_sheet_shows_every_offered_action_once() {
    for keys in [Keyboard::DESKTOP, Keyboard::BROWSER] {
        let mut shown: Vec<Action> = all_rows(keys)
            .iter()
            .flat_map(|row| row.actions.clone())
            .collect();
        let before = shown.len();
        shown.sort_by_key(|action| action.id());
        shown.dedup();
        assert_eq!(shown.len(), before, "no action twice: {keys:?}");
        // The entries of a menu (help, selection) that have no key are reached through it.
        let mut offered: Vec<Action> = keys
            .actions()
            .filter(|action| {
                let in_a_menu = asciitect_app::help_menu::ENTRIES.contains(action)
                    || asciitect_app::selection_menu::ENTRIES.contains(action);
                !(in_a_menu && keys.first_key(*action).is_none())
            })
            .collect();
        offered.sort_by_key(|action| action.id());
        assert_eq!(shown, offered, "every offered action: {keys:?}");
    }
}

#[test]
fn a_menu_entry_given_a_key_joins_the_sheet() {
    let listed = || {
        all_rows(Keyboard::DESKTOP)
            .iter()
            .any(|row| row.actions.contains(&Action::About))
    };
    assert!(!listed(), "no key, no line");
    assert_eq!(assign(Action::About, 0, Some(digits_rebound())), Ok(()));
    assert!(listed(), "a key, a line");
    reset_bindings();
}

/// How many labels say `text`, in the whole window.
fn count(window: &Window, text: &str) -> usize {
    window
        .query_all_by_role_and_label(Role::Label, text)
        .count()
}

#[test]
fn every_line_of_the_sheet_is_drawn_once() {
    let mut window = window();
    let rows = all_rows(Keyboard::DESKTOP);
    // The window behind the sheet may say the same word (Fill, Pencil): count what the sheet adds.
    let behind: Vec<usize> = rows.iter().map(|row| count(&window, &row.label)).collect();
    open_sheet(&mut window);
    for (row, behind) in rows.iter().zip(behind) {
        assert_eq!(
            count(&window, &row.label),
            behind + 1,
            "{} is drawn once",
            row.label
        );
    }
}

#[test]
fn the_sheet_shows_the_live_keys() {
    let y = Binding::Key {
        key: Key::Y,
        command: false,
        shift: false,
    };
    assert_eq!(assign(Action::Pencil, 0, Some(y)), Ok(()));
    let mut window = window();
    open_sheet(&mut window);
    let cap = window.get_by_role_and_label(Role::Label, "Y").rect();
    let name = window.get_by_role_and_label(Role::Label, "Pencil").rect();
    assert!(
        (cap.center().y - name.center().y).abs() < 2.0,
        "Y stands on the line of the Pencil"
    );
    assert!(
        window.query_by_role_and_label(Role::Label, "B").is_none(),
        "the old key is gone"
    );
    reset_bindings();
}

#[test]
fn an_action_without_a_key_shows_a_lone_dash() {
    assert_eq!(assign(Action::Pencil, 0, None), Ok(()));
    let mut window = window();
    open_sheet(&mut window);
    let name = window.get_by_role_and_label(Role::Label, "Pencil").rect();
    assert!(
        window
            .query_all_by_role_and_label(Role::Label, "-")
            .any(|dash| {
                (dash.rect().center().y - name.center().y).abs() < 2.0
                    && dash.rect().right() < name.left()
            }),
        "a dash stands before the Pencil"
    );
    reset_bindings();
}

fn label_rects(window: &Window) -> Vec<(String, Rect)> {
    window
        .query_all(By::new().role(Role::Label))
        .map(|node| {
            (
                node.accesskit_node()
                    .label()
                    .or_else(|| node.accesskit_node().value())
                    .unwrap_or_default(),
                node.rect(),
            )
        })
        .collect()
}

/// The labels the sheet adds to the window behind it.
fn added(before: &[(String, Rect)], window: &Window) -> Vec<(String, Rect)> {
    label_rects(window)
        .into_iter()
        .filter(|label| !before.contains(label))
        .collect()
}

#[test]
fn the_sheet_fits_at_the_smallest_window_without_scrolling() {
    for lang in [Lang::En, Lang::Fr] {
        with_lang(lang, || {
            let mut window = window_at(smallest());
            let behind = label_rects(&window);
            open_sheet(&mut window);
            let screen = Rect::from_min_size(Pos2::ZERO, smallest());
            let sheet = added(&behind, &window);
            for row in all_rows(Keyboard::DESKTOP) {
                let found: Vec<_> = sheet
                    .iter()
                    .filter(|(name, _)| *name == row.label)
                    .collect();
                assert_eq!(found.len(), 1, "{lang:?}: {}", row.label);
            }
            let kept = screen.shrink(8.0);
            for (name, rect) in &sheet {
                assert!(
                    kept.contains_rect(*rect),
                    "{lang:?}: {name} lies inside the window: {rect:?}"
                );
            }
            for node in window.query_all(By::new().role(Role::Button)) {
                let name = node.accesskit_node().label().unwrap_or_default();
                if ["Close", "Mouse", "Souris"].contains(&name.as_str()) {
                    assert!(screen.contains_rect(node.rect()), "{lang:?}: {name}");
                }
            }
            // No line runs over another: nothing is cut, nothing overlaps.
            for (at, (a, first)) in sheet.iter().enumerate() {
                for (b, second) in &sheet[at + 1..] {
                    assert!(
                        !first.intersects(*second),
                        "{lang:?}: {a} and {b} overlap: {first:?} {second:?}"
                    );
                }
            }
        });
    }
}

#[test]
fn search_dims_without_moving() {
    // The pure part: what answers the query is lit, the rest is dim.
    let keys = Keyboard::DESKTOP;
    let dim: Vec<String> = dimmed(keys, "undo")
        .into_iter()
        .map(|row| row.label)
        .collect();
    assert!(dim.contains(&"Save".to_owned()));
    assert!(!dim.contains(&"Undo".to_owned()));
    assert!(dimmed(keys, "").is_empty(), "an empty query dims nothing");
    // The drawn part: no line moves, none goes away.
    let mut window = window();
    let behind = label_rects(&window);
    open_sheet(&mut window);
    let before = added(&behind, &window);
    for query in ["undo", "zzzzqq", "ctrl+shift+s"] {
        window.event(Event::Text(query.to_owned()));
        window.run();
        for _ in 0..3 {
            window.step();
        }
        let lit: Vec<_> = added(&behind, &window)
            .into_iter()
            .filter(|(name, _)| name != "No shortcut matches")
            .collect();
        let moved: Vec<_> = before.iter().filter(|label| !lit.contains(label)).collect();
        assert!(moved.is_empty(), "moved or gone for {query}: {moved:?}");
        assert_eq!(lit.len(), before.len(), "{query}");
        window.key_press_modifiers(Modifiers::COMMAND, Key::A);
        window.key_press(Key::Backspace);
        window.run();
    }
}

#[test]
fn the_credits_and_the_version_live_in_about_not_on_the_sheet() {
    let mut window = window();
    open_sheet(&mut window);
    assert!(
        window
            .query_by_label_contains(concat!("Asciitect ", env!("CARGO_PKG_VERSION")))
            .is_none(),
        "the sheet has no version"
    );
    assert!(
        window
            .query_by_role_and_label(Role::Button, "Credits")
            .is_none(),
        "and no Credits button"
    );
    window.get_by_role_and_label(Role::Button, "Mouse").click();
    window.run();
    window.get_by_role_and_label(Role::Button, "Back").click();
    window.run();
    window.get_by_role_and_label(Role::Button, "Mouse");
}

#[test]
fn customize_opens_the_editor() {
    let mut window = window();
    open_sheet(&mut window);
    window
        .get_by_role_and_label(Role::Button, "Customize…")
        .click();
    window.run();
    assert!(matches!(window.state().dialog, Some(Dialog::Shortcuts(_))));
}

fn gesture_keys() -> Vec<String> {
    let (mouse, timeline) = asciitect_app::dialogs::gestures();
    mouse
        .into_iter()
        .chain(timeline)
        .map(|(what, _)| what)
        .collect()
}

#[test]
fn a_gesture_is_found_by_the_search_on_the_mouse_page() {
    use asciitect_app::dialogs::gesture_matches;
    assert!(!gesture_matches(""));
    assert!(gesture_matches("rename"), "a timeline gesture");
    assert!(gesture_matches("double-click"));
    assert!(!gesture_matches("zzzzqq"));
    let mut window = window();
    open_sheet(&mut window);
    window.event(Event::Text("rename".to_owned()));
    window.run();
    window.get_by_role_and_label(Role::Button, "Mouse").click();
    window.run();
    window.get_by_role_and_label(Role::Label, "Rename a layer");
    for what in gesture_keys() {
        window.get_by_role_and_label(Role::Label, &what);
    }
}

fn digits_rebound() -> Binding {
    Binding::Key {
        key: Key::Y,
        command: false,
        shift: false,
    }
}

#[test]
fn a_rebound_member_of_a_series_shows_its_real_key() {
    let keys = Keyboard::DESKTOP;
    let row = |label: &str| {
        all_rows(keys)
            .into_iter()
            .find(|row| row.label == label)
            .expect(label)
    };
    assert_eq!(row("Glyph color 1 to 9").caps, ["1…9"]);
    assert_eq!(
        assign(Action::GlyphColor3, 0, Some(digits_rebound())),
        Ok(())
    );
    let caps = row("Glyph color 1 to 9").caps;
    assert!(!caps.contains(&"1…9".to_owned()), "{caps:?}");
    assert_eq!(caps, ["1", "2", "Y", "4…9"]);
    reset_bindings();
    assert_eq!(
        assign(Action::LayerAbove, 0, Some(digits_rebound())),
        Ok(())
    );
    let caps = row("Layer above, below").caps;
    assert_eq!(caps, ["Y", "PgDn"]);
    reset_bindings();
    assert_eq!(assign(Action::LayerAbove, 0, None), Ok(()));
    assert_eq!(row("Layer above, below").caps, ["-", "PgDn"]);
    reset_bindings();
}

#[test]
fn a_rebound_series_still_fits_the_smallest_window_in_both_languages() {
    for lang in [Lang::En, Lang::Fr] {
        with_lang(lang, || {
            assert_eq!(
                assign(Action::GlyphColor3, 0, Some(digits_rebound())),
                Ok(())
            );
            assert_eq!(assign(Action::LayerAbove, 0, None), Ok(()));
            let mut window = window_at(smallest());
            let behind = label_rects(&window);
            open_sheet(&mut window);
            let kept = Rect::from_min_size(Pos2::ZERO, smallest()).shrink(8.0);
            let sheet = added(&behind, &window);
            for (name, rect) in &sheet {
                assert!(kept.contains_rect(*rect), "{lang:?}: {name}: {rect:?}");
            }
            for (at, (a, first)) in sheet.iter().enumerate() {
                for (b, second) in &sheet[at + 1..] {
                    assert!(!first.intersects(*second), "{lang:?}: {a} and {b}");
                }
            }
            reset_bindings();
        });
    }
}

#[test]
fn the_sheet_has_no_scroll_area_and_a_wheel_moves_nothing() {
    let mut window = window_at(smallest());
    let behind = label_rects(&window);
    let scrolls = |window: &Window| {
        window
            .query_all(By::new())
            .filter(|node| format!("{:?}", node.accesskit_node().role()).contains("Scroll"))
            .count()
    };
    let before_scrolls = scrolls(&window);
    open_sheet(&mut window);
    assert_eq!(
        scrolls(&window),
        before_scrolls,
        "no scroll area on the sheet"
    );
    let before = added(&behind, &window);
    window.event(Event::MouseWheel {
        unit: eframe::egui::MouseWheelUnit::Point,
        delta: vec2(0.0, -200.0),
        phase: eframe::egui::TouchPhase::Move,
        modifiers: Modifiers::NONE,
    });
    window.run();
    assert_eq!(added(&behind, &window), before, "the wheel moves nothing");
}

#[test]
fn the_text_is_11_points_at_the_smallest_window_and_13_in_a_large_one() {
    for (size, expected) in [(smallest(), 11.0), (vec2(1600.0, 1000.0), 13.0)] {
        let mut window = window_at(size);
        let behind = label_rects(&window);
        open_sheet(&mut window);
        let pencil = added(&behind, &window)
            .into_iter()
            .find(|(name, _)| name == "Pencil")
            .unwrap()
            .1;
        // A label is as tall as its text: the size reads from the height of the name.
        let expected_height = {
            let ctx = &window.ctx;
            ctx.fonts_mut(|fonts| fonts.row_height(&eframe::egui::FontId::proportional(expected)))
        };
        assert!(
            (pencil.height() - expected_height).abs() < 1.0,
            "{size:?}: {} against {expected_height}",
            pencil.height()
        );
    }
}
