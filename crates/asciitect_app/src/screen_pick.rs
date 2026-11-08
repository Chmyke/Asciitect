//! The screen eyedropper: a color picked anywhere on the screen, other windows included.
//!
//! On Windows the desktop is frozen into a picture that covers every screen, with a loupe beside
//! the pointer to aim at one pixel (`windows`, drawn by `loupe`). In a page the browser's own
//! eyedropper does it where the browser has one (`web`: Chrome and Edge, not Firefox or Safari).
//! Elsewhere there is none, and the button that starts it is not shown.

#[cfg(any(windows, test))]
pub mod loupe;
#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(windows)]
mod windows;

use std::sync::mpsc::{Receiver, TryRecvError};

use asciitect_core::{Rgb, Well};
use asciitect_text::{ShortcutText, ToolText};
use eframe::egui::Context;

use crate::shortcuts::{Action, Binding, Keyboard};

/// The code of a color as the loupe writes it and the clipboard receives it: `#AB0CFF`.
pub fn color_code(rgb: Rgb) -> String {
    format!("#{}", rgb.to_hex().to_uppercase()) // text-ok: a color code, the same in every language
}

/// How a screen pick ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// A pixel was picked: by a click (`well` is `None`: the active well takes it), or by the
    /// key that sends the color straight to a well.
    Picked { rgb: Rgb, well: Option<Well> },
    /// Escape, a right-click, or the picture lost the focus.
    Cancelled,
}

/// What the loupe needs from the window, read before it opens: the eyedropper runs apart from
/// the window (a thread of its own on Windows), where the language and the keys in force are not
/// known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    /// The lines of the loupe under the color code.
    pub hints: Vec<String>,
    /// The key that sends the color to the glyph, then the one that sends it to the background.
    pub keys: [Option<Binding>; 2],
}

/// The first key of `action` the loupe can hear: a key or a digit. A typed sign depends on the
/// layout and never reaches the loupe, so a sign in the first slot leaves the second its turn.
fn usable_key(keyboard: Keyboard, action: Action) -> Option<Binding> {
    keyboard
        .keys(action)
        .into_iter()
        .flatten()
        .find(|binding| !matches!(binding, Binding::Char(_)))
}

impl Request {
    /// The request of the window drawn in `ctx`: its keys and texts as they are now.
    pub fn of(ctx: &Context) -> Self {
        let keyboard = Keyboard::of(ctx);
        let keys =
            [Action::ColorToGlyph, Action::ColorToBackground].map(|a| usable_key(keyboard, a));
        let mut hints = vec![
            ToolText::ScreenPickHint {
                esc: ShortcutText::KeyEsc.to_string(),
            }
            .to_string(),
        ];
        for (binding, well) in keys
            .iter()
            .zip([ToolText::WellGlyph, ToolText::WellBackground])
        {
            if let Some(binding) = binding {
                hints.push(
                    ToolText::ScreenPickToWell {
                        key: keyboard.describe(*binding),
                        well: well.to_string(),
                    }
                    .to_string(),
                );
            }
        }
        Self { hints, keys }
    }
}

/// Starts a screen pick: the receiver gets its outcome, after which the window drawn in the
/// context is asked to paint again. `None` when this window cannot pick on the screen.
pub type Launch = fn(Request, &Context) -> Option<Receiver<Outcome>>;

/// The screen eyedropper of the color column: asked for by its button or its key, open until its
/// outcome comes back.
pub struct ScreenPick {
    requested: bool,
    pending: Option<Receiver<Outcome>>,
    /// Whether the button is shown. Tests set their own.
    pub available: fn() -> bool,
    /// How a pick starts. Tests set their own, which picks without a screen.
    pub launch: Launch,
}

impl Default for ScreenPick {
    fn default() -> Self {
        Self {
            requested: false,
            pending: None,
            available: platform_available,
            launch: platform_launch,
        }
    }
}

impl ScreenPick {
    /// Asks for a pick; it starts with the next `poll`. Asked again while one is open, nothing
    /// changes.
    pub fn request(&mut self) {
        self.requested = true;
    }

    /// Whether a pick is open: its picture covers the screen, or the browser's eyedropper is out.
    pub fn is_open(&self) -> bool {
        self.pending.is_some()
    }

