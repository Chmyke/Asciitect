//! The Gradient tool: a ramp of characters ranked by their ink in the drawing's font, dragged
//! over the selection or the zone the fill would take.

use std::time::Instant;

use asciitect_core::{
    Button, Cell, CellRect, Channel, ColorId, Document, Font, GlyphId, GradientShape, Ink, Mirror,
    Reflection, Region, Session, Tool,
};

const BLANK: GlyphId = GlyphId(32);
const DOT: GlyphId = GlyphId(46);
const COLON: GlyphId = GlyphId(58);
const FULL: GlyphId = GlyphId(35);
const WALL: GlyphId = GlyphId(120);

/// The ramp of the tests, typed out of order: the font ranks it ` .:#`.
const CHARS: &str = "#: .";

/// A 2 by 2 font: ` ` lights no pixel, `.` one, `:` two, `x` three, `#` four.
fn font() -> Font {
    let mut font = Font::new(2, 2).unwrap();
    let lit = |count: usize| (0..4).map(|i| i < count).collect::<Vec<bool>>();
    font.insert(BLANK, Some(' '), lit(0)).unwrap();
    font.insert(DOT, Some('.'), lit(1)).unwrap();
    font.insert(COLON, Some(':'), lit(2)).unwrap();
    font.insert(WALL, Some('x'), lit(3)).unwrap();
    font.insert(FULL, Some('#'), lit(4)).unwrap();
    font
}

/// A blank drawing of `cols` by `rows` with the Gradient tool in hand, the ramp of `CHARS` and
/// no dither.
fn session_of(doc: Document) -> Session {
    let mut session = Session::new(doc);
    session.tool = Tool::Gradient;
    session.set_gradient_chars(CHARS);
    session.set_gradient_dither(0);
    session
}

fn session(cols: u32, rows: u32) -> Session {
    session_of(Document::new(cols, rows, font()).unwrap())
}

fn wall() -> Cell {
    Cell {
        ink: Some(Ink {
            glyph: WALL,
            fg: ColorId(1),
        }),
        bg: None,
    }
}

/// A 10 by 3 drawing with a wall of `x` down column 5.
fn walled() -> Session {
    let mut doc = Document::new(10, 3, font()).unwrap();
    for y in 0..3 {
        doc.cel_mut(0, 0).unwrap().set(5, y, wall());
    }
    session_of(doc)
}

fn drag(session: &mut Session, from: (i32, i32), to: (i32, i32)) {
    session.pointer_down(from.0, from.1);
    session.pointer_drag(to.0, to.1);
    session.pointer_up(to.0, to.1);
}

/// Row `y` of frame `frame`, a cell as the character of its glyph, `_` without one.
fn row_of(session: &Session, frame: usize, y: i32) -> String {
    let doc = session.doc();
    let grid = doc.cel(0, frame).unwrap();
    (0..doc.cols() as i32)
        .map(|x| {
            grid.get(x, y)
                .unwrap()
                .ink
                .map_or('_', |ink| doc.font.get(ink.glyph).unwrap().ch().unwrap())
        })
        .collect()
}

fn row(session: &Session, y: i32) -> String {
    row_of(session, 0, y)
}

fn everything(session: &Session) -> CellRect {
    CellRect {
        x: 0,
        y: 0,
        w: session.doc().cols(),
        h: session.doc().rows(),
    }
}

#[test]
fn the_ramp_is_ranked_by_the_drawing_font() {
    let mut session = session(4, 1);
    let order = |session: &Session| -> String {
        session
            .gradient_ramp()
            .steps
            .iter()
            .map(|step| step.ch)
            .collect()
    };
    assert_eq!(order(&session), " .:#");
    // `.` drawn full: now the darkest.
    for (x, y) in [(1, 0), (0, 1), (1, 1)] {
        session.begin_glyph_stroke(DOT, x, y, true);
        session.finish_glyph_stroke();
    }
    assert_eq!(order(&session), " :#.");
}

