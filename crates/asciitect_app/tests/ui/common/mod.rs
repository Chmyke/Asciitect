//! Drives the editor window without a screen: egui_kittest feeds it input events.
// Each test file uses its own subset of these helpers.
#![allow(dead_code)]

use std::rc::Rc;
use std::time::{Duration, Instant};

use asciitect_app::App;
use asciitect_app::dialogs::Dialog;
use asciitect_app::editor::Editor;
use asciitect_app::shortcuts::Action;
use asciitect_app::{frame, view};
use asciitect_core::Font;
use eframe::egui::accesskit::Role;
use eframe::egui::{
    Event, Key, Modifiers, OutputCommand, PointerButton, Pos2, Rect, Shape, Vec2, vec2,
};
use egui_kittest::kittest::{By, NodeT, Queryable};
use egui_kittest::{Harness, Node};

pub mod fake_browser;
pub mod screens;

pub type Window = Harness<'static, App>;

/// The tools in the order of the tool column.
pub const TOOLS: [Action; 12] = [
    Action::Pencil,
    Action::Eraser,
    Action::Line,
    Action::Rect,
    Action::Ellipse,
    Action::Fill,
    Action::Gradient,
    Action::Picker,
    Action::Select,
    Action::Text,
    Action::ReferenceTool,
    Action::MoveLayerTool,
];

/// The variants of the Select button, in the order of its menu.
pub const SELECT_VARIANTS: [Action; 3] = [Action::Select, Action::Lasso, Action::Wand];

/// The actions of the Rectangle button: the plain rectangle and the box.
pub const RECT_VARIANTS: [Action; 2] = [Action::Rect, Action::BoxTool];

/// The variants of the Text button, in the order of its menu.
pub const TEXT_VARIANTS: [Action; 3] = [Action::Text, Action::BigLetters, Action::BigPixels];

/// The button of `tool` in the tool column. The Select, Rectangle and Text buttons are named after
/// their current variant, whichever that is, and the row of that variant in an open menu may
/// have the same name: the button is the one in the column, at the left of the menu.
pub fn tool_button(window: &Window, tool: Action) -> Node<'_> {
    let names: Vec<String> = if let Some(variants) =
        [&SELECT_VARIANTS[..], &RECT_VARIANTS[..], &TEXT_VARIANTS[..]]
            .into_iter()
            .find(|variants| variants.contains(&tool))
    {
        variants.iter().map(|variant| variant.label()).collect()
    } else {
        vec![tool.label()]
    };
    window
        .query_all(By::new().role(Role::Button))
        .filter(|node| {
            node.accesskit_node()
                .label()
                .is_some_and(|label| names.contains(&label))
        })
        .min_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
        .unwrap_or_else(|| panic!("no button for {tool:?}"))
}

/// The usual size of the window in a test.
pub const USUAL_SIZE: Vec2 = vec2(1240.0, 820.0);

/// A font whose glyphs are 8 pixels wide and 16 high, with the printable ASCII characters at
/// their code points: the library's "VGA 8×16", found by its name.
pub fn tall_font() -> Font {
    asciitect_io::builtin_fonts()
        .iter()
        .find(|entry| entry.name == "VGA 8×16")
        .expect("the library has the VGA 8×16 font")
        .font
        .clone()
}

/// The vertical lines the last frame drew, as (x, top, bottom): the separators of a row among
/// them, which are not widgets and so not in the tree a test reads.
pub fn vertical_lines(window: &Window) -> Vec<(f32, f32, f32)> {
    fn collect(shape: &Shape, found: &mut Vec<(f32, f32, f32)>) {
        match shape {
            Shape::LineSegment {
                points: [from, to], ..
            } if from.x == to.x => {
                found.push((from.x, from.y.min(to.y), from.y.max(to.y)));
            }
            Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, found)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for clipped in &window.output().shapes {
        collect(&clipped.shape, &mut found);
    }
    found
}

/// The Brush button of the tool options, whatever it says: the shape and size of a tip, a
/// thickness, or the shape of the gradient.
pub fn brush_button(window: &Window) -> Node<'_> {
    window
        .query_all(By::new().role(Role::Button))
        .find(|node| {
            node.accesskit_node().label().is_some_and(|label| {
                ["Brush: ", "Thickness: ", "Gradient: "]
                    .iter()
                    .any(|start| label.starts_with(start))
            })
        })
        .expect("the Brush button")
}

