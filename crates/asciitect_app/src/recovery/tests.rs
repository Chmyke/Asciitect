use super::*;

pub(super) fn edited() -> Editor {
    let mut editor = Editor::blank(4, 3).unwrap();
    editor.session.pointer_down(1, 1);
    editor.session.pointer_up(1, 1);
    editor
}

fn backups(dir: &Path) -> Vec<PathBuf> {
    Recovery::new(dir).list()
}

/// How long a test waits for the backup thread before it calls it a failure: far above any
/// machine, even one busy with the whole workspace's tests. Only a failure waits that long.
pub(super) const PATIENCE: std::time::Duration = std::time::Duration::from_secs(20);

pub(super) fn settle(autosave: &mut Autosave, now: f64, editor: &Editor) {
    let deadline = std::time::Instant::now() + PATIENCE;
    while autosave.worker.is_some() && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(1));
        autosave.tick(now + 0.01, editor);
    }
    assert!(autosave.worker.is_none(), "backup worker did not finish");
}

pub(super) fn check(autosave: &mut Autosave, now: f64, editor: &Editor) {
    autosave.tick(now, editor);
    settle(autosave, now, editor);
}

#[test]
fn a_live_windows_backup_is_neither_offered_nor_discarded() {
    let dir = tempfile::tempdir().unwrap();
    let mut first = Autosave::named(dir.path().to_owned(), "session-first".to_owned());
    check(&mut first, INTERVAL, &edited());
    let second = Autosave::named(dir.path().to_owned(), "session-second".to_owned());
    assert!(second.leftovers().is_empty(), "the owner is still alive");
    assert!(second.discard(std::slice::from_ref(&first.file)).is_err());
    assert!(first.file.exists());
}

#[test]
fn tick_reports_a_write_failure_on_a_later_frame() {
    let dir = tempfile::tempdir().unwrap();
    let mut autosave = Autosave::named(dir.path().to_owned(), "session-busy".to_owned());
    std::fs::create_dir(&autosave.file).unwrap();
    let editor = edited();
    autosave.tick(INTERVAL, &editor);
    assert!(
        autosave.problem().is_none(),
        "the UI only submits the write"
    );
    let limit = std::time::Instant::now() + PATIENCE;
    while autosave.problem().is_none() && std::time::Instant::now() < limit {
        std::thread::sleep(std::time::Duration::from_millis(1));
        autosave.tick(INTERVAL + 0.1, &editor);
    }
    assert!(
        autosave.problem().is_some(),
        "the worker error reaches the UI"
    );
}

#[test]
fn a_changed_document_is_backed_up_after_the_interval() {
    let dir = tempfile::tempdir().unwrap();
    let mut autosave = Autosave::new(dir.path().to_owned());
    let editor = edited();
    assert_eq!(autosave.tick(1.0, &editor), INTERVAL - 1.0);
    assert!(backups(dir.path()).is_empty(), "too early");
    check(&mut autosave, INTERVAL, &editor);
    assert!(autosave.problem().is_none());
    let files = backups(dir.path());
    assert_eq!(files.len(), 1);
    let text = std::fs::read_to_string(&files[0]).unwrap();
    assert_eq!(&read_project(&text).unwrap(), editor.session.doc());
}

#[test]
fn cancelling_a_palette_preview_cannot_leave_its_color_in_the_backup() {
    let dir = tempfile::tempdir().unwrap();
    let mut autosave = Autosave::new(dir.path().to_owned());
    let mut editor = edited();
    let original = editor.session.doc().clone();
    let color = editor.session.brush.fg;
    let revision = editor.session.revision();
    assert!(editor.session.begin_palette_edit(color));
    editor
        .session
        .preview_palette_edit(asciitect_core::Rgb::new(1, 2, 3));
    check(&mut autosave, INTERVAL, &editor);
    editor.session.cancel_palette_edit();
    assert_eq!(editor.session.revision(), revision);
    check(&mut autosave, 2.0 * INTERVAL, &editor);
    let backup = read_project(&std::fs::read_to_string(&autosave.file).unwrap()).unwrap();
    assert_eq!(backup.palette.get(color), original.palette.get(color));
    assert_eq!(backup, original);
}

