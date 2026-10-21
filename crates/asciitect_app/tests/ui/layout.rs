use crate::common::*;
use asciitect_app::App;
use asciitect_app::colors::swatch_name;
use asciitect_app::editor::Editor;
use asciitect_app::layout::{MIN_CANVAS_WIDTH, MIN_WINDOW};
use asciitect_app::shortcuts::Action;
use asciitect_core::ColorId;
use eframe::egui::accesskit::Role;
use eframe::egui::vec2;
use egui_kittest::kittest::Queryable;

const TOOLS: [Action; 8] = [
    Action::Pencil,
    Action::Eraser,
    Action::Line,
    Action::Rect,
    Action::Fill,
    Action::Picker,
    Action::Select,
    Action::Text,
];

#[test]
fn the_panels_run_tools_colors_canvas_glyphs_from_left_to_right() {
    let window = window();
    let tools = TOOLS.map(|tool| {
        window
            .get_by_role_and_label(Role::Button, tool.label())
            .rect()
    });
    for pair in tools.windows(2) {
        assert!(
            (pair[0].center().x - pair[1].center().x).abs() < 0.5,
            "the tools make one column"
        );
        assert!(pair[0].bottom() <= pair[1].top());
    }
    let swatch = window.get_by_label(&swatch_name(ColorId(0))).rect();
    let canvas = window.get_by_label("Canvas").rect();
    let glyph = window.get_by_label("Glyph A").rect();
    assert!(tools[0].right() <= swatch.left());
    assert!(swatch.right() <= canvas.left());
    assert!(canvas.right() <= glyph.left());
    assert!(glyph.width() >= 24.0 && glyph.height() >= 24.0);
}

#[test]
fn no_line_of_help_sits_between_the_tool_bar_and_the_canvas() {
    let mut window = window();
    for tool in TOOLS {
        window.state_mut().perform(tool);
        window.run();
        // The tallest buttons of the strip are the four turns, 32 points high.
        let turn = window
            .get_by_role_and_label(Role::Button, Action::FlipHorizontal.label())
            .rect();
        let canvas = window.get_by_label("Canvas").rect();
        assert!(
            canvas.top() - turn.bottom() < turn.height(),
            "{tool:?}: {} px between the bar and the canvas",
            canvas.top() - turn.bottom()
        );
    }
}

#[test]
fn the_smallest_window_keeps_a_usable_canvas() {
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    let window = window_sized(app, vec2(MIN_WINDOW[0], MIN_WINDOW[1]));
    let canvas = window.get_by_label("Canvas").rect();
    assert!(canvas.width() >= MIN_CANVAS_WIDTH, "{}", canvas.width());
    let last_tool = window
        .get_by_role_and_label(Role::Button, Action::Text.label())
        .rect();
    assert!(
        last_tool.bottom() <= MIN_WINDOW[1],
        "every tool fits the height"
    );
}
