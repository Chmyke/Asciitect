//! The screens of the window, each with how to open it on a fresh window: the tests that look
//! at every screen (French fits, every button says what it does and its key) walk this list.

use asciitect_app::editor::Editor;
use asciitect_app::shortcuts::Action;
use asciitect_core::{Document, Reference};
use asciitect_text::{EffectText, LayerText, Phrase, ShortcutText, ToolText};
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key};
use egui_kittest::kittest::Queryable;

use super::Window;

/// A screen: its name, and how to open it on a fresh window.
pub type Screen = (&'static str, Box<dyn Fn(&mut Window)>);

fn press_label(window: &mut Window, label: &str) {
    window.get_by_label(label).click();
    window.run();
}

fn press_button(window: &mut Window, label: &str) {
    window.get_by_role_and_label(Role::Button, label).click();
    window.run();
}

/// A drawing with a reference picture, as the workshop converts it.
pub fn with_reference(window: &mut Window) {
    let doc = Document::new(16, 8, asciitect_io::default_font()).unwrap();
    let (width, height) = (16 * doc.font.cell_w(), 8 * doc.font.cell_h());
    let rgba = (0..width * height)
        .flat_map(|i| [(i % 251) as u8, 90, 160, 255])
        .collect();
    let picture = asciitect_io::picture_from_rgba(width, height, rgba).unwrap();
    let reference = Reference::fitted(picture, width, height);
    window.state_mut().editor = Editor::new(doc.with_reference(Some(reference)).unwrap());
    window.run();
}

fn tool(action: Action) -> Box<dyn Fn(&mut Window)> {
    Box::new(move |window: &mut Window| {
        window.state_mut().perform(action);
        window.run();
    })
}

/// Every screen the tests walk.
pub fn screens() -> Vec<Screen> {
    vec![
        ("start", Box::new(|_: &mut Window| {})),
        ("pencil", tool(Action::Pencil)),
        ("rectangle", tool(Action::Rect)),
        ("ellipse", tool(Action::Ellipse)),
        ("box", tool(Action::BoxTool)),
        ("fill", tool(Action::Fill)),
        ("gradient", tool(Action::Gradient)),
        ("select", tool(Action::Select)),
        ("wand", tool(Action::Wand)),
        ("text", tool(Action::Text)),
        ("big letters", tool(Action::BigLetters)),
        ("big pixels", tool(Action::BigPixels)),
        ("reference", tool(Action::ReferenceTool)),
        ("move layer", tool(Action::MoveLayerTool)),
        // The timeline open, as its Animate button or its key opens it.
        ("timeline", tool(Action::ToggleTimeline)),
        (
            "layer",
            Box::new(|window: &mut Window| {
                press_label(window, &LayerText::Section.show());
            }),
        ),
        (
            "effects",
            Box::new(|window: &mut Window| {
                press_label(window, &EffectText::EffectsTab { count: 0 }.show());
            }),
        ),
        (
            "filters",
            Box::new(|window: &mut Window| press_button(window, &EffectText::Filters.show())),
        ),
        (
            "fonts",
            Box::new(|window: &mut Window| press_button(window, &Action::Fonts.label())),
        ),
        (
            "reference panel",
            Box::new(|window: &mut Window| {
                with_reference(window);
                press_button(window, &ToolText::ReferenceImage.show());
            }),
        ),
        (
            "workshop",
            Box::new(|window: &mut Window| {
                with_reference(window);
                press_button(window, &ToolText::ReferenceImage.show());
                press_button(window, &ToolText::ConvertReference.show());
                assert!(
                    window.state().panels.workshop.is_open,
                    "the workshop is open"
                );
            }),
        ),
        ("help menu", tool(Action::Help)),
        ("shortcuts", tool(Action::Shortcuts)),
        // The page of the sheet that lists the gestures of the mouse.
        (
            "shortcuts, mouse page",
            Box::new(|window: &mut Window| {
                window.state_mut().perform(Action::Shortcuts);
                window.run();
                press_button(window, &ShortcutText::SheetMouse.show());
            }),
        ),
        // The glyph bubble with the line for a character the font does not have.
        (
            "glyph bubble, missing glyph",
            Box::new(|window: &mut Window| {
                window.key_press(Key::C);
                window.run();
                window.event(Event::Text("\u{6f22}".to_owned()));
                window.run();
            }),
        ),
        ("whats new", tool(Action::WhatsNew)),
        ("about", tool(Action::About)),
        ("settings", tool(Action::Settings)),
        ("new document", tool(Action::New)),
        ("export", tool(Action::Export)),
    ]
}
