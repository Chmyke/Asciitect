//! What the page can do for the editor, as a small interface. The steps of the browser version
//! (asking for a file, the file that arrives later, a download, the settings, the warning
//! before leaving) are ordinary code written against it, compiled everywhere, and replayed on
//! the desktop with a stand-in. Only the browser build's own layer calls the real browser, and
//! no rule lives there.

use std::rc::Rc;

use crate::preferences::PreferencesStore;

/// The biggest file the editor reads from the browser, in bytes. A file above it is refused
/// before it is read.
pub const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;

/// The sort of file the editor asks the browser for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    /// A drawing, `.asciitect`.
    Project,
    /// A bitmap font, `.asciifont`.
    Font,
    /// An outline font to convert, `.ttf` or `.otf`.
    OutlineFont,
}

impl FileKind {
    /// The extensions the chooser offers, as an HTML `accept` list.
    pub fn accept(self) -> &'static str {
        match self {
            Self::Project => ".asciitect",
            Self::Font => ".asciifont",
            Self::OutlineFont => ".ttf,.otf",
        }
    }

    /// What the file is called in a message.
    pub fn noun(self) -> &'static str {
        match self {
            Self::Project => "Project file",
            Self::Font | Self::OutlineFont => "Font file",
        }
    }

    /// The biggest file of this kind the editor takes, in bytes: a bigger one is refused before it
    /// is read. An outline font is held to what the importer accepts, the others to
    /// `MAX_FILE_BYTES`.
    pub fn limit(self) -> u64 {
        match self {
            Self::Project | Self::Font => MAX_FILE_BYTES,
            Self::OutlineFont => asciitect_io::MAX_IMPORT_BYTES as u64,
        }
    }

    /// The refusal of a file bigger than `limit()`, as the desktop words it; a message about a
    /// named file puts the name and ": " before it.
    pub fn too_large(self) -> String {
        format!(
            "{} exceeds the {} MiB limit.",
            self.noun(),
            self.limit() / 1024 / 1024
        )
    }
}

/// A file the person chose, read whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickedFile {
    pub name: String,
    pub bytes: Vec<u8>,
}

/// What came of a request for a file.
#[derive(Debug, PartialEq, Eq)]
pub enum Arrival {
    File(PickedFile),
    /// The file is above the limit given with the request: it was not read.
    TooLarge {
        name: String,
        size: u64,
    },
    /// The browser could not read the file.
    Unreadable {
        name: String,
        reason: String,
    },
}

/// What the browser knows how to do. Every call returns at once: a file chosen arrives later,
/// through `take_arrival`.
pub trait Browser {
    /// Opens the browser's chooser for files of `kind`. A file above `limit` bytes is not read:
    /// it arrives as `Arrival::TooLarge`. A cancelled chooser sends nothing. A new request
    /// discards any arrival of an earlier request that `take_arrival` has not handed over yet,
    /// so a slow answer to one request is never taken as the answer to the next.
    fn request_file(&self, kind: FileKind, limit: u64);

    /// The oldest arrival not handed over yet, removing it, or `None` when nothing is waiting.
    /// Only answers to the latest request are kept (see `request_file`).
    fn take_arrival(&self) -> Option<Arrival>;

    /// Hands `bytes` to the person as a downloaded file called `name`. Whether the browser
    /// writes it is not known to the page.
    fn download(&self, name: &str, bytes: &[u8]);

    /// The text of the settings kept in the page's memory; `None` when there is none or the
    /// memory cannot be read.
    fn read_preferences(&self) -> Option<String>;

    /// Keeps the text of the settings in the page's memory. Returns false when the memory
    /// refuses it.
    fn write_preferences(&self, text: &str) -> bool;

    /// Raises or lowers the browser's confirmation before the tab is closed, reloaded or left.
    fn warn_before_leaving(&self, warn: bool);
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
    fn each_kind_offers_its_own_extensions() {
        assert_eq!(FileKind::Project.accept(), ".asciitect");
        assert_eq!(FileKind::Font.accept(), ".asciifont");
        assert_eq!(FileKind::OutlineFont.accept(), ".ttf,.otf");
        assert_eq!(FileKind::Project.noun(), "Project file");
        assert_eq!(FileKind::Font.noun(), "Font file");
        assert_eq!(FileKind::OutlineFont.noun(), "Font file");
    }

    #[test]
    fn an_outline_font_is_held_to_what_the_importer_takes_and_the_refusal_says_so() {
        assert_eq!(FileKind::Project.limit(), MAX_FILE_BYTES);
        assert_eq!(FileKind::Font.limit(), MAX_FILE_BYTES);
        assert_eq!(FileKind::OutlineFont.limit(), 16 * 1024 * 1024);
        assert_eq!(
            FileKind::OutlineFont.limit(),
            asciitect_io::MAX_IMPORT_BYTES as u64
        );
        assert_eq!(
            FileKind::OutlineFont.too_large(),
            "Font file exceeds the 16 MiB limit."
        );
        assert_eq!(
            FileKind::Font.too_large(),
            "Font file exceeds the 64 MiB limit."
        );
        assert_eq!(
            FileKind::Project.too_large(),
            "Project file exceeds the 64 MiB limit."
        );
    }

    #[test]
    fn the_limit_is_sixty_four_mebibytes() {
        assert_eq!(MAX_FILE_BYTES, 67_108_864);
    }
}
