mod common;

use common::*;
use eframe::egui::{Key, Modifiers, vec2};
use egui_kittest::kittest::{NodeT, Queryable};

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

/// The test font of the import tests, as the importer receives it.
fn abel() -> std::sync::Arc<[u8]> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../asciitect_io/assets/Abel-Regular.ttf");
    std::sync::Arc::from(std::fs::read(path).unwrap())
}

use asciitect_app::work::{FRAME_BUDGET, Pilot};

/// The line under the font's name: how many glyphs, in cells of what size.
fn describe(font: &asciitect_core::Font) -> String {
    format!(
        "{} glyphs · {} × {} pixels",
        font.glyphs().len(),
        font.cell_w(),
        font.cell_h()
    )
}

/// The font panel shows the font of the document, and it can be applied: not the converted one.
fn assert_shows_the_document_font(window: &Window) {
    let font = window.state().editor.session.doc().font.clone();
    assert!(window.query_by_label(&describe(&font)).is_some());
    assert!(
        window
            .query_by_label("248 glyphs · 8 × 16 pixels")
            .is_none()
    );
    assert!(
        !window
            .get_by_label("Apply font")
            .accesskit_node()
            .is_disabled()
    );
}

/// The font panel open on a window working `budget` units a frame, converting Abel.
fn converting(budget: u64) -> Window {
    let mut window = window();
    window.get_by_label("Fonts…").click();
    window.run();
    let fonts = &mut window.state_mut().panels.fonts;
    fonts.set_pilot(Pilot::InFrame { budget });
    fonts.import("Abel".into(), abel());
    window
}

#[test]
fn in_frames_a_conversion_shows_its_font_after_a_number_of_frames_that_only_the_pace_decides() {
    // A budget nothing can exceed converts within the first frame; a normal one in about a dozen.
    for (budget, frames, seen_working) in [(u64::MAX, 1, false), (FRAME_BUDGET, 20, true)] {
        let mut window = window();
        window.get_by_label("Fonts…").click();
        window.run();
        window
            .state_mut()
            .panels
            .fonts
            .set_pilot(Pilot::InFrame { budget });
        window
            .state_mut()
            .panels
            .fonts
            .import("Abel".into(), abel());
        window.step();
        assert_eq!(
            window.query_by_label("Converting font…").is_some(),
            seen_working,
            "{budget}"
        );
        window.run_steps(frames);
        assert!(
            window.query_by_label("Converting font…").is_none(),
            "{budget}"
        );
        assert!(
            window
                .query_by_label("248 glyphs · 8 × 16 pixels")
                .is_some(),
            "{budget}"
        );
        assert!(
            !window
                .get_by_label("Apply font")
                .accesskit_node()
                .is_disabled(),
            "{budget}: the converted font can be applied"
        );
    }
}

#[test]
fn in_frames_the_frame_count_of_a_conversion_only_depends_on_the_budget_and_never_the_font() {
    let mut runs = Vec::new();
    for budget in [1, FRAME_BUDGET, FRAME_BUDGET, u64::MAX] {
        let mut window = window();
        window.get_by_label("Fonts…").click();
        window.run();
        window
            .state_mut()
            .panels
            .fonts
            .set_pilot(Pilot::InFrame { budget });
        window
            .state_mut()
            .panels
            .fonts
            .import("Abel".into(), abel());
        let mut frames = 1;
        window.step();
        while window
            .query_by_label("Apply font")
            .is_none_or(|apply| apply.accesskit_node().is_disabled())
        {
            frames += 1;
            assert!(frames < 2000, "the conversion did not finish");
            window.step();
        }
        runs.push((
            frames,
            window
                .query_by_label("248 glyphs · 8 × 16 pixels")
                .is_some(),
        ));
    }
    assert!(runs.iter().all(|run| run.1), "{runs:?}");
    assert_eq!(runs[1].0, runs[2].0, "the same budget, the same frames");
    assert!(runs[0].0 > runs[1].0 && runs[1].0 > runs[3].0, "{runs:?}");
}

