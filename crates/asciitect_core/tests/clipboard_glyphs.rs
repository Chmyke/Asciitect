use asciitect_core::{Document, Font, GlyphId, Session, Tool};

fn copied_removed_variant() -> (Session, GlyphId) {
    let mut font = Font::new(2, 1).unwrap();
    font.insert(GlyphId(7), Some('A'), vec![true, false])
        .unwrap();
    font.insert(GlyphId(2), Some('B'), vec![false, true])
        .unwrap();
    let mut s = Session::new(Document::new(4, 2, font).unwrap());
    let copied = s.duplicate_glyph(GlyphId(7)).unwrap();
    s.begin_glyph_stroke(copied, 1, 0, true);
    s.finish_glyph_stroke();
    s.brush.glyph = Some(copied);
    s.pointer_down(0, 0);
    s.pointer_up(0, 0);
    s.set_tool(Tool::Select);
    s.pointer_down(0, 0);
    s.pointer_up(0, 0);
    s.copy();
    s.undo();
    s.undo();
    s.undo();
    assert!(!s.doc().font.contains(copied));
    (s, copied)
}

#[test]
fn a_removed_copied_glyph_previews_and_commits_with_its_original_pixels() {
    let (mut s, _) = copied_removed_variant();
    let before = s.doc().clone();
    let saved = s.state_id();
    s.paste(2, 1);
    let cell = s.selection_preview_at(2, 1).unwrap();
    let id = cell.ink.unwrap().glyph;
    assert_eq!(
        s.selection_preview_font().get(id).unwrap().bits(),
        &[true, true]
    );
    assert_eq!(s.doc(), &before);
    assert_eq!(s.state_id(), saved);
    s.commit_floating();
    assert_eq!(s.doc().cel(0, 0).unwrap().get(2, 1), Some(cell));
    assert_eq!(s.doc().font.get(id).unwrap().bits(), &[true, true]);
    assert!(s.doc().validate().is_ok());
    let pasted = s.doc().clone();
    s.undo();
    assert_eq!(
        s.doc(),
        &before,
        "one undo restores both the font and the cells"
    );
    assert_eq!(s.state_id(), saved);
    s.redo();
    assert_eq!(s.doc(), &pasted);
}

#[test]
fn reusing_the_copied_id_does_not_change_the_pasted_appearance() {
    let (mut s, removed) = copied_removed_variant();
    let reused = s.duplicate_glyph(GlyphId(2)).unwrap();
    assert_eq!(reused, removed);
    s.paste(1, 0);
    let pasted = s.selection_preview_at(1, 0).unwrap().ink.unwrap().glyph;
    assert_ne!(pasted, reused);
    assert_eq!(
        s.selection_preview_font().get(pasted).unwrap().bits(),
        &[true, true]
    );
    s.commit_floating();
    assert_eq!(s.doc().font.get(reused).unwrap().bits(), &[false, true]);
    assert_eq!(s.doc().font.get(pasted).unwrap().bits(), &[true, true]);
}

#[test]
fn cancelling_or_clipping_out_a_paste_discards_its_pending_font() {
    let (mut s, _) = copied_removed_variant();
    let before = s.doc().clone();
    let state = s.state_id();
    s.paste(0, 0);
    assert!(s.selection_preview_font().glyphs().len() > s.doc().font.glyphs().len());
    s.cancel_selection_gesture();
    assert_eq!(s.doc(), &before);
    assert_eq!(s.state_id(), state);
    assert!(s.selection_preview_font().same_data(&s.doc().font));
    s.paste(999, 999);
    s.commit_floating();
    assert_eq!(s.doc(), &before);
    assert_eq!(s.state_id(), state);
}

#[test]
fn copying_a_floating_paste_keeps_its_pending_glyph_snapshot() {
    let (mut s, _) = copied_removed_variant();
    s.paste(0, 0);
    s.copy();
    s.cancel_selection_gesture();
    let before = s.doc().clone();
    s.paste(3, 1);
    let id = s.selection_preview_at(3, 1).unwrap().ink.unwrap().glyph;
    assert_eq!(
        s.selection_preview_font().get(id).unwrap().bits(),
        &[true, true]
    );
    assert_eq!(s.doc(), &before);
    s.commit_floating();
    assert_eq!(s.doc().font.get(id).unwrap().bits(), &[true, true]);
}

