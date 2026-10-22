//! The texts of files and failures that carry values or span lines: they read as they did when
//! the screens spelled them out.

use super::*;

#[test]
fn the_window_title_puts_the_drawing_before_the_program() {
    assert_eq!(
        FileText::WindowTitle { name: "koi".into() }.to_string(),
        "koi - Asciitect"
    );
}

#[test]
fn a_file_above_its_limit_names_its_kind_and_the_limit_in_whole_mebibytes() {
    assert_eq!(
        FileText::FileTooLarge {
            noun: FileText::FontFile.to_string(),
            mib: 64
        }
        .to_string(),
        "Font file exceeds the 64 MiB limit."
    );
}

#[test]
fn the_name_rules_read_as_they_did() {
    assert_eq!(FileText::EnterAName.to_string(), "Enter a name.");
    assert_eq!(
        FileText::NameForbiddenChars.to_string(),
        "A name cannot contain any of these: \\ / : * ? \" < > |"
    );
}

#[test]
fn the_failure_messages_keep_their_lines_and_bullets() {
    let details = "boom".to_string();
    assert_eq!(
        FileText::CannotOpenWindow {
            details: details.clone()
        }
        .to_string(),
        "Asciitect could not open its window.\n\nDetails: boom"
    );
    assert_eq!(
        FileText::CouldNotStart {
            details: details.clone()
        }
        .to_string(),
        "Asciitect could not start.\n\nDetails: boom"
    );
    assert_eq!(
        FileText::WindowFailureGraphics {
            details: details.clone()
        }
        .to_string(),
        "Your computer could not open Asciitect's window: it needs a graphics driver with OpenGL 2.0 or later.\n\
         \u{2022} Update your graphics card driver.\n\
         \u{2022} If you are using Remote Desktop, start Asciitect on the computer itself.\n\n\
         Details: boom"
    );
    assert_eq!(
        FileText::WindowFailureOnLinux {
            details: details.clone()
        }
        .to_string(),
        "Asciitect could not open its window.\n\
         \u{2022} Start it inside a graphical session: WAYLAND_DISPLAY or DISPLAY must be set. Over SSH, use the computer's own screen, or forward the display with ssh -X.\n\
         \u{2022} Check the graphics drivers: it needs OpenGL 2.0 or later. Install or update Mesa (the open-source drivers) or the driver of your graphics card.\n\n\
         Details: boom"
    );
    assert_eq!(
        FileText::StoppedInternalError { details }.to_string(),
        "Asciitect stopped because of an internal error.\n\
         If your drawing had unsaved changes, Asciitect will offer to recover them the next time it starts (the last few seconds may be missing).\n\n\
         Details: boom"
    );
    assert_eq!(
        FileText::PanicAt {
            text: "oops".into(),
            location: "a.rs:1:2".into()
        }
        .to_string(),
        "oops at a.rs:1:2"
    );
}

#[test]
fn a_backup_that_failed_names_the_problem() {
    assert_eq!(
        FileText::BackupFailed {
            problem: "disk full".into()
        }
        .to_string(),
        "Automatic backup failed: disk full"
    );
}
