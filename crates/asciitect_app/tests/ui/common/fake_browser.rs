//! A stand-in for the browser: it keeps everything the editor asks of it, and hands files over
//! when the test decides they arrive.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use asciitect_app::browser::{Arrival, Browser, FileKind, PickedFile, Requests};

#[derive(Default)]
pub struct FakeBrowser {
    /// Every request for a file: the kind of file asked for.
    pub requests: RefCell<Vec<FileKind>>,
    /// How many times the editor asked for the next image pasted in the page.
    pub pastes: Cell<u32>,
    /// Whether the page waits for a pasted image: from a request for one until another request,
    /// or until the editor stops waiting.
    pub armed: Cell<bool>,
    /// The mailbox of the real browser layer too: one implementation of the contract.
    mailbox: RefCell<Requests>,
    /// Every download, in order: the name and the bytes.
    pub downloads: RefCell<Vec<(String, Vec<u8>)>>,
    /// The settings text kept in the page's memory.
    pub memory: RefCell<Option<String>>,
    /// Every text the editor asked the memory to keep, whether or not it was kept.
    pub writes: RefCell<Vec<String>>,
    /// The memory refuses to be read and written, as in a private window.
    pub memory_refused: Cell<bool>,
    /// Every change of the warning before leaving.
    pub leaving: RefCell<Vec<bool>>,
    /// The page cannot start a download.
    pub download_refused: Cell<bool>,
}

impl FakeBrowser {
    pub fn new() -> Rc<Self> {
        Rc::new(Self::default())
    }

    /// A file the person chose arrives, or an image the person pasted: the page hands both over
    /// the same way.
    pub fn deliver_file(&self, name: &str, bytes: impl Into<Vec<u8>>) {
        self.deliver(Arrival::File(PickedFile {
            name: name.to_owned(),
            bytes: bytes.into(),
        }));
    }

    /// An answer to the latest request arrives.
    pub fn deliver(&self, arrival: Arrival) {
        let mut mailbox = self.mailbox.borrow_mut();
        let ticket = mailbox.latest();
        mailbox.deliver(ticket, arrival);
    }

    /// The names of the downloads so far.
    pub fn download_names(&self) -> Vec<String> {
        self.downloads
            .borrow()
            .iter()
            .map(|(name, _)| name.clone())
            .collect()
    }
}

impl Browser for FakeBrowser {
    fn request_file(&self, kind: FileKind) {
        self.requests.borrow_mut().push(kind);
        self.armed.set(false);
        // The contract of the interface: an answer to an earlier request is dropped.
        self.mailbox.borrow_mut().begin();
    }

    fn take_arrival(&self) -> Option<Arrival> {
        self.mailbox.borrow_mut().take()
    }

    fn arm_paste(&self) {
        self.pastes.set(self.pastes.get() + 1);
        self.armed.set(true);
        // A request like any other: an answer to an earlier one is dropped.
        self.mailbox.borrow_mut().begin();
    }

    fn disarm_paste(&self) {
        self.armed.set(false);
    }

    fn download(&self, name: &str, bytes: &[u8]) -> Result<(), String> {
        if self.download_refused.get() {
            return Err(format!("{name}: the browser could not start the download"));
        }
        self.downloads
            .borrow_mut()
            .push((name.to_owned(), bytes.to_vec()));
        Ok(())
    }

    fn read_preferences(&self) -> Option<String> {
        if self.memory_refused.get() {
            return None;
        }
        self.memory.borrow().clone()
    }

    fn write_preferences(&self, text: &str) -> bool {
        self.writes.borrow_mut().push(text.to_owned());
        if self.memory_refused.get() {
            return false;
        }
        *self.memory.borrow_mut() = Some(text.to_owned());
        true
    }

    fn warn_before_leaving(&self, warn: bool) {
        self.leaving.borrow_mut().push(warn);
    }
}
