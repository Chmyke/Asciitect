//! ROLE: Schedule desktop recovery snapshots and protect each live window's backup.
//! OWNER: App owns Autosave; a worker shares its lease until its write has ended.
//! INVARIANTS: One job in flight; only the newest pending snapshot is retained.

mod worker;

use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use asciitect_io::{Recovery, read_project};
use asciitect_text::FileText;
use eframe::egui::os::OperatingSystem;

use crate::editor::Editor;
use worker::{Snapshot, Worker};

/// Seconds between two backups of a changed document.
pub const INTERVAL: f64 = 10.0;

/// Where Asciitect keeps its own files on this system (see `data_dir_for`).
pub fn data_dir(var: impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    data_dir_for(OperatingSystem::from_target_os(), var)
}

/// Where Asciitect keeps its own files on `os`: `%APPDATA%\Asciitect` on Windows,
/// `~/Library/Application Support/Asciitect` on macOS, `$XDG_DATA_HOME/asciitect` or
/// `~/.local/share/asciitect` elsewhere. `var` reads the environment, so that the rule of every
/// system can be tried on any system.
///
/// Of the variables that hold a Unix path (`HOME`, `XDG_DATA_HOME`), a value that is empty or
/// not absolute is ignored, as the XDG specification wants: a folder relative to wherever the
/// program happens to start would scatter the user's files. An empty `APPDATA` is ignored too.
pub fn data_dir_for(os: OperatingSystem, var: impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let absolute = |name: &str| var(name).filter(|path| path.starts_with('/'));
    match os {
        OperatingSystem::Windows => var("APPDATA") // text-ok
            .filter(|dir| !dir.is_empty())
            .map(|dir| PathBuf::from(dir).join("Asciitect")), // text-ok
        OperatingSystem::Mac => {
            let home = PathBuf::from(absolute("HOME")?); // text-ok
            Some(home.join("Library/Application Support/Asciitect")) // text-ok
        }
        _ => {
            let xdg_data = absolute("XDG_DATA_HOME"); // text-ok
            let data = xdg_data.map(PathBuf::from).or_else(|| {
                absolute("HOME").map(|home| PathBuf::from(home).join(".local/share")) // text-ok
            })?;
            Some(data.join("asciitect")) // text-ok
        }
    }
}

/// The backup folder of this user, from the real environment.
pub fn recovery_dir() -> Option<PathBuf> {
    data_dir(|name| std::env::var(name).ok()).map(|dir| dir.join("recovery")) // text-ok
}

/// Backs up the open document every `INTERVAL` seconds while it has unsaved changes.
pub struct Autosave {
    recovery: Recovery,
    /// This launch's backup name, so two windows never share a file.
    name: String,
    /// Where this launch's backup lives.
    file: PathBuf,
    owner: Option<Arc<File>>,
    gate: Arc<Mutex<u64>>,
    generation: u64,
    worker: Option<Worker>,
    pending: Option<Snapshot>,
    /// The revision of the document whose content is in the file, `None` when unknown.
    stored: Option<u64>,
    /// The error of the last check, kept until a check succeeds.
    problem: Option<String>,
    next_at: f64,
}

/// The file of the backup called `name` in `dir`.
fn backup_file(dir: &Path, name: &str) -> PathBuf {
    dir.join(format!("{name}.asciitect")) // text-ok
}