    /// Starts the pick asked for, if any, and returns the outcome of the open one once it came.
    pub fn poll(&mut self, ctx: &Context) -> Option<Outcome> {
        if std::mem::take(&mut self.requested) && self.pending.is_none() {
            self.pending = (self.launch)(Request::of(ctx), ctx);
        }
        let receiver = self.pending.as_ref()?;
        match receiver.try_recv() {
            Ok(outcome) => {
                self.pending = None;
                Some(outcome)
            }
            Err(TryRecvError::Empty) => None,
            // The picker went without a word: as if cancelled.
            Err(TryRecvError::Disconnected) => {
                self.pending = None;
                Some(Outcome::Cancelled)
            }
        }
    }
}

#[cfg(windows)]
fn platform_available() -> bool {
    true
}

#[cfg(windows)]
fn platform_launch(request: Request, ctx: &Context) -> Option<Receiver<Outcome>> {
    Some(windows::start(request, ctx.clone()))
}

#[cfg(target_arch = "wasm32")]
fn platform_available() -> bool {
    web::available()
}

#[cfg(target_arch = "wasm32")]
fn platform_launch(_request: Request, ctx: &Context) -> Option<Receiver<Outcome>> {
    web::start(ctx.clone())
}

#[cfg(not(any(windows, target_arch = "wasm32")))]
fn platform_available() -> bool {
    false
}

#[cfg(not(any(windows, target_arch = "wasm32")))]
fn platform_launch(_request: Request, _ctx: &Context) -> Option<Receiver<Outcome>> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn the_loupe_names_the_keys_in_force_and_leaves_out_a_well_without_one() {
        let ctx = Context::default();
        let request = Request::of(&ctx);
        assert_eq!(request.keys[0], Action::ColorToGlyph.keys()[0]);
        assert_eq!(request.hints.len(), 3, "{:?}", request.hints);
        assert!(
            request.hints[1].starts_with("Shift+C"),
            "{:?}",
            request.hints
        );
        assert!(
            request.hints[2].starts_with("Shift+B"),
            "{:?}",
            request.hints
        );
        crate::shortcuts::assign(Action::ColorToBackground, 0, None).unwrap();
        let request = Request::of(&ctx);
        crate::shortcuts::reset_bindings();
        assert_eq!(request.keys[1], None);
        assert_eq!(request.hints.len(), 2, "{:?}", request.hints);
        // A sign in the first slot cannot reach the loupe: the key of the second one is told.
        let sign = Binding::Char('<');
        crate::shortcuts::take(Action::ColorToGlyph, 0, sign);
        let key = Binding::Key {
            key: eframe::egui::Key::F7,
            command: false,
            shift: false,
        };
        crate::shortcuts::take(Action::ColorToGlyph, 1, key);
        let request = Request::of(&ctx);
        crate::shortcuts::reset_bindings();
        assert_eq!(request.keys[0], Some(key));
        assert!(request.hints[1].starts_with("F7"), "{:?}", request.hints);
    }

    #[test]
    fn a_pick_starts_once_and_ends_with_its_outcome() {
        thread_local! {
            static SENDER: std::cell::RefCell<Option<mpsc::Sender<Outcome>>> = const { std::cell::RefCell::new(None) };
            static LAUNCHES: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
        }
        fn launch(_: Request, _: &Context) -> Option<Receiver<Outcome>> {
            LAUNCHES.with(|n| n.set(n.get() + 1));
            let (sender, receiver) = mpsc::channel();
            SENDER.with(|s| *s.borrow_mut() = Some(sender));
            Some(receiver)
        }
        let ctx = Context::default();
        let mut pick = ScreenPick {
            launch,
            ..ScreenPick::default()
        };
        assert_eq!(pick.poll(&ctx), None);
        pick.request();
        assert_eq!(pick.poll(&ctx), None);
        assert!(pick.is_open());
        pick.request();
        assert_eq!(pick.poll(&ctx), None);
        assert_eq!(LAUNCHES.with(|n| n.get()), 1, "one pick at a time");
        let picked = Outcome::Picked {
            rgb: Rgb::new(1, 2, 3),
            well: Some(Well::Background),
        };
        SENDER.with(|s| s.borrow().as_ref().unwrap().send(picked).unwrap());
        assert_eq!(pick.poll(&ctx), Some(picked));
        assert!(!pick.is_open());
        // A picker that goes without an answer cancels.
        pick.request();
        assert_eq!(pick.poll(&ctx), None);
        SENDER.with(|s| s.borrow_mut().take());
        assert_eq!(pick.poll(&ctx), Some(Outcome::Cancelled));
    }
}
