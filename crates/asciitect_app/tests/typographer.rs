mod common;

use common::*;
use eframe::egui::{Key, Modifiers, vec2};
use egui_kittest::kittest::Queryable;

#[test]
fn editing_a_glyph_updates_its_bitmap_and_undo_restores_the_whole_stroke() {
    let mut window = window();
    let id = window.state().editor.session.brush.glyph.unwrap();
    let before = window.state().editor.session.doc().font.clone();
    let rect = window.get_by_label("Glyph pixels").rect();
    let step = rect.width() / 8.0;
    drag_points(
        &mut window,
        &[
            rect.min + vec2(step * 0.5, step * 0.5),
            rect.min + vec2(step * 7.5, step * 0.5),
        ],
    );
    assert_ne!(
        window
            .state()
            .editor
            .session
            .doc()
            .font
            .get(id)
            .unwrap()
            .bits(),
        before.get(id).unwrap().bits()
    );
    window.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    window.run();
    assert_eq!(window.state().editor.session.doc().font, before);
}

#[test]
fn duplicating_a_glyph_selects_an_independent_variant() {
    let mut window = window();
    let original = window.state().editor.session.brush.glyph.unwrap();
    let count = window.state().editor.session.doc().font.glyphs().len();
    window.get_by_label("Duplicate glyph").click();
    window.run();
    let doc = window.state().editor.session.doc();
    let variant = window.state().editor.session.brush.glyph.unwrap();
    assert_ne!(variant, original);
    assert_eq!(doc.font.glyphs().len(), count + 1);
    assert_eq!(doc.font.get(variant).unwrap().ch(), None);
    assert_eq!(
        doc.font.get(variant).unwrap().bits(),
        doc.font.get(original).unwrap().bits()
    );
}

#[test]
fn font_dialog_blocks_canvas_shortcuts() {
    let mut window = window();
    window.get_by_label("Fonts…").click();
    window.run();
    window.key_press(Key::E);
    window.run();
    assert_eq!(
        window.state().editor.session.tool,
        asciitect_core::Tool::Pencil
    );
    window.key_press(Key::Escape);
    window.run();
    assert!(window.query_by_label("Apply font").is_none());
}

#[test]
fn cancelling_a_paste_of_an_undone_variant_does_not_change_the_document() {
    let mut app = asciitect_app::App::default();
    let session = &mut app.editor.session;
    let source = session.brush.glyph.unwrap();
    let copied_bits = session.doc().font.get(source).unwrap().bits().to_vec();
    let variant = session.duplicate_glyph(source).unwrap();
    session.brush.glyph = Some(variant);
    session.pointer_down(0, 0);
    session.pointer_up(0, 0);
    session.select_all();
    session.copy();
    session.undo();
    session.undo();
    let before = session.doc().clone();
    let saved = session.state_id();
    session.paste(0, 0);
    let ink = session.selection_preview_at(0, 0).unwrap().ink.unwrap();
    assert_eq!(
        session
            .selection_preview_font()
            .get(ink.glyph)
            .unwrap()
            .bits(),
        copied_bits
    );
    let mut window = window_of(app);
    window.get_by_label("Cancel · Esc").click();
    window.run();
    assert_eq!(window.state().editor.session.doc(), &before);
    assert_eq!(window.state().editor.session.state_id(), saved);
}

#[test]
fn glyph_editor_and_sheet_remain_reachable_at_the_minimum_window_size() {
    let mut window = window_sized(asciitect_app::App::default(), vec2(880.0, 560.0));
    asciitect_app::theme::apply(&window.ctx);
    window.run();
    let pixels = window.get_by_label("Glyph pixels").rect();
    let duplicate = window.get_by_label("Duplicate glyph").rect();
    assert!(pixels.height() >= 64.0);
    assert!(
        duplicate.bottom() < 540.0,
        "editor actions must remain above the status bar: {duplicate:?}"
    );
    window.get_by_label("New glyph").click();
    window.run();
    window.get_by_label("Create glyph").click();
    window.run();
    let id = window.state().editor.session.brush.glyph.unwrap();
    assert!(
        window
            .state()
            .editor
            .session
            .doc()
            .font
            .get(id)
            .unwrap()
            .bits()
            .iter()
            .all(|pixel| !pixel)
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn reusable_font_load_apply_and_export_keep_the_drawing_intact() {
    use asciitect_app::files::Picker;
    use std::path::PathBuf;
    struct FontFiles {
        open: PathBuf,
        save: PathBuf,
    }
    impl Picker for FontFiles {
        fn open_project(&self) -> Option<PathBuf> {
            None
        }
        fn save_project(&self, _: &str) -> Option<PathBuf> {
            None
        }
        fn save_png(&self, _: &str) -> Option<PathBuf> {
            None
        }
        fn open_font(&self) -> Option<PathBuf> {
            Some(self.open.clone())
        }
        fn save_font(&self, _: &str) -> Option<PathBuf> {
            Some(self.save.clone())
        }
    }
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("source.asciifont");
    let exported = dir.path().join("exported.asciifont");
    let mut font = asciitect_core::Font::new(2, 2).unwrap();
    font.insert(
        asciitect_core::GlyphId(900),
        Some('#'),
        vec![true, false, false, true],
    )
    .unwrap();
    std::fs::write(&source, asciitect_io::write_font_file(&font)).unwrap();
    let mut window = window();
    click(&mut window, 2, 2);
    let before = window.state().editor.session.doc().clone();
    window.state_mut().picker = Box::new(FontFiles {
        open: source,
        save: exported.clone(),
    });
    window.get_by_label("Fonts…").click();
    window.run();
    window.get_by_label("Open .asciifont…").click();
    window.run();
    assert_eq!(
        window.state().editor.session.doc(),
        &before,
        "opening only previews"
    );
    window.get_by_label("Apply font").click();
    window.run();
    assert_eq!(window.state().editor.session.doc().cels(), before.cels());
    assert_eq!(window.state().editor.session.doc().font.cell_w(), 2);
    assert_eq!(char_at(&window, 2, 2), Some('#'));
    window.get_by_label("Fonts…").click();
    window.run();
    window.get_by_label("Save document font").click();
    window.run();
    window.get_by_label("Export .asciifont…").click();
    window.run();
    let restored =
        asciitect_io::read_font_file(&std::fs::read_to_string(exported).unwrap()).unwrap();
    assert_eq!(restored, window.state().editor.session.doc().font);
}
