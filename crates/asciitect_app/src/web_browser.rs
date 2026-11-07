//! Browser build only: the real browser behind the `Browser` interface. A hidden file input
//! for each request for a file, a `paste` listener for an image pasted when one is asked for, a
//! Blob and a clicked link for downloads, `localStorage` for the settings, a `beforeunload`
//! listener for the warning before leaving, and the page's own backup object
//! (`window.asciitectBackups`, IndexedDB and Web Locks in `index.html`) for the backup copy of the
//! drawing. It also puts the allocator that tells the page when memory is refused in front of the
//! program's. It only relays: the rules (what a file may be, how big, what a name is, which answer
//! to a request is kept, which pasted item is an image, how a refusal reads, when a copy is made
//! and when it goes) live in `browser.rs` and the code around it, which the desktop tests replay.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use asciitect_text::FileText;
use eframe::egui;
use js_sys::{Array, Reflect, Uint8Array};
use wasm_bindgen::{JsCast as _, JsValue, closure::Closure, prelude::wasm_bindgen};
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    BeforeUnloadEvent, Blob, BlobPropertyBag, ClipboardEvent, DataTransferItemList, Document,
    Event, File, HtmlAnchorElement, HtmlElement, HtmlInputElement, Storage, Url,
};

use crate::browser::memory::Announcing;
use crate::browser::{
    Arrival, Browser, EarlierBackup, FileKind, PickedFile, Requests, Ticket, exceeds,
    is_pasted_image,
};

/// The one key under which the page's memory holds the text of the settings.
const PREFERENCES_KEY: &str = "asciitect-preferences"; // text-ok

/// The page's function that puts its own texts in a language (`index.html`).
const SPEAK_KEY: &str = "asciitectSpeak"; // text-ok

/// How long a download's address stays valid before the page lets go of it, in milliseconds.
const DOWNLOAD_ADDRESS_LIFETIME: i32 = 60_000;

/// The name of the page's backup object on the window.
const BACKUPS_KEY: &str = "asciitectBackups"; // text-ok

#[wasm_bindgen]
extern "C" {
    /// The page's `asciitectOutOfMemory()`: it notes that the browser refused the program some
    /// memory. The page defines it before it loads the program, and the call allocates nothing.
    #[wasm_bindgen(js_name = asciitectOutOfMemory)]
    fn page_out_of_memory();

    /// The page's `window.asciitectBackups`, ready before the program is loaded: where the
    /// browser's backup copies are kept (see `index.html`). Every call is `catch`: a JavaScript
    /// error is an `Err` here, never a trap of the program.
    type PageBackups;

    #[wasm_bindgen(method, getter, catch)]
    fn earlier(this: &PageBackups) -> Result<Array, JsValue>;

    #[wasm_bindgen(method, catch, js_name = text)]
    fn text_of(this: &PageBackups, id: &str) -> Result<Option<String>, JsValue>;

    #[wasm_bindgen(method, catch)]
    fn store(this: &PageBackups, text: &str) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch)]
    fn adopt(this: &PageBackups, id: &str) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch, js_name = drop)]
    fn remove(this: &PageBackups) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch)]
    fn discard(this: &PageBackups, ids: &Array) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch)]
    fn problem(this: &PageBackups) -> Result<Option<String>, JsValue>;
}

/// The page's backup object, or `None` when the window has none.
fn page_backups(window: &web_sys::Window) -> Option<PageBackups> {
    let object = Reflect::get(window.as_ref(), &JsValue::from_str(BACKUPS_KEY)).ok()?;
    object.is_object().then(|| object.unchecked_into())
}

/// The copies the page found when it opened, as it lists them: the oldest first. A copy the page
/// describes in a way that cannot be read is left out; so is the whole list when it cannot be
/// read at all.
fn earlier_of(page: &PageBackups) -> Vec<EarlierBackup> {
    let Ok(list) = page.earlier() else {
        return Vec::new();
    };
    list.iter()
        .filter_map(|copy| {
            let id = Reflect::get(&copy, &JsValue::from_str("id")) // text-ok
                .ok()?
                .as_string()?;
            let saved_at = Reflect::get(&copy, &JsValue::from_str("savedAt")) // text-ok
                .ok()?
                .as_f64()?;
            Some(EarlierBackup { id, saved_at })
        })
        .collect()
}

/// Every allocation of the program goes through it. A refusal is not always fatal (a careful
/// request, `try_reserve`, copes with it), so the page is only told, and it is a trap of the
/// program that makes it show that memory ran short.
#[global_allocator]
static ALLOCATOR: Announcing<std::alloc::System> =
    Announcing::new(std::alloc::System, page_out_of_memory);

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
    /// The page's backup object; `None` when it has none.
    backups: Option<PageBackups>,
    /// The copies that tabs now gone left, read once, when the page opened.
    earlier: Vec<EarlierBackup>,
}

