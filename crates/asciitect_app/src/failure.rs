//! ROLE: Tell the user, in a message box, when the desktop window cannot open or dies.
//! OWNER: `main` runs the window through `supervise` and shows what it returns with `announce`
//! (`Hooks::tell`, which writes a report file instead for the test).
//! INVARIANTS: Nothing here touches a document or a backup. A panic unwinds out of
//! `eframe::run_native` (winit catches it in the window procedure and raises it again once the
//! message has been dispatched), so every owner is dropped as for a normal exit and `Autosave`
//! keeps the backup of unsaved work. The box is shown only after the event loop is gone, never
//! from the panic hook. Only a panic that ends the window reaches `supervise`: the ones of
//! worker threads are handled where those threads are joined.
//!
//! Two knobs exist for the end-to-end test (`tests/ui/failure.rs`), in `Hooks` and only in a build
//! made with the feature `test-hooks`: the program to ship has none of them.

use std::any::Any;
use std::cell::RefCell;
use std::io::Write as _;
use std::panic::{self, AssertUnwindSafe};
#[cfg(feature = "test-hooks")]
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Once};

use eframe::egui::os::OperatingSystem;

use crate::App;

/// What a message box shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    pub title: String,
    pub body: String,
}

const CANNOT_START: &str = "Asciitect can't start";
const STOPPED: &str = "Asciitect stopped";

/// The message for a window that could not be opened on this system (see `startup_message_for`).
pub fn startup_message(error: &eframe::Error) -> Message {
    startup_message_for(error, OperatingSystem::from_target_os())
}

/// The message for a window that could not be opened on `os`. Only the errors that come from the
/// graphics stack (no matching pixel format, no OpenGL) blame the graphics driver. On Linux the
/// window system is a second suspect: with no graphical session, or one that cannot be reached
/// (over SSH, say), winit fails before any graphics driver is asked, so those errors say so too.
pub fn startup_message_for(error: &eframe::Error, os: OperatingSystem) -> Message {
    let details = error.to_string();
    let graphics = matches!(
        error,
        eframe::Error::NoGlutinConfigs(..) | eframe::Error::Glutin(_) | eframe::Error::OpenGL(_)
    );
    let window_system = matches!(
        error,
        eframe::Error::Winit(_) | eframe::Error::WinitEventLoop(_)
    );
    if os == OperatingSystem::Nix && (graphics || window_system) {
        Message {
            title: CANNOT_START.to_owned(),
            body: format!(
                "Asciitect could not open its window.\n\
                 \u{2022} Start it inside a graphical session: WAYLAND_DISPLAY or DISPLAY must be \
                 set. Over SSH, use the computer's own screen, or forward the display with \
                 ssh -X.\n\
                 \u{2022} Check the graphics drivers: it needs OpenGL 2.0 or later. Install or \
                 update Mesa (the open-source drivers) or the driver of your graphics card.\n\n\
                 Details: {details}"
            ),
        }
    } else if graphics {
        Message {
            title: CANNOT_START.to_owned(),
            body: format!(
                "Your computer could not open Asciitect's window: it needs a graphics driver \
                 with OpenGL 2.0 or later.\n\
                 \u{2022} Update your graphics card driver.\n\
                 \u{2022} If you are using Remote Desktop, start Asciitect on the computer itself.\n\n\
                 Details: {details}"
            ),
        }
    } else {
        cannot_open(&details)
    }
}

fn cannot_open(details: &str) -> Message {
    Message {
        title: CANNOT_START.to_owned(),
        body: format!("Asciitect could not open its window.\n\nDetails: {details}"),
    }
}

/// For a panic before the app exists: what failed is not known to be the window.
fn could_not_start(details: &str) -> Message {
    Message {
        title: CANNOT_START.to_owned(),
        body: format!("Asciitect could not start.\n\nDetails: {details}"),
    }
}

