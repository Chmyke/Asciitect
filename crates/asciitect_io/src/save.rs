//! ROLE: Atomically replace project files and manage recovery file ownership.
//! INVARIANTS: A writer owns its temporary; a live backup owner holds its sidecar lock; a
//! sidecar goes only while held and with no backup of its name.

use std::ffi::OsStr;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Writes to an exclusively created sibling, then replaces the destination in one step.
pub fn save_atomic(path: &Path, text: &str) -> io::Result<()> {
    save_bytes_atomic(path, text.as_bytes())
}

/// Writes exactly the prepared binary bytes, preserving the old file on failure.
pub fn save_bytes_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let prepared = PreparedSave::write(path, bytes)?;
    let folder = prepared.folder();
    prepared.commit_patiently()?;
    tidy_folder(&folder);
    Ok(())
}

/// Start of the name of a temporary file, so that one left by a crash can be recognised.
const TEMPORARY_PREFIX: &str = ".asciitect-";
const TEMPORARY_SUFFIX: &str = ".tmp";

/// A temporary file older than this was left by a writer that stopped: no save takes so long.
const ORPHAN_AGE: Duration = Duration::from_secs(60 * 60);

/// How long a save waits between two tries to replace a file another program holds open, as a
/// virus scanner or a file indexer does for a moment after it was written: about 0.45 s in all.
#[cfg(windows)]
const HELD_FILE_WAITS: [Duration; 7] = [
    Duration::from_millis(10),
    Duration::from_millis(20),
    Duration::from_millis(40),
    Duration::from_millis(80),
    Duration::from_millis(100),
    Duration::from_millis(100),
    Duration::from_millis(100),
];

/// A fully written sibling that can be committed or dropped without changing the target.
pub struct PreparedSave {
    temporary: PathBuf,
    target: PathBuf,
}

impl PreparedSave {
    /// Writes `bytes` next to the file `path` names, through a link if it is one. The
    /// temporary name has a fixed length, so a long file name still fits the system's limit;
    /// on Unix it takes the permissions of the file it replaces.
    fn write(path: &Path, bytes: &[u8]) -> io::Result<Self> {
        let target = followed(path);
        let dir = folder_of(&target);
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let tag = (stamp as u32) ^ std::process::id().rotate_left(16);
        for attempt in 0_u64.. {
            let temporary = dir.join(format!(
                "{TEMPORARY_PREFIX}{tag:08x}-{attempt}{TEMPORARY_SUFFIX}"
            ));
            let mut file = match fs::File::create_new(&temporary) {
                Ok(file) => file,
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            };
            let prepared = Self {
                temporary,
                target: target.clone(),
            };
            let written = file
                .write_all(bytes)
                .and_then(|()| keep_permissions(&file, &target))
                .and_then(|()| file.sync_all());
            drop(file);
            written?;
            return Ok(prepared);
        }
        Err(io::Error::other("could not allocate a temporary file"))
    }

    /// Replaces the target with the written file, in one step and in one try, so that a caller
    /// holding a lock never waits. `tidy_folder` on `folder` afterwards makes the change
    /// survive a power cut; it is slower, so a caller holding a lock calls it once the lock is
    /// released.
    pub fn commit(self) -> io::Result<()> {
        fs::rename(&self.temporary, &self.target)
    }

    /// Like `commit`, for a caller that holds no lock. On Windows a program that holds the
    /// target open (access denied, sharing or lock violation) lets it go within moments, so the
    /// replacement is tried again after each wait of `HELD_FILE_WAITS` before giving up.
    pub fn commit_patiently(self) -> io::Result<()> {
        #[cfg(windows)]
        for wait in HELD_FILE_WAITS {
            match fs::rename(&self.temporary, &self.target) {
                Err(error) if is_held(&error) => std::thread::sleep(wait),
                attempt => return attempt,
            }
        }
        self.commit()
    }

    /// The folder the file is written in.
    pub fn folder(&self) -> PathBuf {
        folder_of(&self.target)
    }
}

impl Drop for PreparedSave {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.temporary);
    }
}

/// Whether `error` says that another program holds the file: Windows reports access denied (5),
/// a sharing violation (32) or a lock violation (33).
#[cfg(windows)]
fn is_held(error: &io::Error) -> bool {
    matches!(error.raw_os_error(), Some(5 | 32 | 33))
}

/// The file a write at `path` replaces: the end of the link when `path` is a symbolic link
/// that leads somewhere, so the link stays a link; `path` itself otherwise.
fn followed(path: &Path) -> PathBuf {
    let is_link = fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_symlink());
    if is_link && let Ok(end) = fs::canonicalize(path) {
        return end;
    }
    path.to_owned()
}

/// The folder of `file`; the current folder for a bare file name.
fn folder_of(file: &Path) -> PathBuf {
    match file.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir.to_owned(),
        _ => PathBuf::from("."),
    }
}

