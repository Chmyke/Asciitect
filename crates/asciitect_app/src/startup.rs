//! What the command line asks of a launch: the project to open, if any.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The project named after the program name: the first argument, made absolute from `cwd`.
/// Later arguments are ignored, and there are no options.
pub fn document(args: impl IntoIterator<Item = OsString>, cwd: &Path) -> Option<PathBuf> {
    let first = args.into_iter().next()?;
    if first.is_empty() {
        return None;
    }
    // Joining an absolute path gives that path back.
    Some(cwd.join(first))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<OsString> {
        list.iter().map(|arg| OsString::from(*arg)).collect()
    }

    #[test]
    fn no_argument_asks_for_nothing() {
        assert_eq!(document(args(&[]), Path::new("here")), None);
    }

    #[test]
    fn the_first_argument_is_the_project() {
        let path = std::env::temp_dir().join("art.asciitect");
        assert_eq!(
            document(vec![path.clone().into_os_string()], Path::new("elsewhere")),
            Some(path)
        );
    }

    #[test]
    fn a_relative_path_starts_from_the_working_directory() {
        let cwd = std::env::temp_dir();
        assert_eq!(
            document(args(&["drawings/art.asciitect"]), &cwd),
            Some(cwd.join("drawings/art.asciitect"))
        );
    }

    #[test]
    fn later_arguments_are_ignored() {
        let cwd = std::env::temp_dir();
        assert_eq!(
            document(args(&["a.asciitect", "b.asciitect", "--flag"]), &cwd),
            Some(cwd.join("a.asciitect"))
        );
    }

    #[test]
    fn an_empty_argument_asks_for_nothing() {
        assert_eq!(document(args(&[""]), &std::env::temp_dir()), None);
    }

    #[cfg(windows)]
    #[test]
    fn a_name_that_is_not_valid_unicode_is_kept_whole() {
        use std::os::windows::ffi::OsStringExt;
        let odd = OsString::from_wide(&[0x61, 0xD800, 0x62]);
        let cwd = std::env::temp_dir();
        assert_eq!(document(vec![odd.clone()], &cwd), Some(cwd.join(odd)));
    }
}