impl WebBrowser {
    /// Listens for the page being left and for pastes. `ctx` is woken up when a file has
    /// arrived. The listeners live as long as the page.
    pub fn new(ctx: egui::Context) -> Result<Self, JsValue> {
        let window = web_sys::window().ok_or("the page has no window")?; // text-ok
        let document = window.document().ok_or("the page has no document")?; // text-ok
        let body = document.body().ok_or("the page has no body")?; // text-ok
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
        document.add_event_listener_with_callback("paste", on_paste.as_ref().unchecked_ref())?; // text-ok
        on_paste.forget();

        let warn = Rc::new(Cell::new(false));
        let on_leave = {
            let (warn, body) = (warn.clone(), body.clone());
            Closure::<dyn FnMut(Event)>::new(move |event: Event| {
                // Nothing to warn about: the page is left without a look at the document.
                if !warn.get() {
                    return;
                }
                // Only a running page has a drawing to lose: once it has stopped, what it held is
                // gone (or offered again from its backup), and asking would only get in the way
                // of Reload.
                let state = body.get_attribute("data-state"); // text-ok
                let running = state.as_deref() == Some("running"); // text-ok
                if !running {
                    return;
                }
                event.prevent_default();
                if let Some(event) = event.dyn_ref::<BeforeUnloadEvent>() {
                    event.set_return_value(&FileText::UnsavedChanges.to_string());
                }
            })
        };
        window
            .add_event_listener_with_callback("beforeunload", on_leave.as_ref().unchecked_ref())?; // text-ok
        on_leave.forget();

        let backups = page_backups(&window);
        let earlier = backups.as_ref().map(earlier_of).unwrap_or_default();
        Ok(Self {
            document,
            body,
            ctx,
            requests,
            chooser: RefCell::new(None),
            paste,
            warn,
            backups,
            earlier,
        })
    }

    /// Calls the page's backup object, if there is one. A JavaScript error is logged and goes
    /// no further: a backup that fails never stops the drawing.
    fn relay(&self, what: &str, call: impl FnOnce(&PageBackups) -> Result<(), JsValue>) {
        if let Some(Err(error)) = self.backups.as_ref().map(call) {
            log::warn!("The page could not {what}: {error:?}");
        }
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
        let input: HtmlInputElement = self.document.create_element("input")?.dyn_into()?; // text-ok
        input.set_type("file"); // text-ok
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
        input.add_event_listener_with_callback("change", on_change.as_ref().unchecked_ref())?; // text-ok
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
    let window = web_sys::window().ok_or("the page has no window")?; // text-ok
    let document = window.document().ok_or("the page has no document")?; // text-ok
    let body = document.body().ok_or("the page has no body")?; // text-ok
    let parts = Array::new();
    parts.push(&Uint8Array::from(bytes));
    let options = BlobPropertyBag::new();
    options.set_type("application/octet-stream"); // text-ok
    let blob = Blob::new_with_u8_array_sequence_and_options(&parts, &options)?;
    let address = Url::create_object_url_with_blob(&blob)?;
    let link: HtmlAnchorElement = document.create_element("a")?.dyn_into()?; // text-ok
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
            FileText::DownloadNotStarted {
                name: name.to_owned(),
            }
            .to_string()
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

    fn speak(&self, code: &str) {
        let Some(window) = web_sys::window() else {
            return;
        };
        let speak = Reflect::get(window.as_ref(), &JsValue::from_str(SPEAK_KEY)).ok();
        if let Some(speak) = speak.and_then(|f| f.dyn_into::<js_sys::Function>().ok()) {
            if let Err(error) = speak.call1(&JsValue::NULL, &JsValue::from_str(code)) {
                log::warn!("The page could not change its language: {error:?}"); // text-ok
            }
        }
    }

    // The backup copy is the page's object; these seven relay to it. The copies of tabs now gone
    // were read when the page opened, oldest first as the page lists them.

    fn earlier_backups(&self) -> Vec<EarlierBackup> {
        self.earlier.clone()
    }

    fn earlier_backup_text(&self, id: &str) -> Option<String> {
        self.backups.as_ref()?.text_of(id).ok().flatten()
    }

    fn store_backup(&self, text: &str) {
        self.relay("keep a backup", |page| page.store(text)); // text-ok
    }

    fn adopt_backup(&self, id: &str) {
        self.relay("take an earlier backup", |page| page.adopt(id)); // text-ok
    }

    fn drop_backup(&self) {
        self.relay("remove its backup", PageBackups::remove); // text-ok
    }

    fn discard_backups(&self, ids: &[String]) {
        let list = Array::new();
        for id in ids {
            list.push(&JsValue::from_str(id));
        }
        self.relay("discard backups", |page| page.discard(&list)); // text-ok
    }

    fn backup_problem(&self) -> Option<String> {
        // A page without the object, or one that fails to answer, keeps no backup as far as the
        // program can tell.
        match &self.backups {
            Some(page) => page
                .problem()
                .unwrap_or_else(|_| Some(FileText::BrowserKeepsNoBackup.to_string())),
            None => Some(FileText::BrowserKeepsNoBackup.to_string()),
        }
    }
}
