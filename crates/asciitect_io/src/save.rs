use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Writes a file without ever leaving it half-written: the text goes to
/// `<path>.tmp` first, then replaces `path` in one step.
pub fn save_atomic(path: &Path, text: &str) -> io::Result<()> {
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".tmp");
    let temporary = PathBuf::from(temporary);
    let saved = write_synced(&temporary, text).and_then(|()| fs::rename(&temporary, path));
    if saved.is_err() {
        // Best effort: the original file is what matters, and it is untouched.
        let _ = fs::remove_file(&temporary);
    }
    saved
}

fn write_synced(path: &Path, text: &str) -> io::Result<()> {
    let mut file = fs::File::create(path)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()
}

/// A folder of automatic backups, one file per open document.
pub struct Recovery {
    dir: PathBuf,
}

impl Recovery {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    pub fn store(&self, name: &str, text: &str) -> io::Result<()> {
        let path = self.path(name)?;
        fs::create_dir_all(&self.dir)?;
        save_atomic(&path, text)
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
