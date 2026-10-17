//! ROLE: Tells whether another program changed a file after this one read or wrote it.
//! INVARIANTS: A date alone never says a file changed: touched, it is read again and compared by
//! its bytes. A file that cannot be examined counts as unchanged, so that saving it again, which
//! loses nothing, is never held back.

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

impl DiskStamp {
    /// The stamp of the file at `path`, whose content is `bytes`: what was just read from it, or
    /// just written to it. Its date is read from the disk now.
    pub fn of(path: &Path, bytes: &[u8]) -> Self {
        Self {
            len: bytes.len() as u64,
            modified: std::fs::metadata(path)
                .and_then(|metadata| metadata.modified())
                .ok(),
            hash: hash_of(bytes),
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
    fn a_removed_file_has_not_changed() {
        let (_dir, path) = file_with(b"mine");
        let stamp = DiskStamp::of(&path, b"mine");
        std::fs::remove_file(&path).unwrap();
        assert!(!stamp.changed(&path), "saving it again loses nothing");
    }
}
