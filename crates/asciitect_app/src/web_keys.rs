//! Browser build only: takes the shortcuts of `shortcuts.rs` back from the browser.
//!
//! eframe calls `preventDefault` for a short fixed list of keys, so F1 (the browser's help
//! site) and Ctrl+E (address-bar search) would still reach the browser. One listener on the
//! window asks the shortcut table instead of keeping a second list.
//!
//! The listener only acts while the page is alive, which it reads from the page itself
//! (`<body data-state>`, set by `main.rs` and by `index.html`): there is no second flag to keep
//! in step with every way the page can stop.

use eframe::egui::{Key, Modifiers, os::OperatingSystem};
use wasm_bindgen::{JsCast as _, closure::Closure};
use web_sys::KeyboardEvent;

use crate::shortcuts::belongs_to_page;

/// True while the page is starting or running; false once it cannot run or has stopped (and
/// when its state cannot be read), so that the browser then keeps its own shortcuts.
fn page_is_alive(window: &web_sys::Window) -> bool {
    let state = window
        .document()
        .and_then(|document| document.body())
        .and_then(|body| body.get_attribute("data-state")); // text-ok
    matches!(state.as_deref(), Some("loading" | "running")) // text-ok
}

/// Listens to every key press, before any element sees it (capture phase on the window), and
/// takes back from the browser the ones the shortcut table gives to the page.
///
/// The window, not the canvas: eframe stops the propagation of the keys it handles, so a
/// bubbling listener on the document would never hear them. The capture phase runs first
/// whichever element has the focus (canvas, eframe's hidden text field, a dialog layer).
/// Once the page is no longer alive (see `page_is_alive`) the listener does nothing.
pub fn install() {
    let Some(window) = web_sys::window() else {
        return;
    };
    let user_agent = window.navigator().user_agent().unwrap_or_default();
    let mac = OperatingSystem::from_user_agent(&user_agent).is_mac();
    let page = window.clone();
    let listener = Closure::<dyn FnMut(KeyboardEvent)>::new(move |event: KeyboardEvent| {
        if !page_is_alive(&page) {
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
        "keydown", // text-ok
        listener.as_ref().unchecked_ref(),
        true,
    );
    listener.forget();
}
