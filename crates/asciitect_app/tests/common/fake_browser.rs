//! A stand-in for the browser: it keeps everything the editor asks of it, and hands files over
//! when the test decides they arrive.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

use asciitect_app::browser::{Arrival, Browser, FileKind, PickedFile};

#[derive(Default)]
pub struct FakeBrowser {
    /// Every request for a file, with the limit it carried.
    pub requests: RefCell<Vec<(FileKind, u64)>>,
    arrivals: RefCell<VecDeque<Arrival>>,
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
}

impl FakeBrowser {
    pub fn new() -> Rc<Self> {
        Rc::new(Self::default())
    }

    /// A file the person chose arrives.
    pub fn deliver_file(&self, name: &str, bytes: impl Into<Vec<u8>>) {
        self.arrivals
            .borrow_mut()
            .push_back(Arrival::File(PickedFile {
                name: name.to_owned(),
                bytes: bytes.into(),
            }));
    }

    pub fn deliver(&self, arrival: Arrival) {
        self.arrivals.borrow_mut().push_back(arrival);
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
    fn request_file(&self, kind: FileKind, limit: u64) {
        self.requests.borrow_mut().push((kind, limit));
        // The contract of the interface: an answer to an earlier request is dropped.
        self.arrivals.borrow_mut().clear();
    }

    fn take_arrival(&self) -> Option<Arrival> {
        self.arrivals.borrow_mut().pop_front()
    }

    fn download(&self, name: &str, bytes: &[u8]) {
        self.downloads
            .borrow_mut()
            .push((name.to_owned(), bytes.to_vec()));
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
