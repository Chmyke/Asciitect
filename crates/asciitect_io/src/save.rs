//! ROLE: Atomically replace project files and manage recovery file ownership.
//! INVARIANTS: A writer owns its temporary; a live backup owner holds its sidecar lock; a
//! sidecar goes only while held and with no backup of its name.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Writes to an exclusively created sibling, then replaces the destination in one step.
pub fn save_atomic(path: &Path, text: &str) -> io::Result<()> {
    save_bytes_atomic(path, text.as_bytes())
}

/// Writes exactly the prepared binary bytes, preserving the old file on failure.
pub fn save_bytes_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    PreparedSave::write(path, bytes)?.commit()
}

/// A fully written sibling that can be committed or dropped without changing the target.
pub struct PreparedSave {
    temporary: PathBuf,
    target: PathBuf,
}

impl PreparedSave {
    fn write(path: &Path, bytes: &[u8]) -> io::Result<Self> {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        for attempt in 0_u64.. {
            let mut temporary = path.as_os_str().to_owned();
            temporary.push(format!(".{}.{stamp}.{attempt}.tmp", std::process::id()));
            let temporary = PathBuf::from(temporary);
            let mut file = match fs::File::create_new(&temporary) {
                Ok(file) => file,
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            };
            let prepared = Self {
                temporary,
                target: path.to_owned(),
            };
            let written = file.write_all(bytes).and_then(|()| file.sync_all());
            drop(file);
            written?;
            return Ok(prepared);
        }
        Err(io::Error::other("could not allocate a temporary file"))
    }

    /// Replaces the target with the written file.
    pub fn commit(self) -> io::Result<()> {
        fs::rename(&self.temporary, &self.target)
    }
}

impl Drop for PreparedSave {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.temporary);
    }
}

/// A folder of automatic backups, one file per open document.
pub struct Recovery {
    dir: PathBuf,
}

impl Recovery {
    /// A recovery folder at `dir`; nothing is created before a backup is written or claimed.
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    /// Writes the backup `name` atomically, creating the folder if needed; a name that is empty
    /// or not only ASCII letters, digits, `-` and `_` is an `InvalidInput` error.
    pub fn store(&self, name: &str, text: &str) -> io::Result<()> {
        self.prepare(name, text)?.commit()
    }

    /// Prepares a backup outside the caller's commit/cancellation critical section.
    pub fn prepare(&self, name: &str, text: &str) -> io::Result<PreparedSave> {
        let path = self.path(name)?;
        fs::create_dir_all(&self.dir)?;
        PreparedSave::write(&path, text.as_bytes())
    }

    /// Claims a backup until the returned file closes; stale locks expire with the process.
    pub fn claim(&self, name: &str) -> io::Result<fs::File> {
        let lock = self.path(name)?.with_extension("lock");
        fs::create_dir_all(&self.dir)?;
        // PITFALL: keep the sidecar inode stable while its backup exists; unlinking it could
        // create two owners. Only `forget` removes it, once there is nothing to own.
        let file = fs::File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(lock)?;
        file.try_lock().map_err(io::Error::from)?;
        Ok(file)
    }