#[test]
fn the_settings_are_kept_in_bounds() {
    let mut session = session(4, 1);
    assert_eq!(session.gradient_shape(), GradientShape::Linear);
    session.set_gradient_shape(GradientShape::Radial);
    assert_eq!(session.gradient_shape(), GradientShape::Radial);
    session.set_gradient_dither(150);
    assert_eq!(session.gradient_dither(), 100);
    let long: String = std::iter::repeat_n('.', 70).collect();
    session.set_gradient_chars(&long);
    assert_eq!(session.gradient_chars().chars().count(), 64);
    let fresh = Session::new(Document::new(2, 2, font()).unwrap());
    assert_eq!(fresh.gradient_chars(), " .:-=+*#%@");
    assert_eq!(fresh.gradient_dither(), 100);
}

#[test]
fn the_settings_follow_to_the_next_drawing() {
    let mut from = session(4, 1);
    from.set_gradient_shape(GradientShape::Radial);
    from.set_gradient_dither(40);
    let mut to = Session::new(Document::new(2, 2, font()).unwrap());
    to.adopt_tool_settings(from.tool_settings());
    assert_eq!(to.gradient_shape(), GradientShape::Radial);
    assert_eq!(to.gradient_dither(), 40);
    assert_eq!(to.gradient_chars(), CHARS);
}

#[test]
fn fills_the_selection_from_light_to_full() {
    let mut session = session(10, 3);
    session.select_region(Region::rect(0, 1, 10, 1).unwrap());
    drag(&mut session, (0, 1), (9, 1));
    assert_eq!(row(&session, 1), "  ...:::##");
    assert_eq!(row(&session, 0), "__________", "outside the selection");
    assert_eq!(row(&session, 2), "__________");
    // Dragged the other way, the gradient turns round.
    session.undo();
    drag(&mut session, (9, 1), (0, 1));
    assert_eq!(row(&session, 1), "##:::...  ");
}

#[test]
fn press_outside_the_selection_still_uses_it() {
    let mut session = session(10, 3);
    session.select_region(Region::rect(0, 1, 10, 1).unwrap());
    drag(&mut session, (0, 0), (9, 0));
    assert_eq!(row(&session, 1), "  ...:::##");
    assert_eq!(row(&session, 0), "__________");
    session.undo();
    // Off the drawing too.
    drag(&mut session, (-6, 1), (9, 1));
    assert_eq!(row(&session, 1), "..:::::###");
    assert_eq!(row(&session, 0), "__________");
}

#[test]
fn touching_zone_stops_at_other_cells() {
    let mut session = walled();
    drag(&mut session, (0, 1), (9, 1));
    for y in 0..3 {
        assert_eq!(row(&session, y), "  ...x____", "row {y}");
    }
}

#[test]
fn everywhere_zone() {
    let mut session = walled();
    session.fill.everywhere = true;
    drag(&mut session, (0, 1), (9, 1));
    for y in 0..3 {
        assert_eq!(row(&session, y), "  ...x::##", "row {y}");
    }
}

#[test]
fn all_frames_is_ignored() {
    let mut doc = Document::new(10, 1, font()).unwrap();
    doc.add_frame(100);
    let mut session = session_of(doc);
    session.fill.everywhere = true;
    session.fill.all_frames = true;
    drag(&mut session, (0, 0), (9, 0));
    assert_eq!(row_of(&session, 0, 0), "  ...:::##");
    assert_eq!(row_of(&session, 1, 0), "__________", "the other frame");
}

#[test]
fn outside_without_selection_does_nothing() {
    let mut session = session(10, 3);
    let before = session.doc().clone();
    session.pointer_down(-1, 1);
    session.pointer_drag(9, 1);
    assert!(session.gradient_preview(everything(&session)).is_empty());
    session.pointer_up(9, 1);
    assert_eq!(session.doc(), &before);
    assert!(!session.can_undo());
}

