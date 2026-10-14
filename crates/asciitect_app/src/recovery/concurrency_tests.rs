use super::tests::{PATIENCE, check, edited, settle};
use super::*;
use asciitect_io::write_project;
use std::time::{Duration, Instant};

fn wait_for_temporary(dir: &Path) {
    let deadline = Instant::now() + PATIENCE;
    while Instant::now() < deadline {
        if std::fs::read_dir(dir).unwrap().any(|entry| {
            entry
                .unwrap()
                .path()
                .extension()
                .is_some_and(|extension| extension == "tmp")
        }) {
            return;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    panic!("worker did not prepare a temporary");
}

#[test]
fn a_busy_worker_keeps_only_the_latest_waiting_snapshot() {
    let dir = tempfile::tempdir().unwrap();
    let mut autosave = Autosave::new(dir.path().to_owned());
    let mut editor = edited();
    let gate = autosave.gate.clone();
    let held_commit = gate.lock().unwrap();
    autosave.tick(INTERVAL, &editor);
    wait_for_temporary(dir.path());
    let worker_id = autosave.worker.as_ref().unwrap().handle.thread().id();
    assert_ne!(worker_id, std::thread::current().id());
    assert!(
        !autosave.file.exists(),
        "the staged write has not published"
    );
    for (interval, x) in [(2.0, 2), (3.0, 3)] {
        editor.session.pointer_down(x, 1);
        editor.session.pointer_up(x, 1);
        autosave.tick(interval * INTERVAL, &editor);
        assert_eq!(
            autosave.worker.as_ref().unwrap().handle.thread().id(),
            worker_id
        );
    }
    drop(held_commit);
    settle(&mut autosave, 3.0 * INTERVAL, &editor);
    let saved = read_project(&std::fs::read_to_string(&autosave.file).unwrap()).unwrap();
    assert_eq!(&saved, editor.session.doc());
    assert!(autosave.pending.is_none());
}

#[test]
fn the_snapshot_does_not_change_with_the_live_document() {
    let dir = tempfile::tempdir().unwrap();
    let mut autosave = Autosave::new(dir.path().to_owned());
    let mut editor = edited();
    let expected = editor.session.doc().clone();
    let gate = autosave.gate.clone();
    let held_commit = gate.lock().unwrap();
    autosave.tick(INTERVAL, &editor);
    editor.session.pointer_down(2, 1);
    editor.session.pointer_up(2, 1);
    drop(held_commit);
    settle(&mut autosave, INTERVAL, &editor);
    let saved = read_project(&std::fs::read_to_string(&autosave.file).unwrap()).unwrap();
    assert_eq!(saved, expected);
    assert_ne!(&saved, editor.session.doc());
}

#[test]
fn clear_replacement_and_drop_reject_a_late_write() {
    for action in ["clear", "replace", "drop"] {
        let dir = tempfile::tempdir().unwrap();
        let mut autosave = Autosave::new(dir.path().to_owned());
        let gate = autosave.gate.clone();
        let generation = autosave.generation;
        let file = autosave.file.clone();
        let prepared = autosave
            .recovery
            .prepare(&autosave.name, &write_project(edited().session.doc()))
            .unwrap();
        match action {
            "clear" => autosave.clear().unwrap(),
            "replace" => autosave.document_replaced(),
            "drop" => drop(autosave),
            _ => unreachable!(),
        }
        assert!(
            !worker::publish(&gate, generation, || prepared.commit()).unwrap(),
            "{action}"
        );
        assert!(!file.exists(), "{action} must not resurrect a backup");
        assert!(!std::fs::read_dir(dir.path()).unwrap().any(|entry| {
            entry
                .unwrap()
                .path()
                .extension()
                .is_some_and(|extension| extension == "tmp")
        }));
    }
}

#[test]
fn recovering_rejects_the_previous_documents_late_write() {
    let dir = tempfile::tempdir().unwrap();
    let mut autosave = Autosave::new(dir.path().to_owned());
    let gate = autosave.gate.clone();
    let generation = autosave.generation;
    let prepared = autosave
        .recovery
        .prepare(&autosave.name, &write_project(edited().session.doc()))
        .unwrap();
    let lost = Editor::blank(7, 2).unwrap();
    Recovery::new(dir.path())
        .store("lost", &write_project(lost.session.doc()))
        .unwrap();
    let recovered = autosave
        .recover(&dir.path().join("lost.asciitect"))
        .unwrap();
    autosave.document_replaced();
    assert!(!worker::publish(&gate, generation, || prepared.commit()).unwrap());
    let saved = read_project(&std::fs::read_to_string(&autosave.file).unwrap()).unwrap();
    assert_eq!(&saved, recovered.session.doc());
    assert!(!dir.path().join("lost.asciitect").exists());
}

#[test]
fn a_backup_offered_before_its_owner_started_cannot_be_recovered() {
    let dir = tempfile::tempdir().unwrap();
    let editor = edited();
    Recovery::new(dir.path())
        .store("claimed-later", &write_project(editor.session.doc()))
        .unwrap();
    let mut next = Autosave::new(dir.path().to_owned());
    let offered = next.leftovers();
    let owner = Autosave::named(dir.path().to_owned(), "claimed-later".to_owned());
    assert!(next.recover(&offered[0]).is_err());
    assert!(next.discard(&offered).is_err());
    drop(owner);
    assert!(next.recover(&offered[0]).is_ok());
}

#[test]
fn clearing_after_a_worker_finishes_before_the_next_frame_still_removes_its_file() {
    let dir = tempfile::tempdir().unwrap();
    let mut autosave = Autosave::new(dir.path().to_owned());
    let editor = edited();
    autosave.tick(INTERVAL, &editor);
    let deadline = Instant::now() + PATIENCE;
    while !autosave.worker.as_ref().unwrap().handle.is_finished() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(
        autosave.worker.as_ref().unwrap().handle.is_finished(),
        "backup worker did not finish"
    );
    assert!(autosave.file.exists());
    autosave.clear().unwrap();
    settle(&mut autosave, INTERVAL, &editor);
    assert!(!autosave.file.exists());
}

#[test]
fn saving_before_the_next_interval_cancels_in_flight_work() {
    let dir = tempfile::tempdir().unwrap();
    let mut autosave = Autosave::new(dir.path().to_owned());
    let mut editor = edited();
    let gate = autosave.gate.clone();
    let generation = autosave.generation;
    autosave.tick(INTERVAL, &editor);
    editor.mark_saved(dir.path().join("art.asciitect"));
    autosave.tick(INTERVAL + 0.1, &editor);
    settle(&mut autosave, INTERVAL + 0.1, &editor);
    let prepared = autosave.recovery.prepare(&autosave.name, "late").unwrap();
    assert!(!worker::publish(&gate, generation, || prepared.commit()).unwrap());
    check(&mut autosave, 2.0 * INTERVAL, &editor);
    assert!(!autosave.file.exists());
}

#[test]
fn a_check_while_the_same_revision_is_being_written_schedules_nothing_more() {
    let dir = tempfile::tempdir().unwrap();
    let mut autosave = Autosave::new(dir.path().to_owned());
    let editor = edited();
    let gate = autosave.gate.clone();
    let held_commit = gate.lock().unwrap();
    autosave.tick(INTERVAL, &editor);
    let worker_id = autosave.worker.as_ref().unwrap().handle.thread().id();
    autosave.tick(2.0 * INTERVAL, &editor);
    assert!(autosave.pending.is_none(), "nothing waits behind the write");
    assert_eq!(
        autosave.worker.as_ref().unwrap().handle.thread().id(),
        worker_id
    );
    drop(held_commit);
    settle(&mut autosave, 2.0 * INTERVAL, &editor);
    let saved = read_project(&std::fs::read_to_string(&autosave.file).unwrap()).unwrap();
    assert_eq!(&saved, editor.session.doc());
}

#[test]
fn a_write_that_failed_for_a_document_since_saved_is_no_problem() {
    let dir = tempfile::tempdir().unwrap();
    let mut autosave = Autosave::named(dir.path().to_owned(), "session-busy".to_owned());
    // A folder where the backup goes: the write fails.
    std::fs::create_dir(&autosave.file).unwrap();
    let mut editor = edited();
    autosave.tick(INTERVAL, &editor);
    let deadline = Instant::now() + PATIENCE;
    while !autosave.worker.as_ref().unwrap().handle.is_finished() {
        assert!(Instant::now() < deadline, "backup worker did not finish");
        std::thread::sleep(Duration::from_millis(1));
    }
    editor.mark_saved(dir.path().join("art.asciitect"));
    autosave.tick(INTERVAL + 0.01, &editor);
    assert!(autosave.worker.is_none());
    assert!(
        autosave.problem().is_none(),
        "the failure was about a document since saved"
    );
}
