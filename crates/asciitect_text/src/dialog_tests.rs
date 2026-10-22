//! The texts of the dialogs, the bars and the shortcuts that carry values or choose their form
//! by a count: they read as they did when the screens spelled them out.

use super::*;

#[test]
fn characters_missing_from_the_font_are_singular_for_one_and_plural_otherwise() {
    let text = |count| BarText::CharactersNotInFont { count }.to_string();
    assert_eq!(text(1), "1 character not in the font: left empty");
    assert_eq!(text(3), "3 characters not in the font: left empty");
}

#[test]
fn sizes_read_with_the_multiplication_sign() {
    assert_eq!(
        BarText::CanvasCells { cols: 80, rows: 25 }.to_string(),
        "80 × 25 cells"
    );
    assert_eq!(
        BarText::CutTo { size: 1024 }.to_string(),
        "Cut to 1024 × 1024"
    );
    assert_eq!(
        DialogText::ExportPixels {
            width: 640,
            height: 400
        }
        .to_string(),
        "640 × 400 pixels"
    );
}

#[test]
fn the_crop_notice_names_the_key_that_restores() {
    assert_eq!(
        BarText::CroppedUndoRestores {
            undo: "Ctrl+Z".into()
        }
        .to_string(),
        "Cropped · Ctrl+Z restores"
    );
}

#[test]
fn the_unsaved_changes_question_quotes_the_name_in_curly_quotes() {
    assert_eq!(
        DialogText::SaveChangesTo { name: "koi".into() }.to_string(),
        "Save the changes to \u{201c}koi\u{201d} first?"
    );
}

#[test]
fn the_backup_questions_count_the_copies() {
    assert_eq!(
        DialogText::DiscardTheBackup.to_string(),
        "Discard the backup?"
    );
    assert_eq!(
        DialogText::DiscardBackupsQuestion { count: 3 }.to_string(),
        "Discard 3 backups?"
    );
    assert_eq!(
        DialogText::BackupsFound { count: 2 }.to_string(),
        "2 backups were found; the most recent opens, the others wait."
    );
    assert_eq!(
        DialogText::BrowserKeptBackups { count: 2 }.to_string(),
        "This browser kept 2 backups of drawings that were not downloaded; the most recent opens, \
         the others wait."
    );
}

#[test]
fn the_gif_and_text_export_texts_carry_their_values() {
    assert_eq!(DialogText::Bytes { count: 1234 }.to_string(), "1234 bytes");
    assert_eq!(
        DialogText::PreparingGifProgress { done: 3, total: 9 }.to_string(),
        "Preparing GIF… 3 / 9"
    );
    assert_eq!(
        DialogText::GlyphsWithoutCharacter {
            cells: 4,
            written_as: '?'
        }
        .to_string(),
        "Glyphs without a character: 4 cell(s), written as ?"
    );
    assert_eq!(
        DialogText::AppVersion {
            version: "1.2.3".into()
        }
        .to_string(),
        "Asciitect 1.2.3"
    );
}

#[test]
fn a_modifier_carries_the_plus_that_joins_it_to_the_key() {
    assert_eq!(ShortcutText::ModCtrl.to_string(), "Ctrl+");
    assert_eq!(ShortcutText::ModCmd.to_string(), "Cmd+");
    assert_eq!(ShortcutText::ModShift.to_string(), "Shift+");
}