#[test]
fn one_step_and_undo() {
    let mut session = walled();
    let before = session.doc().clone();
    drag(&mut session, (0, 1), (9, 1));
    assert_ne!(session.doc(), &before);
    session.undo();
    assert_eq!(
        session.doc(),
        &before,
        "one undo takes the whole gradient back"
    );
    assert!(!session.can_undo());
    session.redo();
    assert_eq!(row(&session, 1), "  ...x____");
}

#[test]
fn escape_cancels_the_gradient() {
    let mut session = session(10, 3);
    let before = session.doc().clone();
    session.pointer_down(0, 1);
    session.pointer_drag(9, 1);
    assert!(session.cancel_pointer_gesture());
    assert!(session.gradient_preview(everything(&session)).is_empty());
    session.pointer_up(9, 1);
    assert_eq!(session.doc(), &before);
    assert!(!session.can_undo());
}

#[test]
fn preview_equals_release() {
    for shape in GradientShape::ALL {
        let mut session = walled();
        session.fill.everywhere = true;
        session.set_gradient_dither(100);
        session.set_gradient_shape(shape);
        session.pointer_down(1, 0);
        session.pointer_drag(8, 2);
        let preview = session.gradient_preview(everything(&session));
        assert_eq!(preview.len(), 27, "every cell but the wall");
        assert!(
            session.preview_cells().is_empty(),
            "the gradient has its own preview"
        );
        // A part of the drawing: the same cells, and none outside it.
        let part = CellRect {
            x: 2,
            y: 1,
            w: 5,
            h: 2,
        };
        let inside = |(x, y): (i32, i32)| (2..7).contains(&x) && (1..3).contains(&y);
        let wanted: Vec<_> = preview
            .iter()
            .copied()
            .filter(|&(cell, _, _)| inside(cell))
            .collect();
        assert_eq!(session.gradient_preview(part), wanted, "{shape:?}");
        // A part off the drawing shows nothing.
        let off = CellRect {
            x: 20,
            y: 20,
            w: 5,
            h: 5,
        };
        assert!(session.gradient_preview(off).is_empty());
        session.pointer_up(8, 2);
        for ((x, y), reflection, glyph) in preview {
            assert_eq!(reflection, Reflection::Itself);
            let written = session.doc().cel(0, 0).unwrap().get(x, y).unwrap();
            assert_eq!(
                written.ink.map(|ink| ink.glyph),
                glyph,
                "({x}, {y}) {shape:?}"
            );
        }
    }
}

#[test]
fn dither_mixes_neighbouring_steps() {
    // A quarter of the way along a ramp of three steps, the Bayer tile mixes the first two.
    let mut session = session(8, 4);
    session.set_gradient_chars(" .#");
    session.set_gradient_dither(100);
    session.select_region(Region::rect(0, 0, 8, 4).unwrap());
    // Every cell a quarter of the way, on a stroke down the drawing far below it.
    session.set_gradient_shape(GradientShape::Linear);
    drag(&mut session, (0, -1), (0, 7));
    let rows: Vec<String> = (0..4).map(|y| row(&session, y)).collect();
    // t = (y + 1) / 8: 1/4 on row 1, where the tile is a checkerboard of ` ` and `.`.
    assert_eq!(rows[1], ". . . . ");
}

#[test]
fn writes_through_the_mask() {
    let mut doc = Document::new(10, 1, font()).unwrap();
    for x in 0..10 {
        doc.cel_mut(0, 0).unwrap().set(x, 0, wall());
    }
    let mut session = session_of(doc);
    session.brush.fg = ColorId(4);
    assert!(session.toggle_channel(Channel::Glyph));
    drag(&mut session, (0, 0), (9, 0));
    assert_eq!(
        row(&session, 0),
        "xxxxxxxxxx",
        "without Glyph, the glyphs stay"
    );
    let grid = session.doc().cel(0, 0).unwrap();
    assert!((0..10).all(|x| grid.get(x, 0).unwrap().ink.unwrap().fg == ColorId(4)));
}

