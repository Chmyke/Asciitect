//! Browser build only: the real browser behind the `Browser` interface. A hidden file input
//! for the chooser, a Blob and a clicked link for downloads, `localStorage` for the settings,
//! and a `beforeunload` listener for the warning before leaving. It only relays: every rule
//! (what a file may be, how big, what a name is) lives in code that the desktop tests replay.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

use eframe::egui;
use js_sys::{Array, Uint8Array};
use wasm_bindgen::{JsCast as _, JsValue, closure::Closure};
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    BeforeUnloadEvent, Blob, BlobPropertyBag, Event, File, HtmlAnchorElement, HtmlInputElement,
    Storage, Url,
};

use crate::browser::{Arrival, Browser, FileKind, PickedFile};

/// The one key under which the page's memory holds the text of the settings.
const PREFERENCES_KEY: &str = "asciitect-preferences";

/// How long a download's address stays valid before the page lets go of it, in milliseconds.
const DOWNLOAD_ADDRESS_LIFETIME: i32 = 60_000;

/// What the browser of this page does for the editor.
pub struct WebBrowser {
    input: HtmlInputElement,
    /// The limit of the request the chooser is open for, in bytes.
    limit: Rc<Cell<u64>>,
    arrivals: Rc<RefCell<VecDeque<Arrival>>>,
    /// Counts the requests made so far: a read that finishes after a newer request is dropped.
    request: Rc<Cell<u64>>,
    /// Whether leaving the page must ask first.
    warn: Rc<Cell<bool>>,
}

impl WebBrowser {
    /// Puts the hidden file input in the page and listens for the page being left. `ctx` is
    /// woken up when a file has arrived. The listeners live as long as the page.
    pub fn new(ctx: egui::Context) -> Result<Self, JsValue> {
        let window = web_sys::window().ok_or("the page has no window")?;
        let document = window.document().ok_or("the page has no document")?;
        let body = document.body().ok_or("the page has no body")?;

        let input: HtmlInputElement = document.create_element("input")?.dyn_into()?;
        input.set_type("file");
        input.set_hidden(true);
        body.append_child(&input)?;

        let limit = Rc::new(Cell::new(0));
        let arrivals = Rc::new(RefCell::new(VecDeque::new()));
        let request = Rc::new(Cell::new(0));
        let on_change = {
            let (input, limit, arrivals, request) = (
                input.clone(),
                limit.clone(),
                arrivals.clone(),
                request.clone(),
            );
            Closure::<dyn FnMut(Event)>::new(move |_: Event| {
                let Some(file) = input.files().and_then(|files| files.get(0)) else {
                    return;
                };
                // So that choosing the same file again is a change again.
                input.set_value("");
                let answering = Answering {
                    request: request.clone(),
                    number: request.get(),
                };
                read(file, limit.get(), arrivals.clone(), answering, ctx.clone());
            })
        };
        input.add_event_listener_with_callback("change", on_change.as_ref().unchecked_ref())?;
        on_change.forget();

        let warn = Rc::new(Cell::new(false));
        let on_leave = {
            let warn = warn.clone();
            Closure::<dyn FnMut(Event)>::new(move |event: Event| {
                if !warn.get() {
                    return;
                }
                event.prevent_default();
                if let Some(event) = event.dyn_ref::<BeforeUnloadEvent>() {
                    event.set_return_value("Asciitect has unsaved changes.");
                }
            })
        };
        window
            .add_event_listener_with_callback("beforeunload", on_leave.as_ref().unchecked_ref())?;
        on_leave.forget();

        Ok(Self {
            input,
            limit,
            arrivals,
            request,
            warn,
        })
    }
}

/// The request a file answers, to tell whether a newer one has been made since.
struct Answering {
    request: Rc<Cell<u64>>,
    number: u64,
}

impl Answering {
    fn is_latest(&self) -> bool {
        self.request.get() == self.number
    }
}

/// Reads `file` whole, unless it is above `limit` bytes, and queues what came of it, unless a
/// newer request was made while it was being read. Wakes `ctx` up once it is queued.
fn read(
    file: File,
    limit: u64,
    arrivals: Rc<RefCell<VecDeque<Arrival>>>,
    answering: Answering,
    ctx: egui::Context,
) {
    let name = file.name();
    let size = file.size() as u64;
    if size > limit {
        arrivals
            .borrow_mut()
            .push_back(Arrival::TooLarge { name, size });
        ctx.request_repaint();
        return;
    }
    wasm_bindgen_futures::spawn_local(async move {
        let arrival = match JsFuture::from(file.array_buffer()).await {
            Ok(buffer) => Arrival::File(PickedFile {
                name,
                bytes: Uint8Array::new(&buffer).to_vec(),
            }),
            Err(_) => Arrival::Unreadable {
                name,
                reason: "the browser could not read the file".to_owned(),
            },
        };
        if !answering.is_latest() {
            return;
        }
        arrivals.borrow_mut().push_back(arrival);
        ctx.request_repaint();
    });
}

/// The page's memory for the settings, when the browser lets the page have one.
fn storage() -> Option<Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

/// Starts the download of `bytes` as a file called `name`: a link to a Blob, clicked.
fn start_download(name: &str, bytes: &[u8]) -> Result<(), JsValue> {
    let window = web_sys::window().ok_or("the page has no window")?;
    let document = window.document().ok_or("the page has no document")?;
    let body = document.body().ok_or("the page has no body")?;
    let parts = Array::new();
    parts.push(&Uint8Array::from(bytes));
    let options = BlobPropertyBag::new();
    options.set_type("application/octet-stream");
    let blob = Blob::new_with_u8_array_sequence_and_options(&parts, &options)?;
    let address = Url::create_object_url_with_blob(&blob)?;
    let link: HtmlAnchorElement = document.create_element("a")?.dyn_into()?;
    link.set_href(&address);
    link.set_download(name);
    link.set_hidden(true);
    body.append_child(&link)?;
    link.click();
    link.remove();
    let release = Closure::once_into_js(move || {
        let _ = Url::revoke_object_url(&address);
    });
    window.set_timeout_with_callback_and_timeout_and_arguments_0(
        release.unchecked_ref(),
        DOWNLOAD_ADDRESS_LIFETIME,
    )?;
    Ok(())
}

impl Browser for WebBrowser {
    fn request_file(&self, kind: FileKind, limit: u64) {
        // A new request discards what the earlier ones left: waiting arrivals, and reads in flight.
        self.request.set(self.request.get() + 1);
        self.arrivals.borrow_mut().clear();
        self.input.set_accept(kind.accept());
        self.limit.set(limit);
        self.input.click();
    }

    fn take_arrival(&self) -> Option<Arrival> {
        self.arrivals.borrow_mut().pop_front()
    }

    fn download(&self, name: &str, bytes: &[u8]) {
        if let Err(error) = start_download(name, bytes) {
            log::warn!("Could not start the download of {name}: {error:?}");
        }
    }

    fn read_preferences(&self) -> Option<String> {
        storage()?.get_item(PREFERENCES_KEY).ok().flatten()
    }

    fn write_preferences(&self, text: &str) -> bool {
        storage().is_some_and(|storage| storage.set_item(PREFERENCES_KEY, text).is_ok())
    }

    fn warn_before_leaving(&self, warn: bool) {
        self.warn.set(warn);
    }
}
