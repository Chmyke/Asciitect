//! Browser build only: the real browser behind the `Browser` interface. A hidden file input
//! for each request for a file, a `paste` listener for an image pasted when one is asked for, a
//! Blob and a clicked link for downloads, `localStorage` for the settings, and a `beforeunload`
//! listener for the warning before leaving. It only relays: the rules (what a file may be, how
//! big, what a name is, which answer to a request is kept, which pasted item is an image, how a
//! refusal reads) live in `browser.rs` and the code around it, which the desktop tests replay.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use eframe::egui;
use js_sys::{Array, Uint8Array};
use wasm_bindgen::{JsCast as _, JsValue, closure::Closure};
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    BeforeUnloadEvent, Blob, BlobPropertyBag, ClipboardEvent, DataTransferItemList, Document,
    Event, File, HtmlAnchorElement, HtmlElement, HtmlInputElement, Storage, Url,
};

use crate::browser::{
    Arrival, Browser, FileKind, PickedFile, Requests, Ticket, exceeds, is_pasted_image,
};

/// The one key under which the page's memory holds the text of the settings.
const PREFERENCES_KEY: &str = "asciitect-preferences";

/// How long a download's address stays valid before the page lets go of it, in milliseconds.
const DOWNLOAD_ADDRESS_LIFETIME: i32 = 60_000;

/// What the browser of this page does for the editor.
pub struct WebBrowser {
    document: Document,
    body: HtmlElement,
    /// Woken up when a file has arrived.
    ctx: egui::Context,
    /// Which answers are kept: the contract of `Browser::request_file` lives there.
    requests: Rc<RefCell<Requests>>,
    /// The file input of the latest request, until it has answered or a newer request replaces it.
    chooser: RefCell<Option<HtmlInputElement>>,
    /// The ticket of the request for a pasted image, until the next paste answers it, a newer
    /// request replaces it or the editor stops waiting; `None` while no paste is asked for.
    paste: Rc<Cell<Option<Ticket>>>,
    /// Whether leaving the page must ask first.
    warn: Rc<Cell<bool>>,
}

impl WebBrowser {
    /// Listens for the page being left and for pastes. `ctx` is woken up when a file has
    /// arrived. The listeners live as long as the page.
    pub fn new(ctx: egui::Context) -> Result<Self, JsValue> {
        let window = web_sys::window().ok_or("the page has no window")?;
        let document = window.document().ok_or("the page has no document")?;
        let body = document.body().ok_or("the page has no body")?;
        let requests = Rc::new(RefCell::new(Requests::default()));

        // WHY: on the document, where the browser sends a paste whatever has the focus (the
        // canvas, eframe's hidden text field); eframe's own listener there reads only text.
        let paste = Rc::new(Cell::new(None::<Ticket>));
        let on_paste = {
            let (paste, requests, ctx) = (paste.clone(), requests.clone(), ctx.clone());
            Closure::<dyn FnMut(ClipboardEvent)>::new(move |event: ClipboardEvent| {
                let Some(ticket) = paste.take() else {
                    return;
                };
                event.prevent_default();
                match event
                    .clipboard_data()
                    .and_then(|data| first_image(&data.items()))
                {
                    Some(file) => {
                        read(file, FileKind::Image, ticket, requests.clone(), ctx.clone())
                    }
                    None => deliver(&requests, ticket, Arrival::NoImage, &ctx),
                }
            })
        };
        document.add_event_listener_with_callback("paste", on_paste.as_ref().unchecked_ref())?;
        on_paste.forget();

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
            document,
            body,
            ctx,
            requests,
            chooser: RefCell::new(None),
            paste,
            warn,
        })
    }

    /// Starts a request: discards the arrivals of the earlier requests and the tickets they carry,
    /// and lets go of their file input and of the paste they waited for.
    fn begin(&self) -> Ticket {
        let ticket = self.requests.borrow_mut().begin();
        if let Some(earlier) = self.chooser.borrow_mut().take() {
            earlier.remove();
        }
        self.paste.set(None);
        ticket
    }

    /// Puts a hidden file input for `kind` in the page and opens its chooser. Whatever it answers
    /// carries `ticket` and is read only up to the limit of `kind` for its name.
    fn open_chooser(&self, kind: FileKind, ticket: Ticket) -> Result<HtmlInputElement, JsValue> {
        let input: HtmlInputElement = self.document.create_element("input")?.dyn_into()?;
        input.set_type("file");
        input.set_hidden(true);
        input.set_accept(kind.accept());
        self.body.append_child(&input)?;
        let on_change = {
            let (input, requests, ctx) = (input.clone(), self.requests.clone(), self.ctx.clone());
            Closure::<dyn FnMut(Event)>::new(move |_: Event| {
                let Some(file) = input.files().and_then(|files| files.get(0)) else {
                    return;
                };
                input.remove();
                read(file, kind, ticket, requests.clone(), ctx.clone());
            })
        };
        input.add_event_listener_with_callback("change", on_change.as_ref().unchecked_ref())?;
        // One small closure per request, kept so that a late answer of a replaced request finds
        // it alive and is dropped by its ticket; requests are made by hand, one at a time.
        on_change.forget();
        input.click();
        Ok(input)
    }
}