#[test]
fn confirming_a_palette_preview_is_backed_up_at_the_next_check() {
    let dir = tempfile::tempdir().unwrap();
    let mut autosave = Autosave::new(dir.path().to_owned());
    let mut editor = edited();
    let color = editor.session.brush.fg;
    assert!(editor.session.begin_palette_edit(color));
    editor
        .session
        .preview_palette_edit(asciitect_core::Rgb::new(1, 2, 3));
    check(&mut autosave, INTERVAL, &editor);
    editor.session.finish_palette_edit();
    check(&mut autosave, 2.0 * INTERVAL, &editor);
    let backup = read_project(&std::fs::read_to_string(&autosave.file).unwrap()).unwrap();
    assert_eq!(
        backup.palette.get(color),
        Some(asciitect_core::Rgb::new(1, 2, 3))
    );
    assert_eq!(&backup, editor.session.doc());
}

#[test]
fn a_saved_document_needs_no_backup() {
    let dir = tempfile::tempdir().unwrap();
    let mut autosave = Autosave::new(dir.path().to_owned());
    let mut editor = edited();
    check(&mut autosave, INTERVAL, &editor);
    editor.mark_saved(dir.path().join("art.asciitect"));
    check(&mut autosave, 2.0 * INTERVAL, &editor);
    assert!(backups(dir.path()).is_empty());
    let blank = Editor::blank(4, 3).unwrap();
    check(&mut autosave, 3.0 * INTERVAL, &blank);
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
    check(&mut crashed, INTERVAL, &editor);
    drop(crashed);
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
    check(&mut autosave, INTERVAL, &editor);
    assert!(autosave.problem().is_some());
    check(&mut autosave, INTERVAL + 1.0, &editor);
    assert!(
        autosave.problem().is_some(),
        "the report stays between two checks"
    );
    editor.session.pointer_down(2, 2);
    editor.session.pointer_up(2, 2);
    check(&mut autosave, 2.0 * INTERVAL, &editor);
    assert!(autosave.problem().is_some(), "it keeps trying");
    std::fs::remove_file(&blocked).unwrap();
    check(&mut autosave, 3.0 * INTERVAL, &editor);
    assert!(autosave.problem().is_none(), "a good check clears it");
    assert_eq!(backups(&blocked).len(), 1);
}

#[test]
fn a_new_document_at_the_same_revision_is_backed_up() {
    let dir = tempfile::tempdir().unwrap();
    let mut autosave = Autosave::new(dir.path().to_owned());
    let first = edited();
    check(&mut autosave, INTERVAL, &first);
    let mut second = Editor::blank(6, 2).unwrap();
    second.session.pointer_down(5, 1);
    second.session.pointer_up(5, 1);
    assert_eq!(
        second.session.revision(),
        first.session.revision(),
        "revisions restart with each document"
    );
    autosave.document_replaced();
    check(&mut autosave, 2.0 * INTERVAL, &second);
    let files = backups(dir.path());
    assert_eq!(files.len(), 1);
    let text = std::fs::read_to_string(&files[0]).unwrap();
    assert_eq!(&read_project(&text).unwrap(), second.session.doc());
}

#[test]
fn a_replaced_document_that_is_unmodified_drops_the_old_backup() {
    let dir = tempfile::tempdir().unwrap();
    let mut autosave = Autosave::new(dir.path().to_owned());
    check(&mut autosave, INTERVAL, &edited());
    autosave.document_replaced();
    check(&mut autosave, 2.0 * INTERVAL, &Editor::blank(4, 3).unwrap());
    assert!(backups(dir.path()).is_empty());
}

#[test]
fn a_backup_deleted_from_outside_is_written_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut autosave = Autosave::new(dir.path().to_owned());
    let editor = edited();
    check(&mut autosave, INTERVAL, &editor);
    let file = backups(dir.path()).remove(0);
    std::fs::remove_file(&file).unwrap();
    check(&mut autosave, 2.0 * INTERVAL, &editor);
    assert_eq!(backups(dir.path()), vec![file]);
}

