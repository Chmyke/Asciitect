//! ROLE: What a launch asks of the program: what the command line says, and the window it opens.
//! OWNER: `main` parses the arguments before anything else and builds the window with `viewport`.
//! INVARIANTS: A question the program answers by itself (`--help`, `--version`, a refused
//! argument) is told apart from a drawing to open before any window, backup or preference is
//! touched. Only the first argument counts.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use asciitect_text::FileText;
use eframe::egui::{IconData, ViewportBuilder};

use crate::preferences::{DEFAULT_WINDOW_SIZE, WindowPlacement};

/// The name the desktop knows the program by. It is the name of the launcher file of the Linux
/// package without its extension, which is how the desktop pairs a window with its launcher and
/// its icon.
const APP_ID: &str = "asciitect"; // text-ok

/// The host of a file address that names this computer.
const LOCAL_HOST: &str = "localhost"; // text-ok

/// What `--help` prints. The command line stays outside the table of texts, so its words are
/// spelled out here (`concat!` is a build input to the text check).
pub const HELP: &str = concat!(
    "Usage: asciitect [FILE]\n",
    "Opens FILE, an .asciitect drawing, or a blank drawing.\n",
    "  -h, --help     show this help\n",
    "  -V, --version  show the version",
);

/// What `--version` prints.
pub const VERSION: &str = concat!("asciitect ", env!("CARGO_PKG_VERSION"));

/// What is printed for an argument the program does not understand.
pub fn unknown_message(argument: &str) -> String {
    format!(
        concat!(
            "asciitect: unrecognized argument '{argument}'\n",
            "Try 'asciitect --help' for more information.",
        ),
        argument = argument,
    )
}

/// What the command line asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Launch {
    /// The window, with the drawing to open if one is named.
    Open(Option<PathBuf>),
    Help,
    Version,
    /// An option the program does not have, or an address it cannot open.
    Unknown(String),
}

/// What `args` (the arguments after the program name) ask for. The first argument decides, and
/// the others are ignored. A path is made absolute from `cwd`.
pub fn parse(args: impl IntoIterator<Item = OsString>, cwd: &Path) -> Launch {
    let Some(first) = args.into_iter().next().filter(|first| !first.is_empty()) else {
        return Launch::Open(None);
    };
    match first.to_str() {
        Some("-h" | "--help") => Launch::Help,       // text-ok
        Some("-V" | "--version") => Launch::Version, // text-ok
        Some(option) if option.starts_with('-') => Launch::Unknown(option.to_owned()),
        Some(address) if let Some(rest) = after_file_scheme(address) => {
            match path_of_address(rest) {
                Some(path) => Launch::Open(Some(cwd.join(path))),
                None => Launch::Unknown(address.to_owned()),
            }
        }
        // Joining an absolute path gives that path back.
        _ => Launch::Open(Some(cwd.join(first))),
    }
}

/// What follows `file://` in `argument`, if that is how it begins.
fn after_file_scheme(argument: &str) -> Option<&str> {
    let (scheme, rest) = argument.split_at_checked("file://".len())?; // text-ok
    scheme.eq_ignore_ascii_case("file://").then_some(rest) // text-ok
}

/// The path a file address names (`rest` follows `file://`), when the file is on this computer:
/// the host is empty or `localhost`. File managers hand files over this way, with every
/// character outside a small set written `%XX`.
fn path_of_address(rest: &str) -> Option<PathBuf> {
    let (host, path) = rest.split_at(rest.find('/')?);
    if !host.is_empty() && !host.eq_ignore_ascii_case(LOCAL_HOST) {
        return None;
    }
    local_path(unescape(path)?)
}

/// `text` with each `%XX` replaced by its byte; `None` for a `%` not followed by two hexadecimal
/// digits. The bytes need not be UTF-8: a Unix file name is any bytes.
fn unescape(text: &str) -> Option<Vec<u8>> {
    let mut rest = text.bytes();
    let mut bytes = Vec::with_capacity(text.len());
    while let Some(byte) = rest.next() {
        if byte == b'%' {
            bytes.push((hex_digit(rest.next()?)? << 4) | hex_digit(rest.next()?)?);
        } else {
            bytes.push(byte);
        }
    }
    Some(bytes)
}

fn hex_digit(digit: u8) -> Option<u8> {
    u8::try_from(char::from(digit).to_digit(16)?).ok()
}

#[cfg(unix)]
fn local_path(bytes: Vec<u8>) -> Option<PathBuf> {
    use std::os::unix::ffi::OsStringExt as _;
    Some(PathBuf::from(OsString::from_vec(bytes)))
}

