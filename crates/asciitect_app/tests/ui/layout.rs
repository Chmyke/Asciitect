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
        // The tallest buttons of the strip are the four turns, 32 points high: they end its line.
        let turn = window
            .get_by_role_and_label(Role::Button, Action::FlipHorizontal.label())
            .rect();
        let options = window.get_by_label(WRITES_GLYPH).rect();
        let canvas = window.get_by_label("Canvas").rect();
        assert!(
            options.top() - turn.bottom() < turn.height(),
            "{tool:?}: {} px between the bar and the tool options",
            options.top() - turn.bottom()
        );
        assert!(
            canvas.top() - options.bottom() < turn.height(),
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

/// Where the name, the unsaved mark and the size button of the top bar sit.
struct TopBar {
    name: Rect,
    mark: Rect,
    size: Rect,
}

/// The top bar of a window on a document saved as `name`, or on a new one for `None`, once a
/// change makes its mark show; with it, where the size button sat before that change.
fn top_bar_under(name: Option<&str>) -> (TopBar, Rect) {
    let mut window = window();
    if let Some(name) = name {
        window
            .state_mut()
            .editor
            .mark_saved(PathBuf::from(format!("{name}.asciitect")));
        window.run();
    }
    let size = |window: &Window| window.get_by_role_and_label(Role::Button, "16 × 8").rect();
    let before = size(&window);
    click(&mut window, 1, 1);
    let bar = TopBar {
        name: text_of(&window, name.unwrap_or("Untitled")),
        mark: text_of(&window, "*"),
        size: size(&window),
    };
    (bar, before)
}

#[test]
fn a_long_document_name_is_cut_and_moves_nothing() {
    let long = "x".repeat(200);
    let (castle, castle_before) = top_bar_under(Some("castle"));
    let (cut, cut_before) = top_bar_under(Some(&long));
    // The size button sits in one place, whatever the name and whether the mark shows.
    for size in [castle_before, cut_before, cut.size] {
        assert_eq!(size, castle.size);
    }
    // The name starts where its place starts, and the mark, which has its room even in the
    // longest name, ends inside the place.
    assert_eq!(cut.name.left(), castle.name.left());
    assert!(cut.name.width() <= NAME_WIDTH, "{}", cut.name.width());
    assert!(
        cut.mark.right() <= cut.name.left() + NAME_WIDTH,
        "the mark ends at {}, the place at {}",
        cut.mark.right(),
        cut.name.left() + NAME_WIDTH
    );

    let mut window = window();
    window
        .state_mut()
        .editor
        .mark_saved(PathBuf::from(format!("{long}.asciitect")));
    window.run();
    window.get_by_label(&long).hover();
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

#[test]
fn the_unsaved_mark_sits_right_after_a_short_name() {
    let (castle, _) = top_bar_under(Some("castle"));
    let (untitled, _) = top_bar_under(None);
    for bar in [&castle, &untitled] {
        let gap = bar.mark.left() - bar.name.right();
        assert!(
            (0.0..8.0).contains(&gap),
            "{gap} points between the name and the mark"
        );
    }
    assert_eq!(untitled.name.left(), castle.name.left());
    assert_eq!(untitled.size, castle.size);
}
