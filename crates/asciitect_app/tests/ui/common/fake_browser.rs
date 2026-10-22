//! A stand-in for the browser: it keeps everything the editor asks of it, and hands files over
//! when the test decides they arrive.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use asciitect_app::browser::{Arrival, Browser, EarlierBackup, FileKind, PickedFile, Requests};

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
    /// The copies that tabs now gone left behind, oldest first, each with its text.
    pub earlier: RefCell<Vec<(EarlierBackup, String)>>,
    /// The copy of this tab, if it has one.
    pub backup: RefCell<Option<String>>,
    /// Every text the editor asked to keep as this tab's copy, whether or not it was kept.
    pub stores: RefCell<Vec<String>>,
    /// The ids of the earlier copies this tab took, in order.
    pub adopted: RefCell<Vec<String>>,
    /// The ids of the earlier copies the editor asked to delete, in order.
    pub discarded: RefCell<Vec<String>>,
    /// Why the last copy could not be kept, until one is.
    pub problem: RefCell<Option<String>>,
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

    /// A tab now gone left `text` as its copy, saved at `saved_at` (milliseconds since 1970).
    /// Later calls leave more recent copies.
    pub fn leave_backup(&self, id: &str, saved_at: f64, text: &str) {
        self.earlier.borrow_mut().push((
            EarlierBackup {
                id: id.to_owned(),
                saved_at,
            },
            text.to_owned(),
        ));
    }

    /// The ids of the earlier copies still in the browser, oldest first.
    pub fn earlier_backups_left(&self) -> Vec<String> {
        self.earlier
            .borrow()
            .iter()
            .map(|(backup, _)| backup.id.clone())
            .collect()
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

    fn earlier_backups(&self) -> Vec<EarlierBackup> {
        self.earlier
            .borrow()
            .iter()
            .map(|(backup, _)| backup.clone())
            .collect()
    }

    fn earlier_backup_text(&self, id: &str) -> Option<String> {
        self.earlier
            .borrow()
            .iter()
            .find(|(backup, _)| backup.id == id)
            .map(|(_, text)| text.clone())
    }

    fn store_backup(&self, text: &str) {
        self.stores.borrow_mut().push(text.to_owned());
        *self.backup.borrow_mut() = Some(text.to_owned());
    }

    fn adopt_backup(&self, id: &str) {
        self.adopted.borrow_mut().push(id.to_owned());
        let mut earlier = self.earlier.borrow_mut();
        if let Some(at) = earlier.iter().position(|(backup, _)| backup.id == id) {
            let (_, text) = earlier.remove(at);
            *self.backup.borrow_mut() = Some(text);
        }
    }

    fn drop_backup(&self) {
        *self.backup.borrow_mut() = None;
        *self.problem.borrow_mut() = None;
    }

    fn discard_backups(&self, ids: &[String]) {
        self.discarded.borrow_mut().extend(ids.iter().cloned());
        self.earlier
            .borrow_mut()
            .retain(|(backup, _)| !ids.contains(&backup.id));
    }

    fn backup_problem(&self) -> Option<String> {
        self.problem.borrow().clone()
    }
}