/// The Brush button of the tool options while it shows a thickness, whatever it says.
pub fn thickness_button(window: &Window) -> Node<'_> {
    window
        .query_all(By::new().role(Role::Button))
        .find(|node| {
            node.accesskit_node()
                .label()
                .is_some_and(|label| label.starts_with("Thickness: "))
        })
        .expect("the thickness button")
}

/// The Brush button of the tool options while it shows the gradient, whatever shape it says.
pub fn gradient_button(window: &Window) -> Node<'_> {
    window
        .query_all(By::new().role(Role::Button))
        .find(|node| {
            node.accesskit_node()
                .label()
                .is_some_and(|label| label.starts_with("Gradient: "))
        })
        .expect("the Gradient button of the tool options")
}

/// The window at its usual size, showing a blank 16 x 8 document.
pub fn window() -> Window {
    window_at(USUAL_SIZE)
}

/// The window at `size`, showing a blank 16 x 8 document.
pub fn window_at(size: Vec2) -> Window {
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    window_sized(app, size)
}

/// The window as the program builds it on the desktop, which gives it the folder where the person's
/// fonts are kept: `dir`, on a blank 16 x 8 document. A plain `window()` is given none, so that no
/// test reads the folder of whoever runs it.
#[cfg(not(target_arch = "wasm32"))]
pub fn window_with_font_folder(dir: impl Into<std::path::PathBuf>) -> Window {
    let mut app = App::new().with_font_library(dir.into());
    app.editor = Editor::blank(16, 8).unwrap();
    window_of(app)
}

/// A font folder that no test ever makes: a window given it lists no font, and a test that only
/// looks at the panel needs no folder of its own.
#[cfg(not(target_arch = "wasm32"))]
pub fn no_font_folder_yet() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("no-fonts")
}

/// The window as a page shows it, in front of a stand-in browser, on a blank 16 x 8 document.
pub fn window_in_browser(browser: &Rc<fake_browser::FakeBrowser>) -> Window {
    let mut app = App::new().with_browser(browser.clone());
    app.editor = Editor::blank(16, 8).unwrap();
    window_of(app)
}

/// The window at its usual size, showing `app`.
pub fn window_of(app: App) -> Window {
    window_sized(app, USUAL_SIZE)
}

/// The window at `size`, showing `app`, at the frames of a real screen, so two quick clicks
/// make a double-click. Long work (a PNG export) runs within the frame, so a test sees it
/// finished once the window is idle.
///
/// It has the program's own look, as main.rs gives it: sizes and places depend on it, and a
/// test under another look could pass where the program fails. The cursor stays still, as
/// egui's own look has it, so a focused field lets the window go idle.
pub fn window_sized(mut app: App, size: Vec2) -> Window {
    app.pilot = asciitect_app::work::Pilot::InFrame { budget: u64::MAX };
    let mut window = Harness::builder()
        .with_size(size)
        .with_step_dt(1.0 / 60.0)
        // Animations, like smooth wheel scrolling, take a few frames to settle.
        .with_max_steps(60)
        .build_ui_state(|ui, app: &mut App| app.show(ui), app);
    asciitect_app::theme::apply(&window.ctx);
    // The harness drew its first frame under egui's own look: forget the sizes that look gave
    // the dialogs, or one shown from the start sits where it put it until a frame more than
    // `run` asks for, as the program, which has its look from the start, never does.
    window.ctx.memory_mut(|memory| memory.reset_areas());
    window
        .ctx
        .all_styles_mut(|style| style.visuals.text_cursor.blink = false);
    window.run();
    window
}

/// Fits the drawing to the window with F, the default key of Fit to window, which has no button.
pub fn fit_to_window(window: &mut Window) {
    window.key_press(Key::F);
    window.run();
}

/// Queues events, one frame each like a real mouse, and runs until the window is idle.
/// The events a real keyboard sends for one press: the key (with the key it sits on, `physical`)
/// and the text it types, if any.
pub fn typed_key(
    key: Key,
    physical: Option<Key>,
    modifiers: Modifiers,
    text: Option<&str>,
) -> Vec<Event> {
    let mut events = vec![Event::Key {
        key,
        physical_key: physical,
        pressed: true,
        repeat: false,
        modifiers,
    }];
    events.extend(text.map(|text| Event::Text(text.into())));
    events
}

/// Feeds `events` to the window and runs one frame.
pub fn play_events(window: &mut Window, events: Vec<Event>) {
    window.input_mut().events.extend(events);
    window.run();
}

