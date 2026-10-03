//! Automatic backups of unsaved work, offered again after a crash. Desktop only.

use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use asciitect_io::{Recovery, read_project, write_project};

use crate::editor::Editor;

/// Seconds between two backups of a changed document.
pub const INTERVAL: f64 = 10.0;

/// Where Asciitect keeps its own files: `%APPDATA%\Asciitect` on Windows,
/// `~/Library/Application Support/Asciitect` on macOS, `~/.local/share/asciitect` elsewhere.
pub fn data_dir(var: impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    if cfg!(windows) {
        var("APPDATA").map(|dir| PathBuf::from(dir).join("Asciitect"))
    } else if cfg!(target_os = "macos") {
        let home = PathBuf::from(var("HOME")?);
        Some(home.join("Library/Application Support/Asciitect"))
    } else {
        let data = var("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| var("HOME").map(|home| PathBuf::from(home).join(".local/share")))?;
        Some(data.join("asciitect"))
    }
}

/// The backup folder of this user, from the real environment.
pub fn recovery_dir() -> Option<PathBuf> {
    data_dir(|name| std::env::var(name).ok()).map(|dir| dir.join("recovery"))
}

/// Backs up the open document every `INTERVAL` seconds while it has unsaved changes.
pub struct Autosave {
    recovery: Recovery,
    /// This launch's backup name, so two windows never share a file.
    name: String,
    /// Where this launch's backup lives.
    file: PathBuf,
    /// The revision of the document whose content is in the file, `None` when unknown.
    stored: Option<u64>,
    /// This launch's backup file is believed to exist.
    has_file: bool,
    /// The error of the last check, kept until a check succeeds.
    problem: Option<String>,
    next_at: f64,
}

impl Autosave {
    /// Backups named after this launch: its start time and process.
    pub fn new(dir: PathBuf) -> Self {
        let millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |time| time.as_millis());
        Self::named(dir, format!("session-{millis:016}-{}", std::process::id()))
    }

    /// `name` uses letters, digits, `-` and `_` only.
    pub fn named(dir: PathBuf, name: String) -> Self {
        Self {
            file: dir.join(format!("{name}.asciitect")),
            recovery: Recovery::new(dir),
            name,
            stored: None,
            has_file: false,
            problem: None,
            next_at: INTERVAL,
        }
    }

    /// Backups left by earlier runs, oldest first.
    pub fn leftovers(&self) -> Vec<PathBuf> {
        self.recovery
            .list()
            .into_iter()
            .filter(|path| *path != self.file)
            .collect()
    }

    /// Called every frame with the time in seconds. At each check, backs up a changed
    /// document, or removes the backup once the document is saved; between checks it
    /// changes nothing. Returns the seconds until the next check.
    pub fn tick(&mut self, now: f64, editor: &Editor) -> f64 {
        if now < self.next_at {
            return self.next_at - now;
        }
        self.next_at = now + INTERVAL;
        self.problem = self.check(editor).err().map(|error| error.to_string());
        INTERVAL
    }

    /// The error of the last check, until a later check succeeds.
    pub fn problem(&self) -> Option<&str> {
        self.problem.as_deref()
    }

    /// The window now shows another document: whatever the file holds is out of date.
    pub fn document_replaced(&mut self) {
        self.stored = None;
    }

    fn check(&mut self, editor: &Editor) -> io::Result<()> {
        if !editor.is_modified() {
            self.clear()
        } else if self.stored != Some(editor.session.revision()) || !self.file.exists() {
            // A missing file is written again: another window may have discarded it.
            self.store(editor)
        } else {
            Ok(())
        }
    }

    fn store(&mut self, editor: &Editor) -> io::Result<()> {
        let text = write_project(editor.session.doc());
        self.recovery.store(&self.name, &text)?;
        self.stored = Some(editor.session.revision());
        self.has_file = true;
        Ok(())
    }

    /// Removes this run's backup: the work is saved, or it was deliberately dropped.
    /// A backup that could not be removed stays known, so the next call tries again.
    pub fn clear(&mut self) -> io::Result<()> {
        if self.has_file {
            self.recovery.clear(&self.name)?;
            self.has_file = false;
        }
        self.stored = None;
        Ok(())
    }

    /// Opens a backup left by an earlier run. It becomes this run's backup at once,
    /// then the old file goes: the work is never without a copy on disk.
    pub fn recover(&mut self, path: &Path) -> Result<Editor, String> {
        let about = |error: &dyn std::fmt::Display| format!("{}: {error}", path.display());
        let text = std::fs::read_to_string(path).map_err(|e| about(&e))?;
        let doc = read_project(&text).map_err(|e| about(&e))?;
        let editor = Editor::recovered(doc);
        self.store(&editor).map_err(|e| about(&e))?;
        if let Err(error) = std::fs::remove_file(path) {
            // The window keeps its document, so the file no longer matches it.
            self.stored = None;
            return Err(about(&error));
        }
        Ok(editor)
    }

    /// Deletes backups of earlier runs. One already gone is fine; the others still go.
    pub fn discard(&self, paths: &[PathBuf]) -> io::Result<()> {
        let mut result = Ok(());
        for path in paths {
            match std::fs::remove_file(path) {
                Err(error) if error.kind() != io::ErrorKind::NotFound && result.is_ok() => {
                    result = Err(error);
                }
                _ => {}
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edited() -> Editor {
        let mut editor = Editor::blank(4, 3).unwrap();
        editor.session.pointer_down(1, 1);
        editor.session.pointer_up(1, 1);
        editor
    }

    fn backups(dir: &Path) -> Vec<PathBuf> {
        Recovery::new(dir).list()
    }

    #[test]
    fn a_changed_document_is_backed_up_after_the_interval() {
        let dir = tempfile::tempdir().unwrap();
        let mut autosave = Autosave::new(dir.path().to_owned());
        let editor = edited();
        assert_eq!(autosave.tick(1.0, &editor), INTERVAL - 1.0);
        assert!(backups(dir.path()).is_empty(), "too early");
        autosave.tick(INTERVAL, &editor);
        assert!(autosave.problem().is_none());
        let files = backups(dir.path());
        assert_eq!(files.len(), 1);
        let text = std::fs::read_to_string(&files[0]).unwrap();
        assert_eq!(&read_project(&text).unwrap(), editor.session.doc());
    }

    #[test]
    fn a_saved_document_needs_no_backup() {
        let dir = tempfile::tempdir().unwrap();
        let mut autosave = Autosave::new(dir.path().to_owned());
        let mut editor = edited();
        autosave.tick(INTERVAL, &editor);
        editor.mark_saved(dir.path().join("art.asciitect"));
        autosave.tick(2.0 * INTERVAL, &editor);
        assert!(backups(dir.path()).is_empty());
        let blank = Editor::blank(4, 3).unwrap();
        autosave.tick(3.0 * INTERVAL, &blank);
        assert!(
            backups(dir.path()).is_empty(),
            "an untouched document has nothing to keep"
        );
    }

    #[test]
    fn a_backup_from_an_earlier_run_is_recovered_without_a_gap() {
        let dir = tempfile::tempdir().unwrap();
        let editor = edited();
        let mut crashed = Autosave::named(dir.path().to_owned(), "session-crashed".to_owned());
        crashed.tick(INTERVAL, &editor);
        let mut next = Autosave::named(dir.path().to_owned(), "session-next".to_owned());
        let leftovers = next.leftovers();
        assert_eq!(leftovers.len(), 1);
        let recovered = next.recover(&leftovers[0]).unwrap();
        assert_eq!(recovered.session.doc(), editor.session.doc());
        assert!(recovered.is_modified());
        let files = backups(dir.path());
        assert_eq!(files.len(), 1, "the old file went once the new one existed");
        assert!(files[0].ends_with("session-next.asciitect"));
        assert!(
            next.leftovers().is_empty(),
            "this run's own backup is not a leftover"
        );
    }

    #[test]
    fn a_failed_backup_is_reported_until_a_check_succeeds() {
        let dir = tempfile::tempdir().unwrap();
        let blocked = dir.path().join("not-a-folder");
        std::fs::write(&blocked, "x").unwrap();
        let mut autosave = Autosave::new(blocked.clone());
        let mut editor = edited();
        autosave.tick(INTERVAL, &editor);
        assert!(autosave.problem().is_some());
        autosave.tick(INTERVAL + 1.0, &editor);
        assert!(
            autosave.problem().is_some(),
            "the report stays between two checks"
        );
        editor.session.pointer_down(2, 2);
        editor.session.pointer_up(2, 2);
        autosave.tick(2.0 * INTERVAL, &editor);
        assert!(autosave.problem().is_some(), "it keeps trying");
        std::fs::remove_file(&blocked).unwrap();
        autosave.tick(3.0 * INTERVAL, &editor);
        assert!(autosave.problem().is_none(), "a good check clears it");
        assert_eq!(backups(&blocked).len(), 1);
    }

    #[test]
    fn a_new_document_at_the_same_revision_is_backed_up() {
        let dir = tempfile::tempdir().unwrap();
        let mut autosave = Autosave::new(dir.path().to_owned());
        let first = edited();
        autosave.tick(INTERVAL, &first);
        let mut second = Editor::blank(6, 2).unwrap();
        second.session.pointer_down(5, 1);
        second.session.pointer_up(5, 1);
        assert_eq!(
            second.session.revision(),
            first.session.revision(),
            "revisions restart with each document"
        );
        autosave.document_replaced();
        autosave.tick(2.0 * INTERVAL, &second);
        let files = backups(dir.path());
        assert_eq!(files.len(), 1);
        let text = std::fs::read_to_string(&files[0]).unwrap();
        assert_eq!(&read_project(&text).unwrap(), second.session.doc());
    }

    #[test]
    fn a_replaced_document_that_is_unmodified_drops_the_old_backup() {
        let dir = tempfile::tempdir().unwrap();
        let mut autosave = Autosave::new(dir.path().to_owned());
        autosave.tick(INTERVAL, &edited());
        autosave.document_replaced();
        autosave.tick(2.0 * INTERVAL, &Editor::blank(4, 3).unwrap());
        assert!(backups(dir.path()).is_empty());
    }

    #[test]
    fn a_backup_deleted_from_outside_is_written_again() {
        let dir = tempfile::tempdir().unwrap();
        let mut autosave = Autosave::new(dir.path().to_owned());
        let editor = edited();
        autosave.tick(INTERVAL, &editor);
        let file = backups(dir.path()).remove(0);
        std::fs::remove_file(&file).unwrap();
        autosave.tick(2.0 * INTERVAL, &editor);
        assert_eq!(backups(dir.path()), vec![file]);
    }

    #[test]
    fn a_backup_that_cannot_be_removed_is_removed_at_a_later_check() {
        let dir = tempfile::tempdir().unwrap();
        let mut autosave = Autosave::new(dir.path().to_owned());
        let mut editor = edited();
        autosave.tick(INTERVAL, &editor);
        // A folder where the file was: removing "the file" fails.
        std::fs::remove_file(&autosave.file).unwrap();
        std::fs::create_dir(&autosave.file).unwrap();
        editor.mark_saved(dir.path().join("art.asciitect"));
        autosave.tick(2.0 * INTERVAL, &editor);
        assert!(autosave.problem().is_some());
        std::fs::remove_dir(&autosave.file).unwrap();
        std::fs::write(&autosave.file, "old").unwrap();
        autosave.tick(3.0 * INTERVAL, &editor);
        assert!(autosave.problem().is_none());
        assert!(
            backups(dir.path()).is_empty(),
            "the failed clear was retried"
        );
    }

    #[test]
    fn discarding_a_backup_already_gone_is_fine() {
        let dir = tempfile::tempdir().unwrap();
        let autosave = Autosave::new(dir.path().to_owned());
        let kept = dir.path().join("session-kept.asciitect");
        std::fs::write(&kept, "x").unwrap();
        let gone = dir.path().join("session-gone.asciitect");
        autosave.discard(&[gone, kept.clone()]).unwrap();
        assert!(!kept.exists(), "the others still go");
    }

    #[test]
    fn the_data_folder_follows_the_system_conventions() {
        let vars = |name: &str| match name {
            "APPDATA" => Some("C:/Users/ada/AppData/Roaming".to_owned()),
            "HOME" => Some("/home/ada".to_owned()),
            _ => None,
        };
        let expected = if cfg!(windows) {
            PathBuf::from("C:/Users/ada/AppData/Roaming/Asciitect")
        } else if cfg!(target_os = "macos") {
            PathBuf::from("/home/ada/Library/Application Support/Asciitect")
        } else {
            PathBuf::from("/home/ada/.local/share/asciitect")
        };
        assert_eq!(data_dir(vars), Some(expected));
        assert_eq!(data_dir(|_| None), None);
    }
}
