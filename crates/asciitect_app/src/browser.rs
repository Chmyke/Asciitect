//! What the page can do for the editor, as a small interface. The steps of the browser version
//! (asking for a file, the file that arrives later, a download, the settings, the warning
//! before leaving, the backup copy of the drawing) are ordinary code written against it,
//! compiled everywhere, and replayed on the desktop with a stand-in. Only the browser build's
//! own layer calls the real browser, and no rule lives there.

use std::collections::VecDeque;
use std::rc::Rc;

use asciitect_text::FileText;

use crate::preferences::PreferencesStore;

pub mod backup;
pub mod memory;

/// The biggest file the editor reads from the browser, in bytes. A file above it is refused
/// before it is read.
pub const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;

/// The sort of file the editor asks the browser for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    /// A drawing, `.asciitect`.
    Project,
    /// A font: a bitmap font, `.asciifont`, or an outline font to convert, `.ttf` or `.otf`
    /// (see `is_outline_font`).
    Font,
    /// An image to lay under the drawing: PNG, JPEG or GIF.
    Image,
}

impl FileKind {
    /// The extensions the chooser offers, as an HTML `accept` list.
    pub fn accept(self) -> &'static str {
        match self {
            Self::Project => ".asciitect",        // text-ok
            Self::Font => ".asciifont,.ttf,.otf", // text-ok
            Self::Image => ".png,.jpg,.jpeg,.gif,image/png,image/jpeg,image/gif", // text-ok
        }
    }

    /// What the file is called in a message.
    pub fn noun(self) -> FileText {
        match self {
            Self::Project => FileText::ProjectFile,
            Self::Font => FileText::FontFile,
            Self::Image => FileText::ImageFile,
        }
    }

    /// The biggest file of this kind called `name` the editor takes, in bytes: a bigger one is
    /// refused before it is read. An outline font and an image are held to what their importer
    /// accepts, every other file to `MAX_FILE_BYTES`.
    pub fn limit(self, name: &str) -> u64 {
        match self {
            Self::Font if is_outline_font(name) => asciitect_io::MAX_IMPORT_BYTES as u64,
            Self::Image => asciitect_io::MAX_IMAGE_FILE_BYTES as u64,
            Self::Project | Self::Font => MAX_FILE_BYTES,
        }
    }

    /// The refusal of a file called `name` bigger than its `limit`; a message about the file
    /// puts the name and ": " before it. For a font these are the desktop's own limits and
    /// words; a project has no size limit on the desktop, its 64 MiB is the page's own.
    pub fn too_large(self, name: &str) -> String {
        FileText::FileTooLarge {
            noun: Box::new(self.noun()),
            mib: self.limit(name) / 1024 / 1024,
        }
        .to_string()
    }
}

/// Whether the font file called `name` is an outline font to convert, `.ttf` or `.otf` in any
/// case, rather than an `.asciifont` read as it is. The name decides, not the content: it is
/// known before the file is read, so an outline font above its own limit is refused unread.
pub fn is_outline_font(name: &str) -> bool {
    std::path::Path::new(name)
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            extension.eq_ignore_ascii_case("ttf") || extension.eq_ignore_ascii_case("otf") // text-ok
        })
}

/// Whether an item a paste hands over, of `kind` (`"file"` or `"string"`) and of the media
/// type the browser gives it, is an image to take: a file whose type starts with `image/`, in
/// any case. Which images can be read is the importer's business, not the paste's.
pub fn is_pasted_image(kind: &str, media_type: &str) -> bool {
    kind == "file" // text-ok
        && media_type
            .get(..6)
            .is_some_and(|start| start.eq_ignore_ascii_case("image/")) // text-ok
}

/// Whether a file of `size` bytes, as the browser reports it (a floating-point number), is above
/// `limit` and must be refused before it is read. A size that is not a size (not a number,
/// negative or infinite) counts as above: a file nobody can measure is not read. Below 2^53 a
/// `f64` holds every byte count exactly, so a file of exactly `limit` bytes is accepted and one
/// byte more is refused.
pub fn exceeds(size: f64, limit: u64) -> bool {
    !(size.is_finite() && size >= 0.0 && size <= limit as f64)
}

/// A file the person chose, read whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickedFile {
    /// The file's name as the browser gives it, without a folder.
    pub name: String,
    /// The whole content of the file.
    pub bytes: Vec<u8>,
}

/// What came of a request for a file.
#[derive(Debug, PartialEq, Eq)]
pub enum Arrival {
    /// The file was read whole.
    File(PickedFile),
    /// The file is above the limit of its kind for its name: it was not read.
    TooLarge {
        /// The file's name as the browser gives it.
        name: String,
        /// The size the browser reported, in bytes.
        size: u64,
    },
    /// The browser could not read the file.
    Unreadable {
        /// The file's name as the browser gives it.
        name: String,
        /// What went wrong, in words that follow the name.
        reason: String,
    },
    /// The paste waited for held no image: text, or nothing.
    NoImage,
}

