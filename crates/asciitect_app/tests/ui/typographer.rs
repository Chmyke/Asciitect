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
    assert!(!font_panel_open(&window));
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
    window.get_by_label("Import…").click();
    window.run();
    assert_eq!(
        window.state().editor.session.committed_snapshot(),
        before,
        "opening shows the font on the drawing and keeps nothing"
    );
    assert_eq!(window.state().editor.session.doc().font.cell_w(), 2);
    font_apply(&window).click();
    window.run();
    assert_eq!(window.state().editor.session.doc().cels(), before.cels());
    assert_eq!(window.state().editor.session.doc().font.cell_w(), 2);
    assert_eq!(char_at(&window, 2, 2), Some('#'));
    window.get_by_label("Fonts…").click();
    window.run();
    export_font(&mut window);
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

/// Whether the drawing is shown with Abel as the importer converts it with `options`: its cells,
/// and its `A` pixel for pixel.
fn shows_abel_with(window: &Window, options: asciitect_io::ImportOptions) -> bool {
    let abel = asciitect_io::import_ttf(&abel(), options).unwrap();
    let font = &window.state().editor.session.doc().font;
    let a = |font: &asciitect_core::Font| {
        font.by_char('A')
            .and_then(|id| font.get(id))
            .map(|glyph| glyph.bits().to_vec())
    };
    (font.cell_w(), font.cell_h()) == (abel.cell_w(), abel.cell_h()) && a(font) == a(&abel)
}

/// Whether the drawing is shown with Abel as the importer converts it by default.
fn shows_abel(window: &Window) -> bool {
    shows_abel_with(window, asciitect_io::ImportOptions::default())
}

/// The font panel shows the font of the document, and it can be applied: not the converted one.
fn assert_shows_the_document_font(window: &Window, own: &asciitect_core::Font) {
    assert_eq!(&window.state().editor.session.doc().font, own);
    assert!(!shows_abel(window));
    assert!(!font_apply_greyed(window));
}

/// The font panel open on a window working `budget` units a frame, converting Abel.
fn converting(budget: u64) -> Window {
    let mut window = window();
    window.get_by_label("Fonts…").click();
    window.run();
    let fonts = &mut window.state_mut().panels.fonts;
    fonts.set_pilot(Pilot::InFrame { budget });
    fonts.import("Abel.ttf", abel());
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
        window.state_mut().panels.fonts.import("Abel.ttf", abel());
        window.step();
        assert_eq!(
            window.query_by_value("Converting…").is_some(),
            seen_working,
            "{budget}"
        );
        window.run_steps(frames);
        assert!(window.query_by_value("Converting…").is_none(), "{budget}");
        assert!(shows_abel(&window), "{budget}");
        assert!(
            !font_apply_greyed(&window),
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
        window.state_mut().panels.fonts.import("Abel.ttf", abel());
        let mut frames = 1;
        window.step();
        while font_apply_greyed(&window) {
            frames += 1;
            assert!(frames < 2000, "the conversion did not finish");
            window.step();
        }
        runs.push((frames, shows_abel(&window)));
    }
    assert!(runs.iter().all(|run| run.1), "{runs:?}");
    assert_eq!(runs[1].0, runs[2].0, "the same budget, the same frames");
    assert!(runs[0].0 > runs[1].0 && runs[1].0 > runs[3].0, "{runs:?}");
}

#[test]
fn in_frames_closing_the_font_panel_in_the_middle_of_a_conversion_stops_it() {
    let mut window = window();
    let own = window.state().editor.session.doc().font.clone();
    window.get_by_label("Fonts…").click();
    window.run();
    window
        .state_mut()
        .panels
        .fonts
        .set_pilot(Pilot::InFrame { budget: 1 });
    window.state_mut().panels.fonts.import("Abel.ttf", abel());
    window.run_steps(3);
    assert!(window.query_by_value("Converting…").is_some());
    live_button(&window, "Cancel").click();
    // `run` fails if the window still asks for frames after 60 of them.
    window.run();
    assert!(!font_panel_open(&window));
    window.get_by_label("Fonts…").click();
    window.run();
    assert!(window.query_by_value("Converting…").is_none());
    assert_shows_the_document_font(&window, &own);
}