    /// Removes the lock of `name` once its backup is gone, so that finished sessions leave
    /// nothing behind. Call it only while holding the claim of `name`: whoever opens the lock
    /// afterwards finds no backup to own. A lock already gone is not an error.
    pub fn forget(&self, name: &str) -> io::Result<()> {
        let backup = self.path(name)?;
        if backup.exists() {
            return Ok(());
        }
        match fs::remove_file(backup.with_extension("lock")) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    /// Backups left by a previous run, sorted by name.
    pub fn list(&self) -> Vec<PathBuf> {
        let Ok(entries) = fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        let mut files: Vec<PathBuf> = entries
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .filter(|path| {
                path.extension()
                    .is_some_and(|extension| extension == "asciitect")
                    && path.is_file()
            })
            .collect();
        files.sort();
        files
    }

    /// Removes a backup. A backup that is already gone is not an error.
    pub fn clear(&self, name: &str) -> io::Result<()> {
        match fs::remove_file(self.path(name)?) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    fn path(&self, name: &str) -> io::Result<PathBuf> {
        let safe = !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !safe {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "recovery names use letters, digits, `-` and `_`",
            ));
        }
        Ok(self.dir.join(format!("{name}.asciitect")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entries(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn save_replaces_the_file_and_leaves_no_temporary() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("art.asciitect");
        save_atomic(&path, "first").unwrap();
        save_atomic(&path, "second").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "second");
        assert_eq!(entries(dir.path()), vec!["art.asciitect"]);
    }

    #[test]
    fn a_failed_save_keeps_what_was_there() {
        let dir = tempfile::tempdir().unwrap();
        // A non-empty directory cannot be replaced by a file.
        let target = dir.path().join("occupied");
        fs::create_dir(&target).unwrap();
        fs::write(target.join("keep.txt"), "kept").unwrap();
        assert!(save_atomic(&target, "new").is_err());
        assert_eq!(fs::read_to_string(target.join("keep.txt")).unwrap(), "kept");
        assert_eq!(
            entries(dir.path()),
            vec!["occupied"],
            "the temporary file is removed"
        );
    }

    #[test]
    fn saving_into_a_missing_folder_fails_cleanly() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("missing").join("art.asciitect");
        assert!(save_atomic(&path, "text").is_err());
        assert!(entries(dir.path()).is_empty());
    }

    #[test]
    fn saving_does_not_overwrite_another_writers_temporary() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("art.asciitect");
        let interrupted = dir.path().join("art.asciitect.tmp");
        fs::write(&interrupted, "another writer's unfinished work").unwrap();
        save_atomic(&path, "finished").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "finished");
        assert_eq!(
            fs::read_to_string(interrupted).unwrap(),
            "another writer's unfinished work"
        );
    }

    #[test]
    fn concurrent_writers_each_publish_one_complete_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("art.asciitect");
        let first = "a".repeat(256 * 1024);
        let second = "b".repeat(256 * 1024);
        let barrier = std::sync::Barrier::new(2);
        std::thread::scope(|scope| {
            let a = scope.spawn(|| {
                barrier.wait();
                save_atomic(&path, &first)
            });
            let b = scope.spawn(|| {
                barrier.wait();
                save_atomic(&path, &second)
            });
            a.join().unwrap().unwrap();
            b.join().unwrap().unwrap();
        });
        let saved = fs::read_to_string(&path).unwrap();
        assert!(saved == first || saved == second);
        assert_eq!(entries(dir.path()), vec!["art.asciitect"]);
    }

    #[test]
    fn recovery_stores_lists_and_clears() {
        let dir = tempfile::tempdir().unwrap();
        let recovery = Recovery::new(dir.path().join("recover"));
        assert!(recovery.list().is_empty(), "a missing folder lists nothing");
        recovery.store("untitled-2", "two").unwrap();
        recovery.store("untitled-1", "one").unwrap();
        recovery.store("untitled-1", "one again").unwrap();
        let files = recovery.list();
        assert_eq!(files.len(), 2);
        assert!(files[0].ends_with("untitled-1.asciitect"));
        assert_eq!(fs::read_to_string(&files[0]).unwrap(), "one again");
        recovery.clear("untitled-1").unwrap();
        recovery.clear("untitled-1").unwrap();
        assert_eq!(recovery.list().len(), 1);
    }

    #[test]
    fn recovery_lists_only_project_files() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("notes.txt"), "x").unwrap();
        fs::write(dir.path().join("b.asciitect.tmp"), "x").unwrap();
        let recovery = Recovery::new(dir.path());
        recovery.store("a", "x").unwrap();
        let listed = recovery.list();
        assert_eq!(listed.len(), 1);
        assert!(listed[0].ends_with("a.asciitect"), "{listed:?}");
    }

    #[test]
    fn a_held_lock_is_forgotten_once_its_backup_is_gone() {
        let dir = tempfile::tempdir().unwrap();
        let recovery = Recovery::new(dir.path());
        let claim = recovery.claim("session-1").unwrap();
        recovery.store("session-1", "x").unwrap();
        recovery.forget("session-1").unwrap();
        assert_eq!(
            entries(dir.path()),
            vec!["session-1.asciitect", "session-1.lock"],
            "a backup keeps its lock"
        );
        recovery.clear("session-1").unwrap();
        recovery.forget("session-1").unwrap();
        recovery.forget("session-1").unwrap();
        assert!(entries(dir.path()).is_empty());
        drop(claim);
        assert!(recovery.forget("../escape").is_err());
    }

    #[test]
    fn recovery_rejects_names_that_could_leave_its_folder() {
        let dir = tempfile::tempdir().unwrap();
        let recovery = Recovery::new(dir.path().join("recover"));
        for name in ["", "../escape", "a/b", "a\\b", "c:evil", "dot.name"] {
            let error = recovery.store(name, "x").unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::InvalidInput, "{name:?}");
            assert!(recovery.clear(name).is_err(), "{name:?}");
        }
        assert_eq!(entries(dir.path()), Vec::<String>::new());
    }
}
