//! The live glyph clip: the walls of a dungeon follow their glyph while it is redrawn.
//!
//! `walls-before.asciitect` is opened with no brush glyph, so the glyph editor asks for one.
//! The glyph `#` is picked on the sheet, then redrawn in the glyph editor: the right button
//! wipes the stock number sign, the left one draws bricks, and every wall changes with each
//! pixel. At the end the document is `walls-after.asciitect`, byte for byte in memory: one
//! glyph redrawn, no cell touched.

use super::*;
use asciitect_app::layout::TimelineHeight;
use asciitect_core::{Document, GlyphId};
use asciitect_text::FontsText;
use eframe::egui::Vec2;

const BEFORE: &str = "../../packaging/site/art/walls-before.asciitect";
const AFTER: &str = "../../packaging/site/art/walls-after.asciitect";
const HASH: GlyphId = GlyphId(35);

/// The window: taller than the other clips, since at 800 points high the glyph editor gets the
/// smallest pixels the panel allows, too small to see them change.
const SIZE: Vec2 = Vec2::new(1280.0, 960.0);

/// Where the pointer rests while the bricks stay on screen: the status bar.
const REST: Pos2 = Pos2::new(640.0, 952.0);

fn read(path: &str) -> Document {
    let text = std::fs::read_to_string(repo(path)).expect("the project is readable");
    asciitect_io::read_project(&text).expect("the project is valid")
}

/// The center of pixel `x, y` of the glyph in the glyph editor.
fn pixel_center(window: &Window, x: i32, y: i32) -> Pos2 {
    let rect = window.get_by_label("Glyph pixels").rect();
    let font = &window.state().editor.session.doc().font;
    let step = vec2(
        rect.width() / font.cell_w() as f32,
        rect.height() / font.cell_h() as f32,
    );
    rect.min + vec2((x as f32 + 0.5) * step.x, (y as f32 + 0.5) * step.y)
}

/// Pixels `x0..=x1` of row `y`, or the reverse when `x0 > x1`.
fn row(y: i32, x0: i32, x1: i32) -> Vec<(i32, i32)> {
    let xs: Vec<i32> = if x0 <= x1 {
        (x0..=x1).collect()
    } else {
        (x1..=x0).rev().collect()
    };
    xs.into_iter().map(|x| (x, y)).collect()
}

/// Pixels `y0..=y1` of column `x`.
fn column(x: i32, y0: i32, y1: i32) -> Vec<(i32, i32)> {
    (y0..=y1).map(|y| (x, y)).collect()
}

/// One stroke in the glyph editor: `which` pressed on the first pixel, the pointer crossing
/// the others one by one, released on the last. An image every `every` pixels, staying `ms`.
fn stroke(
    reel: &mut Reel,
    window: &mut Window,
    which: PointerButton,
    pixels: &[(i32, i32)],
    every: usize,
    ms: u32,
    what: &str,
) {
    let first = pixel_center(window, pixels[0].0, pixels[0].1);
    reel.glide(window, first, 4, &format!("to {what}"));
    reel.event(
        window,
        button(first, which, true),
        &format!("{what} (down)"),
    );
    for (n, &(x, y)) in pixels.iter().enumerate().skip(1) {
        let pos = pixel_center(window, x, y);
        window.event(Event::PointerMoved(pos));
        reel.pointer = pos;
        window.step();
        if n % every == 0 || n == pixels.len() - 1 {
            reel.frame(window, &format!("{what} @{ms}"));
        }
    }
    window.event(button(reel.pointer, which, false));
    window.run();
    reel.frame(window, &format!("{what} (settled)"));
}