#[test]
fn a_conversion_in_a_worker_shows_its_font_when_it_is_done() {
    let mut window = window();
    window.get_by_label("Fonts…").click();
    window.run();
    window.state_mut().panels.fonts.import("Abel.ttf", abel());
    settle_after(&mut window, "the conversion", |window| {
        window.query_by_value("Converting…").is_none()
    });
    assert!(shows_abel(&window));
    assert!(
        !font_apply_greyed(&window),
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
    font_apply(&window).click();
    window.run();
    assert!(!font_panel_open(&window), "the panel closed");
    let font = &window.state().editor.session.doc().font;
    assert_eq!((font.cell_w(), font.cell_h()), (12, 24));
}

/// The panel lies over the right column: the whole drawing is shown left of it, inside the canvas,
/// and stays there as the fonts tried change the size of its cells.
#[test]
fn the_whole_drawing_is_shown_left_of_the_font_panel() {
    let mut window = window_at(vec2(880.0, 560.0));
    window.get_by_label("Fonts…").click();
    window.run();
    let (cols, rows) = {
        let doc = window.state().editor.session.doc();
        (doc.cols() as i32, doc.rows() as i32)
    };
    let place = window
        .state()
        .panels
        .fonts
        .place()
        .expect("the window lays the panel");
    assert_eq!(window.state().editor.overlay_left, Some(place.left()));
    assert_eq!(window.state().editor.overlay_right, None);
    for font in ["Font8x8", "Spleen 12×24", "Fixed 5×8"] {
        window.get_by_role_and_label(Role::Button, font).click();
        window.run();
        let canvas = window.get_by_label("Canvas").rect();
        let drawing = cell_rect(&window, 0, 0).union(cell_rect(&window, cols - 1, rows - 1));
        assert!(
            drawing.right() <= place.left(),
            "{font}: {drawing:?} under the panel starting at {}",
            place.left()
        );
        assert!(
            canvas.contains_rect(drawing),
            "{font}: {drawing:?} out of {canvas:?}"
        );
    }
}

/// While the panel is open, the column under it shows nothing: a click where its buttons were
/// reaches none of them. A button of the panel may lie there: its file dialog is cancelled.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn nothing_of_the_typographer_column_can_be_clicked_under_the_panel() {
    let mut window = window();
    window.state_mut().picker = Box::new(FontPicker::default());
    let duplicate = window.get_by_label("Duplicate glyph").rect().center();
    let animation = window.get_by_label("Animation").rect().center();
    let glyphs = window.state().editor.session.drawing_font().glyphs().len();
    window.get_by_label("Fonts…").click();
    window.run();
    for gone in [
        "Duplicate glyph",
        "Animation",
        "Typographer",
        "Fonts…",
        "Glyph pixels",
    ] {
        assert!(
            window.query_by_label(gone).is_none(),
            "{gone} under the panel"
        );
    }
    for pos in [duplicate, animation] {
        let place = window.state().panels.fonts.place();
        assert!(place.is_some_and(|place| place.contains(pos)));
        send(
            &mut window,
            [
                Event::PointerMoved(pos),
                button(pos, eframe::egui::PointerButton::Primary, true),
                button(pos, eframe::egui::PointerButton::Primary, false),
            ],
        );
    }
    assert!(font_panel_open(&window));
    assert_eq!(
        window.state().editor.session.drawing_font().glyphs().len(),
        glyphs
    );
    assert!(!window.state().panels.animation.active_tab);
}

#[test]
fn closing_the_font_panel_while_a_worker_converts_leaves_the_window_idle() {
    let mut window = window();
    let own = window.state().editor.session.doc().font.clone();
    window.get_by_label("Fonts…").click();
    window.run();
    window.state_mut().panels.fonts.import("Abel.ttf", abel());
    window.step();
    // Escape, not a click on Cancel: the worker may end in any frame, and the font it brings
    // moves Cancel away from where a click was aimed.
    window.key_press(Key::Escape);
    // `run` fails if the window still asks for frames after 60 of them.
    window.run();
    assert!(!font_panel_open(&window));
    std::thread::sleep(std::time::Duration::from_millis(100));
    window.run_steps(3);
    window.get_by_label("Fonts…").click();
    window.run();
    assert!(window.query_by_value("Converting…").is_none());
    assert_shows_the_document_font(&window, &own);
}

