use std::path::PathBuf;

use crate::common::*;
use asciitect_app::App;
use asciitect_app::NAME_WIDTH;
use asciitect_app::colors::swatch_name;
use asciitect_app::editor::Editor;
use asciitect_app::layout::{MIN_CANVAS_WIDTH, MIN_WINDOW};
use asciitect_app::shortcuts::Action;
use asciitect_app::tool_options::WRITES_GLYPH;
use asciitect_core::ColorId;
use eframe::egui::accesskit::Role;
use eframe::egui::{Rect, vec2};
use egui_kittest::kittest::{By, NodeT, Queryable};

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

/// Above the canvas: the bar, then the line of the tool options, and no line of help.
#[test]
fn no_line_of_help_sits_between_the_tool_bar_and_the_canvas() {
    let mut window = window();
    for tool in TOOLS {
        window.state_mut().perform(tool);
        window.run();
        let grid = window.get_by_role_and_label(Role::Button, "Grid").rect();
        let options = window.get_by_label(WRITES_GLYPH).rect();
        let canvas = window.get_by_label("Canvas").rect();
        assert!(
            options.top() - grid.bottom() < grid.height(),
            "{tool:?}: {} px between the bar and the tool options",
            options.top() - grid.bottom()
        );
        assert!(
            canvas.top() - options.bottom() < grid.height(),
            "{tool:?}: {} px between the tool options and the canvas",
            canvas.top() - options.bottom()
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

/// A window on a drawing saved as `name`, then changed, so that it shows the unsaved mark:
/// where its size button and its unsaved mark sit.
fn size_and_mark_under(name: &str) -> (Rect, Rect) {
    let mut window = window();
    window
        .state_mut()
        .editor
        .mark_saved(PathBuf::from(format!("{name}.asciitect")));
    click(&mut window, 1, 1);
    (
        window.get_by_role_and_label(Role::Button, "16 × 8").rect(),
        window.get_by_label("*").rect(),
    )
}

#[test]
fn a_long_document_name_is_cut_and_moves_nothing() {
    let long = "x".repeat(200);
    assert_eq!(size_and_mark_under(&long), size_and_mark_under("castle"));

    let mut window = window();
    window
        .state_mut()
        .editor
        .mark_saved(PathBuf::from(format!("{long}.asciitect")));
    window.run();
    let name = window.get_by_label(&long);
    assert!(name.rect().width() <= NAME_WIDTH, "{}", name.rect().width());
    name.hover();
    // The tooltip waits for the pointer to rest.
    window.run_steps(60);
    let told = window
        .query_all(By::new())
        .filter(|node| {
            node.accesskit_node().role() == Role::Label
                && node.accesskit_node().value().as_deref() == Some(long.as_str())
        })
        .count();
    assert_eq!(told, 2, "the name, and the tooltip that shows it whole");
}