#[test]
fn a_backup_that_cannot_be_removed_is_removed_at_a_later_check() {
    let dir = tempfile::tempdir().unwrap();
    let mut autosave = Autosave::new(dir.path().to_owned());
    let mut editor = edited();
    check(&mut autosave, INTERVAL, &editor);
    // A folder where the file was: removing "the file" fails.
    std::fs::remove_file(&autosave.file).unwrap();
    std::fs::create_dir(&autosave.file).unwrap();
    editor.mark_saved(dir.path().join("art.asciitect"));
    check(&mut autosave, 2.0 * INTERVAL, &editor);
    assert!(autosave.problem().is_some());
    std::fs::remove_dir(&autosave.file).unwrap();
    std::fs::write(&autosave.file, "old").unwrap();
    check(&mut autosave, 3.0 * INTERVAL, &editor);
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

fn env<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
    move |name| {
        pairs
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| (*value).to_owned())
    }
}

#[test]
fn every_system_has_its_own_data_folder() {
    let vars = [
        ("APPDATA", "C:/Users/ada/AppData/Roaming"),
        ("HOME", "/home/ada"),
        ("XDG_DATA_HOME", "/home/ada/.data"),
    ];
    for (os, expected) in [
        (
            OperatingSystem::Windows,
            "C:/Users/ada/AppData/Roaming/Asciitect",
        ),
        (
            OperatingSystem::Mac,
            "/home/ada/Library/Application Support/Asciitect",
        ),
        (OperatingSystem::Nix, "/home/ada/.data/asciitect"),
    ] {
        assert_eq!(
            data_dir_for(os, env(&vars)),
            Some(PathBuf::from(expected)),
            "{os:?}"
        );
        assert_eq!(data_dir_for(os, |_| None), None, "{os:?}");
    }
}

#[test]
fn an_empty_or_relative_xdg_data_home_is_ignored() {
    let home = ("HOME", "/home/ada");
    for ignored in ["", "data", "./data", "~/data"] {
        let vars = [("XDG_DATA_HOME", ignored), home];
        assert_eq!(
            data_dir_for(OperatingSystem::Nix, env(&vars)),
            Some(PathBuf::from("/home/ada/.local/share/asciitect")),
            "XDG_DATA_HOME={ignored:?}"
        );
    }
    let vars = [("XDG_DATA_HOME", "relative/data")];
    assert_eq!(
        data_dir_for(OperatingSystem::Nix, env(&vars)),
        None,
        "with no usable home either, there is no folder"
    );
}

#[test]
fn a_relative_home_gives_no_folder() {
    for os in [OperatingSystem::Nix, OperatingSystem::Mac] {
        for home in ["", "ada", "./ada", "~"] {
            let vars = [("HOME", home)];
            assert_eq!(
                data_dir_for(os, env(&vars)),
                None,
                "{os:?} with HOME={home:?}"
            );
        }
    }
}

#[test]
fn an_empty_appdata_gives_no_folder() {
    let vars = [("APPDATA", ""), ("HOME", "/home/ada")];
    assert_eq!(data_dir_for(OperatingSystem::Windows, env(&vars)), None);
}

#[cfg(target_os = "linux")]
#[test]
fn here_an_empty_or_relative_xdg_data_home_is_ignored() {
    let vars = [("XDG_DATA_HOME", ""), ("HOME", "/home/ada")];
    assert_eq!(
        data_dir(env(&vars)),
        Some(PathBuf::from("/home/ada/.local/share/asciitect"))
    );
    let vars = [("XDG_DATA_HOME", "data"), ("HOME", "ada")];
    assert_eq!(data_dir(env(&vars)), None);
}

#[test]
fn only_a_backup_of_this_folder_can_be_recovered() {
    let dir = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let mut autosave = Autosave::named(dir.path().to_owned(), "session-here".to_owned());
    let stranger = elsewhere.path().join("session-stranger.asciitect");
    std::fs::write(&stranger, write_project_of(&edited())).unwrap();
    let Err(error) = autosave.recover(&stranger) else {
        panic!("a stranger's file was recovered");
    };
    assert!(error.contains("not an earlier backup"), "{error}");
    assert!(stranger.exists(), "a file of another folder is left alone");
}

