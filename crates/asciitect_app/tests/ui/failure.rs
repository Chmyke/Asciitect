//! The real desktop program, made to panic: the message that would be shown is written to a
//! file instead of a box (`ASCIITECT_TEST_REPORT`), and the process must end by itself. The
//! program runs with its own data folder, so the real backups of the user are never touched.
//! The window is created hidden. A machine that cannot open one at all (no OpenGL, a bare
//! remote session, no display) gets the start-up message instead; the tests then say so on
//! stderr (`SKIPPED:`) and stop, since they cannot reach the crash they are after. Where
//! `ASCIITECT_REQUIRE_WINDOW=1` is set, they fail instead.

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
    // English whatever the language of the machine: the program speaks the one its settings
    // name before the system's.
    let data = asciitect_app::recovery::data_dir(|name| {
        matches!(name, "APPDATA" | "XDG_DATA_HOME" | "HOME")
            .then(|| appdata.to_string_lossy().into_owned())
    })
    .expect("a data folder for the test");
    std::fs::create_dir_all(&data).unwrap();
    let settings = data.join("preferences.txt");
    if !settings.exists() {
        std::fs::write(&settings, "asciitect-preferences 1\nlanguage en\n").unwrap();
    }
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

/// Whether the crash test that got `report` stops there, because the machine could not open a
/// window and the crash was never reached. Only the start-up messages that blame the graphics
/// driver (Windows) or the graphical session (Linux) say so: any other report, even one about
/// the window, is what the test is there to judge. Where a window is `required`, no window is
/// a failure, so that a test which can never reach its crash cannot pass for a green one.
fn no_window(report: &str, required: bool) -> bool {
    let none = report.contains("needs a graphics driver")
        || report.contains("Start it inside a graphical session");
    assert!(
        !(none && required),
        "{REQUIRE_WINDOW}=1, but no window can be opened on this machine: {report}"
    );
    none
}

/// Set to `1` on a machine that must be able to open a window: there, a crash test that cannot
/// reach its crash fails instead of stopping.
const REQUIRE_WINDOW: &str = "ASCIITECT_REQUIRE_WINDOW";

/// True (after saying so) when `run` stopped for want of a window, so that the crash was never
/// reached.
fn skipped(run: &Run) -> bool {
    let required = std::env::var(REQUIRE_WINDOW).is_ok_and(|value| value == "1");
    let none = no_window(&run.report, required);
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
    if skipped(&run) {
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
    if skipped(&run) {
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

/// The report of a program whose start-up said `message`.
fn reported(message: &asciitect_app::failure::Message) -> String {
    format!("{}\n\n{}", message.title, message.body)
}

/// The start-up message for `error` on `os`, as the program writes it to the report.
fn start_up_report(error: &eframe::Error, os: eframe::egui::os::OperatingSystem) -> String {
    reported(&asciitect_app::failure::startup_message_for(error, os))
}

#[test]
fn no_window_stops_on_the_messages_of_a_missing_driver_or_session_only() {
    use eframe::egui::os::OperatingSystem;
    let no_opengl = eframe::Error::OpenGL(String::from("no OpenGL 2.0").into());
    for os in [OperatingSystem::Windows, OperatingSystem::Nix] {
        let report = start_up_report(&no_opengl, os);
        assert!(no_window(&report, false), "{os:?}: {report}");
    }
    // The same program, failing for another reason, is what the test is there to judge.
    let other = eframe::Error::AppCreation("no icon".into());
    for os in [OperatingSystem::Windows, OperatingSystem::Nix] {
        let report = start_up_report(&other, os);
        assert!(!no_window(&report, false), "{os:?}: {report}");
    }
    assert!(!no_window(
        "Asciitect can't start\n\nAsciitect could not start.\n\nDetails: ASCIITECT_TEST_CRASH=start at x.rs:1:1",
        false
    ));
}

#[test]
fn no_window_lets_a_crash_through_whether_a_window_is_required_or_not() {
    let crash = "Asciitect stopped\n\nAsciitect stopped because of an internal error.";
    assert!(!no_window(crash, false));
    assert!(!no_window(crash, true));
}

#[test]
#[should_panic(expected = "ASCIITECT_REQUIRE_WINDOW")]
fn no_window_is_a_failure_when_a_window_is_required() {
    let no_opengl = eframe::Error::OpenGL(String::from("no OpenGL 2.0").into());
    let report = start_up_report(&no_opengl, eframe::egui::os::OperatingSystem::Windows);
    no_window(&report, true);
}
