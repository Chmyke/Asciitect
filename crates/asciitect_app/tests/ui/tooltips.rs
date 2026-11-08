//! Every button says what it does and its key: resting the pointer on it shows a tooltip
//! "Name: what it does (Key)". A button with no key of its own is named in `NO_KEY`, with the
//! reason; a widget that only reads as a button to assistive tools (a cel of the timeline, a
//! tile of a sheet, an entry of a list) is named in `NOT_A_BUTTON`. Anything else fails here.
//!
//! Each screen of `common::screens`, and the few more of `more_screens` (menus, dialogs), opens
//! on a fresh window; each button found there is pointed at once, the first time it is met,
//! but the answers many panels have (Apply, Cancel…) once per place they stand at.

use std::collections::BTreeSet;

use crate::common::screens::{Screen, screens};
use crate::common::*;
use asciitect_app::dialogs::{Dialog, Pending};
use asciitect_text::{Phrase, ToolText};
use eframe::egui::Event;
use eframe::egui::accesskit::Role;
use egui_kittest::kittest::{By, NodeT, Queryable};

/// Any screen, in the lists below.
const ANY: &str = "*";

/// Buttons with no key: the screen ("*" for any), a pattern of their accessible name in
/// English (see `matches`), and why.
const NO_KEY: &[(&str, &str, &str)] = &[
    (
        "shortcuts, mouse page",
        "Back",
        "a page of a dialog: Back is a click, Close takes Esc",
    ),
    (
        ANY,
        "Add a column",
        "the size: held to repeat, or typed in its field",
    ),
    (
        ANY,
        "Remove a column",
        "the size: held to repeat, or typed in its field",
    ),
    (
        ANY,
        "Add a row",
        "the size: held to repeat, or typed in its field",
    ),
    (
        ANY,
        "Remove a row",
        "the size: held to repeat, or typed in its field",
    ),
    (
        ANY,
        "Cell shape",
        "a setting of the drawing, changed once in a while",
    ),
    (
        ANY,
        "Onion skin settings",
        "two counts; Shift+O turns the onion skin on",
    ),
    (ANY, "Add color", "the brush block is set with the mouse"),
    (ANY, "Brush glyph", "the brush block is set with the mouse"),
    (ANY, "Glyph color", "the brush block is set with the mouse"),
    (
        ANY,
        "Background color",
        "the brush block is set with the mouse",
    ),
    (
        ANY,
        "No background",
        "the brush block is set with the mouse",
    ),
    (
        ANY,
        "Edit shared swatch",
        "the brush block is set with the mouse",
    ),
    (
        "settings",
        "Customize shortcuts…",
        "the editor opens from here, from the shortcuts window and by name; no key of its own",
    ),
    (
        "shortcuts",
        "Customize…",
        "the editor opens from here; no key of its own",
    ),
    (
        "shortcuts",
        "Mouse",
        "a page of the window; no key of its own",
    ),
    (ANY, "Typographer", "a tab"),
    (ANY, "Animation", "a tab"),
    (ANY, "Layer", "a tab"),
    (ANY, "Effects*", "a tab"),
    (ANY, "New glyph", "the glyph editor works with the mouse"),
    (
        ANY,
        "Bigger glyphs",
        "the size of the sheet, set once in a while",
    ),
    (
        ANY,
        "Smaller glyphs",
        "the size of the sheet, set once in a while",
    ),
    (
        ANY,
        "Duplicate glyph",
        "the glyph editor works with the mouse",
    ),
    (
        ANY,
        "Layer # visible",
        "a switch of one row of the timeline",
    ),
    (ANY, "Layer # locked", "a switch of one row of the timeline"),
    (ANY, "Layer # solo", "a switch of one row of the timeline"),
    (ANY, "Layer # tracks", "a switch of one row of the timeline"),
    (
        ANY,
        "Layer # content",
        "a switch of one row of the timeline",
    ),
    (
        ANY,
        "Writes glyph",
        "a setting of the tools, changed once in a while",
    ),
    (
        ANY,
        "Writes color",
        "a setting of the tools, changed once in a while",
    ),
    (
        ANY,
        "Writes background",
        "a setting of the tools, changed once in a while",
    ),
    (
        ANY,
        "All frames",
        "a setting of the tools, changed once in a while",
    ),
    (
        ANY,
        "Filled",
        "a setting of the tools, changed once in a while",
    ),
    (
        ANY,
        "Mirror left-right",
        "a setting of the tools, changed once in a while",
    ),
    (
        ANY,
        "Mirror top-bottom",
        "a setting of the tools, changed once in a while",
    ),
    (ANY, "Gradient: *", "opens the settings of the gradient"),
    (
        ANY,
        "Big pixels",
        "a variant of the Text button; no letter is left for it",
    ),
    (ANY, "Animate *", "a key diamond of one value"),
    (ANY, "Stop animating *", "a key diamond of one value"),
    (ANY, "Add effect", "opens the list of the effects"),
    (ANY, "Import…", "a file to choose"),
    (
        ANY,
        "Replace them with the closest characters",
        "a setting of the font",
    ),
    (ANY, "Import image…", "a file to choose"),
    (
        ANY,
        "Paste image",
        "the reference panel works with the mouse",
    ),
    (
        ANY,
        "Remove reference",
        "the reference panel works with the mouse",
    ),
    (ANY, "Convert reference…", "opens the workshop"),
    (ANY, "Convert image…", "opens the workshop"),
    (ANY, "Convert pasted image", "opens the workshop"),
    ("workshop", "Shuffle", "the workshop works with the mouse"),
    ("workshop", "Lock *", "the workshop works with the mouse"),
    ("workshop", "Shape", "the workshop works with the mouse"),
    ("workshop", "Density", "the workshop works with the mouse"),
    ("workshop", "Edges", "the workshop works with the mouse"),
    ("workshop", "Blocks", "the workshop works with the mouse"),
    ("workshop", "Edit…", "the workshop works with the mouse"),
    (
        "workshop",
        "Drawing palette",
        "the workshop works with the mouse",
    ),
    (
        "workshop",
        "From image",
        "the workshop works with the mouse",
    ),
    (
        "workshop",
        "Hold to compare with the image",
        "held with the mouse",
    ),
    ("workshop", "Ban glyph", "the workshop works with the mouse"),
    (
        "workshop",
        "Favourite glyph",
        "the workshop works with the mouse",
    ),
    (
        "unsaved",
        "Discard changes",
        "loses work: no key gives it by reflex",
    ),
    (
        "recover",
        "Discard backups",
        "loses work: no key gives it by reflex",
    ),
    ("export", "PNG", "a choice of the export"),
    ("export", "GIF", "a choice of the export"),
    ("export", "TXT", "a choice of the export"),
    (
        "help menu",
        "Keyboard shortcuts",
        "an entry of the help menu, reached with the arrows and Enter; a key can be given to it",
    ),
    (
        "help menu",
        "What's new",
        "an entry of the help menu, reached with the arrows and Enter; a key can be given to it",
    ),
    (
        "help menu",
        "Website",
        "an entry of the help menu, reached with the arrows and Enter; a key can be given to it",
    ),
    (
        "help menu",
        "About Asciitect",
        "an entry of the help menu, reached with the arrows and Enter; a key can be given to it",
    ),
    ("settings", "English", "a choice of the settings"),
    ("settings", "Français", "a choice of the settings"),
    ("settings", "Milliseconds", "a choice of the settings"),
    ("settings", "Frames per second", "a choice of the settings"),
];

