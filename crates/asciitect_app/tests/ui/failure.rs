//! The real desktop program, made to panic: the message that would be shown is written to a
//! file instead of a box (`ASCIITECT_TEST_REPORT`), and the process must end by itself. The
//! program runs with its own data folder, so the real backups of the user are never touched.
//! The window is created hidden. A machine that cannot open one at all (no OpenGL, a bare
//! remote session) gets the start-up message instead; the tests then say so and stop, since
//! they cannot reach the crash they are after.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use asciitect_app::editor::Editor;
use asciitect_io::{Recovery, write_project};

/// Real time the program may take to open its window, panic and end.
const PATIENCE: Duration = Duration::from_secs(60);

struct Run {
    status: ExitStatus,
    report: String,
}

/// Starts the program with `ASCIITECT_TEST_CRASH=mode` and the given data folder (its
/// `%APPDATA%`), waits for it to end and reads the report it wrote.
fn crash(mode: &str, appdata: &Path) -> Run {
    let report = appdata.join("report.txt");
    let mut child = Command::new(env!("CARGO_BIN_EXE_asciitect"))
        .env("APPDATA", appdata)
        .env("XDG_DATA_HOME", appdata)
        .env("HOME", appdata)
        .env("ASCIITECT_TEST_CRASH", mode)
        .env("ASCIITECT_TEST_REPORT", &report)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("the program starts");
    let deadline = Instant::now() + PATIENCE;
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("the program did not end after its crash ({mode})");
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let report = std::fs::read_to_string(&report).expect("the program wrote its report");
    Run { status, report }
}

/// True (after saying so) when the machine could not open a window, so that the crash was
/// never reached: the start-up message of a window that does not open, whatever the cause.
fn no_window(run: &Run) -> bool {
    let none = run.report.contains("needs a graphics driver")
        || run.report.contains("could not open its window");
    if none {
        // Straight to stderr: `eprintln!` is captured by the test harness and would hide the
        // skip whenever the test passes.
        let _ = writeln!(
            std::io::stderr(),
            "SKIPPED: no window can be opened on this machine, the crash was not reached: {}",
            run.report
        );
    }
    none
}

/// A backup another session left, as it would be offered at the next launch. The program finds
/// its data folder through the variables `crash` sets, wherever the platform puts it.
fn leftover_backup(appdata: &Path) -> (PathBuf, Vec<u8>) {
    let dir = asciitect_app::recovery::data_dir(|name| match name {
        "APPDATA" | "XDG_DATA_HOME" | "HOME" => Some(appdata.to_string_lossy().into_owned()),
        _ => None,
    })
    .unwrap()
    .join("recovery");
    let doc = Editor::blank(5, 2).unwrap().session.into_document();
    Recovery::new(&dir)
        .store("session-earlier", &write_project(&doc))
        .unwrap();
    let file = dir.join("session-earlier.asciitect");
    let bytes = std::fs::read(&file).unwrap();
    (file, bytes)
}

#[test]
fn a_panic_at_the_first_frame_ends_the_program_with_a_message_and_leaves_other_sessions_backups() {
    let appdata = tempfile::tempdir().unwrap();
    let (backup, bytes) = leftover_backup(appdata.path());
    let run = crash("frame", appdata.path());
    if no_window(&run) {
        return;
    }
    assert!(!run.status.success());
    assert!(
        run.report
            .starts_with("Asciitect stopped\n\nAsciitect stopped because of an internal error."),
        "{}",
        run.report
    );
    assert!(run.report.contains("will offer to recover them"));
    let details = run.report.rsplit("Details: ").next().unwrap();
    assert!(
        details.starts_with("ASCIITECT_TEST_CRASH=frame at ") && details.contains("failure.rs:"),
        "{details}"
    );
    // Not a proof that the crashed session's own work survives (it had none): that is
    // `recovery::a_panic_of_the_window_keeps_the_unsaved_work_for_the_next_launch`.
    assert_eq!(std::fs::read(backup).unwrap(), bytes);
}

#[test]
fn a_panic_before_the_app_exists_is_told_as_a_start_failure() {
    let appdata = tempfile::tempdir().unwrap();
    let run = crash("start", appdata.path());
    if no_window(&run) {
        return;
    }
    assert!(!run.status.success());
    assert!(
        run.report
            .starts_with("Asciitect can't start\n\nAsciitect could not start."),
        "{}",
        run.report
    );
    assert!(
        run.report
            .contains("Details: ASCIITECT_TEST_CRASH=start at ")
    );
}