#[test]
fn in_frames_choosing_a_built_in_font_in_the_middle_of_a_conversion_drops_the_conversion() {
    // How many frames the conversion takes at this pace, left alone.
    let mut alone = converting(1);
    alone.step();
    let mut needed = 1;
    while font_apply_greyed(&alone) {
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
    assert!(window.query_by_value("Converting…").is_some());
    // A built-in font of other cells than Abel's.
    let builtin = &asciitect_io::builtin_fonts()[0];
    assert_ne!((builtin.font.cell_w(), builtin.font.cell_h()), (8, 16));
    window
        .get_by_role_and_label(Role::Button, builtin.name)
        .click();
    // Far more frames than the conversion needed, had it been kept.
    window.run_steps(needed + 20);
    assert!(window.query_by_value("Converting…").is_none());
    let font = &window.state().editor.session.doc().font;
    assert_eq!(
        (font.cell_w(), font.cell_h()),
        (builtin.font.cell_w(), builtin.font.cell_h()),
        "the built-in font is still the one shown"
    );
    assert!(!shows_abel(&window));
    assert!(!font_apply_greyed(&window));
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
    export_row(window, "Document font");
}

/// Asks the font panel to export the font of the row called `name`, from its menu.
#[cfg(not(target_arch = "wasm32"))]
fn export_row(window: &mut Window, name: &str) {
    font_row_menu(window, name);
    menu_entry(window, "Export .asciifont…");
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn export_from_a_kept_row_writes_that_font_not_the_drawings() {
    let data = tempfile::tempdir().unwrap();
    let library = data.path().join("fonts");
    std::fs::create_dir_all(&library).unwrap();
    let mut tiny = asciitect_core::Font::new(2, 2).unwrap();
    tiny.insert(asciitect_core::GlyphId(900), Some('#'), vec![true; 4])
        .unwrap();
    std::fs::write(
        library.join("Tiny.asciifont"),
        asciitect_io::write_font_file(&tiny),
    )
    .unwrap();
    let exported = data.path().join("out.asciifont");
    let mut window = font_panel_on_folder(
        &library,
        FontPicker {
            save: Some(exported.clone()),
            ..FontPicker::default()
        },
    );
    export_row(&mut window, "Tiny");
    assert_eq!(font_in(&exported), tiny);
    assert_ne!(font_in(&exported), window.state().editor.session.doc().font);
    assert!(font_panel_open(&window));
}

/// A font only tried on the drawing has not been kept: "Document font" writes the drawing's own.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn export_from_document_font_writes_the_drawings_own_font_even_while_another_is_tried() {
    let dir = tempfile::tempdir().unwrap();
    let exported = dir.path().join("out.asciifont");
    let mut window = font_panel(FontPicker {
        save: Some(exported.clone()),
        ..FontPicker::default()
    });
    let own = window.state().editor.session.doc().font.clone();
    window
        .get_by_role_and_label(Role::Button, "Spleen 12×24")
        .click();
    window.run();
    assert_eq!(window.state().editor.session.doc().font.cell_h(), 24);
    export_font(&mut window);
    assert_eq!(font_in(&exported), own);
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
    window.get_by_label("Import…").click();
    window.run();
    assert!(shows_abel(&window));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_font_file_that_cannot_be_read_is_named_in_the_panel() {
    let dir = tempfile::tempdir().unwrap();
    let mut window = font_panel(FontPicker {
        open: Some(dir.path().join("gone.asciifont")),
        ..FontPicker::default()
    });
    let document = window.state().editor.session.doc().font.clone();
    window.get_by_label("Import…").click();
    window.run();
    window.get_by_label_contains("gone.asciifont: ");
    assert_eq!(
        window.state().editor.session.doc().font,
        document,
        "the preview stays"
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn changed_conversion_settings_apply_by_themselves_half_a_second_later() {
    let mut window = font_panel(FontPicker::default());
    window.state_mut().panels.fonts.import("Abel.ttf", abel());
    window.run();
    assert!(shows_abel(&window));
    window.get_by_value("8 px").focus();
    window.run();
    window.key_press_modifiers(Modifiers::COMMAND, Key::A);
    send(&mut window, [Event::Text("9".into())]);
    window.key_press(Key::Enter);
    window.run();
    assert!(
        font_apply_greyed(&window),
        "the preview is of the old settings"
    );
    assert!(shows_abel(&window));
    // Half a second at the frames of a screen, and a little more.
    window.run_steps(40);
    window.run();
    let nine = asciitect_io::ImportOptions {
        cell_w: 9,
        ..asciitect_io::ImportOptions::default()
    };
    assert!(shows_abel_with(&window, nine));
    assert!(!font_apply_greyed(&window));
}

/// The test font of the import tests, copied in `dir` as "Abel.ttf".
#[cfg(not(target_arch = "wasm32"))]
fn abel_file(dir: &std::path::Path) -> std::path::PathBuf {
    let path = dir.join("Abel.ttf");
    std::fs::write(&path, abel()).unwrap();
    path
}

/// The font panel open on a window that keeps its fonts in `library` and whose file dialogs
/// answer with `picker`; conversions finish within a frame.
#[cfg(not(target_arch = "wasm32"))]
fn font_panel_on_folder(library: &std::path::Path, picker: FontPicker) -> Window {
    let mut window = window_with_font_folder(library);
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

/// Whether the row called `name` is the one shown on the drawing.
fn row_shown(window: &Window, name: &str) -> bool {
    window
        .get_by_role_and_label(Role::Button, name)
        .accesskit_node()
        .toggled()
        == Some(eframe::egui::accesskit::Toggled::True)
}

/// The names of the files of `dir`, sorted; none for a folder not made.
#[cfg(not(target_arch = "wasm32"))]
fn files_in(dir: &std::path::Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

#[cfg(not(target_arch = "wasm32"))]
fn font_in(path: &std::path::Path) -> asciitect_core::Font {
    asciitect_io::read_font_file(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn an_imported_outline_font_lands_in_yours_named_after_its_file() {
    let data = tempfile::tempdir().unwrap();
    let library = data.path().join("fonts");
    let mut window = font_panel_on_folder(
        &library,
        FontPicker {
            open: Some(abel_file(data.path())),
            ..FontPicker::default()
        },
    );
    window.get_by_label("Import…").click();
    window.run();
    assert!(row_shown(&window, "Abel"), "its row is the one shown");
    assert!(shows_abel(&window));
    assert_eq!(files_in(&library), ["Abel.asciifont"]);
    assert_eq!(
        font_in(&library.join("Abel.asciifont")),
        asciitect_io::import_ttf(&abel(), asciitect_io::ImportOptions::default()).unwrap()
    );
    window.get_by_label("From Abel.ttf");
    window.get_by_value("8 px");
    assert!(window.query_all_by_label("Ink").next().is_some());
    assert!(!font_apply_greyed(&window));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn an_imported_asciifont_lands_in_yours_too() {
    let data = tempfile::tempdir().unwrap();
    let library = data.path().join("fonts");
    let mut font = asciitect_core::Font::new(2, 2).unwrap();
    font.insert(
        asciitect_core::GlyphId(900),
        Some('#'),
        vec![true, false, false, true],
    )
    .unwrap();
    let source = data.path().join("Tiny dots.asciifont");
    std::fs::write(&source, asciitect_io::write_font_file(&font)).unwrap();
    let mut window = font_panel_on_folder(
        &library,
        FontPicker {
            open: Some(source),
            ..FontPicker::default()
        },
    );
    window.get_by_label("Import…").click();
    window.run();
    assert!(row_shown(&window, "Tiny dots"));
    assert_eq!(window.state().editor.session.doc().font.cell_w(), 2);
    assert_eq!(files_in(&library), ["Tiny dots.asciifont"]);
    assert_eq!(font_in(&library.join("Tiny dots.asciifont")), font);
    assert!(
        window.query_by_label_contains("From ").is_none(),
        "a bitmap font has no settings"
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn while_it_converts_its_row_waits_at_the_top_of_yours_and_apply_is_greyed() {
    let data = tempfile::tempdir().unwrap();
    let library = data.path().join("fonts");
    std::fs::create_dir_all(&library).unwrap();
    // A name that sorts before Abel's: the row waits above it all the same.
    let mut aardvark = asciitect_core::Font::new(2, 2).unwrap();
    aardvark
        .insert(asciitect_core::GlyphId(900), Some('#'), vec![true; 4])
        .unwrap();
    std::fs::write(
        library.join("Aardvark.asciifont"),
        asciitect_io::write_font_file(&aardvark),
    )
    .unwrap();
    let mut window = font_panel_on_folder(&library, FontPicker::default());
    let own = window.state().editor.session.doc().font.clone();
    let fonts = &mut window.state_mut().panels.fonts;
    fonts.set_pilot(Pilot::InFrame { budget: 1 });
    fonts.import("Abel.ttf", abel());
    window.run_steps(3);
    let top = |window: &Window, name: &str| window.get_by_label(name).rect().top();
    let row = window.get_by_role_and_label(Role::Button, "Abel");
    assert_eq!(row.accesskit_node().value(), Some("Converting…".to_owned()));
    assert!(row_shown(&window, "Abel"));
    assert!(top(&window, "Yours") < top(&window, "Abel"));
    assert!(top(&window, "Abel") < top(&window, "Aardvark"));
    assert!(font_apply_greyed(&window));
    assert_eq!(
        window.state().editor.session.doc().font,
        own,
        "the drawing keeps the font it had"
    );
    assert_eq!(files_in(&library), ["Aardvark.asciifont"]);
    for _ in 0..5000 {
        if !font_apply_greyed(&window) {
            break;
        }
        window.step();
    }
    window.run();
    assert!(!font_apply_greyed(&window));
    assert!(
        top(&window, "Aardvark") < top(&window, "Abel"),
        "sorted once kept"
    );
    assert_eq!(files_in(&library), ["Aardvark.asciifont", "Abel.asciifont"]);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn cancel_during_an_import_writes_nothing_and_leaves_the_window_idle() {
    let data = tempfile::tempdir().unwrap();
    let library = data.path().join("fonts");
    let mut window = font_panel_on_folder(&library, FontPicker::default());
    let own = window.state().editor.session.doc().font.clone();
    let fonts = &mut window.state_mut().panels.fonts;
    fonts.set_pilot(Pilot::InFrame { budget: 1 });
    fonts.import("Abel.ttf", abel());
    window.run_steps(3);
    assert!(window.query_by_value("Converting…").is_some());
    live_button(&window, "Cancel").click();
    // `run` fails if the window still asks for frames after 60 of them.
    window.run();
    assert!(!font_panel_open(&window));
    window.run_steps(100);
    assert!(files_in(&library).is_empty(), "{:?}", files_in(&library));
    window.get_by_label("Fonts…").click();
    window.run();
    assert!(window.query_by_label("Abel").is_none());
    assert_shows_the_document_font(&window, &own);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_folder_that_cannot_be_written_keeps_the_font_shown_and_says_why() {
    let data = tempfile::tempdir().unwrap();
    // A file where the folder of fonts should be.
    let library = data.path().join("fonts");
    std::fs::write(&library, "not a folder").unwrap();
    let mut window = font_panel_on_folder(
        &library,
        FontPicker {
            open: Some(abel_file(data.path())),
            ..FontPicker::default()
        },
    );
    window.get_by_label("Import…").click();
    window.run();
    assert!(row_shown(&window, "Abel"));
    assert!(shows_abel(&window));
    let why = format!("{}: ", library.display());
    window.get_by_label_contains(&why);
    assert_eq!(std::fs::read_to_string(&library).unwrap(), "not a folder");
    // Tweaked, it stays unsaved, and the message still says why.
    window.get_by_value("8 px").focus();
    window.run();
    window.key_press_modifiers(Modifiers::COMMAND, Key::A);
    send(&mut window, [Event::Text("9".into())]);
    window.key_press(Key::Enter);
    window.run_steps(40);
    window.run();
    let nine = asciitect_io::ImportOptions {
        cell_w: 9,
        ..asciitect_io::ImportOptions::default()
    };
    assert!(shows_abel_with(&window, nine));
    window.get_by_label_contains(&why);
    font_apply(&window).click();
    window.run();
    assert!(!font_panel_open(&window));
    assert!(shows_abel_with(&window, nine), "applied");
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn apply_keeps_the_imported_font_in_one_undo_step_and_cancel_keeps_it_in_yours() {
    let data = tempfile::tempdir().unwrap();
    let library = data.path().join("fonts");
    let mut window = font_panel_on_folder(
        &library,
        FontPicker {
            open: Some(abel_file(data.path())),
            ..FontPicker::default()
        },
    );
    let original = window.state().editor.session.doc().clone();
    window.get_by_label("Import…").click();
    window.run();
    font_apply(&window).click();
    window.run();
    assert!(!font_panel_open(&window));
    assert!(shows_abel(&window));
    window.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    window.run();
    assert_eq!(window.state().editor.session.doc(), &original);
    // Imported again and cancelled: the drawing has its font back, the font stays kept.
    window.get_by_label("Fonts…").click();
    window.run();
    window
        .state_mut()
        .panels
        .fonts
        .set_pilot(Pilot::InFrame { budget: u64::MAX });
    window.get_by_label("Import…").click();
    window.run();
    assert!(row_shown(&window, "Abel 2"));
    live_button(&window, "Cancel").click();
    window.run();
    assert_eq!(window.state().editor.session.doc(), &original);
    assert_eq!(files_in(&library), ["Abel 2.asciifont", "Abel.asciifont"]);
    window.get_by_label("Fonts…").click();
    window.run();
    window.get_by_role_and_label(Role::Button, "Abel");
    window.get_by_role_and_label(Role::Button, "Abel 2");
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
    font_apply(&window);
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