/// A path is text here, and a drive letter follows an extra slash in an address
/// (`/C:/dir/file`).
#[cfg(not(unix))]
fn local_path(bytes: Vec<u8>) -> Option<PathBuf> {
    let text = String::from_utf8(bytes).ok()?;
    let text = match text.as_bytes() {
        [b'/', letter, b':', ..] if letter.is_ascii_alphabetic() => &text[1..],
        _ => &text,
    };
    Some(PathBuf::from(text.replace('/', "\\")))
}

/// The window the program opens: where it was last seen, if it is known, and visible unless
/// `hidden`.
pub fn viewport(placement: Option<WindowPlacement>, hidden: bool) -> ViewportBuilder {
    let mut viewport = ViewportBuilder::default()
        .with_title(FileText::AppName.to_string())
        .with_app_id(APP_ID)
        .with_icon(Arc::new(IconData {
            rgba: crate::icon::rgba(256),
            width: 256,
            height: 256,
        }))
        .with_inner_size(placement.map_or(DEFAULT_WINDOW_SIZE, |placement| placement.size))
        .with_min_inner_size(crate::layout::MIN_WINDOW);
    // The position is recorded but not restored: a screen unplugged since would leave the
    // window out of sight with no visible way back, so the system places it.
    if let Some(placement) = placement {
        viewport = viewport.with_maximized(placement.maximized);
    }
    if hidden {
        viewport = viewport.with_visible(false);
    }
    viewport
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::preferences::{DEFAULT_WINDOW_SIZE, WindowPlacement};
    use eframe::egui::vec2;

    fn args(list: &[&str]) -> Vec<OsString> {
        list.iter().map(|arg| OsString::from(*arg)).collect()
    }

    fn launch(list: &[&str], cwd: &Path) -> Launch {
        parse(args(list), cwd)
    }

    fn unknown(argument: &str) -> Launch {
        Launch::Unknown(argument.to_owned())
    }

    #[test]
    fn no_argument_asks_for_a_blank_drawing() {
        assert_eq!(launch(&[], Path::new("here")), Launch::Open(None));
    }

    #[test]
    fn the_first_argument_is_the_project() {
        let path = std::env::temp_dir().join("art.asciitect");
        assert_eq!(
            parse(vec![path.clone().into_os_string()], Path::new("elsewhere")),
            Launch::Open(Some(path))
        );
    }

    #[test]
    fn a_relative_path_starts_from_the_working_directory() {
        let cwd = std::env::temp_dir();
        assert_eq!(
            launch(&["drawings/art.asciitect"], &cwd),
            Launch::Open(Some(cwd.join("drawings/art.asciitect")))
        );
        assert_eq!(
            launch(&["castle"], &cwd),
            Launch::Open(Some(cwd.join("castle")))
        );
    }

    #[test]
    fn later_arguments_are_ignored() {
        let cwd = std::env::temp_dir();
        assert_eq!(
            launch(&["a.asciitect", "b.asciitect", "--flag"], &cwd),
            Launch::Open(Some(cwd.join("a.asciitect")))
        );
    }

    #[test]
    fn an_empty_argument_asks_for_a_blank_drawing() {
        assert_eq!(launch(&[""], &std::env::temp_dir()), Launch::Open(None));
    }

    #[test]
    fn help_and_version_have_a_long_and_a_short_name() {
        let cwd = std::env::temp_dir();
        assert_eq!(launch(&["--help"], &cwd), Launch::Help);
        assert_eq!(launch(&["-h"], &cwd), Launch::Help);
        assert_eq!(launch(&["--version"], &cwd), Launch::Version);
        assert_eq!(launch(&["-V"], &cwd), Launch::Version);
    }

    #[test]
    fn any_other_option_is_unknown() {
        let cwd = std::env::temp_dir();
        assert_eq!(launch(&["-x"], &cwd), unknown("-x"));
        assert_eq!(launch(&["--frobnicate"], &cwd), unknown("--frobnicate"));
        assert_eq!(launch(&["-v"], &cwd), unknown("-v"), "the case counts");
        assert_eq!(
            launch(&["-x", "a.asciitect"], &cwd),
            unknown("-x"),
            "the first argument decides"
        );
    }

    #[test]
    fn the_help_text_shows_how_to_start_and_the_options() {
        assert_eq!(
            HELP,
            "Usage: asciitect [FILE]\n\
             Opens FILE, an .asciitect drawing, or a blank drawing.\n  \
             -h, --help     show this help\n  \
             -V, --version  show the version"
        );
        assert_eq!(VERSION, format!("asciitect {}", env!("CARGO_PKG_VERSION")));
        assert!(unknown_message("-x").contains("'-x'"));
        assert!(unknown_message("-x").contains("--help"));
    }

    #[cfg(unix)]
    #[test]
    fn a_file_url_names_the_path_with_its_escapes_decoded() {
        let cwd = Path::new("/elsewhere");
        let open = |path: &str| Launch::Open(Some(PathBuf::from(path)));
        assert_eq!(
            launch(&["file:///tmp/a%20b.asciitect"], cwd),
            open("/tmp/a b.asciitect")
        );
        assert_eq!(
            launch(&["file:///tmp/caf%C3%A9.asciitect"], cwd),
            open("/tmp/café.asciitect"),
            "an escaped UTF-8 character"
        );
        assert_eq!(
            launch(&["file://localhost/tmp/x.asciitect"], cwd),
            open("/tmp/x.asciitect")
        );
        assert_eq!(
            launch(&["FILE://LocalHost/tmp/x.asciitect"], cwd),
            open("/tmp/x.asciitect"),
            "the scheme and the host do not care about the case"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_file_url_may_name_a_file_that_is_not_utf8() {
        use std::os::unix::ffi::OsStringExt as _;
        let expected = PathBuf::from(OsString::from_vec(b"/tmp/caf\xE9.asciitect".to_vec()));
        assert_eq!(
            launch(&["file:///tmp/caf%E9.asciitect"], Path::new("/")),
            Launch::Open(Some(expected))
        );
    }

    #[cfg(windows)]
    #[test]
    fn a_file_url_names_a_path_with_a_drive() {
        let cwd = Path::new(r"D:\elsewhere");
        let open = |path: &str| Launch::Open(Some(PathBuf::from(path)));
        assert_eq!(
            launch(&["file:///C:/a%20b.asciitect"], cwd),
            open(r"C:\a b.asciitect")
        );
        assert_eq!(
            launch(&["file://localhost/C:/dir/caf%C3%A9.asciitect"], cwd),
            open(r"C:\dir\café.asciitect")
        );
    }

    #[test]
    fn a_file_url_of_another_machine_or_with_a_broken_escape_is_unknown() {
        let cwd = std::env::temp_dir();
        for url in [
            "file://otherhost/x.asciitect",
            "file:///a%G1.asciitect",
            "file:///a%2",
            "file:///a%",
            "file://",
            "file://localhost",
        ] {
            assert_eq!(launch(&[url], &cwd), unknown(url), "{url}");
        }
    }

    #[cfg(not(unix))]
    #[test]
    fn a_file_url_that_is_not_utf8_is_unknown_where_paths_are_text() {
        let url = "file:///C:/caf%E9.asciitect";
        assert_eq!(launch(&[url], Path::new(r"D:\")), unknown(url));
    }

    #[cfg(windows)]
    #[test]
    fn a_name_that_is_not_valid_unicode_is_kept_whole() {
        use std::os::windows::ffi::OsStringExt;
        let odd = OsString::from_wide(&[0x61, 0xD800, 0x62]);
        let cwd = std::env::temp_dir();
        assert_eq!(
            parse(vec![odd.clone()], &cwd),
            Launch::Open(Some(cwd.join(odd)))
        );
    }

    #[test]
    fn the_viewport_names_the_application() {
        // The name of the future `.desktop` file of the Linux package: the desktop pairs the
        // window with its launcher and its icon by this name.
        assert_eq!(viewport(None, false).app_id, Some("asciitect".to_owned()));
    }

    #[test]
    fn a_first_launch_opens_at_the_default_size_and_visible() {
        let builder = viewport(None, false);
        let [width, height] = DEFAULT_WINDOW_SIZE;
        assert_eq!(builder.inner_size, Some(vec2(width, height)));
        assert_eq!(
            builder.min_inner_size,
            Some(crate::layout::MIN_WINDOW.into())
        );
        assert_eq!(builder.maximized, None);
        assert_eq!(builder.visible, None);
        assert!(builder.icon.is_some());
    }

    #[test]
    fn a_remembered_window_comes_back_at_its_size_and_state() {
        let placement = WindowPlacement {
            size: [900.0, 700.0],
            position: Some([40.0, 50.0]),
            maximized: true,
        };
        let builder = viewport(Some(placement), false);
        assert_eq!(builder.inner_size, Some(vec2(900.0, 700.0)));
        assert_eq!(builder.maximized, Some(true));
        assert_eq!(
            builder.position, None,
            "the position is recorded, not restored"
        );
    }

    #[test]
    fn a_window_asked_hidden_is_not_visible() {
        assert_eq!(viewport(None, true).visible, Some(false));
    }
}