/// Gives the new file the permissions of the one it replaces. Windows gives a new file the
/// rights of its folder, and its only permission bit is read-only, which would forbid the
/// replacement: nothing is copied there.
#[cfg(unix)]
fn keep_permissions(file: &fs::File, target: &Path) -> io::Result<()> {
    match fs::metadata(target) {
        Ok(meta) => file.set_permissions(meta.permissions()),
        Err(_) => Ok(()),
    }
}

#[cfg(not(unix))]
fn keep_permissions(_file: &fs::File, _target: &Path) -> io::Result<()> {
    Ok(())
}

/// After a save in `dir`: makes the rename survive a power cut, and removes this program's
/// temporary files that writers which stopped left there. Best effort: a failure changes
/// nothing that was saved.
pub fn tidy_folder(dir: &Path) {
    sync_folder(dir);
    remove_orphans(dir);
}

/// Makes the rename itself survive a power cut. Best effort: Windows offers no way to open a
/// folder for this, and a file system without it still has the new file.
#[cfg(unix)]
fn sync_folder(dir: &Path) {
    if let Ok(folder) = fs::File::open(dir) {
        let _ = folder.sync_all();
    }
}

#[cfg(not(unix))]
fn sync_folder(_dir: &Path) {}

/// Removes this program's temporary files of `dir` older than `ORPHAN_AGE`. A failure only
/// leaves a file for a later save to remove.
fn remove_orphans(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let now = SystemTime::now();
    for entry in entries.filter_map(Result::ok) {
        let age = || {
            entry
                .metadata()
                .and_then(|meta| meta.modified())
                .ok()
                .and_then(|modified| now.duration_since(modified).ok())
        };
        if is_orphan(&entry.file_name(), age) {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// Whether the entry `name` is a temporary of this program that a writer which stopped left.
/// The name is read first and `age` is asked only of a name that is ours: a folder holds many
/// files that are not, and asking each one its date can cost a system call per entry.
fn is_orphan(name: &OsStr, age: impl FnOnce() -> Option<Duration>) -> bool {
    let ours = name
        .to_str()
        .is_some_and(|name| name.starts_with(TEMPORARY_PREFIX) && name.ends_with(TEMPORARY_SUFFIX));
    ours && age().is_some_and(|age| age > ORPHAN_AGE)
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
        self.prepare(name, text)?.commit()?;
        tidy_folder(&self.dir);
        Ok(())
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

    /// Removes the locks of sessions that died before writing a backup: no backup beside them,
    /// nobody holding them, and older than `ORPHAN_AGE`, so that a launch still between
    /// creating its lock and taking it is left alone. A failure only leaves an empty file.
    pub fn forget_dead_locks(&self) {
        let Ok(entries) = fs::read_dir(&self.dir) else {
            return;
        };
        let now = SystemTime::now();
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            if path.extension().is_none_or(|extension| extension != "lock") {
                continue;
            }
            let Some(name) = path.file_stem().and_then(|name| name.to_str()) else {
                continue;
            };
            let old = entry
                .metadata()
                .and_then(|meta| meta.modified())
                .ok()
                .and_then(|modified| now.duration_since(modified).ok())
                .is_some_and(|age| age > ORPHAN_AGE);
            if !old {
                continue;
            }
            // `forget` keeps a lock whose backup exists; the claim proves nobody runs it.
            if let Ok(_claim) = self.claim(name) {
                let _ = self.forget(name);
            }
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

    #[cfg(unix)]
    #[test]
    fn saving_through_a_link_writes_the_file_it_leads_to() {
        let dir = tempfile::tempdir().unwrap();
        let real = dir.path().join("real.asciitect");
        let link = dir.path().join("link.asciitect");
        fs::write(&real, "old").unwrap();
        std::os::unix::fs::symlink(&real, &link).unwrap();
        save_atomic(&link, "new").unwrap();
        assert!(
            fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(fs::read_to_string(&real).unwrap(), "new");
        assert_eq!(
            entries(dir.path()),
            vec!["link.asciitect", "real.asciitect"]
        );
    }

    #[cfg(unix)]
    #[test]
    fn saving_keeps_the_permissions_of_the_file_it_replaces() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("art.asciitect");
        fs::write(&path, "old").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
        save_atomic(&path, "new").unwrap();
        let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o640);
    }

    #[test]
    fn a_long_file_name_still_saves() {
        let dir = tempfile::tempdir().unwrap();
        // Most systems allow 255 bytes per name; the old temporary added 33 to it.
        let path = dir.path().join(format!("{}.asciitect", "a".repeat(240)));
        save_atomic(&path, "text").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "text");
        assert_eq!(entries(dir.path()).len(), 1);
    }

    #[test]
    fn a_save_removes_old_temporaries_a_crash_left_and_no_others() {
        let dir = tempfile::tempdir().unwrap();
        let old = dir.path().join(".asciitect-deadbeef-0.tmp");
        let fresh = dir.path().join(".asciitect-feedface-0.tmp");
        let foreign = dir.path().join("notes.tmp");
        for file in [&old, &fresh, &foreign] {
            fs::write(file, "x").unwrap();
        }
        let long_ago = SystemTime::now() - Duration::from_secs(2 * 60 * 60);
        for file in [&old, &foreign] {
            fs::File::options()
                .write(true)
                .open(file)
                .unwrap()
                .set_modified(long_ago)
                .unwrap();
        }
        save_atomic(&dir.path().join("art.asciitect"), "text").unwrap();
        assert_eq!(
            entries(dir.path()),
            vec![".asciitect-feedface-0.tmp", "art.asciitect", "notes.tmp"],
            "a writer may still be using the fresh one; the other is not ours"
        );
    }

    /// Runs `during` while another thread keeps `path` open without sharing, as a virus scanner
    /// or a file indexer does. The file is let go after `hold`, or as soon as `during` returns.
    #[cfg(windows)]
    fn while_held<T>(path: &Path, hold: Duration, during: impl FnOnce() -> T) -> T {
        use std::os::windows::fs::OpenOptionsExt;
        let (held, ready) = std::sync::mpsc::channel();
        let (release, wait) = std::sync::mpsc::channel::<()>();
        std::thread::scope(|scope| {
            scope.spawn(move || {
                let _file = fs::OpenOptions::new()
                    .read(true)
                    .share_mode(0)
                    .open(path)
                    .unwrap();
                held.send(()).unwrap();
                let _ = wait.recv_timeout(hold);
            });
            ready.recv().unwrap();
            let result = during();
            drop(release);
            result
        })
    }

    #[cfg(windows)]
    #[test]
    fn a_file_held_for_a_moment_is_still_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("art.asciitect");
        fs::write(&path, "old").unwrap();
        let saved = while_held(&path, Duration::from_millis(100), || {
            save_atomic(&path, "new")
        });
        saved.unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "new");
        assert_eq!(entries(dir.path()), vec!["art.asciitect"]);
    }

    #[cfg(windows)]
    #[test]
    fn a_file_held_for_long_fails_and_keeps_what_was_there() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("art.asciitect");
        fs::write(&path, "old").unwrap();
        // The holder lets go as soon as the save gives up, so the test waits for the save's
        // patience only, not for the three seconds it was ready to hold.
        let saved = while_held(&path, Duration::from_secs(3), || save_atomic(&path, "new"));
        let error = saved.unwrap_err();
        assert!(
            is_held(&error),
            "the save failed because the file is held: {error:?}"
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), "old");
        assert_eq!(entries(dir.path()), vec!["art.asciitect"]);
    }

    #[test]
    fn only_our_temporaries_are_asked_their_age() {
        let asked = std::cell::Cell::new(0);
        let age = || {
            asked.set(asked.get() + 1);
            Some(2 * ORPHAN_AGE)
        };
        for name in ["notes.tmp", "art.asciitect", ".asciitect-x.txt"] {
            assert!(!is_orphan(OsStr::new(name), age), "{name}");
        }
        assert_eq!(
            asked.get(),
            0,
            "a folder holds many files that are not ours"
        );
        assert!(is_orphan(OsStr::new(".asciitect-0000abcd-0.tmp"), age));
        assert_eq!(asked.get(), 1);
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

    /// Makes `name` in `dir` look written `ago` before now.
    fn age(dir: &Path, name: &str, ago: Duration) {
        let file = fs::File::options()
            .write(true)
            .open(dir.join(name))
            .unwrap();
        file.set_modified(SystemTime::now() - ago).unwrap();
    }

    #[test]
    fn a_dead_lock_without_backup_goes_once_it_is_old() {
        let dir = tempfile::tempdir().unwrap();
        let recovery = Recovery::new(dir.path());
        let old = ORPHAN_AGE + Duration::from_secs(60);
        // A session that died before writing a backup.
        drop(recovery.claim("dead").unwrap());
        age(dir.path(), "dead.lock", old);
        // One that died after writing one: its backup is offered at the next launch.
        drop(recovery.claim("kept").unwrap());
        recovery.store("kept", "x").unwrap();
        age(dir.path(), "kept.lock", old);
        // One still running, for long, without a backup yet.
        let running = recovery.claim("running").unwrap();
        age(dir.path(), "running.lock", old);
        // One that died a moment ago: it may be a launch still starting.
        drop(recovery.claim("recent").unwrap());
        fs::write(dir.path().join("notes.lock.txt"), "x").unwrap();
        recovery.forget_dead_locks();
        assert_eq!(
            entries(dir.path()),
            vec![
                "kept.asciitect",
                "kept.lock",
                "notes.lock.txt",
                "recent.lock",
                "running.lock"
            ]
        );
        drop(running);
        assert!(
            Recovery::new(dir.path().join("missing")).list().is_empty(),
            "a missing folder is no error"
        );
        Recovery::new(dir.path().join("missing")).forget_dead_locks();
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