pub fn send(window: &mut Window, events: impl IntoIterator<Item = Event>) {
    for event in events {
        window.event(event);
    }
    window.run();
}

pub fn button(pos: Pos2, button: PointerButton, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

/// Where the text of the label called `label` is drawn: its run, as wide as the words, where the
/// label itself may fill a wider place.
pub fn text_of(window: &Window, label: &str) -> Rect {
    window.get_by_label(label).children().next().unwrap().rect()
}

/// Screen rectangle of a cell, from where the window drew the canvas.
pub fn cell_rect(window: &Window, x: i32, y: i32) -> Rect {
    let area = window.get_by_label("Canvas").rect();
    let editor = &window.state().editor;
    let doc = editor.session.doc();
    let (width, height) = frame::display(doc, editor.shown_shape(), u32::MAX).size;
    let image_px = Vec2::new(width as f32, height as f32);
    let image = editor
        .view
        .image_rect(area, image_px, window.ctx.pixels_per_point());
    view::cells_rect(image, doc.cols(), doc.rows(), x, y, 1, 1)
}

/// Screen center of a cell, from where the window drew the canvas.
pub fn cell_center(window: &Window, x: i32, y: i32) -> Pos2 {
    cell_rect(window, x, y).center()
}

/// Presses the left button on the first cell, moves through the others, releases on the last.
pub fn drag(window: &mut Window, path: &[(i32, i32)]) {
    let points: Vec<Pos2> = path
        .iter()
        .map(|&(x, y)| cell_center(window, x, y))
        .collect();
    drag_points(window, &points);
}

/// The same gesture with screen positions, which may lie outside the canvas.
pub fn drag_points(window: &mut Window, points: &[Pos2]) {
    drag_points_with(window, PointerButton::Primary, points);
}

/// Presses `which` on the first cell, moves through the others, releases on the last.
pub fn drag_with(window: &mut Window, which: PointerButton, path: &[(i32, i32)]) {
    let points: Vec<Pos2> = path
        .iter()
        .map(|&(x, y)| cell_center(window, x, y))
        .collect();
    drag_points_with(window, which, &points);
}

/// The gesture of `which` with screen positions, which may lie outside the canvas.
fn drag_points_with(window: &mut Window, which: PointerButton, points: &[Pos2]) {
    let (first, last) = (points[0], points[points.len() - 1]);
    let mut events = vec![Event::PointerMoved(first), button(first, which, true)];
    events.extend(points[1..].iter().map(|&pos| Event::PointerMoved(pos)));
    events.push(button(last, which, false));
    send(window, events);
}

/// A click of the right button on a cell.
pub fn right_click(window: &mut Window, x: i32, y: i32) {
    drag_with(window, PointerButton::Secondary, &[(x, y)]);
}

pub fn click(window: &mut Window, x: i32, y: i32) {
    drag(window, &[(x, y)]);
}

/// Sends `events`, then runs until the window is idle, and returns the texts the window asked
/// the system clipboard to hold in the frame that handled them. A test never writes the real
/// clipboard: it reads these commands instead.
pub fn copied_texts(window: &mut Window, events: impl IntoIterator<Item = Event>) -> Vec<String> {
    for event in events {
        window.event(event);
    }
    window.step();
    let copied = window
        .output()
        .platform_output
        .commands
        .iter()
        .filter_map(|command| match command {
            OutputCommand::CopyText(text) => Some(text.clone()),
            _ => None,
        })
        .collect();
    window.run();
    copied
}

/// Shows the tab called `tab` in the glyph sheet of the Typographer panel (the character window
/// must not be open: it has the same tabs).
pub fn glyph_tab(window: &mut Window, tab: &str) {
    window.get_by_label(tab).click();
    window.run();
}

/// The one button called `label` that is not greyed, or, for any name but Apply and Cancel, the
/// only one called so.
pub fn live_button<'a>(window: &'a Window, label: &'a str) -> Node<'a> {
    // The strip over the canvas always has an Apply and a Cancel, greyed until a paste floats: a
    // dialog or a panel with a button of one of those names is told from them by its being live,
    // and must be there, or the test fails. Any other name may be greyed, and is then the only one.
    let mut live: Vec<Node<'a>> = window
        .query_all_by_role_and_label(Role::Button, label)
        .filter(|node| !node.accesskit_node().is_disabled())
        .collect();
    match (live.len(), label) {
        (1, _) => live.remove(0),
        (0, "Apply" | "Cancel") => panic!("no live button called {label}"),
        (0, _) => window.get_by_role_and_label(Role::Button, label),
        (count, _) => panic!("{count} live buttons called {label}"),
    }
}

/// The Apply button of the font panel, greyed or not: the one on the row of its Import… button.
/// The strip over the canvas has an Apply of its own.
pub fn font_apply(window: &Window) -> Node<'_> {
    let import = window.get_by_role_and_label(Role::Button, "Import…").rect();
    window
        .query_all_by_role_and_label(Role::Button, "Apply")
        .find(|node| (node.rect().center().y - import.center().y).abs() < 1.0)
        .expect("the font panel's Apply")
}