/// Widgets that take a click but are parts of a sheet, a grid or a list rather than buttons:
/// the screen, a pattern of their accessible name (see `matches`), and why.
const NOT_A_BUTTON: &[(&str, &str, &str)] = &[
    (ANY, "Layer #, frame #", "a cel of the timeline"),
    (
        ANY,
        "Layer #",
        "the name of a layer, renamed by a double-click",
    ),
    (ANY, "Frame #", "the number of a frame, which picks it"),
    (ANY, "Glyph ?", "a tile of the glyph sheet"),
    (ANY, "Glyph ? · *", "a tile of a sheet of the workshop"),
    (ANY, "No glyph", "a tile of the glyph sheet"),
    (ANY, "Color #", "a swatch of the palette"),
    (ANY, "Ink *", "a swatch of the workshop"),
    (ANY, "Empty", "an empty tile of the workshop"),
    (
        ANY,
        "Hue / Saturation",
        "an entry of the list of the filters or the effects",
    ),
    (
        ANY,
        "Levels",
        "an entry of the list of the filters or the effects",
    ),
    (
        ANY,
        "Replace color",
        "an entry of the list of the filters or the effects",
    ),
    (
        ANY,
        "Replace glyph",
        "an entry of the list of the filters or the effects",
    ),
];

/// The answers that many panels have, each its own: pointed at again wherever they stand.
const EVERYWHERE: [&str; 6] = ["Apply", "Cancel", "Close", "OK", "Play", "Pause"];