impl Arrival {
    /// The arrival of a file the browser could not read, with the words the person sees after
    /// the file's name.
    pub fn unreadable(name: String) -> Self {
        Self::Unreadable {
            name,
            reason: FileText::BrowserCouldNotRead.to_string(),
        }
    }
}

/// Which request for a file an answer belongs to. Only the latest request's answers are kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ticket(u64);

/// The mailbox between the requests for a file and their answers, shared by every `Browser`.
/// It holds the contract that a new request makes the answers to earlier ones worthless: they
/// are discarded when the new request begins, and an answer that arrives late for an earlier
/// request is dropped. A ticket is the identity of a request, not a single use: every delivery
/// for the latest ticket is kept, in order, until it is taken.
#[derive(Debug, Default)]
pub struct Requests {
    latest: u64,
    waiting: VecDeque<Arrival>,
}

impl Requests {
    /// Starts a request: discards every arrival not taken yet, and returns the ticket that the
    /// answers to this request must carry. Earlier tickets are worthless from now on.
    pub fn begin(&mut self) -> Ticket {
        self.latest += 1;
        self.waiting.clear();
        Ticket(self.latest)
    }

    /// The ticket of the latest request; the first one before any request is made.
    pub fn latest(&self) -> Ticket {
        Ticket(self.latest)
    }

    /// Keeps `arrival` for `take`, unless `ticket` is not the latest one: then it answers a request
    /// that has been replaced, and it is dropped. Says whether it was kept.
    pub fn deliver(&mut self, ticket: Ticket, arrival: Arrival) -> bool {
        if ticket != self.latest() {
            return false;
        }
        self.waiting.push_back(arrival);
        true
    }

    /// The oldest arrival kept and not taken yet, removing it.
    pub fn take(&mut self) -> Option<Arrival> {
        self.waiting.pop_front()
    }
}

/// A copy of a drawing that a tab of this browser left behind when it went.
#[derive(Clone, Debug, PartialEq)]
pub struct EarlierBackup {
    /// What names the copy to the browser; it means nothing else.
    pub id: String,
    /// When the copy was last written, in milliseconds since 1970, by the page's clock.
    pub saved_at: f64,
}

/// What the browser knows how to do. Every call returns at once: a file chosen arrives later,
/// through `take_arrival`.
pub trait Browser {
    /// Opens the browser's chooser for files of `kind`. A file above `kind.limit` for its name is
    /// not read: it arrives as `Arrival::TooLarge`. A cancelled chooser sends nothing. A new
    /// request discards any arrival of an earlier request that `take_arrival` has not handed
    /// over yet, so a slow answer to one request is never taken as the answer to the next.
    fn request_file(&self, kind: FileKind);

    /// The oldest arrival not handed over yet, removing it, or `None` when nothing is waiting.
    /// Only answers to the latest request are kept (see `request_file`).
    fn take_arrival(&self) -> Option<Arrival>;

    /// Waits for the person to paste an image in the page: the next paste answers this request,
    /// with the image it holds sent as a file, held to the limit of `FileKind::Image`, or with
    /// `Arrival::NoImage` when it holds none; either way the wait is over. Like `request_file`,
    /// it discards the arrivals of earlier requests, and a later request replaces it. A paste
    /// nobody asked for sends nothing.
    fn arm_paste(&self);

    /// Stops waiting for the paste `arm_paste` asked for: a paste from now on sends nothing.
    fn disarm_paste(&self);

    /// Hands `bytes` to the person as a downloaded file called `name`. Whether the browser
    /// writes it is not known to the page; an error says, with the name, that the download
    /// could not even start.
    fn download(&self, name: &str, bytes: &[u8]) -> Result<(), String>;

    /// The text of the settings kept in the page's memory; `None` when there is none or the
    /// memory cannot be read.
    fn read_preferences(&self) -> Option<String>;

    /// Keeps the text of the settings in the page's memory. Returns false when the memory
    /// refuses it.
    fn write_preferences(&self, text: &str) -> bool;

    /// Raises or lowers the browser's confirmation before the tab is closed, reloaded or left.
    fn warn_before_leaving(&self, warn: bool);

    /// Tells the page the language the interface now speaks (`en`, `fr`), so that its own texts
    /// (the banner, the screens of a failure) follow. Nothing to do where there is no page.
    fn speak(&self, _code: &str) {}

    /// The copies that tabs now gone left behind, oldest first, as found when the page opened.
    /// Empty when there is none or the browser's storage cannot be read.
    fn earlier_backups(&self) -> Vec<EarlierBackup>;