/// The first image among the items a paste hands over, as a file (see `is_pasted_image`). The
/// items can only be read while the paste event is being handled.
fn first_image(items: &DataTransferItemList) -> Option<File> {
    (0..items.length())
        .filter_map(|index| items.get(index))
        .filter(|item| is_pasted_image(&item.kind(), &item.type_()))
        .find_map(|item| item.get_as_file().ok().flatten())
}

/// Hands `arrival` to the mailbox under `ticket`, and wakes `ctx` up when it was kept.
fn deliver(requests: &RefCell<Requests>, ticket: Ticket, arrival: Arrival, ctx: &egui::Context) {
    if requests.borrow_mut().deliver(ticket, arrival) {
        ctx.request_repaint();
    }
}

/// Reads `file` whole, unless the browser says it is above the limit of `kind` for its name, and
/// delivers what came of it under `ticket`.
fn read(
    file: File,
    kind: FileKind,
    ticket: Ticket,
    requests: Rc<RefCell<Requests>>,
    ctx: egui::Context,
) {
    let name = file.name();
    let size = file.size();
    if exceeds(size, kind.limit(&name)) {
        let arrival = Arrival::TooLarge {
            name,
            size: size as u64,
        };
        deliver(&requests, ticket, arrival, &ctx);
        return;
    }
    wasm_bindgen_futures::spawn_local(async move {
        let arrival = match JsFuture::from(file.array_buffer()).await {
            Ok(buffer) => Arrival::File(PickedFile {
                name,
                bytes: Uint8Array::new(&buffer).to_vec(),
            }),
            Err(_) => Arrival::unreadable(name),
        };
        deliver(&requests, ticket, arrival, &ctx);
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
    // The download has started: letting go of the address later is only tidying. If the page
    // cannot schedule it, the address is kept until the page is closed (one Blob) and the
    // download is still reported as started. Letting go of it at once is not an option: the
    // browser reads the Blob after the click, and a revoked address can cancel the download.
    let release = Closure::once_into_js(move || {
        let _ = Url::revoke_object_url(&address);
    });
    let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
        release.unchecked_ref(),
        DOWNLOAD_ADDRESS_LIFETIME,
    );
    Ok(())
}

impl Browser for WebBrowser {
    fn request_file(&self, kind: FileKind) {
        let ticket = self.begin();
        match self.open_chooser(kind, ticket) {
            Ok(input) => *self.chooser.borrow_mut() = Some(input),
            Err(error) => log::warn!("Could not open the file chooser: {error:?}"),
        }
    }

    fn take_arrival(&self) -> Option<Arrival> {
        self.requests.borrow_mut().take()
    }

    fn arm_paste(&self) {
        let ticket = self.begin();
        self.paste.set(Some(ticket));
    }

    fn disarm_paste(&self) {
        self.paste.set(None);
    }

    fn download(&self, name: &str, bytes: &[u8]) -> Result<(), String> {
        start_download(name, bytes).map_err(|error| {
            log::warn!("Could not start the download of {name}: {error:?}");
            format!("{name}: the browser could not start the download")
        })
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
