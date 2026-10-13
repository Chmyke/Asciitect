//! Browser build only: takes the shortcuts of `shortcuts.rs` back from the browser.
//!
//! eframe calls `preventDefault` for a short fixed list of keys, so F1 (the browser's help
//! site) and Ctrl+E (address-bar search) would still reach the browser. One listener on the
//! window asks the shortcut table instead of keeping a second list.

use std::sync::atomic::{AtomicBool, Ordering};

use eframe::egui::{Key, Modifiers, os::OperatingSystem};
use wasm_bindgen::{JsCast as _, closure::Closure};
use web_sys::KeyboardEvent;

use crate::shortcuts::belongs_to_page;

/// Set by the panic hook: the page is dead, its listener must do nothing more.
static STOPPED: AtomicBool = AtomicBool::new(false);

/// Listens to every key press, before any element sees it (capture phase on the window).
///
/// The window, not the canvas: eframe stops the propagation of the keys it handles, so a
/// bubbling listener on the document would never hear them. The capture phase runs first
/// whichever element has the focus (canvas, eframe's hidden text field, a dialog layer).
pub fn install() {
    let Some(window) = web_sys::window() else {
        return;
    };
    let user_agent = window.navigator().user_agent().unwrap_or_default();
    let mac = OperatingSystem::from_user_agent(&user_agent).is_mac();
    let listener = Closure::<dyn FnMut(KeyboardEvent)>::new(move |event: KeyboardEvent| {
        if STOPPED.load(Ordering::Relaxed) {
            return;
        }
        let key = event.key();
        let Some(egui_key) = Key::from_name(&key) else {
            return;
        };
        let command = if mac {
            event.meta_key()
        } else {
            event.ctrl_key()
        };
        let modifiers = Modifiers {
            alt: event.alt_key(),
            ctrl: event.ctrl_key(),
            shift: event.shift_key(),
            mac_cmd: mac && event.meta_key(),
            command,
        };
        if belongs_to_page(egui_key, modifiers, key.chars().count() == 1) {
            event.prevent_default();
        }
    });
    // The listener lives as long as the page.
    let _ = window.add_event_listener_with_callback_and_bool(
        "keydown",
        listener.as_ref().unchecked_ref(),
        true,
    );
    listener.forget();
}

/// The page is dead (after a panic, or when it cannot start): the listener stays registered but
/// does nothing, so the keys are left alone.
pub fn stop() {
    STOPPED.store(true, Ordering::Relaxed);
}
