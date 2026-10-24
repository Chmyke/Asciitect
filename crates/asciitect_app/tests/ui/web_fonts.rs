//! Fonts in a page: bitmap fonts and outline fonts come through one browser chooser, the
//! document's font leaves as a download, and there is no library of fonts kept on the computer.

use std::rc::Rc;

use crate::common::fake_browser::FakeBrowser;
use crate::common::*;
use asciitect_app::App;
use asciitect_app::browser::{Arrival, FileKind, MAX_FILE_BYTES};
use asciitect_app::dialogs::Dialog;
use asciitect_app::editor::Editor;
use asciitect_app::work::{FRAME_BUDGET, Pilot};
use asciitect_core::{Font, GlyphId};
use asciitect_io::{ImportOptions, MAX_IMPORT_BYTES, import_ttf, read_font_file, write_font_file};
use eframe::egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};

fn abel() -> Vec<u8> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../asciitect_io/assets/Abel-Regular.ttf");
    std::fs::read(path).unwrap()
}

/// A small bitmap font with a glyph the default font does not have.
fn tiny() -> Font {
    let mut font = Font::new(2, 2).unwrap();
    font.insert(GlyphId(900), Some('#'), vec![true, false, false, true])
        .unwrap();
    font
}

/// A page with its font panel open.
fn with_panel() -> (Window, Rc<FakeBrowser>) {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    window.get_by_label("Fonts…").click();
    window.run();
    // The conversions advance by frames, as they do in a page.
    window.state_mut().panels.fonts.set_pilot(Pilot::InFrame {
        budget: FRAME_BUDGET,
    });
    (window, browser)
}

fn press(window: &mut Window, label: &str) {
    live_button(window, label).click();
    window.run();
}

/// The text under "Yours" while it holds no font.
const NONE_YET: &str = "None yet. Import a font to keep it here.";

/// Whether the drawing is shown with `font`: its cells, and each of its characters pixel for
/// pixel.
fn shows(window: &Window, font: &Font) -> bool {
    let shown = &window.state().editor.session.doc().font;
    (shown.cell_w(), shown.cell_h()) == (font.cell_w(), font.cell_h())
        && font.glyphs().iter().all(|glyph| {
            glyph.ch().is_none_or(|ch| {
                shown
                    .by_char(ch)
                    .and_then(|id| shown.get(id))
                    .is_some_and(|mine| mine.bits() == glyph.bits())
            })
        })
}

#[test]
fn the_panel_in_a_page_has_one_button_to_open_any_font_and_no_library() {
    let (window, _browser) = with_panel();
    window.get_by_label("Built-in");
    window.get_by_label("Import…");
    // "Yours" is there, and lists nothing kept on the computer.
    window.get_by_label("Yours");
    window.get_by_label(NONE_YET);
    for gone in [
        "Your fonts",
        "Save document font",
        "Add to library",
        "Open font…",
        "Open .asciifont…",
        "Import TTF / OTF…",
    ] {
        assert!(window.query_by_label(gone).is_none(), "{gone}");
    }
}

#[test]
fn the_panel_in_a_page_lists_the_same_built_in_fonts_as_the_desktop() {
    let (window, _browser) = with_panel();
    let fonts = asciitect_io::builtin_fonts();
    assert_eq!(fonts.len(), 10);
    for entry in fonts {
        window.get_by_role_and_label(Role::Button, entry.name);
    }
}

#[test]
fn open_font_asks_the_browser_and_previews_the_bitmap_font_that_arrives() {
    let (mut window, browser) = with_panel();
    press(&mut window, "Import…");
    assert_eq!(*browser.requests.borrow(), [FileKind::Font]);
    let before = window.state().editor.session.doc().clone();
    browser.deliver_file("tiny.asciifont", write_font_file(&tiny()));
    window.run();
    assert!(shows(&window, &tiny()));
    assert_eq!(
        window.state().editor.session.committed_snapshot(),
        before,
        "shown on the drawing, nothing kept"
    );
    assert_eq!(window.state().editor.session.doc().font.cell_w(), 2);
    press(&mut window, "Apply");
    assert_eq!(window.state().editor.session.doc().font.cell_w(), 2);
    assert_eq!(char_at(&window, 0, 0), None);
    assert!(
        window
            .state()
            .editor
            .session
            .doc()
            .font
            .by_char('#')
            .is_some()
    );
}

#[test]
fn a_file_that_is_not_a_font_keeps_the_preview_and_says_what_the_desktop_says() {
    let (mut window, browser) = with_panel();
    press(&mut window, "Import…");
    browser.deliver_file("junk.asciifont", &b"not a font"[..]);
    window.run();
    let desktop = read_font_file("not a font").unwrap_err().to_string();
    window.get_by_label(&desktop);
    assert_eq!(
        window
            .get_by_role_and_label(Role::Button, "Document font")
            .accesskit_node()
            .toggled(),
        Some(eframe::egui::accesskit::Toggled::True)
    );
    assert!(
        !font_apply_greyed(&window),
        "the document font is still previewed"
    );
    assert!(
        !matches!(window.state().dialog, Some(Dialog::Error(_))),
        "the message is the panel's"
    );
}