/// The roles a button can have: a push button, or a switch.
const ROLES: [Role; 2] = [Role::Button, Role::CheckBox];

/// Whether `name` fits `pattern`: its characters as they are, but `#` stands for a number, `?`
/// for any one character and a final `*` for anything.
fn matches(name: &str, pattern: &str) -> bool {
    let (mut name, mut pattern) = (name.chars().peekable(), pattern.chars().peekable());
    while let Some(want) = pattern.next() {
        match want {
            '*' if pattern.peek().is_none() => return true,
            '#' => {
                if !name.next().is_some_and(|c| c.is_ascii_digit()) {
                    return false;
                }
                while name.peek().is_some_and(char::is_ascii_digit) {
                    name.next();
                }
            }
            '?' if name.next().is_none() => return false,
            '?' => {}
            _ if name.next() != Some(want) => return false,
            _ => {}
        }
    }
    name.next().is_none()
}

fn listed(screen: &str, name: &str, list: &[(&str, &str, &str)]) -> bool {
    list.iter()
        .any(|(on, pattern, _)| (*on == ANY || *on == screen) && matches(name, pattern))
}

/// The texts of every label of the window now.
fn labels(window: &Window) -> BTreeSet<String> {
    window
        .query_all(By::new().role(Role::Label))
        .filter_map(|node| {
            let node = node.accesskit_node();
            node.value().or(node.label())
        })
        .collect()
}

/// The tooltip shown once the pointer rests on the `nth` widget of `role` named `name`.
fn tooltip(window: &mut Window, role: Role, name: &str, nth: usize) -> Option<String> {
    window.input_mut().events.push(Event::PointerGone);
    window.run_steps(2);
    // A button scrolled out of its column is brought into view, as a person would.
    window
        .query_all(By::new().role(role).label(name))
        .nth(nth)?
        .scroll_to_me();
    // A scroll glides for a few frames: the button stands still before the pointer comes.
    window.run_steps(20);
    let before = labels(window);
    let node = window
        .query_all(By::new().role(role).label(name))
        .nth(nth)?;
    node.hover();
    window.run_steps(3);
    let shown: Vec<String> = labels(window).difference(&before).cloned().collect();
    (!shown.is_empty()).then(|| shown.join(" "))
}

