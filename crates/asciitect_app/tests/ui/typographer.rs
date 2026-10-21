use crate::common::*;
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, Modifiers, vec2};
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
    window.get_by_label("Cancel").click();
    window.run();
    assert_eq!(window.state().editor.session.doc(), &before);
    assert_eq!(window.state().editor.session.state_id(), saved);
}

#[test]
fn glyph_editor_and_sheet_remain_reachable_at_the_minimum_window_size() {
    let mut window = window_sized(asciitect_app::App::default(), vec2(880.0, 560.0));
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
    window.get_by_label("Open font…").click();
    window.run();
    assert_eq!(
        window.state().editor.session.committed_snapshot(),
        before,
        "opening shows the font on the drawing and keeps nothing"
    );
    assert_eq!(window.state().editor.session.doc().font.cell_w(), 2);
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
    live_button(&window, "Cancel").click();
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
    settle_after(&mut window, "the conversion", |window| {
        window.query_by_label("Converting font…").is_none()
    });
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
fn a_built_in_font_chosen_in_the_list_gives_the_drawing_its_cells() {
    let mut window = window();
    window.get_by_label("Fonts…").click();
    window.run();
    window
        .get_by_role_and_label(Role::Button, "Spleen 12×24")
        .click();
    window.run();
    window
        .get_by_role_and_label(Role::Button, "Apply font")
        .click();
    window.run();
    assert!(
        window.query_by_label("Apply font").is_none(),
        "the panel closed"
    );
    let font = &window.state().editor.session.doc().font;
    assert_eq!((font.cell_w(), font.cell_h()), (12, 24));
}

/// The panel lies over the left of the window: the whole drawing is shown beside it, and stays
/// beside it as the fonts tried change the size of its cells.
#[test]
fn the_whole_drawing_is_shown_beside_the_font_panel() {
    let mut window = window();
    window.get_by_label("Fonts…").click();
    window.run();
    let (cols, rows) = {
        let doc = window.state().editor.session.doc();
        (doc.cols() as i32, doc.rows() as i32)
    };
    for font in ["Font8x8", "Spleen 12×24", "Fixed 5×8"] {
        window.get_by_role_and_label(Role::Button, font).click();
        window.run();
        let edge = window.state().editor.overlay_right.unwrap();
        let canvas = window.get_by_label("Canvas").rect();
        let first = cell_rect(&window, 0, 0);
        let last = cell_rect(&window, cols - 1, rows - 1);
        assert!(
            first.left() >= edge,
            "{font}: {first:?} under the panel ending at {edge}"
        );
        assert!(
            last.right() <= canvas.right() && last.bottom() <= canvas.bottom(),
            "{font}"
        );
    }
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
    // Escape, not a click on Cancel: the worker may end in any frame, and the font it brings
    // moves Cancel away from where a click was aimed.
    window.key_press(Key::Escape);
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
    let builtin = &asciitect_io::builtin_fonts()[0];
    assert_ne!(describe(&builtin.font), "248 glyphs · 8 × 16 pixels");
    window
        .get_by_role_and_label(Role::Button, builtin.name)
        .click();
    // Far more frames than the conversion needed, had it been kept.
    window.run_steps(needed + 20);
    assert!(window.query_by_label("Converting font…").is_none());
    assert!(
        window.query_by_label(&describe(&builtin.font)).is_some(),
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

/// Answers the font panel's file dialogs: `None` is a cancelled dialog.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
struct FontPicker {
    open: Option<std::path::PathBuf>,
    save: Option<std::path::PathBuf>,
}

#[cfg(not(target_arch = "wasm32"))]
impl asciitect_app::files::Picker for FontPicker {
    fn open_project(&self) -> Option<std::path::PathBuf> {
        None
    }
    fn save_project(&self, _: &str) -> Option<std::path::PathBuf> {
        None
    }
    fn save_png(&self, _: &str) -> Option<std::path::PathBuf> {
        None
    }
    fn open_font(&self) -> Option<std::path::PathBuf> {
        self.open.clone()
    }
    fn save_font(&self, _: &str) -> Option<std::path::PathBuf> {
        self.save.clone()
    }
}

/// The font panel open on a window whose file dialogs answer with `picker`; conversions finish
/// within a frame.
#[cfg(not(target_arch = "wasm32"))]
fn font_panel(picker: FontPicker) -> Window {
    let mut window = window();
    window.state_mut().picker = Box::new(picker);
    window.get_by_label("Fonts…").click();
    window.run();
    window
        .state_mut()
        .panels
        .fonts
        .set_pilot(Pilot::InFrame { budget: u64::MAX });
    window
}

/// Asks the font panel to export the document's font.
#[cfg(not(target_arch = "wasm32"))]
fn export_font(window: &mut Window) {
    window.get_by_label("Save document font").click();
    window.run();
    window.get_by_label("Export .asciifont…").click();
    window.run();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn an_outline_font_chosen_on_the_disk_is_converted_in_the_panel() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../asciitect_io/assets/Abel-Regular.ttf");
    let mut window = font_panel(FontPicker {
        open: Some(path),
        ..FontPicker::default()
    });
    window.get_by_label("Open font…").click();
    window.run();
    window.get_by_label("Abel-Regular");
    window.get_by_label("248 glyphs · 8 × 16 pixels");
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_font_file_that_cannot_be_read_is_named_in_the_panel() {
    let dir = tempfile::tempdir().unwrap();
    let mut window = font_panel(FontPicker {
        open: Some(dir.path().join("gone.asciifont")),
        ..FontPicker::default()
    });
    let document = describe(&window.state().editor.session.doc().font);
    window.get_by_label("Open font…").click();
    window.run();
    window.get_by_label_contains("gone.asciifont: ");
    assert!(
        window.query_by_label(&document).is_some(),
        "the preview stays"
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn changed_conversion_settings_apply_once_the_preview_is_updated() {
    let mut window = font_panel(FontPicker::default());
    window
        .state_mut()
        .panels
        .fonts
        .import("Abel".into(), abel());
    window.run();
    window.get_by_label("248 glyphs · 8 × 16 pixels");
    window.get_by_value("8 px").focus();
    window.run();
    window.key_press_modifiers(Modifiers::COMMAND, Key::A);
    send(&mut window, [Event::Text("9".into())]);
    window.key_press(Key::Enter);
    window.run();
    window.get_by_label("Update the preview to apply these settings.");
    assert!(
        window
            .get_by_label("Apply font")
            .accesskit_node()
            .is_disabled(),
        "the preview is of the old settings"
    );
    window.get_by_label("Update preview").click();
    window.run();
    window.get_by_label("248 glyphs · 9 × 16 pixels");
    assert!(
        window
            .query_by_label("Update the preview to apply these settings.")
            .is_none()
    );
    assert!(
        !window
            .get_by_label("Apply font")
            .accesskit_node()
            .is_disabled()
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_font_is_never_exported_over_a_project() {
    let dir = tempfile::tempdir().unwrap();
    let named_as_project = dir.path().join("art.asciitect");
    let mut window = font_panel(FontPicker {
        save: Some(named_as_project.clone()),
        ..FontPicker::default()
    });
    export_font(&mut window);
    window.get_by_label("Refusing to overwrite a project with a font.");
    assert!(!named_as_project.exists());
}

#[cfg(unix)]
#[test]
fn a_font_is_never_exported_over_the_open_project_under_another_name() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("art.asciitect");
    let mut window = window();
    window.state_mut().editor.save(&project).unwrap();
    let saved = std::fs::read_to_string(&project).unwrap();
    // Another name for the same file.
    let link = dir.path().join("art.asciifont");
    std::os::unix::fs::symlink(&project, &link).unwrap();
    window.state_mut().picker = Box::new(FontPicker {
        save: Some(link),
        ..FontPicker::default()
    });
    window.get_by_label("Fonts…").click();
    window.run();
    export_font(&mut window);
    window.get_by_label("Refusing to overwrite a project with a font.");
    assert_eq!(std::fs::read_to_string(&project).unwrap(), saved);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_font_named_like_the_open_project_is_refused_without_asking_to_replace_it() {
    let dir = tempfile::tempdir().unwrap();
    // The open project is called castle.asciifont: a font typed as "castle" gets the same name.
    let project = dir.path().join("castle.asciifont");
    let mut window = font_panel(FontPicker {
        save: Some(dir.path().join("castle")),
        ..FontPicker::default()
    });
    window.state_mut().editor.save(&project).unwrap();
    let saved = std::fs::read_to_string(&project).unwrap();
    export_font(&mut window);
    window.get_by_label("Refusing to overwrite a project with a font.");
    assert!(window.state().dialog.is_none(), "no question to answer");
    assert_eq!(std::fs::read_to_string(&project).unwrap(), saved);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_font_named_without_extension_asks_before_replacing() {
    let dir = tempfile::tempdir().unwrap();
    let existing = dir.path().join("mine.asciifont");
    std::fs::write(&existing, "mine").unwrap();
    let mut window = font_panel(FontPicker {
        save: Some(dir.path().join("mine")),
        ..FontPicker::default()
    });
    export_font(&mut window);
    window.get_by_label("Replace mine.asciifont?");
    assert_eq!(std::fs::read_to_string(&existing).unwrap(), "mine");
    window
        .get_by_role_and_label(eframe::egui::accesskit::Role::Button, "Replace")
        .click();
    window.run();
    let font = asciitect_io::read_font_file(&std::fs::read_to_string(&existing).unwrap()).unwrap();
    assert_eq!(font, window.state().editor.session.doc().font);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_font_export_that_cannot_be_written_names_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("missing").join("mine.asciifont");
    let mut window = font_panel(FontPicker {
        save: Some(target.clone()),
        ..FontPicker::default()
    });
    export_font(&mut window);
    window.get_by_label_contains(&format!("{}: ", target.display()));
    assert!(!target.exists());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_cancelled_font_export_writes_nothing_and_says_nothing() {
    let mut window = font_panel(FontPicker::default());
    export_font(&mut window);
    assert!(window.query_by_label_contains("asciifont: ").is_none());
    assert!(
        window
            .query_by_label("Refusing to overwrite a project with a font.")
            .is_none()
    );
    window.get_by_label("Apply font");
}

#[test]
fn a_new_glyph_cannot_take_a_character_the_font_has_and_cancel_adds_nothing() {
    let mut window = window();
    let count = window.state().editor.session.doc().font.glyphs().len();
    window.get_by_label("New glyph").click();
    window.run();
    window
        .get_by(|node| {
            node.role() == eframe::egui::accesskit::Role::TextInput
                && node.value().as_deref() == Some("")
        })
        .click();
    window.run();
    send(&mut window, [Event::Text("A".into())]);
    window.get_by_label("Use one unassigned, printable character.");
    assert!(
        window
            .get_by_label("Create glyph")
            .accesskit_node()
            .is_disabled()
    );
    live_button(&window, "Cancel").click();
    window.run();
    assert!(window.query_by_label("Create glyph").is_none(), "closed");
    assert_eq!(
        window.state().editor.session.doc().font.glyphs().len(),
        count
    );
}
