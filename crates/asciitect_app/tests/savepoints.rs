use std::path::PathBuf;

use asciitect_app::editor::Editor;
use asciitect_core::{Anchor, ColorId, Rgb};

fn stroke(editor: &mut Editor, x: i32) {
    editor.session.pointer_down(x, 0);
    editor.session.pointer_up(x, 0);
}

fn save(editor: &mut Editor) {
    editor.mark_saved(PathBuf::from("drawing.asciitect"));
}

#[test]
fn undo_back_to_the_saved_document_clears_the_modified_marker() {
    let mut editor = Editor::blank(4, 1).unwrap();
    save(&mut editor);
    let saved = editor.session.doc().clone();
    stroke(&mut editor, 0);
    let painted_revision = editor.session.revision();
    editor.session.undo();
    assert_eq!(editor.session.doc(), &saved);
    assert!(editor.session.revision() > painted_revision);
    assert!(!editor.is_modified());
    assert_eq!(editor.title(), "drawing");
}

#[test]
fn redo_back_to_the_saved_document_clears_the_modified_marker() {
    let mut editor = Editor::blank(4, 1).unwrap();
    stroke(&mut editor, 0);
    save(&mut editor);
    editor.session.undo();
    assert!(editor.is_modified());
    editor.session.redo();
    assert!(!editor.is_modified());
}

#[test]
fn a_branch_at_the_saved_depth_is_a_different_state() {
    let mut editor = Editor::blank(4, 1).unwrap();
    stroke(&mut editor, 0);
    save(&mut editor);
    editor.session.undo();
    stroke(&mut editor, 1);
    assert!(editor.is_modified());
    assert!(!editor.session.can_redo());
}

#[test]
fn a_saved_open_stroke_stays_saved_when_it_ends_and_is_redone() {
    let mut editor = Editor::blank(4, 1).unwrap();
    editor.session.pointer_down(0, 0);
    save(&mut editor);
    editor.session.pointer_up(0, 0);
    assert!(!editor.is_modified());
    editor.session.undo();
    assert!(editor.is_modified());
    editor.session.redo();
    assert!(!editor.is_modified());
}

#[test]
fn continuing_a_stroke_after_saving_it_is_a_new_unsaved_state() {
    let mut editor = Editor::blank(4, 1).unwrap();
    editor.session.pointer_down(0, 0);
    save(&mut editor);
    editor.session.pointer_drag(2, 0);
    assert!(editor.is_modified());
    editor.session.pointer_up(2, 0);
    editor.session.undo();
    assert!(editor.is_modified());
    editor.session.redo();
    assert!(editor.is_modified());
}

#[test]
fn an_external_palette_addition_survives_undo_and_stays_unsaved() {
    let mut editor = Editor::blank(4, 1).unwrap();
    save(&mut editor);
    let new = Rgb::new(1, 2, 3);
    editor.session.add_color(new);
    stroke(&mut editor, 0);
    editor.session.undo();
    assert!(editor.is_modified());
    assert!(editor.session.doc().palette.find(new).is_some());
    save(&mut editor);
    stroke(&mut editor, 1);
    editor.session.undo();
    assert!(!editor.is_modified());
}

#[test]
fn palette_color_undo_returns_to_the_saved_state() {
    let mut editor = Editor::blank(4, 1).unwrap();
    save(&mut editor);
    editor
        .session
        .set_palette_color(ColorId(0), Rgb::new(1, 2, 3));
    editor.session.undo();
    assert!(!editor.is_modified());
}

#[test]
fn a_recovered_document_remains_unsaved_after_undo() {
    let doc = Editor::blank(4, 1).unwrap().session.into_document();
    let mut editor = Editor::recovered(doc);
    stroke(&mut editor, 0);
    editor.session.undo();
    assert!(editor.is_modified());
}

#[test]
fn saving_a_palette_preview_commits_the_visible_color_before_marking_the_state() {
    let mut editor = Editor::blank(4, 1).unwrap();
    let color = Rgb::new(1, 2, 3);
    editor.session.begin_palette_edit(ColorId(0));
    editor.session.preview_palette_edit(color);
    save(&mut editor);
    editor.session.cancel_palette_edit();
    assert_eq!(editor.session.doc().palette.get(ColorId(0)), Some(color));
    assert!(!editor.is_modified());
    editor.session.undo();
    assert!(editor.is_modified());
    editor.session.redo();
    assert!(!editor.is_modified());
}

#[test]
fn undoing_a_resize_restores_the_saved_document_state() {
    let mut editor = Editor::blank(4, 1).unwrap();
    stroke(&mut editor, 3);
    save(&mut editor);
    let saved = editor.session.doc().clone();
    editor.resize(2, 1, Anchor::TOP_LEFT).unwrap();
    assert!(editor.is_modified());
    editor.session.undo();
    assert_eq!(editor.session.doc(), &saved);
    assert!(!editor.is_modified());
}