    /// The text of the earlier copy `id`, a project file, as read when the page opened. `None`
    /// only when this tab already adopted or discarded it, or when the page keeps no backup. It is
    /// not told whether another tab took the same copy meanwhile: two tabs that opened together
    /// can both recover it, and nothing is lost, since each one's adoption re-keys the text
    /// under its own tab.
    fn earlier_backup_text(&self, id: &str) -> Option<String>;

    /// Keeps `text`, a project file, as this tab's copy, replacing the one it kept before. The
    /// call returns at once and the browser answers later, so a refusal may show in
    /// `backup_problem` only after the call: the reason stays there until a copy is kept.
    fn store_backup(&self, text: &str);

    /// Makes the earlier copy `id` this tab's copy, replacing the one it kept before, then removes
    /// it as an earlier one: the work is never without a copy. Like `store_backup`, it ends later,
    /// and a failure shows in `backup_problem` after the call.
    fn adopt_backup(&self, id: &str);

    /// Removes this tab's copy, and forgets why a copy could not be kept: there is nothing left to
    /// keep. One already gone is fine.
    fn drop_backup(&self);

    /// Deletes the earlier copies `ids`. One already gone is fine; the others still go.
    fn discard_backups(&self, ids: &[String]);

    /// Why the last copy could not be kept, in words that follow "Automatic backup failed: ";
    /// `None` once a copy is kept.
    fn backup_problem(&self) -> Option<String>;
}

/// The settings of the browser version: the page's memory, behind the same store as the
/// desktop's file.
pub struct BrowserStore(pub Rc<dyn Browser>);

impl PreferencesStore for BrowserStore {
    fn read(&self) -> Option<String> {
        self.0.read_preferences()
    }