#[test]
fn in_frames_closing_the_font_panel_in_the_middle_of_a_conversion_stops_it() {
    let mut window = window();
    window.get_by_label("Fonts…").click();
    window.run();
    window
        .state_mut()
        .panels
        .fonts
        .set_pilot(Pilot::InFrame { budget: 1 });
    window
        .state_mut()
        .panels
        .fonts
        .import("Abel".into(), abel());
    window.run_steps(3);
    assert!(window.query_by_label("Converting font…").is_some());
    window.get_by_label("Cancel").click();
    // `run` fails if the window still asks for frames after 60 of them.
    window.run();
    assert!(window.query_by_label("Apply font").is_none());
    window.get_by_label("Fonts…").click();
    window.run();
    assert!(window.query_by_label("Converting font…").is_none());
    assert_shows_the_document_font(&window);
}

#[test]
fn a_conversion_in_a_worker_shows_its_font_when_it_is_done() {
    let mut window = window();
    window.get_by_label("Fonts…").click();
    window.run();
    window
        .state_mut()
        .panels
        .fonts
        .import("Abel".into(), abel());
    window.step();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while window.query_by_label("Converting font…").is_some() {
        assert!(
            std::time::Instant::now() < deadline,
            "the conversion did not finish"
        );
        window.step();
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    assert!(
        window
            .query_by_label("248 glyphs · 8 × 16 pixels")
            .is_some()
    );
    assert!(
        !window
            .get_by_label("Apply font")
            .accesskit_node()
            .is_disabled(),
        "the converted font can be applied"
    );
}

#[test]
fn closing_the_font_panel_while_a_worker_converts_leaves_the_window_idle() {
    let mut window = window();
    window.get_by_label("Fonts…").click();
    window.run();
    window
        .state_mut()
        .panels
        .fonts
        .import("Abel".into(), abel());
    window.step();
    window.get_by_label("Cancel").click();
    // `run` fails if the window still asks for frames after 60 of them.
    window.run();
    assert!(window.query_by_label("Apply font").is_none());
    std::thread::sleep(std::time::Duration::from_millis(100));
    window.run_steps(3);
    window.get_by_label("Fonts…").click();
    window.run();
    assert!(window.query_by_label("Converting font…").is_none());
    assert_shows_the_document_font(&window);
}

#[test]
fn in_frames_choosing_a_built_in_font_in_the_middle_of_a_conversion_drops_the_conversion() {
    // How many frames the conversion takes at this pace, left alone.
    let mut alone = converting(1);
    alone.step();
    let mut needed = 1;
    while alone
        .query_by_label("Apply font")
        .is_none_or(|apply| apply.accesskit_node().is_disabled())
    {
        assert!(needed < 2000, "the conversion did not finish");
        alone.step();
        needed += 1;
    }
    assert!(
        needed > 20,
        "a conversion at one unit a frame takes many frames: {needed}"
    );
    // The same, with a built-in font chosen in the middle.
    let mut window = converting(1);
    window.run_steps(3);
    assert!(window.query_by_label("Converting font…").is_some());
    let builtin = asciitect_io::builtin_fonts().remove(0);
    assert_ne!(describe(&builtin.1), "248 glyphs · 8 × 16 pixels");
    window.get_by_label(builtin.0).click();
    // Far more frames than the conversion needed, had it been kept.
    window.run_steps(needed + 20);
    assert!(window.query_by_label("Converting font…").is_none());
    assert!(
        window.query_by_label(&describe(&builtin.1)).is_some(),
        "the built-in font is still the one shown"
    );
    assert!(
        window
            .query_by_label("248 glyphs · 8 × 16 pixels")
            .is_none()
    );
    assert!(
        !window
            .get_by_label("Apply font")
            .accesskit_node()
            .is_disabled()
    );
}
