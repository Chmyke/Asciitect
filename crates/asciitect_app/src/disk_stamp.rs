//! ROLE: Tells whether another program changed a file after this one read or wrote it.
//! INVARIANTS: A date alone never says a file changed: touched, it is read again and compared by
//! its bytes. A file that cannot be examined counts as unchanged, so that saving it again, which
//! loses nothing, is never held back. The date of a file that was read is the one it had before
//! the read: a rewrite of the same length, whenever it comes after, then shows as another date.

use std::hash::{DefaultHasher, Hasher};
use std::path::Path;
use std::time::SystemTime;

/// What a file looked like when this program last read it or wrote it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DiskStamp {
    len: u64,
    /// `None` where the system gives no date.
    modified: Option<SystemTime>,
    hash: u64,
}

fn hash_of(bytes: &[u8]) -> u64 {
    let mut hasher = DefaultHasher::new();
    hasher.write(bytes);
    hasher.finish()
}

/// The date of a file before its bytes are read.
#[derive(Clone, Copy, Debug)]
pub struct DateBeforeReading {
    /// `None` where the system gives no date.
    modified: Option<SystemTime>,
}

impl DateBeforeReading {
    /// The stamp of the file whose content was read as `bytes`.
    pub fn with_bytes(self, bytes: &[u8]) -> DiskStamp {
        DiskStamp {
            len: bytes.len() as u64,
            modified: self.modified,
            hash: hash_of(bytes),
        }
    }
}

/// The date of the file at `path`, `None` where the system gives none.
fn modified_of(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .ok()
}

impl DiskStamp {
    /// The stamp of the file at `path`, whose content is `bytes`, just written to it. Its date is
    /// read from the disk now: a program that rewrites the file, at the same length, between the
    /// write and this call goes unseen. A file that is read takes its date first
    /// (`before_reading`).
    pub fn of(path: &Path, bytes: &[u8]) -> Self {
        Self::before_reading(path).with_bytes(bytes)
    }

    /// The date of the file at `path`, to be taken before its bytes are read: a program that
    /// rewrites the file from then on leaves a date that differs from the stamp's, even when the
    /// new bytes are as long as the old ones, so `changed` compares them.
    pub fn before_reading(path: &Path) -> DateBeforeReading {
        DateBeforeReading {
            modified: modified_of(path),
        }
    }

    /// Whether the file at `path` holds other bytes than the stamp's. Equal length and date say
    /// it does not without reading it; anything else sends for the bytes, since a backup tool or
    /// a synchronisation client touches files without changing them.
    pub fn changed(&self, path: &Path) -> bool {
        let Ok(metadata) = std::fs::metadata(path) else {
            return false;
        };
        if metadata.len() == self.len && metadata.modified().ok() == self.modified {
            return false;
        }
        std::fs::read(path).is_ok_and(|bytes| hash_of(&bytes) != self.hash)
    }
}

/// Reads the text of the project at `path`, with the stamp of the file as it was read.
pub fn read_to_string(path: &Path) -> std::io::Result<(String, DiskStamp)> {
    let date = DiskStamp::before_reading(path);
    let text = std::fs::read_to_string(path)?;
    let stamp = date.with_bytes(text.as_bytes());
    Ok((text, stamp))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    /// Writes `bytes` in a new file of a folder of its own.
    fn file_with(bytes: &[u8]) -> (tempfile::TempDir, std::path::PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("art.asciitect");
        std::fs::write(&path, bytes).unwrap();
        (dir, path)
    }

    /// Moves the modification time of `path` ten seconds on, so that no clock granularity can
    /// mistake the file for the one it was.
    fn ten_seconds_later(path: &std::path::Path) {
        let modified = std::fs::metadata(path).unwrap().modified().unwrap();
        std::fs::File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_modified(modified + Duration::from_secs(10))
            .unwrap();
    }

    #[test]
    fn a_disk_stamp_sees_another_program_s_change() {
        let (_dir, path) = file_with(b"mine");
        let stamp = DiskStamp::of(&path, b"mine");
        assert!(!stamp.changed(&path), "nothing happened to the file");
        // Other bytes of another length.
        std::fs::write(&path, b"theirs, and longer").unwrap();
        assert!(stamp.changed(&path));
        // Other bytes of the same length, found by what they are and not by their number.
        std::fs::write(&path, b"mind").unwrap();
        ten_seconds_later(&path);
        assert!(stamp.changed(&path));
    }

    #[test]
    fn a_touched_file_with_the_same_bytes_has_not_changed() {
        let (_dir, path) = file_with(b"mine");
        let stamp = DiskStamp::of(&path, b"mine");
        ten_seconds_later(&path);
        assert!(!stamp.changed(&path));
    }

    #[test]
    fn a_rewrite_of_the_same_length_during_the_read_is_seen() {
        let (_dir, path) = file_with(b"mine");
        // The date comes first, then the bytes: a program that rewrites the file in between, or
        // after, leaves another date. Its bytes may be as long as the old ones.
        let date = DiskStamp::before_reading(&path);
        let bytes = std::fs::read(&path).unwrap();
        std::fs::write(&path, b"mind").unwrap();
        ten_seconds_later(&path);
        assert!(date.with_bytes(&bytes).changed(&path));
    }

    #[test]
    fn a_file_read_whole_has_the_stamp_of_what_was_read() {
        let (_dir, path) = file_with(b"mine");
        let (text, stamp) = read_to_string(&path).unwrap();
        assert_eq!(text, "mine");
        assert!(!stamp.changed(&path));
        std::fs::write(&path, b"mind").unwrap();
        ten_seconds_later(&path);
        assert!(stamp.changed(&path));
    }

    #[test]
    fn a_file_that_cannot_be_read_gives_no_stamp() {
        let (dir, path) = file_with(&[0xff, 0xfe]);
        assert!(read_to_string(&path).is_err(), "not text");
        assert!(read_to_string(&dir.path().join("missing")).is_err());
    }

    #[test]
    fn a_removed_file_has_not_changed() {
        let (_dir, path) = file_with(b"mine");
        let stamp = DiskStamp::of(&path, b"mine");
        std::fs::remove_file(&path).unwrap();
        assert!(!stamp.changed(&path), "saving it again loses nothing");
    }
}
