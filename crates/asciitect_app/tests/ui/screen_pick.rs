//! The screen eyedropper and the keys that send a color to a well, driven without a screen: a
//! stand-in eyedropper answers at once with the outcome a test set.

use std::cell::Cell;
use std::sync::mpsc::{self, Receiver};

use crate::common::*;
use asciitect_app::colors::swatch_name;
use asciitect_app::screen_pick::{Outcome, Request};
use asciitect_app::shortcuts::Action;
use asciitect_core::{ColorId, Rgb, Well};
use eframe::egui::{Context, Event, Key, Modifiers};
use egui_kittest::kittest::Queryable;

thread_local! {
    /// What the stand-in eyedropper answers.
    static ANSWER: Cell<Outcome> = const { Cell::new(Outcome::Cancelled) };
    /// How many picks were started.
    static STARTED: Cell<u32> = const { Cell::new(0) };
}

fn stand_in(_: Request, _: &Context) -> Option<Receiver<Outcome>> {
    STARTED.with(|n| n.set(n.get() + 1));
    let (sender, receiver) = mpsc::channel();
    sender.send(ANSWER.with(Cell::get)).unwrap();
    Some(receiver)
}

fn yes() -> bool {
    true
}

fn no() -> bool {
    false
}

/// The window, its eyedropper the stand-in.
fn picking_window() -> Window {
    let mut window = window();
    let screen = &mut window.state_mut().panels.colors.screen;
    screen.available = yes;
    screen.launch = stand_in;
    window.run();
    window
}

fn brush(window: &Window, well: Well) -> Option<ColorId> {
    window.state().editor.session.brush_entry(well)
}

fn shown(window: &Window, well: Well) -> Option<Rgb> {
    window.state().editor.session.brush_rgb(well)
}

fn hover(window: &mut Window, label: &str) {
    let pos = window.get_by_label(label).rect().center();
    send(window, [Event::PointerMoved(pos)]);
}

fn shift(window: &mut Window, key: Key) {
    window.key_press_modifiers(Modifiers::SHIFT, key);
    window.run();
}

#[test]
fn the_keys_send_the_swatch_under_the_pointer_to_the_glyph_or_the_background() {
    let mut window = picking_window();
    hover(&mut window, &swatch_name(ColorId(5)));
    shift(&mut window, Key::B);
    assert_eq!(brush(&window, Well::Background), Some(ColorId(5)));
    hover(&mut window, &swatch_name(ColorId(9)));
    shift(&mut window, Key::C);
    assert_eq!(brush(&window, Well::Glyph), Some(ColorId(9)));
    assert_eq!(brush(&window, Well::Background), Some(ColorId(5)));
}

#[test]
fn away_from_the_palette_the_keys_send_the_color_last_clicked() {
    let mut window = picking_window();
    window.get_by_label(&swatch_name(ColorId(3))).click();
    window.run();
    assert_eq!(brush(&window, Well::Glyph), Some(ColorId(3)));
    // Off the palette: on the canvas.
    let pos = cell_center(&window, 2, 2);
    send(&mut window, [Event::PointerMoved(pos)]);
    shift(&mut window, Key::B);
    assert_eq!(brush(&window, Well::Background), Some(ColorId(3)));
}

#[test]
fn a_color_picked_on_the_screen_goes_to_the_active_well_and_its_code_to_the_clipboard() {
    let mut window = picking_window();
    let rgb = Rgb::new(0x12, 0xAB, 0x7F);
    ANSWER.with(|a| a.set(Outcome::Picked { rgb, well: None }));
    let before = STARTED.with(Cell::get);
    let copied = copied_texts(
        &mut window,
        [Event::Key {
            key: Key::I,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::CTRL | Modifiers::COMMAND,
        }],
    );
    assert_eq!(STARTED.with(Cell::get), before + 1);
    assert_eq!(copied, ["#12AB7F"]);
    assert_eq!(shown(&window, Well::Glyph), Some(rgb));
    assert_eq!(window.state().panels.colors.hex, "12ab7f");
    // The color picked is the last chosen: the background key sends it on.
    shift(&mut window, Key::B);
    assert_eq!(shown(&window, Well::Background), Some(rgb));
}

#[test]
fn the_key_of_a_well_in_the_loupe_picks_for_that_well_only() {
    let mut window = picking_window();
    let glyph = shown(&window, Well::Glyph);
    let rgb = Rgb::new(1, 2, 3);
    ANSWER.with(|a| {
        a.set(Outcome::Picked {
            rgb,
            well: Some(Well::Background),
        })
    });
    live_button(&window, &Action::ScreenPicker.label()).click();
    window.run();
    assert_eq!(shown(&window, Well::Background), Some(rgb));
    assert_eq!(shown(&window, Well::Glyph), glyph);
    // Called off, it changes nothing.
    ANSWER.with(|a| a.set(Outcome::Cancelled));
    live_button(&window, &Action::ScreenPicker.label()).click();
    window.run();
    assert_eq!(shown(&window, Well::Background), Some(rgb));
    assert_eq!(shown(&window, Well::Glyph), glyph);
}

#[test]
fn without_a_screen_eyedropper_there_is_no_button() {
    let mut window = window();
    window.state_mut().panels.colors.screen.available = no;
    window.run();
    assert!(
        window
            .query_by_label(&Action::ScreenPicker.label())
            .is_none()
    );
    let mut window = picking_window();
    window.run();
    assert!(
        window
            .query_by_label(&Action::ScreenPicker.label())
            .is_some()
    );
}