#[test]
fn copied_masks_resize_to_the_new_font_cell_dimensions() {
    let (mut s, _) = copied_removed_variant();
    s.use_font(Font::new(4, 2).unwrap()).unwrap();
    s.paste(1, 0);
    let id = s.selection_preview_at(1, 0).unwrap().ink.unwrap().glyph;
    assert_eq!(
        s.selection_preview_font().get(id).unwrap().bits(),
        &[true; 8]
    );
    s.commit_floating();
    assert_eq!(s.doc().font.get(id).unwrap().bits(), &[true; 8]);
}

#[test]
fn an_edited_glyph_is_not_overwritten_when_pasting_its_copied_pixels() {
    let (mut s, _) = copied_removed_variant();
    s.paste(0, 0);
    s.commit_floating();
    let original_id = s
        .doc()
        .cel(0, 0)
        .unwrap()
        .get(0, 0)
        .unwrap()
        .ink
        .unwrap()
        .glyph;
    s.set_tool(Tool::Select);
    s.select_all();
    s.copy();
    s.begin_glyph_stroke(original_id, 0, 0, false);
    s.finish_glyph_stroke();
    s.paste(1, 0);
    let preview_id = s.selection_preview_at(1, 0).unwrap().ink.unwrap().glyph;
    assert_ne!(preview_id, original_id);
    assert_eq!(
        s.selection_preview_font().get(preview_id).unwrap().bits(),
        &[true, true]
    );
    s.commit_floating();
    assert_eq!(
        s.doc().font.get(original_id).unwrap().bits(),
        &[false, true]
    );
}

#[test]
fn copied_text_uses_the_original_character_after_an_id_is_reused() {
    let (mut s, _) = copied_removed_variant();
    let original = s.add_glyph(Some('Z')).unwrap();
    s.brush.glyph = Some(original);
    s.set_tool(Tool::Pencil);
    s.pointer_down(0, 0);
    s.pointer_up(0, 0);
    s.set_tool(Tool::Select);
    s.clear_selection();
    s.pointer_down(0, 0);
    s.pointer_up(0, 0);
    s.copy();
    s.undo();
    s.undo();
    assert_eq!(s.add_glyph(Some('Q')).unwrap(), original);
    assert_eq!(s.clipboard_text().as_deref(), Some("Z"));
    s.paste(2, 0);
    s.copy();
    assert_eq!(
        s.clipboard_text().as_deref(),
        Some("Z"),
        "a copied preview keeps the character even when another glyph has the same mask"
    );
    s.commit_floating();
    s.clear_selection();
    s.pointer_down(2, 0);
    s.pointer_up(2, 0);
    s.copy();
    assert_eq!(s.clipboard_text().as_deref(), Some("Z"));
}

#[test]
fn existing_identical_pixels_are_reused_without_growing_the_font() {
    let (mut s, _) = copied_removed_variant();
    let restored = s.duplicate_glyph(GlyphId(7)).unwrap();
    s.begin_glyph_stroke(restored, 1, 0, true);
    s.finish_glyph_stroke();
    let before = s.doc().font.clone();
    s.paste(0, 0);
    assert!(s.selection_preview_font().same_data(&before));
    assert_eq!(
        s.selection_preview_at(0, 0).unwrap().ink.unwrap().glyph,
        restored
    );
    s.commit_floating();
    assert!(s.doc().font.same_data(&before));
}

#[test]
fn only_glyphs_in_the_unclipped_part_of_a_paste_join_the_document() {
    let (mut s, _) = copied_removed_variant();
    s.paste(0, 0);
    s.commit_floating();
    let blank = s.add_glyph(None).unwrap();
    s.brush.glyph = Some(blank);
    s.set_tool(Tool::Pencil);
    s.pointer_down(1, 0);
    s.pointer_up(1, 0);
    s.set_tool(Tool::Select);
    s.clear_selection();
    s.pointer_down(0, 0);
    s.pointer_up(1, 0);
    s.copy();
    s.undo();
    s.undo();
    s.undo();
    assert_eq!(s.doc().font.glyphs().len(), 2);
    s.paste(3, 0);
    assert_eq!(s.selection_preview_font().glyphs().len(), 4);
    s.commit_floating();
    assert_eq!(s.doc().font.glyphs().len(), 3);
    let placed = s
        .doc()
        .cel(0, 0)
        .unwrap()
        .get(3, 0)
        .unwrap()
        .ink
        .unwrap()
        .glyph;
    assert_eq!(s.doc().font.get(placed).unwrap().bits(), &[true, true]);
    s.undo();
    assert_eq!(s.doc().font.glyphs().len(), 2);
}