/// The message for a panic that ended the window while it was in use. `location` is where the
/// panic was raised, as `file:line:column`, when it is known.
pub fn crash_message(payload: &(dyn Any + Send), location: Option<&str>) -> Message {
    stopped(&panic_details(payload, location))
}

/// The window was running and is gone, from a panic or from an error of the event loop.
fn stopped(details: &str) -> Message {
    Message {
        title: STOPPED.to_owned(),
        body: format!(
            "Asciitect stopped because of an internal error.\n\
             If your drawing had unsaved changes, Asciitect will offer to recover them the next \
             time it starts (the last few seconds may be missing).\n\n\
             Details: {details}"
        ),
    }
}

/// The text of a panic: its message, then where it was raised.
fn panic_details(payload: &(dyn Any + Send), location: Option<&str>) -> String {
    let text = payload
        .downcast_ref::<&str>()
        .map(|text| (*text).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown error".to_owned());
    match location {
        Some(location) => format!("{text} at {location}"),
        None => text,
    }
}

thread_local! {
    /// Where the last panic of this thread was raised. Only the thread that calls `supervise`
    /// ever reads it, so the panics of other threads cannot be mistaken for the fatal one.
    static LAST_PANIC: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Records where a panic is raised, then lets the previous hook (the default one) work. It
/// shows nothing: the window is still alive while a hook runs.
fn install_recorder() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let previous = panic::take_hook();
        panic::set_hook(Box::new(move |info| {
            let location = info
                .location()
                .map(|at| format!("{}:{}:{}", at.file(), at.line(), at.column()));
            let _ = LAST_PANIC.try_with(|last| {
                if let Ok(mut last) = last.try_borrow_mut() {
                    *last = location;
                }
            });
            previous(info);
        }));
    });
}

/// Tells `supervise` that the app exists, which is what separates a window that never opened
/// from one that died with a drawing in it.
#[derive(Clone, Default)]
pub struct AppCreated(Arc<AtomicBool>);