/// What is wrong with the buttons of the screen open in `window` not met before.
fn faults(
    window: &mut Window,
    screen: &str,
    met: &mut BTreeSet<(String, String, String)>,
) -> Vec<String> {
    window
        .ctx
        .all_styles_mut(|style| style.interaction.tooltip_delay = 0.0);
    // After the click that opened the screen, egui shows no tooltip until the pointer has
    // moved: it moves once, over nothing, first.
    window
        .input_mut()
        .events
        .push(Event::PointerMoved(eframe::egui::pos2(1.0, 1.0)));
    window.run_steps(5);
    let mut found = vec![];
    for role in ROLES {
        let found_here: Vec<(String, String)> = window
            .query_all(By::new().role(role))
            .filter_map(|node| {
                let at = node.rect().min;
                let place = format!("{:.0},{:.0}", at.x, at.y);
                Some((node.accesskit_node().label()?, place))
            })
            .collect();
        let mut seen_here: Vec<String> = vec![];
        for (name, place) in found_here {
            let nth = seen_here.iter().filter(|seen| **seen == name).count();
            seen_here.push(name.clone());
            // The answers many panels have are met again where they are not the same button.
            let place = if EVERYWHERE.contains(&name.as_str()) {
                place
            } else {
                String::new()
            };
            if listed(screen, &name, NOT_A_BUTTON)
                || !met.insert((format!("{role:?}"), name.clone(), place))
            {
                continue;
            }
            let Some(tip) = tooltip(window, role, &name, nth) else {
                found.push(format!("{screen}: {role:?} \"{name}\" has no tooltip"));
                continue;
            };
            // A tooltip may go on below; the key ends its first line.
            let first = tip.lines().next().unwrap_or_default();
            let says_key = first.ends_with(')') && first.contains(" (");
            if !says_key && !listed(screen, &name, NO_KEY) {
                found.push(format!(
                    "{screen}: {role:?} \"{name}\" shows no key: \"{tip}\""
                ));
            }
        }
    }
    found
}

fn with_dialog(dialog: fn() -> Dialog) -> Box<dyn Fn(&mut Window)> {
    Box::new(move |window: &mut Window| {
        window.state_mut().dialog = Some(dialog());
        window.run();
    })
}

fn click(window: &mut Window, role: Role, name: &str) {
    window.get_by_role_and_label(role, name).click();
    window.run();
}

/// The menus, the panels that open from a button and the dialogs the list of screens leaves
/// out.
fn more_screens() -> Vec<Screen> {
    vec![
        (
            "palette edit",
            Box::new(|window: &mut Window| {
                click(window, Role::Button, &ToolText::EditSwatch.show());
            }),
        ),
        (
            "glyph window",
            Box::new(|window: &mut Window| {
                click(window, Role::Button, &ToolText::BrushGlyph.show());
            }),
        ),
        (
            "unsaved",
            with_dialog(|| Dialog::Unsaved {
                name: "drawing".to_owned(),
                then: Pending::New,
            }),
        ),
        (
            "recover",
            with_dialog(|| Dialog::Recover(vec!["backup.asciitect".into()])),
        ),
        (
            "notice",
            with_dialog(|| Dialog::Notice("notice".to_owned())),
        ),
        ("paste", with_dialog(|| Dialog::Paste)),
    ]
}

#[test]
fn the_pattern_reads_numbers_one_character_and_a_tail() {
    assert!(matches("Layer 12, frame 3", "Layer #, frame #"));
    assert!(!matches("Layer 1 visible", "Layer #"));
    assert!(matches("Glyph @", "Glyph ?"));
    assert!(!matches("Glyph color", "Glyph ?"));
    assert!(matches("Gradient: Linear", "Gradient: *"));
    assert!(!matches("Color picker", "Color #"));
}

#[test]
fn every_button_says_what_it_does_and_its_key() {
    let mut met = BTreeSet::new();
    let mut found = vec![];
    for (screen, open) in screens().into_iter().chain(more_screens()) {
        let mut window = window();
        open(&mut window);
        found.extend(faults(&mut window, screen, &mut met));
    }
    assert!(
        found.is_empty(),
        "{} faults:\n{}",
        found.len(),
        found.join("\n")
    );
}