impl Autosave {
    /// Backups named after this launch: its start time and process. The locks that sessions
    /// dead before any backup left behind go first.
    pub fn new(dir: PathBuf) -> Self {
        Recovery::new(&dir).forget_dead_locks();
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |time| time.as_nanos());
        for attempt in 0_u64.. {
            let name = format!("session-{nanos:020}-{}-{attempt}", std::process::id()); // text-ok
            let claim = Recovery::new(&dir).claim(&name);
            if matches!(&claim, Err(error) if error.kind() == io::ErrorKind::WouldBlock)
                || backup_file(&dir, &name).exists()
            {
                continue;
            }
            return Self::with_claim(dir, name, claim);
        }
        unreachable!("all recovery session names exhausted")
    }

    /// `name` uses letters, digits, `-` and `_` only.
    #[cfg(test)]
    pub(crate) fn named(dir: PathBuf, name: String) -> Self {
        let claim = Recovery::new(&dir).claim(&name);
        Self::with_claim(dir, name, claim)
    }

    fn with_claim(dir: PathBuf, name: String, claim: io::Result<File>) -> Self {
        let recovery = Recovery::new(dir.clone());
        let (owner, problem) = match claim {
            Ok(owner) => (Some(Arc::new(owner)), None),
            Err(error) => (None, Some(error.to_string())),
        };
        Self {
            file: backup_file(&dir, &name),
            recovery,
            name,
            owner,
            gate: Arc::new(Mutex::new(0)),
            generation: 0,
            worker: None,
            pending: None,
            stored: None,
            problem,
            next_at: INTERVAL,
        }
    }

    /// Backups left by earlier runs, oldest first.
    pub fn leftovers(&self) -> Vec<PathBuf> {
        self.recovery
            .list()
            .into_iter()
            .filter(|path| *path != self.file)
            .filter(|path| self.claim_backup(path).is_ok())
            .collect()
    }

    /// Called every frame with the time in seconds. At each check, backs up a changed
    /// document, or removes its saved backup. Worker completions are polled each frame.
    /// Returns the seconds until the next check or worker poll.
    pub fn tick(&mut self, now: f64, editor: &Editor) -> f64 {
        if !editor.is_modified()
            && (self.pending.is_some()
                || self
                    .worker
                    .as_ref()
                    .is_some_and(|worker| worker.generation == self.generation))
        {
            self.invalidate();
        }
        self.poll();
        if now < self.next_at {
            return self.wait(self.next_at - now);
        }
        self.next_at = now + INTERVAL;
        if let Err(error) = self.check(editor) {
            self.problem = Some(error.to_string());
        }
        self.wait(INTERVAL)
    }

    /// The error of the last check, until a later check succeeds.
    pub fn problem(&self) -> Option<&str> {
        self.problem.as_deref()
    }

    /// The window now shows another document: whatever the file holds is out of date.
    pub fn document_replaced(&mut self) {
        self.invalidate();
        self.stored = None;
    }

    fn check(&mut self, editor: &Editor) -> io::Result<()> {
        if !editor.is_modified() {
            self.clear()?;
            self.problem = None;
            Ok(())
        } else if self.stored != Some(editor.session.revision()) || !self.file.exists() {
            let revision = editor.session.revision();
            let scheduled = self
                .pending
                .as_ref()
                .map(|snapshot| snapshot.revision)
                .or_else(|| {
                    self.worker
                        .as_ref()
                        .filter(|worker| worker.generation == self.generation)
                        .map(|worker| worker.revision)
                });
            if scheduled != Some(revision) {
                let snapshot = Snapshot {
                    revision,
                    document: editor.session.committed_snapshot(),
                };
                if self.worker.is_some() {
                    self.pending = Some(snapshot);
                } else {
                    self.start(snapshot)?;
                }
            }
            Ok(())
        } else {
            self.problem = None;
            Ok(())
        }
    }

    /// Removes this run's backup: the work is saved, or it was deliberately dropped.
    /// A backup that could not be removed stays known, so the next call tries again.
    pub fn clear(&mut self) -> io::Result<()> {
        self.invalidate();
        self.stored = None;
        if self.owner.is_some() {
            self.recovery.clear(&self.name)?;
        }
        Ok(())
    }

    /// Opens a backup left by an earlier run. It becomes this run's backup at once,
    /// then the old file goes: the work is never without a copy on disk.
    pub fn recover(&mut self, path: &Path) -> Result<Editor, String> {
        let about = |error: &dyn std::fmt::Display| format!("{}: {error}", path.display());
        let _claim = self.claim_backup(path).map_err(|e| about(&e))?;
        let text = std::fs::read_to_string(path).map_err(|e| about(&e))?;
        let doc = read_project(&text).map_err(|e| about(&e))?;
        let editor = Editor::recovered(doc);
        self.invalidate();
        if self.owner.is_none() {
            self.owner = Some(Arc::new(
                self.recovery.claim(&self.name).map_err(|e| about(&e))?,
            ));
        }
        self.recovery
            .store(&self.name, &text)
            .map_err(|e| about(&e))?;
        self.stored = Some(editor.session.revision());
        if let Err(error) = std::fs::remove_file(path) {
            // The window keeps its document, so the file no longer matches it.
            self.stored = None;
            return Err(about(&error));
        }
        self.forget_backup(path);
        Ok(editor)
    }

    /// Deletes backups of earlier runs. One already gone is fine; the others still go.
    pub fn discard(&self, paths: &[PathBuf]) -> io::Result<()> {
        let mut result = Ok(());
        for path in paths {
            let removed = self.claim_backup(path).and_then(|_claim| {
                std::fs::remove_file(path)?;
                self.forget_backup(path);
                Ok(())
            });
            match removed {
                Err(error) if error.kind() != io::ErrorKind::NotFound && result.is_ok() => {
                    result = Err(error);
                }
                _ => {}
            }
        }
        result
    }

    /// Removes the lock of an earlier backup that is gone, while its claim is held. A lock that
    /// stays is only a leftover file, so a failure is not reported.
    fn forget_backup(&self, path: &Path) {
        if let Some(name) = path.file_stem().and_then(|name| name.to_str()) {
            let _ = self.recovery.forget(name);
        }
    }

    fn claim_backup(&self, path: &Path) -> io::Result<File> {
        if path == self.file
            || path.parent() != self.file.parent()
            || path
                .extension()
                .is_none_or(|extension| extension != crate::exchange::PROJECT_EXTENSION)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                FileText::NotAnEarlierBackup.to_string(),
            ));
        }
        let name = path
            .file_stem()
            .and_then(|name| name.to_str())
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    FileText::InvalidBackupName.to_string(),
                )
            })?;
        self.recovery.claim(name)
    }
}

impl Drop for Autosave {
    /// No write can land after `invalidate`: a launch that leaves no backup takes its lock
    /// away too, while it still holds it.
    fn drop(&mut self) {
        self.invalidate();
        if self.owner.is_some() {
            let _ = self.recovery.forget(&self.name);
        }
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod concurrency_tests;