#[test]
fn open_font_converts_the_outline_font_that_arrives_and_applies_it() {
    let (mut window, browser) = with_panel();
    press(&mut window, "Import…");
    assert_eq!(*browser.requests.borrow(), [FileKind::Font]);
    browser.deliver_file("Abel-Regular.ttf", abel());
    window.run();
    // Converted between frames; the font is the importer's, byte for byte, with the panel's
    // settings.
    for _ in 0..2000 {
        if window.query_by_value("Converting…").is_none() {
            break;
        }
        window.step();
    }
    window.run();
    assert!(window.query_by_value("Converting…").is_none());
    let expected = import_ttf(&abel(), ImportOptions::default()).unwrap();
    assert!(shows(&window, &expected));
    assert!(!font_apply_greyed(&window));
    press(&mut window, "Apply");
    // The characters the importer made are now the document's, pixel for pixel.
    let font = &window.state().editor.session.doc().font;
    assert_eq!((font.cell_w(), font.cell_h()), (8, 16));
    for ch in "ABCabc09#@".chars() {
        let imported = expected.get(expected.by_char(ch).unwrap()).unwrap();
        let applied = font.get(font.by_char(ch).unwrap()).unwrap();
        assert!(applied.bits() == imported.bits(), "{ch}");
    }
}

#[test]
fn export_asciifont_downloads_the_document_font_under_the_name_of_the_drawing() {
    let browser = FakeBrowser::new();
    let mut app = App::new().with_browser(browser.clone());
    app.editor = Editor::blank(16, 8).unwrap();
    app.editor.mark_saved_as("castle");
    let mut window = window_of(app);
    window.get_by_label("Fonts…").click();
    window.run();
    export_row(&mut window, "Document font");
    let font = window.state().editor.session.doc().font.clone();
    let downloads = browser.downloads.borrow();
    assert_eq!(downloads.len(), 1);
    assert_eq!(downloads[0].0, "castle.asciifont");
    assert_eq!(downloads[0].1, write_font_file(&font).into_bytes());
    assert_eq!(
        read_font_file(std::str::from_utf8(&downloads[0].1).unwrap()).unwrap(),
        font
    );
}

/// A font only tried on the drawing has not been kept: what leaves is the drawing's own.
#[test]
fn export_from_document_font_downloads_the_drawings_own_font_even_while_another_is_tried() {
    let browser = FakeBrowser::new();
    let mut app = App::new().with_browser(browser.clone());
    app.editor = Editor::blank(16, 8).unwrap();
    let own = app.editor.session.doc().font.clone();
    let mut window = window_of(app);
    window.get_by_label("Fonts…").click();
    window.run();
    window
        .get_by_role_and_label(Role::Button, "Spleen 12×24")
        .click();
    window.run();
    assert_eq!(window.state().editor.session.doc().font.cell_h(), 24);
    export_row(&mut window, "Document font");
    let downloads = browser.downloads.borrow();
    assert_eq!(downloads.len(), 1);
    assert_eq!(downloads[0].1, write_font_file(&own).into_bytes());
}

#[test]
fn an_outline_font_too_big_for_the_importer_is_refused_by_name_and_the_preview_stays() {
    let (mut window, browser) = with_panel();
    press(&mut window, "Import…");
    browser.deliver_file("tiny.asciifont", write_font_file(&tiny()));
    window.run();
    assert!(shows(&window, &tiny()));
    press(&mut window, "Import…");
    // The desktop refuses an outline font at the importer's 16 MiB, with its own words.
    browser.deliver(Arrival::TooLarge {
        name: "huge.ttf".into(),
        size: MAX_IMPORT_BYTES as u64 + 1,
    });
    window.run();
    window.get_by_label("huge.ttf: Font file exceeds the 16 MiB limit.");
    assert!(shows(&window, &tiny()), "the font shown stays");
    assert!(
        !font_apply_greyed(&window),
        "the font shown can still be applied"
    );
    assert!(window.state().dialog.is_none());
}

#[test]
fn a_bitmap_font_too_big_or_unreadable_is_reported_in_the_panel_by_name() {
    let (mut window, browser) = with_panel();
    press(&mut window, "Import…");
    browser.deliver(Arrival::TooLarge {
        name: "big.asciifont".into(),
        size: MAX_FILE_BYTES + 1,
    });
    window.run();
    window.get_by_label("big.asciifont: Font file exceeds the 64 MiB limit.");
    press(&mut window, "Import…");
    browser.deliver(Arrival::Unreadable {
        name: "gone.asciifont".into(),
        reason: "the file could not be read".into(),
    });
    window.run();
    window.get_by_label("gone.asciifont: the file could not be read");
    assert!(window.state().dialog.is_none());
}

