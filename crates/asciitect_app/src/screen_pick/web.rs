//! The screen eyedropper in a page: the browser's own (`EyeDropper`), which picks anywhere on the
//! screen with its own loupe. Chrome and Edge have it; Firefox and Safari do not, and the button
//! that starts it is not shown there. It answers a click only, so a color it picks goes to the
//! active well; the keys of the wells send it on afterwards.

use std::sync::mpsc::{self, Receiver};

use eframe::egui::Context;
use wasm_bindgen::{JsCast, JsValue};

use super::Outcome;
use crate::colors::parse_hex;

/// The name of the browser's eyedropper in the page's global scope.
const EYEDROPPER: &str = "EyeDropper"; // text-ok: a name of the browser's interface

/// Whether the browser has an eyedropper.
pub fn available() -> bool {
    js_sys::Reflect::has(&js_sys::global(), &JsValue::from_str(EYEDROPPER)).unwrap_or(false)
}

/// Opens the browser's eyedropper; `None` when it could not open.
pub fn start(ctx: Context) -> Option<Receiver<Outcome>> {
    let global = js_sys::global();
    let class: js_sys::Function = js_sys::Reflect::get(&global, &JsValue::from_str(EYEDROPPER))
        .ok()?
        .dyn_into()
        .ok()?;
    let dropper = js_sys::Reflect::construct(&class, &js_sys::Array::new()).ok()?;
    let open: js_sys::Function = js_sys::Reflect::get(&dropper, &JsValue::from_str("open")) // text-ok: a method name
        .ok()?
        .dyn_into()
        .ok()?;
    let promise: js_sys::Promise = open.call0(&dropper).ok()?.dyn_into().ok()?;
    let (sender, receiver) = mpsc::channel();
    wasm_bindgen_futures::spawn_local(async move {
        // Refused or called off (Escape), the promise fails: cancelled.
        let outcome = wasm_bindgen_futures::JsFuture::from(promise)
            .await
            .ok()
            .and_then(|result| {
                js_sys::Reflect::get(&result, &JsValue::from_str("sRGBHex")).ok() // text-ok: a field name
            })
            .and_then(|hex| hex.as_string())
            .and_then(|hex| parse_hex(&hex))
            .map_or(Outcome::Cancelled, |rgb| Outcome::Picked {
                rgb,
                well: None,
            });
        let _ = sender.send(outcome);
        ctx.request_repaint();
    });
    Some(receiver)
}