    fn write(&self, text: &str) -> bool {
        self.0.write_preferences(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_offers_its_own_extensions_and_one_chooser_takes_every_font() {
        assert_eq!(FileKind::Project.accept(), ".asciitect");
        assert_eq!(FileKind::Font.accept(), ".asciifont,.ttf,.otf");
        assert_eq!(
            FileKind::Image.accept(),
            ".png,.jpg,.jpeg,.gif,image/png,image/jpeg,image/gif"
        );
        assert_eq!(FileKind::Project.noun().to_string(), "Project file");
        assert_eq!(FileKind::Font.noun().to_string(), "Font file");
        assert_eq!(FileKind::Image.noun().to_string(), "Image file");
    }

    #[test]
    fn an_image_is_held_to_what_the_importer_reads_whatever_its_name() {
        for name in ["photo.png", "photo.jpg", "photo", "image.ttf"] {
            assert_eq!(
                FileKind::Image.limit(name),
                asciitect_io::MAX_IMAGE_FILE_BYTES as u64,
                "{name}"
            );
        }
        assert_eq!(
            FileKind::Image.too_large("photo.png"),
            "Image file exceeds the 64 MiB limit."
        );
    }

    #[test]
    fn a_paste_takes_a_file_of_any_image_type_and_nothing_else() {
        for media_type in [
            "image/png",
            "image/jpeg",
            "image/gif",
            "image/webp",
            "IMAGE/PNG",
        ] {
            assert!(is_pasted_image("file", media_type), "{media_type}");
        }
        assert!(
            !is_pasted_image("string", "image/png"),
            "text that names one"
        );
        for media_type in [
            "text/plain",
            "text/html",
            "application/pdf",
            "",
            "image",
            "imagé/",
        ] {
            assert!(!is_pasted_image("file", media_type), "{media_type}");
        }
    }

    #[test]
    fn an_outline_font_is_told_by_its_extension_in_any_case() {
        for outline in [
            "Abel.ttf",
            "Abel.otf",
            "ABEL.TTF",
            "Abel.Otf",
            "my font.v2.ttf",
        ] {
            assert!(is_outline_font(outline), "{outline}");
        }
        for bitmap in [
            "tiny.asciifont",
            "Abel.ttf.asciifont",
            "ttf",
            ".ttf",
            "Abel.ttc",
            "Abel",
            "",
        ] {
            assert!(!is_outline_font(bitmap), "{bitmap}");
        }
    }

    #[test]
    fn an_outline_font_is_held_to_what_the_importer_takes_and_the_refusal_says_so() {
        assert_eq!(FileKind::Project.limit("castle.asciitect"), MAX_FILE_BYTES);
        assert_eq!(FileKind::Font.limit("tiny.asciifont"), MAX_FILE_BYTES);
        assert_eq!(FileKind::Font.limit("Abel"), MAX_FILE_BYTES);
        assert_eq!(FileKind::Font.limit("Abel.ttf"), 16 * 1024 * 1024);
        assert_eq!(
            FileKind::Font.limit("ABEL.OTF"),
            asciitect_io::MAX_IMPORT_BYTES as u64
        );
        assert_eq!(
            FileKind::Font.too_large("Abel.ttf"),
            "Font file exceeds the 16 MiB limit."
        );
        assert_eq!(
            FileKind::Font.too_large("tiny.asciifont"),
            "Font file exceeds the 64 MiB limit."
        );
        assert_eq!(
            FileKind::Project.too_large("castle.asciitect"),
            "Project file exceeds the 64 MiB limit."
        );
    }

    #[test]
    fn a_size_is_refused_only_above_the_limit_and_when_it_is_not_a_size() {
        let limit = MAX_FILE_BYTES;
        assert!(!exceeds(0.0, limit));
        assert!(!exceeds((limit - 1) as f64, limit));
        assert!(!exceeds(limit as f64, limit), "exactly the limit is taken");
        assert!(exceeds((limit + 1) as f64, limit), "one byte more is not");
        assert!(exceeds(-1.0, limit));
        assert!(exceeds(f64::NAN, limit));
        assert!(exceeds(f64::INFINITY, limit));
        assert!(exceeds(f64::NEG_INFINITY, limit));
        assert!(!exceeds(0.0, 0) && exceeds(1.0, 0));
    }

    #[test]
    fn an_unreadable_file_is_named_with_the_words_the_person_sees() {
        assert_eq!(
            Arrival::unreadable("gone.asciitect".to_owned()),
            Arrival::Unreadable {
                name: "gone.asciitect".to_owned(),
                reason: "the browser could not read the file".to_owned(),
            }
        );
    }

    fn file(name: &str) -> Arrival {
        Arrival::File(PickedFile {
            name: name.to_owned(),
            bytes: Vec::new(),
        })
    }

    fn name_of(arrival: Option<Arrival>) -> Option<String> {
        match arrival {
            Some(Arrival::File(file)) => Some(file.name),
            Some(other) => panic!("{other:?}"),
            None => None,
        }
    }

    #[test]
    fn an_answer_is_kept_until_it_is_taken_once() {
        let mut requests = Requests::default();
        let ticket = requests.begin();
        assert!(requests.deliver(ticket, file("a")));
        assert_eq!(name_of(requests.take()).as_deref(), Some("a"));
        assert_eq!(requests.take(), None);
    }

    #[test]
    fn a_new_request_discards_the_arrivals_of_the_earlier_one() {
        let mut requests = Requests::default();
        let first = requests.begin();
        assert!(requests.deliver(first, file("slow")));
        let second = requests.begin();
        assert_eq!(requests.take(), None, "the slow answer is gone");
        assert!(requests.deliver(second, file("fresh")));
        assert_eq!(name_of(requests.take()).as_deref(), Some("fresh"));
    }

    #[test]
    fn a_late_answer_to_a_replaced_request_is_dropped_and_the_new_one_is_kept() {
        let mut requests = Requests::default();
        let first = requests.begin();
        let second = requests.begin();
        assert!(requests.deliver(second, file("B")));
        assert!(
            !requests.deliver(first, file("A")),
            "A answers a replaced request"
        );
        assert_eq!(name_of(requests.take()).as_deref(), Some("B"));
        assert_eq!(requests.take(), None, "A never shows up");
    }

    #[test]
    fn a_late_answer_arriving_before_the_new_answer_is_dropped_too() {
        let mut requests = Requests::default();
        let first = requests.begin();
        let second = requests.begin();
        assert!(!requests.deliver(first, file("A")));
        assert!(requests.deliver(second, file("B")));
        assert_eq!(name_of(requests.take()).as_deref(), Some("B"));
        assert_eq!(requests.take(), None);
    }

    #[test]
    fn a_ticket_is_the_identity_of_a_request_so_all_its_deliveries_are_kept_in_order() {
        let mut requests = Requests::default();
        let ticket = requests.begin();
        assert!(requests.deliver(ticket, file("one")));
        assert!(requests.deliver(ticket, file("two")));
        assert_eq!(name_of(requests.take()).as_deref(), Some("one"));
        assert_eq!(name_of(requests.take()).as_deref(), Some("two"));
        assert_eq!(requests.take(), None);
    }

    #[test]
    fn before_any_request_the_latest_ticket_is_the_one_answers_are_kept_for() {
        let mut requests = Requests::default();
        let ticket = requests.latest();
        assert!(requests.deliver(ticket, file("early")));
        assert_eq!(name_of(requests.take()).as_deref(), Some("early"));
        let first = requests.begin();
        assert_ne!(first, ticket);
        assert_eq!(requests.latest(), first);
        assert!(!requests.deliver(ticket, file("older")));
    }

    #[test]
    fn the_limit_is_sixty_four_mebibytes() {
        assert_eq!(MAX_FILE_BYTES, 67_108_864);
    }
}