#[test]
fn a_new_drawing_keeps_the_page_panel_without_a_library() {
    let (mut window, _browser) = with_panel();
    press(&mut window, "Cancel");
    window
        .state_mut()
        .perform(asciitect_app::shortcuts::Action::New);
    window.run();
    press(&mut window, "Create");
    window.get_by_label("Fonts…").click();
    window.run();
    window.get_by_label(NONE_YET);
    font_row_menu(&mut window, "Document font");
    assert!(query_menu_entry(&window, "Export .asciifont…").is_some());
}

#[test]
fn a_large_asciifont_is_read_a_slice_a_frame_and_then_previewed() {
    let (mut window, browser) = with_panel();
    window
        .state_mut()
        .panels
        .fonts
        .set_pilot(asciitect_app::work::Pilot::InFrame { budget: 1 });
    let mut font = asciitect_core::Font::new(16, 16).unwrap();
    for n in 0..6000u32 {
        let bits = (0..256).map(|bit| (bit * 7 + n) % 5 == 0).collect();
        font.push(char::from_u32(0x4E00 + n), bits).unwrap();
    }
    press(&mut window, "Import…");
    browser.deliver_file("large.asciifont", write_font_file(&font));
    window.step();
    window.step();
    window.get_by_value("Converting…");
    // One font at a time: the button waits for the reading to end.
    assert!(
        window
            .get_by_role_and_label(Role::Button, "Import…")
            .accesskit_node()
            .is_disabled()
    );
    for _ in 0..100 {
        window.step();
    }
    assert!(window.query_by_value("Converting…").is_none());
    assert!(shows(&window, &font));
}

#[test]
fn an_imported_font_is_listed_in_yours_for_the_page_and_nothing_is_kept() {
    let (mut window, browser) = with_panel();
    let shown = |window: &Window, name: &str| {
        window
            .get_by_role_and_label(Role::Button, name)
            .accesskit_node()
            .toggled()
            == Some(eframe::egui::accesskit::Toggled::True)
    };
    for _ in 0..2 {
        press(&mut window, "Import…");
        browser.deliver_file("Tiny dots.asciifont", write_font_file(&tiny()));
        window.run();
    }
    assert!(
        shown(&window, "Tiny dots 2"),
        "the second takes the next free name"
    );
    assert!(window.query_by_label(NONE_YET).is_none());
    assert!(shows(&window, &tiny()));
    // Listed while the page is open, the panel closed and opened again.
    press(&mut window, "Cancel");
    window.get_by_label("Fonts…").click();
    window.run();
    for name in ["Tiny dots", "Tiny dots 2"] {
        window.get_by_role_and_label(Role::Button, name);
    }
    assert!(shown(&window, "Document font"));
    assert!(
        browser.downloads.borrow().is_empty(),
        "nothing leaves the page"
    );
}

/// Asks the font panel to export the font of the row called `name`, from its menu.
fn export_row(window: &mut Window, name: &str) {
    font_row_menu(window, name);
    menu_entry(window, "Export .asciifont…");
}

/// A page with "Tiny dots" imported in its font panel, shown.
fn with_tiny_dots() -> (Window, Rc<FakeBrowser>) {
    let (mut window, browser) = with_panel();
    press(&mut window, "Import…");
    browser.deliver_file("Tiny dots.asciifont", write_font_file(&tiny()));
    window.run();
    (window, browser)
}

#[test]
fn a_font_of_yours_in_a_page_is_exported_or_removed_and_the_document_font_only_exported() {
    let (mut window, browser) = with_tiny_dots();
    font_row_menu(&mut window, "Tiny dots");
    for entry in ["Export .asciifont…", "Remove from list"] {
        assert!(query_menu_entry(&window, entry).is_some(), "{entry}");
    }
    for entry in ["Rename", "Delete"] {
        assert!(query_menu_entry(&window, entry).is_none(), "{entry}");
    }
    menu_entry(&mut window, "Export .asciifont…");
    {
        let downloads = browser.downloads.borrow();
        assert_eq!(downloads.len(), 1);
        assert_eq!(downloads[0].0, "Tiny dots.asciifont");
        assert_eq!(downloads[0].1, write_font_file(&tiny()).into_bytes());
    }
    font_row_menu(&mut window, "Document font");
    assert!(query_menu_entry(&window, "Export .asciifont…").is_some());
    assert!(query_menu_entry(&window, "Keep in my fonts").is_none());
}

#[test]
fn remove_from_list_drops_the_row_for_the_page() {
    let (mut window, browser) = with_panel();
    let own = window.state().editor.session.doc().font.clone();
    press(&mut window, "Import…");
    browser.deliver_file("Tiny dots.asciifont", write_font_file(&tiny()));
    window.run();
    assert!(shows(&window, &tiny()));
    font_row_menu(&mut window, "Tiny dots");
    menu_entry(&mut window, "Remove from list");
    assert!(window.query_by_label("Tiny dots").is_none());
    window.get_by_label(NONE_YET);
    // It was shown: the drawing has its own font back.
    assert_eq!(window.state().editor.session.doc().font, own);
    press(&mut window, "Cancel");
    window.get_by_label("Fonts…").click();
    window.run();
    assert!(window.query_by_label("Tiny dots").is_none(), "for the page");
}
