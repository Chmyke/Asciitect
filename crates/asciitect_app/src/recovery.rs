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
    /// The revision in the backup file, `None` when there is no file.
    stored: Option<u64>,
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
            recovery: Recovery::new(dir),
            name,
            stored: None,
            next_at: INTERVAL,
        }
    }

    /// Backups left by earlier runs, oldest first.
    pub fn leftovers(&self) -> Vec<PathBuf> {
        let own = format!("{}.asciitect", self.name);
        self.recovery
            .list()
            .into_iter()
            .filter(|path| path.file_name().is_none_or(|name| *name != *own))
            .collect()
    }

    /// Called every frame with the time in seconds. Backs up a changed document once
    /// the interval has passed, removes the backup once the document is saved.
    /// Returns the seconds until the next check.
    pub fn tick(&mut self, now: f64, editor: &Editor) -> io::Result<f64> {
        if now < self.next_at {
            return Ok(self.next_at - now);
        }
        self.next_at = now + INTERVAL;
        if !editor.is_modified() {
            self.clear()?;
        } else if self.stored != Some(editor.session.revision()) {
            self.store(editor)?;
        }
        Ok(INTERVAL)
    }

    fn store(&mut self, editor: &Editor) -> io::Result<()> {
        let text = write_project(editor.session.doc());
        self.recovery.store(&self.name, &text)?;
        self.stored = Some(editor.session.revision());
        Ok(())
    }

    /// Removes this run's backup: the work is saved, or it was deliberately dropped.
    pub fn clear(&mut self) -> io::Result<()> {
        if self.stored.take().is_some() {
            self.recovery.clear(&self.name)?;
        }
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
        std::fs::remove_file(path).map_err(|e| about(&e))?;
        Ok(editor)
    }

    /// Deletes backups of earlier runs.
    pub fn discard(&self, paths: &[PathBuf]) -> io::Result<()> {
        for path in paths {
            std::fs::remove_file(path)?;
        }
        Ok(())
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
        assert_eq!(autosave.tick(1.0, &editor).unwrap(), INTERVAL - 1.0);
        assert!(backups(dir.path()).is_empty(), "too early");
        autosave.tick(INTERVAL, &editor).unwrap();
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
        autosave.tick(INTERVAL, &editor).unwrap();
        editor.mark_saved(dir.path().join("art.asciitect"));
        autosave.tick(2.0 * INTERVAL, &editor).unwrap();
        assert!(backups(dir.path()).is_empty());
        let blank = Editor::blank(4, 3).unwrap();
        autosave.tick(3.0 * INTERVAL, &blank).unwrap();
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
        crashed.tick(INTERVAL, &editor).unwrap();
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
    fn a_failed_backup_is_reported_and_the_work_goes_on() {
        let dir = tempfile::tempdir().unwrap();
        let blocked = dir.path().join("not-a-folder");
        std::fs::write(&blocked, "x").unwrap();
        let mut autosave = Autosave::new(blocked);
        let mut editor = edited();
        assert!(autosave.tick(INTERVAL, &editor).is_err());
        editor.session.pointer_down(2, 2);
        editor.session.pointer_up(2, 2);
        assert!(
            autosave.tick(2.0 * INTERVAL, &editor).is_err(),
            "it keeps trying"
        );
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