fn write_project_of(editor: &Editor) -> String {
    asciitect_io::write_project(editor.session.doc())
}

#[test]
fn a_folder_that_could_not_be_claimed_is_no_problem_while_nothing_needs_a_backup() {
    let dir = tempfile::tempdir().unwrap();
    let blocked = dir.path().join("not-a-folder");
    std::fs::write(&blocked, "x").unwrap();
    let mut autosave = Autosave::named(blocked, "session-blocked".to_owned());
    assert!(autosave.problem().is_some(), "the claim failed");
    check(&mut autosave, INTERVAL, &Editor::blank(4, 3).unwrap());
    assert!(autosave.problem().is_none());
}

#[test]
fn recovering_claims_this_runs_backup_when_the_launch_could_not() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("recovery");
    std::fs::write(&folder, "in the way at launch").unwrap();
    let mut autosave = Autosave::named(folder.clone(), "session-next".to_owned());
    assert!(autosave.problem().is_some(), "the claim failed");
    std::fs::remove_file(&folder).unwrap();
    let editor = edited();
    Recovery::new(&folder)
        .store("session-crashed", &write_project_of(&editor))
        .unwrap();
    let recovered = autosave
        .recover(&folder.join("session-crashed.asciitect"))
        .unwrap();
    assert_eq!(recovered.session.doc(), editor.session.doc());
    assert_eq!(
        backups(&folder),
        vec![folder.join("session-next.asciitect")]
    );
    let other = Autosave::named(folder.clone(), "session-other".to_owned());
    assert!(other.leftovers().is_empty(), "this run owns its backup now");
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn a_launch_removes_the_old_lock_of_a_session_dead_before_any_backup() {
    let dir = tempfile::tempdir().unwrap();
    let dead = dir.path().join("session-dead.lock");
    std::fs::write(&dead, "").unwrap();
    let day = std::time::Duration::from_secs(24 * 60 * 60);
    std::fs::File::options()
        .write(true)
        .open(&dead)
        .unwrap()
        .set_modified(std::time::SystemTime::now() - day)
        .unwrap();
    let autosave = Autosave::new(dir.path().to_owned());
    assert!(!dead.exists(), "{:?}", names(dir.path()));
    assert_eq!(names(dir.path()).len(), 1, "only this launch's lock");
    drop(autosave);
}

#[test]
fn a_launch_that_leaves_no_backup_leaves_no_lock() {
    let dir = tempfile::tempdir().unwrap();
    let autosave = Autosave::named(dir.path().to_owned(), "session-done".to_owned());
    assert_eq!(
        names(dir.path()),
        ["session-done.lock"],
        "claimed while it runs"
    );
    drop(autosave);
    assert!(names(dir.path()).is_empty());
    // With unsaved work on disk the lock stays with its backup, for the next launch.
    let mut autosave = Autosave::named(dir.path().to_owned(), "session-kept".to_owned());
    check(&mut autosave, INTERVAL, &edited());
    drop(autosave);
    assert_eq!(
        names(dir.path()),
        ["session-kept.asciitect", "session-kept.lock"]
    );
}

#[test]
fn a_recovered_or_discarded_backup_takes_its_lock_away() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["session-old", "session-other"] {
        let mut earlier = Autosave::named(dir.path().to_owned(), name.to_owned());
        check(&mut earlier, INTERVAL, &edited());
        // Closed with its work unsaved, as after a crash: the backup and its lock stay.
        drop(earlier);
    }
    let mut autosave = Autosave::named(dir.path().to_owned(), "session-new".to_owned());
    autosave
        .recover(&dir.path().join("session-old.asciitect"))
        .unwrap();
    autosave
        .discard(&[dir.path().join("session-other.asciitect")])
        .unwrap();
    assert_eq!(
        names(dir.path()),
        ["session-new.asciitect", "session-new.lock"]
    );
}