#[test]
fn mirror_like_fill() {
    let mut session = session(10, 1);
    assert!(session.set_mirror(Mirror {
        vertical: Some(10),
        horizontal: None,
    }));
    drag(&mut session, (0, 0), (4, 0));
    assert_eq!(
        row(&session, 0),
        " .::##::. ",
        "each copy takes the value of its source"
    );
}

#[test]
fn locked_layer_does_nothing() {
    let mut doc = Document::new(10, 1, font()).unwrap();
    doc.layer_mut(0).unwrap().locked = true;
    let mut session = session_of(doc);
    let before = session.doc().clone();
    session.pointer_down(0, 0);
    session.pointer_drag(9, 0);
    assert!(session.gradient_preview(everything(&session)).is_empty());
    session.pointer_up(9, 0);
    assert_eq!(session.doc(), &before);
    assert!(!session.can_undo());
}

#[test]
fn fewer_than_two_steps_does_nothing() {
    for chars in ["", "#", "##", "#yz", "yz"] {
        let mut session = session(10, 1);
        session.set_gradient_chars(chars);
        let before = session.doc().clone();
        session.pointer_down(0, 0);
        session.pointer_drag(9, 0);
        assert!(
            session.gradient_preview(everything(&session)).is_empty(),
            "{chars:?}"
        );
        session.pointer_up(9, 0);
        assert_eq!(session.doc(), &before, "{chars:?}");
    }
}

#[test]
fn click_without_drag_takes_the_first_char() {
    for shape in GradientShape::ALL {
        let mut session = session(10, 2);
        session.set_gradient_dither(100);
        session.set_gradient_shape(shape);
        session.pointer_down(3, 1);
        session.pointer_up(3, 1);
        assert_eq!(row(&session, 0), "          ", "{shape:?}");
        assert_eq!(row(&session, 1), "          ", "{shape:?}");
    }
}

#[test]
fn right_button_gradient() {
    let mut session = session(10, 1);
    session.tool = Tool::Pencil;
    assert!(session.set_right_tool(Tool::Gradient));
    session.pointer_down_by(Button::Right, 0, 0);
    session.pointer_drag(9, 0);
    assert_eq!(session.gesture_tool(), Some(Tool::Gradient));
    session.pointer_up_by(Button::Right, 9, 0);
    assert_eq!(row(&session, 0), "  ...:::##");
}

#[test]
#[cfg_attr(debug_assertions, ignore = "timed in release only")]
fn huge_zone_stays_bounded() {
    // The largest canvas there is, every cell alike, Everywhere: the whole picture.
    let side = asciitect_core::MAX_CANVAS;
    let mut session = session(side, side);
    session.fill.everywhere = true;
    session.set_gradient_dither(100);
    let last = side as i32 - 1;
    let start = Instant::now();
    session.pointer_down(0, 0);
    let pressed = start.elapsed();
    session.pointer_drag(last, last);
    let start = Instant::now();
    let visible = CellRect {
        x: 300,
        y: 300,
        w: 240,
        h: 120,
    };
    let preview = session.gradient_preview(visible);
    let previewed = start.elapsed();
    assert_eq!(preview.len(), 240 * 120);
    let start = Instant::now();
    session.pointer_up(last, last);
    let released = start.elapsed();
    println!(
        "{side}x{side} cells: press {pressed:?}, preview of {} cells {previewed:?}, release {released:?}",
        preview.len()
    );
    assert!(pressed.as_millis() < 500, "press {pressed:?}");
    assert!(previewed.as_millis() < 20, "preview {previewed:?}");
    assert!(released.as_secs_f32() < 2.0, "release {released:?}");
    let grid = session.doc().cel(0, 0).unwrap();
    assert_eq!(grid.get(0, 0).unwrap().ink.unwrap().glyph, BLANK);
    assert_eq!(grid.get(last, last).unwrap().ink.unwrap().glyph, FULL);
}