/// Whether the font panel's Apply is greyed.
pub fn font_apply_greyed(window: &Window) -> bool {
    font_apply(window).accesskit_node().is_disabled()
}

/// Whether the font panel is open: its Import… button is there.
pub fn font_panel_open(window: &Window) -> bool {
    window
        .query_by_role_and_label(Role::Button, "Import…")
        .is_some()
}

/// Opens the menu of the row of the font panel called `name`, scrolled into view first.
pub fn font_row_menu(window: &mut Window, name: &str) {
    window
        .get_by_role_and_label(Role::Button, name)
        .scroll_to_me();
    window.run();
    window
        .get_by_role_and_label(Role::Button, name)
        .click_secondary();
    window.run();
}

/// The entry of the menu open called `label`, maybe followed by its shortcut ("Rename F2"), if
/// there is one.
pub fn query_menu_entry<'a>(window: &'a Window, label: &str) -> Option<Node<'a>> {
    let is_entry = |text: &str| {
        text.strip_prefix(label).is_some_and(|rest| {
            rest.is_empty() || rest.starts_with(' ') && !rest.chars().any(|ch| ch.is_lowercase())
        })
    };
    let mut entries: Vec<Node<'a>> = window
        .query_all(By::new().role(Role::Button))
        .filter(|node| {
            node.accesskit_node()
                .label()
                .is_some_and(|text| is_entry(&text))
        })
        .collect();
    assert!(
        entries.len() <= 1,
        "{} entries called {label}",
        entries.len()
    );
    entries.pop()
}

/// Clicks the entry of the menu open called `label`.
pub fn menu_entry(window: &mut Window, label: &str) {
    query_menu_entry(window, label)
        .unwrap_or_else(|| panic!("no menu entry {label}"))
        .click();
    window.run();
}

/// The character of the glyph drawn in a cell of the first layer and frame.
pub fn char_at(window: &Window, x: i32, y: i32) -> Option<char> {
    let doc = window.state().editor.session.doc();
    let ink = doc.cel(0, 0).unwrap().get(x, y)?.ink?;
    doc.font.get(ink.glyph)?.ch()
}

/// How many cells of the first layer and frame are not empty.
pub fn painted(window: &Window) -> usize {
    let doc = window.state().editor.session.doc();
    let cells = doc.cel(0, 0).unwrap().cells();
    cells.iter().filter(|cell| !cell.is_empty()).count()
}

/// How long a test waits for a worker thread before it calls it a failure: far above any
/// machine, even a busy one. Only a failure waits that long.
pub const PATIENCE: Duration = Duration::from_secs(60);

/// Runs frames until `done` holds, then until the window is idle: for the result of work that
/// a dialog does on a thread, which ends in whichever frame the machine allows.
///
/// The rule for every test of such a dialog: aim at it only once this has returned. The frame
/// that first shows the result still places the centred dialog at its former size, and the
/// next one centres it again, its buttons included: a click aimed before then misses. A test
/// about what happens while the work runs answers with a key, which reaches the dialog wherever
/// it sits.
pub fn settle_after(window: &mut Window, what: &str, done: impl Fn(&Window) -> bool) {
    let deadline = Instant::now() + PATIENCE;
    loop {
        window.step();
        if done(window) {
            break;
        }
        assert!(Instant::now() < deadline, "still waiting for {what}");
        std::thread::sleep(Duration::from_millis(2));
    }
    window.run();
}

/// Runs the open export dialog until its GIF is prepared and the dialog has settled.
pub fn wait_for_the_gif(window: &mut Window) {
    settle_after(window, "the GIF", |window| {
        matches!(
            &window.state().dialog,
            Some(Dialog::Export { gif, .. }) if gif.prepared_bytes().is_some()
        )
    });
}