/// Films the glyph being redrawn, rendering at most `limit` images (0 replays it without a
/// picture).
pub(super) fn glyph_clip(limit: usize) -> Reel {
    let before = read(BEFORE);
    let after = read(AFTER);
    let mut app = App::new();
    app.editor = Editor::open(&repo(BEFORE)).expect("the project opens");
    // The bar names the drawing after what it shows: "walls-before" is a step of the proof.
    app.editor.mark_saved(PathBuf::from("dungeon.asciitect"));
    // The timeline at its smallest leaves the glyph editor its largest pixels.
    app.panels.timeline_height = TimelineHeight(150.0);
    let mut window = window_sized(app, SIZE);
    asciitect_app::theme::apply(&window.ctx);
    window.run();
    // Twice the zoom that fitting leaves: the whole dungeon still shows, its walls read.
    let area = window.get_by_label("Canvas").rect();
    let editor = &window.state().editor;
    let (width, height) = frame::display(editor.session.doc(), editor.shown_shape(), u32::MAX).size;
    window.state_mut().editor.view.zoom_centered(2.0);
    window.run();
    let zoom = window.state().editor.view.zoom;
    assert!(zoom >= 2.0);
    assert!(
        width as f32 * zoom <= area.width() && height as f32 * zoom <= area.height(),
        "the whole dungeon is in sight"
    );
    // Not filmed: no brush glyph, so the glyph editor asks for one and picking `#` shows.
    window.get_by_label(&FontsText::NoGlyph.to_string()).click();
    window.run();
    assert_eq!(window.state().editor.session.brush.glyph, None);

    let mut reel = Reel::limited(area.center(), limit);
    reel.frame(&mut window, "start");
    reel.frame(&mut window, "hold");

    let tile = window.get_by_label("Glyph #").rect().center();
    reel.glide(&mut window, tile, 5, "to glyph #");
    reel.click(&mut window, "pick glyph #");
    assert_eq!(window.state().editor.session.brush.glyph, Some(HASH));
    let pixels = window.get_by_label("Glyph pixels").rect();
    assert!(pixels.width() >= 128.0, "the glyph pixels read: {pixels:?}");
    reel.frame(&mut window, "hold");

    // The right button wipes the number sign, row after row, in one stroke.
    let wipe: Vec<(i32, i32)> = (0..7)
        .flat_map(|y| {
            if y % 2 == 0 {
                row(y, 0, 7)
            } else {
                row(y, 7, 0)
            }
        })
        .collect();
    stroke(
        &mut reel,
        &mut window,
        PointerButton::Secondary,
        &wipe,
        2,
        60,
        "wipe",
    );
    let font = &window.state().editor.session.doc().font;
    assert!(
        (0..8).all(|y| (0..8).all(|x| !font.pixel(HASH, x, y))),
        "the glyph is blank"
    );
    reel.frame(&mut window, "hold @500");

    // The left button draws the bricks: the two beds of mortar, then the joints between them.
    for (pixels, what) in [
        (row(0, 0, 7), "upper bed"),
        (row(4, 0, 7), "lower bed"),
        (column(3, 1, 3), "upper joint"),
        (column(7, 5, 7), "lower joint"),
    ] {
        stroke(
            &mut reel,
            &mut window,
            PointerButton::Primary,
            &pixels,
            1,
            90,
            what,
        );
    }
    reel.glide(&mut window, REST, 6, "to the status bar");
    window.run();
    reel.frame(&mut window, "poster (settled) @3000");

    let doc = window.state().editor.session.doc();
    assert!(
        before.font != after.font,
        "walls-after has a glyph of its own"
    );
    assert!(
        doc.font == after.font,
        "the glyph is the one of walls-after"
    );
    assert!(doc == &after, "one glyph redrawn, nothing else touched");
    reel
}

#[test]
#[ignore = "films the live glyph: needs a graphics adapter and ASCIITECT_FILM_OUT"]
fn film_the_glyph() {
    glyph_clip(usize::MAX).save(&out_dir().join("glyph"));
}

#[test]
fn the_glyph_clip_turns_the_walls_into_bricks_through_the_glyph_editor() {
    let reel = glyph_clip(0);
    assert!(reel.images.is_empty());
}
