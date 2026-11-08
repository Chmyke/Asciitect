//! French fits the smallest window: on each screen, no text is cut in French where it is not in
//! English. English is the measure of the room each text has; a French text longer than its
//! zone shows here, and gets a shorter word or a wider zone (for both languages).
//!
//! Each screen is built twice on the test's own thread, once per language (`with_lang`), at the
//! smallest window. A text is cut when it is wider than its widget's room on one line, or, once
//! wrapped at that room, taller than the widget. Widgets cut in English too (an icon button's
//! name, which is not drawn; a name cut with "…" on purpose) are left out: only what French
//! adds counts.

use std::collections::BTreeMap;

use crate::common::screens::{Screen, screens};
use crate::common::*;
use asciitect_app::layout::MIN_WINDOW;
use asciitect_text::{Lang, with_lang};
use eframe::egui::accesskit::Role;
use eframe::egui::{Rect, Shape, vec2};
use egui_kittest::kittest::{By, NodeT, Queryable};

/// The roles whose label may be the text drawn in the widget.
const DRAWN: [Role; 7] = [
    Role::Button,
    Role::Label,
    Role::CheckBox,
    Role::RadioButton,
    Role::Tab,
    Role::MenuItem,
    Role::ComboBox,
];

/// A text the last frame painted: its words, where they lie, and whether egui cut them with "…".
struct Painted {
    text: String,
    rect: Rect,
    /// The part of the window it may show in: past it, the text is hidden.
    clip: Rect,
    elided: bool,
    /// How many lines egui laid it out on.
    rows: usize,
}

fn painted_texts(shape: &Shape, clip: Rect, found: &mut Vec<Painted>) {
    match shape {
        Shape::Text(text) => found.push(Painted {
            text: text.galley.text().to_owned(),
            rect: text.galley.rect.translate(text.pos.to_vec2()),
            clip,
            elided: text.galley.elided,
            rows: text.galley.rows.len(),
        }),
        Shape::Vec(shapes) => {
            for shape in shapes {
                painted_texts(shape, clip, found);
            }
        }
        _ => {}
    }
}

/// Where a widget is, to tell the same widget in the other language: its role and its corner.
type Place = (String, i32, i32);

/// The widgets whose drawn text does not fit them, by place, with what they say and why. A
/// widget counts when the frame painted its label (or the start of it, cut with "…") over it:
/// an icon button names itself without drawing its name. Its text is cut when egui elided it,
/// when it reaches past the widget or past the panel it shows in, or when it wraps onto more
/// lines than it has (the widget then grows and moves what follows).
fn cut_texts(window: &Window) -> BTreeMap<Place, String> {
    let mut painted = Vec::new();
    for clipped in &window.output().shapes {
        painted_texts(&clipped.shape, clipped.clip_rect, &mut painted);
    }
    window
        .query_all(By::new())
        .filter_map(|node| {
            let ak = node.accesskit_node();
            if !DRAWN.contains(&ak.role()) {
                return None;
            }
            let label = ak.label()?;
            let rect = node.rect();
            let drawn = painted.iter().find(|p| {
                rect.expand(1.0).intersects(p.rect)
                    && !p.text.trim().is_empty()
                    && (p.text == label
                        || (p.elided && label.starts_with(p.text.trim_end_matches('\u{2026}'))))
            })?;
            let past = drawn.rect.min.x < rect.min.x - 1.0
                || drawn.rect.max.x > rect.max.x + 1.0
                || drawn.rect.max.y > rect.max.y + 1.0;
            // Cut across, by the side of its panel: a row of a scrolling column that the bottom
            // edge cuts is no text too long, the column scrolls to it.
            let hidden = drawn.rect.min.x < drawn.clip.min.x - 1.0
                || drawn.rect.max.x > drawn.clip.max.x + 1.0;
            let wrapped = drawn.rows > label.lines().count().max(1);
            (drawn.elided || past || hidden || wrapped).then(|| {
                let at = (
                    format!("{:?}", ak.role()),
                    rect.min.x.round() as i32,
                    rect.min.y.round() as i32,
                );
                let how = if drawn.elided {
                    "cut with …"
                } else if past {
                    "past its widget"
                } else if wrapped {
                    "wrapped onto more lines"
                } else {
                    "hidden past the edge of its panel"
                };
                (
                    at,
                    format!(
                        "{:?} {label:?}: {how} ({:?} in {rect:?})",
                        ak.role(),
                        drawn.rect
                    ),
                )
            })
        })
        .collect()
}

/// What French cuts that English does not, on the screen `open` builds from a fresh window at
/// the smallest size.
fn french_cuts(open: impl Fn(&mut Window)) -> Vec<String> {
    let cuts = |lang| {
        with_lang(lang, || {
            let mut window = window_at(vec2(MIN_WINDOW[0], MIN_WINDOW[1]));
            open(&mut window);
            window.run();
            cut_texts(&window)
        })
    };
    let english = cuts(Lang::En);
    cuts(Lang::Fr)
        .into_iter()
        .filter(|(id, _)| !english.contains_key(id))
        .map(|(_, why)| why)
        .collect()
}

/// Every screen of the list, with what French cuts on it.
fn all_cuts(screens: &[Screen]) -> Vec<String> {
    screens
        .iter()
        .flat_map(|(name, open)| {
            french_cuts(open)
                .into_iter()
                .map(move |why| format!("{name}: {why}"))
        })
        .collect()
}

#[test]
fn no_french_text_is_cut_where_english_is_not() {
    let screens = screens();
    let cuts = all_cuts(&screens);
    assert!(cuts.is_empty(), "{} cut:\n{}", cuts.len(), cuts.join("\n"));
}

/// A guard on the measure itself: English at the smallest window shows the start screen with
/// nothing cut, and the measure sees painted texts at all.
#[test]
fn the_measure_sees_the_texts_of_the_start_screen() {
    let window = with_lang(Lang::En, || {
        let mut window = window_at(vec2(MIN_WINDOW[0], MIN_WINDOW[1]));
        window.run();
        window
    });
    let mut painted = Vec::new();
    for clipped in &window.output().shapes {
        painted_texts(&clipped.shape, clipped.clip_rect, &mut painted);
    }
    assert!(
        painted.iter().any(|p| p.text == "Animate"),
        "the Animate button of the band is painted"
    );
    let cut = cut_texts(&window);
    assert!(cut.is_empty(), "{cut:#?}");
}