impl AppCreated {
    pub fn mark(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    fn is_marked(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

/// Runs the window and returns what to tell the user when it did not end normally: an error
/// of `eframe::run_native`, or a panic that unwound out of it.
pub fn supervise(run: impl FnOnce(&AppCreated) -> eframe::Result) -> Option<Message> {
    install_recorder();
    LAST_PANIC.with(|last| *last.borrow_mut() = None);
    let created = AppCreated::default();
    // Nothing the unwinding leaves behind is used afterwards: the state is dropped by it.
    match panic::catch_unwind(AssertUnwindSafe(|| run(&created))) {
        Ok(Ok(())) => None,
        // An error after the app exists (a lost GL context, say) is not a start-up failure.
        Ok(Err(error)) if created.is_marked() => Some(stopped(&error.to_string())),
        Ok(Err(error)) => Some(startup_message(&error)),
        Err(payload) => {
            let location = LAST_PANIC.with(|last| last.borrow_mut().take());
            if created.is_marked() {
                Some(crash_message(&*payload, location.as_deref()))
            } else {
                // No app yet: no drawing to recover, and the failure is not known to be the window.
                Some(could_not_start(&panic_details(
                    &*payload,
                    location.as_deref(),
                )))
            }
        }
    }
}

/// Shows `message` in a box and waits for it to be closed. A debug build, which has a console,
/// also gets it there.
pub fn announce(message: &Message) {
    let _ = writeln!(std::io::stderr(), "{}\n{}", message.title, message.body);
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_buttons(rfd::MessageButtons::Ok)
        .set_title(&message.title)
        .set_description(&message.body)
        .show();
}

/// What the program does for the end-to-end test (`tests/ui/failure.rs`), read by `main` from the
/// environment:
/// - `ASCIITECT_TEST_CRASH=start` panics while the app is built, `=frame` at the first frame;
/// - `ASCIITECT_TEST_REPORT=<file>` writes the message to that file instead of showing a box.
///
/// It exists only in a build made with the feature `test-hooks`. `cargo test` turns it on (the
/// package asks for it of itself, as a dev-dependency); the build of the program to ship does
/// not, and holds neither the two variables nor the panics.
#[cfg(feature = "test-hooks")]
#[derive(Clone)]
pub struct Hooks {
    crash: Option<TestCrash>,
    report: Option<PathBuf>,
}

#[cfg(feature = "test-hooks")]
impl Hooks {
    pub fn from_env() -> Self {
        Self {
            crash: TestCrash::parse(std::env::var("ASCIITECT_TEST_CRASH").ok().as_deref()),
            report: std::env::var_os("ASCIITECT_TEST_REPORT").map(PathBuf::from),
        }
    }

    /// A crash has no window to look at: the window stays hidden.
    pub fn hides_the_window(&self) -> bool {
        self.crash.is_some()
    }

    /// Panics, while the app is built, when asked to.
    pub fn at_start(&self) {
        if self.crash == Some(TestCrash::Start) {
            panic!("ASCIITECT_TEST_CRASH=start");
        }
    }

    /// The app the window runs: `app`, or one that panics at its first frame when asked to.
    pub fn app(&self, app: App) -> Box<dyn eframe::App> {
        if self.crash == Some(TestCrash::Frame) {
            Box::new(PanicsAtFirstFrame { _app: app })
        } else {
            Box::new(app)
        }
    }

    /// Tells the person `message`: in a box, or in the report file when one was asked for.
    pub fn tell(&self, message: &Message) {
        match &self.report {
            Some(path) => write_report(message, path),
            None => announce(message),
        }
    }
}

/// What the program to ship does where the build for the tests has its hooks: nothing.
#[cfg(not(feature = "test-hooks"))]
#[derive(Clone)]
pub struct Hooks;

#[cfg(not(feature = "test-hooks"))]
impl Hooks {
    pub fn from_env() -> Self {
        Self
    }

    pub fn hides_the_window(&self) -> bool {
        false
    }

    pub fn at_start(&self) {}

    pub fn app(&self, app: App) -> Box<dyn eframe::App> {
        Box::new(app)
    }

    pub fn tell(&self, message: &Message) {
        announce(message);
    }
}

/// Writes `message` to `path` as the title, a blank line and the body, instead of showing a
/// box (`ASCIITECT_TEST_REPORT`).
#[cfg(feature = "test-hooks")]
fn write_report(message: &Message, path: &Path) {
    let text = format!("{}\n\n{}", message.title, message.body);
    if let Err(error) = std::fs::write(path, text) {
        eprintln!("Asciitect: cannot write {}: {error}", path.display());
    }
}

/// When the end-to-end test makes the program panic.
#[cfg(feature = "test-hooks")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TestCrash {
    /// While the app is built, before any drawing exists.
    Start,
    /// In the first frame, with the app running.
    Frame,
}

#[cfg(feature = "test-hooks")]
impl TestCrash {
    /// The value of `ASCIITECT_TEST_CRASH`; anything unknown asks for nothing.
    fn parse(value: Option<&str>) -> Option<Self> {
        match value? {
            "start" => Some(Self::Start),
            "frame" => Some(Self::Frame),
            _ => None,
        }
    }
}

/// The app, which panics at its first frame (`TestCrash::Frame`).
#[cfg(feature = "test-hooks")]
struct PanicsAtFirstFrame {
    _app: App,
}

#[cfg(feature = "test-hooks")]
impl eframe::App for PanicsAtFirstFrame {
    fn ui(&mut self, _ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {
        panic!("ASCIITECT_TEST_CRASH=frame");
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::os::OperatingSystem;

    use super::*;

    fn opengl_error() -> eframe::Error {
        eframe::Error::OpenGL(String::from("no OpenGL 2.0").into())
    }

    fn other_error() -> eframe::Error {
        eframe::Error::AppCreation("no icon".into())
    }

    #[test]
    fn a_graphics_error_blames_the_driver() {
        let message = startup_message_for(&opengl_error(), OperatingSystem::Windows);
        assert_eq!(message.title, "Asciitect can't start");
        assert_eq!(
            message.body,
            "Your computer could not open Asciitect's window: it needs a graphics driver with \
             OpenGL 2.0 or later.\n\
             \u{2022} Update your graphics card driver.\n\
             \u{2022} If you are using Remote Desktop, start Asciitect on the computer itself.\n\n\
             Details: egui_glow: OpenGL: no OpenGL 2.0"
        );
    }

    #[test]
    fn another_error_does_not_blame_the_driver() {
        for os in [OperatingSystem::Windows, OperatingSystem::Nix] {
            let message = startup_message_for(&other_error(), os);
            assert_eq!(message.title, "Asciitect can't start");
            assert_eq!(
                message.body,
                "Asciitect could not open its window.\n\nDetails: app creation error: no icon"
            );
        }
    }

    const ON_LINUX: &str = "Asciitect could not open its window.\n\
         \u{2022} Start it inside a graphical session: WAYLAND_DISPLAY or DISPLAY must be set. \
         Over SSH, use the computer's own screen, or forward the display with ssh -X.\n\
         \u{2022} Check the graphics drivers: it needs OpenGL 2.0 or later. Install or update \
         Mesa (the open-source drivers) or the driver of your graphics card.\n\n\
         Details: ";

    #[test]
    fn on_linux_a_window_that_cannot_open_speaks_of_the_session_and_the_drivers() {
        let message = startup_message_for(&opengl_error(), OperatingSystem::Nix);
        assert_eq!(message.title, "Asciitect can't start");
        assert_eq!(
            message.body,
            format!("{ON_LINUX}egui_glow: OpenGL: no OpenGL 2.0")
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn here_a_window_that_cannot_open_speaks_of_the_session_and_the_drivers() {
        let message = startup_message(&opengl_error());
        assert!(message.body.starts_with(ON_LINUX), "{}", message.body);
        // Without a display, winit cannot even build its event loop.
        let no_display =
            eframe::Error::WinitEventLoop(winit::error::EventLoopError::ExitFailure(1));
        let message = startup_message(&no_display);
        assert!(message.body.starts_with(ON_LINUX), "{}", message.body);
    }

    #[cfg(not(target_os = "linux"))]
    #[test]
    fn here_a_graphics_error_blames_the_graphics_card_driver() {
        let message = startup_message(&opengl_error());
        assert!(message.body.contains("Update your graphics card driver."));
    }

    fn crash_body(payload: &(dyn Any + Send), location: Option<&str>) -> String {
        let message = crash_message(payload, location);
        assert_eq!(message.title, "Asciitect stopped");
        message.body
    }

    #[test]
    fn a_crash_promises_recovery_and_gives_its_details() {
        assert_eq!(
            crash_body(&"boom", Some("src/app.rs:10:5")),
            "Asciitect stopped because of an internal error.\n\
             If your drawing had unsaved changes, Asciitect will offer to recover them the next \
             time it starts (the last few seconds may be missing).\n\n\
             Details: boom at src/app.rs:10:5"
        );
    }

    #[test]
    fn a_crash_reads_a_static_text_and_a_formatted_one() {
        assert!(crash_body(&"plain", None).ends_with("Details: plain"));
        assert!(crash_body(&String::from("index 7 of 3"), None).ends_with("Details: index 7 of 3"));
    }

    #[test]
    fn a_crash_with_another_kind_of_payload_says_it_is_unknown() {
        assert!(
            crash_body(&42_i32, Some("a.rs:1:1")).ends_with("Details: unknown error at a.rs:1:1")
        );
        assert!(crash_body(&42_i32, None).ends_with("Details: unknown error"));
    }

    #[test]
    fn a_window_that_ends_normally_says_nothing() {
        assert_eq!(supervise(|_| Ok(())), None);
    }

    #[test]
    fn a_window_that_cannot_open_is_reported_by_its_error() {
        let message = supervise(|_| Err(opengl_error())).unwrap();
        assert_eq!(message, startup_message(&opengl_error()));
    }

    #[test]
    fn an_error_after_the_app_exists_is_a_stop_not_a_start_failure() {
        let message = supervise(|created| {
            created.mark();
            Err(opengl_error())
        })
        .unwrap();
        assert_eq!(message.title, "Asciitect stopped");
        assert!(message.body.contains("will offer to recover"));
        assert!(
            message
                .body
                .ends_with("Details: egui_glow: OpenGL: no OpenGL 2.0")
        );
    }

    #[test]
    fn a_panic_of_the_running_app_is_reported_with_its_place() {
        let message = supervise(|created| {
            created.mark();
            panic!("the canvas fell over");
        })
        .unwrap();
        assert_eq!(message.title, "Asciitect stopped");
        assert!(message.body.contains("will offer to recover"));
        assert!(
            message
                .body
                .contains("Details: the canvas fell over at crates")
                && message.body.contains("failure.rs:"),
            "{}",
            message.body
        );
    }

    #[test]
    fn a_panic_before_the_app_exists_is_a_start_failure() {
        let message = supervise(|_| panic!("no pixel format")).unwrap();
        assert_eq!(message.title, "Asciitect can't start");
        assert!(message.body.starts_with("Asciitect could not start.\n\n"));
        assert!(!message.body.contains("recover"));
        assert!(message.body.contains("Details: no pixel format at "));
    }

    #[test]
    fn a_panic_of_another_thread_is_not_mistaken_for_the_fatal_one() {
        let message = supervise(|created| {
            created.mark();
            let worker = std::thread::spawn(|| panic!("worker"));
            assert!(worker.join().is_err());
            panic!("window");
        })
        .unwrap();
        assert!(
            message.body.contains("Details: window at "),
            "{}",
            message.body
        );
        assert!(!message.body.contains("worker"));
    }

    #[cfg(feature = "test-hooks")]
    mod hooks {
        use super::*;

        fn asking(crash: Option<TestCrash>) -> Hooks {
            Hooks {
                crash,
                report: None,
            }
        }

        #[test]
        fn the_report_file_holds_the_title_then_the_body() {
            let dir = tempfile::tempdir().unwrap();
            let file = dir.path().join("report.txt");
            write_report(&crash_message(&"boom", None), &file);
            let text = std::fs::read_to_string(file).unwrap();
            assert!(text.starts_with("Asciitect stopped\n\nAsciitect stopped because"));
            assert!(text.ends_with("Details: boom"));
        }

        #[test]
        fn a_report_file_asked_for_receives_the_message_instead_of_a_box() {
            let dir = tempfile::tempdir().unwrap();
            let file = dir.path().join("report.txt");
            let hooks = Hooks {
                crash: None,
                report: Some(file.clone()),
            };
            hooks.tell(&crash_message(&"boom", None));
            assert!(
                std::fs::read_to_string(file)
                    .unwrap()
                    .ends_with("Details: boom")
            );
        }

        #[test]
        fn the_test_crash_is_asked_by_name() {
            assert_eq!(TestCrash::parse(Some("frame")), Some(TestCrash::Frame));
            assert_eq!(TestCrash::parse(Some("start")), Some(TestCrash::Start));
            assert_eq!(TestCrash::parse(Some("1")), None);
            assert_eq!(TestCrash::parse(None), None);
        }

        #[test]
        fn a_crash_asked_for_hides_the_window_and_none_leaves_it() {
            assert!(asking(Some(TestCrash::Start)).hides_the_window());
            assert!(asking(Some(TestCrash::Frame)).hides_the_window());
            assert!(!asking(None).hides_the_window());
        }

        #[test]
        #[should_panic(expected = "ASCIITECT_TEST_CRASH=start")]
        fn the_start_crash_panics_while_the_app_is_built() {
            asking(Some(TestCrash::Start)).at_start();
        }

        #[test]
        fn no_crash_and_the_frame_crash_leave_the_start_alone() {
            asking(None).at_start();
            asking(Some(TestCrash::Frame)).at_start();
        }
    }
}
