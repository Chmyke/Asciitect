use asciitect_text::{CommonText, Phrase, ToolText};
use std::path::PathBuf;

use crate::common::*;
use asciitect_app::App;
use asciitect_app::NAME_WIDTH;
use asciitect_app::colors::swatch_name;
use asciitect_app::editor::Editor;
use asciitect_app::layout::{MIN_CANVAS_WIDTH, MIN_WINDOW};
use asciitect_app::shortcuts::Action;
use asciitect_core::{ColorId, SelectShape};
use eframe::egui::accesskit::Role;
use eframe::egui::{self, Rect, vec2};
use egui_kittest::kittest::{By, NodeT, Queryable};

#[test]
fn the_panels_run_tools_colors_canvas_glyphs_from_left_to_right() {
    let window = window();
    let tools = TOOLS.map(|tool| {
        window
            .get_by_role_and_label(Role::Button, &tool.label())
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
    let glyph = window.get_by_label("Glyph #").rect();
    assert!(tools[0].right() <= swatch.left());
    assert!(swatch.right() <= canvas.left());
    assert!(canvas.right() <= glyph.left());
    // Zoomed out by default, a glyph button is still the 8-pixel glyph and its room.
    assert!(glyph.width() >= 12.0 && glyph.height() >= 12.0);
}

/// Above the canvas: the bar, then the line of the tool options, and no line of help; in the
/// usual window and in the smallest one, where the bar takes two lines.
#[test]
fn no_line_of_help_sits_between_the_tool_bar_and_the_canvas() {
    for size in [USUAL_SIZE, vec2(MIN_WINDOW[0], MIN_WINDOW[1])] {
        let mut window = window_at(size);
        for tool in TOOLS {
            window.state_mut().perform(tool);
            window.run();
            // The tallest buttons of the strip are the four turns, 32 points high: they end its
            // last line.
            let turn = window
                .get_by_role_and_label(Role::Button, &Action::FlipHorizontal.label())
                .rect();
            // The Brush group comes first on the line.
            let options = brush_button(&window).rect();
            // Where the line of the options breaks, the last groups make another one.
            let last_options = window
                .get_by_label(&ToolText::MirrorTopBottom.show())
                .rect();
            let canvas = window.get_by_label("Canvas").rect();
            // The line right above the options: the turns, or the strip's Apply and Cancel when
            // the width sends those to a line of their own.
            let apply = window
                .get_by_role_and_label(Role::Button, &CommonText::Apply.show())
                .rect();
            let above = [turn, apply]
                .into_iter()
                .map(|rect| rect.bottom())
                .filter(|bottom| *bottom <= options.top())
                .fold(f32::MIN, f32::max);
            assert!(
                options.top() - above < turn.height(),
                "{tool:?} at {size:?}: {} px between the bar and the tool options",
                options.top() - above
            );
            assert!(
                canvas.top() - last_options.bottom() < turn.height(),
                "{tool:?} at {size:?}: {} px between the tool options and the canvas",
                canvas.top() - last_options.bottom()
            );
        }
    }
}

#[test]
fn the_smallest_window_keeps_a_usable_canvas() {
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    let window = window_sized(app, vec2(MIN_WINDOW[0], MIN_WINDOW[1]));
    let canvas = window.get_by_label("Canvas").rect();
    assert!(canvas.width() >= MIN_CANVAS_WIDTH, "{}", canvas.width());
    // The strip takes two lines here and the tool options two more (Brush and Writes, then Fill,
    // Filled and Mirror): 97 points are left for the drawing, and the bound keeps 2 of them as a
    // margin on purpose. Another line above the canvas, or a taller one, would eat into it.
    assert!(canvas.height() >= 95.0, "{}", canvas.height());
    let last_tool = window
        .get_by_role_and_label(Role::Button, &TOOLS[TOOLS.len() - 1].label())
        .rect();
    assert!(
        last_tool.bottom() <= MIN_WINDOW[1],
        "every tool fits the height"
    );
}

/// Where a panel of the layout was last drawn, border and margin included.
fn panel_rect(window: &Window, id: &str) -> Rect {
    egui::containers::panel::PanelState::load(&window.ctx, egui::Id::new(id))
        .unwrap_or_else(|| panic!("panel {id} left no state"))
        .outer_rect
}

/// The menu of the Rectangle button opens whole beside it, even in the smallest window.
#[test]
fn the_rectangle_menu_opens_right_of_its_button_inside_the_smallest_window() {
    let size = vec2(MIN_WINDOW[0], MIN_WINDOW[1]);
    let mut window = window_at(size);
    window.state_mut().perform(Action::Rect);
    window.run();
    tool_button(&window, Action::Rect).click();
    window.run();
    let button = tool_button(&window, Action::Rect).rect();
    let screen = Rect::from_min_size(egui::Pos2::ZERO, size);
    for name in ["Rectangle", "Single", "Double", "Heavy", "Rounded", "ASCII"] {
        let row = window
            .query_all(By::new().role(Role::Button))
            .filter(|node| node.accesskit_node().label().is_some_and(|l| l == name))
            .map(|node| node.rect())
            .find(|rect| rect.left() >= button.right())
            .unwrap_or_else(|| panic!("no row for {name}"));
        assert!(screen.contains_rect(row), "{name}: {row:?}");
    }
}

/// The menu of the Gradient group opens whole inside the smallest window, its drawn ramp
/// included, with the longest list of characters.
#[test]
fn the_gradient_menu_opens_whole_inside_the_smallest_window() {
    let size = vec2(MIN_WINDOW[0], MIN_WINDOW[1]);
    let mut window = window_at(size);
    window.state_mut().perform(Action::Gradient);
    let longest: String = (0x21u8..0x61).map(char::from).collect();
    window
        .state_mut()
        .editor
        .session
        .set_gradient_chars(&longest);
    window.run();
    gradient_button(&window).click();
    window.run();
    let screen = Rect::from_min_size(egui::Pos2::ZERO, size);
    for name in [
        ToolText::GradientLinear,
        ToolText::GradientRadial,
        ToolText::DitherLess,
        ToolText::GradientDither,
        ToolText::GradientDitherField,
        ToolText::DitherMore,
        ToolText::GradientRamp,
        ToolText::GradientRampField,
        ToolText::GradientReset,
    ] {
        let rect = window.get_by_label(&name.show()).rect();
        assert!(screen.contains_rect(rect), "{name:?}: {rect:?}");
    }
    let ramp = window
        .query_all(By::new())
        .find(|node| {
            node.accesskit_node()
                .label()
                .is_some_and(|label| label.starts_with("Ramp, light to full: "))
        })
        .expect("the drawn ramp")
        .rect();
    assert!(screen.contains_rect(ramp), "{ramp:?}");
}

/// The tool column runs down to the status bar: at every size each tool is whole in the window,
/// above the status bar and left of the timeline, and the smallest window has the room of the
/// 12 tools (12 buttons of 32 points, 6 apart).
#[test]
fn every_tool_button_is_whole_beside_the_timeline() {
    for size in [
        vec2(MIN_WINDOW[0], MIN_WINDOW[1]),
        vec2(1024.0, 700.0),
        vec2(1280.0, 800.0),
    ] {
        let mut window = window_at(size);
        let screen = Rect::from_min_size(egui::Pos2::ZERO, size);
        let (status, timeline) = (
            panel_rect(&window, "status_bar"),
            panel_rect(&window, "timeline"),
        );
        // The Select button is named after its variant: it is found whichever that is.
        for shape in SelectShape::ALL {
            window.state_mut().editor.session.set_select_shape(shape);
            window.run();
            for tool in TOOLS {
                let rect = tool_button(&window, tool).rect();
                assert!(
                    screen.contains_rect(rect),
                    "{tool:?} ({shape:?}) at {size:?}: {rect:?}"
                );
                assert!(
                    rect.bottom() <= status.top(),
                    "{tool:?} at {size:?} reaches the status bar: {rect:?}"
                );
                assert!(
                    !rect.intersects(timeline),
                    "{tool:?} at {size:?} touches the timeline: {rect:?}"
                );
            }
        }
    }
    let window = window_at(vec2(MIN_WINDOW[0], MIN_WINDOW[1]));
    let first = window
        .get_by_role_and_label(Role::Button, &TOOLS[0].label())
        .rect();
    let room = panel_rect(&window, "status_bar").top() - first.top();
    assert!(
        room >= 12.0 * 32.0 + 11.0 * 6.0,
        "{room} points for the tool column"
    );
}

/// Where the name, the unsaved mark and the zoom out button of the top bar sit.
struct TopBar {
    name: Rect,
    mark: Rect,
    size: Rect,
}

/// The top bar of a window on a document saved as `name`, or on a new one for `None`, once a
/// change makes its mark show; with it, where the zoom out button sat before that change.
fn top_bar_under(name: Option<&str>) -> (TopBar, Rect) {
    let mut window = window();
    if let Some(name) = name {
        window
            .state_mut()
            .editor
            .mark_saved(PathBuf::from(format!("{name}.asciitect")));
        window.run();
    }
    let size = |window: &Window| {
        window
            .get_by_role_and_label(Role::Button, "Zoom out")
            .rect()
    };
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
    // The zoom buttons sit in one place, whatever the name and whether the mark shows.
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

/// The version of the program, as About shows it.
const VERSION_LINE: &str = concat!("Asciitect ", env!("CARGO_PKG_VERSION"));

/// About lists many credits and scrolls; the version stays in view, once, above Close.
#[test]
fn the_version_shows_in_about_without_scrolling() {
    for size in [USUAL_SIZE, vec2(MIN_WINDOW[0], MIN_WINDOW[1])] {
        let mut window = window_at(size);
        window
            .state_mut()
            .perform(asciitect_app::shortcuts::Action::About);
        window.run();
        assert_eq!(
            window.query_all_by_label(VERSION_LINE).count(),
            1,
            "once at {size:?}"
        );
        let version = window.get_by_label(VERSION_LINE).rect();
        let close = window.get_by_role_and_label(Role::Button, "Close").rect();
        let screen = Rect::from_min_size(Default::default(), size);
        assert!(
            screen.contains_rect(version),
            "the version is in the window at {size:?}: {version:?}"
        );
        // The list scrolls above Close; a line beyond its end lies below the button.
        assert!(
            version.bottom() <= close.top(),
            "the version is above Close at {size:?}: {version:?} {close:?}"
        );
    }
}

/// How many rows the line of the tool options takes: its widgets' distinct heights.
fn option_rows(window: &Window) -> usize {
    let mut heights: Vec<f32> = [
        &ToolText::WritesGlyph.show(),
        &ToolText::FillTouching.show(),
        &ToolText::FillEverywhere.show(),
        &ToolText::FillAllFrames.show(),
        &ToolText::Filled.show(),
        &ToolText::MirrorLeftRight.show(),
        &ToolText::MirrorTopBottom.show(),
    ]
    .map(|name| window.get_by_label(name).rect().center().y)
    .to_vec();
    heights.sort_by(f32::total_cmp);
    1 + heights
        .windows(2)
        .filter(|pair| pair[1] - pair[0] > 8.0)
        .count()
}

/// The line of the tool options is one row at 1280 x 800 and two at the smallest window, where
/// Brush and Writes have the first and Fill, Filled and Mirror the second; the canvas keeps the
/// height it had before the Brush group.
#[test]
fn the_tool_options_take_one_row_at_1280_and_two_at_the_smallest_window() {
    let wide = window_at(vec2(1280.0, 800.0));
    assert_eq!(option_rows(&wide), 1);
    let height = wide.get_by_label("Canvas").rect().height();
    assert!(height >= 415.0, "canvas {height} high at 1280 x 800");

    let small = window_at(vec2(MIN_WINDOW[0], MIN_WINDOW[1]));
    assert_eq!(option_rows(&small), 2);
    let writes = small
        .get_by_label(&ToolText::WritesGlyph.show())
        .rect()
        .center()
        .y;
    let brush = brush_button(&small).rect().center().y;
    assert!(
        (brush - writes).abs() < 1.0,
        "Brush shares the first row with Writes"
    );
    for name in [
        &ToolText::FillTouching.show(),
        &ToolText::Filled.show(),
        &ToolText::MirrorLeftRight.show(),
        &ToolText::MirrorTopBottom.show(),
    ] {
        assert!(
            small.get_by_label(name).rect().center().y > writes + 8.0,
            "{name} on the second row"
        );
    }
    let height = small.get_by_label("Canvas").rect().height();
    assert!(height >= 95.0, "canvas {height} high at 880 x 560");
}

/// Where the font panel was last drawn, frame included.
fn font_panel_rect(window: &Window) -> Rect {
    window
        .ctx
        .memory(|memory| memory.area_rect(egui::Id::new("fonts")))
        .expect("the font panel is drawn")
}

/// The rows of the font list wholly in view: the clip of the list is read from what its first
/// row paints, the tallest clip among its shapes (a part of a row may clip itself tighter).
fn font_rows_in_view(window: &Window) -> usize {
    let first = window
        .get_by_role_and_label(Role::Button, "Document font")
        .rect();
    let list = window
        .output()
        .shapes
        .iter()
        .filter(|clipped| {
            let bounds = clipped.shape.visual_bounding_rect();
            bounds.is_positive() && first.expand(0.5).contains_rect(bounds)
        })
        .map(|clipped| clipped.clip_rect)
        .max_by(|a, b| a.height().total_cmp(&b.height()))
        .expect("the first row paints");
    let mut names = vec!["Document font"];
    names.extend(asciitect_io::builtin_fonts().iter().map(|entry| entry.name));
    names
        .into_iter()
        .filter(|name| {
            let row = window.get_by_role_and_label(Role::Button, name).rect();
            list.expand(0.5).contains_rect(row)
        })
        .count()
}

/// The font panel takes the place of the right column, from under the top bar to over the status
/// bar.
#[test]
fn the_font_panel_lies_exactly_on_the_right_column_down_to_the_status_bar() {
    for size in [vec2(MIN_WINDOW[0], MIN_WINDOW[1]), vec2(1280.0, 800.0)] {
        let mut window = window_at(size);
        let column = panel_rect(&window, "glyphs");
        let expected = Rect::from_min_max(
            egui::pos2(column.left(), panel_rect(&window, "top_bar").bottom()),
            egui::pos2(size.x, panel_rect(&window, "status_bar").top()),
        );
        window.get_by_label("Fonts…").click();
        window.run();
        let panel = font_panel_rect(&window);
        for (got, wanted) in [
            (panel.left(), expected.left()),
            (panel.top(), expected.top()),
            (panel.right(), expected.right()),
            (panel.bottom(), expected.bottom()),
        ] {
            assert!(
                (got - wanted).abs() <= 0.5,
                "at {size:?}: the panel at {panel:?}, the column at {expected:?}"
            );
        }
        // Its width, which the drawing depends on: its height follows what it holds.
        let under = panel_rect(&window, "glyphs");
        assert_eq!(
            (under.left(), under.right()),
            (column.left(), column.right()),
            "the column keeps its width under the panel at {size:?}"
        );
    }
}

/// In the smallest window the list of the font panel shows at least five fonts whole.
#[test]
fn the_font_list_shows_five_fonts_in_the_smallest_window() {
    let mut window = window_at(vec2(MIN_WINDOW[0], MIN_WINDOW[1]));
    window.get_by_label("Fonts…").click();
    window.run();
    let rows = font_rows_in_view(&window);
    assert!(rows >= 5, "{rows} fonts in view");
}
