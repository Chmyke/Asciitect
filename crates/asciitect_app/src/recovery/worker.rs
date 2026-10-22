//! ROLE: Serialize one immutable snapshot and publish it only while its generation is live.
//! OWNER: Autosave keeps one worker and coalesces waiting snapshots.
//! INVARIANTS: Bulk I/O never holds the cancellation gate; the owner outlives the worker.

use std::fs::File;
use std::io;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

use asciitect_core::Document;
use asciitect_io::{Recovery, write_project};
use asciitect_text::FileText;

pub(super) struct Snapshot {
    pub revision: u64,
    pub document: Document,
}

pub(super) struct Worker {
    pub revision: u64,
    pub generation: u64,
    pub handle: JoinHandle<io::Result<bool>>,
}

impl Worker {
    pub fn spawn(
        snapshot: Snapshot,
        destination: (Recovery, String),
        owner: Arc<File>,
        gate: Arc<Mutex<u64>>,
        generation: u64,
    ) -> io::Result<Self> {
        let revision = snapshot.revision;
        let handle = thread::Builder::new()
            .name("asciitect-autosave".to_owned()) // text-ok
            .spawn(move || {
                let _owner = owner;
                let text = write_project(&snapshot.document);
                let (recovery, name) = destination;
                let prepared = recovery.prepare(&name, &text)?;
                let folder = prepared.folder();
                let published = publish(&gate, generation, || prepared.commit())?;
                // The slow part of a save, once the gate is free again.
                if published {
                    asciitect_io::tidy_folder(&folder);
                }
                Ok(published)
            })?;
        Ok(Self {
            revision,
            generation,
            handle,
        })
    }
}

pub(super) fn publish(
    gate: &Mutex<u64>,
    generation: u64,
    commit: impl FnOnce() -> io::Result<()>,
) -> io::Result<bool> {
    let current = gate
        .lock()
        .map_err(|_| io::Error::other(FileText::BackupGatePoisoned.to_string()))?;
    if *current != generation {
        return Ok(false);
    }
    commit()?;
    Ok(true)
}

const WORKER_POLL: f64 = 0.05;

impl super::Autosave {
    pub(super) fn start(&mut self, snapshot: Snapshot) -> io::Result<()> {
        if self.owner.is_none() {
            self.owner = Some(Arc::new(self.recovery.claim(&self.name)?));
        }
        let Some(owner) = &self.owner else {
            return Err(io::Error::other(FileText::BackupOwnerMissing.to_string()));
        };
        let directory = self
            .file
            .parent()
            .ok_or_else(|| io::Error::other(FileText::BackupDirectoryMissing.to_string()))?;
        self.worker = Some(Worker::spawn(
            snapshot,
            (Recovery::new(directory), self.name.clone()),
            owner.clone(),
            self.gate.clone(),
            self.generation,
        )?);
        Ok(())
    }

    pub(super) fn poll(&mut self) {
        if !self
            .worker
            .as_ref()
            .is_some_and(|worker| worker.handle.is_finished())
        {
            return;
        }
        if let Some(worker) = self.worker.take() {
            let result = worker.handle.join().unwrap_or_else(|_| {
                Err(io::Error::other(FileText::BackupWorkerPanicked.to_string()))
            });
            if worker.generation == self.generation {
                match result {
                    Ok(true) => {
                        self.stored = Some(worker.revision);
                        self.problem = None;
                    }
                    Ok(false) => {}
                    Err(error) => self.problem = Some(error.to_string()),
                }
            }
        }
        if let Some(snapshot) = self.pending.take()
            && let Err(error) = self.start(snapshot)
        {
            self.problem = Some(error.to_string());
        }
    }

    pub(super) fn wait(&self, until_check: f64) -> f64 {
        if self.worker.is_some() {
            until_check.min(WORKER_POLL)
        } else {
            until_check
        }
    }

    pub(super) fn invalidate(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        // WHY: the worker cannot panic inside the gate; poison must still revoke its generation.
        *self.gate.lock().unwrap_or_else(|error| error.into_inner()) = self.generation;
        self.pending = None;
    }
}
